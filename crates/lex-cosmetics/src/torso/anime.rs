//! De anime, para el torso: un haori de cuadros, un gi, el abrigo de un alquimista, el de un
//! almirante, una chaqueta de exploración y un chaleco ninja. Quietos: solo los mueve la tela.

use std::f32::consts::PI;

use super::cut::*;
use super::*;
use crate::craft::{P2, inside, near};

const MEADOW: Ramp = Ramp([0x08291F, 0x0F4435, 0x17654F, 0x24876B, 0x45AE8B, 0x9CE2C6]);
const SOOT: Ramp = Ramp([0x060709, 0x0D0F12, 0x16191D, 0x22272D, 0x363D45, 0x6C7884]);
/// El uniforme oscuro de debajo de los haoris.
const DRILL: Ramp = Ramp([0x0B0809, 0x171113, 0x251C1F, 0x372B2F, 0x514145, 0x8C7A7E]);
const CHALK: Ramp = Ramp([0x777D8E, 0xA3A9B8, 0xCBD0DB, 0xE5E9EF, 0xF6F8FB, 0xFFFFFF]);
const CHROME: Ramp = Ramp([0x2B303B, 0x4E5667, 0x7D889D, 0xAFB9CB, 0xDDE4EF, 0xFFFFFF]);
const TURTLE: Ramp = Ramp([0x6E1F04, 0xA83808, 0xDD570F, 0xF6771E, 0xFF9E44, 0xFFD396]);
const NAVY: Ramp = Ramp([0x050A1E, 0x0B1538, 0x14245A, 0x203A86, 0x3B5DB4, 0x8AA6E6]);
const SCARLET: Ramp = Ramp([0x3A0509, 0x690A11, 0x9C131B, 0xC8232A, 0xE64B49, 0xFF9A8E]);
const TAN: Ramp = Ramp([0x3A2410, 0x5E3F1E, 0x87602F, 0xB08347, 0xCFA76B, 0xEFD7AA]);
const OLIVE: Ramp = Ramp([0x182010, 0x2B391B, 0x445629, 0x61783A, 0x889F58, 0xC4D594]);
const INKED: Rgba = [0x12, 0x12, 0x17, 0xFF];

/// Trazos de pincel: el punto cae en alguna de las líneas, de medio ancho `w`.
fn brushed(lines: &[&[P2]], p: P2, w: f32) -> bool {
    lines.iter().any(|l| {
        let (far, t) = near(l, p);
        // Más grueso al apoyar que al soltar.
        far < w * (1.12 - t * 0.3)
    })
}
/// Fuerza.
const POWER: [&[P2]; 3] = [&[[-0.78, 0.38], [0.72, 0.42]], &[[0.72, 0.42], [0.64, -0.5], [0.38, -0.86], [0.1, -0.68]], &[[0.02, 0.98], [-0.06, 0.1], [-0.3, -0.5], [-0.8, -0.94]]];
/// Justicia, en dos signos.
const RIGHT: [&[P2]; 5] = [&[[-0.84, 0.82], [0.86, 0.86]], &[[0.04, 0.82], [0.04, -0.84]], &[[0.04, 0.06], [0.7, 0.1]], &[[-0.52, 0.28], [-0.52, -0.84]], &[[-0.98, -0.86], [0.98, -0.82]]];
const DUTY: [&[P2]; 14] = [
    &[[-0.42, 1.04], [-0.22, 0.8]], &[[0.44, 1.04], [0.2, 0.8]], &[[-0.66, 0.72], [0.68, 0.74]], &[[-0.5, 0.46], [0.52, 0.48]], &[[-0.94, 0.18], [0.94, 0.2]], &[[0.0, 0.72], [0.0, 0.18]],
    &[[-0.3, 0.06], [-0.8, -0.08]], &[[-0.98, -0.28], [0.98, -0.26]], &[[-0.44, 0.0], [-0.44, -0.9], [-0.66, -0.8]], &[[-0.92, -0.74], [-0.08, -0.46]], &[[0.14, 0.1], [0.3, -0.5], [0.8, -1.0], [0.96, -0.72]], &[[0.76, -0.42], [0.14, -0.94]], &[[0.52, 0.06], [0.76, -0.1]], &[[-0.08, -0.28], [-0.08, -0.29]],
];

