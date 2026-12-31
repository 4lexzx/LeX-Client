//! Serafín: alas blancas con las puntas forjadas y halos que flotan alrededor.

use std::f32::consts::TAU;

use super::*;
use crate::paint::GOLD;

const PLUME: Ramp = Ramp([0xC9B894, 0xE6DABF, 0xF6EFE0, 0xFFFCF5, 0xFFFFFF, 0xFFFFFF]);
const HIDE: Ramp = Ramp([0x5C4A52, 0x8A7880, 0xB8A9AC, 0xDCD2CF, 0xF3EDE6, 0xFFFFFF]);
/// La luz: del borde al centro.
const HOLY: [u32; 4] = [0xE89A1C, 0xFFCE4A, 0xFFEFA6, 0xFFFFF4];

fn holy(v: f32) -> Rgba {
    lit(HOLY[(v.clamp(0.0, 0.999) * 4.0) as usize])
}
fn gold(base: f32) -> impl Fn(&Dot) -> Rgba + Send + Sync + 'static {
    move |d| d.plate(GOLD, base)
}
/// Una pluma hacia arriba, con su cañón y sus barbas.
fn feather(long: f32, wide: f32, half: f32) -> Shape {
    plume(long, wide, half, 1.0)
}
/// La misma, forjada a partir de la altura `metal` (de 0 a 1): las puntas de las alas cortan.
fn plume(long: f32, wide: f32, half: f32, metal: f32) -> Shape {
    let line = through(&[[-wide * 0.4, -0.3], [-wide, long * 0.42], [-wide * 0.75, long * 0.84], [0.0, long], [wide * 0.8, long * 0.76], [wide, long * 0.36], [wide * 0.4, -0.3]], 3);
    flat(line, even(half), move |d| {
        let up = d.y / long;
        // El metal empieza en pico, como si la pluma estuviera mojada en él.
        if up > metal + d.x.abs() * 0.08 {
            return d.ore().at(if d.far < 0.24 { 0.96 } else if d.x < 0.0 { 0.7 } else { 0.5 } + d.grain(0.06, 3));
        }
        if d.x.abs() < 0.24 && up < 0.8 {
            return PLUME.at(0.2);
        }
        let barb = (d.y * 0.85 + d.x.abs() * 0.8).rem_euclid(1.0) < 0.2;
        PLUME.at(0.56 + up * 0.26 + if d.x < 0.0 { 0.12 } else { -0.08 } - if barb { 0.14 } else { 0.0 } - if d.far < 0.24 { 0.14 } else { 0.0 })
    })
}
/// Un abanico de plumas con la punta de metal: cada una, su giro (0, hacia arriba; más, hacia
/// fuera), lo que mide y a qué lado del grueso. `k`, hacia qué lado se abre.
fn wing(s: &mut Vec<Shape>, at: P2, k: f32, all: &[[f32; 4]]) {
    for &[turn, long, wide, z] in all {
        s.push(plume(long, wide, 0.3, 0.52).set([at[0], at[1], z], -turn * k));
    }
}
/// El hueso de un ala, de metal.
fn arm(points: &[[f32; 4]]) -> Shape {
    vein(bend(points, 12), 1.0, fitting(0.55))
}
/// Un sol: rayos de metal con la luz dentro. El del arco, que no es de ningún material, va
/// de oro.
fn sun(s: &mut Vec<Shape>, at: P2, r: f32, half: f32, golden: bool) {
    let metal = move |d: &Dot| if golden { GOLD } else { d.ore() };
    s.push(star([at[0], at[1], 0.0], 8, [r * 1.45, r * 0.86], half - 0.8, move |d| d.plate(metal(d), 0.5)));
    s.push(coin([at[0], at[1], 0.0], r, half - 0.4, move |d| metal(d).at(if d.t > 0.84 { 0.86 } else { 0.5 + d.y * 0.1 } + d.grain(0.06, 3))));
    s.push(coin([at[0], at[1], 0.0], r * 0.6, half, |d| holy(1.05 - d.t * 0.6 + (d.time * TAU).sin() * 0.1)).lit());
}
/// Un halo: gira despacio y sube y baja.
fn halo(a: &mut Arm, name: &str, at: V3, r: f32, tilt: f32, from: f32) {
    a.bone(name, ROOT, at);
    a.carve(name, vec![orbit(at, [r - 0.62, r], 0.3, tilt, 0.0, move |d| holy(if (d.d * 12.0).rem_euclid(1.0) < 0.2 { 0.95 } else { 0.42 + ((d.d + d.time) * TAU).sin() * 0.24 })).lit()]);
    a.moves(name, |b| _ = b.moves("", sin(life() * 110.0 + from) * 0.35, "").rotates("", life() * 70.0, ""));
}
fn handle(s: &mut Vec<Shape>, top: f32) {
    s.push(haft(-8.4, top, 0.8, PLUME, [-7.6, -1.6], HIDE));
    for y in [-1.4, -4.6, -7.8] {
        s.push(band(y, 1.15, 0.7));
    }
    drop_of(s, -8.4);
}
/// La contera: una lágrima de luz entre dos plumas.
fn drop_of(s: &mut Vec<Shape>, y: f32) {
    s.push(lathe(vec![[y - 1.6, 0.5], [y - 0.8, 1.35], [y + 0.2, 1.1]], fitting(0.52)));
    s.push(lathe(vec![[y - 3.4, 0.25], [y - 2.3, 1.0], [y - 1.4, 0.7]], |d| holy(0.4 + d.t * 0.6)).lit());
    for k in SIDES {
        s.push(feather(2.7, 0.6, 0.3).set([0.8 * k, y - 0.6, 0.0], 152.0 * -k));
    }
}

