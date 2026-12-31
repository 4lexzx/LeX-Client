//! Capas con relieve: un dibujo sobre la tela y, encima, figuras talladas en cubitos que
//! sobresalen. Se reparten entre las ocho tiras de siempre, así que ondean igual.
//!
//! Se dibujan como se ven por detrás: `x` hacia la derecha de quien mira (la tela va de −5 a
//! 5), `y` la altura (24 en los hombros, 8 en el bajo) y `z` hacia quien mira, desde la tela.

use std::sync::Arc;

use super::{STRIPS, chain};
use crate::carve::{Dot, Grid, Hit, Kind, Shape};
use crate::craft::P2;
use crate::forge::{Bit, Skinned, voxels_with};
use crate::model::{Face, Model, Rgba, V3};
use crate::paint::{CLEAR, chance, mix, rgb};

/// Píxeles por unidad, y el lado de un cubito.
pub const GRAIN: f32 = 8.0;
const CELL: f32 = 0.25;
/// La cara de fuera de la tela, en el cuerpo, y lo que tiene de gruesa.
const BACK: f32 = 2.75;
const THICK: f32 = 0.5;
/// Las casillas vacías que se admiten en una lámina.
const SPARE: i32 = 220;

pub struct Scene {
    shapes: Vec<Shape>,
}

/// La tela, solo donde se diga: para los bajos recortados.
pub fn cut(whole: impl Fn(P2) -> bool + Send + Sync + 'static, ground: impl Fn(P2, f32) -> Rgba + Send + Sync + 'static) -> Scene {
    let on = move |v: V3| Hit { on: v[0].abs() < 5.0 && v[1] < 24.0 && whole([v[0], v[1]]), ..Hit::default() };
    let look = move |d: &Dot| match d.face {
        Face::North => mix(ground([0.0, d.y], 0.0), [9, 9, 12, 255], 0.8),
        _ => ground([d.x, d.y], d.time),
    };
    Scene { shapes: vec![Shape::new([-5.0, 6.0, -THICK], [5.0, 24.0, 0.0], on, look)] }
}

impl Scene {
    /// El dibujo de la tela cambia con el tiempo.
    pub fn alive(mut self) -> Scene {
        self.shapes = self.shapes.into_iter().map(Shape::lit).collect();
        self
    }
    /// Pone figuras encima, las últimas por delante.
    pub fn with(mut self, shapes: impl IntoIterator<Item = Shape>) -> Scene {
        self.shapes.extend(shapes);
        self
    }
    /// La reparte entre las tiras.
    pub fn sew(self) -> Model {
        let mut m = chain();
        // Lo de encima no entra en la tela, pero lo que asoma por los lados es igual de grueso.
        let grid = Arc::new(Grid::fill(CELL, 0.5, &self.shapes, |p, taken| p[2] > 0.0 || (!taken && p[2] > -THICK)));
        let shapes = Arc::new(self.shapes);
        let Some([low, high]) = grid.area() else { return m };
        // Lo que se dibuja mira al revés que el cuerpo: lo que va a la derecha de quien la ve
        // está en el lado derecho de quien la lleva.
        let seen = |p: V3| [-p[0], p[1], p[2] - BACK];
        for i in 0..STRIPS {
            // La primera lleva lo que asoma por arriba y la última, lo que cuelga.
            let top = if i == 0 { high[1] } else { 24.0 - 2.0 * i as f32 };
            let end = if i == STRIPS - 1 { low[1] } else { 22.0 - 2.0 * i as f32 };
            if top <= end {
                continue;
            }
            // Un cubito más por abajo, para que no se abra al doblarse, y otro a cada lado
            // que no se ve: así no se nota dónde acaba una tira y empieza otra.
            let own = end - if i == STRIPS - 1 { 0.0 } else { CELL };
            let area = [[-high[0], own - CELL, low[2] + BACK], [-low[0], top + CELL, high[2] + BACK]];
            for kind in [Kind::Still, Kind::Light] {
                let what = |p: V3| match grid.of(seen(p)) {
                    0 => Bit::Air,
                    n if shapes[n - 1].kind() == kind && (own..top).contains(&p[1]) => Bit::Full,
                    _ => Bit::Core,
                };
                let (grid, shapes) = (grid.clone(), shapes.clone());
                let skin: Skinned = Arc::new(move |p, face, time| {
                    let q = seen(p);
                    let Some(s) = grid.of(q).checked_sub(1).and_then(|n| shapes.get(n)) else { return CLEAR };
                    let face = match face {
                        Face::East => Face::West,
                        Face::West => Face::East,
                        other => other,
                    };
                    s.look(q, face, time)
                });
                voxels_with(&mut m.bones[i], area, CELL, SPARE, &what, kind == Kind::Light, skin);
            }
        }
        m
    }
}

