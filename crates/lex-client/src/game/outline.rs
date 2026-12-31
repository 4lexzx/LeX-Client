//! El borde del bloque al que apuntas: del color que quieras, con RGB y tan grueso
//! como quieras, igual que en los clientes de Java.
//!
//! El juego dibuja ahí una línea negra de un píxel. Justo cuando va a hacerlo se toma
//! de su dibujo la caja del bloque y, con su mismo pincel, se hace la nuestra: doce
//! barras que se ven igual de gruesas de cerca que de lejos.

use std::cell::Cell;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

use lex_core::Color;

use super::memory;
use super::offsets::Outline;
use crate::hook::{Original, inline};
use crate::{info, warning};

type V3 = [f32; 3];
/// Quien lo dibuja, con qué, el bloque, su mundo y su sitio.
type Make = unsafe extern "system" fn(usize, usize, usize, usize, usize) -> usize;
/// Pinta los puntos apuntados: la pantalla, los puntos, el material y sus imágenes.
type Draw = unsafe extern "system" fn(usize, usize, usize, *const [u64; 4]) -> usize;
/// Empieza a apuntar: qué son, cuántos y si además se quiere la lista de caras.
type Begin = unsafe extern "system" fn(usize, usize, u8, i32, bool);
type Vertex = unsafe extern "system" fn(usize, f32, f32, f32);

/// Los puntos, de cuatro en cuatro.
const SQUARES: u8 = 1;
/// En los puntos apuntados, dónde están el primero y el último.
const POINTS: usize = 0x10;
const BLACK: Color = Color::rgb(0, 0, 0);
/// En cuántos trozos se parte cada arista cuando el color va cambiando por la caja, y
/// cuántos colores hay entonces de una esquina a la contraria.
const CUTS: usize = 4;
const TONES: usize = CUTS * 3 + 1;
/// Lo que ocupa del grosor el centro blanco del neón.
const CORE: f32 = 0.4;

/// Cómo se quiere el borde.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct How {
    /// Fijo, RGB, RGB en ola o degradado.
    pub mode: usize,
    pub color: Color,
    pub second: Color,
    pub speed: f32,
    /// En píxeles.
    pub thick: f32,
    pub neon: bool,
}

static HOW: Mutex<Option<How>> = Mutex::new(None);
/// Lo que mide un píxel de la pantalla a un bloque de distancia.
static PIXEL: AtomicU32 = AtomicU32::new(0);
static GAME: OnceLock<(usize, Outline)> = OnceLock::new();
static MAKE: Original = Original::new();
static DRAW: Original = Original::new();

thread_local! {
    /// Desde dónde se mira el borde que se está dibujando, contado desde la cámara.
    static EYES: Cell<Option<V3>> = const { Cell::new(None) };
}

impl How {
    /// El color del trozo número `i`, de los que hay de una esquina a la contraria.
    fn tone(&self, i: usize, now: f64) -> Color {
        let part = i as f32 / (TONES - 1) as f32;
        match self.mode {
            0 => self.color,
            3 => self.color.mix(self.second, 0.5 + 0.5 * ((now * 1.6 * f64::from(self.speed)).sin() as f32 * 0.6 + (part * 2.0 - 1.0) * 0.8).clamp(-1.0, 1.0)),
            mode => Color::from_hsv((now * 0.22 * f64::from(self.speed)).rem_euclid(1.0) as f32 - if mode == 2 { part } else { 0.0 }, 0.85, 1.0),
        }
    }

    /// Si el color cambia de un sitio a otro de la caja.
    fn varied(&self) -> bool {
        self.mode >= 2
    }
}

fn far([a, b]: [V3; 2]) -> f32 {
    a.iter().zip(b).map(|(a, b)| (a - b) * (a - b)).sum::<f32>().sqrt()
}

