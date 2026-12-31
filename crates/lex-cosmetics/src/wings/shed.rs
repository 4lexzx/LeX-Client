//! Lo que sueltan algunas alas: nieve, lava, plumas, rayos y chispas. Sale del ala, pero
//! va por su cuenta: el aleteo no lo arrastra.

use super::*;
use crate::heads::sparks;
use crate::rite::{both, grown, rise, shown};
use crate::formula::{below, clamp, max, min, pick};

const SIDES: [(f32, &str); 2] = [(1.0, "I"), (-1.0, "D")];

/// Por dónde va lo suyo (0–1) y con cuánta fuerza lo hace.
fn turn() -> M {
    var("sc")
}
fn now() -> M {
    var("wa1")
}
/// Una cuenta que se hace una vez por fotograma: de 0 a 1 entre dos momentos de lo suyo.
fn clock(m: &mut Model, i: usize, from: f32, lasts: f32) -> M {
    m.before.push(format!("variable.lex_wq{i} = {};", clamp((turn() - from) * (1.0 / lasts), 0.0, 1.0)));
    var(&format!("wq{i}"))
}

/// Hacia dónde va lo que se suelta: lo que se aleja, lo que cae, lo que se mece y las
/// vueltas que da.
#[derive(Clone, Copy)]
struct Way {
    go: V3,
    fall: f32,
    sway: f32,
    spin: V3,
}
/// Un trozo que sale de `from` y se apaga cuando `x` llega a 1.
fn loose<'a>(m: &'a mut Model, name: &str, k: f32, from: P2, x: &M, w: Way) -> (&'a mut Bone, Plane) {
    let plane = Plane { at: blade_bone(k), side: k };
    let at = plane.point(from);
    let b = m.bone(name, "lexAlas", at);
    let sway = |lag: f32| sin(x * 640.0 + from[0] * 70.0 + lag) * w.sway;
    b.moves((x * w.go[0] + sway(0.0)) * k, x * w.go[1] - x * x * w.fall, x * w.go[2] + sway(90.0) * 0.4);
    b.rotates(x * w.spin[0], x * w.spin[1], (x * w.spin[2] + sway(140.0) * 9.0) * k);
    b.scales(pick(both(below(0.0, x), below(x, 1.0)), min((1.0 - x) * 4.0, 1.0), 0.001));
    (b, plane)
}

// --- nieve ---

const SNOW: Ramp = Ramp([0x8FB6DA, 0xB4D3EC, 0xD2E7F7, 0xE8F4FD, 0xF7FCFF, 0xFFFFFF]);
const FLAKE: [&str; 7] = ["...#...", ".#.#.#.", "..###..", "#######", "..###..", ".#.#.#.", "...#..."];

