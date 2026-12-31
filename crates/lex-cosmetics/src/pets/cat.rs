//! El gato vampiro: vuela erguido a tu lado con la capa al viento, y cuando te
//! paras baja planeando y se sienta. Cada cierto tiempo se pone de pie, se
//! envuelve en la capa y la abre de golpe: salen murciélagos.

use super::brain::{Act, Nature, Star, Temper};
use super::kit::*;
use super::rig::*;
use super::{Pet, beats, pet, shines, temper};
use crate::model::{Face, Model, Paint, V3};
use crate::paint::{CLEAR, GOLD, Ramp, brush, chance, cloud, lit, rgb};

pub(super) const VAMPIRE: Beast = Beast {
    core: [0.0, 4.9],
    waist: [-1.2, 4.9],
    front: [1.9, 4.5],
    hind: [-2.0, 4.2],
    wide: [1.25, 1.6],
    fore: [2.3, 2.1],
    back: [2.0, 1.9],
    ankle: 0.8,
    belly: 1.9,
    stout: 0.9,
    neck: [[2.6, 5.9], [3.0, 6.4], [3.4, 6.9], [3.7, 7.3]],
    jaw: [5.4, 7.2],
    tail: [-3.0, 5.4],
    link: 1.45,
    rise: [10.0, 6.0, 22.0],
    wag: 1.2,
    size: 0.82,
    ..PLAIN
};
const FUR: Ramp = Ramp([0x0B0A10, 0x14121B, 0x1F1C29, 0x2D293A, 0x464058, 0x8A83A2]);
const MASK: Ramp = Ramp([0x24202E, 0x332E40, 0x474156, 0x5F5872, 0x7E7794, 0xB4AECA]);
const CRIMSON: Ramp = Ramp([0x2C0510, 0x4B0918, 0x6F1026, 0x931A35, 0xBE3049, 0xEE7A85]);
const SATIN: Ramp = Ramp([0x5A0710, 0x860D19, 0xB01624, 0xD62A35, 0xF0514F, 0xFF9C90]);
const IVORY: Ramp = Ramp([0x8F8A93, 0xB3AFB8, 0xD2CFD6, 0xE8E6EB, 0xF7F6F9, 0xFFFFFF]);
const ROSE: Ramp = Ramp([0x5E2436, 0x823649, 0xA84D60, 0xCC6A79, 0xE88E98, 0xFFC0C4]);

/// La capa: por fuera granate y por dentro de raso. Se rompe en picos al final,
/// en `hem`.
fn silk(seed: u32, hem: f32) -> Paint {
    brush(move |s| {
        let (x, z) = (fat(s.at[0]) + 0.25, fat(s.at[2]) + 0.25);
        // Picos de ala de murciélago: arcos entre punta y punta.
        let u = ((x.abs() / 3.2).fract() - 0.5).abs() * 2.0;
        let edge = hem - 1.9 * (1.0 - u * u);
        if z > edge {
            return CLEAR;
        }
        let r = if s.face == Face::Down { SATIN } else { CRIMSON };
        let fold = (x.abs() * 1.5 + cloud(x * 0.4, z * 0.22, seed) * 2.6).sin();
        let rim = if z > edge - 0.55 { 0.3 } else { 0.0 };
        r.at(0.4 + fold * 0.17 + rim + (chance((x * 2.0) as i32, (z * 2.0) as i32, seed) - 0.5) * 0.08)
    })
}
/// Lo ancho de cada trozo: el paño del centro, y lo que da la vuelta por los
/// costados hasta cerrarse por delante.
const PANEL: [[f32; 3]; 4] = [[4.0, 3.2, 3.5], [4.7, 3.5, 3.8], [5.2, 3.7, 4.0], [5.6, 3.9, 4.2]];

