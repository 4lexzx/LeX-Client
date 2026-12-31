//! Lo de leyenda: las miradas que arden, la melena de oro y el sombrero de paja.

use std::f32::consts::TAU;

use super::fit::*;
use super::*;
use crate::craft::{P2, jagged, near};
use crate::hands::{arcs, sheet};

const THUNDER: Ramp = Ramp([0x12307E, 0x2064D8, 0x3FA8FF, 0x8ADBFF, 0xD6F6FF, 0xFFFFFF]);
const GOLDEN: Ramp = Ramp([0x8A5410, 0xC07F16, 0xE9AF28, 0xF9D149, 0xFFE98E, 0xFFFADC]);
const STRAW: Ramp = Ramp([0x6A4A18, 0x99702A, 0xC79A40, 0xE6BF5E, 0xF7DB8A, 0xFFF4C8]);
/// Por debajo de los ojos, para que la mirada salga de ellos.
const GAZE: f32 = 27.6;

// --- miradas ---

/// Una lengua de fuego que corre hacia atrás: `d`, de 0 a 1 a lo largo; `v`, de −1 a 1.
fn streak(d: f32, v: f32, time: f32, seed: u32) -> Option<f32> {
    let lick = |t: f32| cloud(d * 5.0 - t * 4.0 + seed as f32, v * 1.6, seed);
    let lick = lick(time) * (1.0 - time) + lick(time - 1.0) * time;
    let bend = (d * 7.0 - time * TAU + seed as f32).sin() * d * 0.3;
    let edge = (1.0 - d).powf(0.7) * (0.42 + lick * 0.95) * (0.55 + d * 0.8).min(1.0);
    let off = (v - bend).abs();
    (off < edge && d < 0.62 + lick * 0.6).then(|| 1.02 - off / edge.max(0.05) * 0.4 - d * 0.5)
}
/// Los ojos encendidos, pegados a la cara y a la altura de los de tu skin.
fn burning_eyes(m: &mut Model, r: Ramp) {
    snug(m).moves("", sight(), "");
    for (k, side) in SIDES {
        let at = [k * 2.05, GAZE, -H];
        let b = m.bone(&format!("lexOjo{side}"), "lexFunda", at);
        b.motion.scale = [(1.0 + own(0) * 0.16).to_string(), (1.0 + own(0) * 0.34 - clamp(sin(life() * 59.0) * 30.0 - 29.0, 0.0, 1.0) * 0.9 + buzz(620.0, 0.0) * 0.04).to_string(), String::new()];
        decal(b, [at[0], at[1]], [1.65, 1.15], 0.05, move |[x, y], _| {
            // Rasgado hacia la sien; blanco en el centro.
            let y = y - x * k * 0.24;
            let t = 1.0 - (x / 1.6).powi(2);
            let off = y.abs() / (0.72 * t).max(0.01);
            if t <= 0.0 || off > 1.0 { CLEAR } else if off < 0.46 && x.abs() < 0.95 { lit(0xFFFFFF) } else { r.glow(0.98 - off * 0.3 - x.abs() * 0.12) }
        });
    }
}

