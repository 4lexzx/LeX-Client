//! Máscaras pegadas a la cara, dibujadas sobre la funda: la del hambre, la que se rompe, la
//! espiral, la de piedra y la venda.

use std::f32::consts::TAU;

use super::fit::*;
use super::*;
use crate::craft::{P2, inside, near};
use crate::rite::rise;

pub(super) const HIDEBLACK: Ramp = Ramp([0x060607, 0x0F0F12, 0x1B1B20, 0x2B2B33, 0x464652, 0x7C7C90]);
const GUMS: Ramp = Ramp([0x240205, 0x5E080C, 0x9C1216, 0xD6232A, 0xF2524C, 0xFF9A8C]);
const ENAMEL: Ramp = Ramp([0x2E2824, 0x8A8076, 0xBFB6AA, 0xE2DBD0, 0xF6F2EA, 0xFFFFFF]);
const GORE: Ramp = Ramp([0x2A0004, 0x5E020A, 0x9E0612, 0xE0121E, 0xFF4A46, 0xFFC2B4]);
const CHALK: Ramp = Ramp([0x5E564C, 0x9C9486, 0xC6BFB0, 0xE4DFD3, 0xF6F3EB, 0xFFFFFF]);
const STRIPE: Ramp = Ramp([0x3A0206, 0x6E060E, 0xA80E18, 0xD8242A, 0xFF4E46, 0xFFB0A0]);
const SWIRL: Ramp = Ramp([0x2A0E03, 0xA8480A, 0xDE6A10, 0xF7891F, 0xFFA840, 0xFFD18A]);
const STONE: Ramp = Ramp([0x24231F, 0x4A4843, 0x74716A, 0x9C988D, 0xC3BFB2, 0xEAE6D9]);

/// Dos filas de dientes apretados que se juntan en `mid`. `wide`: lo que ocupa cada uno.
fn teeth(x: f32, off: f32, wide: f32) -> Rgba {
    let side = ((x / wide + 0.5).rem_euclid(1.0) - 0.5).abs();
    if off.abs() < 0.075 { ENAMEL.at(0.0) } else if side > 0.42 { ENAMEL.at(0.2) } else { ENAMEL.at(0.98 - side * 0.6 - if off < 0.0 { 0.12 } else { 0.0 }) }
}

// --- la del hambre ---

