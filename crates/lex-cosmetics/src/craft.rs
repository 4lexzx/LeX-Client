//! El taller: barras encadenadas, placas con relieve y siluetas de píxel, con
//! el mismo aire que los modelos de Minecraft.

use std::sync::Arc;

use crate::model::{Bone, Face, Paint, Rgba, Spot, V3};
use crate::paint::{CLEAR, Ramp, brush, chance, cloud, mix, rgb};

pub type P2 = [f32; 2];

pub fn add(a: P2, b: P2) -> P2 {
    [a[0] + b[0], a[1] + b[1]]
}
pub fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}
pub fn lerp(a: P2, b: P2, t: f32) -> P2 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}
pub fn len(a: P2) -> f32 {
    a[0].hypot(a[1])
}

/// Curva suave que pasa por todos los puntos, en `n` trozos iguales.
pub fn curve(points: &[P2], n: usize) -> Vec<P2> {
    let at = |i: i32| points[i.clamp(0, points.len() as i32 - 1) as usize];
    let spline = |t: f32| {
        let i = (t.floor() as i32).min(points.len() as i32 - 2);
        let u = t - i as f32;
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        std::array::from_fn(|k| 0.5 * (2.0 * b[k] + (c[k] - a[k]) * u + (2.0 * a[k] - 5.0 * b[k] + 4.0 * c[k] - d[k]) * u * u + (3.0 * b[k] - a[k] - 3.0 * c[k] + d[k]) * u * u * u))
    };
    let fine: Vec<P2> = (0..=160).map(|i| spline(i as f32 / 160.0 * (points.len() - 1) as f32)).collect();
    let total: f32 = fine.windows(2).map(|w| len(sub(w[1], w[0]))).sum();
    let mut out = vec![fine[0]];
    let (mut gone, mut next) = (0.0, 1);
    for w in fine.windows(2) {
        gone += len(sub(w[1], w[0]));
        while next < n && gone >= total * next as f32 / n as f32 {
            out.push(w[1]);
            next += 1;
        }
    }
    out.push(fine[160]);
    out
}

/// El punto está dentro de un contorno cerrado.
pub fn inside(shape: &[P2], p: P2) -> bool {
    let mut odd = false;
    for i in 0..shape.len() {
        let (a, b) = (shape[i], shape[(i + 1) % shape.len()]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            odd = !odd;
        }
    }
    odd
}
/// Distancia a una línea quebrada, y por qué parte de ella cae (0–1).
pub fn near(line: &[P2], p: P2) -> (f32, f32) {
    let mut best = (f32::MAX, 0.0);
    let n = (line.len() - 1).max(1) as f32;
    for (i, w) in line.windows(2).enumerate() {
        let (d, q) = (sub(w[1], w[0]), sub(p, w[0]));
        let t = ((q[0] * d[0] + q[1] * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-6)).clamp(0.0, 1.0);
        let far = len(sub(q, [d[0] * t, d[1] * t]));
        if far < best.0 {
            best = (far, (i as f32 + t) / n);
        }
    }
    best
}
/// Una línea quebrada entre dos puntos, distinta para cada semilla.
pub fn jagged(a: P2, b: P2, wild: f32, rounds: i32, seed: u32) -> Vec<P2> {
    let mut line = vec![a, b];
    let mut wild = wild;
    for round in 0..rounds {
        let mut next = vec![line[0]];
        for (i, w) in line.windows(2).enumerate() {
            let d = sub(w[1], w[0]);
            // Siempre se aparta bastante: nada de rayos casi rectos.
            let c = chance(i as i32, round, seed) * 2.0 - 1.0;
            let off = c.signum() * (0.45 + c.abs() * 0.55) * wild;
            let l = len(d).max(1e-3);
            next.push(add(lerp(w[0], w[1], 0.38 + chance(i as i32, round + 9, seed) * 0.24), [-d[1] / l * off, d[0] / l * off]));
            next.push(w[1]);
        }
        (line, wild) = (next, wild * 0.6);
    }
    line
}
/// Un arco entre dos puntos, metido hacia `to`.
pub fn sag(a: P2, b: P2, to: P2, deep: f32, n: usize) -> Vec<P2> {
    let mid = lerp(a, b, 0.5);
    let pull = lerp(mid, to, deep);
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            lerp(lerp(a, pull, t), lerp(pull, b, t), t)
        })
        .collect()
}

