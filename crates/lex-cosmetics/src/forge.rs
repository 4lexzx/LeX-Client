//! La forja: piezas en cualquier dirección. Cuernos que siguen una curva, aros,
//! placas recortadas y giradas, llamas y dibujos hechos con letras.

use std::sync::Arc;

use crate::craft::{P2, Plane, Shade};
use crate::model::{Bone, Face, Model, Paint, Rgba, Spot, V3};
use crate::paint::{CLEAR, Ramp, brush, chance, cloud, lit, rgb, skin};

pub fn plus(a: V3, b: V3) -> V3 {
    std::array::from_fn(|i| a[i] + b[i])
}
pub fn minus(a: V3, b: V3) -> V3 {
    std::array::from_fn(|i| a[i] - b[i])
}
pub fn times(a: V3, k: f32) -> V3 {
    a.map(|v| v * k)
}
pub fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn long(a: V3) -> f32 {
    dot(a, a).sqrt()
}
pub fn unit(a: V3) -> V3 {
    times(a, 1.0 / long(a).max(1e-6))
}
pub fn between(a: V3, b: V3, t: f32) -> V3 {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
/// Al otro lado.
pub fn flip(p: V3, k: f32) -> V3 {
    [p[0] * k, p[1], p[2]]
}
pub fn flips(points: &[V3], k: f32) -> Vec<V3> {
    points.iter().map(|p| flip(*p, k)).collect()
}

/// El giro que pone la altura de un cubo mirando hacia `up` y su cara de atrás
/// lo más cerca posible de `back`.
pub fn aim(up: V3, back: V3) -> V3 {
    let y = unit(up);
    let mut z = minus(back, times(y, dot(back, y)));
    if long(z) < 1e-3 {
        let other = if y[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [0.0, 0.0, 1.0] };
        z = minus(other, times(y, dot(other, y)));
    }
    let z = unit(z);
    let x = cross(y, z);
    let side = (-x[2]).clamp(-1.0, 1.0);
    // Con el ancho mirando justo adelante o atrás, los otros dos giros son el mismo.
    if side.abs() > 0.99999 {
        return [-(y[0] * side).atan2(z[0] * side), side * std::f32::consts::FRAC_PI_2, 0.0].map(f32::to_degrees);
    }
    [-y[2].atan2(z[2]), side.asin(), -x[1].atan2(x[0])].map(f32::to_degrees)
}

/// Una barra de `a` a `b`: `size` es lo ancha y lo honda que es, y `back` hacia
/// dónde mira su cara de atrás.
pub fn beam(bone: &mut Bone, a: V3, b: V3, back: V3, size: [f32; 2], more: f32, paint: &Paint) {
    let l = long(minus(b, a));
    bone.cube([a[0] - size[0] / 2.0, a[1] - more, a[2] - size[1] / 2.0], [size[0], l + more * 2.0, size[1]], paint).spun(a, aim(minus(b, a), back));
}

/// Curva suave que pasa por todos los puntos, en `n` trozos iguales.
pub fn curve(points: &[V3], n: usize) -> Vec<V3> {
    let at = |i: i32| points[i.clamp(0, points.len() as i32 - 1) as usize];
    let spline = |t: f32| -> V3 {
        let i = (t.floor() as i32).min(points.len() as i32 - 2);
        let u = t - i as f32;
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        std::array::from_fn(|k| 0.5 * (2.0 * b[k] + (c[k] - a[k]) * u + (2.0 * a[k] - 5.0 * b[k] + 4.0 * c[k] - d[k]) * u * u + (3.0 * b[k] - a[k] - 3.0 * c[k] + d[k]) * u * u * u))
    };
    let fine: Vec<V3> = (0..=200).map(|i| spline(i as f32 / 200.0 * (points.len() - 1) as f32)).collect();
    let total: f32 = fine.windows(2).map(|w| long(minus(w[1], w[0]))).sum();
    let mut out = vec![fine[0]];
    let (mut gone, mut next) = (0.0, 1);
    for w in fine.windows(2) {
        gone += long(minus(w[1], w[0]));
        while next < n && gone >= total * next as f32 / n as f32 {
            out.push(w[1]);
            next += 1;
        }
    }
    out.push(fine[200]);
    out
}

/// Un punto de una pieza larga: por dónde va (0 el principio, 1 la punta), a
/// cuántas unidades del principio y dónde cae a lo ancho (−1 a 1).
#[derive(Clone, Copy, Debug)]
pub struct Along {
    pub t: f32,
    pub d: f32,
    pub v: f32,
    pub spot: Spot,
}

/// Una pieza que sigue una línea, cada vez más fina: cuernos, rabos, aros.
/// Devuelve cuánto mide.
pub fn limb(bone: &mut Bone, line: &[V3], back: V3, size: impl Fn(f32) -> [f32; 2], f: impl Fn(&Along) -> Rgba + Send + Sync + 'static) -> f32 {
    stem(bone, line, back, &size, Arc::new(f))
}
// Lo de dentro va sin genéricos: se compila una vez, y no una por cada pieza.
type Coat = Arc<dyn Fn(&Along) -> Rgba + Send + Sync>;
type Art = Arc<dyn Fn(P2, f32) -> Rgba + Send + Sync>;

fn stem(bone: &mut Bone, line: &[V3], back: V3, size: &dyn Fn(f32) -> [f32; 2], f: Coat) -> f32 {
    let total: f32 = line.windows(2).map(|w| long(minus(w[1], w[0]))).sum();
    let (mut from, mut back) = (0.0, back);
    for w in line.windows(2) {
        let (a, v) = (w[0], minus(w[1], w[0]));
        let l = long(v);
        let [wide, deep] = size((from + l / 2.0) / total);
        // El giro sobre su eje se hereda del trozo anterior: así no se retuerce.
        let y = unit(v);
        let z = minus(back, times(y, dot(back, y)));
        if long(z) > 1e-3 {
            back = unit(z);
        }
        let (g, start) = (f.clone(), from);
        let paint = brush(move |s| {
            let d = start + s.at[1] - a[1];
            let v = if matches!(s.face, Face::East | Face::West) { (s.at[2] - a[2]) / (deep / 2.0) } else { (s.at[0] - a[0]) / (wide / 2.0) };
            g(&Along { t: (d / total).clamp(0.0, 1.0), d, v, spot: *s })
        });
        beam(bone, w[0], w[1], back, [wide, deep], wide.min(deep) * 0.2, &paint);
        from += l;
    }
    total
}

/// Un aro de `n` lados: `u` y `v` son sus dos ejes, ya con el radio. `size`, lo
/// alto (a lo largo de su eje) y lo grueso (hacia fuera).
#[allow(clippy::too_many_arguments)]
pub fn hoop(bone: &mut Bone, center: V3, u: V3, v: V3, n: usize, part: [f32; 2], size: [f32; 2], f: impl Fn(&Along) -> Rgba + Send + Sync + 'static) {
    ring(bone, center, [u, v], n, part, size, Arc::new(f));
}
fn ring(bone: &mut Bone, center: V3, [u, v]: [V3; 2], n: usize, part: [f32; 2], size: [f32; 2], f: Coat) {
    let at = |i: usize| {
        let a = (part[0] + (part[1] - part[0]) * i as f32 / n as f32) * std::f32::consts::TAU;
        let (s, c) = a.sin_cos();
        plus(center, plus(times(u, c), times(v, s)))
    };
    let total: f32 = (0..n).map(|i| long(minus(at(i + 1), at(i)))).sum();
    let mut from = 0.0;
    for i in 0..n {
        let (a, b) = (at(i), at(i + 1));
        let l = long(minus(b, a));
        let out = minus(between(a, b, 0.5), center);
        let (g, start) = (f.clone(), from);
        let paint = brush(move |s| {
            let d = start + s.at[1] - a[1];
            let v = if matches!(s.face, Face::East | Face::West) { (s.at[2] - a[2]) / (size[1] / 2.0) } else { (s.at[0] - a[0]) / (size[0] / 2.0) };
            g(&Along { t: (d / total).clamp(0.0, 1.0), d, v, spot: *s })
        });
        // Lo justo para que las esquinas de fuera se toquen.
        let turn = (part[1] - part[0]).abs() * std::f32::consts::TAU / n as f32;
        beam(bone, a, b, out, size, size[1] * (turn / 2.0).tan() / 2.0 + 0.01, &paint);
        from += l;
    }
}

/// Una placa con la silueta que dé `f`, dibujada de frente (`x` a lo ancho e `y`
/// hacia arriba desde `at`) y luego girada sobre ese punto. `z`: cuánto se
/// adelanta (con menos de 0) antes de girar.
#[allow(clippy::too_many_arguments)]
pub fn cutout(bone: &mut Bone, at: V3, turn: V3, area: [P2; 2], z: f32, thick: f32, density: f32, f: impl Fn(P2, f32) -> Rgba + Send + Sync + 'static) {
    cut(bone, [at, turn], area, z, thick, density, Arc::new(f));
}
fn cut(bone: &mut Bone, [at, turn]: [V3; 2], [low, high]: [P2; 2], z: f32, thick: f32, density: f32, f: Art) {
    let from = bone.cubes.len();
    Plane { at, side: 1.0 }.plate(bone, low, high, z, thick, density, move |p, t| f(p, t));
    for c in &mut bone.cubes[from..] {
        (c.pivot, c.rotation) = (at, turn);
    }
}
/// Una pared de `a` a `b` (x, z), con la cara de fuera lejos del centro. `f`
/// recibe lo recorrido desde `a` y la altura sobre `y`; `lean`, los grados que
/// se abre hacia fuera por arriba. Asoma un pelo por los lados, para que dos
/// seguidas no dejen rendija.
#[allow(clippy::too_many_arguments)]
pub fn panel(bone: &mut Bone, ends: [P2; 2], y: f32, lean: f32, tall: [f32; 2], thick: f32, density: f32, f: impl Fn(P2, f32) -> Rgba + Send + Sync + 'static) {
    wall(bone, ends, [y, lean], tall, thick, density, Arc::new(f));
}
fn wall(bone: &mut Bone, [a, b]: [P2; 2], [y, lean]: [f32; 2], [low, high]: [f32; 2], thick: f32, density: f32, f: Art) {
    let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
    let l = dx.hypot(dz);
    let middle = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    let mut out = [dz / l, -dx / l];
    if out[0] * middle[0] + out[1] * middle[1] < 0.0 {
        out = out.map(|v| -v);
    }
    let yaw = (-out[0]).atan2(-out[1]);
    // Hacia qué lado crece la x de la placa: a favor o en contra de `a` → `b`.
    let along = (dx * yaw.cos() - dz * yaw.sin()).signum();
    let more = 0.25;
    let turn = [lean, yaw.to_degrees(), 0.0];
    cut(bone, [[middle[0], y, middle[1]], turn], [[-l / 2.0 - more, low], [l / 2.0 + more, high]], 0.0, thick, density, Arc::new(move |p: P2, t| f([l / 2.0 + p[0] * along, p[1]], t)));
}
/// Una placa tumbada: `f` recibe x y z desde el centro. `roll` levanta el lado
/// izquierdo (con menos de 0) o el derecho.
pub fn disc(bone: &mut Bone, center: V3, roll: f32, [low, high]: [P2; 2], thick: f32, density: f32, f: impl Fn(P2, f32) -> Rgba + Send + Sync + 'static) {
    cut(bone, [center, [-90.0, 0.0, roll]], [low, high], 0.0, thick, density, Arc::new(f));
}
/// Gira a la vez todo lo que ponga `f`.
pub fn together(bone: &mut Bone, at: V3, turn: V3, f: impl FnOnce(&mut Bone)) {
    let from = bone.cubes.len();
    f(bone);
    for c in &mut bone.cubes[from..] {
        (c.pivot, c.rotation) = (at, turn);
    }
}

/// Un dibujo hecho con letras, centrado en `center`; cada letra mide `px`. Lo que
/// no está en la lista es un hueco.
pub fn letters(rows: &'static [&'static str], colors: &'static [(char, Rgba)], center: P2, px: f32) -> impl Fn(P2) -> Rgba + Clone + Send + Sync + 'static {
    let art: Vec<Vec<Rgba>> = rows.iter().map(|r| r.chars().map(|c| colors.iter().find(|k| k.0 == c).map_or(CLEAR, |k| k.1)).collect()).collect();
    let (w, h) = (art.iter().map(Vec::len).max().unwrap_or(0) as f32, art.len() as f32);
    move |p| {
        let (x, y) = ((p[0] - center[0]) / px + w / 2.0, h / 2.0 - (p[1] - center[1]) / px);
        if x < 0.0 || y < 0.0 {
            return CLEAR;
        }
        art.get(y as usize).and_then(|r| r.get(x as usize)).copied().unwrap_or(CLEAR)
    }
}

/// El dibujo de un pincel con el grano más gordo: `n` píxeles hacen de uno. Para
/// lo que lleva el logo, que necesita una textura más fina.
pub fn coarse(paint: Paint, n: i32) -> Paint {
    if n <= 1 {
        return paint;
    }
    brush(move |s| {
        let small = |v: i32| (v + n - 1) / n;
        let (x, y, w, h) = (s.x / n, s.y / n, small(s.w).max(1), small(s.h).max(1));
        paint(&Spot { x, y, w, h, ..*s })
    })
}

/// La luz de una cara: arriba clara, abajo oscura.
pub fn daylight(face: Face) -> f32 {
    match face {
        Face::Up => 0.14,
        Face::Down => -0.18,
        Face::East | Face::West => -0.03,
        _ => 0.0,
    }
}

/// Asta: canto claro a un lado, sombra al otro y anillos que se pierden hacia la
/// punta; desde `turn` pasa a otro color.
#[derive(Clone, Copy)]
pub struct Keratin {
    pub body: Ramp,
    pub tip: Ramp,
    pub turn: f32,
    /// Anillos por unidad y cuánto se marcan.
    pub rings: f32,
    pub deep: f32,
    pub seed: u32,
}
impl Keratin {
    pub fn tone(&self, a: &Along) -> f32 {
        let s = &a.spot;
        let side = if a.v < -0.55 { 0.17 } else if a.v > 0.55 { -0.15 } else { 0.0 };
        let ring = (a.d * self.rings).rem_euclid(1.0);
        let ring = if ring < 0.28 { -0.24 } else if ring < 0.55 { 0.13 } else { 0.0 };
        let grain = (chance((a.d * 3.0) as i32, (a.v * 3.0) as i32, self.seed) - 0.5) * 0.16;
        0.43 + daylight(s.face) + side + ring * self.deep * (1.0 - a.t * 0.8) + grain
    }
    pub fn at(&self, a: &Along) -> Rgba {
        let jag = (chance((a.v * 4.0) as i32, a.spot.face as i32, self.seed ^ 5) - 0.5) * 0.14;
        if a.t + jag > self.turn { self.tip.at(self.tone(a) + (a.t - self.turn) * 0.45) } else { self.body.at(self.tone(a)) }
    }
}

/// Una llama en aspa que ondea sin costuras: el último dibujo enlaza con el
/// primero. Nace en `at` y sube `tall`.
pub fn flame(bone: &mut Bone, at: V3, wide: f32, tall: f32, r: Ramp, seed: u32) {
    let draw = move |side: f32, up: f32, time: f32| {
        let lick = |t: f32| cloud(side * 1.7 + seed as f32, up * 2.6 - t * 5.0, seed);
        let lick = lick(time) * (1.0 - time) + lick(time - 1.0) * time;
        // Ancha abajo, y la punta baila.
        let lean = (up * 5.0 - time * std::f32::consts::TAU + seed as f32).sin() * up * 0.34;
        let edge = (0.26 + up * 3.4).min(1.0) * (1.0 - up * 0.92) * (0.72 + lick * 0.62);
        let side = (side - lean).abs();
        if side > edge || up > 0.58 + lick * 0.62 { CLEAR } else { r.glow(1.04 - up * 0.66 - side / edge.max(0.05) * 0.34 + (lick - 0.5) * 0.22) }
    };
    let front = brush(move |s| draw((s.at[0] - at[0]) / (wide / 2.0), (s.at[1] - at[1]) / tall, s.time));
    let flank = brush(move |s| draw((s.at[2] - at[2]) / (wide / 2.0), (s.at[1] - at[1]) / tall, s.time));
    for o in [-0.16, 0.16] {
        bone.cube([at[0] - wide / 2.0, at[1], at[2] + o * wide - 0.02], [wide, tall, 0.04], &front).only(&[Face::North, Face::South]);
        bone.cube([at[0] + o * wide - 0.02, at[1], at[2] - wide / 2.0], [0.04, tall, wide], &flank).only(&[Face::East, Face::West]);
    }
}

/// Un solo color.
pub fn plain(c: Rgba) -> Paint {
    brush(move |_| c)
}
/// Una luz: el centro más claro que el borde.
pub fn lamp(edge: u32, core: u32) -> Paint {
    brush(move |s| if s.w > 2 && s.h > 2 && s.edge() { lit(edge) } else { lit(core) })
}
/// Hierro, cuero, tela gruesa…: canto claro, sombra debajo y poca mancha.
pub fn solid(r: Ramp, base: f32, seed: u32) -> Paint {
    Shade::new(r).base(base).edge(0.2).noise(0.13).seed(seed).paint()
}
/// Una gema tallada en rombo, con su engarce.
pub fn jewel(bone: &mut Bone, at: V3, size: f32, turn: V3, r: Ramp) {
    let stone = brush(move |s| {
        let [u, v] = s.uv();
        if u < 0.42 && v < 0.42 {
            lit(r.0[5])
        } else if u + v < 0.95 {
            lit(r.0[4])
        } else if u + v < 1.35 {
            lit(r.0[3])
        } else {
            rgb(r.0[2])
        }
    });
    bone.block(at, [size, size, size * 0.7], &stone).spun(at, turn);
}
/// Fieltro, cuero o tela gruesa en un punto: pliegues suaves y grano.
pub fn felt_at(r: Ramp, tone: f32, u: f32, v: f32, seed: u32) -> Rgba {
    let fold = (u * 1.25 + cloud(u * 0.35, v * 0.35, seed) * 6.0).sin() * 0.085;
    let grain = (chance((u * 4.0).floor() as i32, (v * 4.0).floor() as i32, seed) - 0.5) * 0.11;
    r.at(tone + fold + grain)
}
/// Lo mismo para una caja, con el canto de arriba claro.
pub fn felt(r: Ramp, base: f32, seed: u32) -> Paint {
    brush(move |s| {
        let [u, v] = skin(s);
        let edge = if s.h > 3 && s.y == 0 { 0.17 } else if s.h > 3 && s.y == s.h - 1 { -0.14 } else { 0.0 };
        felt_at(r, base + daylight(s.face) + edge, u, v, seed)
    })
}
/// Metal: franjas de brillo, canto claro y remate oscuro.
pub fn plate_metal(r: Ramp, base: f32, seed: u32) -> Paint {
    brush(move |s| {
        let [u, v] = skin(s);
        let shine = ((u * 0.8 + v * 0.55 + seed as f32).sin() * 0.5 + 0.5).powi(4) * 0.26;
        let edge = if s.h > 2 && s.y == 0 { 0.22 } else if s.h > 2 && s.y == s.h - 1 { -0.16 } else if s.w > 4 && s.x == 0 { 0.12 } else { 0.0 };
        r.at(base + shine + edge + daylight(s.face) + (chance((u * 4.0) as i32, (v * 4.0) as i32, seed) - 0.5) * 0.06)
    })
}
/// Una punta de pirámide, en `n` escalones, desde `at` hacia `to`.
pub fn thorn(bone: &mut Bone, at: V3, to: V3, wide: f32, n: usize, paint: &Paint) {
    for i in 0..n {
        let (a, b) = (between(at, to, i as f32 / n as f32), between(at, to, (i + 1) as f32 / n as f32));
        let w = wide * (1.0 - i as f32 / n as f32 * 0.86);
        beam(bone, a, b, [0.0, 0.0, 1.0], [w, w], 0.02, paint);
    }
}

/// Una calavera de verdad, con la mandíbula suelta y luz en los ojos. `at` es el
/// centro del cráneo, `k` su tamaño y `deep` lo que abulta. Deja tres huesos:
/// `name`, `nameBoca` y `nameOjos`.
#[allow(clippy::too_many_arguments)]
pub fn skull(m: &mut Model, name: &str, parent: &str, at: V3, k: f32, deep: f32, r: Ramp, eyes: [u32; 2]) {
    let [x, y, z] = at;
    let dark = Ramp([0x060505, 0x0B0908, 0x120E0C, 0x1A1512, 0x231C18, 0x2E2620]);
    let face = brush(move |s| {
        let (px, py) = ((s.at[0] - x) / k, (s.at[1] - y) / k);
        let grain = (chance((px * 4.0).floor() as i32, (py * 4.0).floor() as i32, 5) - 0.5) * 0.12;
        if s.face == Face::North {
            let ax = px.abs();
            let socket = (ax - 1.02).abs() < 0.64 && (-1.0..0.32).contains(&py) && !(ax > 1.4 && py < -0.7) && !(ax < 0.62 && py > 0.05);
            if socket {
                return dark.at(0.3 + (py + 1.0) * -0.2 + if ax > 1.35 { 0.4 } else { 0.0 });
            }
            if ax < 0.32 && (-1.6..-0.75).contains(&py) && !(ax > 0.12 && py > -1.0) {
                return dark.at(0.3);
            }
            // Una grieta desde la coronilla.
            if ((px + 0.9) - (py - 0.5) * -0.35 + (py * 7.0).sin() * 0.1).abs() < 0.13 && py > 0.45 {
                return r.at(0.2);
            }
            let brow = if (0.32..0.62).contains(&py) && (0.35..1.75).contains(&ax) { 0.18 } else { 0.0 };
            return r.at(0.66 + brow + grain + if py > 1.2 { 0.14 } else if py < -1.0 { -0.16 } else { 0.0 } - (ax - 1.5).max(0.0) * 0.3);
        }
        r.at(0.56 + daylight(s.face) + grain + if s.face.side() && py < -0.6 { -0.14 } else { 0.0 })
    });
    let teeth = |up: bool| {
        brush(move |s| {
            let px = (s.at[0] - x) / k;
            let gap = s.face == Face::North && (px * 1.45 + 0.5).rem_euclid(1.0) < 0.2;
            let gum = if up { s.y == 0 } else { s.y == s.h - 1 };
            if gap && !gum { dark.at(0.5) } else { r.at(if gum { 0.5 } else { 0.78 } + daylight(s.face)) }
        })
    };
    let d = 3.6 * k * deep;
    let front = z - d / 2.0;
    m.bone(name, parent, at)
        .cube([x - 2.0 * k, y - 1.1 * k, front], [4.0 * k, 2.8 * k, d], &face)
        .cube([x - 1.45 * k, y - 1.75 * k, front + 0.12 * k], [2.9 * k, 0.75 * k, d * 0.8], &face)
        .cube([x - 1.65 * k, y + 1.7 * k, front + d * 0.12], [3.3 * k, 0.42 * k, d * 0.76], &face)
        .cube([x - 1.2 * k, y - 2.25 * k, front + 0.2 * k], [2.4 * k, 0.55 * k, d * 0.7], &teeth(true));
    m.bone(&format!("{name}Boca"), name, [x, y - 1.6 * k, z + d * 0.2]).cube([x - 1.3 * k, y - 3.0 * k, front + 0.12 * k], [2.6 * k, 0.72 * k, d * 0.72], &teeth(false));
    let [edge, core] = eyes;
    let light = brush(move |s| if s.x > 0 && s.y > 0 && s.x < s.w - 1 && s.y < s.h - 1 || s.w < 3 { lit(core) } else { lit(edge) });
    let b = m.bone(&format!("{name}Ojos"), name, [x, y - 0.32 * k, front]);
    for side in [1.0, -1.0] {
        b.block([x + side * 1.02 * k, y - 0.34 * k, front - 0.03], [0.78 * k, 0.78 * k, 0.14], &light);
    }
}

/// Algo que se lleva en la cabeza o en el cuerpo.
pub struct Thing {
    pub id: &'static str,
    pub name: &'static str,
    pub model: fn() -> Model,
    pub frames: usize,
    pub fps: f32,
    /// Píxeles por unidad: los que llevan el logo, más.
    pub density: f32,
}

/// Pone a los huesos el apellido de su ranura. El juego los mueve por su nombre, y
/// lo de la cabeza, lo del cuerpo y las alas se llevan a la vez: si dos se
/// llamaran igual, cada uno movería también los del otro.
pub fn surnamed(mut m: Model, tag: &str) -> Model {
    let new = |n: &str| n.strip_prefix("lex").map_or_else(|| n.to_string(), |rest| format!("lex{tag}{rest}"));
    for b in &mut m.bones {
        (b.name, b.parent) = (new(&b.name), new(&b.parent));
    }
    m
}

/// Un hueso ya creado.
pub fn of<'a>(m: &'a mut Model, name: &str) -> &'a mut Bone {
    let i = m.bones.iter().position(|b| b.name == name).unwrap_or_else(|| panic!("falta el hueso {name}"));
    &mut m.bones[i]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::Pose;

    /// El giro calculado lleva la altura del cubo hacia donde se pide.
    #[test]
    fn a_beam_points_where_it_should() {
        for (up, back) in [([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]), ([1.0, 0.2, 0.3], [0.0, 0.0, 1.0]), ([-0.4, 0.5, -0.9], [0.2, 1.0, 0.0]), ([0.0, -1.0, 0.1], [1.0, 0.0, 0.2]), ([0.3, -0.7, 0.6], [0.0, 1.0, 0.0]), ([0.6, 0.8, 0.0], [0.8, -0.6, 0.0]), ([0.6, 0.8, 0.0], [-0.8, 0.6, 0.0]), ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0])] {
            let pose = Pose::turned(aim(up, back));
            // La vista previa mira con la X al revés.
            let see = |p: V3| {
                let q = pose.at([-p[0], p[1], p[2]]);
                [-q[0], q[1], q[2]]
            };
            let (y, z) = (see([0.0, 1.0, 0.0]), see([0.0, 0.0, 1.0]));
            assert!(long(minus(y, unit(up))) < 1e-3, "{up:?}: {y:?}");
            assert!(dot(z, unit(back)) > 0.0 && dot(z, y).abs() < 1e-3, "{back:?}: {z:?}");
        }
    }

    #[test]
    fn a_curve_goes_through_its_ends() {
        let line = curve(&[[0.0, 0.0, 0.0], [2.0, 3.0, 1.0], [5.0, 1.0, 0.0]], 7);
        assert_eq!((line.len(), line[0]), (8, [0.0, 0.0, 0.0]));
        assert!(long(minus(line[7], [5.0, 1.0, 0.0])) < 1e-3);
        let steps: Vec<f32> = line.windows(2).map(|w| long(minus(w[1], w[0]))).collect();
        assert!(steps.iter().all(|s| (s - steps[0]).abs() < 0.2), "{steps:?}");
    }
}
