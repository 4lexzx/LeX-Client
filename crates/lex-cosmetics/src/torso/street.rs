//! Ropa de calle: el traje, la gabardina, la chaqueta universitaria, la sudadera de neón, la
//! chupa de la calavera, la equipación, el mono de carreras, la chaqueta cibernética y la
//! del dragón bordado. Todo fino y quieto: es ropa.

use std::sync::OnceLock;

use super::cut::*;
use super::emblems as art;
use super::*;
use crate::craft::{self, P2, inside};

const LINEN: Ramp = Ramp([0x858B9E, 0xACB2C3, 0xCED3DF, 0xE6E9F0, 0xF6F7FB, 0xFFFFFF]);
const SUIT: Ramp = Ramp([0x06070A, 0x0E1017, 0x191C27, 0x272B3A, 0x3B4156, 0x666F8C]);
const CAMEL: Ramp = Ramp([0x35230F, 0x5C4123, 0x86633A, 0xAD8854, 0xCDAC7A, 0xEEDDB6]);
const BOTTLE: Ramp = Ramp([0x03110B, 0x082719, 0x0E3F29, 0x195C3D, 0x2C8259, 0x78C499]);
const CALF: Ramp = Ramp([0x6B5A42, 0x9A8462, 0xC4AC84, 0xE0CCA6, 0xF2E4C6, 0xFFF9EA]);
const GRAPHITE: Ramp = Ramp([0x07080A, 0x101216, 0x1C1F26, 0x2A2E38, 0x404654, 0x707A8E]);
const ACID: Ramp = Ramp([0x1E3A00, 0x3E7400, 0x6CB800, 0xB8FF2A, 0xDCFF86, 0xF8FFE0]);
const BLACKHIDE: Ramp = Ramp([0x040405, 0x0C0C0F, 0x18181D, 0x2A2A32, 0x4B4B57, 0x9C9CAC]);
const CHROME: Ramp = Ramp([0x2B303B, 0x4E5667, 0x7D889D, 0xAFB9CB, 0xDDE4EF, 0xFFFFFF]);
const PITCH: Ramp = Ramp([0x05060C, 0x0B0E1B, 0x141930, 0x20284A, 0x34406E, 0x6E7DB4]);
const TRACK: Ramp = Ramp([0x3A0306, 0x6E070E, 0xA50F18, 0xD61F26, 0xF2514C, 0xFFA79C]);
const AMBER: Ramp = Ramp([0x4E3800, 0x835F00, 0xC09000, 0xF2BE0A, 0xFFDF4A, 0xFFF5B4]);
const NEON: Ramp = Ramp([0x003A4A, 0x00718C, 0x00AED0, 0x18E4FF, 0x8CF6FF, 0xF0FFFF]);

/// Estrella de cinco puntas.
fn star([x, y]: P2, r: f32) -> bool {
    let a = (x.atan2(y) / TAU * 5.0 + 0.5).rem_euclid(1.0) - 0.5;
    let far = x.hypot(y);
    far < r * (0.38 + 0.62 * (1.0 - a.abs() * 2.0).powf(1.35))
}
/// Canalé, como el de los puños y el bajo.
fn ribbed(r: Ramp, d: f32, tone: f32) -> Rgba {
    r.at(tone + if (d * 2.0).rem_euclid(1.0) < 0.34 { -0.17 } else { 0.05 })
}
/// Cuadros de bandera, de lado `px`.
fn checks(u: f32, y: f32, px: f32) -> bool {
    ((u / px).floor() + (y / px).floor()).rem_euclid(2.0) < 0.5
}
/// Un dibujo de lado, sin reflejo: `k` negativo lo mira al revés.
fn aside(a: art::Art, p: P2, c: P2, k: f32) -> Option<Rgba> {
    stamped(a, [(p[0] - c[0]) / k, (p[1] - c[1]) / k.abs()])
}
/// Metal pulido, para hebillas y corchetes.
fn chrome(r: Ramp) -> Paint {
    plate_metal(r, 0.66, 3)
}
/// Una hebilla cuadrada: el marco de metal y dentro lo que haya.
fn buckle(metal: Ramp, inside_: Ramp) -> Paint {
    brush(move |s| {
        let rim = s.x < 2 || s.y < 2 || s.x > s.w - 3 || s.y > s.h - 3;
        let pin = s.y == s.h / 2 && s.x < s.w * 3 / 4;
        if !s.face.side() || rim { metal.at(0.66 + daylight(s.face) + if s.x + s.y < 3 { 0.24 } else { 0.0 }) } else if pin { metal.at(0.86) } else { inside_.at(0.24) }
    })
}

// --- traje ---

