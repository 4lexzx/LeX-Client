//! Lo que va pegado a la cabeza: una funda con el tamaño justo para tapar la segunda capa de
//! la skin, pintada por fuera, y encima relieves muy finos. Así una máscara no hace la cabeza
//! más grande. Con un casco de armadura puesto crece lo justo para que se siga viendo.

use super::*;
use crate::craft::{P2, inside, lerp, sub};
use crate::model::Spot;

/// Del centro de la cabeza a la funda; la segunda capa de la skin llega a 4,5.
pub const H: f32 = 4.57;
/// La altura del medio de la cabeza, y lo que ocupa la funda de abajo arriba.
pub const MID: f32 = 28.0;
pub const SPAN: [f32; 2] = [MID - H, MID + H];
/// El grano del dibujo.
pub const PX: f32 = 8.0;

/// El hueso del que cuelga lo que va pegado.
pub fn snug(m: &mut Model) -> &mut Bone {
    snug_at(m, 1.0)
}
/// Lo mismo para lo que tapa la cabeza entera: `k` veces la funda.
pub fn snug_at(m: &mut Model, k: f32) -> &mut Bone {
    of(m, "lexAjuste").scales(k + raw("(variable.lex_he ?? 0)") * (1.13 - k));
    m.bone("lexFunda", "lexCabeza", [0.0, MID, 0.0])
}
/// Lo que se apartan de lo normal los ojos de tu skin: 0, donde los tiene casi todo el
/// mundo; con menos de 0, más abajo.
pub fn sight() -> M {
    raw("(variable.lex_ey ?? 0)")
}

/// Una forma del dibujo: contorno, color y relieve pintado (el canto que mira hacia arriba,
/// claro; el que mira hacia abajo, oscuro).
#[derive(Clone, Copy)]
pub struct Shape {
    line: &'static [P2],
    ramp: Ramp,
    tone: f32,
    swell: P2,
    rim: f32,
    rough: f32,
    look: Look,
    /// Lo que sobresale: en el borde, por dentro y lo que sube por cada unidad.
    up: Option<V3>,
}
#[derive(Clone, Copy, PartialEq)]
enum Look {
    Flat,
    Sleek,
    Lit,
    Gone,
}
pub const fn shape(line: &'static [P2], ramp: Ramp, tone: f32) -> Shape {
    Shape { line, ramp, tone, swell: [0.34, 0.2], rim: 0.0, rough: 0.05, look: Look::Flat, up: None }
}
/// Un hueco: por aquí se ve la cara de verdad.
pub const fn hole(line: &'static [P2]) -> Shape {
    Shape { look: Look::Gone, up: Some([0.0; 3]), ..shape(line, INK, 0.0) }
}
impl Shape {
    /// Lo ancho del canto pintado y cuánto se nota.
    pub const fn swell(self, wide: f32, much: f32) -> Shape {
        Shape { swell: [wide, much], ..self }
    }
    /// Con el contorno oscuro.
    pub const fn rim(self, wide: f32) -> Shape {
        Shape { rim: wide, ..self }
    }
    /// Lo sucio que está el color.
    pub const fn rough(self, much: f32) -> Shape {
        Shape { rough: much, ..self }
    }
    /// Pulido: los tonos pasan de uno a otro sin escalones.
    pub const fn sleek(self) -> Shape {
        Shape { look: Look::Sleek, ..self }
    }
    pub const fn lit(self) -> Shape {
        Shape { look: Look::Lit, ..self }
    }
    /// Lo que sobresale, con el canto a plomo.
    pub const fn up(self, high: f32) -> Shape {
        Shape { up: Some([high, high, 0.0]), ..self }
    }
    /// Lo que sobresale, abombado: `from` en el borde y hasta `to`, a `slope` por unidad.
    pub const fn dome(self, from: f32, to: f32, slope: f32) -> Shape {
        Shape { up: Some([from, to, slope]), ..self }
    }
}

/// Lo que falta para salirse de una forma y hacia dónde queda ese borde. Con `both`, el eje
/// de simetría no cuenta como borde.
pub fn depth(line: &[P2], p: P2, both: bool) -> Option<(f32, P2)> {
    if !inside(line, p) {
        return None;
    }
    let mut best = (f32::MAX, [0.0, 1.0]);
    for i in 0..line.len() {
        let (a, b) = (line[i], line[(i + 1) % line.len()]);
        if both && a[0].abs() < 0.01 && b[0].abs() < 0.01 {
            continue;
        }
        let (u, v) = (sub(b, a), sub(p, a));
        let t = ((u[0] * v[0] + u[1] * v[1]) / (u[0] * u[0] + u[1] * u[1]).max(1e-6)).clamp(0.0, 1.0);
        let off = [u[0] * t - v[0], u[1] * t - v[1]];
        let d = off[0].hypot(off[1]);
        if d < best.0 {
            best = (d, [off[0] / d.max(1e-4), off[1] / d.max(1e-4)]);
        }
    }
    Some(best)
}

