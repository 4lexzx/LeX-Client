//! Las de túnica: flotan a ras de suelo, se hunden en un pozo de sombra y salen
//! por otro lado.

use super::brain::{Act, Nature, Star};
use super::kit::*;
use super::rig::*;
use super::{Pet, beats, pet, shines, temper};
use crate::craft::{P2, Plane, curve, inside, near};
use crate::model::{Face, Model, Paint, Rgba, Spot, V3};
use crate::paint::{CLEAR, Ramp, brush, chance, cloud, lit, rgb};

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

// --- paños ---

/// Paño casi negro y liso, con un pliegue de vez en cuando.
fn sable(r: Ramp, seed: u32) -> Paint {
    brush(move |s| {
        let side = match s.face {
            Face::Up => 0.12,
            Face::Down => -0.2,
            Face::East | Face::West => -0.08,
            _ => 0.0,
        };
        let (x, y) = (s.x / 2, s.y / 2);
        let fold = cloud(x as f32 * 0.55 + s.face as i32 as f32 * 7.0, y as f32 * 0.09, seed) - 0.5;
        r.at(0.3 + side + fold * 0.34)
    })
}
/// El mismo paño con el canto perfilado, apenas más claro.
fn edged(r: Ramp, seed: u32, light: f32) -> Paint {
    let cloth = sable(r, seed);
    brush(move |s| {
        let (x, y, w, h) = (s.x / 2, s.y / 2, (s.w + 1) / 2, (s.h + 1) / 2);
        let line = if w.min(h) < 3 { y == 0 } else { x == 0 || y == 0 || x == w - 1 || y == h - 1 };
        if line && s.face != Face::Down && chance(x + s.face as i32 * 31, y, seed) > 0.12 { r.at(0.7 + light) } else { cloth(s) }
    })
}
/// Un listón cuyo perfil claro solo corre a lo largo, sin marcar las juntas: por los
/// lados (`axis` 0) o por arriba (1).
fn piped(r: Ramp, seed: u32, axis: usize, light: f32) -> Paint {
    let cloth = sable(r, seed);
    brush(move |s| {
        let (x, y, w) = (s.x / 2, s.y / 2, (s.w + 1) / 2);
        let line = match (s.face, axis) {
            (Face::Up, 1) => true,
            (Face::North | Face::South, 0) => x == 0 || x == w - 1,
            (Face::North | Face::South, _) => y == 0,
            _ => false,
        };
        if line { r.at(0.7 + light) } else { cloth(s) }
    })
}

// --- la Muerte ---

const DEATH: Beast = Beast { core: [0.0, 13.0], neck: [[0.8, 19.0], [1.4, 19.5], [2.0, 19.9], [2.6, 20.3]], jaw: [4.4, 20.6], tail: [0.0, 12.0], link: 2.8, deep: 35.0, size: 0.8, ..PLAIN };
const SHROUD: Ramp = Ramp([0x06080F, 0x0A0E1A, 0x101728, 0x18223A, 0x2C3D62, 0x6B8AC4]);

