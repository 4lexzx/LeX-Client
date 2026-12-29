//! Las de cuatro patas: la bestia de obsidiana, el triceratops, que va en el hombro,
//! y el cancerbero.

use super::brain::{Act, Nature, Star};
use super::kit::*;
use super::rig::*;
use super::{Pet, beats, moving, pet, shines, temper};
use crate::model::{Bone, Face, Model, Paint, Spot, V3};
use crate::paint::{RED, Ramp, brush, chance, cloud, lit, rgb};
use crate::wings::{Hide, Skin};

const CHARCOAL: Ramp = Ramp([0x0F0F10, 0x181819, 0x232325, 0x313134, 0x4B4B50, 0x9C9CA4]);
const GRANITE: Ramp = Ramp([0x4A4B4F, 0x6B6C71, 0x8D8E93, 0xABACB0, 0xC9CACD, 0xF2F2F4]);
const SOOT: Ramp = Ramp([0x08080A, 0x101013, 0x1A1A1E, 0x27272D, 0x40404A, 0x8D8D9C]);
const TOOTH: Ramp = Ramp([0x8D8676, 0xB4AD9B, 0xD3CDBC, 0xE8E4D7, 0xF6F4EC, 0xFFFFFF]);
const SOUL: Ramp = Ramp([0x044A52, 0x08808A, 0x12BCC0, 0x4AEAE0, 0xAEFFF4, 0xFFFFFF]);

// --- la bestia de obsidiana ---

const KILN: Beast = Beast {
    core: [0.0, 12.6],
    front: [4.8, 11.8],
    hind: [-5.4, 11.0],
    waist: [-1.2, 12.6],
    wide: [2.8, 2.6],
    fore: [5.4, 6.0],
    back: [5.0, 4.9],
    ankle: 1.2,
    meta: 3.3,
    belly: 3.2,
    stout: 1.4,
    sole: 4.0,
    chin: [17.6, 11.6, 1.2],
    neck: [[6.2, 14.7], [7.4, 15.4], [8.5, 15.9], [9.6, 16.2]],
    jaw: [11.4, 14.8],
    tail: [-7.6, 13.4],
    link: 1.9,
    rise: [-16.0, 0.0, 9.0],
    wag: 1.2,
    size: 0.74,
    elbow: 1.0,
    prowl: 1.0,
    spur: 1.4,
    ..PLAIN
};
const ONYX: Ramp = Ramp([0x050507, 0x0B0B10, 0x13131A, 0x1E1E28, 0x353544, 0x66667E]);

