//! La talla de las armas y de las capas con relieve: figuras sueltas que se juntan en un solo
//! bloque de cubitos, para que unas tapen a otras y se hagan sombra.
//!
//! Las armas se dibujan de pie: `y` va del puño a la punta, `x` a lo ancho (el filo de hachas
//! y azadas mira hacia −x, que es donde está el enemigo) y `z` es el grueso.

use std::sync::Arc;

use crate::arms::{TIERS, Tier};
use crate::craft::{P2, inside, near};
use crate::forge::{long, minus};
use crate::model::{Face, Rgba, V3};
use crate::paint::{Ramp, chance};

/// Lo que se sabe de un punto respecto a una figura.
#[derive(Clone, Copy, Default)]
pub struct Hit {
    pub on: bool,
    /// Lo que le falta para el borde; con menos de 0, está fuera.
    pub far: f32,
    /// Por dónde va, de 0 a 1.
    pub t: f32,
    /// Lo recorrido, o la vuelta en las piezas de torno.
    pub d: f32,
}

/// Un punto al pintarlo, contado desde el sitio de su figura.
#[derive(Clone, Copy)]
pub struct Dot {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    /// El mismo, en el arma.
    pub at: V3,
    pub far: f32,
    pub t: f32,
    pub d: f32,
    pub face: Face,
    pub tier: &'static Tier,
    pub time: f32,
}

