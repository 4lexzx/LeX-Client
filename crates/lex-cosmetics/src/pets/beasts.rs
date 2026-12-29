//! Las de cuatro patas: la bestia de obsidiana, el triceratops, que va en el hombro,
//! y el cancerbero.

use super::brain::{Act, Nature, Star};
use super::kit::*;
use super::rig::*;
use super::{Pet, moving, pet, shines, temper};
use crate::model::{Bone, Face, Model, Paint, Spot, V3};
use crate::paint::{RED, Ramp, brush, chance, cloud, lit, rgb};

const CHARCOAL: Ramp = Ramp([0x0F0F10, 0x181819, 0x232325, 0x313134, 0x4B4B50, 0x9C9CA4]);
const GRANITE: Ramp = Ramp([0x4A4B4F, 0x6B6C71, 0x8D8E93, 0xABACB0, 0xC9CACD, 0xF2F2F4]);
const SOOT: Ramp = Ramp([0x08080A, 0x101013, 0x1A1A1E, 0x27272D, 0x40404A, 0x8D8D9C]);
const TOOTH: Ramp = Ramp([0x8D8676, 0xB4AD9B, 0xD3CDBC, 0xE8E4D7, 0xF6F4EC, 0xFFFFFF]);
const SOUL: Ramp = Ramp([0x044A52, 0x08808A, 0x12BCC0, 0x4AEAE0, 0xAEFFF4, 0xFFFFFF]);

// --- la bestia de obsidiana ---

const KILN: Beast = Beast {
    core: [0.0, 7.2],
    front: [4.4, 6.2],
    hind: [-4.8, 6.0],
    waist: [-1.4, 7.2],
    wide: [3.2, 2.9],
    fore: [2.9, 2.5],
    back: [2.9, 2.4],
    ankle: 1.2,
    belly: 3.2,
    stout: 1.5,
    sole: 3.2,
    chin: [17.4, 5.8, 2.0],
    neck: [[4.8, 8.8], [6.0, 9.0], [7.2, 9.1], [8.4, 9.1]],
    jaw: [10.0, 7.9],
    tail: [-7.4, 7.6],
    link: 2.0,
    rise: [-10.0, -4.0, 9.0],
    wag: 1.2,
    size: 1.04,
    ..PLAIN
};
const SLATE: Ramp = Ramp([0x100E1A, 0x1C1A2C, 0x2C2941, 0x403B5A, 0x625C7E, 0x928CAE]);
const VEIL: Ramp = Ramp([0x1C1A2C, 0x2C2941, 0x454060, 0x5C5678, 0x787296, 0xA39DBE]);

/// Una vuelta de placas sobre el lomo, montadas hacia atrás y con la punta clara.
fn scutes(c: &mut Bone, at: V3, r: [f32; 2], angles: &[f32], plate: V3, tip: f32, seed: u32) {
    for (j, &a) in angles.iter().enumerate() {
        let (n, (s, k), (st, ct)) = (seed + j as u32 * 3, a.to_radians().sin_cos(), tip.to_radians().sin_cos());
        let long = plate[2] * (0.9 + 0.24 * chance(j as i32, 5, seed));
        let p = [at[0] + s * r[0], at[1] + k * r[1], at[2]];
        tilted(c, p, [plate[0], plate[1], long], [tip, 0.0, -a], &stone(SLATE, n, 0.04));
        let far = long * 0.6;
        tilted(c, [p[0] + s * st * far, p[1] + k * st * far, p[2] + ct * far], [plate[0] * 0.5, plate[1] * 0.84, long * 0.42], [tip, 0.0, -a], &slab_by(SLATE, n + 1, 0.4, 0.26));
    }
}