/// Obsidiana: casi negra, cada cara partida en dos planos lisos por un corte en
/// diagonal, y el filo de arriba más claro. `light` aclara la pieza entera.
fn onyx(seed: u32, light: f32) -> Paint {
    brush(move |s| {
        let (x, y, w, h) = (s.x / 2, s.y / 2, (s.w + 1) / 2, (s.h + 1) / 2);
        let dice = |n: i32| chance(n + s.face as i32 * 17, n * 3, seed);
        let (u, v) = ((x as f32 + 0.5) / w as f32 - 0.5, (y as f32 + 0.5) / h as f32 - 0.5);
        let cut = v + u * (dice(1) - 0.5) * 3.0 - (dice(2) - 0.5) * 0.6;
        let plane = if cut < 0.0 { 0.1 } else { -0.06 } + (dice(3) - 0.5) * 0.08;
        let rough = chance(x, y + s.face as i32 * 31, seed ^ 9);
        let t = match s.face {
            Face::Up if x.min(y).min(w - 1 - x).min(h - 1 - y) == 0 && w.min(h) > 2 => if rough > 0.2 { 0.7 } else { 0.55 },
            Face::Up => 0.42 + plane,
            Face::Down => 0.05,
            _ if y == 0 => if rough > 0.18 { 0.7 } else { 0.52 },
            _ if x == 0 && w > 3 => 0.4,
            _ if y == h - 1 && h > 3 => 0.08,
            _ => 0.22 + plane + if (cut.abs() < 0.07) && w.min(h) > 4 { 0.2 } else { 0.0 },
        };
        ONYX.at(t + light)
    })
}
/// Una esquirla: placa ancha, punta estrecha y una mella a un lado. Nace en `p` y va
/// hacia atrás: `a` son los grados desde lo más alto y `tip` lo que se levanta.
fn shard(c: &mut Bone, p: V3, a: f32, tip: f32, [wide, thick, long]: V3, seed: u32) {
    let ((s, k), (st, ct)) = (a.to_radians().sin_cos(), tip.to_radians().sin_cos());
    let (d, side) = ([s * st, k * st, ct], [k, -s, 0.0]);
    let at = |along: f32, off: f32| -> V3 { std::array::from_fn(|i| p[i] + d[i] * long * along + side[i] * wide * off) };
    let hand = if chance(seed as i32, 3, 9) > 0.5 { 1.0 } else { -1.0 };
    for (n, (along, off, w, t, l, light)) in [(0.3, 0.0, 1.0, 1.0, 0.62, 0.0), (0.66, 0.16, 0.62, 0.86, 0.46, 0.06), (0.92, 0.28, 0.32, 0.7, 0.36, 0.22), (0.68, -0.36, 0.28, 0.72, 0.3, 0.1)].into_iter().enumerate() {
        tilted(c, at(along, off * hand), [wide * w, thick * t, long * l], [tip, 0.0, -a], &onyx(seed + n as u32, light));
    }
}
/// Una fila de esquirlas alrededor del cuerpo, unas más largas que otras: las de
/// arriba, las más largas y las más tiesas.
fn shards(c: &mut Bone, at: V3, r: [f32; 2], angles: &[f32], plate: V3, tip: f32, seed: u32) {
    for (j, &a) in angles.iter().enumerate() {
        let (s, k) = a.to_radians().sin_cos();
        let (long, up) = (0.76 + 0.3 * chance(j as i32, 5, seed) + 0.2 * k.max(0.0), (chance(j as i32, 7, seed) - 0.5) * 12.0);
        shard(c, [at[0] + s * r[0], at[1] + k * r[1], at[2]], a, tip + up, [plate[0], plate[1], plate[2] * long], seed + j as u32 * 5);
    }
}
/// Una púa del lomo, echada hacia atrás.
fn thorn(c: &mut Bone, [y, z]: [f32; 2], tall: f32, seed: u32) {
    bar(c, [0.0, y - 0.6, z], [0.0, y + tall * 0.62, z + tall * 0.8], 0.9, 1.5, 0.0, &onyx(seed, 0.0));
    bar(c, [0.0, y + tall * 0.55, z + tall * 0.7], [0.0, y + tall, z + tall * 1.35], 0.6, 0.8, 0.0, &onyx(seed + 1, 0.2));
}

