//! Cabezas de héroe, dibujadas sobre la funda: el casco rojo y oro, la capucha de la noche,
//! la máscara arácnida y el cráneo en llamas.

use std::f32::consts::TAU;

use super::fit::*;
use super::*;
use crate::craft::{P2, inside, near};

const HERO: Ramp = Ramp([0x2A0306, 0x6A0A10, 0xAE141C, 0xD92A2C, 0xF25A4E, 0xFFC0AE]);
const AURUM: Ramp = Ramp([0x3A230B, 0x7E5316, 0xB98526, 0xDDAE48, 0xF5D583, 0xFFF6D2]);
const ION: Ramp = Ramp([0x053A5E, 0x0878B0, 0x12B4F0, 0x52DCFF, 0xB0F4FF, 0xFFFFFF]);
const RAVEN: Ramp = Ramp([0x07080C, 0x10121A, 0x1C1F2C, 0x2C3144, 0x48506C, 0x8590B4]);
const SCARLET: Ramp = Ramp([0x240306, 0x7A0A12, 0xB8141C, 0xDA262A, 0xF2524A, 0xFF9C8C]);
const CHARRED: Ramp = Ramp([0x0A0807, 0x17110E, 0x2A201B, 0x44352D, 0x655246, 0x8E786A]);
const GHOSTFIRE: Ramp = Ramp([0x0A2A8C, 0x0E5CE0, 0x1E9CFF, 0x5CD4FF, 0xB8F4FF, 0xFFFFFF]);

const ALL: &[P2] = &[[-1.0, 23.0], [18.6, 23.0], [18.6, 42.0], [-1.0, 42.0]];
/// Un brillo de metal pulido que cruza en diagonal.
fn gleam(p: P2) -> f32 {
    let v = p[0].abs() * 0.5 + p[1] * 0.62;
    ((v * 0.9).sin() * 0.5 + 0.5).powi(10) * 0.34 + (p[1] - 28.0) * 0.022
}

// --- casco de héroe ---