/// Traje de etiqueta: raya diplomática, camisa blanca, corbata y una rosa en la solapa.
pub fn suit() -> Model {
    let c = Cut { waist: 11.2, hem: 11.2, cuff: 12.4, legs: Some(-0.05), ..SLIM };
    let mut m = sew(c, |d| {
        let ([u, y], a) = (d.p(), d.u.abs());
        let wool = |base: f32| SUIT.at(d.tone(base) + if (u * 1.2 + 0.5).rem_euclid(1.0) < 0.14 { 0.14 } else { 0.0 });
        match d.on {
            On::Front => {
                let v = (y - 16.6) * 0.36;
                if a < v {
                    return LINEN.at(d.tone(0.78) - if a > v - 0.32 { 0.36 } else { 0.0 });
                }
                // La solapa, de raso, con su muesca.
                let wide = if y > 21.5 { 1.25 } else if y > 21.05 { 0.7 } else { (y - 16.6) * 0.39 };
                if y > 16.6 && a < v + wide {
                    let edge = a > v + wide - 0.17 || (y > 21.05 && y < 21.22);
                    return SUIT.at(if edge { 0.16 } else { d.tone(0.62) + (y - 19.0) * 0.012 });
                }
                if let Some(t) = d.button([0.36, 15.6], 0.25).or(d.button([0.36, 13.9], 0.25)) {
                    return SUIT.at(t + 0.12);
                }
                // El canto cae recto y se abre en curva.
                let open = (13.3 - y).max(0.0).powi(2) * 0.46;
                if open > 0.02 && a < open {
                    return SUIT.at(0.2);
                }
                if y < 16.6 && ((u + 0.1).abs() < 0.09 && open < 0.1 || (a - open).abs() < 0.12 && open > 0.1) {
                    return SUIT.at(0.04);
                }
                if (13.9..14.7).contains(&y) && (1.8..3.7).contains(&a) {
                    return SUIT.at(if y < 14.08 { 0.06 } else { d.tone(0.54) });
                }
                wool(0.4)
            }
            On::Sleeve(_) => {
                if y < 13.0 {
                    return LINEN.at(d.tone(0.76));
                }
                let row = ((y - 13.4) / 0.55).floor();
                if d.outer() && (0.0..3.0).contains(&row) && d.button([-1.6, 13.67 + row * 0.55], 0.2).is_some() {
                    return SUIT.at(0.82);
                }
                wool(if y > 23.3 { 0.5 } else { 0.4 })
            }
            On::Leg(_) => {
                if y < 1.9 {
                    // Zapatos de charol.
                    return SUIT.at(if y < 0.34 { 0.05 } else if y > 1.72 { 0.5 } else { 0.24 + if a < 0.6 && y > 0.9 { 0.44 } else { 0.0 } });
                }
                if d.outer() && a < 0.4 { SUIT.at(d.tone(0.62)) } else if a < 0.1 && !d.outer() { SUIT.at(0.58) } else { wool(0.36) }
            }
            _ => {
                let seam = a < 0.09 && y < 22.8;
                if seam || (y < 14.0 && a < 0.2) { SUIT.at(0.1) } else if y > 23.2 { SUIT.at(d.tone(0.58)) } else { wool(0.4) }
            }
        }
    });
    let z = c.half[1];
    let b = of(&mut m, "lexPrenda");
    let silk = brush(|s| SILK.at(0.5 + daylight(s.face) + if (s.x + s.y).rem_euclid(5) == 0 { 0.26 } else { 0.0 } + if s.x == 0 { 0.12 } else { 0.0 }));
    raised(b, z, [0.0, 19.75], [1.05, 5.4], 0.15, &silk);
    raised(b, z, [0.0, 22.85], [0.95, 0.95], 0.26, &silk);
    // El pañuelo y la rosa.
    raised(b, z, [2.75, 20.0], [1.2, 0.5], 0.14, &solid(LINEN, 0.8, 3));
    let rose = [2.35, 21.35];
    raised(b, z, rose, [0.95, 0.95], 0.26, &brush(|s| SILK.at(if (s.x - s.w / 2).abs() + (s.y - s.h / 2).abs() == 2 { 0.3 } else { 0.72 } + daylight(s.face))));
    raised(b, z, [rose[0], rose[1] - 0.75], [0.3, 0.7], 0.12, &solid(GREEN, 0.5, 3));
    collar(&mut m, 1.2, 0.3, |a| if a.v > 0.5 { LINEN.at(0.86) } else { SUIT.at(if a.v < -0.7 { 0.2 } else { 0.56 } + daylight(a.spot.face)) });
    m
}

// --- gabardina ---