// --- haori de cuadros ---

/// Haori de cuadros verdes y negros, abierto sobre un uniforme oscuro con cinturón blanco.
pub fn checks() -> Model {
    let c = Cut { half: [4.72, 2.7], waist: 12.2, hem: 6.4, split: 1.35, cuff: 12.9, sleeve: 5.2, ..LONG };
    let mut m = sew(c, |d| {
        let ([u, y], a) = (d.p(), d.u.abs());
        if d.on == On::Front && a < 1.35 && y > 12.1 {
            if y < 13.5 {
                // El cinturón blanco y su hebilla.
                return if a < 0.62 && (12.35..13.3).contains(&y) { if a < 0.34 && (12.6..13.05).contains(&y) { CHROME.at(0.2) } else { CHROME.at(0.82) } } else { CHALK.at(d.tone(0.72) - if y > 13.3 { 0.4 } else { 0.0 }) };
            }
            if let Some(t) = [22.2f32, 20.0, 17.8, 15.6].iter().find_map(|r| d.button([0.0, *r], 0.27)) {
                return CHROME.at(t + 0.16);
            }
            return if a < 0.07 || y > 23.4 { DRILL.at(0.1) } else { d.cloth(DRILL, 0.5) };
        }
        // La tira que remata la abertura.
        if d.on == On::Front && a < 1.85 {
            return SOOT.at(d.tone(0.5) + if a < 1.5 { 0.3 } else { 0.0 });
        }
        let half = if d.on == On::Front { 0.0 } else { 0.5 };
        let (i, j) = ((u / 1.5 + half).floor() as i32, ((y - 0.4) / 1.5).floor() as i32);
        let t = d.tone(0.52) + if (y - 0.4).rem_euclid(1.5) < 0.12 { -0.05 } else { 0.0 };
        if (i + j).rem_euclid(2) == 0 { MEADOW.smooth(t + 0.05) } else { SOOT.smooth(t) }
    });
    collar(&mut m, 1.0, 0.3, |a| SOOT.at(0.5 + daylight(a.spot.face) + if a.v > 0.5 { 0.3 } else { 0.0 }));
    m
}

// --- gi ---

