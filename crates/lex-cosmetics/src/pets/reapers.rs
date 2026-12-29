//! Las de túnica: flotan a ras de suelo, se hunden en un pozo de sombra y salen
//! por otro lado.

use super::brain::{Act, Nature, Star};
use super::kit::*;
use super::rig::*;
use super::{Pet, beats, pet, shines, temper};
use crate::craft::{P2, Plane, curve, inside, near};
use crate::model::{Face, Model, Paint, Rgba, V3};
use crate::paint::{CLEAR, Ramp, brush, chance, cloud, lit, rgb};

const SHROUD: Ramp = Ramp([0x0C111F, 0x161E33, 0x222D4B, 0x31416A, 0x4E669F, 0xA2C1F4]);
const PITCH: Ramp = Ramp([0x040407, 0x08080D, 0x0E0E15, 0x16161F, 0x24242F, 0x3A3A49]);
const SPIRIT: Ramp = Ramp([0x1273A6, 0x1C9CCF, 0x35C4EC, 0x6FE0F8, 0xB9F4FE, 0xFFFFFF]);
const SHAFT: Ramp = Ramp([0x1E1016, 0x311B25, 0x472A37, 0x5F3B4A, 0x7F5464, 0xB07F8E]);
const BLADE: Ramp = Ramp([0x6F7F93, 0x9AAABC, 0xC3CFDB, 0xE0E8EF, 0xF4F8FB, 0xFFFFFF]);
const BONES: Ramp = Ramp([0x4F4D4A, 0x7B7873, 0xA5A19A, 0xC8C4BB, 0xE4E1D8, 0xFFFFFF]);
const BLOOD: [u32; 2] = [0xFF3A2E, 0xFF1408];

/// Raíz, cuerpo que se hunde, cabeza y la túnica que cuelga.
fn robed(b: &Beast) -> Model {
    let mut m = Model::new();
    root(&mut m, b.size);
    m.bone("petCuerpo", "lexPet", mid(b.core)).moves("", q(BODY_Y), "").rotates(q(BODY_P), q(BODY_W), q(BODY_R)).scales(q(REAR_P));
    head_bones(&mut m, b, "petCuerpo");
    hanging(&mut m, "petFalda", "petCuerpo", mid(b.tail), b.link, LINKS / 2, 1.0);
    m
}
/// Brazos que cuelgan de los hombros: devuelve los nombres de cada lado.
fn arms(m: &mut Model, at: V3, upper: f32) -> [[String; 2]; 2] {
    [("I", 1.0), ("D", -1.0)].map(|(side, k)| {
        let (i, p) = (ARM + if k > 0.0 { 0 } else { 3 }, flip(at, k));
        let names = [format!("petBrazo{side}"), format!("petAntebrazo{side}")];
        m.bone(&names[0], "petCuerpo", p).rotates(q(i), "", qx(i + 1, -k));
        m.bone(&names[1], &names[0], [p[0], p[1] - upper, p[2]]).rotates(q(i + 2), "", "");
        names
    })
}

/// El pozo de sombra: un disco que gira, humo en el borde y dos ojos dentro.
fn pit(m: &mut Model, far: f32, rim: Ramp, eye: u32) {
    let b = m.bone("petPozo", "lexPet", [0.0, 0.15, 0.0]).rotates("", qx(TURN, 1.0), "");
    b.motion.scale = [q(HOLE), "1".into(), q(HOLE)];
    disc(b, [0.0, 0.12, 0.0], far, move |r, a, _| {
        let swirl = cloud((a / 60.0 + r * 3.0).rem_euclid(6.0), r * 5.0, 5);
        let edge = 0.9 + (chance((a / 9.0).floor() as i32, 0, 3) - 0.5) * 0.18;
        if r > edge {
            CLEAR
        } else if r > edge - 0.13 {
            rim.glow(0.75 - (edge - r) * 3.0)
        } else if swirl > 0.66 && r > 0.3 {
            rim.glow(0.16)
        } else {
            lit(0x020205)
        }
    });
    let b = m.bone("petPozoHumo", "petPozo", [0.0, 0.1, 0.0]).rotates("", qx(TURN, -2.0), "");
    ring(b, [0.0, 0.1, 0.0], far * 0.84, 2.6, 10, -14.0, move |u, v, _| smoke_edge(u, v, 10.0, 3, PITCH));
    m.bone("petPozoOjos", "lexPet", [0.0, 0.3, 0.0]).scales(q(PEEP)).glows();
    for k in [1.0, -1.0] {
        let b = of(m, "petPozoOjos");
        tilted(b, [1.5 * k, 0.75, -1.2], [1.5, 0.9, 0.35], [-46.0, 0.0, 16.0 * k], &dot(lit(eye)));
    }
}
/// Humo recortado a dentelladas, más alto a trechos.
fn smoke_edge(u: f32, v: f32, waves: f32, seed: u32, r: Ramp) -> Rgba {
    // Da la vuelta sin costura.
    let wrap = |k: f32, s: u32| {
        let x = u * k;
        let t = u;
        cloud(x, 0.0, s) * (1.0 - t) + cloud(x - k, 0.0, s) * t
    };
    let top = 0.18 + wrap(waves, seed) * 0.62 + (wrap(waves * 3.0, seed ^ 9) - 0.5) * 0.42;
    let step = (top * 9.0).floor() / 9.0;
    if v > step { CLEAR } else if v > step - 0.12 { r.at(0.62) } else { r.at(0.42 - v * 0.3 + (chance((u * 60.0) as i32, (v * 7.0) as i32, seed) - 0.5) * 0.12) }
}

// --- la Muerte ---

const DEATH: Beast = Beast { core: [0.0, 7.4], neck: [[0.0, 8.8], [0.1, 9.1], [0.2, 9.4], [0.2, 9.6]], jaw: [2.4, 10.9], tail: [0.0, 6.4], link: 1.5, deep: 25.0, size: 1.0, ..PLAIN };