fn obsidian() -> Model {
    let mut m = skeleton(&KILN);
    let rock = |seed: u32, light: f32| stone(SLATE, seed, light);
    let (dark, pale) = (slab_by(SLATE, 3, 0.2, -0.14), |seed: u32| slab_by(SLATE, seed, 0.3, 0.32));

    // Tronco ancho y bajo, con joroba.
    let c = of(&mut m, "petCuerpo");
    c.block([0.0, 7.6, -2.2], [8.0, 6.4, 8.6], &rock(11, 0.0));
    c.block([0.0, 6.6, -6.7], [6.2, 4.8, 1.3], &rock(12, -0.02));
    c.block([0.0, 4.15, -2.0], [5.4, 0.9, 7.6], &dark);
    c.block([0.0, 11.2, -3.6], [5.6, 1.7, 6.2], &rock(14, 0.04));
    scutes(c, [0.0, 7.7, -5.0], [3.9, 4.2], &[-84.0, -50.0, -17.0, 17.0, 50.0, 84.0], [2.7, 0.8, 3.8], 20.0, 21);
    scutes(c, [0.0, 7.8, -2.4], [4.2, 4.6], &[-66.0, -33.0, 0.0, 33.0, 66.0], [2.8, 0.8, 4.0], 17.0, 41);
    scutes(c, [0.0, 7.7, 0.2], [4.0, 4.2], &[-50.0, -17.0, 17.0, 50.0], [2.8, 0.8, 4.0], 14.0, 61);
    let c = of(&mut m, "petLomo");
    c.block([0.0, 7.3, 4.0], [7.0, 5.8, 7.0], &rock(31, 0.0));
    c.block([0.0, 4.2, 3.6], [4.8, 0.8, 6.0], &dark);
    scutes(c, [0.0, 7.4, 2.9], [3.7, 3.7], &[-66.0, -33.0, 0.0, 33.0, 66.0], [2.7, 0.8, 3.9], 13.0, 81);
    scutes(c, [0.0, 7.4, 5.3], [3.5, 3.4], &[-50.0, -17.0, 17.0, 50.0], [2.6, 0.8, 3.7], 9.0, 101);
    scutes(c, [0.0, 7.4, 7.3], [2.8, 2.8], &[-66.0, -33.0, 0.0, 33.0, 66.0], [2.0, 0.8, 3.2], 6.0, 121);

    let arm = Limb { thigh: [3.2, 3.9], shin: [2.8, 3.0], paw: [3.7, 1.5, 4.2], claws: 3, nail: [0.75, 1.0, 1.9] };
    limbs(&mut m, &KILN, [arm, Limb { thigh: [3.1, 4.3], shin: [2.5, 2.7], paw: [3.4, 1.5, 3.9], ..arm }], &rock(141, 0.02), &rock(143, 0.06), &pale(5));
    for (i, (name, k)) in LEGS.into_iter().enumerate() {
        // Un codo de placas y una esquirla que asoma por detrás.
        let (hip, p) = (joint(&m, &format!("petMuslo{name}")), joint(&m, &format!("petPata{name}")));
        tilted(of(&mut m, &format!("petMuslo{name}")), [hip[0] + 1.6 * k, hip[1] - 0.7, hip[2] + 0.2], [0.9, 3.2, 3.4], [0.0, 0.0, 7.0 * k], &rock(145 + i as u32, 0.1));
        let c = of(&mut m, &format!("petPata{name}"));
        c.block([p[0] + 0.2 * k, p[1] - 0.3, p[2] - 1.4], [2.4, 1.9, 0.9], &rock(149, 0.12));
        tilted(c, [p[0], p[1] - 0.5, p[2] + 1.7], [1.3, 2.4, 0.8], [-28.0, 0.0, 0.0], &pale(151));
    }

    // La cola, gorda, y en la punta una mano de esquirlas.
    tail_blocks(&mut m, &KILN, [4.7, 4.3, 3.9, 3.4, 3.0, 2.6, 2.2, 1.8], 0.9, |i| rock(161 + i as u32, if i % 2 == 0 { 0.06 } else { 0.0 }));
    for i in 0..6 {
        let at = link(&KILN, i as f32 + 0.5);
        let w = 4.7 - i as f32 * 0.46;
        let c = of(&mut m, &format!("petCola{i}"));
        tilted(c, [0.0, at[1] + w * 0.48, at[2] + 0.4], [w * 0.62, 0.7, 2.5], [15.0, 0.0, 0.0], &rock(171 + i as u32, 0.12));
        pair(c, [w * 0.46, at[1] + w * 0.2, at[2] + 0.4], [w * 0.4, 0.7, 2.3], [15.0, 0.0, -58.0], &rock(181 + i as u32, 0.1));
    }
    let end = link(&KILN, 7.6);
    let c = of(&mut m, "petCola7");
    for (i, (a, open, long)) in [(0.0, 0.34, 4.6), (52.0, 0.5, 4.0), (104.0, 0.42, 3.6), (156.0, 0.5, 3.2), (208.0, 0.42, 3.8), (260.0, 0.5, 4.2), (312.0, 0.36, 4.4)].into_iter().enumerate() {
        let (s, k) = f32::to_radians(a).sin_cos();
        let at = |u: f32| [s * (0.5 + open * long * u), end[1] + k * (0.5 + open * long * u * 0.8), end[2] + long * u];
        bar(c, at(0.0), at(0.5), 0.95, 0.95, 0.3, &rock(191 + i as u32, 0.1));
        bar(c, at(0.5), at(1.0), 0.62, 0.62, 0.1, &pale(195 + i as u32));
    }

    // Cuello corto y grueso, con su melena de placas.
    for i in 0..3 {
        let p = mid(KILN.neck[i]);
        let c = of(&mut m, &format!("petCuello{i}"));
        c.block([0.0, p[1] - 0.2, p[2] - 0.5], [6.0 - i as f32 * 0.25, 5.6 - i as f32 * 0.25, 2.4], &rock(201 + i as u32, 0.0));
        let row: &[f32] = if i % 2 == 0 { &[-96.0, -62.0, -28.0, 28.0, 62.0, 96.0] } else { &[-78.0, -40.0, 0.0, 40.0, 78.0] };
        scutes(c, [0.0, p[1] - 0.2, p[2] - 0.6], [2.9, 2.8], row, [2.4, 0.75, 3.3], 25.0, 211 + i as u32 * 20);
    }
    // Cabeza de oso con hocico de dragón, llevada por delante.
    let c = of(&mut m, "petCabeza");
    c.block([0.0, 9.7, -10.6], [6.6, 5.2, 5.0], &rock(271, 0.02));
    c.block([0.0, 12.0, -10.4], [5.0, 1.0, 4.8], &rock(272, 0.08));
    c.block([0.0, 8.8, -14.4], [4.6, 3.0, 4.2], &rock(273, 0.04));
    tilted(c, [0.0, 10.5, -13.9], [3.0, 0.9, 4.4], [9.0, 0.0, 0.0], &rock(274, 0.14));
    c.block([0.0, 9.7, -16.5], [2.9, 1.5, 0.8], &pale(275));
    pair(c, [0.75, 9.8, -16.95], [0.7, 0.6, 0.12], [0.0, 0.0, 12.0], &dot(rgb(0x08070E)));
    pair(c, [3.3, 8.8, -10.2], [1.0, 3.8, 3.8], [0.0, -8.0, 7.0], &rock(276, 0.06));
    // Cejas y pómulos que se echan hacia atrás como cuernos.
    pair(c, [2.35, 11.7, -12.7], [3.0, 1.0, 2.6], [10.0, 0.0, -17.0], &rock(277, 0.12));
    for k in [1.0, -1.0] {
        bar(c, flip([2.6, 11.9, -9.6], k), flip([3.7, 13.4, -6.9], k), 1.7, 1.5, 0.3, &rock(278, 0.08));
        bar(c, flip([3.6, 13.2, -7.2], k), flip([4.2, 13.6, -5.0], k), 1.0, 0.9, 0.1, &pale(279));
        bar(c, flip([3.4, 9.0, -9.0], k), flip([4.9, 9.4, -6.6], k), 1.4, 1.3, 0.2, &rock(280, 0.08));
        c.block([1.85 * k, 6.9, -15.5], [0.7, 1.4, 0.7], &pale(281));
        teeth(c, [2.05 * k, 7.2, -12.9], [2.05 * k, 7.2, -14.7], 3, 0.8, 0.5, -1.0, &pale(283));
    }
    let eye = brush(|s| lit(if s.y == 0 { 0xE4DCFF } else { 0x9C8CFF }));
    stare(&mut m, "", [2.2, 10.75, -13.15], [1.7, 0.95, 0.4], [0.0, 0.0, -17.0], &eye, &dark);
    let c = of(&mut m, "petBoca");
    c.block([0.0, 6.9, -13.4], [3.9, 1.3, 5.6], &rock(285, 0.0));
    c.block([0.0, 7.56, -13.2], [3.0, 0.16, 4.8], &dot(rgb(0x2A1230)));
    for k in [1.0, -1.0] {
        c.block([1.55 * k, 7.9, -15.6], [0.6, 1.1, 0.6], &pale(287));
        bar(c, flip([1.6, 6.7, -11.4], k), flip([2.6, 5.9, -9.2], k), 1.0, 0.9, 0.1, &rock(288, 0.1));
    }

    // Alas de varillas, plegadas en los flancos con el filo por debajo.
    let f = fan(&[[0.0, 0.0], [4.2, 0.7], [7.6, 0.8]], &[&[[10.4, 0.7], [12.8, -0.2], [14.8, -1.9]], &[[10.0, -1.3], [12.2, -3.2], [13.4, -5.2]], &[[8.9, -2.2], [10.0, -4.4], [10.4, -6.4]], &[[7.4, -2.2], [7.3, -4.6], [6.8, -6.7]], &[[6.2, -1.8], [4.9, -4.2], [3.8, -6.3]]], [0.5, -5.0], 0.14);
    for k in [1.0, -1.0] {
        let ribs = f.ribs([1.9, 1.5], [0.95, 0.5], &rock(301, 0.1));
        sail(&mut m, k, "petCuerpo", [4.1 * k, 7.7, -3.6], true, &[4.4, 8.0, 11.2], f.frame(), &ribs, panes(&f, VEIL, 0x13111E, 0.55, 303));
        let wrist = format!("petVela1{}", if k > 0.0 { "I" } else { "D" });
        let c = of(&mut m, &wrist);
        bar(c, [11.6 * k, 7.7, -4.4], [12.0 * k, 8.0, -6.6], 0.9, 0.9, 0.1, &pale(305));
    }
    // Tres surcos en el suelo, donde ha pasado la zarpa.
    let at = [-3.4, 0.0, -11.6];
    m.bone("petFuegoSurcos", "lexPet", at).motion.scale = [q(STAR + 1), "1".into(), q(STAR)];
    let c = of(&mut m, "petFuegoSurcos");
    for (x, from, long) in [(-1.2, 0.5, 5.4), (0.0, 0.0, 6.4), (1.2, 0.7, 5.6)] {
        c.block([at[0] + x, 0.1, at[2] + from + long / 2.0], [0.5, 0.08, long], &brush(|s| if chance(s.x / 2, s.y / 2, 7) > 0.82 { lit(0xD8CCFF) } else { lit(0x7D6BE0) }));
    }
    m
}