/// Gabardina: cruzada, con cinturón, charreteras y el cuello subido.
pub fn trench() -> Model {
    let c = Cut { hem: 3.4, ..LONG };
    let mut m = sew(c, |d| {
        let ([u, y], a) = (d.p(), d.u.abs());
        let hem = (y - 3.9).abs() < 0.09;
        let wool = |base: f32| CAMEL.smooth(d.tone(base) - if hem { 0.2 } else { 0.0 });
        match d.on {
            On::Front => {
                let v = (y - 20.0) * 0.46;
                if a < v {
                    // Un jersey de cuello alto.
                    return INK.at(0.34 + if (y * 2.4).rem_euclid(1.0) < 0.34 { -0.12 } else { 0.06 } - if a > v - 0.3 { 0.14 } else { 0.0 });
                }
                const LAPEL: [P2; 7] = [[0.0, 19.4], [3.5, 20.8], [2.5, 21.6], [4.0, 22.7], [3.6, 24.2], [1.9, 24.2], [0.0, 20.0]];
                if inside(&LAPEL, [a, y]) {
                    return CAMEL.at(if craft::near(&LAPEL[..5], [a, y]).0 < 0.15 { 0.26 } else { d.tone(0.68) });
                }
                if craft::near(&LAPEL[..3], [a, y - 0.0]).0 < 0.3 {
                    return CAMEL.at(0.24);
                }
                for row in [18.1f32, 15.6, 10.6, 8.2] {
                    if let Some(t) = [1.45, -1.45].iter().find_map(|x| d.button([*x, row], 0.32)) {
                        return CAMEL.at(t - 0.42);
                    }
                }
                // El canto de la hoja que monta sobre la otra.
                if (u - 2.35).abs() < 0.09 && y < 20.0 {
                    return CAMEL.at(0.18);
                }
                // Tapeta del hombro derecho y bolsillos en diagonal.
                if u < 0.0 && d.seam(&[[-4.7, 19.4], [-2.7, 18.8], [-1.1, 19.9]]) {
                    return CAMEL.at(0.22);
                }
                let pocket = craft::near(&[[2.9, 10.6], [3.7, 8.0]], [a, y]).0;
                if pocket < 0.32 { CAMEL.at(if pocket > 0.18 { 0.24 } else { d.tone(0.68) }) } else { wool(0.52) }
            }
            On::Sleeve(_) => {
                if (14.3..15.2).contains(&y) {
                    if d.outer() && a < 0.5 {
                        return OLDGOLD.at(if a > 0.3 || !(14.5..15.0).contains(&y) { 0.72 } else { 0.24 });
                    }
                    return CAMEL.at(if !(14.45..15.05).contains(&y) { 0.24 } else { d.tone(0.64) });
                }
                if (y - 13.4).abs() < 0.09 || (y - 23.1).abs() < 0.09 { CAMEL.at(0.24) } else { wool(0.52) }
            }
            On::Back => {
                // La capa de lluvia y la abertura.
                let edge = 18.5 + a * a * 0.05;
                if (y - edge).abs() < 0.1 { CAMEL.at(0.16) } else if y < edge && y > edge - 0.3 { CAMEL.at(0.34) } else if y < 10.4 && a < 0.1 { CAMEL.at(0.14) } else { wool(if y > edge { 0.58 } else { 0.52 }) }
            }
            _ => wool(0.5),
        }
    });
    let z = c.half[1];
    let hide = brush(|s| CAMEL.at(if s.face.side() && (s.y == 0 || s.y == s.h - 1) { 0.2 } else { 0.4 + daylight(s.face) }));
    let b = of(&mut m, "lexPrenda");
    sash(b, c, 13.3, 1.2, &hide);
    raised(b, z + 0.2, [0.6, 13.3], [1.8, 1.7], 0.16, &buckle(OLDGOLD, CAMEL));
    b.block([-1.5, 11.9, -z - 0.34], [0.95, 3.0, 0.14], &hide).spun([-1.5, 13.3, -z - 0.3], [0.0, 0.0, -9.0]);
    for (k, side) in SIDES {
        let b = of(&mut m, &format!("lexManga{side}"));
        b.block(at(k, 6.4, 24.13, 0.0), [3.7, 0.2, 1.35], &brush(|s| CAMEL.at(if s.edge() { 0.28 } else { 0.66 }))).block(at(k, 5.2, 24.27, 0.0), [0.5, 0.14, 0.5], &solid(CAMEL, 0.14, 3));
    }
    collar(&mut m, 2.3, 0.4, |a| CAMEL.at(if a.v.abs() > 0.88 { 0.26 } else { 0.6 + daylight(a.spot.face) + (chance((a.d * 6.0) as i32, (a.v * 7.0) as i32, 3) - 0.5) * 0.06 }));
    m
}

// --- universitaria ---

/// Chaqueta universitaria: lana verde, mangas de cuero claro y un tigre a la espalda.
pub fn varsity() -> Model {
    let c = Cut { half: [4.55, 2.55], waist: 11.6, hem: 11.6, cuff: 12.6, sleeve: 4.95, ..SLIM };
    let mut m = sew(c, |d| {
        let ([u, y], a) = (d.p(), d.u.abs());
        // El canalé del bajo y de los puños, con dos rayas.
        let knit = |low: f32| if (low + 0.4..low + 0.68).contains(&y) || (low + 0.98..low + 1.26).contains(&y) { ribbed(CALF, u, d.tone(0.74)) } else { ribbed(BOTTLE, u, d.tone(0.36)) };
        let gold = |t: f32| OLDGOLD.at(t);
        match d.on {
            On::Sleeve(k) => {
                if y < 14.2 {
                    return knit(12.6);
                }
                if y > 23.1 {
                    return BOTTLE.at(d.tone(0.5) - if y < 23.26 { 0.24 } else { 0.0 });
                }
                if d.outer() {
                    if k > 0.0 {
                        match d.patch("07", [0.0, 20.2], 0.3, 0.17) {
                            1 => return BOTTLE.at(0.52),
                            2 => return gold(0.78),
                            _ => {}
                        }
                    } else if star([u, y - 20.2], 1.45) {
                        return if star([u, y - 20.2], 1.05) { BOTTLE.at(0.52) } else { gold(0.78) };
                    }
                }
                d.hide(CALF, 0.6)
            }
            _ if y < 13.2 => knit(11.6),
            On::Front => {
                for row in [22.6f32, 20.5, 18.4, 16.3, 14.4] {
                    if let Some(t) = d.button([0.0, row], 0.27) {
                        return CALF.at(t + 0.16);
                    }
                }
                if (a - 0.5).abs() < 0.09 {
                    return BOTTLE.at(0.16);
                }
                match d.patch("L", [2.4, 19.9], 0.4, 0.2) {
                    1 => return CALF.at(0.8 + if (u * 6.0 + y * 6.0).rem_euclid(2.0) < 1.0 { 0.0 } else { -0.1 }),
                    2 => return gold(0.7),
                    _ => {}
                }
                let pocket = craft::near(&[[2.1, 14.1], [3.4, 16.8]], [a, y]).0;
                if pocket < 0.2 { CALF.at(0.72) } else if pocket < 0.36 { BOTTLE.at(0.14) } else { d.cloth(BOTTLE, 0.5) }
            }
            On::Back => {
                if let Some(c) = d.art(art::TIGER, [0.0, 17.1], 0.98) {
                    return c;
                }
                match d.patch("LEX", [0.0, 21.8], 0.24, 0.17) {
                    1 => CALF.at(0.84),
                    2 => gold(0.62),
                    _ => d.cloth(BOTTLE, 0.5),
                }
            }
            _ => d.cloth(BOTTLE, 0.48),
        }
    });
    collar(&mut m, 1.2, 0.5, |a| if (0.05..0.5).contains(&a.v.abs()) { ribbed(CALF, a.d, 0.74) } else { ribbed(BOTTLE, a.d, 0.4) });
    m
}