fn death() -> Model {
    let mut m = robed(&DEATH);
    let (cloth, dark) = (drape(SHROUD, 3), slab_by(PITCH, 5, 0.16, 0.0));

    // Pecho y una túnica abierta por delante, que se abre hacia abajo.
    let open = |r: Ramp, seed: u32, wide: f32| {
        over(drape(r, seed), move |s| (s.face == Face::North && s.at[0].abs() < wide).then(|| if s.at[0].abs() > wide - 0.26 { r.at(0.66) } else { rgb(0x030306) }))
    };
    let c = of(&mut m, "petCuerpo");
    c.block([0.0, 7.7, 0.1], [5.0, 3.4, 3.6], &open(SHROUD, 3, 0.7));
    // Esclavina de hombro a hombro, con el borde roto.
    c.block([0.0, 8.7, 0.2], [6.9, 1.5, 4.9], &cloth);
    c.cube([-3.55, 6.5, -2.4], [7.1, 2.2, 5.2], &rags(SHROUD, 8.0, 6.5, 0.9, 21));
    for i in 0..4 {
        let (w, y) = (5.3 + i as f32 * 0.42, 6.4 - 1.5 * i as f32);
        let b = of(&mut m, &format!("petFalda{i}"));
        let deep = 3.9 + i as f32 * 0.34;
        if i < 3 {
            b.cube([-w / 2.0, y - 1.9, 0.1 - deep / 2.0], [w, 2.3, deep], &open(SHROUD, 7 + i as u32, 0.8 + i as f32 * 0.12));
        } else {
            b.cube([-w / 2.0, y - 3.1, 0.1 - deep / 2.0], [w, 3.4, deep], &rags(SHROUD, y - 0.7, y - 3.0, 0.75, 33));
            b.cube([-w / 2.0 + 0.7, y - 2.6, 0.8 - deep / 2.0], [w - 1.4, 2.8, deep - 1.4], &rags(PITCH, y - 0.9, y - 2.6, 0.6, 35));
        }
    }

    // La capucha: un cubo enorme con el hueco de la cara hundido.
    let hood = slab(SHROUD, 13);
    let c = of(&mut m, "petCabeza");
    c.block([0.0, 13.7, 0.7], [8.4, 8.6, 7.2], &hood);
    for k in [1.0, -1.0] {
        c.block([3.25 * k, 13.5, -3.6], [1.9, 8.2, 1.6], &hood);
        // Escalones del arco.
        c.block([2.0 * k, 16.1, -3.5], [1.0, 1.4, 1.4], &hood);
        c.block([2.95 * k, 9.7, -2.9], [2.3, 1.2, 2.0], &rags(SHROUD, 10.0, 9.1, 0.7, 44));
    }
    c.block([0.0, 17.25, -3.6], [8.4, 1.5, 1.6], &hood);
    // El pico de la capucha, a escalones, que cae por detrás.
    c.block([0.0, 18.5, 0.6], [6.4, 1.3, 5.8], &hood);
    tilted(c, [0.0, 19.3, 2.0], [3.8, 1.7, 4.4], [-9.0, 0.0, 0.0], &hood);
    tilted(c, [0.0, 18.7, 4.9], [2.4, 1.6, 2.6], [-36.0, 0.0, 0.0], &hood);
    // Dentro, una calavera que apenas se adivina.
    let face = art(
        Face::North,
        &["..........", ".aabbbbaa.", "abbccccbba", "abccccccba", "akkkcckkka", "akkkcckkka", "abccaaccba", ".abckkcba.", "..abccba.."],
        [('a', rgb(0x0B0B12)), ('b', rgb(0x12121C)), ('c', rgb(0x1B1B28)), ('k', rgb(0x030306))],
        dot(rgb(0x050509)),
    );
    c.block([0.0, 13.6, -2.95], [5.4, 6.4, 0.5], &face);
    let eye = brush(|s| if s.edge() && s.w > 3 { lit(0x9E0E0A) } else if s.y < s.h / 2 { lit(BLOOD[0]) } else { lit(BLOOD[1]) });
    stare(&mut m, "", [1.35, 13.9, -3.35], [1.25, 1.25, 0.5], [0.0, 0.0, -9.0], &eye, &dot(rgb(0x0B0B12)));
    // La mandíbula: al abrirse asoma una luz fría.
    let b = of(&mut m, "petBoca");
    b.block([0.0, 10.75, -2.95], [2.9, 1.0, 1.0], &slab_by(PITCH, 51, 0.3, 0.14));
    teeth(b, [-1.2, 11.2, -3.3], [1.2, 11.2, -3.3], 5, 0.55, 0.34, 1.0, &dot(rgb(0x4A4C5E)));
    let c = of(&mut m, "petCabeza");
    c.block([0.0, 11.5, -2.62], [2.2, 0.9, 0.3], &brush(|s| SPIRIT.glow(0.35 + (s.uv()[0] * 9.0).sin() * 0.2)));

    // Las manos y la guadaña van juntas: al segar gira todo sobre el pecho.
    m.bone("petManos", "petCuerpo", [0.0, 7.9, 0.0]).rotates(q(SCYTHE), q(SCYTHE + 1), "");
    let b = of(&mut m, "petManos");
    let (bone, sleeve) = (bony(BONES, 61), slab(SHROUD, 63));
    for k in [1.0, -1.0] {
        bar(b, [2.9 * k, 8.5, -0.6], [2.5 * k, 6.7, -3.0], 2.3, 2.5, 0.2, &sleeve);
        bar(b, [2.45 * k, 6.8, -2.7], [1.6 * k, 6.5, -3.9], 2.5, 2.0, 0.0, &sleeve);
        b.block([1.45 * k, 6.35, -4.2], [1.1, 1.1, 0.8], &dark);
        for i in 0..3 {
            b.block([(1.05 + i as f32 * 0.42) * k, 6.45, -5.1], [0.32, 1.3, 0.34], &bone);
        }
    }
    scythe(&mut m, "petManos", [0.0, 6.5, -4.55]);

    // El tajo: una media luna de luz que barre por delante.
    let b = m.bone("petTajo", "petCuerpo", [0.0, 7.4, 0.0]).turn([-8.0, 0.0, 12.0]).scales(q(SLASH));
    b.glow = true;
    let arc = |r: f32, a: f32, thin: f32| {
        // De frente es 180°: ocupa media vuelta y se afila al final.
        let t = ((a.rem_euclid(360.0) - 70.0) / 200.0).clamp(0.0, 1.0);
        let wide = (t * (1.0 - t) * 4.0).sqrt() * thin * (0.35 + t * 0.65);
        let far = 0.93 - r;
        if !(0.002..0.998).contains(&t) || far < 0.0 || far > wide { None } else { Some(far / wide.max(0.01)) }
    };
    disc(b, [0.0, 7.4, 0.0], 14.0, move |r, a, _| arc(r, a, 0.34).map_or(CLEAR, |d| SPIRIT.glow(1.0 - d * 0.8)));

    // Dos almas con forma de calavera que la rondan, goteando.
    m.bone("petRonda", "lexPet", [0.0, 11.0, 0.0]).rotates("", q(ORBIT), "").scales(q(ORBIT + 1));
    for (n, k) in [1.0, -1.0].into_iter().enumerate() {
        skull_wisp(&mut m, n, [0.0, 11.0, 8.8 * k], if k > 0.0 { 90.0 } else { -90.0 });
    }
    pit(&mut m, 6.6, SPIRIT, BLOOD[0]);
    m
}

