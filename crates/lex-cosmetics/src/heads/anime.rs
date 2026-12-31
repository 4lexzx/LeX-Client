//! Cabezas de anime: los ojos de tres comas, el rastreador de poder, la motosierra, el
//! jabalí y el lobo negro.

use std::f32::consts::TAU;

use super::fit::*;
use super::*;
use crate::craft::{P2, inside, near};

const IRIS: Ramp = Ramp([0x2A0004, 0x6E040C, 0xB80A14, 0xE8141E, 0xFF5048, 0xFFC0B0]);
const PLASTIC: Ramp = Ramp([0x4E5058, 0x85888F, 0xB4B7BC, 0xD6D8DA, 0xECEDEC, 0xFFFFFF]);
const LENS: Ramp = Ramp([0x06300C, 0x0C6A1C, 0x1CA834, 0x46DE58, 0xA8FF9A, 0xF2FFE8]);
const MOTOR: Ramp = Ramp([0x4A1604, 0x8E300A, 0xCC4E10, 0xF0701E, 0xFF9A4A, 0xFFD0A0]);
const TOOL: Ramp = Ramp([0x101216, 0x20242A, 0x363B44, 0x565D69, 0x8890A0, 0xCDD4E0]);
const BRISTLE: Ramp = Ramp([0x3E3830, 0x625A4E, 0x8A8072, 0xAFA595, 0xCFC6B6, 0xEEE8DC]);
const SNOUT: Ramp = Ramp([0x5A2A30, 0x96505A, 0xC87E86, 0xE8A6A8, 0xF8CCC8, 0xFFEAE4]);
const BLACKIRON: Ramp = Ramp([0x050507, 0x0D0E12, 0x191B22, 0x2A2E38, 0x474E5E, 0x8A94A8]);

// --- los ojos de tres comas ---

/// Una coma en el aro de radio `r`: la cabeza y la cola que se afila.
fn comma([x, y]: P2, r: f32, size: f32) -> bool {
    (0..3).any(|i| {
        let a0 = i as f32 / 3.0 * TAU;
        let (s, c) = a0.sin_cos();
        if (x - c * r).hypot(y - s * r) < size {
            return true;
        }
        let turn = (y.atan2(x) - a0).rem_euclid(TAU);
        turn < 1.0 && (x.hypot(y) - r - size * 0.45 * turn).abs() < size * 0.72 * (1.0 - turn)
    })
}
/// Ojos de tres comas: rojos, con las comas girando despacio. A ratos giran de golpe y se
/// juntan en un molinete negro.
pub fn commas() -> Model {
    let mut m = base("head-commas", 5.4);
    let c = C.turn();
    // 0: el giro; 1: el molinete; 2: el fulgor.
    m.before.push(C.set(0, rest(keys(&c, &[(0.06, 0.0), (0.26, 3.0), (0.78, 3.0), (0.94, 6.0)]) + 0.0015, 1.0) * C.now()));
    m.before.push(C.set(1, arc(&c, 0.24, 0.3, 0.76, 0.82) * C.now()));
    m.before.push(C.set(2, arc(&c, 0.22, 0.3, 0.7, 0.9) * C.now()));
    snug(&mut m);
    for (k, side) in SIDES {
        let at = [k * 2.05, 27.6, -H];
        let me = format!("lexOjo{side}");
        let b = m.bone(&me, "lexFunda", at);
        b.moves("", sight(), "");
        b.motion.scale = [String::new(), (1.0 - clamp(sin(life() * 47.0) * 30.0 - 29.0, 0.0, 1.0) * 0.94).to_string(), String::new()];
        decal(b, [at[0], at[1]], [1.5, 1.0], 0.02, move |[x, y], _| {
            let y = y - x * k * 0.14;
            let high = 0.72 * (1.0 - (x / 1.42).powi(2));
            if y > high + 0.16 || y < -high * 0.86 - 0.08 || x.abs() > 1.46 { CLEAR } else if y > high || y < -high * 0.86 { rgb(0x0A0608) } else { rgb(if y > high - 0.2 { 0xB9B4BC } else { 0xF4F0F2 }) }
        });
        // El iris, encendido.
        for (n, (tag, on)) in [("Comas", 1.0 - own(1)), ("Molino", own(1))].into_iter().enumerate() {
            let b = m.bone(&format!("lex{tag}{side}"), &me, at);
            b.rotates("", "", life() * (k * -26.0) - own(0) * (k * 360.0)).scales(grown(on));
            decal(b, [at[0], at[1]], [0.66, 0.66], 0.05 + n as f32 * 0.02, move |[x, y], _| {
                let r = x.hypot(y);
                if r > 0.64 {
                    return CLEAR;
                }
                if r > 0.54 {
                    return rgb(0x120103);
                }
                let black = if n == 0 { r < 0.12 || comma([x, y], 0.33, 0.1) } else {
                    // Tres aspas que se curvan desde el centro.
                    let turn = (y.atan2(x) / TAU * 3.0 - r * 0.62).rem_euclid(1.0);
                    r < 0.17 || turn.min(1.0 - turn) < 0.2 * (1.0 - r / 0.6) + 0.06
                };
                if black { rgb(0x120103) } else { IRIS.glow(0.72 + (0.4 - r) * 0.5) }
            });
        }
        glint(&mut m, &format!("lexBrillo{side}"), &me, [at[0], at[1], -5.0], 4.2, 0xFF3A3A, arc(&c, 0.24, 0.3, 0.34, 0.5) * C.now());
        // El fulgor que se escapa hacia la sien.
        let b = m.bone(&format!("lexFulgor{side}"), &me, [k * 2.9, 27.8, -H]);
        b.scales(grown(own(2) * (0.9 + buzz(520.0, k * 40.0) * 0.1)));
        decal(b, [k * 3.7, 28.1], [0.95, 0.9], 0.03, move |[x, y], time| {
            let d = (x * k + 0.95) / 1.9;
            let wave = (d * 7.0 - time * TAU).sin() * 0.12;
            if (y - d * 0.5 - wave + 0.2).abs() < 0.32 * (1.0 - d) + 0.03 { IRIS.glow(0.95 - d * 0.6) } else { CLEAR }
        });
    }
    m
}

