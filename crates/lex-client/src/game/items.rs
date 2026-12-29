//! Los objetos del suelo con peso: caen dando vueltas y se quedan tumbados.
//!
//! El juego los hace flotar y girar a todos igual. Justo antes de dibujar cada
//! uno pide girarlo según el tiempo que lleva en el suelo: esa petición pasa por
//! aquí y se cambia por la postura que le toca. No se toca nada de la partida: el
//! servidor no nota diferencia.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

use super::memory;
use super::offsets::Items;
use crate::hook::inline;
use crate::{info, warning};

type Matrix = [f32; 16];
type Rotate = unsafe extern "system" fn(*mut Matrix, *const Matrix, f32, *const f32) -> *mut Matrix;

/// Lo que comparte el código del juego con el nuestro. Va cerca de él para que
/// le alcancen sus direcciones cortas.
#[repr(C)]
struct Page {
    code: [u8; 48],
    /// El objeto que se está dibujando y la pila de la función que lo dibuja.
    item: usize,
    frame: usize,
    /// Cuánto flota. En el juego, 0,1.
    bob: f32,
}
const FLOAT: f32 = 0.1;

static PAGE: AtomicUsize = AtomicUsize::new(0);
static REAL: AtomicUsize = AtomicUsize::new(0);
static ON: AtomicBool = AtomicBool::new(false);
/// Cuánto gira al caer, a qué altura se queda y su tamaño: `f32` en bits.
static SPIN: AtomicU32 = AtomicU32::new(0);
static LIFT: AtomicU32 = AtomicU32::new(0);
static SIZE: AtomicU32 = AtomicU32::new(0);
static PLACES: OnceLock<Items> = OnceLock::new();
/// La función del juego que dice si una forma se dibuja como un cubo.
static SOLID: AtomicUsize = AtomicUsize::new(0);
/// Los que se están viendo, y cuándo se olvidaron los que ya no.
static FALLS: Mutex<Option<(HashMap<usize, Fall>, f64)>> = Mutex::new(None);

const TAU: f32 = std::f32::consts::TAU;
const QUARTER: f32 = std::f32::consts::FRAC_PI_2;

/// Cómo está cayendo un objeto.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fall {
    /// Con qué se distingue de otro que ocupe luego su sitio.
    seed: f32,
    last: f64,
    /// Lo que ha girado, en radianes, y a qué velocidad.
    turn: f32,
    speed: f32,
    /// De 0, en el aire, a 1, quieto en el suelo.
    down: f32,
    /// Lo último que bajaba o subía en cada paso, y cuánto hace que no lo hace.
    was: f32,
    still: f32,
}

impl Fall {
    /// `drop`: bloques que baja o sube en cada paso del juego. `step`: cada
    /// cuánto vuelve a quedar tumbado al girar.
    fn step(&mut self, now: f64, drop: f32, step: f32, force: f32) {
        let dt = (now - self.last).clamp(0.0, 0.1) as f32;
        self.last = now;
        if drop.abs() > 0.004 {
            (self.was, self.still) = (drop.abs(), 0.0);
        } else {
            self.still += dt;
        }
        // En lo más alto de un salto también se para un instante.
        let landed = self.still > 0.0 && (self.was > 0.06 || self.still > 0.12);
        if !landed {
            // Cuanto más deprisa cae, más vueltas da; flotando en el agua, apenas.
            let wanted = (1.2 + drop.abs() * 30.0).min(11.0) * force;
            self.speed += (wanted - self.speed) * (dt * 9.0).min(1.0);
            self.turn += self.speed * dt;
            self.down = (self.down - dt * 9.0).max(0.0);
        } else {
            self.down = (self.down + dt * 6.0).min(1.0);
            // Acaba la vuelta que llevaba y se queda plano.
            let flat = (self.turn / step).round() * step;
            self.turn += (flat - self.turn) * (1.0 - (-dt * 16.0).exp());
            self.speed *= (-dt * 12.0).exp();
        }
        self.turn = self.turn.rem_euclid(TAU * 4.0);
    }
}

/// Gira los ejes `a` y `b` de una matriz guardada por columnas.
fn spin(m: &mut Matrix, a: usize, b: usize, angle: f32) {
    let (s, c) = angle.sin_cos();
    for i in 0..4 {
        let (x, y) = (m[a * 4 + i], m[b * 4 + i]);
        m[a * 4 + i] = x * c + y * s;
        m[b * 4 + i] = y * c - x * s;
    }
}