const LIPS: &[P2] = &[[-3.85, 26.1], [-3.0, 25.62], [-1.5, 25.55], [0.0, 25.6], [1.5, 25.55], [3.0, 25.62], [3.85, 26.1], [3.55, 25.0], [2.6, 24.2], [1.3, 23.78], [0.0, 23.68], [-1.3, 23.78], [-2.6, 24.2], [-3.55, 25.0]];
const BITE: &[P2] = &[[-3.3, 25.55], [-1.5, 25.28], [0.0, 25.32], [1.5, 25.28], [3.3, 25.55], [2.95, 24.88], [2.2, 24.4], [1.1, 24.08], [0.0, 24.0], [-1.1, 24.08], [-2.2, 24.4], [-2.95, 24.88]];
const PATCH: &[P2] = &[[-4.56, 27.0], [-2.4, 26.75], [-0.8, 27.25], [0.35, 28.4], [0.15, 29.25], [-1.2, 29.95], [-3.1, 30.1], [-4.56, 29.8]];
const BRIDGE: &[P2] = &[[-0.95, 26.05], [0.95, 26.05], [1.05, 26.5], [0.42, 28.2], [-0.42, 28.2], [-1.05, 26.5]];
const STUDS: [P2; 4] = [[-0.45, 28.35], [-1.25, 29.55], [-3.1, 27.25], [-3.9, 29.35]];
const HUNGER: &[Shape] = &[
    // Las correas, hasta la nuca.
    shape(&[[-18.4, 25.1], [18.4, 25.1], [18.4, 26.3], [-18.4, 26.3]], HIDEBLACK, 0.46).rim(0.11).up(0.25),
    shape(&[[-18.4, 28.3], [-4.5, 27.6], [-4.5, 28.9], [-18.4, 29.4]], HIDEBLACK, 0.46).rim(0.11).up(0.25),
    // La del parche sigue por la nuca y baja hasta la otra.
    shape(&[[18.4, 28.3], [18.4, 29.4], [9.6, 27.2], [8.4, 26.0], [9.8, 26.0]], HIDEBLACK, 0.46).rim(0.11).up(0.25),
    // De la nariz para abajo, de oreja a oreja.
    shape(&[[-9.4, 24.2], [-6.0, 23.4], [6.0, 23.4], [9.4, 24.2], [10.0, 25.3], [9.3, 26.5], [6.4, 26.95], [4.57, 26.7], [3.3, 26.45], [2.1, 26.5], [1.3, 26.85], [0.8, 27.6], [0.5, 28.6], [0.0, 28.8], [-0.7, 28.4], [-2.0, 27.0], [-4.57, 27.0], [-6.6, 27.2], [-9.3, 26.5], [-10.0, 25.3]], HIDEBLACK, 0.44).swell(0.42, 0.34).rough(0.06).dome(0.25, 0.5, 0.34),
    // Los brillos del cuero.
    shape(&[[3.1, 26.1], [4.4, 26.35], [4.45, 25.9], [4.0, 25.2]], HIDEBLACK, 0.72),
    shape(&[[-4.4, 26.55], [-3.4, 26.35], [-4.0, 25.3], [-4.5, 25.6]], HIDEBLACK, 0.72),
    shape(&[[1.4, 26.35], [2.6, 26.15], [2.5, 25.95], [1.3, 26.0]], HIDEBLACK, 0.66),
    // El parche.
    shape(PATCH, HIDEBLACK, 0.34).swell(0.36, 0.42).dome(0.5, 1.0, 0.62),
    shape(&[[-3.9, 29.6], [-1.5, 29.5], [-0.5, 29.0], [-1.8, 29.05], [-3.9, 28.9]], HIDEBLACK, 0.62),
    shape(&[[-4.1, 27.9], [-1.9, 27.7], [-0.9, 28.0], [-2.0, 27.45], [-4.1, 27.5]], HIDEBLACK, 0.12),
    shape(BRIDGE, HIDEBLACK, 0.52).swell(0.4, 0.3).dome(0.62, 1.5, 1.7),
    shape(&[[-0.16, 28.1], [0.16, 28.1], [0.26, 26.7], [-0.26, 26.7]], HIDEBLACK, 0.86),
    shape(LIPS, GUMS, 0.6).swell(0.3, 0.3).rim(0.1).up(1.0),
    // Las hebillas de la quijada.
    shape(&[[6.1, 23.7], [7.5, 23.7], [7.5, 27.0], [6.1, 27.0]], STEEL, 0.72).swell(0.26, 0.3).up(0.75),
    shape(&[[-7.5, 23.7], [-6.1, 23.7], [-6.1, 27.0], [-7.5, 27.0]], STEEL, 0.72).swell(0.26, 0.3).up(0.75),
];
fn hungry(p: P2) -> Rgba {
    if inside(BITE, p) {
        return teeth(p[0], p[1] - 24.68 - (p[0] / 3.2).powi(2) * 0.46, 0.66);
    }
    if STUDS.iter().any(|c| (p[0] - c[0]).hypot(p[1] - c[1]) < 0.24) {
        return SILVER.at(0.72 + (p[1] - 28.4) * 0.02);
    }
    // El pasador de cada hebilla.
    let (a, y) = (p[0].abs(), p[1]);
    if (6.45..7.15).contains(&a) && (24.2..26.5).contains(&y) {
        return if (y - 25.35).abs() < 0.16 { STEEL.at(0.95) } else { HIDEBLACK.at(0.2) };
    }
    if p[1] < SPAN[0] { HIDEBLACK.at(0.12) } else { drawn(HUNGER, p, false) }
}
/// Lo que sobresale cada cosa: los dientes, en dos filas; los remaches y las hebillas.
fn hunger(p: P2) -> f32 {
    let (a, y) = (p[0].abs(), p[1]);
    if inside(BITE, p) {
        let gap = y - 24.68 - (p[0] / 3.2).powi(2) * 0.46;
        return if gap.abs() < 0.13 { 0.5 } else { 0.75 };
    }
    if STUDS.iter().any(|c| (p[0] - c[0]).abs() < 0.26 && (p[1] - c[1]).abs() < 0.26) {
        return 1.25;
    }
    if (6.45..7.15).contains(&a) && (24.2..26.5).contains(&y) {
        return if (y - 25.35).abs() < 0.16 { 0.75 } else { 0.5 };
    }
    raised(HUNGER, p, false)
}
/// Máscara del hambre: cuero negro pegado a la cara, un ojo tapado y la sonrisa de dientes
/// con las encías rojas. A ratos el ojo que queda se le pone negro y rojo.
pub fn ghoul() -> Model {
    let mut m = base("head-ghoul", 5.8);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.06, 0.2, 0.84, 0.96) * C.now()));
    let b = snug(&mut m);
    relief(b, hunger, hungry);
    // El tirador de la cremallera, en la comisura.
    b.cube([-4.25, 24.95, -H - 1.0], [0.5, 1.25, 0.5], &plate_metal(SILVER, 0.74, 2)).spun([-3.95, 26.1, -H], [0.0, 0.0, 14.0]);
    // Con los ojos más abajo, la máscara los tapa: asoma un trozo de cara bajo el pelo.
    let at = [2.05, 27.55, -H];
    let b = m.bone("lexCara", "lexFunda", at);
    b.scales(shown(below(sight(), -0.7)));
    decal(b, [2.5, 27.7], [2.06, 1.4], 0.02, |[x, y], _| {
        // Por arriba acaba en mechones.
        let lock = ((x / 0.82).rem_euclid(1.0) - 0.5).abs() * 1.3;
        if y > 0.95 + lock - 0.65 { CLEAR } else { mix(rgb(0xEADDD6), rgb(0xB9A49E), ((y + lock * 0.6 - 0.1) * 0.9).clamp(0.0, 0.8)) }
    });
    // El ojo, siempre a la vista: negro, con el iris rojo. A ratos se enciende y le salen las
    // venas.
    let b = m.bone("lexOjo", "lexFunda", at);
    b.motion.scale = [String::new(), (1.0 - clamp(sin(life() * 53.0) * 30.0 - 29.0, 0.0, 1.0) * 0.92).to_string(), String::new()];
    decal(b, [at[0], at[1]], [1.4, 0.8], 0.04, |[x, y], _| {
        let y = y - x * 0.1;
        let eye = 0.62 * (1.0 - (x / 1.25).powi(2));
        let r = x.hypot(y * 1.05);
        if y.abs() > eye + 0.1 { CLEAR } else if y.abs() > eye || r > 0.5 { rgb(0x0A0406) } else if r < 0.14 { rgb(0x1A0004) } else if r < 0.3 { rgb(0xF23A3A) } else { rgb(0xB40E1A) }
    });
    let b = m.bone("lexVenas", "lexFunda", at);
    b.scales(grown(own(0) * (1.0 + buzz(900.0, 0.0) * 0.02)));
    let veins: Vec<Vec<P2>> = (0..9u32)
        .map(|i| {
            let (s, q) = (i as f32 * 0.698 + 0.3).sin_cos();
            let far = 1.7 + chance(i as i32, 3, 7) * 0.8;
            crate::craft::jagged([q * 1.0, s * 0.45], [q * far, s * far * 0.8], 0.3, 3, 40 + i)
        })
        .collect();
    decal(b, [at[0], at[1]], [2.5, 2.0], 0.05, move |[x, y], _| {
        let eye = 0.6 * (1.0 - (x / 1.25).powi(2));
        let r = x.hypot(y * 1.05);
        if y.abs() < eye {
            return if r < 0.13 { lit(0x1A0004) } else if r < 0.3 { lit(0xFF6A5E) } else if r < 0.5 { lit(0xE0121E) } else { rgb(0x080204) };
        }
        let (d, t) = veins.iter().map(|l| near(l, [x, y])).fold((9.0f32, 0.0f32), |a, b| if b.0 < a.0 { b } else { a });
        if d < 0.1 * (1.0 - t * 0.6) { GORE.glow(0.62 - t * 0.35) } else { CLEAR }
    });
    glint(&mut m, "lexBrillo", "lexFunda", [2.05, 27.5, -5.0], 3.4, 0xFF4A46, arc(&c, 0.1, 0.18, 0.22, 0.34) * C.now());
    m
}