impl Dot {
    /// Si está en una de las dos caras grandes.
    pub fn front(&self) -> bool {
        matches!(self.face, Face::North | Face::South)
    }
    /// A lo ancho de la cara que se ve.
    pub fn across(&self) -> f32 {
        if matches!(self.face, Face::East | Face::West) { self.z } else { self.x }
    }
    /// Manchas de un píxel.
    pub fn grain(&self, much: f32, seed: u32) -> f32 {
        let q = |v: f32| (v * 4.0).floor() as i32;
        (chance(q(self.at[0]) + q(self.at[2]) * 31, q(self.at[1]), seed) - 0.5) * much
    }
    /// Las mismas, de un cubito entero.
    pub fn speck(&self, much: f32, seed: u32) -> f32 {
        let q = |v: f32| (v * 2.0 + 0.5).floor() as i32;
        (chance(q(self.at[0]) + q(self.at[2]) * 31, q(self.at[1]), seed) - 0.5) * much
    }
    /// Una hoja: canto claro, un lado con luz y el otro en sombra a cada lado de `ridge`.
    pub fn blade(&self, r: Ramp, ridge: f32) -> Rgba {
        let side = self.x - ridge;
        let tone = if self.far < 0.42 {
            0.95
        } else if self.far < 0.9 {
            if side < 0.0 { 0.8 } else { 0.62 }
        } else if side.abs() < 0.3 {
            0.86
        } else if side < 0.0 {
            0.6
        } else {
            0.4
        };
        // Un reflejo en diagonal, a trechos.
        let shine = if ((self.y * 0.62 + self.x) * 0.72).sin() > 0.86 && self.far > 0.42 { 0.2 } else { 0.0 };
        r.at(tone + shine + self.grain(0.07, 3) - if self.front() { 0.0 } else { 0.05 })
    }
    /// De qué está hecha la herramienta en este punto. Cada material tiene, además de su
    /// color, su dibujo: vetas, piedra picada, facetas…
    pub fn ore(&self) -> Ramp {
        let q = |v: f32, by: f32| (v / by).floor() as i32;
        let [x, y, z] = self.at;
        let cell = |by: f32, seed: u32| chance(q(x, by) + q(z, by) * 31, q(y, by), seed);
        let by = match self.tier.key {
            "wooden" if q(x + (y * 0.25).sin() * 0.5, 0.5).rem_euclid(3) == 0 => -1,
            "stone" => {
                let big = cell(1.0, 91);
                (if big < 0.24 { -1 } else if big > 0.82 { 1 } else { 0 }) - if cell(0.5, 92) < 0.1 { 2 } else { 0 }
            }
            "golden" if cell(0.5, 93) > 0.94 => 1,
            "diamond" if ((x + y) / 2.2).rem_euclid(1.0) < 0.3 => 1,
            "netherite" if cell(0.5, 94) > 0.94 => 2,
            _ => 0,
        };
        Ramp(std::array::from_fn(|i| self.tier.ramp.0[(i as i32 + by).clamp(0, 5) as usize]))
    }
    /// Una hoja de lo que sea la herramienta.
    pub fn metal(&self, ridge: f32) -> Rgba {
        self.blade(self.ore(), ridge)
    }
    /// Metal forjado de cualquier forma, con luz por arriba: la silueta tiene que empezar por
    /// su borde de arriba.
    pub fn forged(&self, r: Ramp) -> Rgba {
        let up = self.t < 0.5;
        let tone = match self.far {
            v if v < 0.42 => if up { 0.98 } else { 0.78 },
            v if v < 0.95 => if up { 0.7 } else { 0.36 },
            _ => 0.52,
        };
        let shine = if ((self.at[1] * 0.8 + self.at[0]) * 0.74).sin() > 0.87 && self.far > 0.42 { 0.2 } else { 0.0 };
        r.at(tone + shine + self.grain(0.07, 3) - if self.front() { 0.0 } else { 0.05 })
    }
    /// Un cuerno: anillos que se aclaran hacia la punta. `n`, cuántos.
    pub fn horn(&self, r: Ramp, n: f32) -> Rgba {
        let ring = (self.t * n).rem_euclid(1.0);
        let round = if self.far < 0.3 { -0.08 } else { 0.06 };
        r.at(0.44 + self.t * 0.44 + round + if ring < 0.24 { -0.18 } else if ring > 0.8 { 0.1 } else { 0.0 } + self.grain(0.08, 4))
    }
    /// Un metal liso: oro, hierro…
    pub fn plate(&self, r: Ramp, base: f32) -> Rgba {
        let shine = if ((self.at[1] * 0.9 - self.at[0] * 1.1) * 0.8).sin() > 0.8 { 0.22 } else { 0.0 };
        r.at(base + shine + self.grain(0.08, 5) + if self.far < 0.4 { 0.1 } else { 0.0 })
    }
    /// Una vuelta de cuero o de cuerda: `each`, lo alto de cada una.
    pub fn wrap(&self, r: Ramp, each: f32) -> Rgba {
        let u = ((self.y + self.across() * 0.45) / each).rem_euclid(1.0);
        r.at(if u < 0.2 { 0.1 } else if u < 0.45 { 0.72 } else if u < 0.8 { 0.54 } else { 0.36 } + self.grain(0.12, 7))
    }
    /// Escamas en filas: `size`, lo que mide cada una.
    pub fn scales(&self, r: Ramp, size: f32) -> Rgba {
        let across = if matches!(self.face, Face::East | Face::West) { self.at[2] } else { self.at[0] };
        let row = (self.at[1] / size).floor();
        let u = (across / size + row * 0.5).rem_euclid(1.0) - 0.5;
        let v = (self.at[1] / size).rem_euclid(1.0);
        let rim = v < 0.18 + u.abs() * u.abs() * 2.0;
        r.at(if rim { 0.14 } else { 0.38 + v * 0.36 - u.abs() * 0.18 } + self.speck(0.1, 9))
    }
}

/// De qué va una figura.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Lo que no cambia: en las armas, el metal de cada herramienta.
    Still,
    /// Lo que tiene luz propia.
    Light,
    /// Quita lo que haya.
    Hole,
}

type Here = Arc<dyn Fn(V3) -> Hit + Send + Sync>;
type Coat = Arc<dyn Fn(&Dot) -> Rgba + Send + Sync>;

/// Una figura: qué ocupa y cómo se pinta.
#[derive(Clone)]
pub struct Shape {
    low: V3,
    high: V3,
    here: Here,
    coat: Coat,
    kind: Kind,
    at: V3,
    turn: f32,
    side: f32,
}