fn obsidian() -> Model {
    let mut m = skeleton(&KILN);
    let (rock, dark) = (|seed: u32| onyx(seed, 0.0), onyx(3, -0.12));

    // Pecho hondo, cruz altísima y lomo hundido.
    let c = of(&mut m, "petCuerpo");
    c.block([0.0, 13.2, -3.2], [6.0, 6.6, 7.4], &rock(11));
    c.block([0.0, 17.0, -4.0], [4.4, 2.6, 5.0], &rock(12));
    c.block([0.0, 12.6, -7.2], [4.4, 4.8, 1.4], &rock(13));
    c.block([0.0, 12.8, 1.7], [4.6, 4.6, 4.0], &rock(14));
    c.block([0.0, 9.85, -2.6], [3.6, 0.9, 5.6], &dark);
    // Quilla del pecho: dos placas en punta.
    for (y, z, w) in [(11.6, -7.9, 3.0), (10.0, -7.2, 2.4)] {
        tilted(c, [0.0, y, z], [w, 2.4, 0.9], [-24.0, 0.0, 0.0], &rock(16));
    }
    // Costillas marcadas.
    for (i, z) in [-1.6, 0.5, 2.5].into_iter().enumerate() {
        pair(c, [2.8 - i as f32 * 0.24, 12.8, z], [0.7, 4.8 - i as f32 * 0.5, 1.1], [16.0, 0.0, 5.0], &rock(17 + i as u32));
    }
    shards(c, [0.0, 13.4, -5.6], [3.0, 4.9], &[-72.0, -44.0, -15.0, 15.0, 44.0, 72.0], [2.1, 0.8, 6.4], 30.0, 21);
    shards(c, [0.0, 13.4, -2.6], [2.8, 4.7], &[-46.0, -16.0, 16.0, 46.0], [2.0, 0.8, 5.4], 20.0, 61);
    thorn(c, [17.0, -0.6], 2.4, 81);
    thorn(c, [15.0, 1.8], 2.0, 83);
    let c = of(&mut m, "petLomo");
    c.block([0.0, 12.9, 3.2], [4.4, 4.4, 4.8], &rock(31));
    c.block([0.0, 13.2, 6.0], [5.6, 5.6, 4.6], &rock(32));
    c.block([0.0, 10.2, 4.4], [3.2, 0.7, 5.0], &dark);
    thorn(c, [14.9, 3.8], 1.9, 85);
    thorn(c, [15.7, 6.0], 1.9, 87);
    shards(c, [0.0, 13.2, 4.6], [2.7, 2.7], &[-74.0, -40.0, 40.0, 74.0], [2.2, 0.8, 4.2], 6.0, 101);
    shards(c, [0.0, 13.0, 6.8], [2.6, 2.7], &[-86.0, -52.0, -18.0, 18.0, 52.0, 86.0], [2.0, 0.8, 4.0], -12.0, 131);

    // Patas largas: brazo grueso, codo atrás y una zarpa enorme.
    let arm = Limb { thigh: [2.9, 3.6], shin: [2.1, 2.3], paw: [3.8, 1.5, 3.5], claws: 0, nail: [0.0; 3] };
    let leg = Limb { thigh: [2.9, 4.8], shin: [2.0, 2.3], paw: [3.5, 1.4, 3.2], ..arm };
    limbs(&mut m, &KILN, [arm, leg], &rock(141), &rock(143), &dark);
    for (i, (name, k)) in LEGS.into_iter().enumerate() {
        let (hind, n) = (i > 1, 145 + i as u32 * 9);
        let (hip, knee) = (joint(&m, &format!("petMuslo{name}")), joint(&m, &format!("petPata{name}")));
        let c = of(&mut m, &format!("petPata{name}"));
        if hind {
            c.block([knee[0], knee[1] - 0.6, knee[2] - 0.6], [2.7, 2.6, 2.4], &rock(n));
        } else {
            // Antebrazo que engorda hacia el codo, con su espolón y una greba mellada.
            c.block([knee[0], knee[1] - 1.0, knee[2] + 0.2], [2.8, 3.0, 3.1], &rock(n));
            bar(c, [knee[0], knee[1] - 0.2, knee[2] + 1.0], [knee[0] + 0.3 * k, knee[1] + 1.4, knee[2] + 3.4], 1.2, 1.2, 0.2, &rock(n + 1));
            bar(c, [knee[0] + 0.3 * k, knee[1] + 1.2, knee[2] + 3.2], [knee[0] + 0.5 * k, knee[1] + 2.6, knee[2] + 4.5], 0.7, 0.7, 0.1, &onyx(n + 2, 0.22));
            bar(c, [knee[0], knee[1] - 2.2, knee[2] + 1.0], [knee[0] + 0.2 * k, knee[1] - 1.3, knee[2] + 3.0], 0.8, 0.8, 0.1, &onyx(n + 3, 0.12));
            for j in 0..4 {
                let y = knee[1] - 1.5 - j as f32 * 1.15;
                tilted(c, [knee[0] + 0.15 * k, y, knee[2] - 1.35], [1.8 - j as f32 * 0.16, 1.5, 0.8], [-20.0, 0.0, 0.0], &rock(n + 4));
            }
        }
        let c = of(&mut m, &format!("petMuslo{name}"));
        if hind {
            // Anca con placas que cuelgan hacia atrás.
            for (y, z, long, seed) in [(0.6, -0.6, 4.4, 5), (-1.2, 0.2, 3.8, 6), (-2.8, 0.6, 3.0, 7)] {
                shard(c, [hip[0] + 1.55 * k, hip[1] + y, hip[2] + z], 96.0 * k, 8.0, [2.0, 0.8, long], n + seed * 5);
            }
            let heel = joint(&m, &format!("petPie{name}"));
            bar(of(&mut m, &format!("petPie{name}")), [heel[0], heel[1] + 0.2, heel[2] + 0.6], [heel[0], heel[1] + 1.4, heel[2] + 2.6], 0.8, 0.8, 0.1, &onyx(n + 1, 0.16));
        } else {
            tilted(c, [hip[0] + 1.4 * k, hip[1] - 2.2, hip[2]], [0.9, 3.6, 3.2], [0.0, 0.0, 5.0 * k], &rock(n + 5));
        }
        // Cuatro dedos separados, cada uno con su garra hasta el suelo.
        let (l, on) = if hind { (leg, "petDedos") } else { (arm, "petPie") };
        let from = joint(&m, &format!("{on}{name}"));
        let (floor, edge) = (from[1] - KILN.ankle, from[2] - l.paw[2] * 0.76);
        let c = of(&mut m, &format!("petDedos{name}"));
        for j in 0..4 {
            let u = j as f32 - 1.5;
            let (x, ahead) = (from[0] + u * 1.02, if u.abs() > 1.0 { 1.0 } else { 1.5 });
            let (toe, tip) = ([x + u * 0.2, floor + 1.0, edge - ahead], [x + u * 0.36, floor + 0.32, edge - ahead - 2.2]);
            bar(c, [x, floor + 0.8, edge + 0.5], toe, 0.8, 1.15, 0.1, &rock(n + 6));
            bar(c, [toe[0], toe[1] + 0.1, toe[2] + 0.3], tip, 0.55, 0.6, 0.0, &onyx(n + 7, 0.3));
        }
    }
    // Las paletillas, que suben y bajan con cada paso.
    for (i, (side, k)) in [("I", 1.0), ("D", -1.0)].into_iter().enumerate() {
        let (name, at) = (format!("petHombro{side}"), [2.9 * k, 14.6, -4.8]);
        m.bone(&name, "petCuerpo", at).moves("", format!("{} * 0.045 - 1", q(LEG + i * 4)), "").rotates(qx(LEG + i * 4, 0.3), "", "");
        let c = of(&mut m, &name);
        tilted(c, at, [1.9, 6.6, 4.2], [-8.0, 0.0, 7.0 * k], &rock(301));
        for (y, z, long) in [(2.4, -1.4, 4.6), (0.4, -1.6, 4.2), (-1.6, -1.4, 3.6)] {
            shard(c, [at[0] + (1.0 - y * 0.12) * k, at[1] + y, at[2] + z], 92.0 * k, 14.0, [2.2, 0.8, long], 305 + y.to_bits() % 40);
        }
    }

    // La cola cae de la grupa, vuelve a subir y acaba en una mano de esquirlas.
    let widths = [3.6, 3.2, 2.8, 2.5, 2.2, 1.9, 1.7, 1.4];
    tail_blocks(&mut m, &KILN, widths, 0.94, |i| rock(161 + i as u32));
    for (i, w) in widths.into_iter().enumerate().take(7) {
        let at = link(&KILN, i as f32 + 0.2);
        let c = of(&mut m, &format!("petCola{i}"));
        shard(c, [0.0, at[1] + w * 0.44, at[2]], 0.0, 20.0, [w * 0.62, 0.7, 2.9], 171 + i as u32 * 5);
        for k in [1.0, -1.0] {
            tilted(c, [w * 0.5 * k, at[1] + w * 0.12, at[2] + 1.1], [0.6, w * 0.6, 2.0], [0.0, 14.0 * k, 0.0], &rock(181 + i as u32));
        }
    }
    let end = link(&KILN, 7.5);
    let c = of(&mut m, "petCola7");
    for (i, (a, open, long)) in [(0.0, 0.2, 6.4), (62.0, 0.3, 4.2), (118.0, 0.2, 5.0), (180.0, 0.34, 2.8), (242.0, 0.22, 4.6), (298.0, 0.32, 3.6)].into_iter().enumerate() {
        let (s, k) = f32::to_radians(a).sin_cos();
        let at = |u: f32| [s * (0.4 + open * long * u), end[1] + k * (0.4 + open * long * u), end[2] + long * u];
        bar(c, at(0.0), at(0.6), 1.15, 0.8, 0.2, &rock(191 + i as u32));
        bar(c, at(0.55), at(1.0), 0.6, 0.5, 0.0, &onyx(195 + i as u32, 0.2));
    }

    // Cuello y melena: tres vueltas de esquirlas largas echadas hacia atrás.
    let rows: [&[f32]; 3] = [&[-84.0, -50.0, -17.0, 17.0, 50.0, 84.0], &[-66.0, -33.0, 0.0, 33.0, 66.0], &[-104.0, -78.0, -46.0, -15.0, 15.0, 46.0, 78.0, 104.0]];
    for (i, row) in rows.into_iter().enumerate() {
        let p = mid(KILN.neck[i]);
        let w = 5.2 - i as f32 * 0.3;
        let c = of(&mut m, &format!("petCuello{i}"));
        c.block([0.0, p[1] - 0.5, p[2] - 0.5], [w, w - 0.2, 2.6], &rock(201 + i as u32));
        shards(c, [0.0, p[1] - 0.4, p[2] - 0.4], [w * 0.48, w * 0.5], row, [1.9, 0.75, 6.2 + i as f32 * 0.4], 34.0 + i as f32 * 4.0, 211 + i as u32 * 41);
        // Barba del cuello.
        tilted(c, [0.0, p[1] - w * 0.56, p[2] + 0.2], [2.0, 0.8, 2.6], [-28.0, 0.0, 0.0], &rock(207));
    }
    head(&mut m);

    // Alas de dragón, finas y pegadas al lomo hasta que las abre.
    let look = Hide { bone: ONYX, skin: Ramp([0x040406, 0x08080C, 0x0E0E14, 0x161620, 0x242430, 0x3C3C4C]), claw: ONYX, look: Skin::Torn(0.8), thick: 0.8 };
    for k in [1.0, -1.0] {
        folding(&mut m, k, "petCuerpo", [2.0 * k, 16.0, -1.6], look, &rock(331), &onyx(333, 0.28), 0.9);
    }
    // Cuatro surcos en el suelo, donde ha pasado la zarpa.
    let at = [-2.7, 0.0, -13.4];
    m.bone("petFuegoSurcos", "lexPet", at).motion.scale = [q(STAR + 1), "1".into(), q(STAR)];
    let c = of(&mut m, "petFuegoSurcos");
    for (x, from, long) in [(-1.6, 0.6, 4.8), (-0.55, 0.0, 6.0), (0.55, 0.0, 6.2), (1.6, 0.7, 5.0)] {
        c.block([at[0] + x, 0.1, at[2] + from + long / 2.0], [0.4, 0.08, long], &brush(|s| if chance(s.x / 2, s.y / 2, 7) > 0.82 { lit(0xD8CCFF) } else { lit(0x7D6BE0) }));
    }
    m
}