// --- la que se rompe ---

const HALF: &[P2] = &[
    [-0.9, 36.6], [0.4, 35.3], [-0.7, 34.1], [0.3, 32.57], [-1.3, 31.4], [-0.3, 30.2], [-1.7, 29.2], [-0.5, 27.9], [-1.9, 26.6], [-0.6, 25.3], [-1.5, 23.4],
    [6.0, 23.4], [7.7, 24.2], [6.9, 25.2], [8.9, 26.5], [7.7, 27.6], [9.6, 28.8], [8.1, 29.9], [9.2, 31.1], [8.3, 32.6], [4.6, 32.6], [4.6, 36.6], [3.4, 35.8], [2.4, 37.1], [1.5, 35.9],
];
const SOCKET: &[P2] = &[[0.7, 27.5], [1.5, 26.8], [2.9, 26.75], [3.95, 27.5], [4.15, 28.65], [2.6, 28.35], [1.2, 28.05]];
const BROW: &[P2] = &[[0.35, 28.2], [2.4, 28.5], [4.5, 28.95], [4.5, 29.75], [2.5, 29.4], [0.4, 28.95]];
const CHEEK: &[P2] = &[[2.3, 26.6], [3.4, 26.65], [4.5, 27.3], [4.5, 26.4], [3.5, 25.95], [2.5, 26.05]];
const HOLLOW: &[Shape] = &[
    shape(HALF, CHALK, 0.72).swell(0.3, 0.34).rough(0.07).dome(0.25, 0.5, 0.5),
    // La sien y el carrillo, hundidos.
    shape(&[[5.0, 27.0], [6.9, 27.6], [7.6, 28.8], [6.0, 29.4], [4.9, 28.7]], CHALK, 0.42).swell(0.4, -0.2).up(0.25),
    // Los zarpazos.
    shape(&[[0.75, 35.1], [1.75, 35.3], [1.95, 32.57], [1.75, 30.3], [1.35, 29.2], [1.0, 30.6], [0.8, 32.57]], STRIPE, 0.52).swell(0.2, 0.2),
    shape(&[[2.5, 35.9], [3.5, 35.2], [3.65, 32.57], [3.4, 30.7], [2.95, 29.6], [2.6, 30.9], [2.5, 32.57]], STRIPE, 0.52).swell(0.2, 0.2),
    shape(&[[4.9, 32.6], [6.1, 32.6], [6.0, 31.2], [5.5, 30.0], [5.0, 31.1]], STRIPE, 0.5).swell(0.2, 0.2),
    shape(&[[1.55, 26.7], [2.15, 26.65], [2.1, 25.9], [1.8, 25.2]], STRIPE, 0.52).swell(0.15, 0.2),
    shape(&[[3.0, 26.65], [3.7, 26.95], [3.65, 26.0], [3.3, 25.3]], STRIPE, 0.52).swell(0.15, 0.2),
    shape(&[[4.9, 26.9], [5.6, 27.2], [5.7, 26.3], [5.3, 25.8]], STRIPE, 0.5).swell(0.15, 0.2),
    // La ceja, el pómulo y el tabique.
    shape(&[[-0.42, 26.15], [0.62, 26.15], [0.42, 28.2], [-0.22, 28.2]], CHALK, 0.8).swell(0.2, 0.2).dome(0.62, 1.0, 1.0),
    shape(CHEEK, CHALK, 0.84).swell(0.3, 0.3).dome(0.75, 1.0, 1.0),
    // La cuenca y los agujeros de la nariz.
    shape(SOCKET, INK, 0.0).rough(0.0).up(0.0),
    shape(&[[0.12, 26.0], [0.42, 26.05], [0.55, 26.75], [0.25, 26.7]], INK, 0.0).rough(0.0).up(0.25),
    shape(BROW, CHALK, 0.84).swell(0.3, 0.3).dome(1.0, 1.25, 1.2),
];
fn chalk(p: P2) -> Rgba {
    let x = p[0];
    let Some((d, _)) = depth(HALF, p, false) else { return CLEAR };
    if (-1.9..6.4).contains(&x) {
        let [off, high] = grin(p);
        let side = ((x / 0.78).rem_euclid(1.0) - 0.5).abs();
        let round = high - (side - 0.22).max(0.0) * 0.7;
        if off.abs() < high + 0.1 && d > 0.12 {
            return if off.abs() < 0.08 || side > 0.43 || off.abs() > round { CHALK.at(0.0) } else { CHALK.at(0.98 - side * 0.5 - if off < 0.0 { 0.12 } else { 0.0 }) };
        }
    }
    // Grietas finas que salen de la rotura.
    let hair: [&[P2]; 6] = [&[[-1.3, 31.4], [0.1, 31.1], [0.7, 31.8]], &[[-1.7, 29.2], [-0.2, 29.5], [0.4, 30.4], [0.2, 31.0]], &[[-1.9, 26.6], [-0.4, 27.0], [0.1, 26.7]], &[[8.9, 26.5], [7.0, 27.0], [6.4, 26.6]], &[[9.6, 28.8], [8.0, 29.0], [7.2, 30.2]], &[[2.4, 37.1], [2.2, 35.9]]];
    if hair.iter().any(|l| near(l, p).0 < 0.07) {
        return CHALK.at(0.05);
    }
    drawn(HOLLOW, p, false)
}
/// La dentadura sube hacia la oreja y se va cerrando: lo que se aparta de la raya del medio y
/// lo alta que es cada fila.
fn grin([x, y]: P2) -> P2 {
    let far = x.max(0.0) / 6.4;
    [y - 24.62 - far * far * 1.75, 0.98 * (1.0 - far.powi(3) * 0.75)]
}
fn chalky(p: P2) -> f32 {
    let [off, high] = grin(p);
    if (-1.6..6.4).contains(&p[0]) && off.abs() < high && depth(HALF, p, false).is_some_and(|d| d.0 > 0.2) {
        return if off.abs() < 0.13 { 0.5 } else { 0.75 };
    }
    if p[1] < SPAN[0] { 0.0 } else { raised(HOLLOW, p, false) }
}
/// Máscara quebrada: de hueso, con zarpazos rojos y dientes de calavera; le falta media cara.
/// Los trozos sueltos flotan junto a la rotura y a ratos salen volando y vuelven.
pub fn cracked() -> Model {
    let mut m = base("head-cracked", 5.6);
    let c = C.turn();
    // 0: lo lejos que van los trozos; 1: el ojo.
    m.before.push(C.set(0, keys(&c, &[(0.06, 0.0), (0.26, 1.0), (0.66, 0.9), (0.9, 0.0)]) * C.now()));
    m.before.push(C.set(1, arc(&c, 0.08, 0.2, 0.78, 0.94) * C.now()));
    let b = snug(&mut m);
    shell(b, |p, _| if p[1] < SPAN[0] { CLEAR } else { chalk(p) });
    relief(b, chalky, chalk);
    // El iris, ámbar sobre negro.
    let at = [2.45, 27.55, -H];
    let b = m.bone("lexIris", "lexFunda", at);
    b.moves(sin(life() * 41.0) * 0.28 * (1.0 - own(1)), "", "").scales(1.0 + own(1) * 0.35 - clamp(sin(life() * 67.0) * 30.0 - 29.0, 0.0, 1.0) * 0.9);
    decal(b, [at[0], at[1]], [0.56, 0.56], 0.04, |[x, y], _| {
        let r = x.hypot(y);
        if r > 0.52 { CLEAR } else if r < 0.15 { rgb(0x140600) } else if r < 0.36 { lit(0xFFD84A) } else { lit(0xE8890E) }
    });
    // Los trozos.
    let bits: [(P2, f32, u32); 7] = [([-1.9, 30.9], 0.62, 3), ([-2.5, 29.4], 0.8, 5), ([-1.7, 28.2], 0.5, 8), ([-2.8, 27.3], 0.66, 12), ([-1.8, 25.6], 0.74, 17), ([-2.9, 25.0], 0.46, 21), ([-3.3, 30.7], 0.44, 26)];
    for (i, (c, r, seed)) in bits.into_iter().enumerate() {
        let f = i as f32;
        let at = [c[0], c[1], -H - 0.35];
        let b = m.bone(&format!("lexTrozo{i}"), "lexFunda", at);
        b.moves(own(0) * (c[0] * 1.3 - f * 0.2) + sin(life() * 53.0 + f * 70.0) * 0.1, own(0) * ((c[1] - 27.6) * 1.1) + sin(life() * 71.0 + f * 110.0) * 0.14, own(0) * (-1.6 - (f * 1.9).sin() * 1.4));
        b.rotates(own(0) * (90.0 - f * 31.0) + sin(life() * 47.0 + f * 60.0) * 7.0, own(0) * (f * 44.0 - 120.0) + sin(life() * 39.0 + f * 90.0) * 9.0, own(0) * 60.0);
        let line: Vec<P2> = (0..5).map(|j| { let (s, q) = ((j as f32 + chance(j, 3, seed) * 0.7) / 5.0 * TAU).sin_cos(); let r = r * (0.62 + chance(j, 7, seed) * 0.5); [q * r, s * r] }).collect();
        cutout(b, at, [0.0; 3], [[-r * 1.2, -r * 1.2], [r * 1.2, r * 1.2]], 0.0, 0.2, PX, move |p, _| if inside(&line, p) { CHALK.at(0.78 + p[1] * 0.2) } else { CLEAR });
    }
    glint(&mut m, "lexBrillo", "lexFunda", [2.45, 27.55, -5.0], 3.2, 0xFFC23A, arc(&c, 0.12, 0.18, 0.22, 0.34) * C.now());
    m
}