fn cape(m: &mut Model) {
    let [ahead, up, long] = CAPE;
    let hem = -ahead + long * 4.0;
    for (i, [w, a, b]) in PANEL.into_iter().enumerate() {
        let parent = if i == 0 { "petCuerpo".to_string() } else { format!("petCapa{}", i - 1) };
        let (from, name) = (-ahead + long * i as f32, format!("petCapa{i}"));
        let z = from + long / 2.0;
        let paint = silk(5, hem);
        let more = if i == 3 { 0.0 } else { 0.3 };
        m.bone(&name, &parent, [0.0, up, from]).rotates(q(WING + i), "", q(WING + 6)).block([0.0, up, z + more / 2.0], [w, 0.34, long + more], &paint);
        for (side, k) in [("I", 1.0), ("D", -1.0)] {
            // Cada paño tiembla un poco a su aire.
            let flap = |by: f32, late: f32| format!("({} + math.sin(query.life_time * 170 - {:.0}) * {by}) * {k:.0}", q(WING + if late > 0.0 { 5 } else { 4 }), i as f32 * 46.0 + late + if k > 0.0 { 0.0 } else { 70.0 });
            let (inner, outer) = (w / 2.0, w / 2.0 + a);
            let one = format!("petCapaLado{i}{side}");
            m.bone(&one, &name, [inner * k, up, z]).rotates("", "", flap(3.0, 0.0)).block([(inner + a / 2.0 - 0.05) * k, up, z + more / 2.0], [a + 0.1, 0.28, long + more], &paint);
            let two = format!("petCapaVuelta{i}{side}");
            let c = m.bone(&two, &one, [outer * k, up, z]).rotates("", "", flap(4.0, 60.0));
            c.motion.scale = [q(WING + 7), "1".into(), "1".into()];
            c.block([(outer + b / 2.0 - 0.05) * k, up, z + more / 2.0], [b + 0.1, 0.22, long + more], &paint);
        }
    }
}