// --- sudadera ---

/// Hasta dónde baja la pintura que gotea por la manga.
fn drips(u: f32, seed: i32) -> f32 {
    let (n, t) = ((u / 0.66).floor() as i32, (u / 0.66).rem_euclid(1.0) - 0.5);
    let long = chance(n, seed, 61);
    1.2 + long * long * 5.6 * if t.abs() < 0.34 { 1.0 } else { 0.12 } - t * t * 2.0
}
/// Sudadera de neón: negra, con una cara que gotea a la espalda y pintura por las mangas.
pub fn hoodie() -> Model {
    let c = Cut { half: [4.6, 2.6], waist: 11.4, hem: 11.4, cuff: 12.6, sleeve: 5.0, ..SLIM };
    let mut m = sew(c, |d| {
        let ([u, y], a) = (d.p(), d.u.abs());
        let cotton = |base: f32| d.cloth(GRAPHITE, base);
        match d.on {
            On::Sleeve(k) => {
                if y < 13.8 {
                    return ribbed(GRAPHITE, u, d.tone(0.36));
                }
                let around = match d.s.face {
                    Face::East => u,
                    Face::South => u + 5.0,
                    Face::West => u + 10.0,
                    _ => u + 15.0,
                };
                let edge = 24.1 - drips(around, if k > 0.0 { 3 } else { 8 });
                if y > edge { ACID.glow(if y < edge + 0.2 { 0.42 } else { 0.62 }) } else { cotton(0.46) }
            }
            _ if y < 12.7 => ribbed(GRAPHITE, u, d.tone(0.36)),
            On::Front => {
                if d.text("LEX", [0.0, 20.1], 0.4) {
                    return ACID.glow(0.62);
                }
                if d.text("LEX", [0.2, 19.9], 0.4) {
                    return ACID.at(0.22);
                }
                const POUCH: [P2; 5] = [[0.0, 16.6], [2.3, 16.6], [3.4, 14.6], [3.4, 12.9], [0.0, 12.9]];
                if craft::near(&POUCH, [a, y]).0 < 0.1 { GRAPHITE.at(0.12) } else { cotton(if inside(&POUCH, [a, y]) { 0.54 } else { 0.46 }) }
            }
            On::Back => d.art(art::SMILE, [0.0, 17.5], 0.98).unwrap_or_else(|| cotton(0.46)),
            _ => cotton(0.44),
        }
    });
    let z = c.half[1];
    let b = of(&mut m, "lexPrenda");
    // Los cordones y la capucha caída.
    for h in [1.0f32, -1.0] {
        let long = 2.9 + h * 0.4;
        b.block([h * 1.1, 23.7 - long / 2.0, -z - 0.1], [0.26, long, 0.2], &brush(|s| if s.y > s.h - 4 { ACID.glow(0.62) } else { LINEN.at(0.66) }));
    }
    let cotton = brush(|s| GRAPHITE.at(0.5 + daylight(s.face) + if s.face.side() && s.y == 0 { 0.16 } else { 0.0 } + ((s.at[0] * 1.6).sin() * 0.5 + s.at[1]).sin() * 0.05));
    let b = of(&mut m, "lexCuello");
    b.block([0.0, 23.2, 3.0], [6.6, 1.9, 1.0], &cotton).block([0.0, 21.9, 2.9], [4.9, 1.3, 0.8], &cotton).block([0.0, 21.0, 2.8], [2.8, 0.9, 0.6], &cotton);
    collar(&mut m, 1.7, 0.8, |a| GRAPHITE.at(if a.spot.face == Face::North { 0.2 } else { 0.52 + daylight(a.spot.face) + (a.d * 1.9).sin() * 0.05 }));
    m
}

// --- chupa ---