impl Shape {
    pub fn new(low: V3, high: V3, here: impl Fn(V3) -> Hit + Send + Sync + 'static, coat: impl Fn(&Dot) -> Rgba + Send + Sync + 'static) -> Shape {
        Shape { low, high, here: Arc::new(here), coat: Arc::new(coat), kind: Kind::Still, at: [0.0; 3], turn: 0.0, side: 1.0 }
    }
    /// Tiene luz propia: va aparte, con sus momentos.
    pub fn lit(mut self) -> Shape {
        self.kind = Kind::Light;
        self
    }
    /// Un hueco.
    pub fn hole(mut self) -> Shape {
        self.kind = Kind::Hole;
        self
    }
    pub fn at(mut self, at: V3) -> Shape {
        self.at = at;
        self
    }
    /// Llevada con lo que tenga a otro sitio, y girada con él hacia la izquierda.
    pub fn set(mut self, at: V3, turn: f32) -> Shape {
        let (s, c) = turn.to_radians().sin_cos();
        let [x, y, z] = self.at;
        self.at = [at[0] + x * c - y * s, at[1] + x * s + y * c, at[2] + z];
        self.turn += turn;
        self
    }
    /// Girada `turn` grados sobre su sitio, hacia la izquierda.
    pub fn turned(mut self, turn: f32) -> Shape {
        self.turn = turn;
        self
    }
    /// Como en un espejo.
    pub fn mirrored(mut self) -> Shape {
        self.side = -self.side;
        self
    }
    /// Al otro lado del mango, como en un espejo.
    pub fn flipped(mut self) -> Shape {
        (self.at[0], self.turn, self.side) = (-self.at[0], -self.turn, -self.side);
        self
    }
    /// De un punto del arma al suyo.
    fn local(&self, p: V3) -> V3 {
        let v = minus(p, self.at);
        let (s, c) = self.turn.to_radians().sin_cos();
        [(v[0] * c + v[1] * s) * self.side, v[1] * c - v[0] * s, v[2]]
    }
    pub fn kind(&self) -> Kind {
        self.kind
    }
    /// Cómo se ve un punto suyo por esa cara, en ese momento.
    pub fn look(&self, p: V3, face: Face, time: f32) -> Rgba {
        let v = self.local(p);
        let h = (self.here)(v);
        let tier = &TIERS[(time * TIERS.len() as f32 + 0.5) as usize % TIERS.len()];
        (self.coat)(&Dot { x: v[0], y: v[1], z: v[2], at: p, far: h.far, t: h.t, d: h.d, face, tier, time })
    }
    /// La caja que ocupa, ya en su sitio.
    fn room(&self) -> [V3; 2] {
        let (s, c) = self.turn.to_radians().sin_cos();
        let mut out = [[f32::MAX; 3], [f32::MIN; 3]];
        for i in 0..8 {
            let p: V3 = std::array::from_fn(|k| if i >> k & 1 == 0 { self.low[k] } else { self.high[k] });
            let x = p[0] * self.side;
            let q = [self.at[0] + x * c - p[1] * s, self.at[1] + x * s + p[1] * c, self.at[2] + p[2]];
            for k in 0..3 {
                (out[0][k], out[1][k]) = (out[0][k].min(q[k]), out[1][k].max(q[k]));
            }
        }
        out
    }
}

/// Una silueta con cuerpo. `half`: medio grueso en un punto, según lo que le falta para el
/// borde.
pub fn flat(line: Vec<P2>, half: impl Fn(P2, f32) -> f32 + Send + Sync + 'static, coat: impl Fn(&Dot) -> Rgba + Send + Sync + 'static) -> Shape {
    let (mut low, mut high) = ([f32::MAX; 2], [f32::MIN; 2]);
    for p in &line {
        for k in 0..2 {
            (low[k], high[k]) = (low[k].min(p[k]), high[k].max(p[k]));
        }
    }
    let mut closed = line.clone();
    closed.push(line[0]);
    // Ninguna abulta más de esto.
    const MOST: f32 = 4.0;
    Shape::new(
        [low[0], low[1], -MOST],
        [high[0], high[1], MOST],
        move |v| {
            let p = [v[0], v[1]];
            let (d, t) = near(&closed, p);
            let far = if inside(&line, p) { d } else { -d };
            Hit { on: far > 0.0 && v[2].abs() <= half(p, far.max(0.0)), far, t, d: p[1] }
        },
        coat,
    )
}

