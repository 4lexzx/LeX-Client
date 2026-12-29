//! Que entre gente a la partida sin que el juego se pare.
//!
//! El juego monta el modelo de cada jugador pieza a pieza y, tras cada una,
//! vuelve a medir el modelo entero. Con un paquete como Actions & Stuff son
//! catorce mil cubos medidos mil quinientas veces: casi medio segundo parado por
//! cada jugador que aparece. Aquí solo se mide lo que se ha añadido desde la vez
//! anterior; el resultado es exactamente el mismo.

use std::arch::x86_64::{_mm_loadu_ps, _mm_max_ps, _mm_min_ps, _mm_setr_ps, _mm_storeu_ps};
use std::sync::Mutex;

use crate::hook::{Original, inline};
use crate::{info, warning};

/// Esquina menor y esquina mayor.
type Bounds = [f32; 6];
const EMPTY: Bounds = [f32::MAX, f32::MAX, f32::MAX, f32::MIN, f32::MIN, f32::MIN];

/// Con menos piezas no se nota: lo hace el juego.
const FEW: usize = 32;
/// Un modelo se monta de una vez; pasado este rato es otro en el mismo sitio.
const LIFE: f64 = 0.25;
const CUBE: usize = 0xF0;
const VERTEX: usize = 20;

/// Una pieza ya medida: dónde está y sus cubos, de principio a fin.
type Part = [usize; 3];

struct Model {
    at: usize,
    parts: Vec<Part>,
    bounds: Bounds,
    used: f64,
}

static REAL: Original = Original::new();
static MODELS: Mutex<Vec<Model>> = Mutex::new(Vec::new());
/// Cuántas medidas se han ahorrado, y en las pruebas, cuántas no coinciden.
#[cfg(feature = "dev")]
pub static CHECKED: [std::sync::atomic::AtomicU32; 2] = [const { std::sync::atomic::AtomicU32::new(0) }; 2];

/// Amplía `bounds` con los vértices de unos cubos.
///
/// # Safety
/// `from..to` tiene que ser la lista de cubos de una pieza del juego.
unsafe fn measure(from: usize, to: usize, bounds: &mut Bounds) {
    unsafe {
        let mut low = _mm_setr_ps(bounds[0], bounds[1], bounds[2], 0.0);
        let mut high = _mm_setr_ps(bounds[3], bounds[4], bounds[5], 0.0);
        for cube in (from..to).step_by(CUBE) {
            let [begin, end] = *((cube + 0x30) as *const [usize; 2]);
            for vertex in (begin..end).step_by(VERTEX) {
                let v = _mm_loadu_ps(vertex as *const f32);
                low = _mm_min_ps(low, v);
                high = _mm_max_ps(high, v);
            }
        }
        let mut out = [[0f32; 4]; 2];
        _mm_storeu_ps(out[0].as_mut_ptr(), low);
        _mm_storeu_ps(out[1].as_mut_ptr(), high);
        bounds[..3].copy_from_slice(&out[0][..3]);
        bounds[3..].copy_from_slice(&out[1][..3]);
    }
}

impl Model {
    /// Mide lo nuevo. Si falta algo de lo que había, empieza de cero.
    ///
    /// # Safety
    /// `now` son las piezas de un modelo del juego que no cambia mientras tanto.
    unsafe fn grow(&mut self, now: &[usize]) -> Bounds {
        let cubes = |part: usize| unsafe { *((part + 0xD8) as *const [usize; 2]) };
        // Lo normal es que lo de antes siga igual: se comprueba de una pasada.
        let mut changed = false;
        let kept = self.parts.len() <= now.len()
            && self.parts.iter().zip(now).all(|(old, part)| {
                let [from, to] = cubes(*part);
                changed |= from != old[1] || to != old[2];
                old[0] == *part && to - from >= old[2] - old[1]
            });
        if !kept {
            self.parts.clear();
            self.bounds = EMPTY;
        }
        let first = if changed { 0 } else { self.parts.len() };
        for (i, part) in now.iter().enumerate().skip(first) {
            let [from, to] = cubes(*part);
            let fresh = [*part, from, to];
            match self.parts.get_mut(i) {
                Some(old) if *old == fresh => continue,
                Some(old) => *old = fresh,
                None => self.parts.push(fresh),
            }
            unsafe { measure(from, to, &mut self.bounds) };
        }
        self.bounds
    }
}

