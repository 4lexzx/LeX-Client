//! Escarcha: metal tallado como un cristal, racimos de hielo con luz por dentro y copos.

use std::f32::consts::{PI, TAU};

use super::*;
use crate::paint::STEEL;

const ICE: Ramp = Ramp([0x1C5CB0, 0x3C92E0, 0x74C4F8, 0xB0E6FF, 0xE0F8FF, 0xFFFFFF]);
const NAVY: Ramp = Ramp([0x0A1222, 0x142440, 0x213A62, 0x345687, 0x547CB0, 0x93B8DE]);

/// Destellos que se encienden y se apagan.
fn twinkle(d: &Dot, much: f32) -> bool {
    let q = |v: f32| (v * 2.0).floor() as i32;
    let own = chance(q(d.at[0]) * 7 + q(d.at[2]), q(d.at[1]), 41);
    ((own + d.time) * TAU).sin() > 0.7 && chance(q(d.at[0]), q(d.at[1]) * 3 + q(d.at[2]), 43) < much
}
/// Metal tallado como un cristal: caras grandes, unas con luz y otras en sombra, con su
/// arista en medio.
fn cut(d: &Dot) -> Rgba {
    let r = d.ore();
    let (x, y) = (d.at[0], d.at[1]);
    let u = (y + x.abs() * 1.3) / 4.4;
    let v = (y - x.abs() * 0.9 + 1.6) / 6.0;
    let line = u.rem_euclid(1.0) < 0.1;
    let tone = match (x < 0.0, u.floor().rem_euclid(2.0) < 1.0, v.floor().rem_euclid(2.0) < 1.0) {
        (true, true, true) => 0.68,
        (true, true, false) | (true, false, true) => 0.56,
        (true, false, false) | (false, true, true) => 0.44,
        (false, ..) => 0.32,
    };
    r.at(if d.far < 0.36 { 0.98 } else if line { 0.84 } else { tone })
}
/// Una aguja de hielo hacia arriba, que luego se pone donde haga falta.
fn needle(long: f32, wide: f32, half: f32) -> Shape {
    flat(vec![[-wide * 0.66, -0.4], [-wide, long * 0.3], [-wide * 0.14, long], [wide * 0.14, long], [wide, long * 0.2], [wide * 0.66, -0.4]], move |_, far| if far < wide * 0.42 { half * 0.5 } else { half }, move |d| {
        if twinkle(d, 0.1) {
            return lit(0xFFFFFF);
        }
        // Azul por dentro y casi blanco en la punta; un lado con luz y el otro en sombra.
        let up = d.y / long;
        let side = if wide > 0.85 && d.x.abs() < 0.26 { 0.22 } else if d.x < 0.0 { 0.12 } else { -0.16 };
        ICE.glow((0.22 + up * 0.5 + side + if up > 0.86 { 0.16 } else { 0.0 }).clamp(0.0, 0.99))
    })
    .lit()
}
/// Un racimo desde un punto: el ángulo (0, hacia arriba; positivo, a la izquierda), el largo,
/// el ancho y a qué lado de grueso.
fn cluster(s: &mut Vec<Shape>, at: P2, all: &[[f32; 4]]) {
    for &[turn, long, wide, z] in all {
        s.push(needle(long, wide, wide * 0.8).set([at[0], at[1], z], turn));
    }
}
/// Un copo de seis brazos en una moneda de metal.
fn flake(at: V3, r: f32, half: f32) -> [Shape; 2] {
    let rim = coin(at, r, half - 0.45, |d| d.ore().at(0.6 + d.y * 0.1 + d.grain(0.12, 3)));
    let face = coin(at, r - 0.35, half, move |d| {
        let l = d.x.hypot(d.y);
        // Un brazo cada sesenta grados, con sus dos ramas.
        let turn = (d.y.atan2(d.x) + PI / 6.0).rem_euclid(PI / 3.0) - PI / 6.0;
        let (along, across) = (l * turn.cos(), (l * turn.sin()).abs());
        let arm = across < 0.2 || (along - 0.55 * r - across).abs() < 0.17 && across < 0.62;
        if arm {
            lit(if twinkle(d, 0.5) { 0xFFFFFF } else { 0xE4F8FF })
        } else {
            ICE.glow(0.12 + (1.0 - l / r) * 0.3 + (d.time * TAU).sin() * 0.05)
        }
    })
    .lit();
    [rim, face]
}
/// Cuero azul con sus anillas.
fn handle(s: &mut Vec<Shape>, top: f32) {
    s.push(haft(-8.6, top, 0.8, NAVY, [-7.6, -1.6], NAVY));
    for y in [-1.4, -4.6, -7.8] {
        s.push(band(y, 1.15, 0.6));
    }
    pommel(s, -8.6);
}
fn pommel(s: &mut Vec<Shape>, y: f32) {
    cluster(s, [0.0, y + 0.4], &[[180.0, 3.6, 0.95, 0.0], [150.0, 2.2, 0.7, 0.0], [-150.0, 2.2, 0.7, 0.0]]);
    s.push(lathe(vec![[y - 0.2, 0.9], [y + 0.4, 1.3], [y + 1.0, 1.2]], fitting(0.5)));
}
/// La escarcha que trepa por el metal desde `from`, en ese sentido.
fn rime(a: &mut Arm, room: [P2; 2], z: f32, line: Vec<P2>, from: P2, long: f32) {
    sheen(a, ROOT, room, z, move |p, time| {
        if !crate::craft::inside(&line, p) {
            return CLEAR;
        }
        // Una escarcha que se deshace en picos, y destellos por encima.
        let far = (p[0] - from[0]).hypot(p[1] - from[1]) / long + (p[0] * 2.4 + 0.6).sin() * 0.11 + (p[0] * 5.3).cos() * 0.05;
        let q = |v: f32| (v * 2.0).floor() as i32;
        let own = chance(q(p[0]), q(p[1]), 77);
        match far {
            v if v < 0.26 => lit(0xF2FCFF),
            v if v < 0.38 => lit(0xBCE8FF),
            v if v < 0.47 => lit(0x7CC6F6),
            _ if own > 0.9 && ((own * 97.0 + time) * TAU).sin() > 0.55 => lit(0xFFFFFF),
            _ => CLEAR,
        }
    });
}

