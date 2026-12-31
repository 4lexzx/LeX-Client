//! Las alas pequeñas, como las de una cría: nacen en los omóplatos, asoman por los
//! lados de los brazos y ni tapan la capa ni pasan de la cabeza. Están hechas con las
//! mismas piezas que las grandes, más finas.

use super::*;
use crate::dance::small as moves;

// --- de piel ---

/// Cría de dragón: recogida en media luna, con la garra a la altura del hombro.
const PUP: Frame = Frame {
    elbow: [3.0, 1.4],
    wrist: [5.6, 3.8],
    thumb: &[[5.6, 3.8], [6.2, 5.0], [6.0, 6.0], [5.3, 6.6]],
    fingers: [
        &[[5.6, 3.8], [8.0, 2.6], [8.8, -0.2], [8.0, -3.2], [6.2, -5.6], [4.2, -6.8]],
        &[[5.6, 3.8], [6.0, 1.4], [5.4, -1.2], [4.1, -3.4], [2.7, -4.6]],
        &[[5.6, 3.8], [4.4, 1.6], [3.3, -0.4], [2.3, -2.0], [1.4, -2.8]],
    ],
    fan: [36.0, 21.0, 8.0],
    root: [0.3, -1.4],
    spikes: &[(3, 1.2)],
    size: 0.47,
    dip: 0.3,
};
/// Demonio: de pie, con los dedos separados hacia fuera.
const IMP: Frame = Frame {
    elbow: [2.6, 1.9],
    wrist: [4.7, 5.0],
    thumb: &[[4.7, 5.0], [5.0, 6.1], [4.7, 7.0], [3.9, 7.5]],
    fingers: [
        &[[4.7, 5.0], [7.6, 5.6], [9.7, 3.8], [10.4, 1.0], [9.7, -1.8]],
        &[[4.7, 5.0], [6.7, 2.9], [7.5, 0.2], [7.1, -2.6], [6.0, -4.6]],
        &[[4.7, 5.0], [4.9, 2.2], [4.5, -0.8], [3.5, -3.4], [2.4, -5.0]],
    ],
    fan: [26.0, 15.0, 6.0],
    root: [0.3, -2.4],
    spikes: &[(4, 1.0)],
    size: 0.45,
    dip: 0.34,
};
/// Murciélago: ancha y baja, con el borde en ondas.
const BAT: Frame = Frame {
    elbow: [2.9, 0.5],
    wrist: [5.0, 3.3],
    thumb: &[[5.0, 3.3], [5.3, 4.2], [5.1, 4.9], [4.6, 5.3]],
    fingers: [
        &[[5.0, 3.3], [7.9, 3.5], [10.0, 1.9], [10.8, -1.0]],
        &[[5.0, 3.3], [7.0, 1.4], [7.9, -1.4], [7.6, -4.4]],
        &[[5.0, 3.3], [5.2, 0.6], [4.7, -2.4], [3.9, -5.2]],
    ],
    fan: [30.0, 18.0, 7.0],
    root: [0.3, -2.0],
    spikes: &[],
    size: 0.42,
    dip: 0.55,
};
/// Solo huesos: tres arcos finos que salen y caen por fuera de los brazos.
const RIBS: Frame = Frame {
    elbow: [2.6, 1.3],
    wrist: [4.7, 3.7],
    thumb: &[[4.7, 3.7], [5.3, 4.9], [5.1, 6.0], [4.2, 6.7]],
    fingers: [
        &[[4.7, 3.7], [8.0, 4.4], [10.1, 2.0], [10.1, -1.8], [8.3, -5.0]],
        &[[4.7, 3.7], [7.0, 2.3], [7.8, -0.6], [7.1, -3.6], [5.2, -6.0]],
        &[[4.7, 3.7], [5.1, 1.2], [5.0, -1.6], [4.0, -4.0], [2.6, -5.6]],
    ],
    fan: [24.0, 15.0, 7.0],
    root: [0.3, -2.0],
    spikes: &[(3, 1.0), (6, 0.8)],
    size: 0.46,
    dip: 0.3,
};