/// La guadaña, dibujada derecha y cogida por `at`: mango con anillos, una
/// vértebra en el cuello y la hoja mellada.
fn scythe(m: &mut Model, parent: &str, at: V3) {
    let b = m.bone("petGuadana", parent, at).turn([0.0, 0.0, -61.0]).rotates("", "", q(SCYTHE + 2));
    let (wood, steel) = (slab(SHAFT, 71), slab_by(BLADE, 73, 0.2, 0.2));
    let y = at[1];
    b.block([at[0], y + 2.6, at[2]], [0.85, 17.0, 0.85], &wood);
    for (h, w) in [(-5.6, 1.15), (-2.2, 1.05), (3.4, 1.05), (9.2, 1.2)] {
        b.block([at[0], y + h, at[2]], [w, 0.55, w], &steel);
    }
    b.block([at[0], y - 6.4, at[2]], [0.5, 1.1, 0.5], &steel);
    b.block([at[0], y + 10.9, at[2]], [1.5, 1.7, 1.3], &bony(BONES, 75));
    b.block([at[0] + 0.9, y + 11.2, at[2]], [1.4, 0.9, 0.7], &steel);
    // La hoja: un cuerno que cae hacia fuera, con dientes por dentro.
    let plane = Plane { at: [at[0], y + 10.9, at[2]], side: -1.0 };
    let back = curve(&[[0.2, 0.9], [3.2, 1.7], [6.6, 0.5], [9.6, -3.4]], 14);
    let edge = curve(&[[0.2, -0.8], [3.0, -0.3], [5.9, -1.4], [9.6, -3.4]], 14);
    let mut shape: Vec<P2> = back.clone();
    shape.extend(edge.iter().rev().skip(1));
    plane.plate(b, [0.0, -4.0], [10.0, 2.0], 0.0, 0.42, 4.0, move |p, _| {
        if !inside(&shape, p) {
            return CLEAR;
        }
        let (cut, along) = near(&edge, p);
        // Mellas de sierra en el filo.
        let saw = ((along * 11.0).fract() * 0.42 * f32::from(along > 0.2)).min(0.42);
        if cut < saw { CLEAR } else if cut < saw + 0.3 { SPIRIT.glow(0.86) } else if near(&back, p).0 < 0.3 { BLADE.at(0.95) } else { BLADE.at(0.36 + cut * 0.16 + (cloud(p[0] * 1.4, p[1] * 1.4, 8) - 0.5) * 0.22) }
    });
}
/// Una calavera de luz: blanca por arriba y celeste por abajo.
fn skull_wisp(m: &mut Model, n: usize, at: V3, yaw: f32) {
    let (name, jaw) = (format!("petCalavera{n}"), format!("petCalaveraBoca{n}"));
    let late = n as f32 * 137.0;
    m.bone(&name, "petRonda", at)
        .turn([0.0, yaw, 0.0])
        .moves("", format!("math.sin(query.life_time * 150 + {late:.0}) * 0.9"), "")
        .rotates(format!("math.sin(query.life_time * 110 + {late:.0}) * 9"), format!("math.sin(query.life_time * 70 + {late:.0}) * 16"), format!("math.sin(query.life_time * 130 + {late:.0}) * 8"));
    let wisp: Paint = brush(move |s| {
        let up = (s.at[1] - at[1]) / 4.0 + 0.5;
        SPIRIT.glow(0.3 + up * 0.62 + (chance((s.at[0] * 1.6 + s.at[2]).floor() as i32, (s.at[1] * 1.6).floor() as i32, 5) - 0.5) * 0.22)
    });
    let face = art(
        Face::North,
        &["......", "......", "krkkrk", "krkkrk", "kkddkk", "..dd.."],
        [('k', lit(0x0E5C8C)), ('r', lit(0xFF2A3C)), ('d', lit(0x0B4468))],
        wisp.clone(),
    );
    let b = of(m, &name);
    b.block(at, [3.5, 3.3, 3.4], &face);
    b.block([at[0], at[1] - 1.95, at[2] - 1.0], [2.2, 0.8, 1.2], &wisp);
    m.bone(&jaw, &name, [at[0], at[1] - 1.8, at[2] + 0.4]).rotates(format!("6 + math.sin(query.life_time * 420 + {late:.0}) * 6 + {} * 0.5", q(JAW)), "", "");
    let b = of(m, &jaw);
    for (x, h) in [(-0.75, 0.9), (0.0, 1.5), (0.75, 1.1)] {
        b.block([at[0] + x, at[1] - 2.2 - h / 2.0, at[2] - 1.2], [0.5, h, 0.5], &wisp);
    }
}

// --- el demonio calavera ---

const SKULL: Beast = Beast { core: [0.0, 10.4], neck: [[0.0, 14.3], [0.0, 14.6], [0.1, 14.9], [0.1, 15.2]], jaw: [2.1, 16.7], hind: [0.2, 8.4], wide: [1.5, 1.45], back: [3.5, 3.3], ankle: 0.9, tail: [-1.7, 14.0], link: 3.3, deep: 37.0, size: 0.8, ..PLAIN };
const ASH: Ramp = Ramp([0x2C2B30, 0x46454B, 0x66656C, 0x88878F, 0xAEADB5, 0xE2E1E8]);
const VIOLET: Ramp = Ramp([0x2A0A52, 0x4F1A94, 0x7F35D6, 0xAE6BFF, 0xDAB6FF, 0xFFFFFF]);

/// Manos de hueso: palma y tres garras, al final del antebrazo.
fn claws_of(m: &mut Model, arm: &str, at: V3, long: f32, bone: &Paint) {
    let c = of(m, arm);
    c.block([at[0], at[1] - 0.4, at[2]], [1.5, 1.1, 1.3], bone);
    for (x, z, lean) in [(-0.55, -0.35, 6.0), (0.0, -0.5, 0.0), (0.55, -0.35, -6.0), (0.0, 0.55, 0.0)] {
        tilted(c, [at[0] + x, at[1] - 0.9 - long / 2.0, at[2] + z], [0.42, long, 0.42], [if z < 0.0 { -10.0 } else { 14.0 }, 0.0, lean], bone);
    }
}

