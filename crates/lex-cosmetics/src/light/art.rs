//! Dibujos de luz que valen para muchas cosas: rayos, halos y aros. Todos se apagan antes de
//! llegar al borde.

use crate::craft::{P2, jagged, near};
use crate::formula::{M, abs, clamp, floor, life, rest, sin};
use crate::model::Rgba;
use crate::paint::{chance, mix, rgb};

/// De 0 a 1 con las puntas suaves.
pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Una campana de ese ancho.
pub fn bell(x: f32, wide: f32) -> f32 {
    (-(x / wide).powi(2)).exp()
}
/// Un color con esa fuerza, de 0 a 1.
pub fn shining(c: Rgba, much: f32) -> Rgba {
    [c[0], c[1], c[2], (much.clamp(0.0, 1.0) * 255.0).round() as u8]
}
/// Un color que se quema hacia el blanco cuanto más `hot`.
pub fn burnt(color: u32, hot: f32, much: f32) -> Rgba {
    shining(mix(rgb(color), rgb(0xFFFFFF), hot.clamp(0.0, 1.0)), much)
}

/// Un dibujo que corre a lo largo de una cinta, guardado en varios niveles de brillo, uno
/// debajo de otro: del más vivo al más flojo y, detrás, los apagados del todo. Cada tramo
/// lleva el suyo, y así las puntas se pierden sin que se vea dónde acaban; bajándolos todos
/// a la vez, la cinta se apaga desde la punta.
#[derive(Clone, Copy)]
pub struct Levels {
    pub lit: usize,
    pub dark: usize,
}
impl Levels {
    pub const fn rows(self) -> usize {
        self.lit + self.dark
    }
    /// A qué altura de su nivel cae (0 abajo, 1 arriba) y cuánto alumbra ese nivel.
    pub fn at(self, v: f32) -> (f32, f32) {
        let row = v * self.rows() as f32;
        (1.0 - row.fract(), ease(1.0 - row.floor() / self.lit as f32))
    }
    /// La parte del dibujo que lleva un tramo: de `u0` a `u1`, en el nivel de lo que alumbra.
    pub fn strip(self, u0: f32, u1: f32, much: f32) -> [f32; 4] {
        let l = ((1.0 - much.clamp(0.0, 1.0)) * self.lit as f32).round();
        [u0, l / self.rows() as f32, u1, (l + 1.0) / self.rows() as f32]
    }
    /// Lo que hay que correr el dibujo hacia abajo para que solo alumbre hasta ahí, de 0 a 1.
    /// Hacen falta tantos apagados como encendidos.
    pub fn fades(self, much: impl Into<M>) -> M {
        debug_assert!(self.dark >= self.lit);
        floor((1.0 - clamp(much, 0.0, 1.0)) * self.lit as f32 + 0.5) * (1.0 / self.rows() as f32)
    }
}

/// Manchas suaves a lo ancho, `n` en cada vuelta del dibujo.
pub fn patches(u: f32, n: i32, seed: u32) -> f32 {
    crate::auras::loopy(0.0, u * n as f32, n, seed)
}

/// Un número de 0 a 1 que cambia a saltos, `rate` veces por segundo: con él lo que parpadea
/// sale cada vez en un sitio.
pub fn dice(rate: f32, seed: f32) -> M {
    rest(abs(sin(floor(life() * rate) * 97.3 + seed)) * 43.7, 1.0)
}

/// Un rayo: el tronco y sus ramas, y lo gordo que es cada uno al empezar y al acabar.
struct Bolt {
    lines: Vec<(Vec<P2>, [f32; 2])>,
    pointed: bool,
}

impl Bolt {
    /// Baja quebrándose por el centro de una cara de `wide` × `long`.
    fn new([wide, long]: [f32; 2], pointed: bool, seed: u32) -> Bolt {
        let (top, end) = (long * if pointed { 0.47 } else { 0.5 }, long * if pointed { -0.47 } else { -0.5 });
        let trunk = jagged([0.0, top], [0.0, end], wide * 0.17, 4, seed);
        let mut lines = vec![(trunk.clone(), [1.0, 1.0])];
        for i in 0..4 {
            let c = |j: i32| chance(j, i, seed ^ 57);
            let from = trunk[((0.12 + c(0) * 0.62) * trunk.len() as f32) as usize];
            let side = if (i as u32 + seed) % 2 == 0 { 1.0 } else { -1.0 };
            let far = long * (0.09 + c(1) * 0.13);
            let to = [(from[0] + side * wide * (0.14 + c(2) * 0.16)).clamp(wide * -0.4, wide * 0.4), from[1] - far];
            lines.push((jagged(from, to, far * 0.16, 3, seed + 90 + i as u32), [0.72, 0.1]));
        }
        Bolt { lines, pointed }
    }
    /// Lo que alumbra en un punto: el centro, fino, y su resplandor.
    fn at(&self, p: P2, core: f32) -> [f32; 2] {
        let mut out = [0.0f32; 2];
        for (i, (line, [a, b])) in self.lines.iter().enumerate() {
            let (d, t) = near(line, p);
            let thick = a + (b - a) * t;
            // Suelto, acaba en punta por los dos lados.
            let thick = thick * if self.pointed && i == 0 { (t * (1.0 - t) * 4.0).max(0.0).powf(0.45).max(0.12) } else { 1.0 };
            out[0] = out[0].max(bell(d, core * thick));
            out[1] = out[1].max((bell(d, core * thick * 3.4) * 0.5 + bell(d, core * (thick * 7.0 + 1.0)) * 0.22) * (0.4 + thick * 0.6));
        }
        out
    }
}