fn death() -> Model {
    let mut m = robed(&DEATH);
    let cloth = |seed: u32| sable(SHROUD, seed);
    let torn = |from: f32, to: f32, every: f32, seed: u32| rags(SHROUD, from, to, every, seed);

    // Encorvada: el pecho echado hacia delante y la joroba por encima de la nuca.
    let c = of(&mut m, "petCuerpo");
    c.block([0.0, 13.4, 0.3], [4.4, 3.6, 3.4], &cloth(3));
    tilted(c, [0.0, 16.8, 0.0], [5.2, 5.4, 4.0], [16.0, 0.0, 0.0], &cloth(4));
    tilted(c, [0.0, 19.4, -0.1], [5.6, 2.6, 4.6], [24.0, 0.0, 0.0], &cloth(5));
    tilted(c, [0.0, 20.2, 0.9], [3.6, 1.8, 3.0], [34.0, 0.0, 0.0], &cloth(6));
    c.block([0.0, 13.2, -1.6], [2.0, 5.0, 0.3], &dot(rgb(0x020306)));
    for k in [1.0, -1.0] {
        // Hombros en punta, y la esclavina rota por capas.
        bar(c, [1.4 * k, 20.4, -0.2], [4.9 * k, 18.6, -1.0], 1.7, 3.8, 0.2, &piped(SHROUD, 7, 0, 0.0));
        bar(c, [4.6 * k, 18.9, -0.9], [6.0 * k, 19.3, -0.3], 0.9, 1.5, 0.1, &cloth(8));
        for (x, y, z, w, long, lean) in [(3.9, 18.2, -0.6, 3.6, 5.4, 16.0), (3.2, 18.6, 0.9, 3.4, 7.0, 9.0)] {
            c.cube([x * k - w / 2.0, y - long, z - 2.0], [w, long, 4.0], &torn(y - long * 0.45, y - long + 0.1, 0.8, 11 + long as u32)).spun([x * k, y, z], [6.0, 0.0, lean * k]);
        }
    }
    // Lo que cuelga por la espalda, largo y deshecho.
    c.cube([-2.9, 9.4, 1.5], [5.8, 10.4, 1.0], &torn(13.6, 9.5, 1.0, 15)).spun([0.0, 19.6, 1.9], [-9.0, 0.0, 0.0]);

    // La túnica: cuatro vueltas de paño, cada una más ancha y montada en la de abajo,
    // todas acabadas en jirones. Por la raja de delante no se ve nada.
    for i in 0..4 {
        let (n, y) = (i as f32, DEATH.tail[1] - DEATH.link * i as f32);
        let (w, deep) = (4.8 + n * 1.25, 3.8 + n * 1.05);
        let (long, last) = (if i < 3 { 4.6 } else { 4.4 }, i == 3);
        let b = of(&mut m, &format!("petFalda{i}"));
        b.cube([-w / 2.0 + 0.5, y - long + 0.6, 0.3 - deep / 2.0 + 0.5], [w - 1.0, long, deep - 1.0], &if last { rags(PITCH, y - 1.0, y - long + 0.7, 0.7, 23) } else { sable(PITCH, 21 + i as u32) });
        b.cube([-w / 2.0, y - long, 0.3 - deep / 2.0], [w, long + 0.7, deep], &torn(y - long * if last { 0.16 } else { 0.5 }, y - long + 0.1, 0.9, 25 + i as u32));
        // Dos tiras sueltas por delante que dejan la raja en medio.
        for k in [1.0, -1.0] {
            let x = (0.75 + w * 0.16) * k;
            b.cube([x - w * 0.15, y - long - 0.3, -deep / 2.0 - 0.1], [w * 0.3, long + 0.9, 0.4], &torn(y - long * 0.55, y - long - 0.2, 0.7, 31 + i as u32)).spun([x, y, -deep / 2.0], [-5.0, 0.0, 3.0 * k]);
            b.cube([(w / 2.0 + 0.1) * k - 0.2, y - long - 0.2, 0.3 - deep * 0.34], [0.4, long + 0.7, deep * 0.68], &torn(y - long * 0.55, y - long - 0.1, 0.8, 35 + i as u32)).spun([w / 2.0 * k, y, 0.3], [0.0, 0.0, 5.0 * k]);
        }
        b.block([0.0, y - long * 0.4, -deep / 2.0 + 0.24], [1.5 + n * 0.2, long * 0.9, 0.16], &dot(rgb(0x020306)));
    }

    // La capucha: pequeña, a dos aguas, con el pico echado sobre la cara. Un sexto de
    // su altura, como la de un adulto.
    let c = of(&mut m, "petCabeza").scales("0.86");
    c.block([0.0, 21.9, -3.4], [3.2, 3.6, 3.4], &dot(rgb(0x010103)));
    for k in [1.0, -1.0] {
        bar(c, [1.8 * k, 20.2, -4.0], [2.0 * k, 22.6, -4.0], 0.8, 4.9, 0.2, &cloth(41));
        bar(c, [2.0 * k, 22.4, -4.0], [0.0, 24.6, -4.0], 0.8, 5.2, 0.25, &cloth(42));
        // El marco, y el pico.
        bar(c, [1.5 * k, 20.0, -6.4], [1.8 * k, 22.5, -6.7], 0.9, 0.8, 0.1, &piped(SHROUD, 43, 0, 0.0));
        bar(c, [1.8 * k, 22.3, -6.7], [0.0, 24.5, -7.3], 0.9, 1.0, 0.25, &piped(SHROUD, 44, 0, 0.0));
        tilted(c, [1.4 * k, 21.7, -1.5], [1.8, 3.9, 0.9], [0.0, 30.0 * k, 0.0], &cloth(45));
    }
    bar(c, [0.0, 24.5, -6.4], [0.0, 23.7, -8.7], 1.3, 0.9, 0.1, &edged(SHROUD, 46, 0.0));
    c.block([0.0, 21.6, -1.3], [2.8, 3.8, 0.8], &cloth(47));
    // La punta de atrás, que cae.
    bar(c, [0.0, 24.2, -2.4], [0.0, 23.4, 0.6], 2.2, 1.5, 0.2, &cloth(48));
    bar(c, [0.0, 23.5, 0.3], [0.0, 21.8, 2.2], 1.3, 1.0, 0.1, &cloth(49));
    c.block([0.0, 19.8, -4.2], [3.4, 0.9, 3.6], &cloth(50));
    // La nuca, que une la capucha con la joroba.
    tilted(c, [0.0, 22.1, 0.1], [2.3, 2.9, 3.4], [-24.0, 0.0, 0.0], &cloth(51));
    // Dos rendijas rojas, y nada más.
    let eye = brush(|s| lit(if s.x * 2 < s.w { BLOOD[0] } else { BLOOD[1] }));
    stare(&mut m, "", [0.8, 22.0, -5.16], [0.95, 0.34, 0.14], [0.0, 0.0, -15.0], &eye, &dot(rgb(0x010103)));

    // Las mangas, las manos y la guadaña van juntas: al segar gira todo sobre el pecho.
    m.bone("petManos", "petCuerpo", [0.0, 16.5, 0.0]).rotates(q(SCYTHE), q(SCYTHE + 1), "");
    let hold = [0.0, 13.6, -5.4];
    let b = of(&mut m, "petManos");
    let bone = bony(BONES, 61);
    // El mango va inclinado 58 grados: por dónde pasa a cada distancia de su centro.
    let (sl, cl) = 58.0f32.to_radians().sin_cos();
    let along = |u: f32, off: f32, z: f32| [hold[0] - sl * u + cl * off, hold[1] + cl * u + sl * off, hold[2] + z];
    for (k, u) in [(-1.0, 4.6), (1.0, -4.4)] {
        let (grip, elbow) = (along(u, 0.0, 0.5), [5.9 * k, 14.4 + u * 0.25, -1.6]);
        bar(b, [2.9 * k, 18.3, -0.5], elbow, 2.6, 2.8, 0.3, &cloth(63));
        bar(b, elbow, grip, 1.9, 2.1, 0.1, &cloth(64));
        // Vuelo de la manga, roto.
        let mid: V3 = std::array::from_fn(|i| elbow[i] * 0.4 + grip[i] * 0.6);
        b.cube([mid[0] - 1.3, mid[1] - 4.4, mid[2] - 1.3], [2.6, 4.6, 2.6], &torn(mid[1] - 1.4, mid[1] - 4.3, 0.7, 65));
        // Cuatro dedos finos que rodean el mango.
        for i in 0..4 {
            let v = u + (i as f32 - 1.5) * 0.52;
            bar(b, along(v, 0.75, -0.62), along(v, -0.75, -0.62), 0.3, 0.32, 0.0, &bone);
            bar(b, along(v, -0.75, -0.6), along(v, -0.62, 0.4), 0.3, 0.32, 0.0, &bone);
        }
        bar(b, along(u - 0.9 * k, 0.8, 0.1), along(u + 0.9 * k, 0.8, 0.1), 0.5, 0.9, 0.0, &bone);
    }
    scythe(&mut m, "petManos", hold);

    // El tajo: una media luna de luz que barre por delante.
    let b = m.bone("petTajo", "petCuerpo", [0.0, 13.0, 0.0]).turn([-8.0, 0.0, 12.0]).scales(q(SLASH));
    b.glow = true;
    let arc = |r: f32, a: f32, thin: f32| {
        // De frente es 180°: ocupa media vuelta y se afila al final.
        let t = ((a.rem_euclid(360.0) - 70.0) / 200.0).clamp(0.0, 1.0);
        let wide = (t * (1.0 - t) * 4.0).sqrt() * thin * (0.35 + t * 0.65);
        let far = 0.93 - r;
        if !(0.002..0.998).contains(&t) || far < 0.0 || far > wide { None } else { Some(far / wide.max(0.01)) }
    };
    disc(b, [0.0, 13.0, 0.0], 18.0, move |r, a, _| arc(r, a, 0.3).map_or(CLEAR, |d| SPIRIT.glow(1.0 - d * 0.8)));

    // Dos almas en pena, calaveras envueltas en llama fría, que la rondan a ras de suelo.
    m.bone("petRonda", "lexPet", [0.0, 5.6, 0.0]).rotates("", q(ORBIT), "").scales(q(ORBIT + 1));
    for (n, k) in [1.0, -1.0].into_iter().enumerate() {
        soul(&mut m, n, [0.0, 5.6, 10.0 * k], if k > 0.0 { 90.0 } else { -90.0 });
    }
    pit(&mut m, 8.2, SPIRIT, BLOOD[0]);
    m
}