/// Gi naranja: la camiseta azul por debajo, el cinturón anudado a un lado, las muñequeras y el
/// pantalón ancho, con un signo de fuerza en el pecho y otro grande a la espalda.
pub fn gi() -> Model {
    let c = Cut { half: [4.5, 2.5], waist: 11.9, cuff: 20.2, sleeve: 4.84, legs: Some(1.7), ..SLIM };
    let mut m = sew(c, |d| {
        let ([u, y], a) = (d.p(), d.u.abs());
        let cloth = |t: f32| TURTLE.smooth(d.tone(t));
        // Un círculo blanco con su signo.
        let badge = |c: P2, r: f32| -> Option<Rgba> {
            let (x, h) = (u - c[0], y - c[1]);
            let far = x.hypot(h);
            if far > r { None } else if far > r - 0.16 { Some(INKED) } else { Some(if brushed(&POWER, [x / r * 1.5, h / r * 1.5], 0.16) { INKED } else { CHALK.at(d.tone(0.8)) }) }
        };
        match d.on {
            On::Sleeve(_) => {
                // El gi acaba en la sisa; la manga corta es de la camiseta.
                if y > 23.1 { cloth(0.5) } else if y > 22.9 { TURTLE.at(0.1) } else if y < 20.5 { NAVY.at(0.2) } else { NAVY.smooth(d.tone(0.5)) }
            }
            On::Leg(_) => if y < 2.5 { TURTLE.at(d.tone(0.3) + if (u * 2.4).rem_euclid(1.0) < 0.4 { -0.14 } else { 0.1 }) } else { cloth(0.46) },
            On::Front => {
                let v = (y - 18.4) * 0.52;
                if y > 23.1 && a < 1.7 {
                    return if y > 23.36 && a < 1.45 { CLEAR } else { NAVY.at(0.2) };
                }
                if a < v {
                    return NAVY.smooth(d.tone(0.5));
                }
                // Las solapas, y la de encima que cruza hacia un lado.
                if a < v + 0.16 { return TURTLE.at(0.12); }
                if a < v + 0.62 && y > 18.0 { return cloth(0.6); }
                if (a - v - 0.7).abs() < 0.09 && y > 18.2 || d.seam(&[[0.0, 18.4], [-1.5, 13.3]]) { return TURTLE.at(0.16); }
                badge([2.75, 19.5], 1.12).unwrap_or_else(|| cloth(0.5))
            }
            On::Back => badge([0.0, 18.5], 2.75).unwrap_or_else(|| cloth(0.5)),
            On::Side(_) => if y > 20.4 && a < 1.3 { NAVY.smooth(d.tone(0.4)) } else { cloth(0.44) },
        }
    });
    let navy = |base: f32| brush(move |s| NAVY.at(base + daylight(s.face) + if s.face.side() && (s.y == 0 || s.y == s.h - 1) { 0.2 } else if s.y == s.h / 2 { -0.08 } else { 0.0 } + (chance(s.x, s.y, 5) - 0.5) * 0.05));
    let b = of(&mut m, "lexPrenda");
    sash(b, c, 12.8, 1.35, &navy(0.44));
    b.block([1.9, 12.8, -2.9], [1.25, 1.45, 0.5], &navy(0.56));
    // Los dos cabos del cinturón, sobre la pierna.
    let b = m.bone("lexCabos", "lexPrenda", [1.9, 12.5, -2.8]);
    b.rotates(min(leg(1.0) * 0.94, 0.0) - 2.0 + sin(life() * 67.0) * 0.8, "", "");
    for (x, tall, lean) in [(1.45f32, 3.9f32, -7.0f32), (2.4, 3.2, 8.0)] {
        b.block([x, 12.3 - tall / 2.0, -2.86], [0.84, tall, 0.2], &navy(0.5)).spun([x, 12.3, -2.86], [0.0, 0.0, lean]);
    }
    for (k, side) in SIDES {
        of(&mut m, &format!("lexHombro{side}")).block(at(k, 6.0, 13.8, 0.0), [4.66, 2.2, 4.66], &navy(0.46));
    }
    m
}

// --- alquimista ---