/// Mirada ardiente: tus ojos encendidos y dos estelas de fuego que se pegan a las sienes.
/// Cada cierto tiempo estallan en una llamarada.
pub fn gaze() -> Model {
    let mut m = base("head-gaze", 4.4);
    let c = C.turn();
    m.before.push(C.set(0, keys(&c, &[(0.08, 0.0), (0.2, 1.15), (0.28, 1.0), (0.76, 1.0), (0.94, 0.0)]) * C.now()));
    m.before.push(C.set(1, clamp((&c - 0.14) * 2.6, 0.0, 1.0) * C.now()));
    burning_eyes(&mut m, FIRE);
    // La estela corre por la propia cabeza, del ojo a la nuca.
    let b = m.bone("lexEstelas", "lexFunda", [0.0, GAZE, 0.0]);
    b.motion.scale = [String::new(), (0.82 + own(0) * 0.6).to_string(), String::new()];
    shell(b, |p, s| {
        let d = (p[0].abs() - 2.7) / 11.5;
        if d <= 0.0 { CLEAR } else { streak(d, (p[1] - GAZE - 0.25 - d * 1.3) / 1.35, s.time, 3).map_or(CLEAR, |t| FIRE.glow(t)) }
    });
    b.only(&[Face::North, Face::East, Face::West]);
    for (k, side) in SIDES {
        // Y una llama fina que sube desde el rabillo del ojo.
        let at = [k * 3.5, GAZE + 0.2, -H - 0.1];
        let b = m.bone(&format!("lexLlama{side}"), "lexFunda", at).turn([-26.0, 0.0, k * 26.0]);
        b.rotates(min(pace(), 1.2) * -24.0 + sin(life() * 170.0 + k * 60.0) * 6.0, "", trail(1) * 0.8);
        b.scales(0.62 + own(0) * 0.62 + buzz(480.0, k * 40.0) * 0.06);
        flame(b, minus(at, [0.0, 0.4, 0.0]), 1.3, 3.6, FIRE, if k > 0.0 { 5 } else { 11 });
        glint(&mut m, &format!("lexBrillo{side}"), "lexFunda", [k * 2.05, GAZE, -5.1], 3.8, 0xFFD27A, arc(&c, 0.1, 0.18, 0.22, 0.4) * C.now());
        sparks(&mut m, &format!("lexAscua{side}"), "lexFunda", [k * 3.6, GAZE + 0.6, -4.2], 3, 7.0, 0.32, [lit(0xFF8A1F), lit(0xFFE08A)], 0.5 + own(0) * 0.6);
    }
    burst(&mut m, "lexEstallido", "lexFunda", [0.0, GAZE, -5.0], 10, 7.0, 0.42, [lit(0xFF7A1E), lit(0xFFE89A)], own(1));
    m
}

/// Mirada de trueno: los ojos de un azul casi blanco, con rayos que corren por las sienes.
/// Carga, y una corona de relámpagos le da la vuelta a la cabeza.
pub fn thunder() -> Model {
    let mut m = base("head-thunder", 4.4);
    let c = C.turn();
    m.before.push(C.set(0, keys(&c, &[(0.08, 0.0), (0.26, 0.7), (0.3, 1.25), (0.38, 1.0), (0.74, 1.0), (0.9, 0.0)]) * C.now()));
    m.before.push(C.set(1, clamp((&c - 0.28) * 3.0, 0.0, 1.0) * C.now()));
    burning_eyes(&mut m, THUNDER);
    // Los rayos, por la piel: ocho dibujos distintos, con sus huecos.
    let bolts: Vec<Vec<Vec<P2>>> = (0..16u32)
        .map(|t| {
            (0..3u32)
                .filter(|i| (t + i * 3) % 8 < 5)
                .map(|i| {
                    let r = |j: i32| chance(j, (i + t * 5) as i32, 77) - 0.5;
                    jagged([2.9, GAZE], [9.6 + r(1) * 5.0, 28.6 + r(2) * 6.4], 0.26, 4, 90 + t * 13 + i)
                })
                .collect()
        })
        .collect();
    let b = m.bone("lexRayos", "lexFunda", [0.0, GAZE, 0.0]);
    b.motion.scale = [String::new(), (0.8 + own(0) * 0.45).to_string(), String::new()];
    shell(b, move |p, s| {
        let set = &bolts[((s.time * 8.0) as usize).min(7) + if p[0] > 0.0 { 8 } else { 0 }];
        let q = [p[0].abs(), p[1]];
        let d = set.iter().map(|l| near(l, q)).map(|(d, t)| d + t * 0.07).fold(9.0f32, f32::min);
        if d < 0.12 { THUNDER.glow(1.0) } else if d < 0.27 { THUNDER.glow(0.5) } else { CLEAR }
    });
    b.only(&[Face::North, Face::East, Face::West]);
    for (k, side) in SIDES {
        let at = [k * 3.0, GAZE + 0.2, -4.9];
        let b = m.bone(&format!("lexArco{side}"), "lexFunda", at);
        b.rotates("", "", floor(life() * 9.0) * 77.0).scales(grown(0.45 + own(0) * 0.65));
        arcs(b, at, 4.4, 0, if k > 0.0 { 5 } else { 12 }, 5, THUNDER);
        glint(&mut m, &format!("lexBrillo{side}"), "lexFunda", [k * 2.05, GAZE, -5.1], 4.2, 0xD6F6FF, arc(&c, 0.24, 0.3, 0.34, 0.5) * C.now() * 1.2);
    }
    // La corona de relámpagos.
    let hub = [0.0, 31.0, 0.0];
    for (i, (r, tilt, speed)) in [(7.6f32, 14.0f32, 320.0f32), (6.8, -18.0, -260.0)].into_iter().enumerate() {
        let b = m.bone(&format!("lexCorona{i}"), "lexFunda", hub).turn([tilt, 0.0, tilt * 0.6]);
        b.rotates("", life() * speed, "").scales(grown(own(0) * clamp(own(1) * 4.0, 0.0, 1.0)));
        hoop(b, hub, [r, 0.0, 0.0], [0.0, 0.0, r], 14, [0.0, 0.86], [2.0, 0.06], move |a| {
            if !matches!(a.spot.face, Face::North | Face::South) {
                return CLEAR;
            }
            // Un zigzag que cambia ocho veces por vuelta del dibujo.
            let step = (a.spot.time * 8.0).floor() as i32;
            let (n, t) = ((a.d * 0.9).floor() as i32, (a.d * 0.9).rem_euclid(1.0));
            let y = |n: i32| (chance(n, step, 31 + i as u32) - 0.5) * 1.5;
            let d = (a.v * 1.2 - y(n) - (y(n + 1) - y(n)) * t).abs();
            if d < 0.15 { THUNDER.glow(1.0) } else if d < 0.34 { THUNDER.glow(0.5) } else { CLEAR }
        });
    }
    burst(&mut m, "lexChispa", "lexFunda", [0.0, 28.6, -2.0], 10, 9.0, 0.36, [lit(0x8ADBFF), lit(0xFFFFFF)], own(1));
    m
}