/// Cómo cae la luz en un material: canto claro, sombra debajo y manchas.
#[derive(Clone, Copy)]
pub struct Shade {
    pub ramp: Ramp,
    /// Tono de base y cuánto resaltan los cantos.
    pub base: f32,
    pub edge: f32,
    pub noise: f32,
    pub seed: u32,
}

impl Shade {
    pub const fn new(ramp: Ramp) -> Shade {
        Shade { ramp, base: 0.42, edge: 0.26, noise: 0.2, seed: 1 }
    }
    pub const fn base(mut self, v: f32) -> Shade {
        self.base = v;
        self
    }
    pub const fn edge(mut self, v: f32) -> Shade {
        self.edge = v;
        self
    }
    pub const fn noise(mut self, v: f32) -> Shade {
        self.noise = v;
        self
    }
    pub const fn seed(mut self, v: u32) -> Shade {
        self.seed = v;
        self
    }

    /// El tono de un píxel de una caja.
    pub fn tone(&self, s: &Spot) -> f32 {
        let side = match s.face {
            Face::Up => 0.16,
            Face::Down => -0.2,
            Face::East | Face::West => -0.04,
            _ => 0.0,
        };
        // Canto claro arriba y a los lados; por debajo, sombra.
        let rim = if s.h > 2 && s.y == 0 {
            self.edge
        } else if s.h > 2 && s.y == s.h - 1 {
            -self.edge * 0.75
        } else if s.w > 4 && (s.x == 0 || s.x == s.w - 1) {
            self.edge * 0.45
        } else {
            0.0
        };
        // Manchas de dos píxeles, como pintadas a mano.
        let (x, y) = ((s.at[0] * 1.7 + s.at[2]) as i32, (s.at[1] * 1.7) as i32);
        let spot = (chance(x, y, self.seed) - 0.5) * self.noise + (cloud(s.at[0] * 0.45, s.at[1] * 0.45, self.seed ^ 5) - 0.5) * self.noise;
        self.base + side + rim + spot
    }
    pub fn paint(self) -> Paint {
        brush(move |s| self.ramp.at(self.tone(s)))
    }
    /// Con un cambio por píxel: recibe el tono y el sitio.
    pub fn with(self, f: impl Fn(f32, &Spot) -> Rgba + Send + Sync + 'static) -> Paint {
        brush(move |s| f(self.tone(s), s))
    }
}

/// Un plano vertical donde se dibuja: `x` hacia fuera e `y` hacia arriba desde
/// un punto del modelo. `side` es 1 para la izquierda del jugador y −1 para la
/// derecha: lo mismo sale en espejo.
#[derive(Clone, Copy)]
pub struct Plane {
    pub at: V3,
    pub side: f32,
}

impl Plane {
    pub fn point(&self, p: P2) -> V3 {
        [self.at[0] + p[0] * self.side, self.at[1] + p[1], self.at[2]]
    }
    /// De un sitio del modelo al plano.
    pub fn flat(&self, p: V3) -> P2 {
        [(p[0] - self.at[0]) * self.side, p[1] - self.at[1]]
    }