const BLACK: Hide = Hide { bone: Ramp([0x0A0A0E, 0x15151B, 0x23232C, 0x353541, 0x505060, 0x7A7A90]), skin: Ramp([0x0D0D13, 0x17171F, 0x22222C, 0x30303D, 0x434354, 0x5D5D72]), claw: Ramp([0x6E6E78, 0x94949F, 0xB8B8C2, 0xD6D6DD, 0xEDEDF1, 0xFFFFFF]), look: Skin::Folds, thick: 0.5 };
const EMBER: Hide = Hide { bone: Ramp([0x120A0A, 0x231213, 0x371C1C, 0x522927, 0x763C30, 0xA5613F]), skin: Ramp([0x170A0A, 0x290F0D, 0x401711, 0x5C2316, 0x7E341D, 0xA64E28]), claw: Ramp([0xA8240A, 0xE84E10, 0xFF8A1F, 0xFFB03B, 0xFFD676, 0xFFF3B0]), look: Skin::Veins(0xFF7A1F), thick: 0.52 };
const RIME: Hide = Hide { bone: Ramp([0x4E93C8, 0x76B7E3, 0xA0D6F5, 0xC8ECFD, 0xE6F8FF, 0xFFFFFF]), skin: Ramp([0x23639E, 0x3682BF, 0x529FDB, 0x79BFF0, 0xA8DDFB, 0xD8F3FF]), claw: Ramp([0xA5DDFA, 0xC8EEFF, 0xE2F8FF, 0xF4FDFF, 0xFFFFFF, 0xFFFFFF]), look: Skin::Folds, thick: 0.5 };
const VENOM: Hide = Hide { bone: Ramp([0x070B08, 0x101812, 0x1B271D, 0x2A3A2B, 0x41563F, 0x64805C]), skin: Ramp([0x081009, 0x0E1C10, 0x162B18, 0x203E22, 0x2F5730, 0x467A42]), claw: Ramp([0x4F8F1E, 0x75BE2A, 0x9BE83E, 0xBEFF66, 0xDEFFA3, 0xF6FFE2]), look: Skin::Veins(0x8CFF3A), thick: 0.5 };
const DEVIL: Hide = Hide { bone: Ramp([0x0D0507, 0x1C0A0D, 0x301216, 0x4A1B20, 0x6D2A2D, 0x99433F]), skin: Ramp([0x24060A, 0x4A0A10, 0x7D1118, 0xB01C20, 0xDC352C, 0xFF6B45]), claw: Ramp([0x5E5150, 0x857673, 0xAC9C97, 0xD2C5BF, 0xF6EEEA, 0xFFFFFF]), look: Skin::Torn(0.5), thick: 0.44 };
const DUSK: Hide = Hide { bone: Ramp([0x130D14, 0x21171F, 0x33242E, 0x4A3540, 0x6B4E59, 0x957480]), skin: Ramp([0x1D1019, 0x301A28, 0x472637, 0x613448, 0x81475C, 0xA66476]), claw: Ramp([0x7A6A66, 0x9C8B85, 0xBEADA6, 0xDACBC4, 0xF0E6E0, 0xFFFFFF]), look: Skin::Folds, thick: 0.42 };
const OLD: Hide = Hide { bone: BONE, skin: BONE, claw: Ramp([0x3A3329, 0x5B5140, 0x877A60, 0xB0A283, 0xD2C6A6, 0xEAE1C8]), look: Skin::Bare, thick: 0.44 };
const GLASS: Hide = Hide { bone: COAL, skin: Ramp([0x05060B, 0x090B13, 0x0F121D, 0x171B2A, 0x222839, 0x343C52]), claw: COAL, look: Skin::Neon, thick: 0.36 };

