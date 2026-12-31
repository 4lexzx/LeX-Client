//! La forja: piezas en cualquier dirección. Cuernos que siguen una curva, aros,
//! placas recortadas y giradas, llamas y dibujos hechos con letras.

use std::sync::{Arc, OnceLock};

use crate::craft::{P2, Plane, Shade};
use crate::model::{Bone, Face, Model, Paint, Rgba, Spot, V3, on_face};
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

type Turned = Arc<dyn Fn(f32, f32, &Spot) -> Rgba + Send + Sync>;
/// Un cuerpo de torno: `profile` (altura y radio, de abajo arriba) da la vuelta alrededor
/// de `at` en `n` caras planas, sin escalones. `open`: se ve también por dentro. `f` recibe
/// por dónde va la vuelta (0 a la izquierda del jugador, 0,25 detrás), la altura y el punto.
pub fn lathe(bone: &mut Bone, at: V3, profile: &[P2], n: usize, open: bool, f: impl Fn(f32, f32, &Spot) -> Rgba + Send + Sync + 'static) {
    turned(bone, at, profile, n, open, Arc::new(f));
}
fn turned(bone: &mut Bone, at: V3, profile: &[P2], n: usize, open: bool, f: Turned) {
    let half = (std::f32::consts::PI / n as f32).tan();
    for i in 0..n {
        let a = (i as f32 + 0.5) / n as f32 * std::f32::consts::TAU;
        let (s, c) = a.sin_cos();
        for w in profile.windows(2) {
            let ([y0, r0], [y1, r1]) = (w[0], w[1]);
            let (p, q) = (plus(at, [c * r0, y0, s * r0]), plus(at, [c * r1, y1, s * r1]));
            let l = long(minus(q, p));
            let g = f.clone();
            let paint = brush(move |v| {
                let (x, t) = (v.at[0] - p[0], ((v.at[1] - p[1]) / l).clamp(0.0, 1.0));
                let r = r0 + (r1 - r0) * t;
                // Cada cara se estrecha con el radio: sin picos en las juntas.
                if x.abs() > half * r + 0.06 { CLEAR } else { g(((a - (x / r.max(0.01)).atan()) / std::f32::consts::TAU).rem_euclid(1.0), y0 + (y1 - y0) * t, v) }
            });
            beam(bone, p, q, [c * (y1 - y0), r0 - r1, s * (y1 - y0)], [2.0 * half * r0.max(r1), 0.1], 0.0, &paint);
            bone.only(if open { &[Face::South, Face::North] } else { &[Face::South] });
        }
    }
}

type Skin = Arc<dyn Fn(f32, f32, f32, &Spot) -> Rgba + Send + Sync>;
/// Un tubo que sigue `line` (cada punto con su radio) en `n` caras planas que se estrechan
/// con él: sin escalones, y en punta donde el radio es cero. `side`: hacia dónde cae el
/// principio de la vuelta. `f` recibe por dónde va la vuelta, lo recorrido, el radio y el
/// punto.
pub fn tube(bone: &mut Bone, line: &[(V3, f32)], side: V3, n: usize, f: impl Fn(f32, f32, f32, &Spot) -> Rgba + Send + Sync + 'static) {
    piped(bone, line, side, n, Arc::new(f));
}
fn piped(bone: &mut Bone, line: &[(V3, f32)], side: V3, n: usize, f: Skin) {
    let last = line.len() - 1;
    let way = |i: usize| unit(minus(line[i + 1].0, line[i].0));
    // El corte de cada junta reparte el ángulo entre sus dos trozos, sin retorcerse.
    let mut u = side;
    let cuts: Vec<[V3; 2]> = (0..=last)
        .map(|i| {
            let d = if i == 0 { way(0) } else if i == last { way(last - 1) } else { unit(plus(way(i - 1), way(i))) };
            u = unit(minus(u, times(d, dot(u, d))));
            [u, cross(d, u)]
        })
        .collect();
    let half = (std::f32::consts::PI / n as f32).tan();
    let mut from = 0.0;
    for i in 0..last {
        let ((o, r0), (e, r1)) = (line[i], line[i + 1]);
        let far = long(minus(e, o));
        for j in 0..n {
            let a = (j as f32 + 0.5) / n as f32 * std::f32::consts::TAU;
            let (s, c) = a.sin_cos();
            let out = |[u, v]: [V3; 2]| plus(times(u, c), times(v, s));
            let (p, q) = (plus(o, times(out(cuts[i]), r0)), plus(e, times(out(cuts[i + 1]), r1)));
            let l = long(minus(q, p));
            let (g, start) = (f.clone(), from);
            let paint = brush(move |v| {
                let (x, t) = (v.at[0] - p[0], ((v.at[1] - p[1]) / l).clamp(0.0, 1.0));
                let r = r0 + (r1 - r0) * t;
                if x.abs() > half * r + 0.06 { CLEAR } else { g(((a + (x / r.max(0.01)).atan()) / std::f32::consts::TAU).rem_euclid(1.0), start + far * t, r, v) }
            });
            beam(bone, p, q, plus(out(cuts[i]), out(cuts[i + 1])), [2.0 * half * r0.max(r1), 0.1], 0.0, &paint);
            bone.only(&[Face::South]);
        }
        from += far;
    }
}