/// Una cruz con una serpiente enroscada, dos alas y una corona, de alto 7.
fn serpent([x, y]: P2) -> bool {
    let a = x.abs();
    let pole = a < 0.17 && (-3.1..2.3).contains(&y);
    let arms = (y - 0.9).abs() < 0.17 && a < 1.7 || (a - 1.62).abs() < 0.14 && (y - 0.9).abs() < 0.42;
    // La serpiente va más gruesa por el centro y acaba en la cabeza, arriba a un lado.
    let t = ((y + 3.0) / 5.0).clamp(0.0, 1.0);
    let snake = (-3.0..2.0).contains(&y) && (x - (y * 1.9 + 0.7).sin() * (0.62 + t * 0.4)).abs() < 0.17 + (t * PI).sin() * 0.16 || (x - 0.8).hypot((y - 2.1) * 1.3) < 0.36;
    let wing = (0..3).any(|i| {
        let f = i as f32;
        near(&[[0.3, 2.3 + f * 0.12], [1.3, 2.62 + f * 0.36], [2.3 - f * 0.4, 2.3 + f * 0.62]], [a, y]).0 < 0.14
    });
    let crown = (3.2..3.4).contains(&y) && a < 0.75 || (3.4..4.1).contains(&y) && [0.0f32, 0.62].iter().any(|c| (a - c).abs() < (4.1 - y) * 0.28);
    pole || arms || snake || wing || crown
}
/// Abrigo rojo de alquimista: capucha caída, chaqueta negra con ribete claro, cinturón y la
/// serpiente en la cruz a la espalda.
pub fn alchemist() -> Model {
    let c = Cut { half: [4.66, 2.66], waist: 12.4, hem: 3.4, split: 1.9, cuff: 12.8, sleeve: 5.0, ..LONG };
    let mut m = sew(c, |d| {
        let ([u, y], a) = (d.p(), d.u.abs());
        let wool = |t: f32| SCARLET.smooth(d.tone(t));
        match d.on {
            On::Front if a < 1.95 && y > 12.2 => {
                if y < 13.5 {
                    return if a < 0.66 { CHROME.at(if a < 0.36 && (12.6..13.1).contains(&y) { 0.1 } else { 0.8 }) } else { LEATHER.at(d.tone(0.4)) };
                }
                // Los ribetes de la chaqueta y sus broches.
                if (a - 0.75).abs() < 0.11 || y > 23.3 { return CHROME.at(0.74); }
                if a < 0.64 && (y - 14.6).rem_euclid(2.0) < 0.3 { return CHROME.at(0.56); }
                if a < 0.08 { SOOT.at(0.05) } else { d.cloth(SOOT, 0.46) }
            }
            On::Front if a < 2.2 => SCARLET.at(d.tone(0.76)),
            On::Back if serpent([u, (y - 16.7) * 0.98]) => SOOT.at(d.tone(0.34)),
            On::Sleeve(_) if y < 14.9 => if y > 14.7 { SOOT.at(0.2) } else { wool(0.62) },
            _ if (c_hem(y)) => SOOT.at(d.tone(0.3)),
            On::Back if a < 0.08 && y < 11.0 => SCARLET.at(0.08),
            _ => wool(0.5),
        }
    });
    // La capucha, caída sobre los hombros.
    let b = of(&mut m, "lexCuello");
    let felt = |base: f32| brush(move |s| SCARLET.smooth(base + daylight(s.face) * 1.1 + (cloud(s.at[0] * 0.9, s.at[1] * 0.9, 7) - 0.5) * 0.34 - if s.face == Face::Up { 0.2 } else { 0.0 }));
    b.block([0.0, 24.1, 3.5], [7.0, 1.3, 1.9], &felt(0.6)).block([0.0, 23.0, 3.7], [5.8, 1.7, 1.7], &felt(0.5)).block([0.0, 21.9, 3.5], [3.8, 1.3, 1.2], &felt(0.42));
    for k in [1.0f32, -1.0] {
        b.block([k * 3.95, 24.3, 1.6], [1.2, 0.9, 4.2], &felt(0.6)).spun([k * 3.95, 24.3, 1.6], [0.0, 0.0, k * 12.0]);
    }
    m
}
/// La raya oscura del bajo.
fn c_hem(y: f32) -> bool {
    (3.8..4.05).contains(&y)
}

// --- almirante ---