/// Medio grueso de una hoja: fina en el filo y con cuerpo desde `from` unidades de él.
pub fn thin(from: f32) -> impl Fn(P2, f32) -> f32 + Send + Sync + 'static {
    move |_, far| if far < from { 0.3 } else { 0.8 }
}
/// Lo mismo, con tres gruesos.
pub fn thick(from: f32, more: f32) -> impl Fn(P2, f32) -> f32 + Send + Sync + 'static {
    move |_, far| if far < from { 0.3 } else if far < more { 0.8 } else { 1.3 }
}
/// Igual de gruesa por todas partes.
pub fn even(half: f32) -> impl Fn(P2, f32) -> f32 + Send + Sync + 'static {
    move |_, _| half
}

/// Una raya de ese medio ancho al principio y al final, que atraviesa `half` a cada lado: una
/// grieta, un nervio, un adorno.
pub fn stroke(line: Vec<P2>, wide: P2, half: f32, coat: impl Fn(&Dot) -> Rgba + Send + Sync + 'static) -> Shape {
    let most = wide[0].max(wide[1]);
    let (mut low, mut high) = ([f32::MAX; 2], [f32::MIN; 2]);
    for p in &line {
        for k in 0..2 {
            (low[k], high[k]) = (low[k].min(p[k] - most), high[k].max(p[k] + most));
        }
    }
    let total: f32 = line.windows(2).map(|w| crate::craft::len(crate::craft::sub(w[1], w[0]))).sum();
    Shape::new(
        [low[0], low[1], -half],
        [high[0], high[1], half],
        move |v| {
            let (d, t) = near(&line, [v[0], v[1]]);
            let far = wide[0] + (wide[1] - wide[0]) * t - d;
            Hit { on: far > 0.0 && v[2].abs() <= half, far, t, d: t * total }
        },
        coat,
    )
}

/// Algo redondo que sigue una línea, con un radio en cada punto. `squash`: cuánto se
/// aplasta (1, nada).
pub fn vein(line: Vec<(V3, f32)>, squash: f32, coat: impl Fn(&Dot) -> Rgba + Send + Sync + 'static) -> Shape {
    let (mut low, mut high) = ([f32::MAX; 3], [f32::MIN; 3]);
    for (p, r) in &line {
        for k in 0..3 {
            (low[k], high[k]) = (low[k].min(p[k] - r), high[k].max(p[k] + r));
        }
    }
    let steps: Vec<f32> = line.windows(2).map(|w| long(minus(w[1].0, w[0].0))).collect();
    let total: f32 = steps.iter().sum();
    Shape::new(
        low,
        high,
        move |v| {
            let (mut best, mut from) = (Hit { far: f32::MIN, ..Hit::default() }, 0.0);
            for (w, l) in line.windows(2).zip(&steps) {
                let ((a, r0), (b, r1)) = (w[0], w[1]);
                let (ab, av) = (minus(b, a), minus(v, a));
                let t = ((ab[0] * av[0] + ab[1] * av[1] + ab[2] * av[2]) / (l * l).max(1e-6)).clamp(0.0, 1.0);
                let gap = [av[0] - ab[0] * t, av[1] - ab[1] * t, (av[2] - ab[2] * t) * squash];
                let far = r0 + (r1 - r0) * t - long(gap);
                if far > best.far {
                    best = Hit { on: far > 0.0, far, t: (from + l * t) / total, d: from + l * t };
                }
                from += l;
            }
            best
        },
        coat,
    )
}