// --- el rastreador ---

/// Cifras de tres por cinco.
fn digit(n: i32, x: i32, y: i32) -> bool {
    const ART: [u16; 10] = [0b111_101_101_101_111, 0b010_110_010_010_111, 0b111_001_111_100_111, 0b111_001_111_001_111, 0b101_101_111_001_001, 0b111_100_111_001_111, 0b111_100_111_101_111, 0b111_001_010_010_010, 0b111_101_111_101_111, 0b111_101_111_001_111];
    (0..3).contains(&x) && (0..5).contains(&y) && ART[n.rem_euclid(10) as usize] >> (14 - y * 3 - x) & 1 == 1
}
/// Rastreador de poder: el aparato blanco de la oreja y el cristal verde delante del ojo,
/// con sus lecturas. A ratos localiza a alguien, las cifras se disparan y echa chispas.
pub fn scouter() -> Model {
    let mut m = base("head-scouter", 5.0);
    let c = C.turn();
    // 0: buscando; 1: se pasa de la raya.
    m.before.push(C.set(0, arc(&c, 0.05, 0.14, 0.84, 0.95) * C.now()));
    m.before.push(C.set(1, arc(&c, 0.5, 0.56, 0.8, 0.9) * C.now()));
    snug(&mut m);
    let me = "lexAparato";
    let b = m.bone(me, "lexFunda", [H, 28.0, 0.0]);
    b.moves("", sight(), "").rotates("", "", own(1) * buzz(2100.0, 0.0) * 1.2);
    // La goma que apoya en la cabeza y la carcasa redondeada.
    let white = |p: P2| PLASTIC.at(0.72 + (p[1] - 28.0) * 0.06);
    let pad = [[7.1, 26.2], [7.9, 25.2], [10.0, 25.0], [11.3, 26.0], [11.6, 28.2], [11.2, 30.4], [9.9, 31.3], [8.0, 31.0], [7.1, 29.8]];
    carved(b, &pad, &inset(&pad, 0.1), [0.0, 0.32], |_| INK.at(0.42));
    let case = inset(&pad, 0.32);
    carved(b, &case, &inset(&case, 0.42), [0.32, 1.12], move |p| {
        // La rejilla, de arriba abajo, y el botón rojo.
        let slot = (p[0] - 10.1).abs() < 0.38 && (26.3..30.2).contains(&p[1]);
        if slot { if (p[1] * 2.4).rem_euclid(1.0) < 0.5 { INK.at(0.3) } else { STEEL.at(0.5) } } else if (p[0] - 8.6).abs() < 0.32 && (p[1] - 27.0).abs() < 0.32 { rgb(0xD8261E) } else { white(p) }
    });
    // El brazo, de la oreja al cristal, doblando la esquina.
    let arm = [[4.75, 27.0], [7.6, 26.8], [7.6, 28.9], [4.75, 28.7]];
    carved(b, &arm, &inset(&arm, 0.14), [0.0, 0.62], move |p| if (p[0] - 6.5).abs() < 0.34 && (p[1] - 27.8).abs() < 0.4 { rgb(0xD8261E) } else { white(p) });
    slab(b, [[4.0, 28.75, -5.42], [4.0, 26.95, -5.42], [5.19, 26.95, -4.4], [5.19, 28.75, -4.4]], [1.0, 0.0, -1.0], move |p| white([0.0, p[1]]));
    slab(b, [[4.0, 28.75, -5.42], [4.0, 28.75, -4.7], [5.19, 28.75, -4.4], [5.19, 28.75, -4.4]], UP, |_| PLASTIC.at(0.95));
    // El cristal: verde, a rayas para que se vea la cara, con su borde entero.
    const PANE: [P2; 7] = [[0.35, 26.75], [0.9, 26.1], [3.9, 26.1], [4.25, 26.6], [4.25, 29.2], [0.75, 29.4], [0.35, 28.9]];
    let glass = move |s: &crate::model::Spot, dead: bool| {
        let p = [s.at[0], s.at[1]];
        let Some((d, _)) = depth(&PANE, p, false) else { return CLEAR };
        let (x, y) = ((p[0] * PX).floor() as i32, (p[1] * PX).floor() as i32);
        let r = if dead { IRIS } else { LENS };
        if d < 0.15 {
            return r.glow(0.72);
        }
        // La mira redonda, el triángulo que señala y las cifras.
        let (cx, cy) = (p[0] - 1.75, p[1] - 28.0);
        let (far, step) = (cx.hypot(cy), (s.time * 8.0).floor() as i32);
        let mark = (far - 0.72).abs() < 0.075 || (far - 0.4).abs() < 0.06 || cx.abs() < 0.07 && cy.abs() < 0.24 || (p[0] - 3.45).abs() < (28.75 - p[1]) * 0.6 && (28.25..28.75).contains(&p[1]);
        let n = [chance(1, step, 3), chance(2, step, 3), chance(3, step, 3)].map(|v| (v * 10.0) as i32);
        let word = (0..3).any(|i| digit(if dead { 9 } else { n[i as usize] }, x - 9 - i * 5, 215 - y));
        if mark || word { r.glow(0.98) } else if y % 2 == 0 { r.glow(0.34) } else { CLEAR }
    };
    b.cube([0.3, 26.0, -5.44], [4.0, 3.45, 0.05], &brush(move |s| glass(s, false))).only(&[Face::North, Face::South]);
    let b = m.bone("lexRojo", me, [2.3, 27.7, -5.5]);
    b.scales(shown(both(below(0.3, own(1)), below(rest(life() * 3.6, 1.0), 0.6))));
    b.cube([0.3, 26.0, -5.5], [4.0, 3.45, 0.05], &brush(move |s| glass(s, true))).only(&[Face::North, Face::South]);
    glint(&mut m, "lexBrillo", me, [3.9, 28.9, -5.8], 3.0, 0xB8FFB0, arc(&c, 0.08, 0.14, 0.16, 0.3) * C.now());
    burst(&mut m, "lexChispa", me, [5.4, 28.2, -1.0], 10, 5.0, 0.34, [lit(0xFFE070), lit(0xFFFFFF)], clamp((&c - 0.6) * 4.0, 0.0, 1.0) * C.now());
    m
}