/// Los cuadrados de cada color, con cuatro puntos cada uno. Solo los que se ven desde
/// `eyes`, y por las dos caras: así da igual hacia cuál mire el juego.
fn frame([low, high]: [V3; 2], eyes: V3, how: &How, pixel: f32, now: f64) -> Vec<(Color, Vec<V3>)> {
    let mut lots = vec![Vec::new(); TONES + 1];
    let corner = |on: [bool; 3]| -> V3 { std::array::from_fn(|i| if on[i] { high[i] } else { low[i] }) };
    // La mitad de lo que ocupa cada barra: más lejos, más ancha, para que se vea igual.
    let half = |p: V3| (far([p, eyes]) * pixel * how.thick / 2.0).clamp(0.001, 0.06);
    let mut square = |lot: usize, normal: V3, p: [V3; 4]| {
        if (0..3).map(|i| normal[i] * (eyes[i] - p[0][i])).sum::<f32>() > 0.0 {
            lots[lot].extend(p);
            lots[lot].extend([p[3], p[2], p[1], p[0]]);
        }
    };
    let tone = |i: usize| if how.varied() { i } else { 0 };
    for i in 0..8usize {
        let on = [i & 1 > 0, i & 2 > 0, i & 4 > 0];
        let (at, h) = (corner(on), half(corner(on)));
        let lot = tone(on.iter().filter(|v| **v).count() * CUTS);
        for a in 0..3 {
            let (b, c) = ((a + 1) % 3, (a + 2) % 3);
            for side in [-1.0, 1.0] {
                let mut normal = [0.0; 3];
                normal[a] = side;
                square(lot, normal, [(-h, -h), (h, -h), (h, h), (-h, h)].map(|(u, v)| {
                    let mut p = at;
                    (p[a], p[b], p[c]) = (at[a] + side * h, at[b] + u, at[c] + v);
                    p
                }));
            }
        }
    }
    let cuts = if how.varied() { CUTS } else { 1 };
    for a in 0..3 {
        let (b, c) = ((a + 1) % 3, (a + 2) % 3);
        for k in 0..4usize {
            let ends = [false, true].map(|end| {
                let mut on = [false; 3];
                (on[a], on[b], on[c]) = (end, k & 1 > 0, k & 2 > 0);
                corner(on)
            });
            let [ha, hb] = ends.map(half);
            let (from, to) = (ends[0][a] + ha, ends[1][a] - hb);
            let before = k.count_ones() as usize * CUTS;
            // Un punto de la barra: a qué altura de ella y cuánto hacia cada lado.
            let point = |x: f32, u: f32, v: f32| {
                let part = ((x - ends[0][a]) / (ends[1][a] - ends[0][a]).max(1e-6)).clamp(0.0, 1.0);
                let h = ha + (hb - ha) * part;
                let mut p = ends[0];
                (p[a], p[b], p[c]) = (x, p[b] + u * h, p[c] + v * h);
                p
            };
            for (axis, side) in [(b, -1.0), (b, 1.0), (c, -1.0), (c, 1.0)] {
                let mut normal = [0.0; 3];
                normal[axis] = side;
                let turned = |x: f32, out: f32, across: f32| if axis == b { point(x, side * out, across) } else { point(x, across, side * out) };
                // En algo muy fino las esquinas ya lo llenan todo.
                for j in (0..cuts).filter(|_| to > from) {
                    let [x0, x1] = [j, j + 1].map(|j| from + (to - from) * j as f32 / cuts as f32);
                    square(tone(before + j), normal, [turned(x0, 1.0, -1.0), turned(x1, 1.0, -1.0), turned(x1, 1.0, 1.0), turned(x0, 1.0, 1.0)]);
                }
                if how.neon {
                    let (x0, x1) = (ends[0][a] - ha * CORE, ends[1][a] + hb * CORE);
                    square(TONES, normal, [turned(x0, 1.05, -CORE), turned(x1, 1.05, -CORE), turned(x1, 1.05, CORE), turned(x0, 1.05, CORE)]);
                }
            }
        }
    }
    let core = if how.varied() { Color::WHITE } else { how.tone(0, now).mix(Color::WHITE, 0.8) };
    lots.into_iter().enumerate().filter(|(_, p)| !p.is_empty()).map(|(i, p)| (if i == TONES { core } else { how.tone(i, now) }, p)).collect()
}