pub fn sword(a: &mut Arm) {
    let mut s = Vec::new();
    let half = [[0.0, 15.2], [1.15, 13.2], [2.0, 10.8], [1.55, 9.6], [2.4, 7.8], [1.75, 6.5], [2.3, 4.6], [1.75, 3.0], [1.8, -1.0]];
    let line = both(&half);
    s.push(flat(line.clone(), thin(0.8), cut));
    s.push(haft(-8.4, -1.4, 0.82, NAVY, [-8.2, -2.4], NAVY));
    s.push(band(-5.4, 1.1, 0.5));
    pommel(&mut s, -8.4);
    // La guarda: un racimo que se abre hacia los lados.
    s.push(block([0.0, -1.6, 0.0], [4.0, 1.4, 2.4], fitting(0.5)));
    for k in SIDES {
        cluster(&mut s, [1.2 * k, -1.4], &[[-74.0 * k, 6.4, 1.05, 0.0], [-48.0 * k, 4.4, 0.85, 0.0], [-100.0 * k, 4.2, 0.85, 0.0], [-128.0 * k, 2.8, 0.7, 0.0], [-30.0 * k, 3.4, 0.7, 0.9], [-30.0 * k, 3.4, 0.7, -0.9], [-88.0 * k, 3.0, 0.8, 1.1], [-88.0 * k, 3.0, 0.8, -1.1]]);
    }
    s.extend(flake([0.0, -1.0, 0.0], 2.2, 2.0));
    a.carve(ROOT, s);
    rime(a, [[-2.5, 0.0], [2.5, 13.0]], 0.82, line, [0.0, -1.0], 7.0);
    slash(a, [7.0, 19.6], 106.0);
}

pub fn pickaxe(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 5.6);
    let line = vec![[0.8, 8.4], [3.4, 9.4], [4.8, 8.4], [6.6, 8.2], [7.6, 6.2], [9.4, 4.8], [9.6, 1.0], [8.0, 3.2], [6.6, 3.9], [5.6, 5.2], [3.6, 5.2], [0.8, 4.8]];
    for k in SIDES {
        let one = flat(line.clone(), thick(0.5, 1.3), cut);
        s.push(if k < 0.0 { one.mirrored() } else { one });
        // Hielo por arriba y carámbanos por abajo.
        for (x, y, turn, long, wide) in [(2.2, 8.0, -18.0, 3.6, 0.9), (4.0, 7.9, -34.0, 2.8, 0.8), (5.8, 7.2, -50.0, 2.2, 0.7)] {
            cluster(&mut s, [x * k, y], &[[turn * k, long, wide, 0.0]]);
        }
        for (x, y, long) in [(2.3, 5.7, 3.4), (3.7, 5.8, 2.4), (5.2, 5.8, 1.9)] {
            cluster(&mut s, [x * k, y], &[[180.0, long, 0.62, 0.0]]);
        }
    }
    s.push(block([0.0, 6.6, 0.0], [3.6, 3.8, 2.8], fitting(0.48)));
    cluster(&mut s, [0.0, 8.2], &[[0.0, 4.4, 1.0, 0.0], [16.0, 2.8, 0.7, 0.0], [-16.0, 2.8, 0.7, 0.0]]);
    s.extend(flake([0.0, 6.6, 0.0], 2.3, 2.1));
    a.carve(ROOT, s);
    slash(a, [8.0, 16.0], 96.0);
}