fn skull_demon() -> Model {
    let mut m = robed(&SKULL);
    leg_bones(&mut m, &SKULL, "petCuerpo", "petCuerpo");
    let (cloth, bone, hem) = (|seed: u32| drape(PITCH, seed), |seed: u32, light: f32| slab_by(ASH, seed, 0.4, light), |seed: u32| slab_by(PITCH, seed, 0.75, 0.1));

    // Un pecho negro con las costillas por fuera, y la pelvis colgando.
    let c = of(&mut m, "petCuerpo");
    c.block([0.0, 12.0, 0.3], [4.2, 5.2, 2.8], &slab_by(PITCH, 3, 0.2, 0.0));
    c.block([0.0, 9.0, 0.6], [1.3, 2.4, 1.3], &bone(5, 0.0));
    for (i, (y, w)) in [(13.2, 2.45), (11.8, 2.65), (10.4, 2.3)].into_iter().enumerate() {
        for k in [1.0, -1.0] {
            let p = bone(7 + i as u32, 0.12);
            bar(c, [w * k, y + 0.5, 0.7], [w * 0.94 * k, y + 0.1, -1.3], 0.75, 0.75, 0.1, &p);
            bar(c, [w * 0.94 * k, y + 0.1, -1.3], [0.7 * k, y - 0.4, -1.75], 0.75, 0.75, 0.1, &p);
        }
    }
    c.block([0.0, 11.9, -1.7], [0.8, 3.8, 0.5], &bone(15, 0.1));
    c.block([0.0, 7.9, 0.4], [4.2, 1.4, 2.4], &bone(17, 0.05));
    // Entre las costillas late una llama fría.
    m.bone("petAnima", "petCuerpo", [0.0, 11.7, -1.0]).scales("1 + math.sin(query.life_time * 230) * 0.14").glows();
    of(&mut m, "petAnima").block([0.0, 11.7, -1.05], [2.2, 2.4, 1.0], &brush(|s| VIOLET.glow(if s.edge() { 0.3 } else { 0.8 })));
    // Esclavina de dos faldones que caen de los hombros, con el borde a jirones.
    let c = of(&mut m, "petCuerpo");
    c.block([0.0, 14.7, 0.2], [5.4, 1.2, 4.6], &hem(18));
    pair(c, [3.75, 13.7, 0.2], [4.2, 0.9, 5.4], [0.0, 0.0, 33.0], &hem(19));
    pair(c, [2.9, 14.6, 0.2], [2.8, 0.8, 4.8], [0.0, 0.0, 22.0], &hem(20));
    for k in [1.0, -1.0] {
        c.cube([5.25 * k - 0.3, 9.9, -2.4], [0.6, 3.0, 5.2], &rags(PITCH, 12.0, 9.9, 0.8, 25));
    }

    // La capa: un paño en medio y dos jirones a cada lado, cada uno a su aire.
    for i in 0..4 {
        let y = SKULL.tail[1] - SKULL.link * i as f32;
        let (whole, torn) = (cloth(29 + i as u32), rags(PITCH, y - 0.6, y - 3.5, 0.9, 27));
        of(&mut m, &format!("petFalda{i}")).cube([-2.9, y - SKULL.link - 0.35, 1.5], [5.8, SKULL.link + 0.7, 0.5], if i == 3 { &torn } else { &whole });
    }
    for (side, k) in [("I", 1.0), ("D", -1.0)] {
        for (n, (x, z, long, w)) in [(3.9, 1.4, 4.7, 2.6), (5.5, 0.4, 3.9, 2.4)].into_iter().enumerate() {
            let at = [x * k, 13.6 - n as f32 * 1.4, z + 0.3];
            let names = [format!("petJiron{n}{side}"), format!("petJironBajo{n}{side}")];
            let sway = |late: f32, by: f32| {
                let late = late + n as f32 * 71.0 + if k > 0.0 { 0.0 } else { 40.0 };
                (format!("{} * {by} + 4 + math.sin(query.life_time * {} + {late:.0}) * {}", q(TAIL), 128 + n * 31, 9.0 * by), format!("{} * {by} + math.sin(query.life_time * {} + {late:.0}) * {}", qx(TAIL + 1, -1.0), 96 + n * 27, 5.0 * by))
            };
            let (high, low) = (sway(0.0, 1.0), sway(-60.0, 1.5));
            m.bone(&names[0], "petCuerpo", at).rotates(high.0, "", high.1);
            m.bone(&names[1], &names[0], [at[0], at[1] - long, at[2]]).rotates(low.0, "", low.1);
            of(&mut m, &names[0]).cube([at[0] - w / 2.0, at[1] - long - 0.3, at[2] - 0.25], [w, long + 0.6, 0.5], &cloth(35 + n as u32));
            of(&mut m, &names[1]).cube([at[0] - w * 0.45, at[1] - long * 2.0, at[2] - 0.25], [w * 0.9, long, 0.5], &rags(PITCH, at[1] - long - 0.7, at[1] - long * 1.95, 0.8, 41 + n as u32));
        }
    }

    // Brazos de hueso, largos, con garras.
    let [left, right] = arms(&mut m, [4.75, 13.0, 0.1], 4.3);
    for ([upper, fore], k) in [(left, 1.0), (right, -1.0)] {
        let p = [4.75 * k, 13.0, 0.1];
        let c = of(&mut m, &upper);
        c.block([p[0], p[1] - 2.0, p[2]], [1.55, 4.6, 1.6], &bone(33, 0.0));
        let e = [p[0], p[1] - 4.3, p[2]];
        let c = of(&mut m, &fore);
        c.block([e[0], e[1], e[2]], [1.8, 1.2, 1.8], &bone(41, 0.16));
        c.block([e[0], e[1] - 2.2, e[2]], [1.4, 4.0, 1.4], &bone(37, 0.06));
        claws_of(&mut m, &fore, [e[0], e[1] - 4.1, e[2]], 1.8, &bone(43, 0.2));
    }
    // Dos piernas de hueso que cuelgan.
    for name in ["TI", "TD"] {
        let [hip, knee, heel, _] = ["petMuslo", "petPata", "petPie", "petDedos"].map(|n| joint(&m, &format!("{n}{name}")));
        of(&mut m, &format!("petMuslo{name}")).block([hip[0], hip[1] - 1.7, hip[2]], [1.5, 3.8, 1.5], &bone(45, 0.0));
        let c = of(&mut m, &format!("petPata{name}"));
        c.block(knee, [1.8, 1.3, 1.8], &bone(47, 0.16));
        c.block([knee[0], knee[1] - 1.6, knee[2]], [1.3, 3.2, 1.3], &bone(49, 0.04));
        let c = of(&mut m, &format!("petPie{name}"));
        c.block([heel[0], heel[1] - 0.25, heel[2] - 0.7], [1.6, 0.9, 2.3], &bone(51, 0.06));
        for x in [-0.55, 0.0, 0.55] {
            c.block([heel[0] + x, heel[1] - 0.4, heel[2] - 2.2], [0.42, 0.5, 0.9], &bone(52, 0.24));
        }
    }

    // Cabeza cuadrada y negra, y delante la calavera, a píxel gordo.
    let c = of(&mut m, "petCabeza");
    c.block([0.0, 19.4, 0.6], [7.4, 7.6, 6.2], &hem(53));
    c.block([0.0, 23.4, 0.8], [5.8, 0.9, 5.0], &hem(54));
    pair(c, [3.5, 19.0, -2.8], [1.0, 7.4, 1.2], [0.0; 3], &hem(55));
    c.block([0.0, 22.9, -2.8], [7.4, 1.0, 1.2], &hem(56));
    let (white, dark) = (rgb(0xF4F3F0), rgb(0x0B0A0D));
    let mask = art(
        Face::North,
        &[
            "ngWWWWWWWWgn", "gWWWWWWWWWWg", "wWWWWWWWWWWw", "gwWWWWWWWWwg", "gkkkkWWkkkkg", "wkkkkWWkkkkw", "wkkkkwwkkkkw", "gwkkwkkwkkwg", "ngwwwkkwwwgn", "ngwwwwwwwwgn",
            "ngwkwkkwkwgn", "nngkgkkgkgnn",
        ],
        [('W', white), ('w', rgb(0xC9C7C6)), ('g', rgb(0x8B8990)), ('k', dark), ('n', rgb(0x141319))],
        slab_by(ASH, 57, 0.3, 0.3),
    );
    c.block([0.0, 19.3, -3.1], [6.2, 6.8, 1.0], &mask);
    // Ceño, nariz y pómulos, con bulto.
    let pale = brush(move |s| if s.y == 0 || s.face == Face::Up { white } else { rgb(0xC9C7C6) });
    pair(c, [1.7, 20.85, -3.72], [2.7, 0.75, 0.6], [0.0, 0.0, -14.0], &pale);
    c.block([0.0, 19.9, -3.7], [0.95, 1.9, 0.4], &pale);
    pair(c, [2.3, 17.75, -3.68], [1.3, 0.8, 0.4], [0.0, 0.0, 12.0], &pale);
    teeth(c, [-2.0, 16.15, -3.35], [2.0, 16.15, -3.35], 6, 0.75, 0.5, -1.0, &pale);
    c.block([0.0, 16.3, -2.7], [4.2, 1.0, 0.4], &brush(|_| VIOLET.glow(0.22)));
    // Un solo punto blanco en cada cuenca: no hace falta más.
    stare(&mut m, "", [1.62, 19.2, -3.66], [0.72, 0.72, 0.22], [0.0; 3], &dot(lit(0xFFFFFF)), &dot(dark));
    let b = of(&mut m, "petBoca");
    b.block([0.0, 15.35, -2.9], [4.2, 1.1, 1.6], &slab_by(ASH, 59, 0.5, 0.34));
    teeth(b, [-1.7, 15.7, -3.45], [1.7, 15.7, -3.45], 5, 0.75, 0.5, 1.0, &pale);

    // Cuernos de antílope: salen casi tumbados, anillo a anillo, y acaban de pie.
    let line = curve(&[[2.9, 22.4], [5.5, 24.6], [8.2, 25.6], [10.3, 26.1], [11.5, 27.8], [11.7, 30.6]], 11);
    for k in [1.0, -1.0] {
        let c = of(&mut m, "petCabeza");
        for i in 0..11 {
            let t = i as f32 / 10.0;
            let (a, b) = (line[i], line[i + 1]);
            let fat = (2.7 - 1.75 * t) * if i % 2 == 0 { 1.0 } else { 0.78 };
            let z = 0.6 - 1.6 * t * t;
            let paint = slab_by(ASH, 61 + i as u32, 0.5, if i > 8 { 0.34 } else if i % 2 == 0 { 0.02 } else { -0.24 } + t * 0.16);
            bar(c, [a[0] * k, a[1], z], [b[0] * k, b[1], z - 0.2], fat, fat, 0.16, &paint);
        }
    }
    m
}