/// Una pieza de torno alrededor del eje del arma: `profile`, altura y radio de abajo arriba.
pub fn lathe(profile: Vec<P2>, coat: impl Fn(&Dot) -> Rgba + Send + Sync + 'static) -> Shape {
    let (y0, y1) = (profile[0][0], profile[profile.len() - 1][0]);
    let most = profile.iter().map(|p| p[1]).fold(0.0, f32::max);
    Shape::new(
        [-most, y0, -most],
        [most, y1, most],
        move |v| {
            let i = profile.windows(2).position(|w| v[1] <= w[1][0]).unwrap_or(profile.len() - 2);
            let ([a, ra], [b, rb]) = (profile[i], profile[i + 1]);
            let t = ((v[1] - a) / (b - a).max(1e-3)).clamp(0.0, 1.0);
            let far = ra + (rb - ra) * t - v[0].hypot(v[2]);
            Hit { on: far > 0.0 && (y0..=y1).contains(&v[1]), far, t: (v[1] - y0) / (y1 - y0), d: v[2].atan2(v[0]) / std::f32::consts::TAU }
        },
        coat,
    )
}
/// Una varilla entre dos alturas.
pub fn rod(from: f32, to: f32, r: f32, coat: impl Fn(&Dot) -> Rgba + Send + Sync + 'static) -> Shape {
    lathe(vec![[from, r], [to, r]], coat)
}
/// Una bola, quizá aplastada: sus tres radios.
pub fn ball(at: V3, r: V3, coat: impl Fn(&Dot) -> Rgba + Send + Sync + 'static) -> Shape {
    let least = r[0].min(r[1]).min(r[2]);
    Shape::new(
        r.map(|v| -v),
        r,
        move |v| {
            let l = long([v[0] / r[0], v[1] / r[1], v[2] / r[2]]);
            Hit { on: l < 1.0, far: (1.0 - l) * least, t: l, d: v[1] }
        },
        coat,
    )
    .at(at)
}
/// Una caja, con su centro en `at`.
pub fn block(at: V3, size: V3, coat: impl Fn(&Dot) -> Rgba + Send + Sync + 'static) -> Shape {
    let half = size.map(|v| v / 2.0);
    Shape::new(
        half.map(|v| -v),
        half,
        move |v| {
            let far = (0..3).map(|k| half[k] - v[k].abs()).fold(f32::MAX, f32::min);
            Hit { on: far > 0.0, far, t: v[1] / size[1] + 0.5, d: v[1] }
        },
        coat,
    )
    .at(at)
}
/// Un aro tumbado alrededor del eje, de radio `r` y grueso `w`.
pub fn hoop(at: V3, r: f32, w: f32, coat: impl Fn(&Dot) -> Rgba + Send + Sync + 'static) -> Shape {
    Shape::new(
        [-r - w, -w, -r - w],
        [r + w, w, r + w],
        move |v| {
            let far = w - (v[0].hypot(v[2]) - r).hypot(v[1]);
            let t = v[2].atan2(v[0]) / std::f32::consts::TAU;
            Hit { on: far > 0.0, far, t: t.rem_euclid(1.0), d: t }
        },
        coat,
    )
    .at(at)
}

/// Una pieza y su reflejo, al otro lado del mango.
pub fn pair(one: Shape) -> [Shape; 2] {
    [one.clone(), one.flipped()]
}
/// Pinta las dos caras de una silueta entera a partir de la mitad de la derecha, de arriba
/// abajo.
pub fn both(half: &[P2]) -> Vec<P2> {
    half.iter().copied().chain(half.iter().rev().filter(|p| p[0].abs() > 1e-3).map(|p| [-p[0], p[1]])).collect()
}
/// Una curva suave por esos puntos, cada uno con su radio, en `n` trozos.
pub fn bend(points: &[[f32; 4]], n: usize) -> Vec<(V3, f32)> {
    let at = |i: i32| points[i.clamp(0, points.len() as i32 - 1) as usize];
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32 * (points.len() - 1) as f32;
            let k = (t.floor() as i32).min(points.len() as i32 - 2);
            let u = t - k as f32;
            let (a, b, c, d) = (at(k - 1), at(k), at(k + 1), at(k + 2));
            let p: [f32; 4] = std::array::from_fn(|j| 0.5 * (2.0 * b[j] + (c[j] - a[j]) * u + (2.0 * a[j] - 5.0 * b[j] + 4.0 * c[j] - d[j]) * u * u + (3.0 * b[j] - a[j] - 3.0 * c[j] + d[j]) * u * u * u));
            ([p[0], p[1], p[2]], p[3].max(0.05))
        })
        .collect()
}
/// Una silueta de borde suave que pasa por esos puntos.
pub fn through(points: &[P2], n: usize) -> Vec<P2> {
    crate::craft::curve(points, n)
}