pub fn sword(a: &mut Arm) {
    let mut s = Vec::new();
    s.push(flat(both(&through(&[[0.0, 16.0], [0.9, 14.2], [1.75, 11.4], [1.45, 7.4], [1.6, 3.4], [2.0, -0.4]], 4)), thin(0.9), |d| d.metal(0.0)));
    // El nervio, hundido, con sus letras de luz.
    s.push(stroke(vec![[0.0, 0.0], [0.0, 10.4]], [0.62, 0.5], 0.9, |d| d.ore().at(if d.far < 0.24 { 0.9 } else { 0.2 })));
    for (i, y) in [3.2, 4.9, 6.6, 8.3].into_iter().enumerate() {
        s.push(star([0.0, y, 0.0], 4, [0.95, 0.3], 1.0, move |d| holy(0.6 + ((d.time - i as f32 * 0.25) * TAU).sin() * 0.36)).lit());
    }
    s.push(haft(-8.6, -1.6, 0.85, PLUME, [-8.2, -2.4], HIDE));
    s.push(band(-5.2, 1.15, 0.6));
    drop_of(&mut s, -8.6);
    // Las alas hacen de guarda.
    for k in SIDES {
        let at = [1.2 * k, -1.4];
        wing(&mut s, at, k, &[[120.0, 4.4, 0.95, 0.0], [102.0, 5.8, 1.05, 0.5], [85.0, 6.9, 1.1, 0.0], [68.0, 7.2, 1.1, 0.5], [51.0, 6.6, 1.05, 0.0], [35.0, 5.2, 0.9, 0.5]]);
        for z in [1.0, -0.8] {
            wing(&mut s, at, k, &[[108.0, 3.0, 0.85, z], [84.0, 3.8, 0.9, z], [60.0, 3.8, 0.9, z], [40.0, 3.0, 0.8, z]]);
        }
        s.push(arm(&[[0.8 * k, -1.2, 0.0, 1.1], [2.4 * k, -0.2, 0.0, 0.9], [3.8 * k, 1.8, 0.0, 0.62], [4.4 * k, 3.6, 0.0, 0.2]]));
    }
    sun(&mut s, [0.0, -1.1], 1.8, 2.1, false);
    a.carve(ROOT, s);
    halo(a, "lexArmaHalo", [0.0, 5.6, 0.0], 3.3, 12.0, 0.0);
    slash(a, [7.0, 20.4], 108.0);
}