// --- melena dorada ---

/// Los picos: dónde nacen, por dónde se curvan, dónde acaban y lo gordos que son en la raíz.
const SPIKES: [([V3; 3], f32); 19] = [
    // La cresta: suben en abanico.
    ([[0.4, 31.4, -2.4], [0.9, 35.4, -3.6], [2.8, 39.2, -2.2]], 2.1),
    ([[2.6, 31.2, -1.4], [4.6, 34.9, -2.2], [7.2, 37.4, -0.4]], 1.9),
    ([[-2.4, 31.2, -1.8], [-3.9, 35.4, -2.8], [-5.3, 38.8, -1.0]], 2.0),
    ([[0.0, 31.4, 0.9], [-0.8, 36.6, 1.0], [-1.9, 40.8, 3.0]], 2.4),
    ([[3.2, 30.4, 1.0], [6.0, 33.2, 0.8], [8.8, 34.9, 2.6]], 1.8),
    ([[-3.2, 30.4, 1.0], [-6.0, 33.8, 0.6], [-8.3, 36.2, 2.4]], 1.8),
    // Por detrás.
    ([[1.9, 30.4, 3.0], [3.2, 34.4, 5.4], [4.5, 37.0, 8.2]], 2.0),
    ([[-1.9, 30.2, 3.0], [-3.4, 33.8, 5.6], [-4.9, 35.6, 8.4]], 2.0),
    ([[0.0, 28.4, 3.4], [0.5, 30.6, 6.8], [0.2, 32.4, 9.6]], 2.0),
    ([[3.5, 28.2, 2.2], [6.0, 29.2, 3.8], [8.2, 29.6, 6.0]], 1.4),
    ([[-3.5, 28.2, 2.2], [-6.0, 29.0, 3.8], [-8.0, 29.2, 6.0]], 1.4),
    ([[2.2, 26.4, 3.6], [3.2, 26.0, 6.0], [3.8, 24.8, 7.8]], 1.25),
    ([[-2.2, 26.4, 3.6], [-3.2, 26.0, 6.0], [-3.8, 24.8, 7.8]], 1.25),
    // El flequillo: mechones finos sobre la frente.
    ([[1.5, 32.0, -3.9], [2.3, 31.6, -5.5], [1.5, 28.9, -5.3]], 0.95),
    ([[-0.9, 32.1, -3.9], [-1.4, 31.9, -5.6], [-2.5, 29.1, -5.4]], 1.0),
    ([[3.3, 31.7, -3.7], [4.3, 31.2, -5.2], [4.6, 28.9, -4.9]], 0.8),
    ([[-3.3, 31.7, -3.7], [-4.3, 31.0, -5.1], [-4.9, 28.9, -4.6]], 0.8),
    ([[4.2, 30.6, -2.6], [6.4, 32.2, -3.2], [8.0, 32.6, -2.0]], 1.2),
    ([[-4.2, 30.6, -2.6], [-6.4, 32.0, -3.2], [-8.1, 32.2, -2.0]], 1.2),
];
/// Hasta dónde baja el pelo por la cabeza desplegada: picos en la frente, patillas y nuca.
fn hairline(a: f32) -> f32 {
    const LINE: [P2; 10] = [[0.0, 30.9], [3.9, 30.6], [4.7, 29.0], [5.5, 26.7], [6.1, 28.5], [7.2, 29.3], [9.4, 29.1], [10.4, 27.2], [11.6, 25.4], [18.4, 24.7]];
    let i = LINE.iter().rposition(|p| p[0] <= a).unwrap_or(0).min(LINE.len() - 2);
    let t = ((a - LINE[i][0]) / (LINE[i + 1][0] - LINE[i][0])).clamp(0.0, 1.0);
    let notch = ((a / 1.24 + 0.2).rem_euclid(1.0) - 0.5).abs();
    LINE[i][1] + (LINE[i + 1][1] - LINE[i][1]) * t - notch * if a < 4.4 { 1.5 } else { 0.8 }
}
fn scalp(p: P2) -> Rgba {
    let [u, y] = p;
    let low = hairline(u.abs());
    if y < low {
        return CLEAR;
    }
    // Mechas que suben hacia la coronilla.
    let lane = if y > SPAN[1] { let z = y - SPAN[1] - H; (u.atan2(z) * 5.0, u.hypot(z)) } else { (u * 1.5 + (y * 0.5).sin() * 0.5, y) };
    let strand = chance(lane.0.floor() as i32, 0, 7) - 0.5;
    GOLDEN.at(0.44 + strand * 0.3 + if y - low < 0.3 { 0.2 } else { 0.0 } + (y - 28.0).min(4.6) * 0.012)
}