unsafe extern "system" fn bounds(model: *const [usize; 2], out: *mut Bounds) -> *mut Bounds {
    unsafe {
        let real = || REAL.get::<unsafe extern "system" fn(*const [usize; 2], *mut Bounds) -> *mut Bounds>()(model, out);
        let [from, to] = *model.byte_add(0x38);
        let n = (to - from) / 8;
        if n < FEW || !crate::active() {
            return real();
        }
        let Ok(mut all) = MODELS.try_lock() else { return real() };
        let now = crate::now();
        all.retain(|m| now - m.used < LIFE);
        let i = all.iter().position(|m| m.at == model as usize).unwrap_or_else(|| {
            all.push(Model { at: model as usize, parts: Vec::with_capacity(1024), bounds: EMPTY, used: now });
            all.len() - 1
        });
        all[i].used = now;
        let ours = all[i].grow(std::slice::from_raw_parts(from as *const usize, n));
        #[cfg(feature = "dev")]
        {
            use std::sync::atomic::Ordering;
            CHECKED[0].fetch_add(1, Ordering::Relaxed);
            if CHECK.load(Ordering::Relaxed) {
                real();
                if (*out).map(f32::to_bits) != ours.map(f32::to_bits) {
                    CHECKED[1].fetch_add(1, Ordering::Relaxed);
                }
                return out;
            }
        }
        *out = ours;
        out
    }
}

/// En las pruebas, compara cada medida con la del juego.
#[cfg(feature = "dev")]
pub static CHECK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn install(base: usize, at: u32) {
    match unsafe { inline::install((base + at as usize) as *const u8, bounds as *const (), &REAL) } {
        Ok(()) => info!("entrada de jugadores sin tirones: lista"),
        Err(e) => warning!("entrada de jugadores: {e:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Una pieza como las del juego, con cubos de 24 vértices.
    fn part(cubes: usize, seed: f32) -> (Box<[usize]>, Box<[u8]>, Vec<Box<[f32]>>) {
        let vertices: Vec<Box<[f32]>> = (0..cubes).map(|c| (0..24 * 5).map(|i| ((i * 7 + c * 13) as f32 * 0.37 + seed).sin() * 40.0).collect()).collect();
        let mut list = vec![0u8; cubes * CUBE].into_boxed_slice();
        for (c, v) in vertices.iter().enumerate() {
            let at = v.as_ptr() as usize;
            list[c * CUBE + 0x30..c * CUBE + 0x38].copy_from_slice(&at.to_le_bytes());
            list[c * CUBE + 0x38..c * CUBE + 0x40].copy_from_slice(&(at + v.len() * 4).to_le_bytes());
        }
        let mut p = vec![0usize; 0x20].into_boxed_slice();
        (p[0x1B], p[0x1C]) = (list.as_ptr() as usize, list.as_ptr() as usize + list.len());
        (p, list, vertices)
    }

    fn whole(parts: &[usize]) -> Bounds {
        let mut all = EMPTY;
        for p in parts {
            let [from, to] = unsafe { *((p + 0xD8) as *const [usize; 2]) };
            unsafe { measure(from, to, &mut all) };
        }
        all
    }

    #[test]
    fn measuring_only_what_is_new_gives_the_same() {
        let parts: Vec<_> = (0..60).map(|i| part(i % 4, i as f32 * 1.7)).collect();
        let at: Vec<usize> = parts.iter().map(|p| p.0.as_ptr() as usize).collect();
        let mut m = Model { at: 0, parts: Vec::new(), bounds: EMPTY, used: 0.0 };
        for n in 0..=at.len() {
            assert_eq!(unsafe { m.grow(&at[..n]) }, whole(&at[..n]), "con {n} piezas");
        }
        // Un vértice conocido en cada esquina.
        let (mut low, mut high) = ([f32::MAX; 3], [f32::MIN; 3]);
        for v in parts.iter().flat_map(|p| p.2.iter()).flat_map(|c| c.chunks(5)) {
            for k in 0..3 {
                (low[k], high[k]) = (low[k].min(v[k]), high[k].max(v[k]));
            }
        }
        assert_eq!(m.bounds, [low[0], low[1], low[2], high[0], high[1], high[2]]);
        // Otro modelo en el mismo sitio, con menos piezas u otras distintas.
        assert_eq!(unsafe { m.grow(&at[..7]) }, whole(&at[..7]));
        let other: Vec<usize> = at.iter().rev().copied().collect();
        assert_eq!(unsafe { m.grow(&other[..40]) }, whole(&other[..40]));
    }

    #[test]
    fn a_part_that_grows_is_measured_again() {
        let (mut p, list, _keep) = part(3, 2.0);
        let end = p[0x1C];
        p[0x1C] = list.as_ptr() as usize + CUBE;
        let at = [p.as_ptr() as usize];
        let mut m = Model { at: 0, parts: Vec::new(), bounds: EMPTY, used: 0.0 };
        assert_eq!(unsafe { m.grow(&at) }, whole(&at));
        p[0x1C] = end;
        assert_eq!(unsafe { m.grow(&at) }, whole(&at));
    }
}