/// Abrigo de almirante: blanco y largo, abierto, con el cuello alto, charreteras de oro con
/// flecos y dos signos de justicia a pincel en la espalda.
pub fn admiral() -> Model {
    let c = Cut { half: [4.72, 2.72], waist: 12.4, hem: 2.4, split: 2.0, cuff: 12.8, sleeve: 5.1, ..LONG };
    let mut m = sew(c, |d| {
        let ([u, y], a) = (d.p(), d.u.abs());
        let white = |t: f32| CHALK.smooth(d.tone(t));
        let hem = (2.9..3.1).contains(&y);
        match d.on {
            On::Front => {
                if a < 2.0 { return CLEAR; }
                // La solapa vuelta, azul por el canto.
                let fold = 3.5 - (24.0 - y) * 0.16;
                if y > 15.4 && a < fold { return if a > fold - 0.14 { NAVY.at(0.5) } else { white(0.9) }; }
                if y > 15.4 && a < fold + 0.2 { return CHALK.at(0.16); }
                if let Some(t) = [13.9f32, 11.6].iter().find_map(|r| d.button([if u > 0.0 { 2.7 } else { -2.7 }, *r], 0.3)) { return OLDGOLD.at(t + 0.16); }
                if hem { OLDGOLD.at(0.7) } else { white(0.66) }
            }
            On::Back => {
                let k = 2.05;
                if brushed(&RIGHT, [u / k, (y - 20.4) / k], 0.17) || brushed(&DUTY, [u / k, (y - 15.6) / k], 0.115) { return INKED; }
                if hem { OLDGOLD.at(0.7) } else if a < 0.07 && y < 11.0 { CHALK.at(0.1) } else { white(0.66) }
            }
            On::Sleeve(_) => {
                if y < 15.0 {
                    return if (13.3..13.55).contains(&y) || (14.2..14.45).contains(&y) { OLDGOLD.at(0.8) } else { NAVY.at(d.tone(0.4)) };
                }
                white(0.64)
            }
            _ => if hem { OLDGOLD.at(0.7) } else { white(0.6) },
        }
    });
    for (k, side) in SIDES {
        // La charretera: la pala, el cordón y los flecos por fuera.
        let b = of(&mut m, &format!("lexManga{side}"));
        b.block(at(k, 6.3, 24.25, 0.0), [4.3, 0.42, 4.3], &brush(|s| OLDGOLD.at(0.66 + daylight(s.face) * 0.6 + if s.edge() { 0.22 } else if (s.x + s.y) % 4 == 0 { -0.12 } else { 0.0 })));
        b.block(at(k, 7.35, 23.1, 0.0), [2.9, 2.4, 5.5], &brush(move |s| {
            if !s.face.side() || s.face == if k > 0.0 { Face::West } else { Face::East } { return CLEAR; }
            let u = if matches!(s.face, Face::East | Face::West) { s.at[2] } else { s.at[0] };
            let n = (u * 2.6 + 20.0).floor() as i32;
            let low = 22.0 + chance(n, 3, 7) * 0.34;
            if s.at[1] < low { CLEAR } else { SATIN.at(if s.at[1] > 23.9 { 0.9 } else if (u * 2.6).rem_euclid(1.0) < 0.3 { 0.24 } else { 0.76 - (24.0 - s.at[1]) * 0.12 }) }
        }));
    }
    collar(&mut m, 2.5, 0.3, |a| if a.v > 0.82 { OLDGOLD.at(0.78) } else if a.spot.face == Face::North { NAVY.at(0.42) } else { CHALK.at(0.66 + daylight(a.spot.face) + if (a.t - 0.5).abs() > 0.47 { 0.2 } else { 0.0 }) });
    m
}
const SATIN: Ramp = Ramp([0x6E4A0C, 0xA87416, 0xDCA42C, 0xF8CB52, 0xFFE594, 0xFFFADC]);

// --- exploración ---