/// Cabeza de dragón: morro largo, ceño que tapa los ojos, cuernos cortos echados
/// hacia atrás y la mandíbula pesada.
fn head(m: &mut Model) {
    let (rock, tip) = (|seed: u32| onyx(seed, 0.0), |seed: u32| onyx(seed, 0.26));
    let tusk = bony(Ramp([0x3A3A46, 0x5A5A6A, 0x828294, 0xA8A8B8, 0xCDCDD8, 0xF0F0F6]), 5);
    let c = of(m, "petCabeza");
    c.block([0.0, 16.7, -11.7], [4.8, 4.0, 4.8], &rock(271));
    tilted(c, [0.0, 18.7, -11.5], [4.0, 1.0, 5.0], [11.0, 0.0, 0.0], &rock(272));
    c.block([0.0, 16.0, -15.9], [3.2, 2.4, 4.8], &rock(273));
    tilted(c, [0.0, 17.3, -15.4], [1.9, 0.9, 5.0], [9.0, 0.0, 0.0], &rock(274));
    c.block([0.0, 16.4, -18.4], [2.5, 1.5, 0.5], &rock(275));
    pair(c, [0.7, 16.6, -18.7], [0.6, 0.5, 0.12], [0.0; 3], &dot(rgb(0x020203)));
    // Un cuerno en el morro, romo.
    bar(c, [0.0, 17.3, -17.2], [0.0, 18.8, -16.0], 0.9, 1.1, 0.0, &tip(276));
    for k in [1.0, -1.0] {
        // Ceño: una placa que baja hacia el morro y otra que sigue hasta el cuerno.
        tilted(c, [1.75 * k, 18.25, -13.6], [2.5, 1.0, 3.2], [13.0, 12.0 * k, -15.0 * k], &rock(277));
        bar(c, flip([1.6, 18.7, -12.6], k), flip([2.5, 20.9, -10.6], k), 1.7, 1.6, 0.2, &rock(278));
        bar(c, flip([2.4, 20.6, -10.9], k), flip([2.7, 21.7, -8.4], k), 1.1, 1.0, 0.1, &tip(279));
        c.block([2.3 * k, 15.5, -11.9], [1.2, 3.0, 3.6], &rock(280));
        // Quijadas echadas hacia atrás.
        shard(c, flip([2.6, 16.9, -11.6], k), 84.0 * k, 24.0, [1.7, 0.8, 4.8], 281);
        shard(c, flip([2.5, 15.2, -11.8], k), 104.0 * k, 22.0, [1.6, 0.8, 4.2], 291);
        // Colmillos.
        bar(c, flip([1.25, 15.1, -17.5], k), flip([1.35, 13.3, -17.2], k), 0.6, 0.65, 0.0, &tusk);
        teeth(c, [1.35 * k, 14.85, -13.6], [1.35 * k, 14.85, -16.8], 3, 0.8, 0.5, -1.0, &tusk);
    }
    // La crin de la nuca, la más larga.
    shards(c, [0.0, 17.1, -10.4], [2.1, 2.1], &[-88.0, -56.0, -24.0, 24.0, 56.0, 88.0], [1.9, 0.75, 6.4], 34.0, 341);
    shard(c, [0.0, 19.1, -11.0], 0.0, 30.0, [1.7, 0.8, 6.6], 385);
    // Los ojos: una rendija encendida a la sombra del ceño.
    let eye = brush(|s| lit(if s.face == Face::North && s.x * 3 < s.w { 0xF4EFFF } else { 0xB9A6FF }));
    stare(m, "", [2.0, 17.35, -13.5], [1.3, 0.5, 1.6], [0.0, 0.0, -14.0], &eye, &onyx(3, -0.1));
    let c = of(m, "petBoca");
    c.block([0.0, 14.2, -14.3], [2.9, 1.2, 6.2], &rock(285));
    c.block([0.0, 13.7, -16.7], [2.3, 1.5, 1.9], &rock(286));
    c.block([0.0, 14.82, -14.2], [2.2, 0.14, 5.4], &brush(|s| if s.at[2] > -12.6 { lit(0x5B45C8) } else { rgb(0x140C22) }));
    bar(c, [0.0, 13.3, -16.6], [0.0, 11.8, -15.0], 0.9, 0.9, 0.0, &tip(287));
    for k in [1.0, -1.0] {
        bar(c, flip([1.1, 14.5, -17.0], k), flip([1.2, 15.8, -17.1], k), 0.5, 0.55, 0.0, &tusk);
        bar(c, flip([1.3, 13.9, -12.6], k), flip([2.3, 12.7, -10.4], k), 0.9, 0.8, 0.1, &tip(288));
    }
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
    size: 0.92,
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
    pet("pet-obsidian", "Bestia de Obsidiana", shines(temper(Nature::Walker, WILD, 1.42, 0.0, 0.66), Star::Rake, 20.0), Rig::Beast(KILN), obsidian),
    pet("pet-triceratops", "Triceratops", shines(beats(temper(Nature::Rider, RAM, 0.9, 0.0, 0.5), 1.35), Star::Charge, 23.0), Rig::Beast(TRICERATOPS), triceratops),
    moving(pet("pet-cerberus", "Cerbero", shines(temper(Nature::Walker, HELL, 1.42, 0.0, 0.78), Star::Chorus, 21.0), Rig::Beast(HOUND), cerberus), 8, 10.0),
];