/// La guadaña, dibujada derecha y cogida por `at`: más larga que ella, con el mango
/// nudoso y una hoja ancha, curva y casi blanca.
fn scythe(m: &mut Model, parent: &str, at: V3) {
    let b = m.bone("petGuadana", parent, at).turn([0.0, 0.0, -58.0]).rotates("", "", q(SCYTHE + 2));
    let (wood, steel) = (sable(SHAFT, 71), slab_by(BLADE, 73, 0.2, 0.0));
    let y = at[1];
    // Un poco torcido, como una rama.
    let knots = [[-0.35, -11.0], [0.15, -5.6], [-0.1, 0.0], [0.2, 6.0], [-0.15, 11.4], [0.1, 16.2]];
    for w in knots.windows(2) {
        bar(b, [at[0] + w[0][0], y + w[0][1], at[2]], [at[0] + w[1][0], y + w[1][1], at[2]], 0.85, 0.85, 0.1, &wood);
    }
    for (h, w) in [(-10.6, 1.2), (-7.4, 1.05), (8.4, 1.05), (13.6, 1.25)] {
        b.block([at[0], y + h, at[2]], [w, 0.5, w], &steel);
    }
    b.block([at[0] - 0.3, y - 11.8, at[2]], [0.5, 1.6, 0.5], &steel);
    b.block([at[0], y + 15.6, at[2]], [1.6, 2.2, 1.4], &slab_by(SHAFT, 75, 0.5, 0.1));
    bar(b, [at[0] + 0.4, y + 15.8, at[2]], [at[0] + 3.0, y + 16.9, at[2]], 1.0, 0.7, 0.0, &steel);
    // La hoja sale del cuello, engorda y se afila en una punta que vuelve hacia abajo.
    let plane = Plane { at: [at[0], y + 15.6, at[2]], side: -1.0 };
    let back = curve(&[[0.3, 1.2], [5.0, 2.9], [10.4, 1.4], [15.4, -5.6]], 18);
    let edge = curve(&[[0.3, -1.1], [4.4, -0.5], [8.8, -1.9], [15.4, -5.6]], 18);
    let mut shape: Vec<P2> = back.clone();
    shape.extend(edge.iter().rev().skip(1));
    plane.plate(b, [0.0, -6.0], [16.0, 3.5], 0.0, 0.4, 2.0, move |p, _| {
        if !inside(&shape, p) {
            return CLEAR;
        }
        let (cut, along) = near(&edge, p);
        let spine = near(&back, p).0;
        // El filo encendido, dos mellas grandes y el lomo más oscuro.
        if [0.36, 0.63].iter().any(|n| (along - n).abs() < 0.022) && cut < 0.7 {
            CLEAR
        } else if cut < 0.55 {
            lit(0xFFFFFF)
        } else if spine < 0.55 {
            BLADE.at(0.3)
        } else {
            BLADE.at(0.66 + (cloud(p[0] * 0.7, p[1] * 0.7, 8) - 0.5) * 0.4)
        }
    });
}
/// Un alma: calavera pequeña de cuencas hundidas, y la llama que la envuelve y se
/// queda atrás.
fn soul(m: &mut Model, n: usize, at: V3, yaw: f32) {
    let (name, late) = (format!("petAlma{n}"), n as f32 * 137.0);
    m.bone(&name, "petRonda", at)
        .turn([0.0, yaw, 0.0])
        .moves("", format!("math.sin(query.life_time * 150 + {late:.0}) * 0.9"), "")
        .rotates(format!("math.sin(query.life_time * 110 + {late:.0}) * 9"), format!("math.sin(query.life_time * 70 + {late:.0}) * 16"), "");
    let bone: Paint = brush(move |s| SPIRIT.glow(0.56 + (s.at[1] - at[1]) * 0.16 + (chance(s.x / 2, s.y / 2, 5) - 0.5) * 0.16));
    let face = art(
        Face::North,
        &[".kkkkk.", "kkkkkkk", "ookkkoo", "ooo.ooo", ".oo.oo.", "k..o..k"],
        [('k', lit(0x8FEAFB)), ('o', rgb(0x031722))],
        bone.clone(),
    );
    let b = of(m, &name);
    b.block(at, [2.8, 2.6, 2.8], &face);
    b.block([at[0], at[1] - 1.5, at[2] - 0.5], [1.7, 0.9, 1.6], &art(Face::North, &["k.k.k", "o.o.o"], [('k', lit(0xC9F6FE)), ('o', rgb(0x031722))], bone));
    // Lenguas de llama, cada una a su ritmo.
    for (i, (x, y, z, long, wide)) in [(0.0, 1.0, 0.6, 5.4, 2.0), (0.9, 0.4, 0.9, 3.8, 1.5), (-0.9, 0.5, 0.9, 4.2, 1.5), (0.0, -0.4, 1.2, 4.6, 1.7), (0.5, 1.2, -0.6, 2.6, 1.1), (-0.6, 1.2, -0.4, 3.0, 1.1)].into_iter().enumerate() {
        let (tag, root) = (format!("petLlama{n}{i}"), [at[0] + x, at[1] + y, at[2] + z]);
        let (tip, wag) = (if i < 4 { 48.0 - i as f32 * 14.0 } else { 74.0 }, 230 + i * 37);
        m.bone(&tag, &name, root)
            .turn([tip - 90.0, 0.0, x * -10.0])
            .rotates(format!("math.sin(query.life_time * {wag} + {}) * 13", i * 71), "", format!("math.sin(query.life_time * {} + {}) * 11", wag + 60, i * 53));
        let flame = brush(move |s| {
            let up = (s.at[1] - root[1]) / long;
            SPIRIT.glow(0.92 - up * 0.8 + (chance(s.x / 2, s.y / 2, 7) - 0.5) * 0.14)
        });
        let c = of(m, &tag);
        for (from, to, w) in [(0.0, 0.5, 1.0), (0.36, 0.8, 0.62), (0.7, 1.0, 0.32)] {
            c.block([root[0], root[1] + long * (from + to) / 2.0, root[2]], [wide * w, long * (to - from), wide * w], &flame);
        }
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

const ANGEL: Beast = Beast { core: [0.0, 13.0], neck: [[0.0, 16.4], [0.1, 16.8], [0.2, 17.2], [0.2, 17.6]], jaw: [1.8, 19.8], tail: [0.0, 10.8], link: 2.6, deep: 34.0, size: 0.76, ..PLAIN };
const SHADE: Ramp = Ramp([0x060808, 0x0C100F, 0x131917, 0x1B2320, 0x2E3A36, 0x4C5C56]);
const PALE: Ramp = Ramp([0x2A3633, 0x43544F, 0x63786F, 0x8CA299, 0xB9CDC5, 0xE8F3EE]);

/// Piel de una pieza hecha jirones: entera junto al brazo, con agujeros cada vez
/// mayores hacia abajo y el borde deshilachado. Solo queda lo que cuelga del brazo.
fn tattered(f: &Fan, seed: u32) -> impl Fn(P2, &Spot) -> Rgba + Send + Sync + 'static {
    let [low, high] = f.frame();
    let (w, h) = (((high[0] - low[0]) * 2.0).round() as usize, ((high[1] - low[1]) * 2.0).round() as usize);
    let far: Vec<f32> = (0..w * h)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            let p = [low[0] + x as f32 / 2.0 + 0.25, low[1] + y as f32 / 2.0 + 0.25];
            let Some([rim, _, _]) = f.read(p) else { return -1.0 };
            let far = near(&f.arm, p).0.min(near(&f.fingers[0], p).0);
            let deep = ((far - 4.2) / 9.0).clamp(0.0, 1.0);
            // Flecos: cada hilo cuelga lo suyo.
            let fray = chance(x as i32 / 2, 1, seed) * 2.8 + chance(x as i32, 2, seed) * 1.4;
            let hole = cloud(p[0] * 0.96 + p[1] * 0.3, p[1] * 0.74 - p[0] * 0.26, seed) + deep * 0.17;
            if far > 1.2 && (rim < fray || deep > 0.0 && hole > 0.62) { -1.0 } else { far }
        })
        .collect();
    let mut kept = vec![false; w * h];
    let mut next: Vec<usize> = (0..w * h).filter(|i| (0.0..1.2).contains(&far[*i])).collect();
    while let Some(i) = next.pop() {
        if far[i] < 0.0 || std::mem::replace(&mut kept[i], true) {
            continue;
        }
        let (x, y) = (i % w, i / w);
        next.extend([(x > 0).then(|| i - 1), (x + 1 < w).then(|| i + 1), (y > 0).then(|| i - w), (y + 1 < h).then(|| i + w)].into_iter().flatten());
    }
    move |p, _| {
        let (x, y) = (((p[0] - low[0]) * 2.0).floor(), ((p[1] - low[1]) * 2.0).floor());
        if x < 0.0 || y < 0.0 || x as usize >= w || y as usize >= h || !kept[y as usize * w + x as usize] {
            return CLEAR;
        }
        let i = y as usize * w + x as usize;
        let fold = (x * 0.5 + cloud(x * 0.16, y * 0.1, seed ^ 5) * 5.0).sin() * 0.07;
        SHADE.at(0.4 - (far[i] * 0.03).min(0.16) + fold)
    }
}