// --- el triceratops ---

const TRICERATOPS: Beast = Beast {
    core: [0.0, 5.0],
    front: [2.1, 4.2],
    hind: [-2.5, 4.2],
    waist: [-0.8, 5.0],
    wide: [1.75, 1.75],
    fore: [1.8, 1.6],
    back: [1.9, 1.6],
    ankle: 1.0,
    belly: 2.5,
    stout: 1.1,
    sole: 2.0,
    chin: [9.9, 3.7, 1.5],
    neck: [[2.2, 6.0], [2.6, 6.2], [3.0, 6.4], [3.4, 6.6]],
    jaw: [4.9, 5.4],
    tail: [-4.2, 5.6],
    link: 0.75,
    rise: [-20.0, -9.0, 2.0],
    wag: 0.9,
    size: 0.66,
    ..PLAIN
};
/// Pardo casi negro, a manchas grandes.
const HUSK: Ramp = Ramp([0x15120F, 0x201C18, 0x2D2823, 0x3D362F, 0x564D43, 0x857868]);

fn triceratops() -> Model {
    let mut m = skeleton(&TRICERATOPS);
    let hide = |seed: u32, light: f32| slab_by(HUSK, seed, 0.6, 0.04 + light);
    let horny = |seed: u32, light: f32| slab_by(GRANITE, seed, 0.3, 0.1 + light);

    // Cuerpecito compacto, con un caballete de placas.
    let c = of(&mut m, "petCuerpo");
    c.block([0.0, 5.3, -0.4], [5.4, 4.9, 5.8], &hide(11, 0.0));
    c.block([0.0, 2.85, -0.3], [3.9, 0.5, 5.0], &hide(13, 0.14));
    pair(c, [2.65, 5.7, -1.8], [0.7, 3.2, 2.8], [0.0, 0.0, 6.0], &hide(14, 0.07));
    let c = of(&mut m, "petLomo");
    c.block([0.0, 5.2, 2.9], [4.9, 4.4, 3.6], &hide(15, -0.03));
    pair(c, [2.45, 5.0, 2.8], [0.7, 3.0, 2.8], [0.0, 0.0, 6.0], &hide(16, 0.06));
    for (i, (bone, z, y, w)) in [("petCuerpo", -1.6, 7.9, 2.4), ("petCuerpo", 0.4, 8.0, 2.2), ("petLomo", 2.2, 7.7, 2.0), ("petLomo", 3.9, 7.4, 1.6)].into_iter().enumerate() {
        tilted(of(&mut m, bone), [0.0, y, z], [w, 0.9, 1.9], [13.0, 0.0, 0.0], &hide(21 + i as u32, 0.16));
    }
    tail_blocks(&mut m, &TRICERATOPS, [3.2, 2.8, 2.4, 2.0, 1.7, 1.4, 1.1, 0.9], 0.92, |i| hide(31 + i as u32, 0.0));
    let leg = Limb { thigh: [2.3, 2.7], shin: [2.1, 2.2], paw: [2.5, 1.2, 2.8], claws: 3, nail: [0.7, 0.8, 0.8] };
    limbs(&mut m, &TRICERATOPS, [leg, Limb { thigh: [2.4, 3.0], ..leg }], &hide(51, 0.02), &hide(53, 0.05), &horny(5, 0.12));

    // La gola: siete placas montadas como tejas, más grande que el cuerpo.
    let c = of(&mut m, "petCabeza");
    for (i, (a, long, wide)) in [(0.0, 6.0, 3.6), (30.0, 6.1, 3.5), (-30.0, 6.1, 3.5), (62.0, 5.2, 3.5), (-62.0, 5.2, 3.5), (96.0, 4.6, 3.3), (-96.0, 4.6, 3.3)].into_iter().enumerate() {
        let (s, k) = f32::to_radians(a).sin_cos();
        let z = -3.3 + [0.0, 0.42, 0.42, 0.0, 0.0, 0.42, 0.42][i];
        // Se echa hacia atrás cuanto más sale.
        let at = |far: f32| [s * far, 7.6 + k * far * 0.98, z + far * 0.24];
        let lean = [-14.0, 0.0, a];
        // Por delante, cada placa lleva una mancha ocre de cerco oscuro.
        let plate = hide(61 + i as u32, if i % 2 == 0 { 0.02 } else { 0.08 });
        let window = brush(move |s: &Spot| {
            let [u, v] = s.uv();
            let d = ((u - 0.5) / 0.3).hypot((v - 0.42) / 0.34);
            if s.face != Face::North || d > 1.0 { plate(s) } else if d > 0.72 { HUSK.at(0.02) } else { OCHRE.at(0.84 - d * 0.5 + (tone(s, 63, 0.0) - 0.36) * 0.5) }
        });
        tilted(c, at(1.0 + long * 0.5), [wide, long, 0.85], lean, &window);
        // El canto, más claro, y una púa que asoma por detrás de cada placa.
        tilted(c, at(1.0 + long), [wide * 0.96, 0.75, 1.05], lean, &hide(71 + i as u32, 0.26));
        tilted(c, at(1.35 + long), [1.75, 1.75, 0.7], [lean[0], lean[1], lean[2] + 45.0], &horny(81 + i as u32, 0.12));
    }
    // Cara: frente parda, pico claro ganchudo y una raya roja por boca.
    c.block([0.0, 7.4, -5.7], [4.9, 4.2, 4.6], &hide(91, 0.02));
    c.block([0.0, 9.55, -5.5], [3.7, 0.7, 3.8], &hide(92, 0.12));
    c.block([0.0, 6.9, -8.6], [3.7, 3.0, 2.0], &hide(93, 0.06));
    c.block([0.0, 6.9, -10.0], [3.1, 2.4, 1.6], &horny(95, 0.12));
    c.block([0.0, 8.2, -9.4], [1.9, 0.5, 2.0], &horny(96, 0.24));
    tilted(c, [0.0, 5.75, -10.75], [1.9, 1.7, 1.0], [-16.0, 0.0, 0.0], &horny(97, 0.2));
    c.block([0.0, 5.5, -7.6], [3.9, 0.44, 4.4], &slab_by(RED, 98, 0.2, 0.18));
    pair(c, [0.8, 7.5, -10.85], [0.5, 0.5, 0.1], [0.0; 3], &dot(rgb(0x2A2A2E)));
    // Cuernos: dos largos de punta clara y el de la nariz.
    for k in [1.0, -1.0] {
        let line = flips(&[[1.5, 9.4, -6.2], [2.0, 11.5, -7.0], [2.15, 13.5, -8.4], [1.95, 15.0, -10.0]], k);
        for (i, w) in [1.55, 1.25, 0.8].into_iter().enumerate() {
            bar(c, line[i], line[i + 1], w, w, 0.25, &horny(99 + i as u32, i as f32 * 0.17 - 0.12));
        }
        c.block([2.42 * k, 6.7, -5.2], [0.5, 1.7, 2.6], &hide(103, 0.1));
        // Púa de la mejilla.
        bar(c, flip([2.4, 6.2, -4.4], k), flip([3.9, 5.2, -3.6], k), 1.1, 1.1, 0.0, &horny(104, -0.1));
    }
    bar(c, [0.0, 8.2, -9.5], [0.0, 10.1, -10.4], 1.0, 1.0, 0.1, &horny(105, 0.16));
    // Ojos amarillos a los lados, con la pupila en medio.
    let eye = brush(|s: &Spot| {
        let u = if s.face.side() { s.x * 6 / s.w } else { 0 };
        if (2..4).contains(&u) && s.face != Face::North && s.face != Face::South { rgb(0x120D05) } else if s.y < s.h / 3 { lit(0xFFF07A) } else { lit(0xF2C821) }
    });
    stare(&mut m, "", [2.42, 8.35, -6.7], [0.5, 1.15, 1.75], [0.0; 3], &eye, &hide(107, 0.12));
    let c = of(&mut m, "petBoca");
    c.block([0.0, 4.7, -7.0], [3.0, 1.1, 4.2], &hide(109, 0.0));
    c.block([0.0, 4.65, -9.3], [2.1, 1.2, 1.4], &horny(111, 0.0));
    c.block([0.0, 5.25, -7.2], [2.4, 0.14, 3.6], &slab_by(RED, 112, 0.0, 0.05));
    // El polvo de la frenada.
    for (i, (x, z, w)) in [(-2.2, -3.0, 1.5), (0.4, -4.2, 1.2), (2.4, -2.8, 1.7), (-1.0, -1.4, 1.3), (1.6, -0.6, 1.1), (-2.8, 0.4, 1.2)].into_iter().enumerate() {
        let name = format!("petFuegoPolvo{i}");
        let at = [x, 0.7, z];
        m.bone(&name, "lexPet", at)
            .moves(format!("{} * {:.1}", q(STAR + 1), x * 1.6), format!("{} * {:.1}", q(STAR + 1), 1.6 + (i % 3) as f32), format!("{} * -{:.1}", q(STAR + 1), 1.5 + (i % 2) as f32))
            .rotates(format!("query.life_time * {}", 70 + i * 23), format!("query.life_time * {}", 110 - i * 13), "")
            .scales(q(STAR));
        of(&mut m, &name).block(at, [w; 3], &slab_by(DUST, 121 + i as u32, 0.3, 0.1));
    }
    m
}
const OCHRE: Ramp = Ramp([0x3A2A1A, 0x553D22, 0x72532C, 0x93703C, 0xB58F55, 0xD9BC86]);
const DUST: Ramp = Ramp([0x6B5F50, 0x857764, 0xA08F78, 0xB8A78E, 0xCFC0A8, 0xE6DCC8]);

