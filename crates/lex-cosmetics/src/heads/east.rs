//! Lo de Oriente: el embozo del ninja, el sombrero de paja del ronin y la máscara de ópera
//! que cambia de cara.

use std::f32::consts::TAU;

use super::fit::*;
use super::hats::loosely;
use super::masks::ember_eye;
use super::*;
use crate::craft::{P2, inside, near};
use crate::hands::{ball, sheet};
use crate::rite::rise;

const INDIGO: Ramp = Ramp([0x0B0D13, 0x161923, 0x242936, 0x363D4E, 0x525C73, 0x8390AC]);
const CHAKRA: Ramp = Ramp([0x0A2A8C, 0x145AD8, 0x2E92FF, 0x62C8FF, 0xB0ECFF, 0xF6FEFF]);
const STRAW: Ramp = Ramp([0x4E3612, 0x7A5820, 0xA67E34, 0xCBA350, 0xE6C877, 0xFAEAB4]);
const PAPER: Ramp = Ramp([0x6E5A3C, 0x9C8660, 0xC6B288, 0xE4D4AE, 0xF5EBD0, 0xFFFCF2]);
const WHITEHAIR: Ramp = Ramp([0x7C7A78, 0xA8A6A2, 0xCFCDC8, 0xE8E6E1, 0xF6F5F2, 0xFFFFFF]);
const FESTIVE: Ramp = Ramp([0x3E0508, 0x7A0B0E, 0xB8161A, 0xE23026, 0xFF6C48, 0xFFC29C]);

/// Un hueso que va con la cara y no con el sombrero.
fn face(m: &mut Model) {
    m.bone("lexCara", "head", [0.0, 28.0, 0.0]);
}

// --- ninja ---