// --- espiral ---

const EYEHOLE: P2 = [-2.0, 27.55];
fn whirl(p: P2) -> Rgba {
    let edge = 1.0 - (p[0].abs() / 8.6).powf(2.6) - ((p[1] - 27.95).abs() / 4.98).powi(4);
    if edge < 0.0 || p[1] > SPAN[1] || p[1] < SPAN[0] {
        // La correa.
        return if p[0].abs() > 7.6 && (27.2..28.5).contains(&p[1]) { HIDEBLACK.at(if (p[1] - 27.85).abs() > 0.5 { 0.62 } else { 0.4 }) } else { CLEAR };
    }
    let v = [p[0] - EYEHOLE[0], p[1] - EYEHOLE[1]];
    let r = v[0].hypot(v[1]);
    if r < 0.66 {
        return rgb(0x050304);
    }
    // Ocho surcos que nacen en el ojo y se abren.
    let turn = (v[1].atan2(v[0]) / TAU * 8.0 - (r / 0.6).ln() * 2.1).rem_euclid(1.0);
    let apart = turn.min(1.0 - turn) * r / 2.46;
    if apart < 0.05 + r * 0.008 || r < 0.78 || edge < 0.035 {
        return SWIRL.at(0.0);
    }
    SWIRL.at(0.36 + turn * 0.42 + (p[1] - 28.0) * 0.018 + (chance((p[0] * PX) as i32, (p[1] * PX) as i32, 5) - 0.5) * 0.03)
}
/// Abombada, con los surcos hundidos y el agujero del ojo.
fn whirled(p: P2) -> f32 {
    let edge = 1.0 - (p[0].abs() / 8.6).powf(2.6) - ((p[1] - 27.95).abs() / 4.98).powi(4);
    if p[1] > SPAN[1] || p[1] < SPAN[0] {
        return 0.0;
    }
    if edge < 0.0 {
        return if p[0].abs() > 7.6 && (27.2..28.5).contains(&p[1]) { 0.25 } else { 0.0 };
    }
    let r = (p[0] - EYEHOLE[0]).hypot(p[1] - EYEHOLE[1]);
    if r < 0.66 {
        return 0.0;
    }
    let turn = ((p[1] - EYEHOLE[1]).atan2(p[0] - EYEHOLE[0]) / TAU * 8.0 - (r / 0.6).ln() * 2.1).rem_euclid(1.0);
    let groove = if turn.min(1.0 - turn) * r / 2.46 < 0.14 && r > 1.1 { 0.25 } else { 0.0 };
    // Tres alturas: el borde, la cara y el centro.
    let high = if edge < 0.12 { 0.25 } else if r < 2.3 { 0.75 } else { 0.5 };
    high - groove
}
/// Máscara espiral: naranja, con todos los surcos girando hacia el único ojo. A ratos el ojo
/// tuerce el aire a su alrededor.
pub fn spiral() -> Model {
    let mut m = base("head-spiral", 5.0);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.06, 0.3, 0.7, 0.94) * C.now()));
    m.before.push(C.set(1, rise(&c, 0.05, 0.95)));
    let b = snug(&mut m);
    shell(b, |p, _| whirl(p));
    relief(b, whirled, whirl);
    // El iris rojo con sus tres comas, que giran.
    let at = [EYEHOLE[0], EYEHOLE[1], -H];
    let b = m.bone("lexIris", "lexFunda", at);
    b.rotates("", "", life() * -40.0 - rest(own(1) * 2.0 + 0.003, 1.0) * C.now() * 360.0);
    decal(b, EYEHOLE, [0.5, 0.5], 0.04, |[x, y], _| {
        let (r, a) = (x.hypot(y), (y.atan2(x) / TAU * 3.0).rem_euclid(1.0));
        let comma = (r - 0.29).abs() < 0.075 && a < 0.42;
        if r > 0.48 { CLEAR } else if r < 0.1 || comma || r > 0.42 { rgb(0x120103) } else { lit(0xE8141E) }
    });
    // El remolino.
    for (i, (half, speed)) in [(3.4f32, -260.0f32), (2.2, -410.0)].into_iter().enumerate() {
        let b = m.bone(&format!("lexRemolino{i}"), "lexFunda", at);
        b.moves("", "", own(0) * -(0.5 + i as f32 * 0.5)).rotates("", "", life() * speed).scales(grown(own(0) * (0.92 + sin(life() * 140.0 + i as f32 * 90.0) * 0.08)));
        crate::hands::sheet(b, at, [0.0; 3], [half, half], 0.02, move |[x, y], _| {
            let r = x.hypot(y) / half;
            let turn = (y.atan2(x) / TAU * 3.0 - (r * 6.0).ln().max(0.0) * 1.7).rem_euclid(1.0);
            let thick = 0.24 * (1.0 - r) + 0.05;
            if r > 0.98 || r < 0.12 || turn.min(1.0 - turn) > thick { CLEAR } else if turn.min(1.0 - turn) < thick * 0.4 { lit(0xF4F6FF) } else { lit(0x8C93B8) }
        });
    }
    m
}