    /// Una barra de `a` a `b`, con el grueso `w` y el fondo `d`, a la
    /// profundidad `z`. Se alarga un poco para que no se abra en las juntas.
    #[allow(clippy::too_many_arguments)]
    pub fn bar(&self, bone: &mut Bone, a: P2, b: P2, w: f32, d: f32, z: f32, more: f32, paint: &Paint) {
        let v = sub(b, a);
        let (long, angle) = (len(v) + more * 2.0, v[1].atan2(v[0]).to_degrees());
        let p = self.point(a);
        let x = if self.side > 0.0 { p[0] - more } else { p[0] + more - long };
        bone.cube([x, p[1] - w / 2.0, p[2] + z - d / 2.0], [long, w, d], paint).spun([p[0], p[1], p[2] + z], [0.0, 0.0, -self.side * angle]);
    }
    /// Barras seguidas por una curva, cada vez más finas.
    #[allow(clippy::too_many_arguments)]
    pub fn chain(&self, bone: &mut Bone, line: &[P2], w: P2, d: P2, z: f32, paint: &Paint) {
        let n = line.len() - 1;
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            let wide = w[0] + (w[1] - w[0]) * t;
            self.bar(bone, line[i], line[i + 1], wide, d[0] + (d[1] - d[0]) * t, z, wide * 0.22, paint);
        }
    }
    /// Una lámina con el dibujo que dé `f` (`CLEAR` = hueco), con sus dos caras.
    pub fn sheet(&self, bone: &mut Bone, low: P2, high: P2, z: f32, f: impl Fn(P2, &Spot) -> Rgba + Send + Sync + 'static) {
        let me = *self;
        let paint = brush(move |s| f(me.flat(s.at), s));
        let (a, b) = (self.point(low), self.point(high));
        // Con un pelo de grosor: así una cara nunca parpadea sobre la otra.
        bone.cube([a[0].min(b[0]), a[1], a[2] + z - 0.02], [(b[0] - a[0]).abs(), b[1] - a[1], 0.04], &paint).only(&[Face::North, Face::South]);
    }
    /// Tres láminas juntas: grosor de sobra para una pluma, con muy pocas caras.
    pub fn layers(&self, bone: &mut Bone, low: P2, high: P2, z: f32, thick: f32, f: impl Fn(P2, f32) -> Rgba + Send + Sync + 'static) {
        let me = *self;
        let paint = brush(move |s| f(me.flat(s.at), s.time));
        let (a, b) = (self.point(low), self.point(high));
        for i in 0..3 {
            let at = a[2] + z + (i as f32 - 1.0) * thick / 2.0;
            let seen: &[Face] = [&[Face::North][..], &[Face::North, Face::South], &[Face::South]][i];
            bone.cube([a[0].min(b[0]), a[1], at - 0.02], [(b[0] - a[0]).abs(), b[1] - a[1], 0.04], &paint).only(seen);
        }
    }
    /// Una placa con grosor y canto, que sigue la silueta del dibujo píxel a píxel.
    #[allow(clippy::too_many_arguments)]
    pub fn plate(&self, bone: &mut Bone, low: P2, high: P2, z: f32, thick: f32, density: f32, f: impl Fn(P2, f32) -> Rgba + Send + Sync + 'static) {
        let me = *self;
        let f = Arc::new(f);
        let (w, h) = (((high[0] - low[0]) * density).round() as i32, ((high[1] - low[1]) * density).round() as i32);
        // En píxeles desde la esquina de abajo, hacia fuera y hacia arriba.
        let center = move |x: i32, y: i32| [low[0] + (x as f32 + 0.5) / density, low[1] + (y as f32 + 0.5) / density];
        let art: Vec<bool> = (0..w * h).map(|i| f(center(i % w, i / w), 0.0)[3] > 0).collect();
        let full = |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h && art[(y * w + x) as usize];
        let face = {
            let f = f.clone();
            brush(move |s| f(me.flat(s.at), s.time))
        };
        let (a, b) = (self.point(low), self.point(high));
        let (left, size) = (a[0].min(b[0]), [(b[0] - a[0]).abs(), b[1] - a[1], thick]);
        bone.cube([left, a[1], a[2] + z - thick / 2.0], size, &face).only(&[Face::North, Face::South]);
        // El canto toma el color del píxel del borde, algo más oscuro.
        let rim = |dx: f32, dy: f32, dim: f32| {
            let f = f.clone();
            brush(move |s| {
                let p = me.flat(s.at);
                let c = f([p[0] + dx / density, p[1] + dy / density], s.time);
                if c[3] == 0 { CLEAR } else { mix([c[0], c[1], c[2], c[3]], [0, 0, 0, c[3]], dim) }
            })
        };
        let px = 1.0 / density;
        let x_at = |x: i32, n: i32| if me.side > 0.0 { left + x as f32 * px } else { left + size[0] - (x + n) as f32 * px };
        for (dy, face, dim) in [(1, Face::Up, 0.0), (-1, Face::Down, 0.35)] {
            let paint = rim(0.0, if dy > 0 { -0.5 } else { 0.5 }, dim);
            for y in 0..h {
                let mut x = 0;
                while x < w {
                    let open = |x: i32| full(x, y) && !full(x, y + dy);
                    let mut n = 0;
                    while x + n < w && open(x + n) {
                        n += 1;
                    }
                    if n > 0 {
                        let top = a[1] + (y + i32::from(dy > 0)) as f32 * px;
                        bone.cube([x_at(x, n), top, a[2] + z - thick / 2.0], [n as f32 * px, 0.0, thick], &paint).only(&[face]);
                    }
                    x += n.max(1);
                }
            }
        }
        for dx in [1, -1] {
            let paint = rim(if dx > 0 { -0.5 } else { 0.5 }, 0.0, 0.18);
            let face = if (dx > 0) == (me.side > 0.0) { Face::East } else { Face::West };
            for x in 0..w {
                let mut y = 0;
                while y < h {
                    let open = |y: i32| full(x, y) && !full(x + dx, y);
                    let mut n = 0;
                    while y + n < h && open(y + n) {
                        n += 1;
                    }
                    if n > 0 {
                        let edge = (x + i32::from(dx > 0)) as f32 * px;
                        let at = if me.side > 0.0 { left + edge } else { left + size[0] - edge };
                        bone.cube([at, a[1] + y as f32 * px, a[2] + z - thick / 2.0], [0.0, n as f32 * px, thick], &paint).only(&[face]);
                    }
                    y += n.max(1);
                }
            }
        }
    }
}