/// La postura de un objeto: girado a su manera y tumbado. `block`: es un cubo.
fn pose(from: &Matrix, seed: f32, turn: f32, block: bool, lift: f32, size: f32) -> Matrix {
    let mut m = *from;
    for i in 0..4 {
        m[12 + i] += m[4 + i] * lift;
    }
    spin(&mut m, 2, 0, seed * 2.7);
    spin(&mut m, 1, 2, if block { turn } else { QUARTER + turn });
    m[..12].iter_mut().for_each(|v| *v *= size);
    if !block {
        // Lo plano gira sobre su centro, no sobre su borde.
        for i in 0..4 {
            m[12 + i] -= m[4 + i] * MIDDLE;
        }
    }
    m
}

unsafe extern "system" fn rotate(out: *mut Matrix, from: *const Matrix, angle: f32, axis: *const f32) -> *mut Matrix {
    let changed = ON.load(Ordering::Relaxed) && crate::active() && crate::log::guard("objetos", || unsafe { ours(out, from, angle) }) == Some(true);
    if !changed {
        let real: Rotate = unsafe { std::mem::transmute(REAL.load(Ordering::Relaxed)) };
        return unsafe { real(out, from, angle, axis) };
    }
    out
}

/// `true` si se ha puesto nuestra postura.
///
/// # Safety
/// `out` y `from` son matrices del juego. Se llama desde su función de dibujo.
unsafe fn ours(out: *mut Matrix, from: *const Matrix, angle: f32) -> bool {
    let page = PAGE.load(Ordering::Relaxed) as *const Page;
    if page.is_null() {
        return false;
    }
    let (item, frame) = unsafe { ((&raw const (*page).item).read_volatile(), (&raw const (*page).frame).read_volatile()) };
    let Some(p) = PLACES.get() else { return false };
    let Some(seed) = memory::read::<f32>(item + p.seed as usize) else { return false };
    // Su sitio ahora y en el paso anterior del juego.
    let Some(at) = memory::read::<usize>(item + p.place as usize).and_then(memory::read::<[f32; 6]>) else { return false };
    let [shape, kind] = memory::read::<[u64; 2]>(frame.wrapping_add_signed(p.shape as isize)).unwrap_or([u64::MAX, 0]);
    let shape = shape as i32;
    let block = shape >= 0 && {
        let solid: unsafe extern "system" fn(i32) -> bool = unsafe { std::mem::transmute(SOLID.load(Ordering::Relaxed)) };
        unsafe { solid(shape) }
    };
    let Ok(mut falls) = FALLS.try_lock() else { return false };
    let (falls, cleaned) = falls.get_or_insert_default();
    let now = crate::now();
    if now - *cleaned > 5.0 {
        *cleaned = now;
        falls.retain(|_, f| now - f.last < 2.0);
    }
    let f = falls.entry(item).or_default();
    if f.seed != seed || now - f.last > 2.0 {
        // Uno que ya llevaba rato ahí no vuelve a caer.
        *f = Fall { seed, last: now, speed: 6.0, down: if angle > 1.5 { 1.0 } else { 0.0 }, ..Default::default() };
    }
    f.step(now, at[1] - at[4], if block { QUARTER } else { TAU / 2.0 }, f32::from_bits(SPIN.load(Ordering::Relaxed)));
    // El juego sube un poco los bloques para que no se hundan al girar de lado:
    // tumbados no hace falta.
    let (rest, air) = match (block, kind != 0) {
        (true, _) => (BLOCK, BLOCK_AIR),
        // Antorchas, flores, escaleras de mano: bloques que se dibujan planos.
        (_, true) => (FLAT_BLOCK, FLAT_BLOCK - FLAT),
        _ => (FLAT, 0.0),
    };
    let size = f32::from_bits(SIZE.load(Ordering::Relaxed));
    // Lo que crece hacia abajo también lo sube.
    let grown = (size - 1.0) * if block { HALF_BLOCK } else { HALF_FLAT };
    let lift = f32::from_bits(LIFT.load(Ordering::Relaxed)) + grown + air + (rest - air) * f.down;
    unsafe { *out = pose(&*from, seed, f.turn, block, lift, size) };
    true
}

/// Lo que hay que mover cada cosa para que toque el suelo sin hundirse.
const BLOCK: f32 = -0.2;
const BLOCK_AIR: f32 = -0.1;
const FLAT: f32 = -0.112;
const FLAT_BLOCK: f32 = -0.312;
/// La mitad de lo que mide de alto cada cosa ya tumbada.
const HALF_BLOCK: f32 = 0.125;
const HALF_FLAT: f32 = 0.0157;
/// Lo plano se dibuja apoyado en su borde: su centro queda a esta altura.
const MIDDLE: f32 = 0.25;

/// Lo que se elige en el módulo.
pub fn configure(on: bool, force: f32, size: f32, lift: f32) {
    let page = PAGE.load(Ordering::Relaxed) as *mut Page;
    if page.is_null() {
        return;
    }
    SPIN.store(force.to_bits(), Ordering::Relaxed);
    LIFT.store(lift.to_bits(), Ordering::Relaxed);
    SIZE.store(size.to_bits(), Ordering::Relaxed);
    if ON.swap(on, Ordering::Relaxed) != on {
        unsafe { (&raw mut (*page).bob).write_volatile(if on { 0.0 } else { FLOAT }) };
    }
}