// --- la de piedra ---

const VISAGE: &[P2] = &[[0.0, 32.6], [3.6, 32.6], [4.6, 32.1], [6.6, 31.2], [7.6, 28.8], [7.3, 26.2], [6.1, 24.3], [4.57, 23.4], [0.0, 23.4]];
const STONES: &[Shape] = &[
    shape(VISAGE, STONE, 0.6).swell(0.5, 0.3).rough(0.13).dome(0.25, 0.5, 0.5),
    // El surco de la frente, las sienes y los carrillos.
    shape(&[[0.9, 32.0], [2.8, 32.1], [3.6, 31.0], [2.2, 30.4], [1.0, 30.9]], STONE, 0.7).swell(0.5, 0.22).rough(0.12).dome(0.62, 0.75, 0.6),
    shape(&[[4.7, 28.7], [6.3, 29.3], [6.9, 28.0], [5.9, 26.6], [4.7, 27.2]], STONE, 0.42).swell(0.5, -0.26).rough(0.1).up(0.25),
    shape(&[[1.5, 26.9], [3.6, 27.1], [4.3, 26.3], [3.2, 25.2], [2.0, 25.6]], STONE, 0.66).swell(0.5, 0.3).rough(0.1).dome(0.62, 1.0, 0.7),
    // Ceja, ojo y párpado.
    shape(&[[0.35, 28.6], [1.5, 28.55], [3.2, 29.1], [4.45, 28.8], [4.3, 28.2], [3.3, 28.4], [1.5, 28.0], [0.5, 28.0]], STONE, 0.72).swell(0.3, 0.4).rough(0.08).dome(1.0, 1.25, 1.2),
    shape(&[[0.75, 27.3], [1.5, 28.0], [3.3, 28.35], [4.0, 27.9], [3.2, 27.0], [1.7, 26.85]], STONE, 0.34).swell(0.3, -0.2).rough(0.05).up(0.5),
    shape(&[[0.95, 27.45], [1.6, 27.85], [3.2, 28.05], [3.7, 27.75], [2.9, 27.3], [1.7, 27.15]], INK, 0.0).rough(0.0).up(0.0),
    shape(&[[0.0, 28.6], [0.42, 28.3], [0.62, 27.0], [1.05, 26.35], [0.75, 26.0], [0.0, 25.95]], STONE, 0.76).swell(0.4, 0.34).rough(0.08).dome(0.75, 1.5, 1.5),
    // La boca entreabierta, con sus dos colmillos.
    shape(&[[0.0, 25.75], [1.0, 25.75], [2.1, 25.25], [1.5, 24.4], [0.7, 24.05], [0.0, 24.0]], STONE, 0.7).swell(0.26, 0.4).rough(0.08).up(1.0),
    shape(&[[0.0, 25.4], [0.9, 25.42], [1.65, 25.15], [1.1, 24.65], [0.0, 24.5]], INK, 0.0).rough(0.0).up(0.25),
    shape(&[[0.62, 25.42], [1.12, 25.36], [0.86, 24.62]], ENAMEL, 0.86).rough(0.0).up(1.0),
];
/// Lo cerca que cae la raja más próxima: la del medio y las de los lados, que son distintas.
fn cracks(p: P2) -> f32 {
    let cracks: [&[P2]; 6] = [
        &[[0.25, 32.6], [0.05, 31.4], [0.4, 30.4], [0.1, 29.3], [0.3, 28.6]],
        &[[0.05, 31.4], [-1.2, 31.0], [-1.9, 30.0]],
        &[[-4.6, 30.4], [-3.4, 30.0], [-2.9, 29.2]],
        &[[3.2, 26.6], [3.9, 25.6], [3.5, 24.6], [4.2, 23.4]],
        &[[-2.2, 26.4], [-3.2, 25.6], [-3.0, 24.4]],
        &[[7.4, 29.4], [6.0, 29.9], [5.4, 31.0]],
    ];
    cracks.iter().map(|l| near(l, p).0).fold(9.0f32, f32::min)
}
fn chiselled(p: P2) -> f32 {
    if p[1] < SPAN[0] {
        return 0.0;
    }
    if !inside(VISAGE, [p[0].abs(), p[1]]) {
        return if p[1] <= SPAN[1] && p[0].abs() > 7.0 && (27.6..28.7).contains(&p[1]) { 0.25 } else { 0.0 };
    }
    let high = raised(STONES, p, true);
    if cracks(p) < 0.14 { (high - 0.25).max(0.0) } else { high }
}
fn stony(p: P2) -> Rgba {
    if p[1] < SPAN[0] || !inside(VISAGE, [p[0].abs(), p[1]]) {
        return if p[1] <= SPAN[1] && p[0].abs() > 7.0 && (27.6..28.7).contains(&p[1]) { LEATHER.at(0.4) } else { CLEAR };
    }
    let d = cracks(p);
    if d < 0.075 { STONE.at(0.0) } else { lighter(drawn(STONES, p, true), if d < 0.2 { -0.16 } else { 0.0 }) }
}
/// Máscara de piedra: gris y agrietada, con dos colmillos. A ratos le salen por detrás las
/// púas de hueso y se cierran sobre la cabeza.
pub fn stone() -> Model {
    let mut m = base("head-stone", 5.2);
    let c = C.turn();
    // 0: las púas; 1: la luz de los ojos.
    m.before.push(C.set(0, keys(&c, &[(0.12, 0.0), (0.2, 1.08), (0.24, 1.0), (0.78, 1.0), (0.92, 0.0)]) * C.now()));
    m.before.push(C.set(1, arc(&c, 0.04, 0.16, 0.8, 0.96) * C.now()));
    let b = snug(&mut m);
    shell(b, |p, _| stony(p));
    relief(b, chiselled, stony);
    for (k, side) in SIDES {
        let b = m.bone(&format!("lexOjo{side}"), "lexFunda", [k * 2.3, 27.6, -H]);
        b.scales(grown(own(1)));
        decal(b, [k * 2.3, 27.6], [1.5, 0.6], 0.03, move |[x, y], _| {
            let q = [x * k + 2.3, y + 27.6];
            if inside(&[[1.1, 27.47], [1.7, 27.76], [3.1, 27.95], [3.5, 27.74], [2.8, 27.38], [1.7, 27.25]], q) { GORE.glow(0.98 - (q[0] - 2.2).abs() * 0.5) } else { CLEAR }
        });
        // Cuatro púas por lado: salen del borde y se curvan hacia la nuca.
        for i in 0..4 {
            let f = i as f32;
            let (y0, up) = (31.2 - f * 1.9, 1.0 - f * 0.72);
            let root = [k * 4.5, y0, -2.2];
            let b = m.bone(&format!("lexPua{side}{i}"), "lexFunda", root);
            b.motion.scale = [grown(own(0)).to_string(), grown(own(0)).to_string(), grown(own(0)).to_string()];
            b.rotates("", own(0) * 0.0 + (1.0 - own(0)) * (k * -40.0), "");
            let line = curve(&[root, [k * 6.6, y0 + up * 1.4, -1.6], [k * 7.6, y0 + up * 2.6, 1.2], [k * 6.4, y0 + up * 3.0, 4.2], [k * 4.2, y0 + up * 2.6, 5.6]], 9);
            let n = line.len() as f32 - 1.0;
            let line: Vec<(V3, f32)> = line.into_iter().enumerate().map(|(j, p)| (p, 0.36 * (1.0 - j as f32 / n).powf(0.7))).collect();
            tube(b, &line, UP, 5, |turn, d, _, _| STONE.at(0.62 + ((turn - 0.1) * TAU).cos() * 0.22 + (d * 1.3).sin() * 0.05));
        }
    }
    m
}