pub fn pickaxe(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 6.0);
    let top = through(&[[1.0, 8.0], [4.2, 8.8], [7.2, 7.2], [9.2, 4.2], [9.9, 0.2]], 5);
    let line: Vec<P2> = top.into_iter().chain(through(&[[7.8, 3.4], [5.6, 5.0], [3.4, 5.7], [1.0, 5.0]], 5)).collect();
    for k in SIDES {
        // Las plumas salen de encima, tumbadas hacia fuera.
        for (x, y, turn, long, wide) in [(6.6, 6.6, 78.0, 2.8, 0.7), (5.4, 7.2, 66.0, 3.8, 0.85), (4.0, 7.6, 54.0, 4.6, 0.95), (2.6, 7.8, 40.0, 5.0, 1.0), (1.3, 7.8, 24.0, 4.8, 0.95)] {
            s.push(plume(long, wide, 0.3, 0.52).set([x * k, y, 0.0], -turn * k));
        }
        for (x, y, turn, long) in [(4.6, 7.0, 72.0, 2.8), (3.2, 7.4, 56.0, 3.0), (1.9, 7.6, 40.0, 3.0)] {
            for z in SIDES {
                s.push(plume(long, 0.8, 0.3, 0.52).set([x * k, y, 0.6 * z], -turn * k));
            }
        }
    }
    s.extend(pair(flat(line, thick(0.5, 1.2), |d| d.forged(d.ore()))));
    s.extend(pair(stroke(through(&[[1.6, 6.6], [4.4, 7.0], [6.8, 5.8], [8.2, 3.6]], 5), [0.42, 0.24], 1.4, fitting(0.6))));
    sun(&mut s, [0.0, 6.6], 2.1, 2.1, false);
    a.carve(ROOT, s);
    halo(a, "lexArmaHalo", [0.0, 13.0, 0.0], 2.4, 14.0, 1.0);
    slash(a, [8.0, 16.0], 96.0);
}

pub fn axe(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 7.6);
    // Un ala con las plumas de metal: sus puntas son el filo.
    let quill = |turn: f32, long: f32, wide: f32| {
        let line = vec![[-wide * 0.5, 0.0], [-wide, long * 0.5], [-wide * 0.9, long * 0.84], [0.0, long], [wide * 0.9, long * 0.8], [wide, long * 0.44], [wide * 0.5, 0.0]];
        flat(line, |_, far| if far < 0.5 { 0.3 } else { 0.8 }, move |d| {
            let up = d.y / long;
            let r = d.ore();
            r.at(if d.far < 0.34 { 0.96 } else if d.x.abs() < 0.26 { 0.82 } else if d.x < 0.0 { 0.62 } else { 0.38 } - (1.0 - up) * 0.12 + d.grain(0.05, 3))
        })
        .set([0.2, 6.4, 0.0], turn)
    };
    for (turn, long) in [(146.0, 7.0), (24.0, 7.6), (124.0, 8.8), (46.0, 9.2), (102.0, 10.0), (68.0, 10.4), (86.0, 10.8)] {
        s.push(quill(turn, long, 1.75));
    }
    // Las blancas, por encima.
    for z in [0.9, -0.9] {
        for (turn, long) in [(142.0, 4.4), (120.0, 5.4), (98.0, 6.0), (76.0, 6.2), (54.0, 5.8), (32.0, 4.8)] {
            s.push(feather(long, 1.05, 0.3).set([-0.2, 6.4, z], turn));
        }
    }
    s.push(arm(&[[0.6, 8.0, 0.0, 1.05], [-1.2, 9.4, 0.0, 0.95], [-2.6, 11.4, 0.0, 0.7], [-3.0, 13.2, 0.0, 0.2]]));
    // Por detrás, los rayos.
    for (turn, long) in [(-58.0, 4.4), (-90.0, 5.8), (-122.0, 4.4)] {
        s.push(flat(vec![[-0.8, 0.0], [0.0, long], [0.8, 0.0]], even(0.8), fitting(0.56)).set([0.4, 6.4, 0.0], turn));
    }
    sun(&mut s, [0.0, 6.4], 2.1, 2.1, false);
    a.carve(ROOT, s);
    halo(a, "lexArmaHalo", [0.0, 12.0, 0.0], 2.1, 14.0, 2.0);
    slash(a, [6.0, 17.0], 104.0);
}