// --- la motosierra ---

/// Los dientes de la boca: triángulos que encajan, de oreja a oreja.
fn maw(p: P2) -> P2 {
    let a = p[0].abs();
    [p[1] - 25.35 - (a / 7.2).powi(2) * 1.5, 1.35 * (1.0 - (a / 7.4).powi(3))]
}
const THROAT: Rgba = [0x16, 0x04, 0x06, 255];
fn jaws(p: P2) -> Rgba {
    let [off, half] = maw(p);
    if half <= 0.0 || off.abs() > half + 0.22 {
        return CLEAR;
    }
    if off.abs() > half {
        return TOOL.at(0.78);
    }
    let v = off / half;
    let t = (p[0] / 1.16).rem_euclid(1.0);
    let (up, down) = (1.0 - (t - 0.5).abs() * 2.0, (t - 0.5).abs() * 2.0);
    // Los de arriba bajan y los de abajo suben entre ellos.
    if v > 1.0 - up * 1.12 { TOOL.at(0.98 - (t - 0.5).max(0.0) * 0.8) } else if v < -1.0 + down * 1.12 { TOOL.at(0.86 - (0.5 - (t - 0.5).abs()) * 0.4) } else { THROAT }
}
const PANELS: [&[P2]; 4] = [&[[2.6, 32.6], [2.9, 29.2]], &[[2.6, 32.57], [2.6, 41.8]], &[[8.8, 28.6], [8.8, 32.6]], &[[13.7, 27.6], [13.7, 32.6]]];
const BOLTS: [P2; 3] = [[5.6, 27.9], [10.6, 27.6], [10.6, 24.6]];
/// Donde acaba la carcasa naranja y empieza el metal.
fn hem(x: f32) -> f32 {
    if x < 4.57 { 28.7 + x * 0.12 } else { 29.25 - (x - 4.57) * 0.09 }
}
fn vented([x, y]: P2) -> bool {
    (5.4..8.2).contains(&x) && (29.9..31.6).contains(&y) || x > 15.4 && (28.8..31.4).contains(&y)
}
/// Lo que sobresale: el labio de acero, los dientes, la carcasa y los tornillos.
fn revved(p: P2) -> f32 {
    let q = [p[0].abs(), p[1]];
    let [x, y] = q;
    if y < SPAN[0] {
        return 0.0;
    }
    let [off, half] = maw(p);
    if half > 0.0 && off.abs() < half + 0.32 {
        return if off.abs() > half { 1.0 } else if jaws(p) == THROAT { 0.0 } else { 0.75 };
    }
    if y > hem(x) {
        if PANELS.iter().any(|l| near(l, q).0 < 0.13) || y - hem(x) < 0.12 {
            0.25
        } else if vented(q) {
            if (y * 2.2 + x * 0.6).rem_euclid(1.0) < 0.5 { 0.25 } else { 0.5 }
        } else if x < 4.4 && y < 30.0 {
            0.75
        } else {
            0.5
        }
    } else if BOLTS.iter().any(|c| (x - c[0]).hypot(y - c[1]) < 0.38) {
        0.5
    } else {
        0.25
    }
}
fn engine(p: P2) -> Rgba {
    let q = [p[0].abs(), p[1]];
    let [x, y] = q;
    if y < SPAN[0] {
        return TOOL.at(0.12);
    }
    let bite = jaws(p);
    if bite != CLEAR {
        return bite;
    }
    // La carcasa naranja por arriba, y debajo el metal oscuro.
    let line = hem(x);
    if PANELS.iter().any(|l| near(l, q).0 < 0.07) || (y - line).abs() < 0.1 {
        return TOOL.at(0.02);
    }
    if y > line {
        // Las rejillas del motor, a los lados y atrás.
        if vented(q) {
            return if (y * 2.2 + x * 0.6).rem_euclid(1.0) < 0.5 { TOOL.at(0.0) } else { MOTOR.at(0.3) };
        }
        return MOTOR.at(0.52 + (y - 30.0).min(2.6) * 0.06 + ((x * 0.7 + y).sin() * 0.5 + 0.5).powi(6) * 0.2);
    }
    // Tornillos.
    if BOLTS.iter().any(|c| (x - c[0]).hypot(y - c[1]) < 0.36) {
        return TOOL.at(0.86);
    }
    TOOL.at(0.4 + (y - 27.0) * 0.05 + (cloud(p[0], y, 9) - 0.5) * 0.14)
}
/// Cabeza de motosierra: el motor naranja, la boca de dientes de acero y la espada que sale
/// de la frente. A ratos acelera, tiembla y suelta chispas.
pub fn chainsaw() -> Model {
    let mut m = base("head-chainsaw", 5.0);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.06, 0.2, 0.8, 0.94) * C.now()));
    of(&mut m, "lexCabeza").rotates(own(0) * buzz(2900.0, 0.0) * 0.7, "", own(0) * buzz(2500.0, 60.0) * 0.7);
    let b = snug_at(&mut m, 1.02);
    shell(b, |p, _| engine(p));
    relief(b, revved, engine);
    // El asa: un tubo negro de la frente a la nuca.
    let line: Vec<(V3, f32)> = curve(&[[0.0, 32.3, -1.9], [0.0, 34.4, -1.5], [0.0, 35.2, 0.8], [0.0, 34.6, 3.2], [0.0, 32.0, 4.4]], 9).into_iter().map(|p| (p, 0.42)).collect();
    tube(b, &line, [1.0, 0.0, 0.0], 6, |t, d, _, _| INK.at(0.44 + (t * TAU - 1.4).cos() * 0.2 + if (d * 2.2).rem_euclid(1.0) < 0.2 { -0.2 } else { 0.0 }));
    // La espada: una placa fina con la cadena alrededor.
    let root = [0.0, 30.5, -4.3];
    let b = m.bone("lexEspada", "lexFunda", root).turn([-24.0, 0.0, 0.0]);
    b.rotates(own(0) * buzz(3100.0, 30.0) * 1.0 - min(pace(), 1.2) * 1.5, own(0) * buzz(2700.0, 0.0) * 0.8, "");
    carved(of(&mut m, "lexFunda"), &[[-1.0, 29.3], [1.0, 29.3], [1.35, 30.4], [0.9, 31.9], [-0.9, 31.9], [-1.35, 30.4]], &[[-0.6, 29.7], [0.6, 29.7], [0.85, 30.5], [0.6, 31.5], [-0.6, 31.5], [-0.85, 30.5]], [0.4, 1.15], |p| TOOL.at(0.5 + (p[1] - 30.5) * 0.1));
    let b = of(&mut m, "lexEspada");
    const LONG: f32 = 9.4;
    // Lo que queda hasta el borde de la espada; `d`, a lo largo; `v`, a lo ancho.
    let bar = |d: f32, v: f32| -> f32 { if d < LONG - 1.25 { 1.25 - v.abs() } else { 1.25 - (d - LONG + 1.25).hypot(v) } };
    cutout(b, root, [0.0, 90.0, 0.0], [[-0.2, -2.0], [LONG + 0.8, 2.0]], 0.0, 0.34, 6.0, move |[x, y], time| {
        // Girada para mirar de lado, la `x` del dibujo corre hacia delante.
        let e = bar(x, y);
        // La cadena corre: por arriba hacia la punta y por abajo de vuelta.
        let run = if x > LONG - 1.25 { LONG - 1.25 + y.atan2(x - LONG + 1.25).mul_add(-1.25, 1.96) } else if y > 0.0 { x } else { 2.0 * LONG + 1.4 - x };
        let tooth = (run / 1.15 - time * 2.0).rem_euclid(1.0);
        if e < -0.62 * (1.0 - tooth) || e < 0.0 && tooth > 0.72 {
            CLEAR
        } else if e < 0.0 {
            TOOL.at(0.95 - tooth * 0.2)
        } else if e < 0.42 {
            if (0.1..0.5).contains(&tooth) { TOOL.at(0.8) } else { TOOL.at(0.16) }
        } else if e < 0.55 {
            TOOL.at(0.05)
        } else {
            // Un par de ojales en la hoja.
            if (x - 7.4).hypot(y) < 0.3 || (x - 2.0).hypot(y) < 0.26 { rgb(0x0A0A0C) } else { TOOL.at(0.72 + (x * 1.1 + y * 1.6).sin() * 0.08) }
        }
    });
    sparks(&mut m, "lexHumo", "lexFunda", [2.6, 32.8, 3.6], 4, 5.0, 0.7, [rgb(0x565B64), rgb(0x2E3138)], own(0));
    burst(&mut m, "lexChispa", "lexFunda", [0.0, 33.6, -11.5], 12, 6.5, 0.34, [lit(0xFFC24A), lit(0xFFFFFF)], rest(&c * 4.0, 1.0) * own(0));
    m
}