const PLATE: &[P2] = &[[0.0, 31.45], [1.25, 31.45], [2.0, 31.8], [2.95, 31.2], [3.65, 30.0], [3.8, 28.7], [3.5, 27.3], [3.0, 26.3], [2.9, 25.1], [2.1, 23.95], [0.0, 23.7]];
const SLIT: &[P2] = &[[0.85, 27.4], [1.15, 27.95], [3.25, 28.5], [3.5, 28.2], [3.1, 27.65], [1.5, 27.25]];
const FOREHEAD: &[P2] = &[[0.0, 28.1], [0.8, 28.1], [3.6, 28.95], [3.6, 29.35], [0.8, 28.65], [0.0, 28.6]];
const DISC: P2 = [9.0, 27.8];
const HELM: &[Shape] = &[
    shape(ALL, HERO, 0.5).swell(0.01, 0.0).rough(0.012).sleek().up(0.25),
    // La cresta de arriba, y el morro rojo de la quijada.
    shape(&[[0.0, 31.7], [1.0, 31.7], [0.95, 41.8], [0.0, 41.8]], HERO, 0.62).swell(0.3, 0.3).rough(0.01).sleek().up(0.5),
    shape(&[[3.1, 25.2], [4.5, 25.0], [8.2, 24.6], [8.2, 23.4], [2.3, 23.4]], HERO, 0.42).swell(0.4, 0.3).rough(0.01).sleek().up(0.5),
    // La careta.
    shape(PLATE, AURUM, 0.6).swell(0.3, 0.3).rough(0.012).sleek().up(0.75),
    shape(&[[0.0, 31.3], [1.2, 31.3], [0.8, 28.75], [0.0, 28.7]], AURUM, 0.7).swell(0.3, 0.1).rough(0.01).sleek().up(1.0),
    shape(&[[1.75, 26.9], [3.2, 27.2], [2.85, 26.2], [2.75, 25.4], [2.0, 25.6]], AURUM, 0.42).swell(0.4, -0.2).rough(0.01).sleek().up(0.5),
    shape(FOREHEAD, AURUM, 0.74).swell(0.2, 0.34).rough(0.01).sleek().up(1.25),
    shape(&[[0.0, 28.1], [0.42, 28.0], [0.62, 26.5], [0.0, 26.3]], AURUM, 0.72).swell(0.24, 0.2).rough(0.01).sleek().up(1.0),
    shape(SLIT, INK, 0.0).rough(0.0).up(0.5),
    shape(&[[1.05, 27.48], [1.25, 27.82], [3.2, 28.34], [3.3, 28.18], [3.0, 27.78], [1.55, 27.4]], ION, 0.98).swell(0.2, 0.0).rough(0.0).lit(),
    // La boca, una rendija con las comisuras hacia abajo.
    shape(&[[0.0, 25.32], [1.35, 25.32], [1.75, 24.92], [1.6, 24.84], [1.28, 25.12], [0.0, 25.12]], INK, 0.1).rough(0.0).up(0.5),
    // La oreja.
    shape(&[[7.3, 26.6], [10.6, 26.6], [11.2, 28.0], [10.4, 30.2], [7.6, 30.2], [7.0, 28.6]], HERO, 0.62).swell(0.3, 0.3).rough(0.01).sleek().up(0.5),
];
/// Las juntas entre placas.
const SEAMS: [&[P2]; 11] = [
    &[[4.57, 31.1], [7.0, 31.5], [13.7, 31.0], [18.3, 31.4]], &[[12.4, 31.1], [12.4, 23.4]], &[[3.8, 28.7], [4.57, 28.6], [7.0, 28.6]], &[[11.2, 28.0], [12.4, 28.0]],
    &[[12.4, 25.6], [18.3, 25.2]], &[[16.6, 31.2], [16.9, 25.4]], &[[3.6, 32.57], [3.7, 41.7]], &[[3.65, 30.0], [4.57, 31.1]],
    &[[0.8, 28.7], [1.2, 31.4]], &[[0.78, 27.2], [1.05, 26.1], [1.9, 25.6], [2.95, 25.7]], &[[1.75, 24.9], [1.4, 23.8]],
];
/// Lo que sobresale cada placa; las juntas del casco van hundidas y las de la careta, solo
/// dibujadas.
fn armoured(p: P2) -> f32 {
    let q = [p[0].abs(), p[1]];
    if p[1] < SPAN[0] {
        return 0.0;
    }
    let r = (q[0] - DISC[0]).hypot(q[1] - DISC[1]);
    if r < 1.5 {
        return if r < 0.55 { 1.0 } else if r < 0.8 || r > 1.3 { 0.5 } else { 0.75 };
    }
    if !inside(PLATE, q) && SEAMS[..8].iter().any(|l| near(l, q).0 < 0.13) { 0.0 } else { raised(HELM, p, true) }
}
fn heroic(p: P2) -> Rgba {
    let q = [p[0].abs(), p[1]];
    if p[1] < SPAN[0] {
        return HERO.at(0.1);
    }
    let r = (q[0] - DISC[0]).hypot(q[1] - DISC[1]);
    if r < 1.5 {
        return if r < 0.55 { AURUM.smooth(0.8) } else if r < 0.72 || r > 1.36 { HERO.at(0.0) } else { STEEL.smooth(0.5 + (DISC[1] - q[1]) * -0.16) };
    }
    if SEAMS.iter().any(|l| near(l, q).0 < 0.065) {
        return if inside(PLATE, q) { AURUM.at(0.02) } else { HERO.at(0.04) };
    }
    lighter(drawn(HELM, p, true), gleam(p))
}
/// Casco de héroe: rojo, con la careta de oro y los ojos de luz. A ratos se reinicia: los
/// ojos parpadean y se encienden de golpe.
pub fn hero() -> Model {
    let mut m = base("head-hero", 5.0);
    let c = C.turn();
    // 0: el apagón; 1: el fogonazo.
    m.before.push(C.set(0, arc(&c, 0.1, 0.13, 0.3, 0.32) * C.now()));
    m.before.push(C.set(1, (arc(&c, 0.32, 0.36, 0.42, 0.7) + arc(&c, 0.18, 0.19, 0.2, 0.22) * 0.4) * C.now()));
    let b = snug(&mut m);
    shell(b, |p, _| heroic(p));
    relief(b, armoured, heroic);
    // Los ojos, apagados y encendidos.
    let b = m.bone("lexApagon", "lexFunda", [0.0, 27.9, -H]);
    b.scales(shown(below(0.5, own(0) * (0.6 + buzz(1900.0, 0.0) * 0.6))));
    for k in [1.0, -1.0] {
        cap(b, &sided(SLIT, k), 0.46, |_| rgb(0x0B1016));
    }
    for (k, side) in SIDES {
        glint(&mut m, &format!("lexFogonazo{side}"), "lexFunda", [k * 2.2, 27.95, -5.5], 4.2, 0xA8F0FF, own(1));
    }
    m
}