/// Desde dónde se mira, contado desde donde empieza a contar el juego.
fn looking(this: usize, context: usize) -> Option<V3> {
    if !crate::active() || HOW.lock().unwrap_or_else(|e| e.into_inner()).is_none() {
        return None;
    }
    let (_, g) = GAME.get()?;
    let camera: V3 = memory::read(this + g.camera as usize)?;
    let eyes: V3 = memory::read(memory::read::<usize>(context + g.eyes[0] as usize)? + g.eyes[1] as usize)?;
    let eyes: V3 = std::array::from_fn(|i| eyes[i] - camera[i]);
    eyes.iter().all(|v| v.abs() < 64.0).then_some(eyes)
}

/// Dónde se apunta el color y lo que hay que dibujar en vez de la línea del juego.
fn plan(screen: usize, points: usize) -> Option<(usize, Vec<(Color, Vec<V3>)>)> {
    let eyes = EYES.get()?;
    let how = (*HOW.lock().unwrap_or_else(|e| e.into_inner()))?;
    let (_, g) = GAME.get()?;
    let [first, last] = memory::read::<[usize; 2]>(points + POINTS)?;
    let count = last.checked_sub(first)? / size_of::<V3>();
    if !(8..=512).contains(&count) {
        return None;
    }
    let mut raw = vec![0u8; count * size_of::<V3>()];
    if !memory::read_into(first, &mut raw) {
        return None;
    }
    let (mut low, mut high) = ([f32::MAX; 3], [f32::MIN; 3]);
    for (i, v) in raw.chunks_exact(4).enumerate() {
        let v = f32::from_le_bytes(v.try_into().ok()?);
        (low[i % 3], high[i % 3]) = (low[i % 3].min(v), high[i % 3].max(v));
    }
    if !low.iter().zip(high).all(|(a, b)| a.is_finite() && b - a < 8.0) {
        return None;
    }
    let ink = memory::read::<usize>(screen + g.color as usize)?;
    memory::read::<[f32; 5]>(ink)?;
    let pixel = f32::from_bits(PIXEL.load(Ordering::Relaxed));
    Some((ink, frame([low, high], eyes, &how, if pixel > 0.0 { pixel } else { 0.00185 }, crate::now())))
}

unsafe extern "system" fn make(this: usize, context: usize, block: usize, world: usize, place: usize) -> usize {
    EYES.set(crate::log::guard("borde del bloque", || looking(this, context)).flatten());
    let out = unsafe { MAKE.get::<Make>()(this, context, block, world, place) };
    EYES.set(None);
    out
}

unsafe extern "system" fn draw(screen: usize, points: usize, material: usize, images: *const [u64; 4]) -> usize {
    let plan = crate::log::guard("borde del bloque", || plan(screen, points)).flatten();
    unsafe {
        let real = DRAW.get::<Draw>();
        let (Some((ink, lots)), Some((base, g))) = (plan, GAME.get()) else { return real(screen, points, material, images) };
        let begin: Begin = std::mem::transmute(base + g.begin as usize);
        let vertex: Vertex = std::mem::transmute(base + g.vertex as usize);
        let dip = |c: Color| {
            let [r, g, b, _] = c.0.map(|v| f32::from(v) / 255.0);
            (ink as *mut [f32; 4]).write_unaligned([r, g, b, 1.0]);
            // Para que lo vuelva a leer.
            ((ink + 16) as *mut u8).write(1);
        };
        // Su línea se queda debajo, del mismo color.
        dip(lots.first().map_or(BLACK, |l| l.0));
        let out = real(screen, points, material, images);
        for (color, corners) in &lots {
            begin(points, 0, SQUARES, corners.len() as i32, false);
            for [x, y, z] in corners {
                vertex(points, *x, *y, *z);
            }
            dip(*color);
            real(screen, points, material, &[0; 4]);
        }
        dip(BLACK);
        out
    }
}

/// Lo que se elige en el módulo; apagado, la línea del juego.
pub fn configure(how: Option<How>) {
    *HOW.lock().unwrap_or_else(|e| e.into_inner()) = how;
}

/// Cuánto mide ahora un píxel de la pantalla a un bloque de distancia.
pub fn seen(pixel: f32) {
    PIXEL.store(pixel.to_bits(), Ordering::Relaxed);
}