/// La trama de 4×4 con la que se funden dos tonos, de −0.5 a 0.5.
pub fn mesh(p: P2) -> f32 {
    const ORDER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
    let q = |v: f32| (v * GRAIN).floor().rem_euclid(4.0) as usize;
    (f32::from(ORDER[q(p[1])][q(p[0])]) + 0.5) / 16.0 - 0.5
}
/// Los colores repartidos de 0 a 1, fundidos con trama.
pub fn fade(colors: &[u32], t: f32, p: P2) -> Rgba {
    let last = colors.len() - 1;
    let at = t.clamp(0.0, 1.0) * last as f32 + mesh(p) * 0.7;
    rgb(colors[(at.round().max(0.0) as usize).min(last)])
}
/// Pone un color por encima, con esa fuerza y a base de trama: o está o no está.
pub fn dust(base: Rgba, color: u32, much: f32, p: P2) -> Rgba {
    if much > mesh(p) + 0.5 { rgb(color) } else { base }
}
/// El píxel en el que cae, y uno al azar para él.
pub fn pixel(p: P2) -> [i32; 2] {
    p.map(|v| (v * GRAIN).floor() as i32)
}
pub fn random(p: P2, seed: u32) -> f32 {
    let [x, y] = pixel(p);
    chance(x, y, seed)
}
/// Estrellas: unas pocas grandes, en cruz, y muchas de un píxel que titilan.
pub fn stars(base: Rgba, p: P2, much: f32, seed: u32, time: f32) -> Rgba {
    let [x, y] = pixel(p);
    let one = chance(x, y, seed);
    if one < much {
        let blink = ((time + one / much) * std::f32::consts::TAU).sin();
        return rgb(if blink > 0.4 { 0xFFFFFF } else if blink > -0.5 { 0xBFD0FF } else { 0x7385C4 });
    }
    // De las grandes, como mucho una por cuadro de 14 píxeles.
    let (i, j) = (x.div_euclid(14), y.div_euclid(14));
    if chance(i, j, seed ^ 0x55) < much * 22.0 {
        let at = [i * 14 + 3 + (chance(i, j, seed ^ 1) * 8.0) as i32, j * 14 + 3 + (chance(i, j, seed ^ 2) * 8.0) as i32];
        let (dx, dy) = ((x - at[0]).abs(), (y - at[1]).abs());
        let arm = if ((time + chance(i, j, seed ^ 3)) * std::f32::consts::TAU).sin() > 0.0 { 2 } else { 1 };
        if dx + dy == 0 {
            return rgb(0xFFFFFF);
        }
        if dx * dy == 0 && dx + dy <= arm {
            return rgb(if dx + dy == 1 { 0xDCE6FF } else { 0x8C9DDC });
        }
    }
    base
}
/// Una luna: su sitio, su radio, sus seis tonos del más claro al más oscuro y sus cráteres,
/// cada uno con su sitio y su radio. Fuera de ella deja un cerco de luz.
pub struct Moon {
    pub at: P2,
    pub r: f32,
    pub tones: [u32; 4],
    pub halo: u32,
}
impl Moon {
    pub fn over(&self, base: Rgba, p: P2) -> Rgba {
        let (x, y) = (p[0] - self.at[0], p[1] - self.at[1]);
        let d = x.hypot(y);
        if d > self.r {
            let near = 1.0 - (d - self.r) / (self.r * 0.55);
            return dust(base, self.halo, near.max(0.0) * 0.55, p);
        }
        // La luz le da de arriba a la izquierda.
        let mut t = 0.3 + (x - y) / self.r * 0.26 + (d / self.r).powi(4) * 0.22;
        for (cx, cy, cr) in [(-0.36, 0.3, 0.2), (0.26, -0.14, 0.26), (-0.12, -0.52, 0.15), (0.42, 0.44, 0.13), (-0.6, -0.16, 0.12), (0.1, 0.66, 0.1), (0.58, -0.5, 0.11)] {
            let (dx, dy) = (x / self.r - cx, y / self.r - cy);
            let far = dx.hypot(dy) / cr;
            if far < 1.0 {
                t += 0.3 + (dx - dy) / cr * -0.14;
            } else if far < 1.3 && dx > dy {
                t -= 0.16;
            }
        }
        fade(&self.tones, t, p)
    }
}