pub fn axe(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 8.4);
    let line = vec![[-0.6, 8.8], [-2.6, 9.6], [-4.2, 13.2], [-5.8, 10.8], [-9.0, 11.8], [-8.6, 8.6], [-11.0, 6.4], [-8.7, 4.4], [-9.0, 1.2], [-6.0, 2.4], [-4.0, -0.6], [-2.8, 3.4], [-0.6, 4.2]];
    s.push(flat(line.clone(), thick(0.55, 1.8), cut));
    s.push(block([0.0, 6.5, 0.0], [2.8, 4.8, 2.6], fitting(0.48)));
    // El hielo que sale por la raíz y por detrás.
    cluster(&mut s, [-1.4, 6.6], &[[62.0, 5.0, 0.95, 0.9], [62.0, 5.0, 0.95, -0.9], [96.0, 4.2, 0.85, 0.9], [96.0, 4.2, 0.85, -0.9], [128.0, 3.8, 0.75, 0.9], [128.0, 3.8, 0.75, -0.9]]);
    cluster(&mut s, [1.0, 6.6], &[[-84.0, 5.4, 1.05, 0.0], [-56.0, 4.0, 0.85, 0.0], [-114.0, 3.8, 0.8, 0.0]]);
    cluster(&mut s, [0.0, 8.6], &[[0.0, 4.0, 0.95, 0.0], [-22.0, 2.6, 0.7, 0.0]]);
    s.extend(flake([0.0, 6.5, 0.0], 2.1, 2.1));
    a.carve(ROOT, s);
    slash(a, [6.0, 17.0], 104.0);
}

pub fn shovel(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 5.0);
    let line = both(&[[0.0, 14.4], [1.6, 12.6], [3.2, 9.8], [3.7, 7.2], [2.9, 5.2], [1.4, 4.2]]);
    s.push(flat(line.clone(), |p, far| if far < 0.5 { 0.3 } else if far < 1.3 || p[0].abs() < 0.6 { 0.8 } else { 0.3 }, cut));
    s.push(lathe(vec![[2.2, 0.95], [3.2, 1.5], [4.8, 1.4]], fitting(0.5)));
    for k in SIDES {
        cluster(&mut s, [0.8 * k, 4.2], &[[-52.0 * k, 4.8, 0.95, 0.0], [-86.0 * k, 3.6, 0.8, 0.0], [-122.0 * k, 2.6, 0.7, 0.0], [-24.0 * k, 3.6, 0.7, 0.9], [-24.0 * k, 3.6, 0.7, -0.9]]);
    }
    s.extend(flake([0.0, 4.4, 0.0], 1.9, 2.0));
    a.carve(ROOT, s);
    rime(a, [[-3.8, 5.0], [3.8, 13.0]], 0.82, line, [0.0, 4.0], 8.0);
    slash(a, [8.0, 18.6], 92.0);
}

pub fn hoe(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 7.6);
    let line = vec![[-0.6, 9.0], [-3.2, 9.6], [-4.6, 10.6], [-6.4, 9.2], [-8.4, 8.0], [-9.4, 5.4], [-10.6, 3.0], [-10.2, -0.4], [-8.6, 3.0], [-6.8, 5.4], [-4.6, 6.6], [-0.6, 6.4]];
    s.push(flat(line, thick(0.5, 1.3), cut));
    for (x, y, long, wide) in [(-2.2, 7.0, 3.8, 0.75), (-3.8, 7.0, 3.0, 0.68), (-5.3, 6.6, 2.4, 0.62), (-6.7, 5.8, 1.9, 0.56)] {
        cluster(&mut s, [x, y], &[[180.0, long, wide, 0.0]]);
    }
    s.push(block([0.0, 7.4, 0.0], [2.8, 3.4, 2.6], fitting(0.48)));
    cluster(&mut s, [1.0, 7.6], &[[-80.0, 4.8, 1.0, 0.0], [-52.0, 3.6, 0.8, 0.0], [-112.0, 3.2, 0.75, 0.0]]);
    cluster(&mut s, [0.0, 8.8], &[[0.0, 3.8, 0.9, 0.0], [20.0, 2.6, 0.7, 0.0]]);
    s.extend(flake([0.0, 7.4, 0.0], 2.0, 2.0));
    a.carve(ROOT, s);
    slash(a, [8.0, 16.4], 96.0);
}