pub fn shovel(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 4.6);
    // Un escudo con la cruz de luz.
    s.push(flat(both(&through(&[[0.0, 14.6], [1.8, 12.4], [3.3, 9.4], [3.6, 6.8], [2.4, 4.8]], 4)), |_, far| if far < 0.45 { 0.3 } else if far < 1.0 { 0.8 } else { 0.3 }, |d| d.metal(0.0)));
    for one in [stroke(vec![[0.0, 6.2], [0.0, 13.0]], [0.75, 0.5], 0.8, fitting(0.55)), stroke(vec![[-2.4, 9.8], [2.4, 9.8]], [0.6, 0.6], 0.8, fitting(0.55))] {
        s.push(one);
    }
    s.push(stroke(vec![[0.0, 6.6], [0.0, 12.6]], [0.34, 0.26], 0.9, |d| holy(0.7 + ((d.t - d.time) * TAU).sin() * 0.28)).lit());
    s.push(stroke(vec![[-2.0, 9.8], [2.0, 9.8]], [0.3, 0.3], 0.9, |d| holy(0.7 + ((d.t - d.time) * TAU).sin() * 0.28)).lit());
    for k in SIDES {
        let at = [0.9 * k, 3.8];
        wing(&mut s, at, k, &[[128.0, 3.6, 0.85, 0.0], [106.0, 4.8, 0.95, 0.5], [84.0, 5.6, 1.0, 0.0], [62.0, 5.6, 1.0, 0.5], [42.0, 4.6, 0.9, 0.0]]);
        for z in [1.0, -0.8] {
            wing(&mut s, at, k, &[[112.0, 2.7, 0.8, z], [84.0, 3.3, 0.85, z], [56.0, 3.0, 0.8, z]]);
        }
        s.push(arm(&[[0.6 * k, 3.8, 0.0, 0.95], [2.2 * k, 4.8, 0.0, 0.76], [3.6 * k, 6.6, 0.0, 0.2]]));
    }
    sun(&mut s, [0.0, 4.0], 1.7, 2.1, false);
    a.carve(ROOT, s);
    halo(a, "lexArmaHalo", [0.0, 0.6, 0.0], 2.6, 10.0, 3.0);
    slash(a, [8.0, 19.0], 94.0);
}

pub fn hoe(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 7.4);
    let top = through(&[[-0.6, 8.9], [-4.2, 9.9], [-7.8, 8.5], [-10.0, 4.8], [-10.2, 0.0]], 5);
    let line: Vec<P2> = top.into_iter().chain(through(&[[-8.6, 3.6], [-6.4, 6.4], [-3.6, 7.3], [-0.6, 6.4]], 5)).collect();
    // Las plumas, por encima de la hoz y por detrás.
    for (x, y, turn, long, wide) in [(-6.6, 8.2, 66.0, 2.8, 0.75), (-5.2, 8.8, 52.0, 3.6, 0.85), (-3.6, 9.0, 36.0, 4.2, 0.9), (-2.0, 8.8, 20.0, 4.4, 0.95)] {
        s.push(plume(long, wide, 0.3, 0.52).set([x, y, 0.0], turn));
    }
    wing(&mut s, [0.6, 7.4], 1.0, &[[124.0, 4.2, 0.9, 0.0], [102.0, 5.6, 1.0, 0.5], [80.0, 6.2, 1.05, 0.0], [58.0, 5.8, 1.0, 0.5], [36.0, 4.8, 0.9, 0.0]]);
    for z in [1.0, -0.8] {
        wing(&mut s, [0.6, 7.4], 1.0, &[[108.0, 3.0, 0.85, z], [80.0, 3.6, 0.9, z], [52.0, 3.2, 0.85, z]]);
    }
    s.push(flat(line, thick(0.5, 1.2), |d| d.forged(d.ore())));
    s.push(stroke(through(&[[-1.4, 7.8], [-4.6, 8.4], [-7.2, 7.0], [-8.8, 4.2]], 5), [0.42, 0.22], 1.4, fitting(0.6)));
    s.push(arm(&[[0.4, 7.6, 0.0, 1.0], [2.0, 8.8, 0.0, 0.8], [3.2, 10.6, 0.0, 0.2]]));
    sun(&mut s, [0.0, 7.4], 1.9, 2.1, false);
    a.carve(ROOT, s);
    halo(a, "lexArmaHalo", [0.0, 12.6, 0.0], 2.1, 14.0, 0.5);
    slash(a, [8.0, 16.4], 98.0);
}