// --- capucha de la noche ---

const FROWN: &[P2] = &[[0.0, 27.6], [0.75, 27.75], [1.4, 28.0], [3.3, 28.75], [3.95, 28.7], [4.3, 29.4], [3.4, 29.75], [1.0, 28.85], [0.0, 28.6]];
const COWL: &[Shape] = &[
    shape(ALL, RAVEN, 0.4).swell(0.01, 0.0).rough(0.05).up(0.25),
    // Los planos de la frente y del pómulo.
    shape(&[[0.0, 34.0], [1.2, 34.0], [0.9, 29.9], [0.0, 28.7]], RAVEN, 0.5).swell(0.4, 0.16).up(0.5),
    shape(&[[1.6, 26.9], [3.6, 27.4], [4.5, 27.0], [4.5, 25.6], [3.4, 26.2], [2.4, 25.9]], RAVEN, 0.56).swell(0.4, 0.26).up(0.5),
    shape(FROWN, RAVEN, 0.56).swell(0.34, 0.4).dome(0.75, 1.0, 1.6),
    shape(&[[0.0, 28.5], [0.55, 28.0], [1.0, 26.2], [0.8, 25.95], [0.0, 25.75]], RAVEN, 0.62).swell(0.3, 0.3).dome(0.75, 1.25, 1.5),
    // Los ojos, dos rendijas blancas.
    shape(&[[0.8, 27.2], [1.05, 27.75], [3.3, 28.65], [3.7, 28.45], [3.3, 27.5], [1.9, 26.95]], INK, 0.0).rough(0.0).up(0.25),
    shape(&[[1.02, 27.32], [1.2, 27.62], [3.2, 28.42], [3.45, 28.3], [3.1, 27.62], [1.95, 27.14]], WHITE, 0.98).swell(0.3, 0.0).rough(0.0).lit(),
    // La boca y la barbilla, al aire.
    shape(&[[0.0, 26.2], [0.95, 26.25], [1.5, 25.85], [3.1, 26.35], [3.95, 25.0], [3.7, 23.0], [0.0, 23.0]], RAVEN, 0.02).up(0.5),
    hole(&[[0.0, 25.98], [0.9, 26.08], [1.55, 25.65], [3.0, 26.12], [3.75, 24.95], [3.5, 23.0], [0.0, 23.0]]),
];
fn night(p: P2) -> Rgba {
    if p[1] < SPAN[0] { CLEAR } else { lighter(drawn(COWL, p, true), (p[1] - 28.0).min(4.6) * 0.02) }
}
/// Capucha de la noche: negra y ceñida, con las orejas en punta y el ceño fruncido.
pub fn cowl() -> Model {
    let mut m = base("head-cowl", 5.0);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.1, 0.16, 0.24, 0.5) * C.now()));
    let b = snug(&mut m);
    shell(b, |p, _| night(p));
    relief(b, |p| if p[1] < SPAN[0] { 0.0 } else { raised(COWL, p, true) }, night);
    // Con los ojos más abajo asomarían por la boca: se pone la barbilla, seria y afilada.
    let b = m.bone("lexBarbilla", "lexFunda", [0.0, 25.0, -H]);
    b.scales(shown(below(sight(), -0.7)));
    const CHIN: &[P2] = &[[0.0, 26.0], [0.9, 26.1], [1.55, 25.67], [3.0, 26.14], [3.77, 24.95], [3.5, 23.43], [0.0, 23.43]];
    // El mentón y los labios, también tallados.
    let jaw = |[x, y]: P2| -> f32 {
        let a = x.abs();
        if y < SPAN[0] || !inside(CHIN, [a, y]) {
            0.0
        } else if a < 1.1 && y < 24.4 || a < 1.3 && (24.62..24.88).contains(&y) || a < 1.15 && (25.12..25.38).contains(&y) {
            0.5
        } else {
            0.25
        }
    };
    relief(b, jaw, |[x, y]| {
        let a = x.abs();
        // La boca, recta y con las comisuras hacia abajo; el labio y el hoyuelo.
        if (y - 25.0 + (a - 0.9).max(0.0) * 0.5).abs() < 0.09 && a < 1.5 {
            return rgb(0x6A3A32);
        }
        let shade = if a < 0.9 && (24.5..24.72).contains(&y) { 0.4 } else if a < 0.14 && y < 24.1 { 0.45 } else { ((a - 2.2) * 0.4).max(0.0) + (24.0 - y).max(0.0) * 0.5 + (y - 25.6).max(0.0) * 0.7 };
        mix(rgb(0xE3C3B0), rgb(0x9A6E5E), shade.clamp(0.0, 0.85))
    });
    for (k, side) in SIDES {
        // La oreja: un cono afilado, hueco por delante.
        let b = m.bone(&format!("lexOreja{side}"), "lexFunda", [k * 3.6, 32.0, -1.0]);
        b.rotates(min(pace(), 1.2) * -4.0 - kick(0) * 5.0 + thump(0) * 4.0, "", "");
        let line = [([k * 3.62, 30.6, -1.1], 1.02), ([k * 3.72, 32.7, -1.0], 1.0), ([k * 3.9, 35.0, -0.8], 0.56), ([k * 4.05, 37.6, -0.5], 0.0)];
        tube(b, &line, [0.0, 0.0, -1.0], 6, move |turn, d, _, _| {
            let front = (turn * TAU).cos();
            RAVEN.at(if front > 0.8 && d > 1.4 { 0.08 } else { 0.42 + (turn * TAU).sin() * 0.16 - front * 0.06 + d * 0.012 })
        });
        glint(&mut m, &format!("lexDestello{side}"), "lexFunda", [k * 2.3, 27.8, -5.3], 3.0, 0xDDE8FF, own(0));
    }
    m
}