pub fn bow(a: &mut Arm) {
    let tip: P2 = [1.6, 9.6];
    strung(a, &Strung { hinge: [-4.0, 3.0], tip, low: None, give: 7.0, draw: 5.0 }, 0x6FC4F4, 0xE8FAFF);
    let mut s = vec![rod(-2.8, 2.8, 0.88, |d| d.wrap(NAVY, 1.05)).at([-4.0, 0.0, 0.0])];
    for k in SIDES {
        s.push(rod(-0.5, 0.5, 1.6, |d| d.plate(STEEL, 0.5)).at([-4.0, 2.9 * k, 0.0]));
        // Dos cristales que guían la flecha.
        cluster(&mut s, [-4.6, 1.7 * k], &[[90.0 - 14.0 * k, 3.6, 0.8, 0.0]]);
    }
    a.carve(ROOT, s);
    for (bone, k) in [("lexArmaArriba", 1.0), ("lexArmaAbajo", -1.0)] {
        let mut s = Vec::new();
        s.push(vein(bend(&[[-4.0, 3.2 * k, 0.0, 1.1], [-4.4, 4.7 * k, 0.0, 1.05], [-3.4, 6.7 * k, 0.0, 0.9], [-1.6, 8.2 * k, 0.0, 0.75], [0.3, 9.1 * k, 0.0, 0.62], [1.8, 9.7 * k, 0.0, 0.5]], 24), 1.0, |d| {
            let u = (d.d / 2.4).rem_euclid(1.0);
            if u < 0.2 { STEEL.at(0.6 + d.grain(0.2, 3)) } else { NAVY.at(0.4 + if d.far > 0.5 { 0.16 } else { 0.0 } + d.grain(0.16, 3)) }
        }));
        // Las agujas crecen por fuera, cada vez más cortas.
        for (x, y, turn, long, wide) in [(-4.6, 4.0, 74.0, 4.4, 0.95), (-4.2, 5.5, 56.0, 5.0, 1.0), (-3.1, 7.1, 36.0, 4.4, 0.92), (-1.6, 8.3, 20.0, 3.4, 0.8), (0.0, 9.0, 4.0, 2.6, 0.7)] {
            let turn = if k > 0.0 { turn } else { 180.0 - turn };
            cluster(&mut s, [x, y * k], &[[turn, long, wide, 0.0]]);
        }
        for z in [0.9, -0.9] {
            let turn = if k > 0.0 { 30.0 } else { 150.0 };
            cluster(&mut s, [-4.0, 3.6 * k], &[[turn, 3.4, 0.75, z]]);
        }
        cluster(&mut s, [1.4, 9.5 * k], &[[if k > 0.0 { -44.0 } else { -136.0 }, 3.2, 0.72, 0.0]]);
        a.carve(bone, s);
    }
    let x = tip[0];
    shaft(a, x, 12.6, STEEL);
    let mut s = vec![needle(5.0, 1.15, 0.8).set([x - 12.0, 0.0, 0.0], 90.0)];
    for k in SIDES {
        s.push(needle(2.6, 0.7, 0.4).set([x - 12.2, 0.4 * k, 0.0], 90.0 - 52.0 * k));
        for (at, long) in [(-2.2, 3.2), (-1.0, 2.6)] {
            s.push(needle(long, 0.55, 0.3).set([x + at, 0.2 * k, 0.0], -90.0 + 34.0 * k));
        }
    }
    a.carve("lexArmaFlecha", s);
    // Nieve en espiral alrededor de la punta.
    let mut s = Vec::new();
    for i in 0..14 {
        let t = i as f32 / 13.0;
        let (sin, cos) = (t * 13.0).sin_cos();
        let r = 1.4 + t * 1.3;
        s.push(ball([x - 16.4 + t * 9.0, sin * r, cos * r], [0.5 - t * 0.16; 3], move |d| lit(if (t * 2.0 - d.time).rem_euclid(1.0) < 0.3 { 0xFFFFFF } else { 0xA8E2FF })).lit());
    }
    a.carve("lexArmaCarga", s);
}

/// El tajo: una lámina de hielo que se rompe en copos.
fn slash(a: &mut Arm, reach: P2, wide: f32) {
    swoosh(a, reach, wide, wake);
}
pub(super) fn wake(k: f32, v: f32, _time: f32) -> Rgba {
    let (u, w) = ((k * 11.0 + v * 5.0).floor() as i32, (k * 11.0 - v * 5.0).floor() as i32);
    let own = chance(u, w, 23);
    if v < 0.9 && own < k * 0.9 - 0.1 {
        return CLEAR;
    }
    if v > 0.93 { lit(0xFFFFFF) } else { ICE.glow((0.2 + own * 0.35 + v * 0.42).min(0.98)) }
}