/// Nieve que se junta por encima de los huesos, y copos que salen volando cuando el ala se
/// la sacude, entre `from` y `to`.
pub(super) fn snowy(mut m: Model, f: &'static Frame, thick: f32, [from, to]: [f32; 2], n: usize) -> Model {
    let z = f.size.max(0.55);
    // Cuánta lleva encima: se va juntando entre una sacudida y la siguiente.
    let on = pick(below(var("st"), 0.0), clamp((var("st") + 6.5) * 0.18, 0.0, 1.0), 1.0 - rise(&turn(), from + (to - from) * 0.15, to));
    m.before.push(format!("variable.lex_wqn = {on};"));
    let snow = brush(|s| {
        let end = 0.42 + chance(s.x / 2, 3, 17) * 0.62;
        if s.face.side() && s.y as f32 + 0.5 > s.h as f32 * end { CLEAR } else { SNOW.at(0.8 + daylight_of(s) * 1.5 - s.uv()[1] * 0.42 + (chance(s.x, s.y, 5) - 0.5) * 0.14) }
    });
    for (k, side) in SIDES {
        let plane = Plane { at: blade_bone(k), side: k };
        let finger = curve(f.fingers[0], 9);
        let parts = [("Hombro", vec![lerp([0.0, 0.0], f.elbow, 0.36), f.elbow], 1.35), ("Codo", vec![f.elbow, lerp(f.elbow, f.wrist, 0.9)], 1.15), ("Dedo0", vec![finger[0], finger[1], finger[2], finger[3]], 1.0)];
        for (part, line, up) in parts {
            let mid = lerp(line[0], line[line.len() - 1], 0.5);
            let b = m.bone(&format!("lexNieve{part}{side}"), &format!("lexAla{part}{side}"), plane.point(mid));
            b.glows().scales(grown(var("wqn")));
            for w in line.windows(2) {
                let v = sub(w[1], w[0]);
                let l = len(v).max(0.01);
                // Siempre por el lado que mira arriba.
                let out = if v[0] >= 0.0 { [-v[1] / l, v[0] / l] } else { [v[1] / l, -v[0] / l] };
                let up = up * thick * 1.02;
                let [a, c] = [w[0], w[1]].map(|p| add(p, [out[0] * up, out[1] * up]));
                plane.bar(b, a, c, 1.25 * z, 2.7 * thick, 0.0, 0.2 * z, &snow);
            }
        }
        for i in 0..n {
            let t = i as f32 / (n - 1) as f32;
            let odd = |j: i32| chance(i as i32, j, if k > 0.0 { 5 } else { 9 });
            let x = if k > 0.0 { clock(&mut m, i, from + t * (to - from) * 0.8, 0.36) } else { var(&format!("wq{i}")) };
            let place = if t < 0.5 { lerp(f.elbow, f.wrist, t * 2.0) } else { finger[((t - 0.5) * 12.0) as usize] };
            let way = Way { go: [(odd(0) * 10.0 - 4.0) * z, (5.0 + odd(1) * 6.0) * z, (odd(2) * 10.0 - 4.0) * z], fall: (15.0 + odd(3) * 8.0) * z.max(0.8), sway: 0.8, spin: [160.0 + odd(4) * 200.0, 240.0, 200.0] };
            let (b, plane) = loose(&mut m, &format!("lexCopo{i}{side}"), k, place, &x, way);
            b.glows();
            if i % 2 == 0 {
                // Un copo de los de dibujo.
                plane.sheet(b, sub(place, [1.3 * z; 2]), add(place, [1.3 * z; 2]), 0.0, move |p, _| {
                    let [x, y] = [0, 1].map(|j| (((p[j] - place[j]) / (2.6 * z) + 0.5) * 7.0).clamp(0.0, 6.0) as usize);
                    if FLAKE[y].as_bytes()[x] == b'#' { lit(0xFFFFFF) } else { CLEAR }
                });
            } else {
                let size = (0.8 + odd(5) * 0.7) * z;
                b.block(plane.point(place), [size; 3], &brush(|s| SNOW.at(0.8 + daylight_of(s) * 1.5)));
            }
        }
    }
    m
}
/// La luz de cada cara.
fn daylight_of(s: &Spot) -> f32 {
    crate::forge::daylight(s.face)
}

// --- lava ---

/// Gotas de lava que caen del borde, de una en una y sin orden.
pub(super) fn dripping(mut m: Model, f: &'static Frame) -> Model {
    let drop = brush(|s| {
        let v = s.uv()[1];
        if s.face == crate::model::Face::Up || v < 0.3 { lit(0xFF7A1A) } else if v < 0.62 { lit(0xFFB03B) } else { lit(0xFFE38A) }
    });
    let ends = [f.fingers[0][5], lerp(f.fingers[0][5], f.fingers[1][4], 0.5), f.fingers[1][4], lerp(f.fingers[1][4], f.fingers[2][4], 0.6)];
    for i in 0..ends.len() {
        // Ocho cuentas: a cada lado cae cuando le toca.
        for (n, (k, side)) in SIDES.into_iter().enumerate() {
            let order = [0.02, 0.44, 0.22, 0.62][i] + n as f32 * 0.11;
            let x = clock(&mut m, i * 2 + n, order, 0.2);
            let (b, plane) = loose(&mut m, &format!("lexGota{i}{side}"), k, ends[i], &x, Way { go: [0.0; 3], fall: 21.0, sway: 0.0, spin: [0.0; 3] });
            let c = plane.point(ends[i]);
            b.block(c, [0.7, 1.9, 0.7], &drop);
            b.block([c[0], c[1] - 0.6, c[2]], [1.1, 0.9, 1.1], &drop);
        }
    }
    m
}

// --- plumas ---

/// Plumas que se sueltan y bajan meciéndose.
pub(super) fn moulting(mut m: Model, look: Plume) -> Model {
    for i in 0..3usize {
        let x = clock(&mut m, i, 0.02 + i as f32 * 0.16, 0.56);
        for (n, (k, side)) in SIDES.into_iter().enumerate() {
            let from = [[13.5, -1.0], [7.5, -4.5], [10.5, 1.5]][(i + n) % 3];
            let way = Way { go: [1.5 - i as f32, -21.0, 2.0 + i as f32 * 1.4], fall: 0.0, sway: 2.6 + n as f32 * 0.5, spin: [30.0, 90.0 - n as f32 * 160.0, 40.0] };
            let (b, plane) = loose(&mut m, &format!("lexSuelta{i}{side}"), k, from, &x, way);
            look.put(&plane, b, sub(from, [3.0, 0.0]), 0.0, 6.4, 2.4, 0.0, 0.0, 200 + i as u32);
        }
    }
    m
}