/// El color de un dibujo en un punto: manda la última forma que lo cubre. Con `both`, el
/// dibujo lleva solo la mitad izquierda de quien se lo pone y la otra es su reflejo.
pub fn drawn(art: &[Shape], p: P2, both: bool) -> Rgba {
    let k = if both && p[0] < 0.0 { -1.0 } else { 1.0 };
    let q = [p[0] * k, p[1]];
    for s in art.iter().rev() {
        let Some((d, out)) = depth(s.line, q, both) else { continue };
        if s.look == Look::Gone {
            return CLEAR;
        }
        if d < s.rim {
            return s.ramp.at(0.0);
        }
        let light = out[1] * 0.94 - out[0] * k * 0.3;
        let edge = (1.0 - d / s.swell[0].max(0.01)).clamp(0.0, 1.0);
        let grit = (cloud(p[0] * 0.9, p[1] * 0.9, 7) - 0.5) * 2.0 + chance((p[0] * PX).floor() as i32, (p[1] * PX).floor() as i32, 3) - 0.5;
        let t = s.tone + light * s.swell[1] * edge + grit * s.rough;
        return match s.look {
            Look::Lit => s.ramp.glow(t),
            Look::Sleek => s.ramp.smooth(t),
            _ => s.ramp.at(t),
        };
    }
    CLEAR
}

/// Lo que sobresale un dibujo en un punto: manda la última forma con altura que lo cubre.
pub fn raised(art: &[Shape], p: P2, both: bool) -> f32 {
    let q = if both { [p[0].abs(), p[1]] } else { p };
    for s in art.iter().rev() {
        let Some([from, to, slope]) = s.up else { continue };
        if slope == 0.0 {
            if inside(s.line, q) {
                return to;
            }
        } else if let Some((d, _)) = depth(s.line, q, both) {
            return if slope > 0.0 { (from + d * slope).min(to) } else { (from + d * slope).max(to) };
        }
    }
    0.0
}

/// Lo que mide cada escalón de una talla, dónde empieza (a ras de la segunda capa de la skin)
/// y hasta dónde puede llegar.
pub const STEP: f32 = 0.25;
const SKIN: f32 = 4.5;
const REACH: f32 = 7.0;
/// El punto del dibujo que le toca a un punto del aire.
pub fn unfold([x, y, z]: V3) -> P2 {
    let (dx, dy, dz) = (x.abs(), y - MID, z.abs());
    let k = if x < 0.0 { -1.0 } else { 1.0 };
    if dy > dx.max(dz) + 0.01 {
        [x, SPAN[1] + z + H]
    } else if -dy > dx.max(dz) + 0.01 {
        [x, SPAN[0] - z - H]
    } else if dz < dx - 0.01 {
        [k * (z + 2.0 * H), y]
    } else if z < 0.0 {
        [x, y]
    } else {
        [k * (4.0 * H - dx), y]
    }
}
/// La talla: escalones de verdad sobre la cabeza, con el alto que diga `up` en cada punto del
/// dibujo y sus colores. Donde no sobresale nada queda la funda, o tu cara. Por los bordes
/// llega hasta la piel, para que no se vea hueco de lado.
pub fn relief(b: &mut Bone, up: impl Fn(P2) -> f32, art: impl Fn(P2) -> Rgba + Send + Sync + 'static) {
    let n = (REACH * 2.0 / STEP).round() as usize;
    // Lo que sobresale cada cara, mirado una sola vez por casilla.
    let seen = std::cell::RefCell::new(vec![f32::NAN; 6 * n * n]);
    let rise = |axis: usize, c: V3| -> f32 {
        let q: V3 = std::array::from_fn(|i| { let o = if i == 1 { MID } else { 0.0 }; o + (c[i] - o).clamp(-SKIN + STEP * 0.5, SKIN - STEP * 0.5) });
        let over = c[axis] > if axis == 1 { MID } else { 0.0 };
        let (s, t) = [(q[2], q[1] - MID), (q[0], q[2]), (q[0], q[1] - MID)][axis];
        let cell = |v: f32| ((v + REACH) / STEP) as usize;
        let i = ((axis * 2 + usize::from(over)) * n + cell(t)) * n + cell(s);
        let known = seen.borrow()[i];
        if !known.is_nan() {
            return known;
        }
        let k = if c[0] < 0.0 { -1.0 } else { 1.0 };
        let p = match (axis, over) {
            (0, _) => [k * (q[2] + 2.0 * H), q[1]],
            (1, true) => [q[0], SPAN[1] + q[2] + H],
            (1, false) => [q[0], SPAN[0] - q[2] - H],
            (_, true) => [k * (4.0 * H - q[0].abs()), q[1]],
            _ => [q[0], q[1]],
        };
        let high = up(p);
        seen.borrow_mut()[i] = high;
        high
    };
    let reach = [[-REACH, MID - REACH, -REACH], [REACH, MID + REACH, REACH]];
    voxels(
        b,
        reach,
        STEP,
        |c| {
            let d = [c[0].abs() - SKIN, (c[1] - MID).abs() - SKIN, c[2].abs() - SKIN];
            if d.iter().any(|d| *d > 0.0) {
                if (0..3).all(|i| d[i] <= 0.0 || rise(i, c) > d[i] - 0.01) { Bit::Full } else { Bit::Air }
            } else if d.iter().all(|d| *d < -0.5) {
                Bit::Core
            } else if (0..3).any(|i| d[i] > -0.5 && rise(i, c) > 0.1) {
                Bit::Full
            } else {
                Bit::Air
            }
        },
        move |p, _| art(unfold(p)),
    );
}