// --- el cancerbero ---

const HOUND: Beast = Beast {
    core: [0.0, 8.6],
    front: [3.8, 7.4],
    hind: [-4.4, 7.4],
    waist: [-1.0, 8.6],
    wide: [2.5, 2.2],
    fore: [3.2, 3.2],
    back: [3.1, 3.0],
    ankle: 1.1,
    meta: 2.3,
    belly: 2.6,
    stout: 1.2,
    sole: 2.7,
    chin: [12.8, 11.3, 1.5],
    heads: [50.0, 1.6],
    neck: [[3.4, 10.2], [4.4, 11.4], [5.3, 12.6], [6.0, 13.7]],
    jaw: [7.6, 12.7],
    tail: [-6.0, 9.4],
    link: 1.7,
    rise: [18.0, 6.0, 14.0],
    wag: 1.3,
    size: 1.0,
    ..PLAIN
};

fn cerberus() -> Model {
    let mut m = skeleton(&HOUND);
    let coat = |seed: u32| fissured(SOOT, SOUL, seed);
    let (dark, claw, tooth, steel) = (slab_by(SOOT, 3, 0.4, -0.06), slab_by(CHARCOAL, 5, 0.4, 0.34), bony(TOOTH, 7), slab_by(GRANITE, 9, 0.4, 0.05));

    let c = of(&mut m, "petCuerpo");
    c.block([0.0, 9.2, -2.2], [6.8, 6.4, 7.2], &coat(11));
    c.block([0.0, 8.4, -5.6], [5.0, 5.0, 1.8], &dark);
    let c = of(&mut m, "petLomo");
    c.block([0.0, 9.0, 2.6], [5.0, 4.9, 6.4], &coat(13));
    c.block([0.0, 8.9, 5.2], [5.6, 5.2, 3.0], &coat(15));
    // Vértebras que asoman por el lomo.
    for (i, (bone, z, y)) in [("petCuerpo", -4.4, 12.7), ("petCuerpo", -2.4, 12.8), ("petCuerpo", -0.4, 12.6), ("petLomo", 1.8, 11.7), ("petLomo", 3.8, 11.7), ("petLomo", 5.6, 11.7)].into_iter().enumerate() {
        tilted(of(&mut m, bone), [0.0, y, z], [1.2, 1.7, 1.2], [26.0, 0.0, 0.0], &slab_by(TOOTH, 21 + i as u32, 0.2, -0.05));
    }
    tail_blocks(&mut m, &HOUND, [1.9, 1.8, 1.7, 1.6, 1.5, 1.4, 1.3, 1.2], 1.0, |i| if i % 2 == 0 { coat(31 + i as u32) } else { dark.clone() });
    let front = Limb { thigh: [2.6, 3.4], shin: [2.0, 2.2], paw: [2.7, 1.4, 3.5], claws: 3, nail: [0.6, 0.8, 1.3] };
    limbs(&mut m, &HOUND, [front, Limb { thigh: [2.6, 4.2], shin: [2.0, 2.2], ..front }], &coat(41), &dark, &claw);

    for (tag, aside) in [("I", 50.0), ("D", -50.0)] {
        extra_head(&mut m, tag, aside, [aside.signum() * 2.9, -1.6, 0.4], &HOUND);
    }
    for tag in ["", "I", "D"] {
        for i in 0..3 {
            let p = mid(HOUND.neck[i]);
            let c = of(&mut m, &format!("petCuello{i}{tag}"));
            c.block([0.0, p[1] + 0.6, p[2] - 0.4], [3.5 - i as f32 * 0.15, 3.1, 3.4], &coat(51 + i as u32));
        }
        // Collar de pinchos.
        let c = of(&mut m, &format!("petCuello1{tag}"));
        tilted(c, [0.0, 12.1, -5.1], [4.2, 1.2, 4.2], [42.0, 0.0, 0.0], &steel);
        for a in [-90.0, -45.0, 0.0, 45.0, 90.0f32] {
            let (s, k) = a.to_radians().sin_cos();
            tilted(c, [2.4 * s, 12.1 + 1.6 * k, -5.1 - 1.8 * k], [0.7, 0.7, 1.3], [-48.0 * k, -a, 0.0], &steel);
        }
        let c = of(&mut m, &format!("petCabeza{tag}"));
        c.block([0.0, 14.5, -7.7], [5.0, 4.4, 4.4], &coat(61));
        c.block([0.0, 13.5, -11.2], [3.1, 2.4, 3.8], &dark);
        c.block([0.0, 14.9, -11.0], [2.0, 0.6, 3.6], &slab_by(SOOT, 63, 0.5, 0.12));
        c.block([0.0, 14.4, -13.2], [1.7, 1.0, 0.7], &dot(rgb(0x030304)));
        for k in [1.0, -1.0] {
            c.block([2.2 * k, 13.4, -8.2], [1.2, 2.4, 2.6], &slab_by(SOOT, 65, 0.5, 0.02));
            c.block([1.1 * k, 11.9, -12.5], [0.6, 1.5, 0.6], &tooth);
            teeth(c, [1.4 * k, 12.3, -9.8], [1.4 * k, 12.3, -12.0], 3, 0.8, 0.42, -1.0, &tooth);
            tilted(c, [1.5 * k, 16.35, -9.6], [2.6, 0.8, 1.6], [0.0, 0.0, -22.0 * k], &dark);
        }
        for k in [1.0, -1.0] {
            let name = ear(&mut m, tag, k, [1.7 * k, 16.1, -7.0]);
            let c = of(&mut m, &name);
            tilted(c, [2.0 * k, 17.9, -6.4], [1.5, 3.6, 0.9], [-20.0, 0.0, 14.0 * k], &coat(67));
            tilted(c, [2.0 * k, 17.7, -6.85], [0.7, 2.4, 0.2], [-20.0, 0.0, 14.0 * k], &dot(rgb(0x0A3F44)));
        }
        let eye = brush(|s| if s.y == 0 { lit(0xF2FFFC) } else { lit(0x3CEBDC) });
        stare(&mut m, tag, [1.5, 15.25, -9.98], [1.9, 1.2, 0.5], [0.0, 0.0, -20.0], &eye, &dark);
        let c = of(&mut m, &format!("petBoca{tag}"));
        c.block([0.0, 11.8, -10.2], [2.7, 0.9, 4.6], &dark);
        c.block([0.0, 12.3, -10.2], [1.8, 0.16, 4.0], &brush(|s| SOUL.glow(0.35 + (s.uv()[1] * 5.0).sin() * 0.15)));
        for k in [1.0, -1.0] {
            c.block([1.0 * k, 12.5, -12.1], [0.45, 1.0, 0.45], &tooth);
        }
        breath(&mut m, tag, [0.0, 12.6, -13.0], SOUL);
        echo(&mut m, tag, [0.0, 12.9, -13.4], STAR + ["", "I", "D"].iter().position(|t| *t == tag).unwrap_or(0), SOUL);
    }
    // Fuego fantasma: crin, lomo y punta de la cola.
    let end = link(&HOUND, 7.2);
    flames(&mut m, SOUL, &[("petCuello0", [0.0, 12.0, -3.0], 3.4, 4.6), ("petCuerpo", [0.0, 12.2, -1.6], 5.6, 3.6), ("petLomo", [0.0, 11.2, 3.4], 5.6, 2.8), ("petCola5", [0.0, end[1] + 0.3, end[2] - 3.4], 3.0, 2.6), ("petCola7", [0.0, end[1], end[2]], 3.4, 4.2)]);
    m
}
/// Piel con grietas por las que se ve lo que arde dentro.
fn fissured(r: Ramp, hot: Ramp, seed: u32) -> Paint {
    let base = slab_by(r, seed, 0.6, 0.05);
    brush(move |s| {
        let [u, v] = crate::paint::skin(s);
        let line = (cloud(u * 0.5, v * 0.42, seed) - 0.5).abs();
        let spot = cloud(u * 0.23 + 9.0, v * 0.23, seed ^ 31);
        if line < 0.022 && spot > 0.52 { hot.glow((0.34 + (spot - 0.5) * 1.2).min(0.62)) } else { base(s) }
    })
}