// --- el ángel de la muerte ---

const ANGEL: Beast = Beast { core: [0.0, 7.4], neck: [[0.0, 10.4], [0.0, 10.6], [0.1, 10.8], [0.1, 11.0]], jaw: [2.2, 12.0], tail: [0.0, 6.6], link: 1.5, deep: 28.0, size: 0.82, ..PLAIN };
const SHADE: Ramp = Ramp([0x070B0A, 0x0F1816, 0x1A2724, 0x2A3B36, 0x4A645C, 0xAECABF]);
/// Su encaje y su humo, más claros: si no, de lejos sería una mancha.
const LACE: Ramp = Ramp([0x1C2A26, 0x2C403A, 0x436058, 0x63877B, 0x95B8AB, 0xDCEEE6]);
const PALE: Ramp = Ramp([0x587068, 0x86A097, 0xB4C9C1, 0xD8E7E1, 0xF0F8F5, 0xFFFFFF]);

fn death_angel() -> Model {
    let mut m = robed(&ANGEL);
    let cloth = |seed: u32| drape(SHADE, seed);
    let stone = |seed: u32| slab_by(SHADE, seed, 0.85, 0.08);

    // Una campana de paño: hombros redondos, y abajo solo humo.
    let c = of(&mut m, "petCuerpo");
    c.block([0.0, 8.4, 0.2], [5.6, 4.0, 4.4], &cloth(3));
    c.block([0.0, 9.7, 0.2], [7.0, 1.7, 5.2], &stone(5));
    c.block([0.0, 10.8, 0.3], [5.2, 0.9, 4.2], &stone(6));
    pair(c, [3.85, 8.3, 0.3], [1.5, 3.6, 4.8], [0.0, 0.0, -13.0], &stone(7));
    c.cube([-4.1, 6.4, -2.7], [8.2, 2.7, 5.9], &rags(SHADE, 8.1, 6.4, 1.1, 9));
    for i in 0..4 {
        let (w, y) = (6.2 + i as f32 * 0.7, ANGEL.tail[1] - ANGEL.link * i as f32);
        let deep = 4.8 + i as f32 * 0.55;
        let b = of(&mut m, &format!("petFalda{i}"));
        if i < 3 {
            b.cube([-w / 2.0, y - 1.8, 0.2 - deep / 2.0], [w, 2.1, deep], &cloth(13 + i as u32));
        } else {
            b.cube([-w / 2.0, y - 2.7, 0.2 - deep / 2.0], [w, 3.0, deep], &rags(SHADE, y - 0.7, y - 2.6, 0.9, 17));
        }
    }
    // Los bajos: dos corros de humo que dan vueltas a contramano y, por dentro, luz blanca.
    for (i, (far, tall, speed)) in [(5.4, 4.0, 1.0), (4.3, 3.2, -2.0)].into_iter().enumerate() {
        let b = m.bone(&format!("petHumo{i}"), "petFalda2", [0.0, 0.0, 0.2]).rotates("", qx(TURN, speed), "");
        ring(b, [0.0, -0.9 + i as f32 * 0.3, 0.2], far, tall, 12, -12.0, move |u, v, _| smoke_edge(u, v, 11.0, 61 + i as u32, LACE));
    }
    let b = m.bone("petLumbre", "petFalda2", [0.0, 1.2, 0.2]).rotates("", qx(TURN, 3.0), "").glows();
    disc(b, [0.0, 1.2, 0.2], 3.9, |r, a, _| {
        let swirl = cloud((a / 60.0 + r * 2.4).rem_euclid(6.0), r * 4.0, 5);
        if r > 1.0 { CLEAR } else { PALE.glow((0.95 - r * 0.9 + (swirl - 0.5) * 0.5).clamp(0.0, 1.0)) }
    });

    // Mangas anchas que se juntan delante, y dentro los dedos.
    let [left, right] = arms(&mut m, [3.7, 9.6, -0.6], 2.7);
    for ([upper, fore], k) in [(left, 1.0), (right, -1.0)] {
        let p = [3.7 * k, 9.6, -0.6];
        of(&mut m, &upper).block([p[0], p[1] - 1.2, p[2]], [2.3, 3.6, 2.7], &cloth(19));
        let e = [p[0], p[1] - 2.7, p[2]];
        let name = format!("petManga{}", if k > 0.0 { "I" } else { "D" });
        m.bone(&name, &fore, e).turn([-56.0, 42.0 * k, 0.0]);
        let c = of(&mut m, &name);
        c.block([e[0], e[1] - 1.5, e[2]], [2.9, 3.8, 3.0], &cloth(21));
        c.block([e[0], e[1] - 3.45, e[2]], [2.2, 0.2, 2.3], &dot(rgb(0x030504)));
        for x in [-0.6, 0.0, 0.6] {
            c.block([e[0] + x, e[1] - 4.0, e[2] - 0.2], [0.42, 1.5, 0.42], &bony(PALE, 23));
        }
    }

    // Capucha en punta: cinco lados, a dos aguas, y el pico que cae por detrás.
    let c = of(&mut m, "petCabeza");
    c.block([0.0, 13.9, 0.6], [6.8, 5.8, 6.0], &stone(31));
    pair(c, [2.95, 13.6, -3.0], [1.4, 6.4, 1.6], [0.0; 3], &stone(39));
    c.block([0.0, 17.2, 0.4], [4.8, 1.7, 6.4], &stone(33));
    c.block([0.0, 18.5, 0.5], [2.4, 1.5, 6.0], &stone(35));
    pair(c, [2.15, 17.75, -0.1], [5.3, 1.1, 7.8], [0.0, 0.0, 42.0], &stone(37));
    c.block([0.0, 19.75, -0.2], [1.3, 1.2, 7.4], &stone(36));
    tilted(c, [0.0, 18.7, 4.5], [2.6, 1.7, 3.2], [-30.0, 0.0, 0.0], &stone(38));
    tilted(c, [0.0, 17.0, 6.4], [1.6, 1.3, 2.6], [-58.0, 0.0, 0.0], &stone(40));
    c.block([0.0, 11.0, -2.6], [5.6, 0.9, 1.9], &stone(41));
    // La cara, hundida: una calavera que apenas se ve y dos ojos blancos.
    let (g, d, n) = (rgb(0x64807A), rgb(0x33453F), rgb(0x040605));
    let face = art(
        Face::North,
        &["nnnddddnnn", "nddggggddn", "ndggggggdn", "dggggggggd", "dgnnggnngd", "gnnnggnnng", "gnnngdnnng", "dggdnndggd", "ndggnnggdn", "nngngngngn", "nngngngngn"],
        [('g', g), ('d', d), ('n', n)],
        dot(n),
    );
    c.block([0.0, 14.4, -2.35], [4.7, 6.6, 0.5], &face);
    let eye = brush(|s| if s.x * 2 < s.w { lit(0xFFFFFF) } else { lit(0xD9F4EA) });
    stare(&mut m, "", [1.3, 14.35, -2.72], [1.05, 0.72, 0.24], [0.0, 0.0, -16.0], &eye, &dot(n));
    let b = of(&mut m, "petBoca");
    b.block([0.0, 11.5, -2.5], [2.9, 0.8, 0.8], &slab_by(SHADE, 45, 0.5, 0.3));
    teeth(b, [-1.1, 11.8, -2.8], [1.1, 11.8, -2.8], 5, 0.5, 0.34, 1.0, &dot(rgb(0x5D756E)));

    // Alas de hueso: el brazo gordo y la membrana hecha encaje, más rota abajo.
    let f = fan(
        &[[0.0, 0.0], [3.6, 3.6], [8.0, 4.4]],
        &[&[[11.0, 2.4], [12.8, -2.2], [12.4, -7.6]], &[[9.2, 0.6], [9.4, -4.6], [8.4, -9.6]], &[[6.8, 0.8], [6.2, -4.4], [5.0, -8.8]], &[[4.2, 1.2], [3.4, -3.0], [2.2, -6.6]]],
        [0.5, -4.4],
        0.2,
    );
    for k in [1.0, -1.0] {
        let bone = slab_by(LACE, 51, 0.5, 0.12);
        let mut ribs = f.ribs([1.7, 1.4], [0.9, 0.4], &bone);
        for p in [[3.6, 3.6], [8.0, 4.4]] {
            ribs.push(Rib { line: vec![[p[0] - 0.7, p[1]], [p[0] + 0.7, p[1]]], thick: [2.1, 2.1], z: 0.0, paint: slab_by(LACE, 53, 0.5, 0.3) });
        }
        ribs.push(Rib { line: vec![[8.0, 4.6], [8.7, 7.0]], thick: [0.9, 0.45], z: 0.0, paint: bony(PALE, 55) });
        let web = webbing(&f, LACE, 0.5, 57);
        sail(&mut m, k, "petCuerpo", [1.7 * k, 9.6, 2.7], false, &[3.4, 6.2, 9.2], f.frame(), &ribs, move |p, s| {
            let c = web(p, s);
            // Agujeros alargados, de canto claro, cada vez más juntos.
            let v = [(p[0] * 2.0).floor() / 2.0, (p[1] * 2.0).floor() / 2.0];
            let hole = cloud(v[0] * 0.95 + 3.0, v[1] * 0.62, 59) + (2.0 - p[1]).max(0.0) * 0.022;
            if c[3] == 0 || hole > 0.68 { CLEAR } else if hole > 0.6 { LACE.at(0.8) } else { c }
        });
    }

    // Al desvanecerse, diez bocanadas de humo que salen despedidas y un aro blanco.
    for i in 0..10 {
        let (s, co) = (i as f32 * 108.0f32).to_radians().sin_cos();
        let (name, up) = (format!("petFuegoHumo{i}"), 2.5 + i as f32 * 1.5);
        let go = |v: f32| format!("{} * {v:.2}", q(STAR));
        let b = m.bone(&name, "lexPet", [0.0, up, 0.0]).moves(go(s * 8.0), go(4.5), go(co * 8.0)).rotates(qx(TURN, 1.0), "", qx(TURN, 1.0));
        // Crece de golpe y se va deshaciendo.
        b.scales(format!("math.min(1, {0} * 5) * (1 - {0} * {0})", q(STAR)));
        let puff = slab_by(LACE, 71 + i as u32, 0.5, 0.1 + (i % 3) as f32 * 0.12);
        for w in [[5.0, 3.6, 3.6], [3.6, 5.0, 3.6], [3.6, 3.6, 5.0]] {
            b.block([0.0, up, 0.0], w, &puff);
        }
    }
    let b = m.bone("petFuegoAro", "lexPet", [0.0, 8.0, 0.0]).rotates("", qx(TURN, -1.0), "");
    (b.motion.scale, b.glow) = ([format!("0.3 + {} * 1.7", q(STAR + 1)), format!("4 * {0} * (1 - {0})", q(STAR + 1)), format!("0.3 + {} * 1.7", q(STAR + 1))], true);
    ring(b, [0.0, 7.4, 0.0], 8.0, 1.2, 16, 0.0, |u, v, _| if (u * 32.0).fract() > 0.86 { CLEAR } else { PALE.glow(0.5 + v * 0.5) });
    m
}