/// Chupa de la calavera: cuero negro, cremalleras de plata y una calavera a la espalda.
pub fn biker() -> Model {
    let c = Cut { half: [4.5, 2.5], waist: 11.6, hem: 11.6, cuff: 12.6, sleeve: 4.86, ..SLIM };
    let mut m = sew(c, |d| {
        let (y, a) = (d.y, d.u.abs());
        // Dientes de cremallera.
        let zip = |line: &[P2]| {
            let far = d.far(line);
            (far < 0.21).then(|| CHROME.at(if far > 0.12 { 0.3 } else if (y * 3.0).rem_euclid(1.0) < 0.5 { 0.9 } else { 0.5 }))
        };
        match d.on {
            On::Front => {
                const TEE: [P2; 3] = [[-2.1, 24.2], [1.8, 24.2], [1.1, 20.4]];
                if inside(&TEE, d.p()) {
                    return LINEN.at(d.tone(0.7) - if craft::near(&[TEE[0], TEE[2], TEE[1]], d.p()).0 < 0.3 { 0.36 } else { 0.0 });
                }
                const BIG: [P2; 6] = [[-2.1, 24.2], [-3.7, 24.2], [-4.1, 20.3], [-2.0, 18.9], [1.0, 19.9], [1.1, 20.4]];
                const SMALL: [P2; 5] = [[1.8, 24.2], [3.8, 24.2], [4.0, 20.9], [2.3, 19.8], [1.1, 20.4]];
                for flap in [&BIG[..], &SMALL[..]] {
                    if inside(flap, d.p()) {
                        if let Some(t) = d.button([-3.5, 20.6], 0.24).or(d.button([3.4, 21.0], 0.24)) {
                            return CHROME.at(t + 0.14);
                        }
                        return if craft::near(&flap[1..], d.p()).0 < 0.13 { BLACKHIDE.at(0.86) } else { d.hide(BLACKHIDE, 0.56) };
                    }
                }
                if let Some(c) = zip(&[[1.05, 19.9], [0.95, 11.5]]).or_else(|| zip(&[[-3.4, 17.3], [-1.5, 16.0]])).or_else(|| zip(&[[2.0, 14.6], [3.5, 16.0]])) {
                    return c;
                }
                d.hide(BLACKHIDE, 0.38)
            }
            On::Sleeve(_) => {
                if let Some(c) = zip(&[[1.3, 12.6], [1.3, 15.8]]).filter(|_| d.s.face == Face::South || d.outer()) {
                    return c;
                }
                // El hombro, acolchado.
                if y > 20.4 && y < 23.7 && (d.outer() || a > 0.0) {
                    let t = ((y - 20.4) / 0.62).rem_euclid(1.0);
                    return BLACKHIDE.at(if t < 0.27 { 0.06 } else { 0.36 + t * 0.44 + daylight(d.s.face) });
                }
                d.hide(BLACKHIDE, 0.38)
            }
            On::Back => {
                if let Some(c) = d.art(art::SKULL, [0.0, 17.3], 0.94) {
                    return c;
                }
                match d.patch("LEX", [0.0, 22.1], 0.26, 0.17) {
                    1 => return PALE.at(0.86),
                    2 => return SILK.at(0.42),
                    _ => {}
                }
                if (y - 23.4).abs() < 0.09 { BLACKHIDE.at(0.06) } else { d.hide(BLACKHIDE, 0.38) }
            }
            _ => d.hide(BLACKHIDE, 0.34),
        }
    });
    let z = c.half[1];
    let b = of(&mut m, "lexPrenda");
    let strap = brush(|s| {
        let stud = s.face.side() && s.y == s.h / 2 && s.x % 7 == 3;
        if stud { CHROME.at(0.92) } else { BLACKHIDE.at(if s.y == 0 { 0.7 } else { 0.42 + daylight(s.face) }) }
    });
    sash(b, c, 12.3, 1.0, &strap);
    raised(b, z + 0.2, [0.95, 12.3], [1.7, 1.45], 0.16, &buckle(CHROME, BLACKHIDE));
    // Tachuelas en los hombros.
    let metal = chrome(CHROME);
    for (k, side) in SIDES {
        let b = of(&mut m, &format!("lexManga{side}"));
        for i in 0..6 {
            b.block(at(k, 5.3 + (i / 2) as f32 * 1.15, 24.16, if i % 2 == 0 { -1.05 } else { 1.05 }), [0.46, 0.34, 0.46], &metal);
        }
    }
    collar(&mut m, 1.5, 0.4, |a| BLACKHIDE.at(if a.v.abs() > 0.82 { 0.84 } else { 0.44 + daylight(a.spot.face) + ((a.d * 0.9).sin().max(0.0)).powi(4) * 0.3 }));
    m
}

// --- equipación ---

/// Camiseta 10: la equipación completa, con el 10 a la espalda.
pub fn jersey() -> Model {
    let c = Cut { waist: 11.2, hem: 11.2, cuff: 19.2, sleeve: 4.9, legs: Some(6.3), ..SLIM };
    let mut m = sew(c, |d| {
        let ([u, y], a) = (d.p(), d.u.abs());
        // La tela lleva un zigzag del mismo color.
        let weave = |base: f32| {
            let zig = ((u * 0.9).rem_euclid(2.0) - 1.0).abs();
            PITCH.at(d.tone(base) + if (y * 0.9 + zig).rem_euclid(1.0) < 0.3 { 0.1 } else { 0.0 })
        };
        let gold = |t: f32| OLDGOLD.at(t);
        // La banda que cruza el pecho y la espalda.
        let band = |x: f32| {
            let far = ((y - 18.2) - x * 0.86) * 0.758;
            if far.abs() < 1.25 { Some(SILK.at(d.tone(0.56))) } else if far.abs() < 1.5 { Some(gold(0.74)) } else { None }
        };
        match d.on {
            On::Front => {
                let v = (y - 21.9) * 0.9;
                if a < v {
                    return CLEAR;
                }
                if y > 21.4 && a < v + 0.5 {
                    return gold(if a < v + 0.18 { 0.5 } else { 0.78 });
                }
                // El escudo.
                const SHIELD: [P2; 5] = [[0.0, 1.0], [0.85, 0.8], [0.8, -0.3], [0.45, -0.9], [0.0, -1.25]];
                let q = [(u - 2.75).abs(), y - 20.6];
                if inside(&SHIELD, q) {
                    return if d.text("L", [2.75, 20.6], 0.17) { LINEN.at(0.9) } else if craft::near(&SHIELD, q).0 < 0.2 { gold(0.8) } else { SILK.at(0.5) };
                }
                match d.patch("10", [-2.6, 20.8], 0.18, 0.0) {
                    1 => return gold(0.86),
                    _ => {}
                }
                match d.patch("LEX", [0.0, 17.2], 0.34, 0.17) {
                    1 => return LINEN.at(0.94),
                    2 => return PITCH.at(0.12),
                    _ => {}
                }
                band(u).unwrap_or_else(|| weave(0.46))
            }
            On::Back => {
                match d.patch("10", [0.0, 17.0], 0.62, 0.2) {
                    1 => return LINEN.at(d.tone(0.86)),
                    2 => return gold(0.72),
                    _ => {}
                }
                if d.text("LEX", [0.0, 22.2], 0.26) { LINEN.at(0.92) } else { weave(0.46) }
            }
            On::Sleeve(_) => {
                if y < 19.9 { gold(if y < 19.4 { 0.5 } else { 0.78 }) } else if d.outer() && a < 0.75 { SILK.at(d.tone(0.56)) } else { weave(0.46) }
            }
            On::Leg(k) => {
                if y < 6.9 { gold(if y < 6.5 { 0.5 } else { 0.78 }) } else if d.outer() && a < 0.75 { SILK.at(d.tone(0.56)) } else if k > 0.0 && d.s.face == Face::North && d.text("10", [0.4, 8.4], 0.17) { gold(0.86) } else { weave(0.42) }
            }
            On::Side(_) => SILK.at(d.tone(0.5)),
        }
    });
    collar(&mut m, 0.6, 0.2, |a| OLDGOLD.at(if a.v < -0.5 { 0.5 } else { 0.78 }));
    m
}