pub fn bow(a: &mut Arm) {
    let tip: P2 = [1.6, 9.8];
    strung(a, &Strung { hinge: [-4.0, 3.0], tip, low: None, give: 7.0, draw: 5.0 }, 0xFFD45A, 0xFFFDE8);
    let mut s = vec![rod(-2.6, 2.6, 0.88, |d| d.wrap(HIDE, 1.05)).at([-4.0, 0.0, 0.0])];
    for k in SIDES {
        s.push(rod(-0.5, 0.5, 1.6, gold(0.52)).at([-4.0, 2.9 * k, 0.0]));
    }
    // El sol del centro, abierto para la flecha.
    sun(&mut s, [-5.6, 0.0], 1.7, 2.1, true);
    s.push(block([-5.6, 0.0, 0.0], [6.0, 0.9, 0.9], flat_color(0)).hole());
    a.carve(ROOT, s);
    for (bone, k) in [("lexArmaArriba", 1.0), ("lexArmaAbajo", -1.0)] {
        let mut s = Vec::new();
        // Un ala por cada pala: las plumas, de la punta hacia el puño.
        let turned = |turn: f32| if k > 0.0 { turn } else { 180.0 - turn };
        for (x, y, turn, long, wide) in [(0.4, 9.2, 8.0, 3.4, 0.8), (-0.8, 8.8, 20.0, 4.8, 0.95), (-2.0, 8.0, 32.0, 5.8, 1.05), (-3.0, 6.9, 45.0, 6.2, 1.1), (-3.8, 5.6, 58.0, 6.0, 1.1), (-4.1, 4.3, 72.0, 5.2, 1.05)] {
            s.push(feather(long, wide, 0.3).set([x, y * k, 0.0], turned(turn)));
        }
        for z in [0.8, -0.8] {
            for (x, y, turn, long) in [(-1.2, 8.5, 24.0, 3.0), (-2.4, 7.5, 38.0, 3.4), (-3.4, 6.2, 52.0, 3.4), (-4.0, 4.8, 68.0, 3.0)] {
                s.push(feather(long, 0.9, 0.3).set([x, y * k, z], turned(turn)));
            }
        }
        s.push(vein(bend(&[[-4.0, 3.2 * k, 0.0, 1.1], [-4.2, 4.8 * k, 0.0, 1.0], [-3.1, 6.8 * k, 0.0, 0.9], [-1.4, 8.3 * k, 0.0, 0.76], [0.4, 9.2 * k, 0.0, 0.62], [2.2, 10.0 * k, 0.0, 0.5]], 24), 1.0, |d| if (d.d / 2.6).rem_euclid(1.0) < 0.22 { PLUME.at(0.86) } else { d.plate(GOLD, 0.5) }));
        s.push(ball([1.6, 9.8 * k, 0.0], [0.95; 3], |d| holy(1.0 - d.t * 0.6)).lit());
        a.carve(bone, s);
    }
    let x = tip[0];
    shaft(a, x, 13.0, GOLD);
    let mut s = vec![
        flat(vec![[x - 17.4, 0.0], [x - 14.8, 1.5], [x - 13.8, 0.6], [x - 13.8, -0.6], [x - 14.8, -1.5]], even(0.3), |d| holy(if d.far < 0.34 { 0.4 } else { 0.95 })).lit(),
        ball([x - 13.2, 0.0, 0.0], [0.6, 0.95, 0.95], gold(0.6)),
    ];
    for k in SIDES {
        s.push(feather(3.4, 0.7, 0.3).set([x - 3.6, 0.2 * k, 0.0], -90.0 + 24.0 * k));
        s.push(feather(2.6, 0.6, 0.3).set([x - 4.4, 0.2 * k, 0.0], -90.0 + 34.0 * k));
    }
    a.carve("lexArmaFlecha", s);
    // Halos de los que sale la flecha y una cruz de luz en la punta.
    let ring = |x: f32, r: f32| target([x, 0.0, 0.0], [r - 0.62, r], 0.3, |d| holy(if (d.d * 12.0).rem_euclid(1.0) < 0.2 { 0.98 } else { 0.44 + ((d.d * 2.0 + d.time) * TAU).sin() * 0.24 })).lit();
    let beam = |to: P2| stroke(vec![[x - 16.2, 0.0], [x - 16.2 + to[0], to[1]]], [0.5, 0.1], 0.3, |d| holy(1.0 - d.t * 0.7)).lit();
    a.carve("lexArmaCarga", vec![ring(x - 14.2, 1.9), ring(x - 11.4, 2.8), beam([0.0, 3.4]), beam([0.0, -3.4]), beam([-3.0, 0.0])]);
}

/// El tajo: luz de oro que se deshace en plumas.
fn slash(a: &mut Arm, reach: P2, wide: f32) {
    swoosh(a, reach, wide, wake);
}
pub(super) fn wake(k: f32, v: f32, _time: f32) -> Rgba {
    // Plumas tumbadas a lo largo del arco.
    let (u, w) = (k * 7.0, v * 5.0);
    let row = w.floor();
    let along = (u + row * 0.37).rem_euclid(1.0);
    let up = (w - row - 0.5).abs() * 2.0;
    let on = up < 1.0 - (along - 0.35).max(0.0) * 1.4;
    if v < 0.9 && (!on || chance((u + row * 0.37) as i32, row as i32, 53) < k * 0.95 - 0.12) {
        return CLEAR;
    }
    if v > 0.9 { lit(0xFFFFFF) } else if up < 0.16 { holy(0.2) } else { holy(0.28 + v * 0.6 - along * 0.2) }
}