// --- máscara arácnida ---

const LENS: &[P2] = &[[0.5, 27.2], [0.75, 28.0], [1.8, 28.95], [3.6, 29.65], [4.4, 29.3], [4.3, 27.9], [3.4, 26.7], [2.0, 26.15], [0.95, 26.45]];
/// Los hilos de la tela, desde el entrecejo hacia toda la cabeza.
fn thread(p: P2) -> bool {
    let (x, y) = if p[0].abs() > 13.7 { (18.28 - p[0].abs(), p[1] - 28.4) } else { (p[0], p[1] - 27.2) };
    let r = x.hypot(y);
    let turn = y.atan2(x) / TAU * 18.0;
    let t = turn.rem_euclid(1.0);
    if t.min(1.0 - t) * r * TAU / 18.0 < 0.055 {
        return true;
    }
    // Los de través cuelgan entre radio y radio.
    let sag = 1.0 + (1.0 - (t * 2.0 - 1.0).powi(2)) * 0.13;
    let ring = ((r * sag + 0.6).ln() * 3.6 - 0.35).rem_euclid(1.0);
    r > 0.9 && ring.min(1.0 - ring) * (r * sag + 0.6) / 3.6 < 0.055
}
const SPIDER: &[Shape] = &[
    shape(ALL, SCARLET, 0.56).swell(0.01, 0.0).rough(0.05),
    // La cara de debajo se marca en la tela: los pómulos, el tabique y el mentón.
    shape(&[[0.0, 23.43], [3.2, 23.43], [4.4, 24.8], [5.6, 27.4], [5.4, 30.4], [4.2, 32.1], [0.0, 32.5]], SCARLET, 0.57).swell(0.01, 0.0).dome(0.25, 0.5, 0.5),
    shape(&[[0.0, 29.0], [0.4, 28.6], [0.85, 26.7], [0.55, 25.9], [0.0, 25.8]], SCARLET, 0.6).swell(0.3, 0.12).dome(0.75, 1.0, 1.2),
    shape(&[[0.0, 24.7], [1.1, 24.6], [1.35, 24.0], [0.9, 23.5], [0.0, 23.5]], SCARLET, 0.6).swell(0.3, 0.12).up(0.75),
    shape(LENS, INK, 0.1).swell(0.3, 0.12).rough(0.0).up(1.0),
    shape(&[[1.05, 27.35], [1.2, 27.85], [2.05, 28.6], [3.6, 29.2], [3.98, 28.98], [3.88, 28.0], [3.2, 27.05], [2.05, 26.6], [1.3, 26.8]], WHITE, 0.9).swell(0.7, 0.34).rough(0.0).up(0.75),
];
fn webbed(p: P2) -> Rgba {
    let q = [p[0].abs(), p[1]];
    if p[1] < SPAN[0] {
        return SCARLET.at(0.2);
    }
    if !inside(LENS, q) && thread(p) { SCARLET.at(0.0) } else { lighter(drawn(SPIDER, p, true), (p[1] - 28.0).min(4.6) * 0.025 - if p[0].abs() > 4.57 { 0.06 } else { 0.0 }) }
}
/// Máscara arácnida: roja, con la tela negra y los ojos blancos. A ratos nota el peligro:
/// entrecierra los ojos y le salen ondas de la cabeza.
pub fn arachnid() -> Model {
    let mut m = base("head-arachnid", 4.8);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.1, 0.16, 0.72, 0.84) * C.now()));
    let b = snug(&mut m);
    shell(b, |p, _| webbed(p));
    relief(b, |p| if p[1] < SPAN[0] { 0.0 } else { raised(SPIDER, p, true) }, webbed);
    for (k, side) in SIDES {
        // El párpado baja cuando sospecha.
        let b = m.bone(&format!("lexParpado{side}"), "lexFunda", [k * 2.6, 29.3, -H]);
        b.motion.scale = [String::new(), grown(own(0) * 0.95 + clamp(sin(life() * 61.0) * 30.0 - 29.0, 0.0, 1.0)).to_string(), String::new()];
        cap(b, &sided(&[[1.0, 27.75], [1.2, 27.95], [2.05, 28.65], [3.6, 29.25], [4.02, 29.0], [3.9, 28.45], [2.6, 27.95]], k), 0.71, |p| INK.at(0.1 + (p[1] - 28.0) * 0.1));
        // El aviso: tres rayitas onduladas por lado.
        for i in 0..3 {
            let f = i as f32;
            let at = [k * (2.4 + f * 2.2), 34.6 - f * 1.7, -1.6];
            let b = m.bone(&format!("lexAviso{side}{i}"), "lexFunda", at);
            b.scales(grown(own(0) * (0.86 + abs(sin(life() * 420.0 + f * 60.0)) * 0.24))).turn([0.0, 0.0, k * (-22.0 - f * 27.0)]);
            crate::hands::sheet(b, at, [0.0; 3], [0.7, 1.7], 0.02, |[x, y], _| {
                let off = (x - ((y * 0.75).rem_euclid(1.0) - 0.5).abs() * 1.1 + 0.28).abs();
                if off < 0.13 { lit(0xFFFFFF) } else if off < 0.27 { lit(0xFFD23A) } else { CLEAR }
            });
        }
    }
    m
}