// --- carreras ---

/// Mono de carreras: rojo y blanco, con bandera de cuadros y el 7.
pub fn racer() -> Model {
    let c = Cut { waist: 11.9, hem: 11.9, cuff: 11.92, legs: Some(-0.05), ..SLIM };
    let mut m = sew(c, |d| {
        let ([u, y], a) = (d.p(), d.u.abs());
        let (red, white, black) = (|t: f32| d.cloth(TRACK, t), |t: f32| d.cloth(LINEN, t), |t: f32| d.cloth(GRAPHITE, t));
        // Del hombro hacia abajo: blanco, la bandera de cuadros y rojo.
        let livery = |top: f32| {
            if y > top + 1.0 { white(0.76) } else if y > top { if checks(u, y - top, 0.5) { GRAPHITE.at(0.2) } else { LINEN.at(0.84) } } else if y > top - 0.17 { GRAPHITE.at(0.12) } else { red(0.52) }
        };
        match d.on {
            On::Front | On::Back => {
                let front = d.on == On::Front;
                if y < 13.2 {
                    // El cinturón.
                    return if a < 0.7 && front { TRACK.at(if (y - 12.6).abs() < 0.3 { 0.8 } else { 0.4 }) } else { GRAPHITE.at(0.24 + if y > 13.0 { 0.24 } else { 0.0 }) };
                }
                if a > 3.75 {
                    return black(0.32);
                }
                if a > 3.58 {
                    return LINEN.at(0.8);
                }
                if front {
                    if d.text("LEX", [0.0, 17.2], 0.36) {
                        return LINEN.at(0.94);
                    }
                    if d.text("7", [2.6, 22.4], 0.24) {
                        return TRACK.at(0.6);
                    }
                    // Los parches de los patrocinadores.
                    if (y - 14.9).abs() < 0.32 && (0.7..3.2).contains(&a) {
                        return if (y - 14.9).abs() < 0.1 && (1.0..2.9).contains(&a) { GRAPHITE.at(0.3) } else { [LINEN, AMBER][usize::from(u > 0.0)].at(0.74) };
                    }
                    return if a < 0.09 { CHROME.at(if (y * 3.0).rem_euclid(1.0) < 0.5 { 0.8 } else { 0.4 }) } else { livery(20.2 + a * 0.18) };
                }
                let r = u.hypot(y - 16.9);
                if r < 2.75 {
                    return if d.text("7", [0.1, 16.9], 0.5) { GRAPHITE.at(0.16) } else if r > 2.5 { GRAPHITE.at(0.2) } else { LINEN.at(0.88) };
                }
                if d.text("LEX", [0.0, 21.9], 0.24) { GRAPHITE.at(0.2) } else { livery(20.2 + a * 0.18) }
            }
            On::Side(_) => black(0.3),
            On::Sleeve(_) => {
                if y < 14.1 {
                    // Guantes.
                    return if (y - 13.9).abs() < 0.2 { TRACK.at(0.62) } else { black(0.34) };
                }
                if d.outer() && a < 0.62 && y < 19.6 { white(0.78) } else { livery(20.0) }
            }
            On::Leg(_) => {
                if y < 2.7 {
                    return if y < 0.45 { LINEN.at(0.7) } else if y > 2.4 { TRACK.at(0.6) } else { black(0.3) };
                }
                if d.outer() && a < 0.62 { white(0.76) } else if (5.4..7.6).contains(&y) && d.s.face == Face::North && a < 1.5 { black(if (y * 2.0).rem_euclid(1.0) < 0.3 { 0.2 } else { 0.36 }) } else { red(0.5) }
            }
        }
    });
    collar(&mut m, 1.0, 0.3, |a| if a.v < -0.5 { TRACK.at(0.56) } else { LINEN.at(0.82) });
    m
}

// --- cibernética ---