pub(super) fn coal() -> Model {
    membrane_wing(&PUP, BLACK, &moves::coal)
}
pub(super) fn ember() -> Model {
    shed::sparkling(membrane_wing(&PUP, EMBER, &moves::ember), &PUP)
}
pub(super) fn rime() -> Model {
    shed::snowy(membrane_wing(&PUP, RIME, &moves::rime), &PUP, RIME.thick, [0.08, 0.5], 10)
}
pub(super) fn venom() -> Model {
    membrane_wing(&PUP, VENOM, &moves::venom)
}
pub(super) fn imp() -> Model {
    membrane_wing(&IMP, DEVIL, &moves::imp)
}
pub(super) fn bat() -> Model {
    membrane_wing(&BAT, DUSK, &moves::bat)
}
pub(super) fn ribs() -> Model {
    membrane_wing(&RIBS, OLD, &moves::ribs)
}
pub(super) fn neon() -> Model {
    membrane_wing(&IMP, GLASS, &moves::neon)
}

// --- de plumas ---

/// Negras con el brillo azul del cuervo, y anchas: a este tamaño, las finas parecen púas.
const CROW: Plume = Plume { base: 0.4, rag: 0.4, sharp: false, ..RAVEN };
const HAWK: Plume = Plume { body: Ramp([0x2B1A0E, 0x4A2E18, 0x74492A, 0xA06C41, 0xC9965F, 0xE9C491]), tip: Ramp([0x1C110A, 0x2E1C10, 0x482C1A, 0x68452B, 0x8C6242, 0xB38A63]), turn: 0.82, lit: 2.0, base: 0.62, rag: 0.5, flame: 0.0, rainbow: false, sharp: false, bars: 0.55 };
const SOUL: Plume = Plume { body: Ramp([0x063844, 0x0A5E70, 0x0F8CA0, 0x1FBFCB, 0x5CE6E6, 0xB4FFF8]), tip: Ramp([0x14A3B4, 0x25C6D0, 0x4FE3E3, 0x8DF6F0, 0xC8FFFA, 0xFFFFFF]), turn: 0.52, lit: 0.26, base: 0.5, rag: 0.4, flame: 1.0, rainbow: false, sharp: true, bars: 0.0 };

pub(super) fn crow() -> Model {
    feather_wing(Fan { angles: [42.0, -68.0], long: [13.0, 15.5, 11.0], count: 6, wide: 5.6, second: [10.5, 8.0], raise: 0.6, size: 0.44 }, CROW, CROW, Shade::new(RAVEN.body).base(0.5), &moves::crow)
}
pub(super) fn hawk() -> Model {
    feather_wing(Fan { angles: [16.0, -78.0], long: [10.0, 13.5, 11.0], count: 6, wide: 5.8, second: [11.5, 8.5], raise: -0.4, size: 0.46 }, HAWK, HAWK, Shade::new(HAWK.body).base(0.5), &moves::hawk)
}
pub(super) fn soul() -> Model {
    feather_wing(Fan { angles: [50.0, -72.0], long: [12.0, 15.0, 11.0], count: 6, wide: 5.6, second: [10.5, 8.5], raise: 0.2, size: 0.45 }, SOUL, SOUL, Shade::new(SOUL.body).base(0.3), &moves::soul)
}

// --- sueltas ---

/// Dos puntas: corta hacia dentro y larga hacia fuera.
const SPLINTER: &[(f32, f32, f32)] = &[(0.0, 0.12, 0.34), (0.1, 0.24, 0.68), (0.22, 0.6, 1.0), (0.58, 0.72, 0.78), (0.7, 0.84, 0.52), (0.82, 0.93, 0.32), (0.91, 1.0, 0.16)];