type Flat = Arc<dyn Fn(f32, f32, &Spot) -> Rgba + Send + Sync>;

/// Una cara plana de cuatro esquinas (tres, si `c` y `d` son la misma). El canto de `a` a `b`
/// sale recto y limpio, sin escalones; `out`, hacia qué lado mira. `f` recibe lo que se aparta
/// de ese canto (0 en él, 1 en el de enfrente) y lo recorrido de `a` a `b`, de 0 a 1.
pub fn facet(bone: &mut Bone, corners: [V3; 4], out: V3, f: impl Fn(f32, f32, &Spot) -> Rgba + Send + Sync + 'static) {
    tile(bone, corners, out, Arc::new(f));
}
fn tile(bone: &mut Bone, [a, b, c, d]: [V3; 4], out: V3, f: Flat) {
    let (l, y) = (long(minus(b, a)), unit(minus(b, a)));
    let mut z = cross(y, minus(plus(c, d), times(a, 2.0)));
    if dot(z, out) < 0.0 {
        z = times(z, -1.0);
    }
    let x = cross(y, unit(z));
    let flat = |p: V3| [dot(minus(p, a), x), dot(minus(p, a), y)];
    let (c, d) = (flat(c), flat(d));
    let side = if c[0] + d[0] < 0.0 { -1.0 } else { 1.0 };
    let low = [c[0].min(d[0]).min(0.0), c[1].min(d[1]).min(0.0)];
    let high = [c[0].max(d[0]).max(0.0), c[1].max(d[1]).max(l)];
    // Cuánto queda por dentro del lado que va de `p` a `q`.
    let inside = move |p: P2, q: P2, at: P2| {
        let (u, v) = ([q[0] - p[0], q[1] - p[1]], [at[0] - p[0], at[1] - p[1]]);
        let n = u[0].hypot(u[1]);
        if n < 1e-3 { 9.0 } else { (u[1] * v[0] - u[0] * v[1]) / n * side }
    };
    let paint = brush(move |s| {
        let p = [s.at[0] - a[0], s.at[1] - a[1]];
        let (from, far) = (p[0] * side, inside([0.0, l], c, p).min(inside(d, [0.0, 0.0], p)));
        let across = inside(c, d, p);
        if far < -0.07 || across < -0.07 {
            return CLEAR;
        }
        let wide = if across > 8.9 { from / (c[0] * side).max(0.01) } else { from / (from + across.max(0.0)).max(0.01) };
        f(wide.clamp(0.0, 1.0), (p[1] / l).clamp(0.0, 1.0), s)
    });
    bone.cube([a[0] + low[0], a[1] + low[1], a[2] - 0.1], [high[0] - low[0], high[1] - low[1], 0.1], &paint).spun(a, aim(y, z)).only(&[Face::South]);
}