/// El embozo: los pliegues salen de la nariz y dan la vuelta. `low`: lo que baja para quien
/// tiene los ojos más abajo.
fn muffled([u, y]: P2, low: f32) -> Rgba {
    let a = u.abs();
    let top = 26.7 - low + (1.0 - a / 1.1).max(0.0) * 0.6 - (a / 4.57).min(1.0).powi(2) * 0.3 + ((a - 6.0) / 12.3).clamp(0.0, 1.0) * 0.4;
    if y > top {
        return CLEAR;
    }
    if y < SPAN[0] {
        return INDIGO.at(0.06);
    }
    let fold = (y * 2.5 - a * 0.62 * (1.0 - a / 24.0) + cloud(a * 0.4, y * 0.3, 21) * 3.4).sin();
    let nose = if a < 0.55 { 0.12 } else if a < 0.95 { -0.12 } else { 0.0 };
    INDIGO.at(0.42 + fold * 0.17 + nose + if top - y < 0.16 { 0.26 } else { 0.0 } + (chance((a * PX) as i32, (y * PX) as i32, 3) - 0.5) * 0.06)
}
/// Lo que sobresale la tela: la nariz, el dobladillo y los pliegues.
fn bulky([u, y]: P2) -> f32 {
    let c = muffled([u, y], 0.0);
    if c == CLEAR || y < SPAN[0] {
        return 0.0;
    }
    let a = u.abs();
    if (25.5..27.3).contains(&y) && a < 1.05 - (y - 25.5) * 0.26 {
        return if a < 0.5 { 1.0 } else { 0.75 };
    }
    let fold = (y * 2.5 - a * 0.62 * (1.0 - a / 24.0) + cloud(a * 0.4, y * 0.3, 21) * 3.4).sin();
    if fold > 0.05 || muffled([u, y + 0.25], 0.0) == CLEAR { 0.5 } else { 0.25 }
}
/// La capucha, para quien tiene los ojos más abajo: lo tapa todo menos una rendija. Lo que
/// falta hasta el borde de la rendija; con menos de 0, dentro.
fn slit([u, y]: P2) -> f32 {
    let a = u.abs();
    (y - 25.6 - a * 0.06).abs() - 0.76 * (1.0 - (a / 4.25).min(1.0).powi(4)).sqrt()
}
fn hooded(p: P2) -> Rgba {
    let ([u, y], d) = (p, slit(p));
    let a = u.abs();
    if d < 0.0 && a < H || y > 29.4 {
        return CLEAR;
    }
    if y < SPAN[0] {
        return INDIGO.at(0.06);
    }
    // Los pliegues rodean la rendija y se van hacia la nuca.
    let fold = (d * 5.2 + a * 0.5 + cloud(a * 0.4, y * 0.4, 21) * 3.0).sin();
    INDIGO.at(0.42 + fold * 0.17 + if d < 0.2 && a < 4.4 { 0.26 } else { 0.0 } + (chance((a * PX) as i32, (y * PX) as i32, 3) - 0.5) * 0.06)
}
fn hoody(p: P2) -> f32 {
    if hooded(p) == CLEAR || p[1] < SPAN[0] {
        return 0.0;
    }
    let (a, d) = (p[0].abs(), slit(p));
    let fold = (d * 5.2 + a * 0.5 + cloud(a * 0.4, p[1] * 0.4, 21) * 3.0).sin();
    if d < 0.3 && a < 4.4 || fold > 0.1 { 0.5 } else { 0.25 }
}
/// La cinta de la frente.
fn ribbon([u, y]: P2) -> Rgba {
    let v = (y - 29.15) / 2.35;
    if !(0.0..=1.0).contains(&v) {
        return CLEAR;
    }
    SILK.at(0.46 + (v * 7.0 + cloud(u * 0.3, 0.0, 7) * 5.0).sin() * 0.1 + if v > 0.92 { 0.22 } else if v < 0.08 { -0.2 } else { 0.0 } - if u.abs() > H { 0.05 } else { 0.0 })
}
const PLATE: [P2; 8] = [[-3.6, 29.7], [-3.2, 29.3], [3.2, 29.3], [3.6, 29.7], [3.6, 30.95], [3.2, 31.35], [-3.2, 31.35], [-3.6, 30.95]];
/// La placa de la aldea: una estrella grabada, remaches y el tajo que la cruza.
fn village([x, y]: P2) -> Rgba {
    let y = y - 30.33;
    let a = x.abs();
    let (d, _) = near(&[[-3.2, -0.5], [-0.4, 0.05], [3.3, 0.42]], [x, y]);
    let shine = ((x * 0.9 - y * 0.8 + 1.0).sin() * 0.5 + 0.5).powi(4) * 0.3;
    if d < 0.1 {
        STEEL.at(0.0)
    } else if d < 0.26 && y < x * 0.14 {
        SILVER.at(0.98)
    } else if a.sqrt() + y.abs().sqrt() < 0.95 && a.hypot(y) > 0.17 {
        STEEL.at(if y < x * 0.14 { 0.3 } else { 0.12 })
    } else if (a - 2.95).hypot(y.abs() - 0.6) < 0.2 {
        STEEL.at(if (a - 2.95).hypot(y.abs() - 0.52) < 0.14 { 0.94 } else { 0.24 })
    } else {
        SILVER.at(0.44 + shine)
    }
}
/// Ninja: embozo pegado hasta la nariz y cinta roja con la placa de la aldea, tachada. Una
/// nube de humo, los ojos se encienden y una estrella da vueltas a su alrededor.
pub fn ninja() -> Model {
    let mut m = base("head-ninja", 5.6);
    let c = C.turn();
    // 0: el chakra; 1: el humo; 2: la estrella; 3: la onda.
    m.before.push(C.set(0, arc(&c, 0.1, 0.22, 0.8, 0.94) * C.now()));
    m.before.push(C.set(1, clamp((&c - 0.02) * 2.2, 0.0, 1.0) * C.now()));
    m.before.push(C.set(2, arc(&c, 0.16, 0.24, 0.72, 0.8) * C.now()));
    m.before.push(C.set(3, clamp((&c - 0.12) * 3.2, 0.0, 1.0) * C.now()));
    let cloth = Hang { links: 4, rest: 9.0, run: 66.0, fall: 4.2, swim: 4.0, low: 6.0, force: 70.0, brake: 8.0, quick: 15.0, wave: 1.1, aside: 1.7 };
    m.before.extend(C.hang(cloth, [own(0) * (38.0 + sin(life() * 210.0) * 10.0), M::N(0.0)]));
    let b = snug(&mut m);
    shell(b, |p, _| ribbon(p));
    // La placa, con la estrella y el tajo hundidos y los remaches por fuera.
    relief(b, |p| {
        let (v, metal) = ((p[1] - 29.15) / 2.35, inside(&PLATE, p));
        if !(0.0..=1.0).contains(&v) {
            0.0
        } else if !metal {
            if (0.14..0.86).contains(&v) { 0.5 } else { 0.25 }
        } else if (p[0].abs() - 2.95).hypot((p[1] - 30.33).abs() - 0.6) < 0.24 {
            1.0
        } else if village(p) == STEEL.at(0.0) || p[0].abs().sqrt() + (p[1] - 30.33).abs().sqrt() < 0.95 {
            0.5
        } else {
            0.75
        }
    }, |p| if inside(&PLATE, p) { village(p) } else { ribbon(p) });
    // El nudo de la nuca.
    let tied = |p: P2| SILK.at(0.5 + (p[1] - 30.2) * 0.14 + (p[0] * 3.0).sin() * 0.06);
    for k in [1.0, -1.0] {
        carved(b, &sided(&[[17.3, 29.5], [18.27, 29.3], [18.27, 31.2], [17.3, 31.0]], k), &sided(&[[17.55, 29.75], [18.27, 29.65], [18.27, 30.85], [17.55, 30.75]], k), [0.0, 0.62], tied);
        carved(b, &sided(&[[15.4, 29.9], [16.3, 29.3], [17.4, 29.9], [17.4, 30.7], [16.2, 31.3], [15.3, 30.7]], k), &sided(&[[15.8, 30.1], [16.4, 29.8], [17.2, 30.1], [17.2, 30.5], [16.3, 30.8], [15.75, 30.5]], k), [0.0, 0.42], tied);
    }
    // El embozo o, con los ojos más abajo, la capucha entera con su rendija.
    let b = m.bone("lexEmbozo", "lexFunda", [0.0, MID, 0.0]);
    b.scales(shown(below(-0.7, sight())));
    shell(b, |p, _| muffled(p, 0.0));
    relief(b, bulky, |p| { let c = muffled(p, 0.0); if c == CLEAR { INDIGO.at(0.6) } else { c } });
    let b = m.bone("lexCapucha", "lexFunda", [0.0, MID, 0.0]);
    b.scales(shown(below(sight(), -0.7)));
    shell(b, |p, _| hooded(p));
    relief(b, hoody, |p| { let c = hooded(p); if c == CLEAR { INDIGO.at(0.6) } else { c } });
    glint(&mut m, "lexBrillo", "lexFunda", [2.5, 30.9, -5.5], 3.6, 0xDFF4FF, arc(&c, 0.1, 0.16, 0.18, 0.3) * C.now() * 1.2 + clamp(sin(life() * 37.0) * 14.0 - 13.0, 0.0, 1.0) * 0.8);
    tails(&mut m, "lexCinta", [0.0, 29.9, 5.0], [0.6, 8.0], 4, 2.4, 1.7, 0.22, |x, d, t, _| {
        // Cada punta acaba al bies.
        if t > 0.94 + x * 0.05 { CLEAR } else { SILK.at(0.44 + (x * 2.6 + d * 0.5).sin() * 0.12 + if x.abs() > 0.8 { 0.14 } else { 0.0 } + (chance((d * 4.0) as i32, (x * 4.0) as i32, 5) - 0.5) * 0.08) }
    });
    for (k, side) in SIDES {
        // Los ojos, con una lengua de chakra que se escapa hacia fuera.
        let at = [k * 2.05, 27.75, -H - 0.1];
        let b = m.bone(&format!("lexOjo{side}"), "lexFunda", at);
        b.moves("", sight(), "");
        b.motion.scale = [grown(clamp(own(0) * 2.0, 0.0, 1.0)).to_string(), grown(own(0) * (0.86 + buzz(700.0, 0.0) * 0.14)).to_string(), String::new()];
        ember_eye(b, at, k, [1.35, 0.5], 0.36, CHAKRA);
        let at = [k * 3.2, 27.95, -H - 0.1];
        let b = m.bone(&format!("lexFuga{side}"), "lexFunda", at).turn([-34.0, 0.0, k * 58.0]);
        b.rotates(sin(life() * 190.0 + k * 40.0) * 6.0 - min(pace(), 1.2) * 14.0, "", trail(1) * 0.8).moves("", sight(), "");
        b.scales(grown(own(0) * (0.9 + buzz(430.0, k * 50.0) * 0.12)));
        flame(b, minus(at, [0.0, 0.5, 0.0]), 1.4, 3.2, CHAKRA, if k > 0.0 { 3 } else { 8 });
    }
    // La estrella: gira sobre sí misma y alrededor de la cabeza, con su estela.
    let hub = [0.0, 29.6, 0.0];
    let b = m.bone("lexOrbita", "lexFunda", hub);
    b.rotates(9.0, rise(&c, 0.16, 0.8) * 1440.0, 4.0).scales(grown(own(2)));
    hoop(b, hub, [8.4, 0.0, 0.0], [0.0, 0.0, 8.4], 14, [0.02, 0.44], [0.1, 1.2], |a| {
        let lane = (a.v * 2.6).floor() as i32;
        if a.v.abs() > 1.0 - a.t * 0.8 || a.t > 0.45 + chance(lane, 3, 5) * 0.55 { CLEAR } else { CHAKRA.glow(0.96 - a.t * 0.55 - a.v.abs() * 0.12) }
    });
    let at = plus(hub, [8.4, 0.0, 0.0]);
    let b = m.bone("lexEstrella", "lexOrbita", at);
    b.rotates("", life() * 1500.0, "");
    disc(b, at, 0.0, [[-1.8, -1.8], [1.8, 1.8]], 0.26, PX, |[x, z], _| {
        let (a, r) = (x.abs().sqrt() + z.abs().sqrt(), x.hypot(z));
        if a > 1.34 || r < 0.3 { CLEAR } else if a > 1.18 { SILVER.at(0.94) } else { STEEL.at(0.3 + r * 0.16) }
    });
    burst(&mut m, "lexHumo", "lexFunda", [0.0, 26.6, 0.0], 12, 10.0, 1.7, [rgb(0xD8DCE8), rgb(0x9AA2B4)], own(1));
    wave_ring(&mut m, "lexOnda", "lexFunda", hub, [[9.4, 0.0, 0.0], [0.0, 0.0, 9.4]], 0.32, CHAKRA, own(3));
    m
}