// --- la venda ---

/// Venda negra: una tira de tela que tapa los ojos. A ratos se le ve brillar la mirada
/// azul por debajo.
pub fn blindfold() -> Model {
    let mut m = base("head-blindfold", 4.6);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.08, 0.3, 0.72, 0.94) * C.now()));
    // Va a la altura de los ojos de cada uno.
    let b = snug(&mut m).moves("", sight(), "");
    // Pliegues largos que van a morir al nudo de la nuca.
    let folds = |[x, y]: P2| -> Option<[f32; 3]> {
        let low = 26.7 + (x.abs() / 18.3) * 0.5 + (1.0 - (x.abs() / 1.1).min(1.0)) * 0.35;
        let high = 30.1 - (x.abs() / 18.3) * 0.6;
        let v = (y - low) / (high - low);
        (0.0..=1.0).contains(&v).then(|| [low, high, ((v * 3.4 + (x * 0.42).sin() * 0.32 + cloud(x * 0.35, y * 0.5, 5) * 0.8) * TAU).sin()])
    };
    let tie = move |p: P2| -> Rgba {
        let [x, y] = p;
        let Some([low, high, fold]) = folds(p) else { return CLEAR };
        let brow = (1.0 - ((y - 28.75).abs() / 0.5)).max(0.0) * if x.abs() < 4.4 { 0.16 } else { 0.0 };
        let nose = (1.0 - x.abs() / 0.7).max(0.0) * 0.14;
        HIDEBLACK.at(0.4 + fold * 0.13 + brow + nose + if y > high - 0.16 { 0.24 } else if y < low + 0.14 { -0.2 } else { 0.0 })
    };
    shell(b, move |p, _| tie(p));
    // La tela marca la nariz, las cejas y sus propios pliegues.
    relief(b, move |p| {
        let nose = if p[0].abs() < 0.8 - (p[1] - 27.0).max(0.0) * 0.3 { 0.35 } else { 0.0 };
        let brow = if p[0].abs() < 4.3 && (28.5..29.2).contains(&p[1]) { 0.2 } else { 0.0 };
        folds(p).map_or(0.0, |[_, _, fold]| 0.3 + nose + brow + if fold > 0.1 { 0.25 } else { 0.0 })
    }, tie);
    // El nudo, en la nuca.
    carved(b, &[[17.0, 27.7], [18.25, 27.5], [18.25, 29.3], [17.0, 29.1]], &[[17.3, 27.95], [18.25, 27.8], [18.25, 29.0], [17.3, 28.85]], [0.0, 0.5], |p| HIDEBLACK.at(0.5 + (p[1] - 28.4) * 0.12));
    carved(b, &[[-17.0, 27.7], [-18.25, 27.5], [-18.25, 29.3], [-17.0, 29.1]], &[[-17.3, 27.95], [-18.25, 27.8], [-18.25, 29.0], [-17.3, 28.85]], [0.0, 0.5], |p| HIDEBLACK.at(0.5 + (p[1] - 28.4) * 0.12));
    for (k, side) in SIDES {
        let at = [k * 2.05, 27.95, -H];
        let b = m.bone(&format!("lexMirada{side}"), "lexFunda", at);
        b.motion.scale = [grown(own(0)).to_string(), grown(own(0) * (0.92 + buzz(500.0, 0.0) * 0.08)).to_string(), String::new()];
        decal(b, [at[0], at[1]], [1.7, 0.95], 0.04, move |[x, y], _| {
            let (r, eye) = (x.hypot(y), 0.72 * (1.0 - (x / 1.55).powi(2)) + x * k * 0.12);
            // Se cuela entre los hilos: una fila sí y otra no.
            let thread = ((y + 28.0) * PX).floor() as i32 % 2 == 0;
            if y.abs() > eye || (thread && r > 0.62) { CLEAR } else if r < 0.16 { lit(0x0B2A6A) } else if r < 0.6 { let ray = ((y.atan2(x) / TAU * 9.0).rem_euclid(1.0) - 0.5).abs(); if ray < 0.2 { lit(0xF2FDFF) } else { lit(0x3FC4FF) } } else { lit(0x1B6FE0) }
        });
    }
    m
}
