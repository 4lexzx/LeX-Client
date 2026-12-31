//! Una funda tallada en relieve y ceñida al brazo: lo que llevan los guanteletes.

use super::*;
use crate::craft::P2;

/// Dónde cae un punto alrededor del brazo `k`: en qué cara (0 fuera, 1 delante, 2 detrás, 3
/// hacia el cuerpo), lo corrido a lo ancho y lo que se aparta del eje.
pub fn around(k: f32, [x, _, z]: V3) -> (u8, f32, f32) {
    let x = x * k - ARM;
    if x.abs() >= z.abs() { (if x > 0.0 { 0 } else { 3 }, z, x.abs()) } else { (if z < 0.0 { 1 } else { 2 }, x, z.abs()) }
}
/// Talla la funda entre dos alturas. `raised` dice cuántos cuartos sobresale de la piel cada
/// punto: 0, al ras; con menos, una junta que solo se pinta; −1, nada. `f` recibe la cara, el
/// punto, hacia dónde mira y la luz del relieve.
pub fn carve(b: &mut Bone, k: f32, [low, high]: P2, raised: impl Fn(u8, f32, f32) -> f32 + Copy + Send + Sync + 'static, f: impl Fn(u8, P2, Face, f32) -> Rgba + Send + Sync + 'static) {
    // Un pelo por fuera de la capa de la skin.
    b.scales(1.022);
    let what = move |p: V3| {
        let ((side, u, out), y) = (around(k, p), p[1]);
        let n = raised(side, u, y);
        if out < 2.0 && (11.75..24.25).contains(&y) {
            Bit::Core
        } else if y > low && y < high && n > -0.9 && out < 2.26 + n.max(0.0) * 0.25 {
            Bit::Full
        } else {
            Bit::Air
        }
    };
    let [a, e] = [k * (ARM - 3.5), k * (ARM + 3.5)];
    voxels(b, [[a.min(e), 11.25, -3.5], [a.max(e), 24.75, 3.5]], 0.25, what, move |p, face| {
        let ((side, u, _), y) = (around(k, p), p[1]);
        let here = raised(side, u, y);
        // Arriba de cada escalón, un canto claro; debajo o al lado de otro, sombra.
        let step = |h: f32| -> f32 { if h < here - 0.1 { 1.0 } else if h > here + 0.1 { -1.0 } else { 0.0 } };
        let (up, down) = (step(raised(side, u, y + 0.16)), step(raised(side, u, y - 0.16)));
        let flank = step(raised(side, u - 0.16, y)).min(step(raised(side, u + 0.16, y)));
        f(side, [u, y], face, up * 0.32 - down.max(0.0) * 0.12 + flank.min(0.0) * 0.14)
    });
}
/// El brillo de una plancha: una franja clara a un lado y el otro en sombra, y la luz de cada
/// cara. `u`, a lo ancho; `wide`, medio ancho de la plancha.
pub fn polish(face: Face, u: f32, wide: f32) -> f32 {
    let x = u / wide;
    match face {
        Face::Up => 0.34,
        Face::Down => -0.36,
        _ => (1.0 - (x + 0.42).abs() * 2.6).max(0.0) * 0.3 - (x - 0.45).max(0.0) * 0.34,
    }
}