// --- ronin ---

/// Una hoja de arce: cinco puntas y el rabillo.
fn maple(x: f32, y: f32, tone: f32) -> Rgba {
    let (r, a) = (x.hypot(y), x.atan2(y));
    let lobe = (a * 2.5).cos().abs().powf(1.4);
    if x.abs() < 0.13 && y < 0.0 {
        FIRE.at(0.3)
    } else if r > (0.4 + lobe * 0.6) * if y < -0.3 { 0.72 } else { 1.0 } {
        CLEAR
    } else {
        FIRE.at(tone + if lobe > 0.9 { 0.16 } else { 0.0 } - r * 0.1)
    }
}

/// Ronin: sombrero de paja trenzada, con talismanes colgando del ala. Se lo cala hasta los
/// ojos, un filo de luz asoma debajo y las hojas de arce dan vueltas a su alrededor.
pub fn kasa() -> Model {
    let mut m = base("head-kasa", 6.4);
    let c = C.turn();
    // 0: calado; 1: el filo de luz; 2: las hojas.
    m.before.push(C.set(0, keys(&c, &[(0.04, 0.0), (0.18, 1.0), (0.62, 1.0), (0.72, -0.3), (0.85, 0.0)]) * C.now()));
    m.before.push(C.set(1, keys(&c, &[(0.3, 0.0), (0.35, 1.0), (0.42, 1.0), (0.58, 0.0)]) * C.now()));
    m.before.push(C.set(2, arc(&c, 0.06, 0.2, 0.84, 0.97) * C.now()));
    let cord = Hang { links: 3, rest: 3.0, run: 20.0, fall: 4.0, swim: 6.0, low: -6.0, force: 70.0, brake: 7.0, quick: 14.0, wave: 0.9, aside: 1.8 };
    m.before.extend(C.hang(cord, [M::N(0.0), own(0) * sin(life() * 160.0) * 8.0]));
    face(&mut m);
    loosely(&mut m, 0.6, [own(0) * 20.0, M::N(0.0), own(0) * -3.0], own(0) * -0.3);
    let b = of(&mut m, "lexCabeza");
    lathe(b, [0.0; 3], &[[30.3, 9.9], [32.4, 6.7], [34.4, 3.9], [36.0, 1.5], [36.5, 0.0]], 16, true, |turn, y, s| {
        let (side, across) = ((turn * 16.0).floor() as i32, (turn * 16.0).rem_euclid(1.0));
        let lane = side * 40 + s.x;
        // El borde, deshilachado.
        if y < 30.2 + chance(lane, 1, 3).powi(2) * 0.9 {
            return CLEAR;
        }
        let ring = [30.95f32, 32.4, 33.7, 35.0].iter().any(|h| (y - h).abs() < 0.15);
        let rib = !(0.07..0.93).contains(&across);
        let weave = if (s.x / 2 + s.y / 2) % 2 == 0 { 0.07 } else { -0.05 };
        let base = if s.face == Face::North { 0.12 } else { 0.52 + ((turn - 0.62) * TAU).cos() * 0.1 };
        STRAW.at(base + weave + (chance(lane, s.y / 4, 5) - 0.5) * 0.22 + if ring { -0.34 } else if rib { -0.22 } else { 0.0 })
    });
    hoop(b, [0.0, 33.0, 0.0], [6.0, 0.0, 0.0], [0.0, 0.0, 6.0], 16, [0.0, 1.0], [0.4, 0.4], |a| SILK.at(0.5 + daylight(a.spot.face) + if (a.d * 1.3).rem_euclid(1.0) < 0.4 { -0.16 } else { 0.0 }));
    b.block([0.0, 36.6, 0.0], [1.0, 0.5, 1.0], &solid(SILK, 0.6, 3));
    // El barboquejo, que se ata bajo la barbilla.
    let red = solid(SILK, 0.52, 3);
    for k in [1.0, -1.0] {
        beam(b, [k * 5.3, 31.6, -0.6], [k * 5.25, 25.3, -3.2], BACK, [0.45, 0.45], 0.1, &red);
        beam(b, [k * 5.25, 25.4, -3.2], [k * 0.4, 23.3, -5.3], UP, [0.45, 0.45], 0.1, &red);
    }
    b.block([0.0, 23.2, -5.4], [1.3, 1.0, 0.9], &red);
    tails(&mut m, "lexBorla", [0.0, 22.9, -5.5], [0.3, 7.0], 3, 1.5, 0.8, 0.5, |x, _, t, _| {
        if (0.4..0.52).contains(&t) { OLDGOLD.at(0.72) } else if t > 0.96 - (x * 5.0).sin().abs() * 0.08 { CLEAR } else { SILK.at(0.46 + if (x * 2.0).floor() as i32 % 2 == 0 { 0.16 } else { -0.06 }) }
    });
    // Talismanes de papel: uno a cada lado de la cara y dos detrás.
    for (i, (deg, tall)) in [(217.0f32, 4.2f32), (323.0, 3.6), (140.0, 3.4), (42.0, 4.0)].into_iter().enumerate() {
        let (s, q) = deg.to_radians().sin_cos();
        let f = i as f32;
        let at = [q * 9.2, 30.5, s * 9.2];
        let b = m.bone(&format!("lexPapel{i}"), "lexCabeza", at).turn([0.0, (-q).atan2(-s).to_degrees(), 0.0]);
        b.rotates(sin(life() * (64.0 + f * 7.0) + f * 70.0) * 7.0 + min(pace(), 1.2) * (s * 26.0) + own(0) * (s * -18.0) - thump(0) * 8.0, sin(life() * 47.0 + f * 90.0) * 9.0, trail(2) * 0.5 + sin(life() * 53.0 + f * 40.0) * 4.0);
        cutout(b, at, [0.0; 3], [[-0.9, -tall], [0.9, 0.1]], 0.0, 0.12, GRAIN, move |[x, y], _| {
            let (d, a) = (-y / tall, x.abs());
            let torn = chance((x * 4.0).floor() as i32, i as i32, 5) * 0.09;
            let bar = (0.1..0.2).contains(&d);
            let zig = d > 0.26 && d < 0.6 && (x - ((d * 26.0).sin() * 0.42)).abs() < 0.2;
            let seal = (d - 0.76).abs() < 0.1 && a < 0.5;
            if d > 1.0 - torn { CLEAR } else if bar || zig || seal { rgb(0xA8161C) } else { PAPER.at(0.72 - d * 0.16 + if a > 0.68 { -0.14 } else { 0.0 }) }
        });
    }
    // El filo de luz que se ve por debajo del ala.
    let at = [-2.0, 27.5, -5.4];
    glint(&mut m, "lexMirada", "lexCara", at, 5.4, 0xC4ECFF, own(1) * (0.9 + buzz(900.0, 0.0) * 0.1));
    let b = m.bone("lexFilo", "lexCara", at);
    b.motion.scale = [grown(own(1)).to_string(), grown(own(1) * own(1)).to_string(), String::new()];
    sheet(b, [0.0, 27.5, -5.45], [0.0, 0.0, -4.0], [10.0, 0.5], 0.08, |[x, y], _| {
        let half = 0.42 * (1.0 - (x.abs() / 10.0).powf(0.8));
        if y.abs() > half.max(0.06) { CLEAR } else { CHAKRA.glow(if y.abs() < 0.14 { 1.0 } else { 0.72 }) }
    });
    for i in 0..11 {
        let f = i as f32;
        let x = rest(life() * 0.31 + f * 0.37, 1.0);
        let turn = life() * 92.0 + f * 137.0;
        let far = 8.6 + (i % 4) as f32 * 1.1;
        let at = [0.0, 37.5, 0.0];
        let b = m.bone(&format!("lexHoja{i}"), "lexCara", at);
        b.moves(cos(&turn) * far, &x * -19.0 + sin(life() * 130.0 + f * 60.0) * 0.8, sin(&turn) * far);
        b.rotates(life() * (150.0 + f * 9.0), life() * 88.0 + f * 40.0, f * 50.0);
        b.scales(grown(own(2) * min(sin(&x * 180.0) * 3.0, 1.0)));
        sheet(b, at, [0.0; 3], [1.05, 1.05], 0.06, move |[x, y], _| maple(x, y, 0.42 + (i % 3) as f32 * 0.15));
    }
    m
}