/// Esquirlas que flotan en abanico, cada una por su lado.
pub(super) fn shards() -> Model {
    const RUBY: Ramp = Ramp([0x4A0612, 0x7E0D20, 0xB81A30, 0xE8394A, 0xFF7C80, 0xFFE3DE]);
    // Hacia dónde, a qué distancia, y lo largas y anchas que son.
    let set = [(62.0, 2.6, 4.4, 1.4), (35.0, 3.0, 5.6, 1.8), (7.0, 3.2, 6.0, 1.9), (-21.0, 3.0, 5.4, 1.7), (-51.0, 2.6, 4.4, 1.4)];
    pair(|m, k, side| {
        let w = moves::shards(k);
        let plane = Plane { at: blade_bone(k), side: k };
        let root = format!("lexAlaHombro{side}");
        let b = shoulder(m, k, &root, plane.at, &w);
        prism(&plane, b, [0.2, -1.1], 90.0, 2.6, 1.2, 0.2, &facets(RUBY, plane.at, 2.6), SPLINTER);
        for (i, (angle, far, long, wide)) in set.into_iter().enumerate() {
            let from = polar([0.0, 0.0], angle, far);
            let to = Place { angle, fan: 22.0, shut: (angle + 51.0) * 0.85, soft: 0.6, aimed: true };
            let b = piece(m, &format!("lexAlaEsquirla{i}{side}"), &root, plane.point(from), Piece { i, n: set.len(), k }, to, &w);
            prism(&plane, b, from, 0.0, long, wide, (i % 2) as f32 * 0.8 - 0.4, &facets(RUBY, plane.point(from), long), SPLINTER);
        }
    })
}

/// Un kunái: argolla, mango vendado y hoja en rombo con el nervio en medio. Un
/// brillo recorre el filo.
fn kunai(p: P2, long: f32, time: f32) -> Rgba {
    const METAL: Ramp = Ramp([0x12151C, 0x252B37, 0x3F4857, 0x667186, 0x9FACC1, 0xF0F5FC]);
    let px = 1.0 / DENSITY;
    let (y, over) = (p[1].abs(), p[1] > 0.0);
    if p[0] < 1.7 {
        let far = len(sub(p, [0.85, 0.0]));
        return if (0.42..0.95).contains(&far) { METAL.at(if over { 0.8 } else { 0.42 }) } else { CLEAR };
    }
    if p[0] < 3.6 {
        // Las vueltas de la venda, en diagonal.
        let turn = ((p[0] - p[1]) * DENSITY).floor() as i32;
        return if y < 0.55 { RED.at(if turn.rem_euclid(3) == 0 { 0.2 } else if over { 0.74 } else { 0.5 }) } else { CLEAR };
    }
    let t = (p[0] - 3.6) / (long - 3.6);
    let half = 1.35 * if t < 0.2 { 0.4 + t * 3.0 } else { (1.0 - t) / 0.8 };
    if !(0.0..1.0).contains(&t) || y > half.max(px * 0.55) {
        return CLEAR;
    }
    let shine = (time * 1.6 - t).abs() < 0.09;
    if y < px * 0.55 {
        METAL.at(0.16)
    } else if half - y < px * 1.1 {
        if shine { lit(0xFFFFFF) } else { METAL.at(if over { 0.96 } else { 0.7 }) }
    } else {
        METAL.at(if over { 0.62 } else { 0.36 })
    }
}
pub(super) fn kunais() -> Model {
    const LONG: f32 = 23.0 / DENSITY;
    let set = [57.0, 25.0, -7.0, -39.0];
    pair(|m, k, side| {
        let w = moves::kunais(k);
        let plane = Plane { at: blade_bone(k), side: k };
        let root = format!("lexAlaHombro{side}");
        shoulder(m, k, &root, plane.at, &w);
        for (i, angle) in set.into_iter().enumerate() {
            let from = polar([0.9, 0.0], angle, 1.3);
            let to = Place { angle, fan: 24.0 - i as f32 * 6.0, shut: angle + 39.0, soft: 0.5, aimed: true };
            let b = piece(m, &format!("lexAlaKunai{i}{side}"), &root, plane.point(from), Piece { i, n: set.len(), k }, to, &w);
            plane.tilted(b, from, 0.0, 0.0, 0.6 - i as f32 * 0.4, |l, b| {
                l.plate(b, [0.0, -1.5], [LONG, 1.5], 0.0, 0.5, DENSITY, |p, time| kunai(p, LONG, time));
            });
        }
    })
}

pub(super) fn spark() -> Model {
    bolts(0xFFFFFF, 0xFFE25A, 0xFF9D1F, 0.46, &moves::spark)
}