/// Melena dorada: el pelo de punta, de oro, con el flequillo sobre la frente. A ratos grita:
/// se le encienden los ojos, tiembla y le salta un aura con rayos.
pub fn goldhair() -> Model {
    let mut m = base("head-goldhair", 6.0);
    let c = C.turn();
    // 0: el tirón de antes; 1: el aura; 2: la onda.
    m.before.push(C.set(0, arc(&c, 0.04, 0.14, 0.24, 0.3) * C.now()));
    m.before.push(C.set(1, keys(&c, &[(0.22, 0.0), (0.28, 1.2), (0.34, 1.0), (0.8, 1.0), (0.93, 0.0)]) * C.now()));
    m.before.push(C.set(2, clamp((&c - 0.24) * 3.0, 0.0, 1.0) * C.now()));
    let b = snug(&mut m);
    shell(b, |p, _| scalp(p));
    for (i, (way, wide)) in SPIKES.into_iter().enumerate() {
        let (f, fringe) = (i as f32, (13..17).contains(&i));
        let b = m.bone(&format!("lexPico{i}"), "lexFunda", way[0]);
        let soft = if fringe { 0.6 } else { 1.0 };
        b.rotates(
            (sin(life() * 93.0 + f * 57.0) * 1.4 + min(pace(), 1.3) * -6.0 + clamp(var("f"), -6.0, 14.0) * -0.6 * air() + own(0) * buzz(1500.0, f * 50.0) * 4.0 + own(1) * buzz(900.0, f * 90.0) * 1.2) * soft,
            trail(1 + i % 3) * 0.2,
            (sin(life() * 79.0 + f * 83.0) * 1.5 + trail(1 + i % 2) * 0.3 + own(0) * buzz(1700.0, f * 70.0) * 4.0) * soft,
        );
        if !fringe {
            b.motion.scale = [String::new(), (1.0 + own(1) * 0.08).to_string(), String::new()];
        }
        // Largos y afilados, menos el flequillo.
        let stretch = if fringe { 1.0 } else { 1.14 };
        let line = curve(&way.map(|p| plus(way[0], times(minus(p, way[0]), stretch))), 6);
        let line: Vec<(V3, f32)> = line.into_iter().zip([1.0f32, 0.96, 0.8, 0.58, 0.32, 0.0]).map(|(p, k)| (p, wide * k * if fringe { 1.0 } else { 0.86 })).collect();
        let long: f32 = line.windows(2).map(|w| crate::forge::long(minus(w[1].0, w[0].0))).sum();
        tube(b, &line, [0.25, 0.5, -1.0], 6, move |turn, d, _, _| {
            // Caras planas de luz y sombra, y mechas que se juntan en la punta.
            let strand = chance((turn * 18.0).floor() as i32, i as i32, 5) - 0.5;
            GOLDEN.at(0.44 + (turn * TAU).cos() * 0.15 + strand * 0.2 + d / long * 0.22)
        });
    }
    for (k, side) in SIDES {
        let at = [k * 2.05, 27.6, -H];
        let b = m.bone(&format!("lexOjo{side}"), "lexFunda", at);
        b.moves("", sight(), "").scales(grown(own(1)));
        decal(b, [at[0], at[1]], [1.4, 0.8], 0.05, move |[x, y], _| {
            let y = y - x * k * 0.2;
            let h = 0.62 * (1.0 - (x / 1.35).powi(2));
            if y.abs() > h { CLEAR } else if x.hypot(y) < 0.2 { lit(0x04383C) } else if x.abs() < 0.55 { lit(0x2CE0CC) } else { lit(0xEFFFFB) }
        });
        // El aura: lenguas finas a los lados, y de vez en cuando un rayo.
        for (n, (x, z, wide, tall)) in [(4.8f32, -1.0f32, 3.0f32, 11.0f32), (2.8, 4.6, 3.6, 13.0)].into_iter().enumerate() {
            let at = [k * x, 26.0, z];
            let b = m.bone(&format!("lexAura{side}{n}"), "lexFunda", at);
            b.rotates(min(pace(), 1.2) * -24.0 + sin(life() * 140.0 + n as f32 * 90.0) * 3.0, "", k * -9.0);
            b.scales(grown(own(1) * (0.94 + buzz(700.0, k * 40.0 + n as f32 * 90.0) * 0.1)));
            flame(b, at, wide, tall, GOLD, 5 + n as u32 * 7 + (k > 0.0) as u32 * 3);
        }
        let at = [k * 5.4, 33.0, -3.0];
        let b = m.bone(&format!("lexRayo{side}"), "lexFunda", at);
        b.rotates("", "", floor(life() * 7.0) * 83.0).scales(grown(own(1) * pick(below(rest(life() * 1.7 + k * 0.2, 1.0), 0.5), 1.0, 0.0)));
        arcs(b, at, 6.4, 0, if k > 0.0 { 9 } else { 21 }, 4, THUNDER);
    }
    sparks(&mut m, "lexMota", "lexFunda", [0.0, 27.0, 0.0], 6, 14.0, 0.36, [lit(0xFFD84A), lit(0xFFF6C0)], own(1) * 1.1);
    burst(&mut m, "lexEstallido", "lexFunda", [0.0, 31.0, 0.0], 10, 11.0, 0.46, [lit(0xFFD84A), lit(0xFFFFFF)], own(2));
    m
}