/// La funda: `f` recibe el punto con la cabeza desplegada. A lo ancho, 0 es el medio de la
/// cara; 4,57, la esquina; 9,14, la oreja, y 18,3, el medio de la nuca (positivo, hacia la
/// izquierda de quien la lleva). A lo alto sigue por encima de la frente hasta la coronilla.
pub fn shell(b: &mut Bone, f: impl Fn(P2, &Spot) -> Rgba + Send + Sync + 'static) {
    b.cube([-H, SPAN[0], -H], [H * 2.0; 3], &brush(move |s| f(spread(s), s)));
}
fn spread(s: &Spot) -> P2 {
    let [x, y, z] = s.at;
    match s.face {
        Face::North => [x, y],
        Face::East => [z + 2.0 * H, y],
        Face::West => [-z - 2.0 * H, y],
        Face::South => [(4.0 * H - x.abs()) * if x < 0.0 { -1.0 } else { 1.0 }, y],
        Face::Up => [x, SPAN[1] + z + H],
        Face::Down => [x, SPAN[0] - z - H],
    }
}
/// Dónde queda un punto del dibujo, `out` por encima de la funda.
pub fn over(p: P2, out: f32) -> V3 {
    let (a, k) = (p[0].abs(), if p[0] < 0.0 { -1.0 } else { 1.0 });
    if p[1] > SPAN[1] + 0.01 {
        [p[0], SPAN[1] + out, p[1] - SPAN[1] - H]
    } else if a <= H + 0.01 {
        [p[0], p[1], -H - out]
    } else if a <= 3.0 * H {
        [k * (H + out), p[1], a - 2.0 * H]
    } else {
        [k * (4.0 * H - a), p[1], H + out]
    }
}
/// Un relieve tallado: la silueta `base` apoya a `from` de la funda y `top` queda a `to`; los
/// costados son caras inclinadas que cogen la luz. Va pintado con el mismo dibujo. Los dos
/// contornos, con los mismos puntos y en el mismo orden, sobre una sola cara de la cabeza.
pub fn carved(b: &mut Bone, base: &[P2], top: &[P2], [from, to]: P2, f: impl Fn(P2) -> Rgba + Clone + Send + Sync + 'static) {
    let n = base.len();
    let mid = top.iter().fold([0.0, 0.0], |m, p| [m[0] + p[0] / n as f32, m[1] + p[1] / n as f32]);
    for i in 0..n {
        let j = (i + 1) % n;
        let (a, e, c, d) = (base[i], base[j], top[j], top[i]);
        let along = sub(e, a);
        let l = along[0].hypot(along[1]).max(1e-4);
        let half = lerp(a, e, 0.5);
        let mut n = [along[1] / l, -along[0] / l];
        if n[0] * (half[0] - mid[0]) + n[1] * (half[1] - mid[1]) < 0.0 {
            n = [-n[0], -n[1]];
        }
        let hint = minus(over([half[0] + n[0] * 0.3, half[1] + n[1] * 0.3], 0.5), over(half, 0.0));
        let (f, light) = (f.clone(), n[1] * 0.34 - n[0] * 0.1);
        facet(b, [over(a, from), over(e, from), over(c, to), over(d, to)], hint, move |s, t, _| {
            // Un poco hacia dentro, para no coger el color de fuera.
            let p = lerp(lerp(a, e, t), lerp(d, c, t), 0.25 + s * 0.75);
            lighter(f(p), light)
        });
    }
    cap(b, top, to, f);
}
/// La tapa de un relieve: una lámina con la silueta de `line`.
pub fn cap(b: &mut Bone, line: &[P2], out: f32, f: impl Fn(P2) -> Rgba + Send + Sync + 'static) {
    let (mut low, mut high) = ([f32::MAX; 2], [f32::MIN; 2]);
    for p in line {
        for i in 0..2 {
            (low[i], high[i]) = (low[i].min(p[i]), high[i].max(p[i]));
        }
    }
    let line = line.to_vec();
    let paint = brush(move |s| {
        let p = spread(s);
        let near = (0..line.len()).map(|i| segment(p, line[i], line[(i + 1) % line.len()]).0).fold(f32::MAX, f32::min);
        if inside(&line, p) || near < 0.06 { f(p) } else { CLEAR }
    });
    let (o, e) = (over(low, out), over(high, out));
    let from = [0, 1, 2].map(|i| o[i].min(e[i]));
    let size = [0, 1, 2].map(|i| (o[i] - e[i]).abs().max(0.02));
    let middle = lerp(low, high, 0.5);
    let face = if middle[1] > SPAN[1] { Face::Up } else if middle[0].abs() <= H { Face::North } else if middle[0] > 3.0 * H || middle[0] < -3.0 * H { Face::South } else if middle[0] > 0.0 { Face::East } else { Face::West };
    let from = match face {
        Face::North => from,
        Face::East | Face::South | Face::Up => {
            let i = match face { Face::East => 0, Face::Up => 1, _ => 2 };
            let mut v = from;
            v[i] -= 0.02;
            v
        }
        _ => from,
    };
    b.cube(from, size, &paint).only(&[face]);
}
/// Los mismos puntos en el otro lado de la cara.
pub fn other(line: &[P2]) -> Vec<P2> {
    line.iter().map(|p| [-p[0], p[1]]).collect()
}
/// Un contorno encogido hacia su centro, para la parte de arriba de un relieve.
pub fn inset(line: &[P2], by: f32) -> Vec<P2> {
    let n = line.len() as f32;
    let mid = line.iter().fold([0.0, 0.0], |m, p| [m[0] + p[0] / n, m[1] + p[1] / n]);
    line.iter()
        .map(|p| {
            let v = sub(*p, mid);
            let l = v[0].hypot(v[1]).max(1e-3);
            let k = (1.0 - by / l).max(0.2);
            [mid[0] + v[0] * k, mid[1] + v[1] * k]
        })
        .collect()
}
/// Una lámina con luz propia pegada a la cara, en su propio hueso.
pub fn decal(b: &mut Bone, c: P2, half: P2, out: f32, f: impl Fn(P2, f32) -> Rgba + Send + Sync + 'static) {
    b.cube([c[0] - half[0], c[1] - half[1], -H - out], [half[0] * 2.0, half[1] * 2.0, 0.02], &brush(move |s| f([s.at[0] - c[0], s.at[1] - c[1]], s.time))).only(&[Face::North]);
}
/// El contorno en el lado que toca.
pub fn sided(line: &[P2], k: f32) -> Vec<P2> {
    if k > 0.0 { line.to_vec() } else { other(line) }
}
/// Una placa plana de cuatro esquinas, pintada según el punto del aire en el que cae.
pub fn slab(b: &mut Bone, [p, q, r, s]: [V3; 4], out: V3, f: impl Fn(V3) -> Rgba + Send + Sync + 'static) {
    let light = unit(out);
    let light = light[1] * 0.2 - light[2] * 0.05;
    facet(b, [p, q, r, s], out, move |across, along, _| lighter(f(between(between(p, q, along), between(s, r, along), across)), light));
}
/// Una oreja en punta de tres caras: la de delante, la de fuera y la de dentro. `f` recibe
/// cuál es (0, la de delante), lo que sube, de 0 a 1, y lo lejos que queda del borde.
pub fn ear(b: &mut Bone, [inner, outer, back]: [V3; 3], tip: V3, f: impl Fn(u8, f32, f32) -> Rgba + Clone + Send + Sync + 'static) {
    let mid = times(plus(plus(inner, outer), plus(back, tip)), 0.25);
    for (n, (p, q)) in [(inner, outer), (outer, back), (back, inner)].into_iter().enumerate() {
        let f = f.clone();
        let (side, up) = (minus(q, p), minus(tip, p));
        let foot = dot(up, side) / dot(side, side).max(1e-4);
        let out = minus(times(plus(plus(p, q), tip), 1.0 / 3.0), mid);
        facet(b, [p, q, tip, tip], out, move |s, t, _| f(n as u8, s, (t - s * foot).min(1.0 - t - s * (1.0 - foot))));
    }
}