// --- cráneo en llamas ---

const SOCKET: &[P2] = &[[0.6, 27.3], [0.75, 28.4], [1.6, 28.95], [3.2, 29.25], [4.0, 28.6], [3.75, 27.2], [2.6, 26.5], [1.3, 26.6]];
const RIDGE: &[P2] = &[[0.3, 28.55], [0.75, 28.6], [1.7, 29.1], [3.4, 29.4], [4.4, 28.9], [4.45, 29.75], [3.2, 30.2], [1.4, 29.8], [0.3, 29.3]];
const CHEEKBONE: &[P2] = &[[2.0, 26.2], [2.7, 26.35], [3.9, 27.0], [4.5, 27.3], [4.5, 26.2], [3.4, 25.6], [2.3, 25.7]];
const SKULL: &[Shape] = &[
    shape(ALL, BONE, 0.66).swell(0.01, 0.0).rough(0.08).up(0.25),
    // La frente, el tabique, la mandíbula de arriba y el mentón.
    shape(&[[0.0, 32.4], [3.2, 32.2], [4.0, 31.0], [3.6, 30.0], [0.0, 29.6]], BONE, 0.7).swell(0.4, 0.12).rough(0.08).up(0.5),
    shape(&[[0.0, 29.0], [0.55, 28.8], [0.5, 27.3], [0.95, 26.6], [1.9, 26.3], [2.9, 25.3], [2.9, 24.7], [0.0, 24.7]], BONE, 0.76).swell(0.3, 0.2).rough(0.07).up(0.5),
    shape(&[[0.0, 24.3], [2.6, 24.3], [2.9, 23.8], [2.1, 23.45], [0.0, 23.45]], BONE, 0.7).swell(0.3, 0.2).rough(0.07).up(0.75),
    shape(RIDGE, BONE, 0.82).swell(0.3, 0.3).rough(0.06).dome(0.75, 1.0, 1.4),
    shape(&[[4.7, 29.8], [7.6, 30.4], [9.4, 29.4], [9.0, 27.6], [6.6, 27.2], [4.7, 27.9]], CHARRED, 0.4).swell(0.6, -0.2).up(0.0),
    shape(CHEEKBONE, BONE, 0.86).swell(0.26, 0.3).rough(0.06).dome(0.75, 1.0, 1.6),
    shape(&[[4.5, 27.3], [8.6, 27.0], [8.8, 26.3], [4.5, 26.2]], BONE, 0.7).swell(0.3, 0.3).rough(0.06).up(0.5),
    // Los huecos.
    shape(&[[2.75, 25.35], [3.6, 25.5], [4.57, 26.05], [8.4, 26.1], [7.2, 24.9], [4.57, 24.5], [3.1, 24.2]], INK, 0.0).rough(0.0).up(0.0),
    shape(SOCKET, INK, 0.0).rough(0.0).up(0.0),
    shape(&[[0.13, 27.1], [0.4, 26.9], [0.85, 26.05], [0.55, 25.75], [0.13, 25.95]], INK, 0.0).rough(0.0).up(0.0),
];
const GAP: Rgba = [0x0A, 0x05, 0x04, 255];
/// Los dientes de una calavera, largos y a la vista.
fn teeth([u, y]: P2) -> Option<Rgba> {
    let a = u.abs();
    if a >= 2.7 {
        return None;
    }
    let off = y - 24.62 - a * a * 0.03;
    let high = 0.92 - a * a * 0.04;
    let side = ((u / 0.72).rem_euclid(1.0) - 0.5).abs();
    (off.abs() < high).then(|| if off.abs() < 0.09 || side > 0.42 || off.abs() > high - (side - 0.2).max(0.0) * 0.8 { GAP } else { BONE.at(0.96 - side * 0.4 - if off < 0.0 { 0.14 } else { 0.0 }) })
}
fn bony(p: P2) -> f32 {
    if p[1] < SPAN[0] {
        return 0.0;
    }
    match teeth(p) {
        Some(c) if c == GAP => 0.25,
        Some(_) => 0.75,
        None => raised(SKULL, p, true),
    }
}
fn burnt(p: P2, time: f32) -> Rgba {
    let [u, y] = p;
    let a = u.abs();
    if y < SPAN[0] {
        return CHARRED.at(0.2);
    }
    if let Some(c) = teeth(p) {
        return c;
    }
    let c = drawn(SKULL, p, true);
    if c == INK.at(0.0) {
        // Al fondo de las cuencas, las brasas.
        let deep = ((29.0 - y) * 0.2 + (time * TAU + a * 1.4).sin() * 0.08 + (cloud(u * 1.2, y * 1.2 + time, 9) - 0.5) * 0.3).clamp(0.0, 1.0);
        return if inside(SOCKET, [a, y]) && deep > 0.26 { FIRE.glow(deep * 0.9) } else { c };
    }
    // Las grietas, al rojo; el hueso, cada vez más negro hacia arriba.
    let gap = (cloud(u * 0.6 + 3.0, y * 0.6, 31) - cloud(u * 0.6 + 11.0, y * 0.6 + 4.0, 37)).abs();
    let hot = 0.026 + (time * TAU + y * 0.9 + u * 0.4).sin() * 0.01;
    if gap < hot {
        return FIRE.glow(0.52 + (hot - gap) * 11.0);
    }
    let soot = ((y - 29.6) * 0.26 + (cloud(u * 0.45, y * 0.45, 5) - 0.5) * 1.5).clamp(0.0, 0.9);
    let grit = (chance((u * PX).floor() as i32, (y * PX).floor() as i32, 3) - 0.5) * 0.06;
    mix(c, CHARRED.at(0.5 + grit * 2.0), soot)
}
/// Cráneo en llamas: hueso chamuscado con brasas en las cuencas y fuego en vez de pelo. A
/// ratos toda la hoguera se vuelve azul.
pub fn flameskull() -> Model {
    let mut m = base("head-flameskull", 5.8);
    let c = C.turn();
    // 0: lo azul; 1: lo que crece el fuego.
    m.before.push(C.set(0, arc(&c, 0.16, 0.24, 0.8, 0.92) * C.now()));
    m.before.push(C.set(1, keys(&c, &[(0.12, 0.0), (0.2, 1.0), (0.3, 0.5), (0.8, 0.5), (0.94, 0.0)]) * C.now()));
    let b = snug(&mut m);
    shell(b, |p, s| burnt(p, s.time));
    relief(b, bony, |p| burnt(p, 0.0));
    // El fuego: el de siempre y, encima, el azul.
    let fires: [(V3, f32, f32); 11] = [
        ([0.0, 32.3, -3.2], 3.6, 5.2),
        ([2.6, 32.2, -1.4], 3.2, 6.2),
        ([-2.6, 32.2, -1.4], 3.2, 5.8),
        ([0.0, 32.4, 0.8], 4.6, 8.4),
        ([4.1, 31.0, 0.6], 2.6, 5.2),
        ([-4.1, 31.0, 0.6], 2.6, 5.6),
        ([2.3, 31.2, 3.6], 3.6, 6.4),
        ([-2.3, 31.2, 3.6], 3.6, 6.8),
        ([0.0, 28.6, 4.7], 3.8, 5.4),
        ([2.4, 27.9, -4.8], 1.5, 2.6),
        ([-2.4, 27.9, -4.8], 1.5, 2.6),
    ];
    for (i, (at, wide, tall)) in fires.into_iter().enumerate() {
        let (f, eye) = (i as f32, i > 8);
        let me = format!("lexFuego{i}");
        let b = m.bone(&me, "lexFunda", at);
        // Se tumba con la carrera, se estira al caer y vive su vida.
        b.rotates(min(pace(), 1.3) * -36.0 + sin(life() * 127.0 + f * 67.0) * 5.0 - at[2].max(0.0) * 3.0, "", trail(1 + i % 3) * 0.9 - at[0] * 3.4 + sin(life() * 101.0 + f * 50.0) * 5.0);
        let on = grown((1.0 - sea() * 0.55) * (0.95 + sin(life() * 470.0 + f * 80.0) * 0.05) * (1.0 + own(1) * if eye { 0.6 } else { 0.42 }));
        b.motion.scale = [on.to_string(), (&on * (1.0 + clamp(var("f"), 0.0, 12.0) * 0.045 + kick(0) * 0.3 + own(1) * 0.25)).to_string(), on.to_string()];
        let from = minus(at, [0.0, 0.7, 0.0]);
        let b = m.bone(&format!("lexRojo{i}"), &me, at);
        b.scales(grown(1.0 - own(0)));
        flame(b, from, wide, tall, FIRE, 3 + i as u32 * 4);
        let b = m.bone(&format!("lexAzul{i}"), &me, at);
        b.scales(grown(own(0)));
        flame(b, from, wide * 1.06, tall * 1.06, GHOSTFIRE, 5 + i as u32 * 4);
    }
    sparks(&mut m, "lexAscua", "lexFunda", [1.0, 33.0, 0.6], 6, 11.0, 0.4, [lit(0xFF8A1F), lit(0xFFE08A)], 1.0 - own(0));
    m
}
