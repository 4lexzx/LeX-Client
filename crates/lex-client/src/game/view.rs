//! Cuánto abarca la vista en cada momento. El juego la abre al correr y la
//! cierra con el arco o bajo el agua: eso no está en sus opciones, pero sí en
//! las matrices con las que dibuja el mundo.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL};

use super::memory::{each_chunk, read};

/// Dónde guarda el juego esas matrices: varias copias de cada fotograma.
static SPOTS: Mutex<Vec<usize>> = Mutex::new(Vec::new());
static SEARCHING: AtomicBool = AtomicBool::new(false);
/// Cuándo se puede volver a buscar, y cuánto se espera si no aparecen.
static NEXT: Mutex<(f64, f64)> = Mutex::new((0.0, 4.0));

/// Con menos copias que estas no se puede saber cuál es la de ahora.
const ENOUGH: usize = 6;

/// El ángulo de arriba abajo, en grados, si es la vista del mundo en una
/// pantalla así de ancha.
fn angle(m: &[f32; 16], wide: f32) -> Option<f32> {
    let (a, b) = (m[0], m[5]);
    let empty = [1, 2, 3, 4, 6, 7, 8, 9, 12, 13, 15].iter().all(|i| m[*i] == 0.0);
    // La mano y los muñecos de los menús tienen el fondo mucho más cerca.
    let far = m[11] == -1.0 && (m[10] + 1.0).abs() < 5e-5;
    (empty && far && a > 0.02 && (b / a / wide - 1.0).abs() < 2e-3).then(|| 2.0 * (1.0 / b).atan().to_degrees())
}

/// El valor que más se repite: las copias viejas se quedan atrás.
fn most(mut all: Vec<f32>) -> Option<f32> {
    all.sort_by(f32::total_cmp);
    let mut best = (0, 0.0);
    let mut from = 0;
    for i in 0..all.len() {
        while all[i] - all[from] > 0.02 {
            from += 1;
        }
        if i + 1 - from > best.0 {
            best = (i + 1 - from, all[i]);
        }
    }
    (best.0 > 0).then_some(best.1)
}

/// El campo de visión de verdad, en grados, para una pantalla de ese tamaño.
pub fn fov(size: [i32; 2], now: f64) -> Option<f32> {
    let wide = size[0] as f32 / size[1].max(1) as f32;
    let seen: Vec<f32> = SPOTS.lock().unwrap_or_else(|e| e.into_inner()).iter().filter_map(|at| angle(&read(*at)?, wide)).collect();
    if seen.len() < ENOUGH {
        search(wide, now);
    }
    most(seen)
}

fn search(wide: f32, now: f64) {
    let mut next = NEXT.lock().unwrap_or_else(|e| e.into_inner());
    if now < next.0 || SEARCHING.swap(true, Ordering::Relaxed) {
        return;
    }
    // Si no aparecen, cada vez se busca con menos frecuencia.
    *next = (now + next.1, (next.1 * 2.0).min(180.0));
    std::thread::spawn(move || {
        _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL) };
        let mut out = Vec::new();
        each_chunk(|base, words| {
            let low = |w: u64| f32::from_bits(w as u32);
            for (i, w) in words.windows(8).enumerate() {
                // Casi todo se descarta con dos números que tienen que ser cero.
                if w[1] == 0 && w[3] == 0 && w[0] >> 32 == 0 && w[2] as u32 == 0 && low(w[0]) > 0.02 {
                    let m = std::array::from_fn(|k| f32::from_bits((w[k / 2] >> (32 * (k % 2))) as u32));
                    if angle(&m, wide).is_some() {
                        out.push(base + i * 8);
                    }
                }
            }
            out.len() < 400
        });
        if out.len() >= ENOUGH {
            NEXT.lock().unwrap_or_else(|e| e.into_inner()).1 = 4.0;
        }
        *SPOTS.lock().unwrap_or_else(|e| e.into_inner()) = out;
        SEARCHING.store(false, Ordering::Relaxed);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La que usa el juego.
    fn view(fov: f32, wide: f32, near: f32, far: f32) -> [f32; 16] {
        let b = 1.0 / (fov.to_radians() / 2.0).tan();
        let mut m = [0.0; 16];
        (m[0], m[5], m[10], m[11], m[14]) = (b / wide, b, -far / (far - near), -1.0, -near * far / (far - near));
        m
    }

    #[test]
    fn only_the_view_of_the_world_counts() {
        let wide = 1920.0 / 1009.0;
        let seen = angle(&view(99.572, wide, 0.025, 2500.0), wide).unwrap();
        assert!((seen - 99.572).abs() < 0.01, "{seen}");
        // La mano, los menús y una textura de otra forma.
        assert_eq!(angle(&view(70.0, wide, 0.025, 96.0), wide), None);
        assert_eq!(angle(&view(75.0, wide, 0.1, 100.0), wide), None);
        assert_eq!(angle(&view(90.0, 1.0, 0.025, 2500.0), wide), None);
    }

    #[test]
    fn old_copies_do_not_win() {
        assert_eq!(most(vec![]), None);
        let mut all = vec![99.572; 20];
        all.extend([90.5; 30]);
        all.extend([91.0, 92.0, 93.0, 70.0]);
        assert_eq!(most(all), Some(90.5));
    }
}