/// `n` rayos distintos, uno al lado de otro, para caras de `size`: blancos por dentro y, a su
/// alrededor, un resplandor de ese color. `core`: lo gordos que son. `pointed`: sueltos, en
/// punta por los dos lados; si no, salen de la nada por arriba y dan en algo por abajo.
pub fn bolts(n: usize, size: [f32; 2], core: f32, color: u32, pointed: bool, seed: u32) -> impl Fn(f32, f32) -> Rgba + Send + Sync + 'static {
    let all: Vec<Bolt> = (0..n).map(|i| Bolt::new(size, pointed, seed + i as u32 * 131)).collect();
    move |u, v| {
        let i = ((u * n as f32) as usize).min(n - 1);
        let x = u * n as f32 - i as f32 - 0.5;
        let [hot, halo] = all[i].at([x * size[0], (0.5 - v) * size[1]], core);
        let ends = if pointed { ease(v * 16.0) * ease((1.0 - v) * 16.0) } else { ease(v * 3.0) };
        burnt(color, hot * 1.15, (hot + halo) * ease((0.5 - x.abs()) * 7.0) * ends)
    }
}
/// La parte del dibujo que lleva el rayo `i` de `n`.
pub fn cell(i: usize, n: usize) -> [f32; 4] {
    [i as f32 / n as f32, 0.0, (i + 1) as f32 / n as f32, 1.0]
}

/// Un resplandor redondo que se apaga hacia fuera.
pub fn halo(color: u32) -> impl Fn(f32, f32) -> Rgba + Send + Sync + 'static {
    move |u, v| {
        let r = (u - 0.5).hypot(v - 0.5) * 2.0;
        let heart = bell(r, 0.2);
        burnt(color, heart, ((1.0 - r).max(0.0).powi(2) * 0.5 + heart * 0.6) * ease((1.0 - r) * 4.0))
    }
}
/// Un aro fino, algo quebrado, con la luz que deja por dentro: para las ondas.
pub fn shock(color: u32, seed: u32) -> impl Fn(f32, f32) -> Rgba + Send + Sync + 'static {
    move |u, v| {
        let (x, y) = (u * 2.0 - 1.0, v * 2.0 - 1.0);
        let (r, a) = (x.hypot(y), y.atan2(x) / std::f32::consts::TAU + 0.5);
        // El borde tiembla: la vuelta se cierra sin que se note.
        let rough = |n: i32, s: u32| {
            let (i, t) = ((a * n as f32).floor(), ease((a * n as f32).fract()));
            let c = |k: i32| chance((i as i32 + k).rem_euclid(n), 1, seed + s);
            c(0) + (c(1) - c(0)) * t - 0.5
        };
        let d = r - 0.84 - rough(26, 0) * 0.05 - rough(61, 9) * 0.03;
        let hot = bell(d, 0.018);
        let inside = if d < 0.0 { ease(1.0 + d * 1.9) * 0.24 } else { 0.0 };
        burnt(color, hot, (hot + bell(d, 0.07) * 0.5 + inside) * ease((1.0 - r) * 9.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nada llega al borde de su cara: no se ve dónde acaba la imagen.
    #[test]
    fn no_light_reaches_the_edge() {
        let (sky, loose, ball, ring) = (bolts(6, [6.0, 24.0], 0.2, 0x4FA8FF, false, 3), bolts(4, [3.0, 8.0], 0.12, 0x4FA8FF, true, 8), halo(0xFFFFFF), shock(0x4FA8FF, 2));
        for i in 0..=600 {
            let t = i as f32 / 600.0;
            for n in 0..=6 {
                assert!(sky(n as f32 / 6.0, t)[3] < 4 && loose((n as f32 / 4.0).min(1.0), t)[3] < 4, "{n} {t}");
            }
            assert!(sky(t, 0.0)[3] < 4 && loose(t, 0.0)[3] < 4 && loose(t, 1.0)[3] < 4);
            for p in [[t, 0.0], [t, 1.0], [0.0, t], [1.0, t]] {
                assert!(ball(p[0], p[1])[3] < 4 && ring(p[0], p[1])[3] < 4);
            }
        }
    }
    /// Una cinta entera alumbra del todo al principio y nada en la punta; a medias, se apaga en
    /// la mitad, y nunca da la vuelta al dibujo.
    #[test]
    fn a_ribbon_fades_from_its_end() {
        const FILM: Levels = Levels { lit: 14, dark: 14 };
        let much = |i: usize, down: f32| {
            let [_, v0, _, v1] = FILM.strip(0.0, 1.0, 1.0 - i as f32 / 14.0);
            assert!(v1 + down <= 1.0001);
            FILM.at((v0 + v1) / 2.0 + down).1
        };
        assert!(much(0, 0.0) > 0.99 && much(13, 0.0) < 0.05);
        let half = 7.0 / 28.0;
        assert!(much(0, half) > 0.4 && much(7, half) == 0.0 && much(13, half) == 0.0);
        assert!((0..14).all(|i| much(i, 0.5) == 0.0));
    }
    /// Cada uno tiene su centro encendido de arriba abajo.
    #[test]
    fn every_bolt_is_whole() {
        let f = bolts(5, [3.0, 9.0], 0.14, 0x4FA8FF, true, 21);
        for n in 0..5 {
            for y in 12..88 {
                let top = (0..200).map(|x| f((n as f32 + (x as f32 + 0.5) / 200.0) / 5.0, y as f32 / 100.0)[3]).max().unwrap();
                assert!(top > 120, "{n} a {y}: {top}");
            }
        }
    }
}