fn death_angel() -> Model {
    let mut m = robed(&ANGEL);
    let cloth = |seed: u32| sable(SHADE, seed);

    // Túnica estrecha, hombros caídos y el cinto con su nudo.
    let c = of(&mut m, "petCuerpo");
    c.block([0.0, 13.9, 0.0], [5.8, 6.0, 4.4], &cloth(3));
    c.block([0.0, 13.6, -2.35], [3.6, 5.6, 0.5], &cloth(4));
    c.block([0.0, 15.6, 3.0], [4.4, 4.6, 2.6], &cloth(5));
    c.block([0.0, 16.6, 0.2], [6.2, 1.6, 5.2], &cloth(6));
    for k in [1.0, -1.0] {
        bar(c, [2.0 * k, 17.0, 0.1], [5.0 * k, 14.8, 0.1], 1.4, 5.6, 0.2, &cloth(7));
        // El perfil de los hombros, solo por arriba.
        bar(c, [3.0 * k, 17.1, -2.7], [5.4 * k, 15.35, -2.7], 0.4, 0.4, 0.1, &dot(SHADE.at(0.7)));
        bar(c, [2.4 * k, 15.7, 0.1], [4.4 * k, 13.2, 0.1], 1.3, 5.0, 0.2, &cloth(8));
    }
    c.block([0.0, 11.3, 0.0], [6.6, 1.4, 5.2], &edged(SHADE, 9, 0.0));
    tilted(c, [0.3, 11.3, -2.85], [2.6, 1.0, 0.6], [0.0, 0.0, 34.0], &edged(SHADE, 10, 0.1));
    tilted(c, [0.3, 11.3, -2.8], [2.2, 0.9, 0.6], [0.0, 0.0, -40.0], &edged(SHADE, 11, 0.04));
    bar(c, [0.7, 11.0, -2.8], [1.3, 8.2, -3.0], 0.9, 0.3, 0.0, &cloth(12));

    // Falda recta por paños, y el bajo deshecho en jirones.
    let y0 = ANGEL.tail[1];
    for i in 0..4 {
        let (n, y) = (i as f32, y0 - ANGEL.link * i as f32);
        let (w, deep) = (7.4 + n * 0.45, 5.6 + n * 0.4);
        let b = of(&mut m, &format!("petFalda{i}"));
        if i < 3 {
            b.cube([-w / 2.0, y - 2.8, -deep / 2.0], [w, 3.2, deep], &cloth(23 + i as u32));
            // El tabardo, y un paño a cada lado que se abre un poco.
            tilted(b, [0.0, y - 1.5, -deep / 2.0 - 0.25], [3.8, 3.1, 0.5], [-3.0, 0.0, 0.0], &cloth(27 + i as u32));
            pair(b, [w / 2.0 + 0.1, y - 1.5, 0.2], [0.7, 3.2, deep * 0.8], [0.0, 0.0, 6.0], &cloth(31 + i as u32));
        } else {
            for (inset, long, every, seed) in [(0.0, 5.0, 1.0, 41), (0.7, 4.2, 0.8, 43), (1.5, 3.4, 0.7, 45)] {
                b.cube([-w / 2.0 + inset, y - long, -deep / 2.0 + inset], [w - inset * 2.0, long + 0.4, deep - inset * 2.0], &rags(SHADE, y - 0.2, y - long + 0.1, every, seed));
            }
        }
    }

    // Mangas de campana que se abren hacia los lados; dentro, solo sombra.
    let shoulder = [4.5, 15.2, 0.0];
    let [left, right] = arms(&mut m, shoulder, 3.4);
    for ([upper, fore], k) in [(left, 1.0), (right, -1.0)] {
        let p = flip(shoulder, k);
        let c = of(&mut m, &upper).turn([0.0, 0.0, -9.0 * k]);
        c.block([p[0], p[1] - 1.7, p[2]], [2.6, 4.6, 3.4], &cloth(51));
        let e = [p[0], p[1] - 3.4, p[2]];
        let c = of(&mut m, &fore).turn([4.0, 0.0, -7.0 * k]);
        c.block([e[0], e[1] - 1.3, e[2]], [3.2, 3.2, 4.2], &cloth(53));
        c.block([e[0] + 0.2 * k, e[1] - 3.2, e[2]], [4.0, 1.8, 5.0], &cloth(54));
        c.cube([e[0] + 0.2 * k - 2.2, e[1] - 6.8, e[2] - 2.6], [4.4, 3.2, 5.2], &rags(SHADE, e[1] - 4.6, e[1] - 6.7, 0.9, 57));
    }

    // La capucha, más ancha que los hombros: caja achaflanada con el marco en dos
    // escalones y el hueco muy hondo.
    let c = of(&mut m, "petCabeza");
    c.block([0.0, 22.4, 0.7], [8.4, 9.8, 5.0], &dot(rgb(0x010202)));
    c.block([0.0, 28.0, -0.5], [4.6, 1.2, 7.8], &edged(SHADE, 61, 0.0));
    let (outer, inner) = ([[3.4, 17.3], [3.9, 21.2], [3.7, 25.0], [1.8, 27.1], [0.0, 27.4]], [[2.3, 17.9], [2.7, 21.2], [2.4, 24.3], [1.0, 25.8], [0.0, 26.0]]);
    for k in [1.0, -1.0] {
        for (i, w) in [[4.6, 17.0], [5.0, 21.2], [4.8, 25.0], [2.1, 28.0]].windows(2).enumerate() {
            bar(c, [w[0][0] * k, w[0][1], -0.5], [w[1][0] * k, w[1][1], -0.5], 1.2, 7.8, 0.3, &cloth(62 + i as u32));
        }
        for (i, w) in outer.windows(2).enumerate() {
            bar(c, [w[0][0] * k, w[0][1], -4.5], [w[1][0] * k, w[1][1], -4.5], 2.5, 1.3, 0.3, &piped(SHADE, 66 + i as u32, 0, 0.0));
        }
        for w in inner.windows(2) {
            bar(c, [w[0][0] * k, w[0][1], -3.6], [w[1][0] * k, w[1][1], -3.6], 1.3, 1.4, 0.3, &cloth(71));
        }
        // Los pliegues de abajo, sobre los hombros.
        tilted(c, [4.5 * k, 17.6, -0.6], [2.0, 2.4, 6.6], [0.0, 0.0, -14.0 * k], &cloth(73));
        tilted(c, [3.7 * k, 22.4, 3.0], [3.0, 9.6, 1.2], [0.0, 34.0 * k, 0.0], &cloth(74));
    }
    c.block([0.0, 22.2, 3.6], [5.6, 10.4, 1.0], &cloth(75));
    tilted(c, [0.0, 26.9, 3.1], [4.6, 2.8, 1.2], [-42.0, 0.0, 0.0], &cloth(76));
    // Al fondo, una calavera que apenas se adivina.
    let (a, b, g, n) = (rgb(0x0A0E0D), rgb(0x121817), rgb(0x1E2725), rgb(0x010202));
    let face = art(
        Face::North,
        &["..abbbba..", ".abbggbba.", ".bbggggbb.", "abbbggbbba", "bnnnbbnnnb", "bnnnggnnnb", "abnbggbnba", ".bbbnnbbb.", ".abgnngba.", "..bgggga..", "..anbnba..", "..anbnba.."],
        [('a', a), ('b', b), ('g', g), ('n', n)],
        dot(n),
    );
    c.block([0.0, 21.8, -2.0], [5.0, 6.0, 0.4], &face);
    let eye = brush(|s| lit(if s.x * 2 < s.w { 0x9DBBB2 } else { 0x4E6861 }));
    stare(&mut m, "", [1.3, 22.05, -2.28], [0.95, 0.26, 0.16], [0.0, 0.0, -12.0], &eye, &dot(n));
    let c = of(&mut m, "petBoca");
    c.block([0.0, 18.8, -2.1], [2.6, 1.0, 0.6], &dot(a));
    teeth(c, [-1.0, 19.2, -2.4], [1.0, 19.2, -2.4], 5, 0.5, 0.3, 1.0, &dot(g));

    // Alas enormes: el brazo sube por encima de los hombros y baja en arco hasta la
    // punta, y de él cuelga la piel entera, rota.
    let f = fan(
        &[[0.0, 0.0], [3.6, 5.4], [8.2, 9.2], [16.4, 9.8]],
        &[&[[23.4, 5.4], [28.0, -4.0]], &[[18.8, 1.0], [19.6, -9.4]], &[[12.0, 0.6], [10.4, -11.6]]],
        [1.0, -10.4],
        0.12,
    );
    for k in [1.0, -1.0] {
        let mut ribs = f.ribs([2.2, 1.9], [1.8, 0.8], &piped(SHADE, 81, 1, 0.0));
        ribs.truncate(2);
        ribs.push(Rib { line: vec![[8.0, 9.8], [8.8, 12.4]], thick: [1.1, 0.5], z: 0.0, paint: edged(SHADE, 85, 0.06) });
        sail(&mut m, k, "petCuerpo", [1.5 * k, 16.0, 4.3], false, &[5.4, 10.8, 16.4, 22.2], f.frame(), &ribs, tattered(&f, 57));
    }

    // Al desvanecerse, diez bocanadas de humo que salen despedidas y un aro frío.
    let smoke = Ramp([0x0A0D0D, 0x121817, 0x1D2624, 0x2C3835, 0x44544F, 0x6E837C]);
    for i in 0..10 {
        let (s, co) = (i as f32 * 108.0f32).to_radians().sin_cos();
        let (name, up) = (format!("petFuegoHumo{i}"), 3.0 + i as f32 * 2.1);
        let go = |v: f32| format!("{} * {v:.2}", q(STAR));
        let b = m.bone(&name, "lexPet", [0.0, up, 0.0]).moves(go(s * 9.0), go(4.5), go(co * 9.0)).rotates(qx(TURN, 1.0), "", qx(TURN, 1.0));
        // Crece de golpe y se va deshaciendo.
        b.scales(format!("math.min(1, {0} * 5) * (1 - {0} * {0}) * {1}", q(STAR), q(STAR + 2)));
        let puff = slab_by(smoke, 91 + i as u32, 0.5, 0.06 + (i % 3) as f32 * 0.1);
        for w in [[5.6, 4.0, 4.0], [4.0, 5.6, 4.0], [4.0, 4.0, 5.6]] {
            b.block([0.0, up, 0.0], w, &puff);
        }
    }
    let b = m.bone("petFuegoAro", "lexPet", [0.0, 12.0, 0.0]).rotates("", qx(TURN, -1.0), "");
    (b.motion.scale, b.glow) = ([format!("0.3 + {} * 1.7", q(STAR + 1)), format!("4 * {0} * (1 - {0}) * {1}", q(STAR + 1), q(STAR + 2)), format!("0.3 + {} * 1.7", q(STAR + 1))], true);
    ring(b, [0.0, 11.6, 0.0], 9.0, 0.9, 16, 0.0, |u, v, _| if (u * 32.0).fract() > 0.8 { CLEAR } else { PALE.glow(0.35 + v * 0.45) });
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
    pet("pet-deathangel", "Ángel de la Muerte", shines(beats(temper(Nature::Flyer, SOLEMN, 1.8, 1.0, 0.75), 0.42), Star::Shroud, 24.0), Rig::Reaper(ANGEL), death_angel),
    pet("pet-skulldemon", "Demonio Calavera", shines(temper(Nature::Flyer, PUPPET, 1.42, 0.5, 0.95), Star::Tilt, 10.0), Rig::Reaper(SKULL), skull_demon),
    pet("pet-demon", "Demonio de la Túnica", shines(temper(Nature::Ghost, HAUNT, 1.75, 0.0, 1.1), Star::Ritual, 23.0), Rig::Reaper(FIEND), robe_demon),
];