// --- sombrero de paja ---

/// Un punto de un cuadrado de esquinas redondas: con `n` 2 es un círculo y, cuanto más
/// grande, más cuadrado, para que no asomen las esquinas de la cabeza.
fn rounded(turn: f32, r: f32, n: f32) -> P2 {
    let (s, c) = (turn * TAU).sin_cos();
    let k = r / (c.abs().powf(n) + s.abs().powf(n)).powf(1.0 / n);
    [c * k, s * k]
}
/// Una tela tendida entre anillos (altura, radio y lo cuadrado que es), en `sides` caras
/// planas. `lift` sube o baja cada punto. `f` recibe la vuelta, por qué anillo va y si es la
/// cara de dentro.
fn draped(b: &mut Bone, rings: &[[f32; 3]], sides: usize, inner: bool, lift: impl Fn(f32, f32) -> f32, f: impl Fn(f32, f32, bool) -> Rgba + Clone + Send + Sync + 'static) {
    let at = |[y, r, n]: [f32; 3], turn: f32| { let [x, z] = rounded(turn, r, n); [x, y + lift(turn, r), z] };
    for i in 0..rings.len() - 1 {
        for j in 0..sides {
            let (t0, t1) = (j as f32 / sides as f32, (j + 1) as f32 / sides as f32);
            let (p, q, r, s) = (at(rings[i], t0), at(rings[i], t1), at(rings[i + 1], t1), at(rings[i + 1], t0));
            // Hacia fuera: lejos del eje y, en lo plano, hacia arriba.
            let middle = times(plus(plus(p, q), plus(r, s)), 0.25);
            let mut out = cross(minus(q, p), minus(s, p));
            if dot(out, [middle[0], 8.0, middle[2]]) < 0.0 {
                out = times(out, -1.0);
            }
            for back in [false, true] {
                if back && !inner {
                    continue;
                }
                let f = f.clone();
                let sun = unit(out)[1] * 0.12 - unit(out)[2] * 0.06;
                facet(b, [p, q, r, s], if back { times(out, -1.0) } else { out }, move |across, along, _| lighter(f(t0 + (t1 - t0) * along, i as f32 + across, back), if back { -0.36 } else { sun }));
            }
        }
    }
}
/// Paja trenzada: tiras que dan la vuelta, una por encima y otra por debajo.
fn plaited(turn: f32, h: f32, rows: f32, base: f32) -> Rgba {
    let (row, n) = ((h * rows).floor(), turn * 56.0);
    let over = (n + row * 0.5).rem_euclid(1.0) < 0.5;
    let gap = (h * rows).rem_euclid(1.0) < 0.2;
    STRAW.at(base + if over { 0.11 } else { 0.0 } + (chance(n.floor() as i32, row as i32, 5) - 0.5) * 0.12 - if gap { 0.2 } else { 0.0 })
}
/// Sombrero de paja: copa redonda, ala ancha y cinta roja. Una racha se lo echa a la espalda,
/// se queda colgando del cordón y vuelve de un salto.
pub fn straw() -> Model {
    let mut m = base("head-straw", 6.4);
    let c = C.turn();
    // 0: en la cabeza (0) o a la espalda (1); 1: el viento.
    m.before.push(C.set(0, keys(&c, &[(0.12, 0.0), (0.17, -0.08), (0.3, 1.1), (0.36, 1.0), (0.72, 1.0), (0.76, 1.06), (0.88, -0.05), (0.93, 0.0)]) * C.now()));
    m.before.push(C.set(1, arc(&c, 0.04, 0.1, 0.32, 0.42) * C.now()));
    let on = 1.0 - clamp(own(0), 0.0, 1.0);
    snug(&mut m);
    let b = m.bone("lexPaja", "lexFunda", [0.0, 31.0, 0.0]);
    b.moves(
        "",
        own(0) * -9.4 + sin(clamp(own(0), 0.0, 1.0) * 180.0) * 6.0 + (clamp(var("f"), 0.0, 16.0) * air() * 0.09 + kick(1) * 0.5 - thump(0) * 0.2) * &on,
        own(0) * 7.6 + sin(clamp(own(0), 0.0, 1.0) * 180.0) * 3.0,
    );
    b.rotates(
        own(0) * -84.0 + (own(1) * (-6.0 + buzz(900.0, 0.0) * 3.0) + pace() * -2.0 + thump(1) * 4.0 + sin(life() * 71.0) * 0.6) * &on + sin(life() * 130.0) * own(0) * 2.0,
        trail(1) * 0.3,
        trail(2) * 0.35 + step(0.0) * go() * 1.4 + own(0) * sin(life() * 90.0) * 3.0,
    );
    // La copa, el ala ondulada y la cinta.
    draped(b, &[[31.0, 4.95, 8.0], [32.6, 4.92, 7.0], [33.9, 4.45, 4.2], [34.9, 3.3, 2.8], [35.5, 1.7, 2.2], [35.65, 0.02, 2.0]], 24, false, |_, _| 0.0, |turn, h, _| plaited(turn, h, 3.0, 0.56));
    draped(
        b,
        &[[31.0, 4.95, 8.0], [30.75, 7.2, 2.8], [30.35, 9.5, 2.0]],
        24,
        true,
        |turn, r| ((turn * TAU * 3.0 + 0.7).sin() * 0.42 + (turn * TAU * 2.0 + 2.0).cos() * 0.26) * ((r - 4.95) / 4.55).max(0.0),
        |turn, h, _| if h > 1.93 { STRAW.at(0.3 + ((turn * 90.0).floor() as i32 % 2) as f32 * 0.16) } else { plaited(turn, h, 5.0, 0.56) },
    );
    draped(b, &[[31.02, 5.08, 8.0], [32.35, 5.05, 7.4]], 24, false, |_, _| 0.0, |turn, v, _| SILK.at(0.54 + (turn * 37.0).sin() * 0.05 + if v > 0.86 { 0.16 } else if v < 0.12 { -0.2 } else { 0.0 }));
    // El cordón: por las mejillas con el sombrero puesto; al cuello, si cuelga.
    let twine = |d: f32| LEATHER.at(if (d * 1.6).rem_euclid(1.0) < 0.5 { 0.44 } else { 0.32 });
    let b = m.bone("lexCordel", "lexFunda", [0.0, 31.0, -1.0]);
    b.motion.scale = [String::new(), grown(&on * 1.0).to_string(), String::new()];
    for k in [1.0, -1.0] {
        tube(b, &[([k * 4.7, 31.0, -0.6], 0.1), ([k * 4.66, 26.2, -1.4], 0.1), ([k * 4.5, 24.0, -2.6], 0.1), ([k * 2.4, 23.1, -3.6], 0.1), ([0.0, 22.9, -3.9], 0.1)], UP, 4, move |_, d, _, _| twine(d));
    }
    let b = m.bone("lexCuello", "lexFunda", [0.0, 24.4, 0.0]);
    b.scales(shown(below(0.3, own(0))));
    for k in [1.0, -1.0] {
        tube(b, &[([0.0, 23.0, -4.3], 0.15), ([k * 3.4, 23.5, -3.6], 0.15), ([k * 4.7, 24.4, -1.0], 0.15), ([k * 4.7, 24.8, 3.6], 0.15), ([k * 4.8, 23.6, 6.2], 0.15)], UP, 4, move |_, d, _, _| twine(d));
    }
    // La racha: vetas de aire que pasan de largo.
    for i in 0..5 {
        let f = i as f32;
        let x = rest(life() * 1.5 + f * 0.31, 1.0);
        let k = if i % 2 == 0 { 1.0 } else { -1.0 };
        let at = [k * (6.4 + f * 0.9), 27.5 + (f * 2.7).sin() * 3.4, 0.0];
        let b = m.bone(&format!("lexRacha{i}"), "lexFunda", at);
        b.moves("", sin(&x * 360.0 + f * 50.0) * 0.8, (&x - 0.5) * 26.0);
        b.motion.scale = [String::new(), String::new(), grown(own(1) * sin(&x * 180.0)).to_string()];
        sheet(b, at, [0.0, 90.0, 0.0], [4.4, 0.7], 0.1, |[x, y], _| {
            let line = (x * 0.8).sin() * 0.3;
            if (y - line).abs() < 0.17 * (1.0 - (x / 4.4).powi(2)) + 0.02 { WHITE.glow(0.86) } else { CLEAR }
        });
    }
    m
}