/// El escudo con dos alas cruzadas, una azul y otra blanca. De medio ancho 1.
fn crest([x, y]: P2) -> Option<Rgba> {
    const SHIELD: [P2; 5] = [[-1.0, 1.16], [1.0, 1.16], [1.0, -0.66], [0.0, -1.3], [-1.0, -0.66]];
    const FIELD: [P2; 5] = [[-0.88, 1.04], [0.88, 1.04], [0.88, -0.59], [0.0, -1.15], [-0.88, -0.59]];
    // Cada ala: seis filas de plumas que suben hacia fuera, partidas en dos.
    let wing = |k: f32, x: f32| {
        (0..6).find_map(|i| {
            let f = i as f32;
            let from = [k * (-0.34 + f * 0.05), -1.0 + f * 0.3];
            let to = [k * (0.36 + f * 0.13), -0.56 + f * 0.36];
            let (far, t) = near(&[from, to], [x, y]);
            (far < 0.115 && (t - 0.46).abs() > 0.06).then_some(t)
        })
    };
    if let Some(t) = wing(1.0, x) { return Some(CHALK.at(0.7 + t * 0.3)); }
    if let Some(t) = wing(-1.0, x) { return Some(NAVY.at(0.5 + t * 0.24)); }
    if inside(&FIELD, [x, y]) { return Some(rgb(if x.abs() < 0.05 || (y - 0.2).abs() < 0.05 { 0x9AA0A2 } else { 0x4B5250 })); }
    inside(&SHIELD, [x, y]).then(|| rgb(0xD9DCDC))
}
/// Chaqueta corta de exploración: color canela sobre camisa clara, con el correaje cruzado y
/// las dos alas en la espalda, los hombros y el bolsillo.
pub fn scout() -> Model {
    let c = Cut { half: [4.5, 2.5], waist: 11.9, cuff: 12.6, sleeve: 4.86, legs: Some(6.2), ..SLIM };
    let mut m = sew(c, |d| {
        let ([u, y], a) = (d.p(), d.u.abs());
        let suede = |t: f32| TAN.smooth(d.tone(t));
        // Las correas, sobre lo que haya.
        let strap = |t: f32| LEATHER.at(d.tone(t));
        let belt = |far: f32| -> Option<Rgba> { (far < 0.3).then(|| strap(if far > 0.19 { 0.62 } else { 0.34 })) };
        let low = 16.8 - if d.on == On::Front { (a - 1.2).max(0.0) * 0.14 } else { 0.0 };
        match d.on {
            On::Leg(k) => {
                // Solo el correaje: dos vueltas al muslo y las que suben a la cadera.
                let up = near(&[[0.4 * k, 6.4], [1.0 * k, 12.0]], [u, y]).0.min(if d.outer() { u.abs() } else { 9.0 });
                [(y - 7.0).abs(), (y - 9.4).abs(), up].into_iter().find_map(belt).unwrap_or(CLEAR)
            }
            On::Sleeve(_) => {
                if let Some(c) = d.outer().then(|| crest([u / 1.5, (y - 20.7) / 1.5])).flatten() { return c; }
                if y < 13.2 { suede(0.34) } else if (13.2..13.36).contains(&y) { TAN.at(0.1) } else { suede(0.52) }
            }
            _ if y > low => {
                let open = 0.95 + (24.0 - y) * 0.07;
                if d.on == On::Front && a < open {
                    // La camisa y la correa del pecho.
                    if let Some(c) = belt((y - 18.6).abs()).or_else(|| belt((a - 1.9).abs() + 0.1)) { return c; }
                    return if a < 0.8 && y > 23.0 - a { CHALK.at(0.2) } else { CHALK.at(d.tone(0.62)) };
                }
                if d.on == On::Front {
                    // Solapa, bolsillos y costuras.
                    if a < open + 0.16 { return TAN.at(0.12); }
                    if y > 20.6 && a < open + 0.9 - (y - 20.6) * 0.06 { return suede(0.66); }
                    if u > 0.0 { if let Some(c) = crest([(u - 3.1) / 0.95, (y - 19.4) / 0.95]) { return c; } }
                    if u < 0.0 && (2.2..4.0).contains(&a) && (18.2..20.0).contains(&y) { return if y > 19.4 { suede(0.66) } else if a < 2.34 || a > 3.86 || y < 18.36 || y > 19.26 { TAN.at(0.16) } else { suede(0.5) }; }
                }
                if d.on == On::Back { if let Some(c) = crest([u / 2.6, (y - 20.3) / 2.6]) { return c; } }
                if y < low + 0.75 { return suede(if y > low + 0.6 { 0.1 } else { 0.38 }); }
                suede(0.52)
            }
            _ => {
                // Por debajo, la camisa con el cinturón y las correas que bajan.
                let hips = (y - 12.7).abs();
                if hips < 0.62 {
                    return if d.on == On::Front && a < 0.6 { CHROME.at(if a < 0.32 && hips < 0.3 { 0.1 } else { 0.8 }) } else { strap(if hips > 0.48 { 0.62 } else { 0.34 }) };
                }
                if d.on == On::Front || d.on == On::Back { if let Some(c) = belt((a - 2.1 - (16.0 - y) * 0.1).abs()) { return c; } }
                if y > low - 0.24 { CHALK.at(0.1) } else { CHALK.at(d.tone(0.62)) }
            }
        }
    });
    collar(&mut m, 1.1, 0.3, |a| TAN.at(0.62 + daylight(a.spot.face) + if a.v < -0.6 { -0.4 } else { 0.0 }));
    m
}