pub fn install(base: usize, o: &Outline) {
    let _ = GAME.set((base, o.clone()));
    // Primero de dónde se mira: sin eso, lo otro deja la línea del juego como está.
    let done = unsafe { inline::install((base + o.make as usize) as *const u8, make as *const (), &MAKE) }.is_ok()
        && unsafe { inline::divert(base + o.draw as usize, draw as *const () as usize, &DRAW) }.is_some();
    if done { info!("borde del bloque: listo") } else { warning!("borde del bloque: no se pudo poner") }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOW: How = How { mode: 0, color: Color::rgb(255, 0, 0), second: Color::rgb(0, 0, 255), speed: 1.0, thick: 4.0, neon: false };
    const BLOCK: [V3; 2] = [[1.0, -2.0, 3.0], [2.0, -1.0, 4.0]];
    const PIXEL: f32 = 0.0018;

    #[test]
    fn it_is_a_thin_frame_around_the_block() {
        let lots = frame(BLOCK, [0.0; 3], &HOW, PIXEL, 0.0);
        assert_eq!(lots.len(), 1);
        assert_eq!(lots[0].0, HOW.color);
        assert_eq!(lots[0].1.len() % 8, 0);
        for p in &lots[0].1 {
            // Cada punto está pegado a una arista: en dos de sus tres ejes toca un borde.
            let near = (0..3).filter(|i| BLOCK.iter().any(|b| (p[*i] - b[*i]).abs() < 0.03)).count();
            assert!(near >= 2, "{p:?}");
        }
        // De frente a una cara se ven sus cuatro lados y sus cuatro esquinas, y nada
        // de lo que queda detrás.
        let front = frame(BLOCK, [1.5, -1.5, 0.0], &HOW, PIXEL, 0.0);
        assert!(front[0].1.iter().any(|p| p[2] < 3.0) && !front[0].1.is_empty());
    }

    #[test]
    fn it_looks_as_thick_from_far_as_from_near() {
        let wide = |away: f32| {
            let lots = frame([[-0.5, -0.5, away], [0.5, 0.5, away + 1.0]], [0.0; 3], &HOW, PIXEL, 0.0);
            // Lo que sobresale por encima de la cara más cercana, medido desde los ojos.
            let top = lots[0].1.iter().filter(|p| p[2] < away + 0.1).map(|p| p[1]).fold(f32::MIN, f32::max);
            (top - 0.5) / away
        };
        let (near, far) = (wide(3.0), wide(9.0));
        assert!((near / far - 1.0).abs() < 0.2, "{near} {far}");
        // Y cuatro píxeles son cuatro: dos a cada lado de la arista.
        assert!((far / (PIXEL * 2.0) - 1.0).abs() < 0.2, "{far}");
    }

    #[test]
    fn each_way_of_coloring_has_its_lots() {
        let of = |mode: usize, neon: bool, now: f64| frame(BLOCK, [0.0; 3], &How { mode, neon, ..HOW }, PIXEL, now);
        assert_eq!(of(1, false, 0.0).len(), 1);
        assert_ne!(of(1, false, 0.0)[0].0, of(1, false, 1.0)[0].0);
        let wave = of(2, false, 0.0);
        assert!(wave.len() > 9 && wave.len() <= TONES, "{}", wave.len());
        assert!(wave.windows(2).all(|w| w[0].0 != w[1].0));
        // El neón añade su centro, casi blanco y por encima de lo demás.
        let neon = of(0, true, 0.0);
        assert_eq!(neon.len(), 2);
        assert!(neon[1].0.0[1] > 180);
        // El degradado va de uno a otro.
        let two = of(3, false, 0.0);
        assert!(two.first().unwrap().0.0[0] > two.last().unwrap().0.0[0]);
    }

    #[test]
    fn thin_things_do_not_turn_inside_out() {
        let carpet = [[0.0, 0.0, 2.0], [1.0, 0.0625, 3.0]];
        for how in [HOW, How { mode: 2, neon: true, thick: 8.0, ..HOW }] {
            for (_, points) in frame(carpet, [0.5, 1.5, 0.0], &how, PIXEL * 6.0, 0.0) {
                assert!(points.iter().flatten().all(|v| v.is_finite()));
                assert!(points.iter().all(|p| p[1] > -0.07 && p[1] < 0.14), "{points:?}");
            }
        }
    }
}