// --- el jabalí ---

const EYE: P2 = [2.45, 28.5];
fn boarish(p: P2) -> Rgba {
    let q = [p[0].abs(), p[1]];
    let [x, y] = q;
    if y < SPAN[0] {
        return CLEAR;
    }
    let r = (x - EYE[0]).hypot(y - EYE[1]);
    if r < 1.22 {
        // Grandes, redondos y azules, con la pupila clavada en ti.
        return if r < 0.42 { rgb(0x0A1420) } else if (x - 2.05).hypot(y - 29.1) < 0.26 { rgb(0xFFFFFF) } else if r < 0.98 { mix(rgb(0x2E86C8), rgb(0x9ADCF4), ((28.9 - y) * 0.7).clamp(0.0, 1.0)) } else { rgb(0x16222E) };
    }
    // La boca, por debajo del hocico, y las rayas de los pelos.
    if near(&[[0.0, 23.9], [1.4, 24.0], [2.9, 24.7]], q).0 < 0.13 {
        return rgb(0x2A1C18);
    }
    let lay = if y > SPAN[1] { [p[0] * 2.4, y * 0.7] } else { [p[0] * 2.4 + (y * 0.8).sin() * 0.6, y * 0.7 + x * 0.25] };
    let hair = (chance(lay[0].floor() as i32, (lay[1] + chance(lay[0].floor() as i32, 1, 5)).floor() as i32, 7) - 0.5) * 0.3;
    let ring = if r < 1.6 { -0.22 } else { 0.0 };
    // La cresta, más oscura, por el medio de la cabeza hasta la nuca.
    let mane = if x < 1.3 && y > 30.6 || x > 17.0 { -0.3 } else { 0.0 };
    BRISTLE.at(0.62 + hair + ring + mane + (y - 28.0).min(4.6) * 0.02)
}
/// El hocico: el morro de pelo y, encima, la nariz rosa con sus dos agujeros.
const MUZZLE: &[P2] = &[[0.0, 28.4], [0.8, 28.1], [2.0, 26.9], [2.4, 25.4], [1.7, 24.3], [0.0, 24.1]];
const NOZZLE: &[P2] = &[[0.0, 27.05], [0.95, 26.95], [1.6, 26.2], [1.6, 25.3], [1.0, 24.7], [0.0, 24.6]];
/// La ceja, caída hacia el morro: está furioso.
const SCOWL: &[P2] = &[[0.5, 29.0], [1.3, 29.2], [2.6, 29.9], [4.1, 30.3], [4.3, 31.0], [2.6, 30.8], [1.1, 30.2], [0.4, 29.7]];
fn nostril([x, y]: P2) -> bool {
    ((x.abs() - 0.76) / 0.38).hypot((y - 25.8) / 0.52) < 1.0
}
fn snouty(p: P2) -> Rgba {
    let q = [p[0].abs(), p[1]];
    if inside(NOZZLE, q) {
        return if nostril(p) { rgb(0x3A1418) } else { SNOUT.at(0.62 + (p[1] - 25.7) * 0.12) };
    }
    let tuft = (chance((p[0] * 3.0).floor() as i32, (p[1] * 1.6).floor() as i32, 3) - 0.5) * 0.26;
    if inside(MUZZLE, q) { BRISTLE.at(0.72 + tuft) } else if inside(SCOWL, q) { BRISTLE.at(0.3 + tuft) } else { boarish(p) }
}
/// Lo que sobresale: mechones a distintas alturas, el ceño, los ojos y el hocico.
fn shaggy(p: P2) -> f32 {
    let q = [p[0].abs(), p[1]];
    let [x, y] = q;
    if y < SPAN[0] {
        return 0.0;
    }
    if inside(NOZZLE, q) {
        return if nostril(p) { 1.75 } else { 2.25 };
    }
    if let Some((d, _)) = depth(MUZZLE, q, true) {
        return (0.75 + d * 1.5).min(1.5);
    }
    let tuft = chance((p[0] * 2.0).floor() as i32, (y * 0.9 + chance((p[0] * 2.0).floor() as i32, 1, 5) * 2.0).floor() as i32, 7);
    if inside(SCOWL, q) {
        return if tuft > 0.5 { 1.25 } else { 1.0 };
    }
    let r = (x - EYE[0]).hypot(y - EYE[1]);
    if r < 1.3 {
        return if r < 0.98 { 0.25 } else { 0.5 };
    }
    0.25 + if tuft > 0.55 { 0.25 } else { 0.0 } + if x < 1.3 && y > 30.6 || x > 17.0 { 0.25 } else { 0.0 }
}
/// Cabeza de jabalí: pelo gris de punta, ojos azules muy abiertos, hocico rosa y colmillos.
/// A ratos resopla y echa vapor por la nariz.
pub fn boar() -> Model {
    let mut m = base("head-boar", 4.8);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.06, 0.16, 0.8, 0.94) * C.now()));
    m.before.push(C.set(1, clamp(sin(life() * 61.0) * 14.0 - 13.0, 0.0, 1.0) * abs(buzz(1500.0, 0.0)) + arc(&c, 0.02, 0.05, 0.06, 0.1)));
    // La máscara no se mueve aparte de la cabeza: asomaría la cara. Bufa con las orejas, el
    // vapor y las cerdas.
    let b = snug_at(&mut m, 1.01);
    shell(b, |p, _| boarish(p));
    relief(b, shaggy, snouty);
    for (k, side) in SIDES {
        let b = of(&mut m, "lexFunda");
        let tusk: Vec<(V3, f32)> = curve(&[[k * 1.9, 24.5, -5.4], [k * 2.7, 24.5, -6.3], [k * 3.1, 25.5, -6.8], [k * 3.0, 26.9, -6.7]], 6).into_iter().enumerate().map(|(i, p)| (p, 0.38 * (1.0 - i as f32 / 6.0).max(0.0).powf(0.6))).collect();
        tube(b, &tusk, UP, 5, |t, d, _, _| BONE.at(0.66 + d * 0.1 + (t * TAU).cos() * 0.12));
        // Las orejas, abiertas hacia los lados y rosas por dentro.
        let at = [k * 3.6, 31.8, -0.8];
        let b = m.bone(&format!("lexOreja{side}"), "lexFunda", at);
        b.rotates(own(1) * 12.0 - min(pace(), 1.2) * 10.0, "", (own(1) * 16.0 + own(0) * buzz(900.0, k * 30.0) * 5.0 - low() * 12.0) * k);
        ear(b, [[k * 1.9, 32.2, -1.7], [k * 4.75, 30.6, -1.5], [k * 3.8, 31.9, 0.7]], [k * 6.3, 35.2, -0.7], |face, up, edge| {
            if face == 0 && edge > 0.13 { SNOUT.at(0.42 + up * 0.3) } else { BRISTLE.at(0.5 + up * 0.2 + if face == 0 { 0.2 } else { 0.0 }) }
        });
        // El vapor de la nariz.
        for i in 0..4 {
            let f = i as f32;
            let x = rest(life() * 1.3 + f / 4.0, 1.0);
            let at = [k * 0.75, 25.7, -6.9];
            let b = m.bone(&format!("lexVapor{side}{i}"), "lexFunda", at);
            b.moves(&x * (k * (2.2 + f * 0.5)), &x * -1.2 + &x * &x * 2.4, &x * -4.6).rotates(&x * 200.0, "", &x * 160.0);
            b.scales(grown(own(0) * (1.0 - &x) * (0.4 + &x * 1.5)));
            b.block(at, [0.9; 3], &plain(if i % 2 == 0 { rgb(0xEEF2F6) } else { rgb(0xC4CCD6) }));
        }
    }
    // La cresta de cerdas, en punta: se le eriza al bufar.
    for i in 0..9 {
        let f = i as f32;
        let (z, y) = if i < 6 { (-3.2 + f * 1.45, 32.3) } else { (4.5, 31.2 - (f - 6.0) * 1.7) };
        let to = if i < 6 { [((f * 2.3).sin()) * 0.7, y + 1.9 - (f - 2.0).abs() * 0.14, z + 1.7] } else { [((f * 2.3).sin()) * 0.7, y + 0.9, z + 1.9] };
        let root = [0.0, y - 0.3, z];
        let b = m.bone(&format!("lexCerda{i}"), "lexFunda", root);
        b.rotates(own(0) * (-16.0 + buzz(1100.0, f * 40.0) * 5.0), "", "").scales(1.0 + own(0) * 0.35);
        tube(b, &[(root, 0.72), (to, 0.0)], BACK, 5, move |t, d, _, _| BRISTLE.at(0.22 + d * 0.12 + (t * TAU).cos() * 0.1));
    }
    m
}