/// Chaqueta cibernética: negra y amarilla, con el cuello alto encendido y un casco de neón a
/// la espalda.
pub fn cyber() -> Model {
    let c = Cut { half: [4.56, 2.56], waist: 11.6, hem: 11.6, cuff: 12.6, sleeve: 4.95, ..SLIM };
    let mut m = sew(c, |d| {
        let ([u, y], a) = (d.p(), d.u.abs());
        let shell = |t: f32| d.cloth(GRAPHITE, t);
        let sun = |t: f32| d.cloth(AMBER, t);
        let hazard = |x: f32| if (x * 1.1 + y * 1.1).rem_euclid(1.0) < 0.5 { AMBER.at(0.66) } else { GRAPHITE.at(0.14) };
        match d.on {
            On::Front => {
                // La hoja izquierda monta sobre la otra, en diagonal.
                let edge = 0.7 + (y - 12.0) * 0.1;
                if (u - edge).abs() < 0.12 {
                    return NEON.glow(0.7);
                }
                if (u - edge).abs() < 0.3 || (y - 12.7).abs() < 0.1 {
                    return GRAPHITE.at(0.06);
                }
                if y < 12.6 {
                    return hazard(u);
                }
                let yoke = 19.4 + (a - 1.4).max(0.0) * 0.5;
                if y > yoke && a > 0.9 {
                    return if y < yoke + 0.2 { AMBER.at(0.26) } else { sun(0.62) };
                }
                if d.text("L-77", [-2.4, 17.9], 0.17) {
                    return AMBER.at(0.74);
                }
                // Bolsillo con solapa.
                if (1.7..3.9).contains(&a) && (13.6..16.2).contains(&y) {
                    let rim = !(1.87..3.73).contains(&a) || !(13.77..16.03).contains(&y) || (y - 15.2).abs() < 0.09;
                    return if rim { GRAPHITE.at(0.08) } else { shell(0.56) };
                }
                shell(0.42)
            }
            On::Back => {
                if y < 12.6 {
                    return hazard(u);
                }
                if let Some(c) = d.art(art::VISOR, [0.0, 17.7], 0.98) {
                    return c;
                }
                if (y - 12.7).abs() < 0.1 { GRAPHITE.at(0.06) } else if y > 22.9 { sun(0.62) } else if y > 22.7 { AMBER.at(0.26) } else { shell(0.4) }
            }
            On::Sleeve(k) => {
                if (y - 17.3).abs() < 0.11 {
                    return NEON.glow(0.7);
                }
                if (y - 17.3).abs() < 0.28 {
                    return GRAPHITE.at(0.05);
                }
                if y < 13.4 {
                    return ribbed(GRAPHITE, u, 0.3);
                }
                if y > 22.4 || ((13.7..16.6).contains(&y) && k < 0.0) {
                    return sun(0.6);
                }
                // Un código de barras en el antebrazo.
                if d.outer() && k > 0.0 && (13.9..16.3).contains(&y) && a < 1.5 {
                    return if chance((u * 6.0).floor() as i32, 1, 9) > 0.45 { GRAPHITE.at(0.1) } else { AMBER.at(0.72) };
                }
                shell(0.42)
            }
            _ => if y < 12.6 { hazard(u) } else { shell(0.36) },
        }
    });
    collar(&mut m, 2.7, 0.4, |a| match a.spot.face {
        Face::North => AMBER.at(0.44),
        _ if a.v.abs() < 0.12 => NEON.glow(0.7),
        _ if a.v.abs() > 0.86 => AMBER.at(0.6),
        _ => GRAPHITE.at(0.4 + daylight(a.spot.face)),
    });
    m
}

// --- dragón bordado ---