fn vampire_cat() -> Model {
    let mut m = skeleton(&VAMPIRE);
    let fur = |seed: u32, light: f32| slab_by(FUR, seed, 0.55, light);
    let ivory = slab_by(IVORY, 5, 0.2, 0.24);
    let c = of(&mut m, "petCuerpo");
    c.block([0.0, 5.0, -1.3], [3.6, 3.7, 3.4], &fur(11, 0.04));
    // La pechera, más clara y en punta.
    c.block([0.0, 4.5, -3.05], [2.5, 2.7, 0.6], &slab_by(MASK, 13, 0.4, -0.04));
    c.block([0.0, 3.3, -2.2], [1.7, 0.6, 2.2], &slab_by(MASK, 15, 0.3, -0.12));
    let c = of(&mut m, "petLomo");
    c.block([0.0, 4.85, 1.35], [4.1, 3.9, 3.7], &fur(17, 0.0));
    // Ancas redondas.
    pair(c, [1.75, 4.3, 1.9], [1.5, 3.0, 3.0], [0.0, 0.0, 0.0], &fur(19, 0.07));

    let arm = Limb { thigh: [1.55, 1.7], shin: [1.35, 1.4], paw: [1.75, 1.0, 2.0], claws: 3, nail: [0.34, 0.42, 0.7] };
    limbs(&mut m, &VAMPIRE, [arm, Limb { thigh: [1.5, 2.3], paw: [1.8, 1.0, 2.7], ..arm }], &fur(21, 0.05), &slab_by(MASK, 23, 0.4, -0.02), &ivory);
    tail_blocks(&mut m, &VAMPIRE, [1.25, 1.15, 1.1, 1.05, 1.05, 1.1, 1.15, 0.95], 1.0, |i| if i == 7 { slab_by(MASK, 31, 0.4, 0.06) } else { fur(31 + i as u32, if i % 2 == 0 { 0.07 } else { 0.0 }) });

    // El cuello: pañuelo granate con su broche, y el cuello alto de la capa detrás
    // de la cabeza.
    of(&mut m, "petCuello0").block([0.0, 6.0, -2.9], [3.0, 2.2, 2.4], &fur(41, 0.0));
    let c = of(&mut m, "petCuello1");
    c.block([0.0, 6.45, -3.3], [4.3, 1.5, 4.1], &slab_by(CRIMSON, 43, 0.6, 0.12));
    c.block([0.0, 5.75, -4.6], [2.6, 1.1, 1.7], &slab_by(SATIN, 45, 0.5, 0.0));
    let c = of(&mut m, "petCuello2");
    let lining = |front: Face, seed: u32| {
        let (out, inside) = (slab_by(CRIMSON, seed, 0.6, 0.06), slab_by(SATIN, seed, 0.6, 0.14));
        brush(move |s| if s.face == front { inside(s) } else { out(s) })
    };
    // Cinco paños montados, abiertos por arriba, que abrazan la nuca.
    tilted(c, [0.0, 8.0, -0.35], [4.4, 3.4, 0.36], [-17.0, 0.0, 0.0], &lining(Face::North, 47));
    pair(c, [2.95, 7.9, -1.05], [2.7, 3.2, 0.36], [-18.0, 48.0, 0.0], &lining(Face::North, 48));
    pair(c, [3.75, 7.7, -2.75], [2.4, 2.8, 0.36], [-16.0, 84.0, 0.0], &lining(Face::North, 49));

    // --- cabeza ---
    let c = of(&mut m, "petCabeza");
    c.block([0.0, 9.2, -4.4], [5.7, 4.7, 5.0], &fur(51, 0.02));
    pair(c, [2.75, 8.2, -4.3], [0.9, 2.3, 3.2], [0.0, 0.0, 8.0], &fur(53, 0.1));
    // Morro de dos bolitas, nariz rosa y colmillos.
    for k in [1.0, -1.0] {
        c.block([0.72 * k, 7.85, -7.2], [1.42, 1.35, 1.0], &slab_by(MASK, 55, 0.4, 0.14));
        c.block([0.92 * k, 6.8, -7.35], [0.46, 1.25, 0.46], &dot(rgb(0xFFFFFF)));
        for (from, to) in [([1.35, 8.05, -7.5], [4.9, 8.75, -6.7]), ([1.35, 7.65, -7.5], [4.8, 7.25, -6.7])] {
            bar(c, flip(from, k), flip(to, k), 0.2, 0.2, 0.0, &dot(rgb(0xA9A4BA)));
        }
        // Un mechón claro sobre cada ojo.
        tilted(c, [1.55 * k, 10.75, -6.95], [2.0, 0.55, 0.3], [0.0, 0.0, -13.0 * k], &slab_by(MASK, 57, 0.3, 0.0));
    }
    c.block([0.0, 8.42, -7.6], [1.0, 0.6, 0.6], &slab_by(ROSE, 59, 0.4, 0.2));
    c.block([0.0, 11.65, -4.8], [1.5, 0.5, 3.0], &fur(61, 0.16));
    for k in [1.0, -1.0] {
        let name = ear(&mut m, "", k, [1.9 * k, 11.3, -4.2]);
        let e = of(&mut m, &name);
        // En pico: cinco escalones, cada uno más estrecho y más hacia fuera.
        for (n, (x, w)) in [(1.75, 2.7), (1.9, 2.2), (2.08, 1.6), (2.28, 1.0), (2.46, 0.5)].into_iter().enumerate() {
            let y = 11.75 + n as f32 * 0.92;
            e.block([x * k, y, -4.3], [w, 0.98, 1.2 - n as f32 * 0.1], &fur(63 + n as u32, 0.08));
            if n < 3 {
                e.block([(x - 0.02) * k, y, -4.98], [[1.5, 1.0, 0.5][n], 0.98, 0.24], &slab_by(ROSE, 67, 0.2, n as f32 * 0.07));
            }
        }
    }
    // Ojos rasgados que brillan: halo rojo, salmón y el centro blanco.
    let eye = twin(0.5, 2.1, &["...r", ".rrr", "rsws", "rssr", ".rr."], [('r', lit(0xC4101E)), ('s', lit(0xFF8A70)), ('w', lit(0xFFFFFF)), ('.', FUR.at(0.1))], fur(69, 0.0));
    stare(&mut m, "", [1.55, 9.55, -6.95], [2.1, 1.95, 0.3], [0.0, 0.0, -7.0], &eye, &fur(71, 0.04));
    let c = of(&mut m, "petBoca");
    c.block([0.0, 6.95, -6.15], [2.3, 0.7, 2.5], &fur(73, 0.08));
    c.block([0.0, 7.34, -6.15], [1.7, 0.14, 2.1], &dot(rgb(0x8E1526)));
    c.block([0.0, 7.45, -6.6], [1.0, 0.2, 1.7], &slab_by(ROSE, 75, 0.2, 0.24));

    cape(&mut m);
    let c = of(&mut m, "petCuello1");
    // El broche, por encima de todo.
    c.block([0.0, 5.95, -5.55], [1.7, 1.7, 0.4], &slab_by(GOLD, 77, 0.6, 0.1));
    c.block([0.0, 5.95, -5.8], [0.9, 0.9, 0.24], &brush(|s| lit(if s.x == 0 && s.y == 0 { 0xFFD0CC } else { 0xF0202E })));
    bats(&mut m);
    m
}
/// Tres murciélagos que salen de la capa, suben dando vueltas y se deshacen.
fn bats(m: &mut Model) {
    let s = q(STAR);
    for (n, (away, high, whirl, late)) in [(11.0, 13.0, 1.0, 0.0), (12.5, 8.5, -1.0, 0.1), (8.0, 17.0, 1.0, 0.2)].into_iter().enumerate() {
        let name = format!("petMurcielago{n}");
        let at: V3 = [0.0, 6.5, -2.0];
        let u = format!("math.clamp(({s} - {late}) * 1.25, 0, 1)");
        let a = n as f32 * 125.0 - 60.0;
        let b = m.bone(&name, "lexPet", at);
        b.moves(
            format!("math.sin({u} * 210 * {whirl} + {a:.0}) * {u} * {away}"),
            format!("{u} * {high} + math.sin(query.life_time * 420 + {:.0}) * 0.7", n * 90),
            format!("-2 * {u} - math.cos({u} * 210 * {whirl} + {a:.0}) * {u} * {:.1}", away * 0.6),
        );
        b.rotates("-14", format!("{u} * -210 * {whirl}"), format!("math.sin(query.life_time * 210 + {:.0}) * 14", n * 60));
        b.scales(format!("math.sin({u} * 180) * 1.5"));
        let dark = slab_by(FUR, 81 + n as u32, 0.6, 0.12);
        b.block(at, [1.5, 1.4, 1.6], &dark);
        for k in [1.0, -1.0] {
            b.block([at[0] + 0.5 * k, at[1] + 0.95, at[2] - 0.3], [0.5, 0.7, 0.4], &dark);
            b.block([at[0] + 0.38 * k, at[1] + 0.15, at[2] - 0.86], [0.42, 0.42, 0.14], &dot(lit(0xFF3340)));
        }
        for (side, k) in [("I", 1.0), ("D", -1.0)] {
            let (hinge, wing) = ([at[0] + 0.7 * k, at[1] + 0.2, at[2]], format!("{name}{side}"));
            m.bone(&wing, &name, hinge).rotates("", "", format!("math.sin(query.life_time * 1300 + {}) * {:.0}", n * 40, -42.0 * k));
            of(m, &wing).block([hinge[0] + 1.6 * k, hinge[1], hinge[2]], [3.2, 0.2, 2.2], &brush(move |s| {
                let (x, z) = ((s.at[0] - hinge[0]).abs(), s.at[2] - hinge[2]);
                // Picos por detrás.
                let edge = 1.1 - 0.9 * (1.0 - ((x / 1.6).fract() - 0.5).abs() * 2.0);
                if z > edge || z < -1.1 + x * 0.22 { CLEAR } else { CRIMSON.at(0.34 + if (x / 1.6).fract() < 0.2 { 0.3 } else { 0.0 }) }
            }));
        }
    }
}

const LORD: &[(Act, f32)] = &[(Act::Sit, 1.4), (Act::Preen, 1.6), (Act::Roar, 1.1), (Act::Shake, 0.7), (Act::Flutter, 0.9), (Act::Loop, 0.9), (Act::Sleep, 0.5)];
const VAIN: Temper = shines(beats(temper(Nature::Lander, LORD, 1.1, 1.1, 0.51), 1.25), Star::Cloak, 17.0);

pub static ALL: [Pet; 1] = [pet("pet-vampirecat", "Gato Vampiro", VAIN, Rig::Caped(VAMPIRE), vampire_cat)];