// --- chaleco ninja ---

/// Una espiral de radio 1.
fn swirl([x, y]: P2) -> bool {
    let far = x.hypot(y);
    far < 1.0 && (far * 2.3 - y.atan2(x) / TAU).rem_euclid(1.0) < 0.52
}
/// Chaleco ninja: verde y acolchado, con cuello, seis bolsillos de pergaminos y una espiral roja
/// en la espalda y en los hombros, sobre mangas azul noche.
pub fn flak() -> Model {
    let c = Cut { half: [4.62, 2.62], waist: 12.0, hem: 12.0, cuff: 12.6, sleeve: 4.8, ..SLIM };
    let mut m = sew(c, |d| {
        let ([u, y], a) = (d.p(), d.u.abs());
        let pad = |t: f32| OLIVE.smooth(d.tone(t));
        // Los pespuntes que parten el acolchado.
        let quilt = |row: f32, tall: f32| ((y - row) / tall).rem_euclid(1.0) * tall;
        let red = |t: f32| SCARLET.at(d.tone(t));
        match d.on {
            On::Sleeve(_) => {
                if d.outer() && swirl([u / 1.35, (y - 20.4) / 1.35]) { return red(0.62); }
                if y < 13.1 { NAVY.at(d.tone(0.2)) } else { NAVY.smooth(d.tone(0.4)) }
            }
            On::Front => {
                if a < 0.16 { return CHROME.at(if (y * 3.0).rem_euclid(1.0) < 0.5 { 0.34 } else { 0.6 }); }
                if a < 0.34 { return OLIVE.at(0.1); }
                let q = quilt(12.0, 1.72);
                if y < 17.1 { if q < 0.14 { OLIVE.at(0.08) } else if q > 1.52 { pad(0.72) } else { pad(0.5) } } else { pad(0.44) }
            }
            On::Back => {
                let far = u.hypot(y - 18.8);
                if far < 2.05 { return if swirl([u / 1.9, (y - 18.8) / 1.9]) { red(0.62) } else if far > 1.9 { OLIVE.at(0.08) } else { pad(0.42) }; }
                let q = quilt(12.0, 1.72);
                if q < 0.14 && y < 23.0 { OLIVE.at(0.1) } else if q > 1.52 { pad(0.7) } else { pad(0.5) }
            }
            _ => if (a - 1.5).abs() < 0.09 { OLIVE.at(0.1) } else { pad(0.42) },
        }
    });
    let z = c.half[1];
    let b = of(&mut m, "lexPrenda");
    // Los bolsillos: tres a cada lado, con su tapa.
    for k in [1.0f32, -1.0] {
        for i in 0..3 {
            let x = k * (1.0 + i as f32 * 1.16);
            raised(b, z, [x, 19.5], [1.0, 3.7], 0.55, &brush(|s| OLIVE.smooth(0.5 + daylight(s.face) + if s.face.side() && s.y < 2 { 0.22 } else if s.face.side() && s.y == 6 { -0.34 } else if s.x == 0 { 0.14 } else if s.x == s.w - 1 { -0.12 } else { 0.0 })));
        }
    }
    // La riñonera de atrás, y las hombreras acolchadas.
    b.block([0.0, 13.6, z + 0.45], [4.4, 2.1, 0.95], &brush(|s| OLIVE.smooth(0.5 + daylight(s.face) + if s.y == 5 { -0.34 } else if s.y < 5 { 0.16 } else { 0.0 })));
    for k in [1.0f32, -1.0] {
        b.block([k * 3.0, 24.12, 0.0], [3.2, 0.5, 2.0 * z + 0.3], &brush(|s| OLIVE.smooth(0.56 + daylight(s.face) * 0.7 + if s.edge() { 0.12 } else { 0.0 })));
    }
    collar(&mut m, 1.9, 0.62, |a| OLIVE.smooth(0.52 + daylight(a.spot.face) + if (a.t * 7.0).rem_euclid(1.0) < 0.07 { -0.36 } else if a.v > 0.7 { 0.2 } else { 0.0 }));
    m
}