// --- el demonio de la túnica ---

const FIEND: Beast = Beast { core: [0.0, 9.4], neck: [[0.0, 14.6], [0.2, 15.0], [0.4, 15.4], [0.5, 15.8]], jaw: [3.0, 16.6], tail: [0.0, 8.8], link: 2.3, deep: 34.0, size: 0.92, ..PLAIN };
const CURSED: Ramp = Ramp([0x0A0608, 0x140C10, 0x20131A, 0x311E28, 0x4E3340, 0xA57F92]);
const SULFUR: Ramp = Ramp([0x5A3A02, 0x9C6A06, 0xDCA012, 0xFFD23A, 0xFFEE9A, 0xFFFFFF]);

fn robe_demon() -> Model {
    let mut m = robed(&FIEND);
    let cloth = |seed: u32| drape(CURSED, seed);
    let horny = |seed: u32| slab_by(CURSED, seed, 0.7, 0.05);
    let claw = bony(BONES, 3);

    let c = of(&mut m, "petCuerpo");
    c.block([0.0, 12.0, 0.2], [5.2, 5.4, 3.6], &cloth(5));
    c.block([0.0, 14.4, 0.3], [7.2, 1.8, 4.8], &horny(7));
    pair(c, [4.2, 14.6, 0.3], [2.4, 2.4, 4.2], [0.0, 0.0, -14.0], &horny(9));
    // Púas en las hombreras.
    for k in [1.0, -1.0] {
        bar(c, [4.4 * k, 15.4, 0.3], [6.2 * k, 18.0, 0.8], 1.2, 1.2, 0.1, &horn(BONES, 15.0, 18.4, 1));
        bar(c, [3.4 * k, 15.4, 1.6], [4.4 * k, 17.2, 2.6], 0.9, 0.9, 0.1, &horn(BONES, 15.0, 18.0, 1));
    }
    c.cube([-3.9, 11.8, -2.35], [7.8, 2.9, 0.5], &rags(CURSED, 13.2, 11.8, 1.0, 11));
    // Una ristra de ojos por el pecho, que parpadean cuando quieren.
    for (i, (x, y, w)) in [(0.0, 12.6, 1.5), (-1.4, 11.4, 1.0), (1.3, 11.0, 1.1), (-0.3, 10.2, 0.9)].into_iter().enumerate() {
        let name = format!("petOjo{i}");
        let b = m.bone(&name, "petCuerpo", [x, y, -1.75]);
        b.motion.scale = ["1".into(), format!("math.clamp(math.abs(math.sin(query.life_time * {} + {})) * 7, 0.08, 1)", 41 + i * 13, i * 53), "1".into()];
        b.glow = true;
        b.block([x, y, -1.75], [w, w * 0.62, 0.4], &brush(|s| if (s.uv()[0] - 0.5).abs() < 0.2 { rgb(0x140A02) } else { lit(0xFFD23A) }));
    }
    for i in 0..4 {
        let (w, y) = (5.0 + i as f32 * 0.7, FIEND.tail[1] + 0.8 - FIEND.link * i as f32);
        let b = of(&mut m, &format!("petFalda{i}"));
        let deep = 3.8 + i as f32 * 0.55;
        if i < 3 {
            b.cube([-w / 2.0, y - 2.6, 0.2 - deep / 2.0], [w, 3.1, deep], &cloth(13 + i as u32));
            b.cube([-w / 2.0 - 0.3, y - 3.2, 0.2 - deep / 2.0 - 0.3], [w + 0.6, 2.4, deep + 0.6], &rags(CURSED, y - 1.4, y - 3.2, 0.9, 17 + i as u32));
        } else {
            b.cube([-w / 2.0, y - 3.6, 0.2 - deep / 2.0], [w, 4.0, deep], &rags(CURSED, y - 0.9, y - 3.5, 0.8, 23));
        }
    }
    // Brazos largos de manos huesudas.
    let [left, right] = arms(&mut m, [4.2, 14.0, 0.0], 4.8);
    for ([upper, fore], k) in [(left, 1.0), (right, -1.0)] {
        let p = [4.2 * k, 14.0, 0.0];
        let c = of(&mut m, &upper);
        c.block([p[0], p[1] - 2.2, p[2]], [2.0, 5.2, 2.2], &cloth(25));
        let e = [p[0], p[1] - 4.8, p[2]];
        let c = of(&mut m, &fore);
        c.cube([e[0] - 1.3, e[1] - 3.4, e[2] - 1.3], [2.6, 3.8, 2.8], &rags(CURSED, e[1] - 1.8, e[1] - 3.4, 0.7, 27));
        c.block([e[0], e[1] - 2.6, e[2]], [1.0, 4.4, 1.0], &claw);
        claws_of(&mut m, &fore, [e[0], e[1] - 4.8, e[2]], 2.6, &claw);
    }
    // Cabeza de cabra sin labios: frente ancha, hocico y tres pares de ojos.
    let c = of(&mut m, "petCabeza");
    c.block([0.0, 18.6, -0.6], [6.6, 5.6, 5.8], &horny(31));
    c.block([0.0, 17.2, -4.4], [4.4, 3.2, 3.4], &horny(33));
    c.block([0.0, 19.2, -4.0], [2.4, 0.8, 3.0], &horny(35));
    c.block([0.0, 21.2, 0.6], [4.8, 1.0, 5.0], &horny(37));
    tilted(c, [0.0, 20.0, 3.4], [6.0, 6.6, 1.2], [-14.0, 0.0, 0.0], &rags(CURSED, 18.2, 16.8, 1.0, 39));
    for k in [1.0, -1.0] {
        // Cuernos en media luna, de punta blanca.
        let line = flips(&[[2.2, 20.8, -0.4], [4.8, 22.6, 0.2], [6.4, 25.4, 0.0], [6.0, 28.4, -1.2], [4.4, 30.4, -2.4]], k);
        let paint = |s: u32| {
            let (dark, tip) = (slab_by(CURSED, s, 0.5, 0.12), bony(BONES, s));
            brush(move |p: &crate::model::Spot| if p.at[1] > 26.9 { tip(p) } else { dark(p) })
        };
        for (i, w) in [2.2, 1.9, 1.5, 1.0].into_iter().enumerate() {
            bar(c, line[i], line[i + 1], w, w, 0.3, &paint(41 + i as u32));
        }
        c.block([1.0 * k, 17.6, -6.15], [0.6, 0.5, 0.2], &dot(rgb(0x050305)));
        teeth(c, [1.9 * k, 15.8, -3.4], [1.9 * k, 15.8, -5.8], 4, 0.9, 0.42, -1.0, &claw);
        tilted(c, [3.6 * k, 18.0, 0.0], [1.6, 0.9, 2.4], [0.0, -30.0 * k, -26.0 * k], &horny(47));
        // El ceño, que baja hacia el hocico.
        tilted(c, [2.0 * k, 20.95, -3.5], [3.5, 0.9, 1.3], [0.0, 0.0, -24.0 * k], &horny(48));
        for (x, y, w) in [(2.86, 17.9, 0.95), (2.78, 16.7, 0.7)] {
            tilted(c, [x * k, y, -3.55], [w, w * 0.55, 0.3], [0.0, 0.0, -26.0 * k], &dot(lit(0xFFB91E)));
        }
    }
    teeth(of(&mut m, "petCabeza"), [-1.6, 15.8, -5.9], [1.6, 15.8, -5.9], 6, 0.9, 0.4, -1.0, &claw);
    let eye = brush(|s| if s.y == 0 { lit(0xFFF3B0) } else { lit(0xFFD23A) });
    stare(&mut m, "", [2.0, 19.75, -3.62], [2.5, 1.3, 0.5], [0.0, 0.0, -24.0], &eye, &horny(49));
    let b = of(&mut m, "petBoca");
    b.block([0.0, 15.0, -3.8], [3.8, 1.0, 4.4], &horny(51));
    b.block([0.0, 15.56, -3.8], [2.8, 0.16, 3.8], &brush(|_| SULFUR.glow(0.32)));
    teeth(b, [-1.4, 15.5, -5.7], [1.4, 15.5, -5.7], 5, 0.8, 0.4, 1.0, &claw);
    breath(&mut m, "", [0.0, 15.7, -6.2], SULFUR);

    // Alas de murciélago, rotas, abiertas hacia arriba.
    let f = fan(&[[0.0, 0.0], [3.6, 4.6], [6.6, 9.4]], &[&[[10.6, 9.6], [14.4, 6.6], [16.6, 1.4]], &[[9.6, 5.6], [11.8, 0.4], [12.0, -5.0]], &[[7.2, 3.6], [7.4, -2.0], [6.4, -7.4]]], [0.4, -5.0], 0.3);
    let skin = Ramp([0x10070B, 0x210E16, 0x381825, 0x552638, 0x823E55, 0xC97F98]);
    for k in [1.0, -1.0] {
        let mut ribs = f.ribs([1.6, 1.2], [1.0, 0.5], &horny(61));
        ribs.push(Rib { line: vec![[6.6, 9.2], [6.2, 12.4]], thick: [1.0, 0.5], z: 0.0, paint: claw.clone() });
        sail(&mut m, k, "petCuerpo", [1.6 * k, 13.4, 2.2], false, &[4.2, 7.6, 11.4], f.frame(), &ribs, webbing(&f, skin, 1.0, 63));
    }
    pit(&mut m, 7.0, SULFUR, 0xFFD23A);

    // El círculo de la invocación: dos aros, runas y una estrella de siete puntas.
    let star: Vec<P2> = (0..=7).map(|j| (j as f32 * 3.0 / 7.0 * std::f32::consts::TAU).sin_cos()).map(|(s, c)| [s * 0.72, c * 0.72]).collect();
    let b = m.bone("petFuegoRunas", "lexPet", [0.0, 0.2, 0.0]).rotates("", qx(TURN, -1.0), "").scales(q(STAR)).glows();
    disc(b, [0.0, 0.2, 0.0], 11.0, move |r, a, _| {
        let (s, c) = a.to_radians().sin_cos();
        let rune = (0.79..0.9).contains(&r) && (a / 24.0).rem_euclid(1.0) < 0.62 && chance((a / 5.0) as i32, (r * 30.0) as i32, 5) < 0.56;
        if (0.94..1.0).contains(&r) || (0.71..0.755).contains(&r) {
            SULFUR.glow(0.72)
        } else if rune || r < 0.72 && near(&star, [r * s, r * c]).0 < 0.022 {
            SULFUR.glow(0.5)
        } else {
            CLEAR
        }
    });
    // Aros de letras que suben por él, y siete llamas en las puntas.
    for i in 0..3 {
        let age = format!("math.mod({} + {:.2}, 1)", q(STAR + 1), i as f32 / 3.0);
        let b = m.bone(&format!("petFuegoAnillo{i}"), "lexPet", [0.0; 3]).moves("", format!("{age} * 25"), "").rotates("", qx(TURN, [1.0, -2.0, 3.0][i]), "");
        b.scales(format!("{} * (1.1 - {age} * 0.5) * math.min(1, (1 - {age}) * 5)", q(STAR + 2))).glows();
        ring(b, [0.0; 3], 8.4, 1.6, 14, 0.0, move |u, v, _| {
            let on = chance((u * 84.0) as i32, (v * 4.0) as i32, 9 + i as u32) < 0.5 && (u * 14.0).fract() < 0.72;
            if on { SULFUR.glow(0.75 - v * 0.3) } else { CLEAR }
        });
    }
    let b = m.bone("petFuegoVelas", "petFuegoRunas", [0.0, 0.2, 0.0]);
    (b.motion.scale, b.glow) = (["1".into(), format!("{} * (1 + math.sin(query.life_time * 900) * 0.18)", q(STAR + 2)), "1".into()], true);
    for j in 0..7 {
        let (s, c) = (j as f32 / 7.0 * std::f32::consts::TAU).sin_cos();
        for (w, h) in [(1.3, 2.6), (0.7, 4.4)] {
            b.block([s * 7.9, 0.2 + h / 2.0, c * 7.9], [w, h, w], &brush(move |p| SULFUR.glow(0.95 - (p.at[1] - 0.2) / 4.4 * 0.7)));
        }
    }
    m
}