pub fn ready() -> bool {
    PAGE.load(Ordering::Relaxed) != 0
}

pub fn install(base: usize, p: &Items) {
    let call = base + p.call as usize;
    let done = (|| {
        let old: [u8; 5] = memory::read(call)?;
        if old[0] != 0xE8 {
            return None;
        }
        let real = (call as i64 + 5 + i64::from(i32::from_le_bytes(old[1..].try_into().ok()?))) as usize;
        let page = inline::near_block(call)?.cast::<Page>();
        // Guarda el objeto y la pila, y salta a lo nuestro.
        let mut code = Vec::with_capacity(48);
        let at = |field: *const usize, end: usize| (field as i64 - (page as i64 + end as i64)) as i32;
        let r = p.register;
        code.extend([0x48 | (r >> 3) << 2, 0x89, 0x05 | (r & 7) << 3]);
        code.extend(at(unsafe { &raw const (*page).item }, 7).to_le_bytes());
        code.extend([0x48, 0x89, 0x2D]);
        code.extend(at(unsafe { &raw const (*page).frame }, 14).to_le_bytes());
        code.extend([0xFF, 0x25, 0, 0, 0, 0]);
        code.extend((rotate as *const () as usize as u64).to_le_bytes());
        unsafe {
            (&raw mut (*page).bob).write_volatile(FLOAT);
            std::ptr::copy_nonoverlapping(code.as_ptr(), page.cast::<u8>(), code.len());
        }
        REAL.store(real, Ordering::Release);
        SOLID.store(base + p.solid as usize, Ordering::Release);
        let _ = PLACES.set(p.clone());
        let reach = |to: usize, end: usize| i32::try_from(to as i64 - end as i64).ok().map(i32::to_le_bytes);
        let bob = unsafe { &raw const (*page).bob } as usize;
        for load in p.bob {
            let load = base + load as usize;
            unsafe { inline::patch((load + 4) as *mut u8, &reach(bob, load + 8)?).ok()? };
        }
        unsafe { inline::patch((call + 1) as *mut u8, &reach(page as usize, call + 5)?).ok()? };
        PAGE.store(page as usize, Ordering::Release);
        Some(())
    })();
    match done {
        Some(()) => info!("física de objetos: lista"),
        None => warning!("física de objetos: no se pudo poner"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN: Matrix = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 5.0, 6.0, 7.0, 1.0];

    #[test]
    fn it_turns_while_falling_and_ends_flat() {
        let half = TAU / 2.0;
        for begin in [0.3, 1.9, 4.4] {
            let mut f = Fall { turn: begin, last: 0.0, ..Default::default() };
            let mut t = 0.0;
            for _ in 0..60 {
                t += 1.0 / 60.0;
                f.step(t, -0.3, half, 1.0);
            }
            assert!(f.down == 0.0 && f.speed > 5.0, "{f:?}");
            // En lo más alto no se tumba.
            for _ in 0..3 {
                t += 1.0 / 60.0;
                f.was = 0.02;
                f.step(t, 0.0, half, 1.0);
            }
            assert!(f.down == 0.0, "{f:?}");
            f.was = 0.3;
            let before = f.turn;
            for _ in 0..60 {
                t += 1.0 / 60.0;
                f.step(t, 0.0, half, 1.0);
            }
            assert_eq!(f.down, 1.0);
            // Plano, y sin dar un salto para llegar ahí.
            let off = (f.turn / half).round() * half - f.turn;
            assert!(off.abs() < 0.01 && (f.turn - before).abs() <= half / 2.0 + 0.01, "{f:?} desde {before}");
        }
    }

    #[test]
    fn flat_things_lie_down_and_blocks_stay_up() {
        // Lo plano se dibuja de cara (eje z): tumbado mira arriba o abajo.
        for seed in [0.0, 1.3, 5.9] {
            let m = pose(&PLAIN, seed, 0.0, false, 0.0, 1.0);
            assert!(m[9].abs() > 0.999, "{m:?}");
            let m = pose(&PLAIN, seed, 0.0, true, -0.2, 1.0);
            assert!(m[5] > 0.999 && (m[13] - 5.8).abs() < 1e-5, "{m:?}");
        }
        // Sigue siendo un giro: ni estira ni encoge.
        let m = pose(&PLAIN, 2.2, 1.1, false, 0.0, 1.0);
        for a in 0..3 {
            let long: f32 = (0..3).map(|i| m[a * 4 + i] * m[a * 4 + i]).sum();
            assert!((long - 1.0).abs() < 1e-5);
        }
    }
}