/// La línea del cuerpo del dragón, de la cola al cuello, y por dónde va cada punto.
fn spine() -> &'static [P2] {
    static LINE: OnceLock<Vec<P2>> = OnceLock::new();
    LINE.get_or_init(|| craft::curve(&[[-1.4, -5.0], [1.2, -5.1], [3.2, -3.9], [2.3, -2.2], [-0.4, -1.5], [-2.9, -0.4], [-3.1, 1.8], [-1.1, 3.1], [0.9, 2.8]], 90))
}
/// El dragón bordado, de lado a lado de la espalda: escamas rojas, barriga y crin de oro.
fn dragon(p: P2) -> Option<Rgba> {
    const HEAD: P2 = [1.45, 2.3];
    if let Some(c) = aside(art::DRAGON_HEAD, p, HEAD, 0.98) {
        return Some(c);
    }
    let line = spine();
    let (far, t) = craft::near(line, p);
    let i = ((t * (line.len() - 1) as f32) as usize).min(line.len() - 2);
    let (dx, dy) = (line[i + 1][0] - line[i][0], line[i + 1][1] - line[i][1]);
    let up = dx * (p[1] - line[i][1]) - dy * (p[0] - line[i][0]) > 0.0;
    let d = t * 21.0;
    let wide = 0.13 + 0.62 * (t / 0.45).min(1.0).powf(0.8) - 0.1 * ((t - 0.8) / 0.2).max(0.0);
    if far < wide {
        let v = far / wide * if up { 1.0 } else { -1.0 };
        if v < -0.34 {
            return Some(GOLD.at(if (d * 1.6).rem_euclid(1.0) < 0.3 { 0.46 } else { 0.84 }));
        }
        let row = ((v + 1.0) * 3.0).floor();
        let scale = (d * 1.3 + if row.rem_euclid(2.0) < 0.5 { 0.0 } else { 0.5 }).rem_euclid(1.0);
        return Some(RED.at(if scale > 0.7 { 0.82 } else if scale > 0.24 { 0.56 } else { 0.32 }));
    }
    // La crin, en puntas, y la llama de la cola.
    let saw = (d * 0.62).rem_euclid(1.0);
    if up && t > 0.04 && far < wide + 0.6 * (1.0 - saw) * (t * 4.0).min(1.0) {
        return Some(GOLD.at(if saw < 0.4 { 0.8 } else { 0.56 }));
    }
    const TAIL: [&[P2]; 3] = [&[[-1.2, -4.75], [-2.4, -4.0], [-3.7, -4.1], [-2.7, -4.6], [-1.3, -5.2]], &[[-1.3, -4.8], [-2.6, -4.9], [-3.8, -5.4], [-2.5, -5.4], [-1.2, -5.25]], &[[-1.2, -5.0], [-2.1, -5.6], [-2.7, -6.3], [-1.6, -6.0], [-0.9, -5.2]]];
    if TAIL.iter().any(|l| inside(l, p)) {
        return Some(GOLD.at(if (p[0] * 3.0 + p[1] * 2.0).rem_euclid(1.0) < 0.4 { 0.6 } else { 0.84 }));
    }
    // Las patas, con sus garras.
    const LEGS: [[P2; 3]; 4] = [[[1.6, -2.6], [0.9, -3.4], [0.0, -3.3]], [[1.3, -1.5], [2.4, -0.7], [3.2, -1.0]], [[-2.3, -0.7], [-1.3, 0.4], [-0.5, 0.1]], [[-3.2, 1.0], [-3.9, 0.0], [-3.8, -0.8]]];
    for [a, b, c] in LEGS {
        if craft::near(&[a, b, c], p).0 < 0.21 {
            return Some(GOLD.at(0.6));
        }
        let (dx, dy) = ((c[0] - b[0]) * 0.55, (c[1] - b[1]) * 0.55);
        for turn in [-0.7f32, 0.0, 0.7] {
            if craft::near(&[c, [c[0] + dx - dy * turn, c[1] + dy + dx * turn]], p).0 < 0.09 {
                return Some(GOLD.at(1.0));
            }
        }
    }
    None
}
/// Olas en arcos: la espuma, clara.
fn surf(u: f32, y: f32, r: f32) -> Option<f32> {
    // De la fila de abajo a la de arriba: cada una tapa media de la que tiene detrás.
    (0..8).find_map(|row| {
        let shift = if row % 2 == 0 { 0.0 } else { r };
        let x = (u + shift + r).rem_euclid(2.0 * r) - r;
        let far = x.hypot(y - row as f32 * r * 0.52);
        (y >= row as f32 * r * 0.52 && far < r).then(|| if (far / r * 3.0).fract() < 0.36 { 0.92 } else { 0.4 + far / r * 0.2 })
    })
}
/// Chaqueta del dragón: raso negro con un dragón bordado que cruza la espalda, mangas rojas
/// y olas en el bajo.
pub fn sukajan() -> Model {
    let c = Cut { half: [4.55, 2.55], waist: 11.6, hem: 11.6, cuff: 12.6, sleeve: 4.95, ..SLIM };
    let mut m = sew(c, |d| {
        let ([u, y], a) = (d.p(), d.u.abs());
        // Raso: un brillo largo y suave.
        let satin = |r: Ramp, base: f32| r.at(d.tone(base) + (cloud(u * 0.7 + 3.0, y * 0.24, 31) - 0.5).max(0.0) * 0.5);
        let knit = |low: f32| {
            let n = ((y - low) / 0.27).floor() as i32;
            ribbed([INK, OLDGOLD, SILK, OLDGOLD, INK, INK][n.clamp(0, 5) as usize], u, [0.34, 0.62, 0.5, 0.62, 0.34, 0.34][n.clamp(0, 5) as usize])
        };
        // Las olas del bajo, con espuma.
        let tide = |high: f32| (y < high).then(|| surf(u, y - 13.2, 1.1)).flatten().map(|t| if t > 0.8 { LINEN.at(0.86) } else { SKY.at(t - 0.12) });
        match d.on {
            On::Sleeve(_) => {
                if y < 14.2 {
                    return knit(12.6);
                }
                if y > 22.9 {
                    return if y < 23.15 { OLDGOLD.at(0.7) } else { satin(INK, 0.44) };
                }
                if d.outer() && a < 0.5 { satin(INK, 0.44) } else if d.outer() && a < 0.68 { OLDGOLD.at(0.7) } else { satin(SILK, 0.52) }
            }
            _ if y < 13.2 => knit(11.6),
            On::Front => {
                if a < 0.1 {
                    return OLDGOLD.at(if (y * 3.0).rem_euclid(1.0) < 0.5 { 0.86 } else { 0.5 });
                }
                // Dos cabezas de dragón que se miran.
                if let Some(c) = aside(art::DRAGON_HEAD, [a, y], [2.9, 19.4], -0.62) {
                    return c;
                }
                if let Some(c) = tide(15.6 + (u * 1.3).sin() * 0.3) {
                    return c;
                }
                satin(INK, 0.44)
            }
            On::Back => dragon([u, y - 18.6]).or_else(|| tide(14.0)).unwrap_or_else(|| satin(INK, 0.44)),
            _ => tide(15.0).unwrap_or_else(|| satin(INK, 0.4)),
        }
    });
    collar(&mut m, 1.2, 0.5, |a| if (0.1..0.46).contains(&a.v.abs()) { ribbed(OLDGOLD, a.d, 0.62) } else { ribbed(SILK, a.d, 0.5) });
    m
}