// --- las mil caras ---

/// Una de las caras de la ópera: colores y lo que lleva en la frente.
#[derive(Clone, Copy)]
struct Role {
    skin: u32,
    shade: u32,
    brow: u32,
    wing: u32,
    line: u32,
    lip: u32,
    mark: u32,
    sign: u8,
}
/// El general leal, el intrigante, el juez de la luna y el demonio de oro.
const ROLES: [Role; 4] = [
    Role { skin: 0xCB241C, shade: 0x8C1412, brow: 0x100D12, wing: 0x100D12, line: 0xF8ECD2, lip: 0x100D12, mark: 0xF6C846, sign: 0 },
    Role { skin: 0xF3ECDE, shade: 0xC2B7A2, brow: 0x17141C, wing: 0x3A3850, line: 0x1E1B24, lip: 0xB8222C, mark: 0xD62C2C, sign: 1 },
    Role { skin: 0x1A1922, shade: 0x08080C, brow: 0xF6F2E8, wing: 0xE8E2D4, line: 0xC9A23C, lip: 0xCB262C, mark: 0xFAF6EA, sign: 2 },
    Role { skin: 0xE4AC30, shade: 0xA26A12, brow: 0x0F6E4E, wing: 0x0A4236, line: 0xB81E20, lip: 0xB81E20, mark: 0xD62C2C, sign: 3 },
];
/// Un punto de la cara pintada, de frente.
fn painted(r: Role, x: f32, y: f32) -> Rgba {
    let a = x.abs();
    let p = [a, y];
    // Los ojos, rasgados.
    let (dx, dy) = ((a - 2.15) / 1.4, y - 28.15 - (a - 2.15) * 0.36);
    let lid = 0.6 * (1.0 - dx * dx);
    if dy.abs() < lid {
        return if (a - 2.05).hypot(dy) < 0.4 { rgb(0x0A0806) } else { rgb(0xFCF8EE) };
    }
    if dy.abs() < lid + 0.2 && dx.abs() < 1.15 {
        return rgb(0x0C0A0C);
    }
    // Lo de la frente.
    let sign = match r.sign {
        0 => {
            let (d, t) = near(&[[0.0, 29.6], [0.0, 32.4]], p);
            d < 0.62 * (1.0 - t) * (0.35 + t * 1.8) + 0.1
        }
        1 => a.hypot(y - 31.0) < 0.52,
        2 => a.hypot(y - 31.1) < 0.95 && (x - 0.42).hypot(y - 31.35) > 0.8,
        _ => a < 0.46 * (1.0 - ((y - 31.0) / 1.0).powi(2)),
    };
    if sign {
        return if r.sign == 3 && a.hypot(y - 31.0) < 0.24 { rgb(0xFFF2C0) } else { rgb(r.mark) };
    }
    let (brow, t) = near(&[[0.7, 29.35], [1.9, 30.15], [3.4, 30.7], [4.4, 32.2]], p);
    if brow < 0.22 + t * 0.34 {
        return rgb(r.brow);
    }
    // El ala que sale del ojo hacia la sien, perfilada.
    let (wing, t) = near(&[[0.95, 27.6], [2.3, 28.2], [3.8, 29.2], [4.8, 30.8]], p);
    let half = 0.92 - t * 0.42;
    if wing < half {
        return rgb(r.wing);
    }
    if wing < half + 0.19 {
        return rgb(r.line);
    }
    // Nariz, boca, bigotes y la espiral de cada mejilla.
    let mouth = 0.44 * (1.0 - (x / 1.65).powi(2));
    if (y - 24.95 + a * 0.06).abs() < mouth {
        return rgb(r.lip);
    }
    let nose = (a < 0.34 && (26.3..29.0).contains(&y)) || (a - 0.72).hypot(y - 25.95) < 0.34;
    let curl = {
        let (cx, cy) = (a - 3.25, y - 26.15);
        let (d, turn) = (cx.hypot(cy), (cy.atan2(cx) / TAU).rem_euclid(1.0));
        (d - 0.42 - turn * 0.6).abs() < 0.13 && d < 1.1
    };
    if nose || curl || near(&[[1.1, 25.35], [2.3, 24.6], [3.2, 24.7]], p).0 < 0.13 {
        return rgb(r.line);
    }
    mix(rgb(r.skin), rgb(r.shade), ((a - 3.1).max(0.0) * 0.32 + (25.6 - y).max(0.0) * 0.16 + (chance((x * 6.0).floor() as i32, (y * 6.0).floor() as i32, 3) - 0.5) * 0.08).clamp(0.0, 1.0))
}