// --- la lista ---

const GHOSTLY: &[(Act, f32)] = &[(Act::Peek, 1.6), (Act::Reap, 2.2), (Act::Stroll, 1.0), (Act::Roar, 0.9)];
const HAUNT: &[(Act, f32)] = &[(Act::Strike, 1.7), (Act::Roar, 1.3), (Act::Flutter, 1.2), (Act::Stroll, 1.2)];
const PUPPET: &[(Act, f32)] = &[(Act::Strike, 1.5), (Act::Roar, 1.3), (Act::Circle, 1.0), (Act::Stroll, 1.2)];
const SOLEMN: &[(Act, f32)] = &[(Act::Flutter, 1.8), (Act::Circle, 1.4), (Act::Roar, 0.8), (Act::Stroll, 1.2)];

pub static ALL: [Pet; 4] = [
    pet("pet-reaper", "La Muerte", shines(temper(Nature::Ghost, GHOSTLY, 1.45, 0.0, 1.15), Star::Hide, 15.0), Rig::Reaper(DEATH), death),
    pet("pet-deathangel", "Ángel de la Muerte", shines(beats(temper(Nature::Flyer, SOLEMN, 1.45, 1.0, 0.75), 0.42), Star::Shroud, 24.0), Rig::Reaper(ANGEL), death_angel),
    pet("pet-skulldemon", "Demonio Calavera", shines(temper(Nature::Flyer, PUPPET, 1.42, 0.5, 0.95), Star::Tilt, 10.0), Rig::Reaper(SKULL), skull_demon),
    pet("pet-demon", "Demonio de la Túnica", shines(temper(Nature::Ghost, HAUNT, 1.75, 0.0, 1.1), Star::Ritual, 23.0), Rig::Reaper(FIEND), robe_demon),
];