/// Bolas juntas: una nube, la copa de un árbol, espuma. Cada una con su sitio y su radio;
/// `tall`, lo que sobresale según lo que falta para el borde. Al pintar, `t` va de 0 en el
/// borde de su bola a 1 en el centro y `d` es hacia dónde cae ese punto desde él, en vueltas
/// (0.25, arriba).
pub fn puffs(all: Vec<[f32; 3]>, z: f32, tall: impl Fn(f32) -> f32 + Send + Sync + 'static, coat: impl Fn(&Dot) -> Rgba + Send + Sync + 'static) -> Shape {
    let (mut low, mut high) = ([f32::MAX, f32::MAX, 0.0], [f32::MIN, f32::MIN, z + 3.0]);
    for [x, y, r] in &all {
        low = [low[0].min(x - r), low[1].min(y - r), 0.0];
        high = [high[0].max(x + r), high[1].max(y + r), high[2]];
    }
    Shape::new(
        low,
        high,
        move |v| {
            let mut best = Hit { far: f32::MIN, ..Hit::default() };
            for [x, y, r] in &all {
                let (dx, dy) = (v[0] - x, v[1] - y);
                let far = r - dx.hypot(dy);
                if far > best.far {
                    best = Hit { on: far > 0.0, far, t: far / r, d: (dy.atan2(dx) / std::f32::consts::TAU).rem_euclid(1.0) };
                }
            }
            best.on &= v[2] > 0.0 && v[2] <= z + tall(best.far.max(0.0));
            best
        },
        coat,
    )
}
/// Todo lo que queda por debajo de una línea: montes, olas, nieve. Al pintar, `far` es lo que
/// queda por encima del punto hasta ella.
pub fn below(from: f32, to: f32, floor: impl Fn(f32) -> f32 + Send + Sync + 'static, line: impl Fn(f32) -> f32 + Send + Sync + 'static, tall: impl Fn(P2, f32) -> f32 + Send + Sync + 'static, coat: impl Fn(&Dot) -> Rgba + Send + Sync + 'static) -> Shape {
    let all = |i: i32| from + (to - from) * i as f32 / 64.0;
    let most = (0..=64).map(|i| line(all(i))).fold(f32::MIN, f32::max) + 0.5;
    let low = (0..=64).map(|i| floor(all(i))).fold(f32::MAX, f32::min) - 0.5;
    Shape::new(
        [from, low, 0.0],
        [to, most, 4.0],
        move |v| {
            let far = line(v[0]) - v[1];
            Hit { on: far > 0.0 && (from..=to).contains(&v[0]) && v[1] > floor(v[0]) && v[2] > 0.0 && v[2] <= tall([v[0], v[1]], far), far, t: (v[1] - low) / (most - low), d: v[0] }
        },
        coat,
    )
}
/// Un cuerpo largo que sigue una línea, medio hundido en la tela: cada punto con su sitio y
/// su medio ancho. Al pintar, `t` va de −1 a 1 de un costado al otro (−1, el de la derecha
/// según avanza) y `d` es lo recorrido.
pub fn snake(line: Vec<(V3, f32)>, coat: impl Fn(&Dot) -> Rgba + Send + Sync + 'static) -> Shape {
    let (mut low, mut high) = ([f32::MAX; 3], [f32::MIN; 3]);
    for (p, r) in &line {
        for k in 0..3 {
            (low[k], high[k]) = (low[k].min(p[k] - r), high[k].max(p[k] + r));
        }
    }
    Shape::new(low, high, move |v| along(&line, v), coat)
}
fn along(line: &[(V3, f32)], v: V3) -> Hit {
    let (mut best, mut from) = (Hit { far: f32::MIN, ..Hit::default() }, 0.0);
    for w in line.windows(2) {
        let ((a, r0), (b, r1)) = (w[0], w[1]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = dx.hypot(dy).max(1e-4);
        let (px, py) = (v[0] - a[0], v[1] - a[1]);
        let t = ((px * dx + py * dy) / (l * l)).clamp(0.0, 1.0);
        let r = r0 + (r1 - r0) * t;
        let gap = (px - dx * t).hypot(py - dy * t);
        let deep = v[2] - (a[2] + (b[2] - a[2]) * t);
        let far = r - gap.hypot(deep);
        if far > best.far {
            let side = (dx * py - dy * px) / l / r.max(1e-3);
            best = Hit { on: far > 0.0, far, t: side.clamp(-1.0, 1.0), d: from + l * t };
        }
        from += l;
    }
    best
}
/// Una hilera de púas a un lado de esa línea: `side` 1 a la izquierda según avanza, −1 a la
/// derecha. `tall`, lo que miden, y `each`, lo que hay de una a otra. Al pintar, `t` va de la
/// raíz a la punta.
pub fn crest(line: Vec<(V3, f32)>, side: f32, tall: f32, each: f32, coat: impl Fn(&Dot) -> Rgba + Send + Sync + 'static) -> Shape {
    let (mut low, mut high) = ([f32::MAX; 3], [f32::MIN; 3]);
    for (p, r) in &line {
        for k in 0..3 {
            (low[k], high[k]) = (low[k].min(p[k] - r - tall), high[k].max(p[k] + r + tall));
        }
    }
    let total: f32 = line.windows(2).map(|w| (w[1].0[0] - w[0].0[0]).hypot(w[1].0[1] - w[0].0[1])).sum();
    Shape::new(
        low,
        high,
        move |v| {
            let mut from = 0.0;
            let mut best = Hit { far: f32::MIN, ..Hit::default() };
            for w in line.windows(2) {
                let ((a, r0), (b, r1)) = (w[0], w[1]);
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let l = dx.hypot(dy).max(1e-4);
                let (px, py) = (v[0] - a[0], v[1] - a[1]);
                let t = (px * dx + py * dy) / (l * l);
                if (-0.02..=1.02).contains(&t) {
                    let r = r0 + (r1 - r0) * t;
                    let out = (dx * py - dy * px) / l * side - r * 0.7;
                    let d = from + l * t;
                    // Echadas hacia atrás, y más cortas hacia la cola.
                    let grown = tall * (0.45 + 0.55 * (d / total * std::f32::consts::PI).sin());
                    let saw = ((d + out * 0.5) / each).rem_euclid(1.0);
                    let far = grown * (1.0 - (saw * 2.0 - 1.0).abs() * 1.15) - out;
                    let deep = (v[2] - (a[2] + (b[2] - a[2]) * t)).abs();
                    if out > 0.0 && far > best.far {
                        best = Hit { on: far > 0.0 && deep < 0.3, far, t: (out / grown).clamp(0.0, 1.0), d };
                    }
                }
                from += l;
            }
            best
        },
        coat,
    )
}
/// Medio grueso: lo que sobresale una pieza lisa.
pub fn raised(z: f32) -> impl Fn(P2, f32) -> f32 + Send + Sync + 'static {
    move |_, _| z
}
/// Con el borde rebajado: `z` en el borde y `more` de ahí para dentro.
pub fn domed(z: f32, from: f32, more: f32) -> impl Fn(P2, f32) -> f32 + Send + Sync + 'static {
    move |_, far| if far < from { z } else { more }
}