/// Lo que falta para salirse de la careta, que asoma por las sienes.
fn margin(p: P2) -> f32 {
    let wide = 6.7 - ((26.8 - p[1]).max(0.0) / 3.4).powi(2) * 2.5 - ((p[1] - 30.6).max(0.0) / 2.0).powi(2) * 0.9;
    (wide - p[0].abs()).min(p[1] - 23.46)
}
/// Una de las caras, con su filo de oro.
fn faced(r: Role, p: P2) -> Rgba {
    if margin(p) < 0.25 { OLDGOLD.at(0.74) } else { painted(r, p[0], p[1]) }
}
/// El relieve, el mismo para todas: cejas, nariz, pómulos y labios.
fn acted(p: P2) -> f32 {
    let (a, y, edge) = (p[0].abs(), p[1], margin(p));
    if edge < 0.0 || y > SPAN[1] {
        return 0.0;
    }
    // Por arriba se mete debajo de la corona.
    if y > 31.5 {
        return 0.25;
    }
    let (dx, dy) = ((a - 2.15) / 1.4, y - 28.15 - (a - 2.15) * 0.36);
    if dy.abs() < 0.6 * (1.0 - dx * dx) {
        return 0.25;
    }
    let (brow, t) = near(&[[0.7, 29.35], [1.9, 30.15], [3.4, 30.7], [4.4, 32.2]], [a, y]);
    let nose = 1.0 - (y - 25.6) * 0.2;
    if brow < 0.24 + t * 0.34 {
        0.75
    } else if (25.6..29.0).contains(&y) && a < nose {
        if a < nose * 0.5 { 1.25 } else { 1.0 }
    } else if (y - 24.95 + a * 0.06).abs() < 0.44 * (1.0 - (a / 1.65).powi(2)) {
        if (y - 24.95).abs() < 0.12 { 0.5 } else { 0.85 }
    } else if (a - 3.3).hypot(y - 26.3) < 1.15 || a < 1.0 && y < 24.4 || edge < 0.3 {
        0.75
    } else {
        0.5
    }
}
/// Ópera china: la cara pintada, pegada a la tuya. Se abre como una persiana y debajo hay
/// otra distinta, hasta cuatro; encima, la corona de esmalte, las borlas que tiemblan y dos
/// plumas de faisán larguísimas.
pub fn opera() -> Model {
    let mut m = base("head-opera", 6.6);
    let c = C.turn();
    // 0: con ganas; 1: qué cara toca; 2: la persiana; 3: el confeti.
    let (first, step_) = (0.16f32, 0.18f32);
    m.before.push(C.set(0, arc(&c, 0.04, 0.12, 0.84, 0.96) * C.now()));
    m.before.push(C.set(1, floor(clamp((&c - first) * (1.0 / step_) + 1.0, 0.0, 4.0))));
    m.before.push(C.set(2, (0..4).fold(M::N(0.0), |sum, i| { let t = first + i as f32 * step_; sum + arc(&c, t - 0.026, t - 0.004, t + 0.004, t + 0.03) }) * C.now()));
    m.before.push(C.set(3, rest(clamp((&c - first) * (1.0 / step_), 0.0, 3.999), 1.0) * C.now()));
    let quill = Hang { links: 6, rest: 0.0, run: 20.0, fall: -1.2, swim: 6.0, low: 6.0, force: 60.0, brake: 4.6, quick: 13.0, wave: 1.0, aside: 1.1 };
    m.before.extend(C.hang(quill, [own(0) * sin(life() * 260.0) * 9.0, own(0) * sin(life() * 190.0) * 7.0]));
    snug(&mut m);
    // Las caras: solo se ve la que toca, y el cambio llega con la persiana subida.
    let hub = [0.0, 32.3, 0.0];
    let b = m.bone("lexPersiana", "lexFunda", hub);
    b.motion.scale = [String::new(), grown(1.0 - own(2)).to_string(), String::new()];
    for (i, role) in ROLES.into_iter().enumerate() {
        let b = m.bone(&format!("lexFaz{i}"), "lexPersiana", hub);
        b.scales(shown(if i == 0 { M::E(format!("({} < 0.5 || {} > 3.5)", own(1), own(1)), 2) } else { equal(own(1), i as f32) }));
        relief(b, acted, move |p| faced(role, p));
    }
    // La corona: una cinta de oro con piedras y, encima, nubes de esmalte azul.
    let b = of(&mut m, "lexFunda");
    b.cube([-4.78, 31.6, -4.78], [9.56, 1.3, 9.56], &brush(|s| {
        let u = if matches!(s.face, Face::East | Face::West) { s.at[2] } else { s.at[0] };
        let (x, y) = ((u * 0.66 + 0.5).rem_euclid(1.0) - 0.5, (s.at[1] - 32.25) / 1.5);
        if !s.face.side() { OLDGOLD.at(0.4) } else if x.hypot(y) < 0.2 { if (u * 0.66 + 0.5).floor() as i32 % 2 == 0 { lit(0xFF4A3A) } else { lit(0x3CC8FF) } } else if x.hypot(y) < 0.32 { OLDGOLD.at(0.2) } else { OLDGOLD.at(0.6 + y * 0.4) }
    }));
    cutout(b, [0.0, 32.6, -4.9], [-8.0, 0.0, 0.0], [[-4.7, 0.0], [4.7, 4.2]], 0.0, 0.34, PX, |[x, y], _| {
        let a = x.abs() / 0.87;
        let y = y / 0.87;
        // Lo que falta hasta el borde de la nube en la que cae, y su centro.
        let (d, r) = [[0.0f32, 2.75, 2.0], [2.35, 1.75, 1.6], [4.15, 0.8, 1.2]].iter().map(|[cx, cy, r]| (r - (a - cx).hypot(y - cy), *r)).fold((-9.0f32, 1.0f32), |b, n| if n.0 > b.0 { n } else { b });
        if d < 0.0 {
            CLEAR
        } else if d < 0.22 || (d / r - 0.56).abs() < 0.08 {
            OLDGOLD.at(0.78)
        } else if d / r > 0.72 {
            lit(if a < 1.0 { 0xFF3E30 } else { 0xFFD25A })
        } else {
            CHAKRA.at(0.16 + y * 0.08)
        }
    });
    // Las borlas, cada una en su muelle.
    for i in 0..7 {
        let f = i as f32 - 3.0;
        let (s, q) = (f * 19.0).to_radians().sin_cos();
        let (from, to) = ([s * 4.4, 33.0 + q * 2.1, -4.7], [s * 6.2, 33.5 + q * 3.5, -4.9]);
        let b = m.bone(&format!("lexBorla{i}"), "lexFunda", from);
        b.rotates(sin(life() * 170.0 + f * 70.0) * 3.5 + thump(0) * 14.0 - pace() * 5.0, "", sin(life() * 210.0 + f * 95.0) * 4.0 + own(0) * buzz(720.0, f * 60.0) * 9.0 - trail(1) * 0.5);
        beam(b, from, to, BACK, [0.16, 0.16], 0.0, &plain(OLDGOLD.at(0.6)));
        let r = if i % 2 == 0 { FESTIVE } else { WHITEHAIR };
        ball(b, to, 0.66, move |[x, y, z], _| r.at(0.6 + y * 0.2 - x * 0.1 + (chance((x * 6.0) as i32, ((y + z) * 6.0) as i32, 5) - 0.5) * 0.24));
    }
    // Las plumas de faisán: a bandas, y se doblan solas hacia atrás.
    for (k, side) in SIDES {
        let mut parent = "lexFunda".to_string();
        for i in 0..6 {
            let p = [k * 2.4, 32.8 + i as f32 * 2.4, -2.0];
            let me = format!("lexPluma{side}{i}");
            let [x, z] = C.link(i);
            let b = m.bone(&me, &parent, p).turn(if i == 0 { [-30.0, 0.0, k * 20.0] } else { [-17.0, 0.0, k * 3.0] });
            b.rotates(-x, "", z * -0.7);
            let from = i as f32 * 2.4;
            for (turn, wide) in [(0.0f32, 0.72f32), (90.0, 0.46)] {
                sheet(b, plus(p, [0.0, 1.2, 0.0]), [0.0, turn, 0.0], [wide, 1.25], 0.06, move |[x, y], _| {
                    let d = from + 1.2 + y;
                    let (t, a) = (d / 14.4, x.abs() / wide);
                    let band = (d * 0.84 + a * 0.3).rem_euclid(1.0);
                    let barb = chance((d * 8.0) as i32, (x > 0.0) as i32, 9);
                    if a > (1.0 - t * 0.72) * (0.66 + barb * 0.34) || t > 0.985 {
                        CLEAR
                    } else if a < 0.14 {
                        CREAM.at(0.8)
                    } else if band < 0.24 {
                        rgb(0x1E120A)
                    } else if band < 0.36 {
                        CREAM.at(0.66)
                    } else {
                        ORANGE.at(0.28 + band * 0.36)
                    }
                });
            }
            parent = me;
        }
    }
    burst(&mut m, "lexConfeti", "lexFunda", [0.0, 28.0, -3.0], 14, 11.0, 0.5, [lit(0xFFD24A), lit(0xFF3E30)], own(3));
    m
}