impl Plane {
    /// Gira sobre `at` lo que ponga `f`: `angle` grados hacia arriba (0 = hacia
    /// fuera) y `roll` sobre su propio eje. Dentro, `x` va a lo largo.
    pub fn tilted(&self, bone: &mut Bone, at: P2, angle: f32, roll: f32, z: f32, f: impl FnOnce(&Plane, &mut Bone)) {
        let from = bone.cubes.len();
        let p = self.point(at);
        let local = Plane { at: [p[0], p[1], p[2] + z], side: self.side };
        f(&local, bone);
        for c in &mut bone.cubes[from..] {
            (c.pivot, c.rotation) = (local.at, [roll, 0.0, -self.side * angle]);
        }
    }
}

/// Punto a una distancia y un ángulo de otro.
pub fn polar(from: P2, angle: f32, far: f32) -> P2 {
    let (s, c) = angle.to_radians().sin_cos();
    [from[0] + c * far, from[1] + s * far]
}
/// Gira una línea sobre un punto y la encoge.
pub fn swung(line: &[P2], on: P2, angle: f32, size: f32) -> Vec<P2> {
    let (s, c) = angle.to_radians().sin_cos();
    line.iter()
        .map(|p| {
            let v = sub(*p, on);
            [on[0] + (v[0] * c - v[1] * s) * size, on[1] + (v[0] * s + v[1] * c) * size]
        })
        .collect()
}

/// Reparte colores por tramos, sin mezclar: dibujo a mano.
pub fn steps(colors: &[u32], t: f32) -> Rgba {
    rgb(colors[((t.clamp(0.0, 0.9999)) * colors.len() as f32) as usize])
}