// --- el lobo negro ---

const RAGE: &[P2] = &[[0.75, 27.3], [1.3, 28.05], [3.4, 29.35], [4.1, 29.2], [3.5, 28.0], [2.2, 27.1]];
const SNARL: &[P2] = &[[0.0, 28.7], [0.6, 28.5], [1.3, 27.1], [2.3, 26.0], [2.1, 25.2], [0.0, 25.0]];
const HOUND: &[Shape] = &[
    shape(&[[-0.5, 23.0], [18.6, 23.0], [18.6, 42.0], [-0.5, 42.0]], BLACKIRON, 0.4).swell(0.01, 0.0).rough(0.07).up(0.25),
    // Las placas del cráneo.
    shape(&[[0.0, 32.6], [1.6, 32.6], [1.2, 30.2], [0.55, 28.6], [0.0, 28.4]], BLACKIRON, 0.56).swell(0.3, 0.34).rough(0.05).up(0.75),
    shape(&[[1.8, 32.6], [4.57, 32.6], [7.6, 31.6], [5.4, 30.2], [3.6, 30.2], [1.5, 29.2]], BLACKIRON, 0.5).swell(0.34, 0.36).rough(0.05).up(0.5),
    shape(&[[1.2, 26.8], [3.4, 27.6], [5.0, 28.4], [8.4, 28.6], [8.0, 26.6], [5.6, 25.8], [3.0, 25.7]], BLACKIRON, 0.5).swell(0.34, 0.34).rough(0.05).dome(0.5, 0.75, 0.9),
    shape(&[[8.8, 31.9], [13.4, 31.6], [13.0, 28.0], [9.2, 27.6]], BLACKIRON, 0.46).swell(0.34, 0.3).rough(0.05).up(0.5),
    shape(&[[14.0, 31.6], [18.4, 31.8], [18.4, 25.0], [13.8, 26.0]], BLACKIRON, 0.46).swell(0.34, 0.3).rough(0.05).up(0.5),
    // El morro, afilado.
    shape(SNARL, BLACKIRON, 0.58).swell(0.4, 0.34).rough(0.05).dome(0.75, 1.75, 1.1),
    shape(RAGE, INK, 0.0).rough(0.0).up(0.0),
    shape(&[[1.15, 27.55], [1.5, 27.95], [3.3, 28.95], [3.6, 28.85], [3.2, 28.1], [2.15, 27.4]], EMBER, 0.66).swell(0.2, 0.0).rough(0.0).lit(),
    // Las cejas de hierro, por encima de todo.
    shape(&[[0.45, 28.6], [1.4, 28.75], [3.4, 30.0], [4.57, 30.2], [4.57, 29.4], [3.6, 29.25], [1.5, 28.1], [0.55, 27.95]], BLACKIRON, 0.72).swell(0.3, 0.3).rough(0.04).up(1.0),
];
/// Las fauces: lo que se aparta de la raya de los dientes y lo alto de cada fila.
fn fangs([u, y]: P2) -> P2 {
    let x = u.abs();
    [y - 24.65 - (x / 6.4).powi(2) * 1.35, 0.86 * (1.0 - (x / 6.6).powi(3))]
}
const GULLET: Rgba = [0x24, 0x03, 0x06, 255];
fn snarling(p: P2) -> f32 {
    let q = [p[0].abs(), p[1]];
    if p[1] < SPAN[0] {
        return 0.0;
    }
    let [off, high] = fangs(p);
    if high > 0.0 && off.abs() < high && !inside(SNARL, q) {
        return if hound(p) == GULLET { 0.0 } else { 0.75 };
    }
    raised(HOUND, p, true)
}
fn hound(p: P2) -> Rgba {
    let (q, y) = ([p[0].abs(), p[1]], p[1]);
    // Los agujeros de la nariz y el filo del lomo.
    if inside(SNARL, q) {
        return if (0.3..0.75).contains(&q[0]) && (25.75..26.25).contains(&y) { rgb(0x030304) } else if q[0] < 0.14 { BLACKIRON.at(0.86) } else { drawn(HOUND, p, true) };
    }
    // Dos filas de colmillos de hierro.
    let [off, high] = fangs(p);
    let mid = y - off;
    if high > 0.0 && off.abs() < high {
        let v = (y - mid) / high;
        let t = ((p[0] / 1.02).rem_euclid(1.0) - 0.5).abs() * 2.0;
        return if v > t * 1.5 - 0.35 { BLACKIRON.at(0.98 - t * 0.4) } else if v < 0.35 - (1.0 - t) * 1.5 { BLACKIRON.at(0.84 - (1.0 - t) * 0.3) } else { GULLET };
    }
    drawn(HOUND, p, true)
}
/// Yelmo de la bestia: un lobo de hierro negro con los ojos rojos y las púas hacia atrás. A
/// ratos pierde el control: los ojos dejan estela y le sale una niebla negra y roja.
pub fn wolf() -> Model {
    let mut m = base("head-wolf", 5.2);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.06, 0.2, 0.8, 0.95) * C.now()));
    let b = snug_at(&mut m, 1.02);
    shell(b, |p, _| hound(p));
    relief(b, snarling, hound);
    for (k, side) in SIDES {
        let b = of(&mut m, "lexFunda");
        // Los dos colmillos de delante.
        tube(b, &[([k * 1.45, 25.4, -5.5], 0.36), ([k * 1.5, 24.4, -5.9], 0.26), ([k * 1.4, 23.3, -5.9], 0.0)], BACK, 5, |t, d, _, _| BLACKIRON.at(0.86 + (t * TAU).cos() * 0.12 - d * 0.04));
        // Las púas: tres hojas por lado, barridas hacia atrás; la primera hace de oreja.
        for (i, (from, to, wide)) in [([3.4f32, 31.8, -2.6], [5.4f32, 36.0, 2.6], 2.5f32), ([4.4, 29.8, -0.6], [7.4, 31.8, 6.0], 1.9), ([4.4, 27.2, 0.6], [6.6, 26.8, 6.4], 1.5)].into_iter().enumerate() {
            let (from, to) = (flip(from, k), flip(to, k));
            let b = m.bone(&format!("lexPua{side}{i}"), "lexFunda", from);
            b.rotates(own(0) * (-8.0 + buzz(1900.0, i as f32 * 70.0) * 1.4) + sin(life() * 66.0 + i as f32 * 60.0) * 0.8, own(0) * (k * -9.0), "");
            let half = plus(between(from, to, 0.5), [k * 0.5, 0.35, 0.0]);
            blade(b, &[(from, wide, 0.7), (half, wide * 0.72, 0.5), (to, 0.0, 0.0)], [0.0, 1.0, -0.4], 0.0, |v, d, top, _| BLACKIRON.at(0.46 + v.abs() * 0.4 - d * 0.02 + if top { 0.06 } else { 0.0 }));
        }
        // La estela de cada ojo.
        let at = [k * 2.4, 28.2, -H];
        glint(&mut m, &format!("lexBrillo{side}"), "lexFunda", [at[0], at[1], -5.1], 4.0, 0xFF3A24, arc(&c, 0.1, 0.18, 0.22, 0.4) * C.now());
        let b = m.bone(&format!("lexEstela{side}"), "lexFunda", [k * 4.7, 29.0, -4.4]);
        b.motion.scale = [String::new(), grown(own(0)).to_string(), grown(own(0) * (0.8 + min(pace(), 1.3) * 0.4 + buzz(500.0, 0.0) * 0.06)).to_string()];
        b.cube([k * 4.78 - 0.02, 27.6, -4.4], [0.04, 3.0, 9.0], &brush(move |s| {
            let (d, y) = ((s.at[2] + 4.4) / 9.0, s.at[1] - 29.0);
            let wave = (d * 8.0 - s.time * TAU).sin() * 0.34 * d;
            if (y - wave - d * 0.4).abs() < 0.55 * (1.0 - d).powf(0.8) { EMBER.glow(0.9 - d * 0.7) } else { CLEAR }
        })).only(&[Face::East, Face::West]);
    }
    sparks(&mut m, "lexNiebla", "lexFunda", [0.0, 30.0, 2.0], 8, 8.0, 0.8, [rgb(0x0A080C), lit(0xA81420)], own(0));
    m
}