// --- rayos ---

/// Rayos que saltan de pluma en pluma: cambian en cada dibujo de la hoja.
pub(super) fn charged(mut m: Model) -> Model {
    let c = turn();
    let on = |a: f32, b: f32| both(below(a, &c), below(&c, b));
    let go = pick(on(0.04, 0.24), 1.0, pick(on(0.36, 0.48), 1.0, pick(on(0.6, 0.92), 1.0, 0.0)));
    m.before.push(format!("variable.lex_wq0 = {};", max(go * now(), pick(below(var("tj"), 0.5), 1.0, 0.0))));
    for (k, side) in SIDES {
        let plane = Plane { at: blade_bone(k), side: k };
        let hand = [11.6 * 0.84, 6.8 * 0.84];
        for (part, from, reach, n) in [("Mano", hand, 13.0f32, 4u32), ("Codo", [5.6, 2.2], 7.0, 2)] {
            let b = m.bone(&format!("lexRayos{part}{side}"), &format!("lexAla{part}{side}"), plane.point(from));
            b.scales(shown(below(0.5, var("wq0"))));
            for face in [-1.5, 1.6] {
                plane.sheet(b, add(from, [-3.0, -reach]), add(from, [reach, reach * 0.7]), face, move |p, s| {
                    let t = (s.time * 8.0) as u32 % 8;
                    let q = sub(p, from);
                    let mut best = 9.0f32;
                    for i in 0..n {
                        let seed = t * 13 + i * 5 + if face > 0.0 { 3 } else { 0 };
                        if chance(i as i32, t as i32, 77) < 0.36 {
                            continue;
                        }
                        // Del nudillo hacia una pluma, en zigzag.
                        let angle = 24.0 - (i as f32 + chance(1, i as i32, seed)) * 96.0 / n as f32;
                        let line = jagged(polar([0.0, 0.0], angle, 1.0), polar([0.0, 0.0], angle - 10.0, reach * (0.6 + chance(2, i as i32, seed) * 0.36)), 0.26, 4, seed);
                        best = best.min(near(&line, q).0);
                        // Y una rama que le sale a medio camino.
                        let from = line[line.len() / 2];
                        best = best.min(near(&jagged(from, polar(from, angle - 48.0, reach * 0.34), 0.3, 3, seed + 1), q).0 * 1.5);
                    }
                    if best < 0.16 { lit(0xFFFFFF) } else if best < 0.34 { lit(0xA8E2FF) } else if best < 0.5 { lit(0x3C8CFF) } else { CLEAR }
                });
            }
        }
    }
    m
}

// --- chispas ---

/// Brasas que saltan del borde y suben apagándose.
pub(super) fn sparkling(mut m: Model, f: &'static Frame) -> Model {
    for (k, side) in SIDES {
        let plane = Plane { at: blade_bone(k), side: k };
        for (i, p) in [f.fingers[0][4], f.wrist, f.fingers[1][3]].into_iter().enumerate() {
            sparks(&mut m, &format!("lexChispa{i}{side}"), "lexAlas", plane.point(p), 4, 7.0, 0.66, [lit(0xFFC247), lit(0xFF6A1A)], now());
        }
    }
    m
}

/// Polvo morado al desvanecerse y al aparecer.
pub(super) fn vanishing(mut m: Model) -> Model {
    let c = turn();
    let x = pick(below(&c, 0.5), clamp((&c - 0.17) * 4.4, 0.0, 1.0), clamp((&c - 0.71) * 4.4, 0.0, 1.0));
    m.before.push(format!("variable.lex_wq0 = {x};"));
    for (k, side) in SIDES {
        for i in 0..8usize {
            let odd = |j: i32| chance(i as i32, j, if k > 0.0 { 21 } else { 34 });
            let from = [3.0 + odd(0) * 13.0, odd(1) * 15.0 - 7.0];
            let way = Way { go: [odd(2) * 8.0 - 3.0, odd(3) * 9.0 - 1.0, odd(4) * 10.0 - 4.0], fall: 0.0, sway: 1.2, spin: [200.0, 260.0, 0.0] };
            let (b, plane) = loose(&mut m, &format!("lexPolvo{i}{side}"), k, from, &var("wq0"), way);
            let size = 0.6 + odd(5) * 0.6;
            b.block(plane.point(from), [size; 3], &plain_of(if i % 2 == 0 { 0xC45CFF } else { 0x6A2BB0 }));
        }
    }
    m
}
fn plain_of(c: u32) -> Paint {
    brush(move |_| lit(c))
}