/// Una hoja con filo: corte en rombo, los dos cantos hacia `side` y al revés, y el nervio en
/// `ridge` (−1 a 1). `line`: punto, ancho y grueso. `f` recibe dónde cae a lo ancho (1 es el
/// canto de `side`), lo recorrido desde el principio y si es la cara de arriba.
pub fn blade(bone: &mut Bone, line: &[(V3, f32, f32)], side: V3, ridge: f32, f: impl Fn(f32, f32, bool, &Spot) -> Rgba + Send + Sync + 'static) {
    let f: Arc<dyn Fn(f32, f32, bool, &Spot) -> Rgba + Send + Sync> = Arc::new(f);
    let last = line.len() - 1;
    let way = |i: usize| unit(minus(line[i + 1].0, line[i].0));
    // En cada junta: los dos cantos y las dos caras del nervio.
    let cuts: Vec<[V3; 4]> = (0..=last)
        .map(|i| {
            let d = if i == 0 { way(0) } else if i == last { way(last - 1) } else { unit(plus(way(i - 1), way(i))) };
            let u = unit(minus(side, times(d, dot(side, d))));
            let (o, wide, thick) = line[i];
            let (v, spine) = (cross(d, u), plus(o, times(u, wide / 2.0 * ridge)));
            [plus(o, times(u, wide / 2.0)), minus(o, times(u, wide / 2.0)), plus(spine, times(v, thick / 2.0)), minus(spine, times(v, thick / 2.0))]
        })
        .collect();
    let mut from = 0.0;
    for i in 0..last {
        let (p, q) = (cuts[i], cuts[i + 1]);
        let l = long(minus(line[i + 1].0, line[i].0));
        let up = minus(p[2], p[3]);
        for (e, k) in [(0usize, 1.0f32), (1, -1.0)] {
            for top in [true, false] {
                let r = if top { 2 } else { 3 };
                let (g, start) = (f.clone(), from);
                tile(bone, [p[e], q[e], q[r], p[r]], if top { up } else { times(up, -1.0) }, Arc::new(move |s, t, spot| g(k + (ridge - k) * s, start + l * t, top, spot)));
            }
        }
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

/// Más claro (con más de 0) o más oscuro. Lo que brilla se queda como está.
pub fn lighter(c: Rgba, k: f32) -> Rgba {
    if c[3] < 255 {
        return c;
    }
    let f = |v: u8| if k > 0.0 { v as f32 + (255.0 - v as f32) * k * 0.6 } else { v as f32 * (1.0 + k) } as u8;
    [f(c[0]), f(c[1]), f(c[2]), c[3]]
}

/// Lo que hay en cada cubito de una talla: aire, algo que no se dibuja pero tapa, o material.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Bit {
    Air,
    Core,
    Full,
}
/// Las casillas vacías que se admiten en una lámina con tal de ahorrarse otra.
const SPARE: i32 = 56;
struct Block {
    low: V3,
    cell: f32,
    n: [i32; 3],
    bits: Vec<Bit>,
}
impl Block {
    fn at(&self, c: [i32; 3]) -> Bit {
        if (0..3).any(|i| c[i] < 0 || c[i] >= self.n[i]) { Bit::Air } else { self.bits[((c[2] * self.n[1] + c[1]) * self.n[0] + c[0]) as usize] }
    }
    /// La luz de un punto de una cara: los cantos que dan al aire, claros por arriba y oscuros
    /// por abajo; junto a lo que sobresale, sombra.
    fn light(&self, c: [i32; 3], [axis, u, v]: [usize; 3], way: i32, at: V3) -> f32 {
        let mut light = match (axis, way) {
            (1, 1) => 0.12,
            (1, _) => -0.24,
            (0, _) => -0.06,
            _ => 0.0,
        };
        for t in [u, v] {
            let x = (at[t] - self.low[t]) / self.cell - c[t] as f32;
            for to in [1, -1] {
                let near = if to > 0 { 1.0 - x } else { x };
                let mut beside = c;
                beside[t] += to;
                let mut above = beside;
                above[axis] += way;
                light += if self.at(above) != Bit::Air {
                    if t == 1 && to > 0 { -0.36 + near * 0.16 } else { -0.2 + near * 0.14 }
                } else if self.at(beside) == Bit::Air && near <= 0.5 {
                    match (t, to) {
                        (1, 1) => 0.28,
                        (1, _) => -0.14,
                        (2, -1) => 0.16,
                        _ => 0.07,
                    }
                } else {
                    0.0
                };
            }
        }
        light.clamp(-0.6, 0.5)
    }
}
/// Una talla de cubitos de lado `cell` entre `low` y `high`. `what` dice qué hay en el centro
/// de cada uno, y `f` pinta un punto de dentro del cubito según la cara por la que se ve.
/// Solo se ponen las caras que dan al aire, juntas las que quedan al ras.
pub fn voxels(bone: &mut Bone, area: [V3; 2], cell: f32, what: impl Fn(V3) -> Bit, f: impl Fn(V3, Face) -> Rgba + Send + Sync + 'static) {
    voxels_with(bone, area, cell, SPARE, &what, false, Arc::new(move |p, face, _| f(p, face)));
}
/// Cómo se pinta un cubito: un punto de dentro, la cara por la que se ve y el momento.
pub type Skinned = Arc<dyn Fn(V3, Face, f32) -> Rgba + Send + Sync>;
/// Lo mismo, diciendo cuántas casillas vacías se admiten en una lámina (`spare`) y si el
/// dibujo cambia de un momento a otro (`live`).
pub fn voxels_with(bone: &mut Bone, [low, high]: [V3; 2], cell: f32, spare: i32, what: &dyn Fn(V3) -> Bit, live: bool, f: Skinned) {
    let n: [i32; 3] = std::array::from_fn(|i| ((high[i] - low[i]) / cell).round() as i32);
    let mut bits = Vec::with_capacity((n[0] * n[1] * n[2]) as usize);
    let mut full: Vec<[i32; 3]> = Vec::new();
    for z in 0..n[2] {
        for y in 0..n[1] {
            for x in 0..n[0] {
                let c = [x, y, z];
                let b = what(std::array::from_fn(|i| low[i] + (c[i] as f32 + 0.5) * cell));
                if b == Bit::Full {
                    full.push(c);
                }
                bits.push(b);
            }
        }
    }
    let block = Arc::new(Block { low, cell, n, bits });
    for (face, axis, way) in [(Face::North, 2, -1), (Face::South, 2, 1), (Face::East, 0, 1), (Face::West, 0, -1), (Face::Up, 1, 1), (Face::Down, 1, -1)] {
        let (u, v) = [(2, 1), (0, 2), (0, 1)][axis];
        let mut open: Vec<Vec<[i32; 2]>> = vec![Vec::new(); n[axis] as usize];
        for c in &full {
            let mut d = *c;
            d[axis] += way;
            if block.at(d) == Bit::Air {
                open[c[axis] as usize].push([c[u], c[v]]);
            }
        }
        for (layer, cells) in open.into_iter().enumerate().filter(|(_, c)| !c.is_empty()) {
            // Las manchas de caras seguidas, cada una con su número.
            let place = |[i, j]: [i32; 2]| (j * n[u] + i) as usize;
            let mut spots = vec![0u16; (n[u] * n[v]) as usize];
            for c in &cells {
                spots[place(*c)] = u16::MAX;
            }
            let mut areas = Vec::new();
            for start in cells {
                if spots[place(start)] != u16::MAX {
                    continue;
                }
                let me = areas.len() as u16 + 1;
                let (mut from, mut to, mut left) = (start, start, vec![start]);
                spots[place(start)] = me;
                while let Some([i, j]) = left.pop() {
                    from = [from[0].min(i), from[1].min(j)];
                    to = [to[0].max(i), to[1].max(j)];
                    for c in [[i + 1, j], [i - 1, j], [i, j + 1], [i, j - 1]] {
                        if (0..n[u]).contains(&c[0]) && (0..n[v]).contains(&c[1]) && spots[place(c)] == u16::MAX {
                            spots[place(c)] = me;
                            left.push(c);
                        }
                    }
                }
                areas.push((me, from, to));
            }
            // Las que caen cerca comparten lámina: menos piezas a cambio de algo de hueco.
            let room = |from: [i32; 2], to: [i32; 2]| (to[0] - from[0] + 1) * (to[1] - from[1] + 1);
            let mut names: Vec<u16> = (0..=areas.len() as u16).collect();
            let mut i = 0;
            while i < areas.len() {
                let (mut j, mut grew) = (i + 1, false);
                while j < areas.len() {
                    let (a, b) = (areas[i], areas[j]);
                    let from = [a.1[0].min(b.1[0]), a.1[1].min(b.1[1])];
                    let to = [a.2[0].max(b.2[0]), a.2[1].max(b.2[1])];
                    if room(from, to) - room(a.1, a.2) - room(b.1, b.2) > spare {
                        j += 1;
                        continue;
                    }
                    areas[i] = (a.0, from, to);
                    for n in names.iter_mut().filter(|n| **n == b.0) {
                        *n = a.0;
                    }
                    areas.swap_remove(j);
                    grew = true;
                }
                if !grew {
                    i += 1;
                }
            }
            for s in &mut spots {
                *s = names[*s as usize];
            }
            let spots = Arc::new(spots);
            for (me, from, to) in areas {
                let (mut origin, mut size) = ([0.0; 3], [0.0; 3]);
                origin[axis] = low[axis] + (layer as i32 + i32::from(way > 0)) as f32 * cell;
                for (t, k) in [(u, 0), (v, 1)] {
                    origin[t] = low[t] + from[k] as f32 * cell;
                    size[t] = (to[k] - from[k] + 1) as f32 * cell;
                }
                let (block, spots, f) = (block.clone(), spots.clone(), f.clone());
                let look = move |at: V3, time: f32| -> Rgba {
                    let mut c = [0; 3];
                    c[axis] = layer as i32;
                    for t in [u, v] {
                        c[t] = (((at[t] - block.low[t]) / block.cell).floor() as i32).clamp(0, block.n[t] - 1);
                    }
                    if spots[(c[v] * block.n[u] + c[u]) as usize] != me {
                        return CLEAR;
                    }
                    let mut within = at;
                    within[axis] -= way as f32 * block.cell * 0.5;
                    lighter(f(within, face, time), block.light(c, [axis, u, v], way, at))
                };
                // Si no cambia se pinta una vez, aunque la textura tenga varios momentos.
                let done: OnceLock<([i32; 2], Vec<Rgba>)> = OnceLock::new();
                let paint = brush(move |s| {
                    let one = |x: i32, y: i32| look(on_face(face, origin, size, (x as f32 + 0.5) / s.w as f32, (y as f32 + 0.5) / s.h as f32), s.time);
                    if live {
                        return one(s.x, s.y);
                    }
                    let (area, art) = done.get_or_init(|| ([s.w, s.h], (0..s.w * s.h).map(|i| one(i % s.w, i / s.w)).collect()));
                    if *area == [s.w, s.h] { art[(s.y * s.w + s.x) as usize] } else { one(s.x, s.y) }
                });
                bone.cube(origin, size, &paint).only(&[face]);
            }
        }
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

/// Pelo en mechones acabados en punta: `u`, a lo largo; `v`, de abajo (−1) arriba (1).
pub fn tufts(r: Ramp, u: f32, v: f32, seed: i32, base: f32) -> Rgba {
    let (n, t) = ((u / 1.5).floor() as i32, (u / 1.5).rem_euclid(1.0));
    let side = (t - 0.35 - chance(n, seed, 4) * 0.3).abs() * 2.0;
    let low = -0.94 + chance(n, seed, 3) * 0.3 + side.powf(1.3) * 0.95;
    if v < low {
        return CLEAR;
    }
    let strand = chance((u * 4.0).floor() as i32, seed, 7) - 0.5;
    r.at(base + strand * 0.2 + (1.0 - (v - low) / 0.55).clamp(0.0, 1.0) * 0.28)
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