/// De qué figura es cada cubito.
pub struct Grid {
    cell: f32,
    /// Dónde cae el centro de cada uno: 0, en los múltiplos de su lado; 0.5, entre dos.
    off: f32,
    low: [i32; 3],
    n: [i32; 3],
    owner: Vec<u8>,
}
impl Grid {
    /// Junta las figuras, las de después encima de las de antes. `may` dice si una puede
    /// ocupar un sitio, sabiendo si ya hay algo en él.
    pub fn fill(cell: f32, off: f32, shapes: &[Shape], may: impl Fn(V3, bool) -> bool) -> Grid {
        let rooms: Vec<[V3; 2]> = shapes.iter().map(Shape::room).collect();
        let (down, up) = (|v: f32| (v / cell - off).floor() as i32, |v: f32| (v / cell - off).ceil() as i32);
        let low = std::array::from_fn(|k| down(rooms.iter().map(|r| r[0][k]).fold(f32::MAX, f32::min)));
        let high: [i32; 3] = std::array::from_fn(|k| up(rooms.iter().map(|r| r[1][k]).fold(f32::MIN, f32::max)));
        let n = std::array::from_fn(|k| high[k] - low[k] + 1);
        let mut grid = Grid { cell, off, low, n, owner: vec![0; (n[0] * n[1] * n[2]) as usize] };
        for (i, (s, room)) in shapes.iter().zip(&rooms).enumerate() {
            let (from, to) = (room[0].map(down), room[1].map(up));
            for z in from[2]..=to[2] {
                for y in from[1]..=to[1] {
                    for x in from[0]..=to[0] {
                        let p = [x, y, z].map(|v| (v as f32 + off) * cell);
                        if let Some(at) = grid.place([x, y, z])
                            && may(p, grid.owner[at] > 0)
                            && (s.here)(s.local(p)).on
                        {
                            grid.owner[at] = if s.kind == Kind::Hole { 0 } else { i as u8 + 1 };
                        }
                    }
                }
            }
        }
        grid
    }
    fn place(&self, c: [i32; 3]) -> Option<usize> {
        let k: [i32; 3] = std::array::from_fn(|i| c[i] - self.low[i]);
        (0..3).all(|i| (0..self.n[i]).contains(&k[i])).then(|| ((k[2] * self.n[1] + k[1]) * self.n[0] + k[0]) as usize)
    }
    /// El número de la figura que hay en un punto, desde 1; 0, nada.
    pub fn of(&self, p: V3) -> usize {
        self.place(p.map(|v| (v / self.cell - self.off).round() as i32)).map_or(0, |i| usize::from(self.owner[i]))
    }
    /// Lo que de verdad ocupa todo junto.
    pub fn area(&self) -> Option<[V3; 2]> {
        let (n, low) = (self.n, self.low);
        let (mut from, mut to) = ([i32::MAX; 3], [i32::MIN; 3]);
        for (i, _) in self.owner.iter().enumerate().filter(|o| *o.1 > 0) {
            let i = i as i32;
            let c = [i % n[0] + low[0], i / n[0] % n[1] + low[1], i / (n[0] * n[1]) + low[2]];
            (from, to) = (std::array::from_fn(|k| from[k].min(c[k])), std::array::from_fn(|k| to[k].max(c[k])));
        }
        (from[0] <= to[0]).then(|| [from.map(|v| (v as f32 + self.off - 0.5) * self.cell), to.map(|v| (v as f32 + self.off + 0.5) * self.cell)])
    }
}