// --- la lista ---

const WILD: &[(Act, f32)] = &[(Act::Sniff, 1.1), (Act::Lie, 0.9), (Act::Roar, 1.3), (Act::Shake, 1.0), (Act::Stretch, 0.8), (Act::Stroll, 1.4), (Act::Circle, 0.7), (Act::Sleep, 0.8)];
/// Lo que hace subido al hombro.
const RAM: &[(Act, f32)] = &[(Act::Roar, 1.0), (Act::Shake, 1.0), (Act::Sniff, 1.3), (Act::Sleep, 0.7)];
const HELL: &[(Act, f32)] = &[(Act::Howl, 1.2), (Act::Fire, 1.5), (Act::Roar, 1.0), (Act::Sit, 1.0), (Act::Lie, 0.9), (Act::Dig, 0.9), (Act::Pounce, 1.1), (Act::Chase, 0.9), (Act::Shake, 0.8), (Act::Scratch, 0.5), (Act::Stroll, 1.3), (Act::Sleep, 0.9)];

pub static ALL: [Pet; 3] = [
    pet("pet-obsidian", "Bestia de Obsidiana", shines(temper(Nature::Walker, WILD, 1.55, 0.0, 0.75), Star::Rake, 20.0), Rig::Beast(KILN), obsidian),
    pet("pet-triceratops", "Triceratops", shines(temper(Nature::Rider, RAM, 0.9, 0.0, 0.5), Star::Charge, 23.0), Rig::Beast(TRICERATOPS), triceratops),
    moving(pet("pet-cerberus", "Cerbero", shines(temper(Nature::Walker, HELL, 1.5, 0.0, 0.85), Star::Chorus, 21.0), Rig::Beast(HOUND), cerberus), 8, 10.0),
];
