//! Los rex alados, en dos colores, y la viuda negra.

use super::brain::{Act, Nature, Star, Temper};
use super::kit::*;
use super::rig::*;
use super::{Pet, pet, shines, temper};
use crate::model::{Face, Model, Paint};
use crate::paint::{CLEAR, FIRE, Ramp, TOXIC, brush, chance, cloud, lit, rgb};
use crate::wings::{Hide, Skin};

// --- el rex alado ---

const REX: Beast = Beast {
    core: [0.0, 9.6],
    front: [4.2, 9.0],
    hind: [-0.4, 8.7],
    waist: [-0.4, 9.6],
    wide: [2.5, 2.6],
    fore: [1.7, 1.6],
    back: [4.1, 3.8],
    ankle: 0.9,
    meta: 2.5,
    belly: 3.0,
    stout: 1.4,
    sole: 3.0,
    chin: [16.6, 10.9, 2.1],
    neck: [[3.8, 11.2], [5.0, 12.3], [6.1, 13.4], [7.0, 14.3]],
    jaw: [8.2, 13.0],
    tail: [-4.4, 10.2],
    link: 2.6,
    rise: [4.0, 2.0, 7.0],
    wag: 1.0,
    size: 0.98,
    ..PLAIN
};

/// Los colores de un rex.
#[derive(Clone, Copy)]
struct Look {
    skin: Ramp,
    belly: Ramp,
    /// Lo que le arde por dentro.
    hot: Ramp,
    wing: Ramp,
    eye: [u32; 2],
}
const EMBER_REX: Look = Look {
    skin: Ramp([0x0B0809, 0x151012, 0x211A1C, 0x31282A, 0x4E4144, 0x9D8A8C]),
    belly: Ramp([0x2A0A06, 0x4A130A, 0x74200E, 0xA53714, 0xD65F22, 0xFFB169]),
    hot: FIRE,
    wing: Ramp([0x1E0605, 0x3F0C08, 0x74180C, 0xB03311, 0xE8671D, 0xFFC060]),
    eye: [0xFFF3B8, 0xFFA51E],
};
const VENOM_REX: Look = Look {
    skin: Ramp([0x070B0A, 0x0E1513, 0x17211E, 0x23312C, 0x3A4E46, 0x86A597]),
    belly: Ramp([0x14240A, 0x233E10, 0x386019, 0x558A26, 0x80BC3C, 0xCBF28A]),
    hot: TOXIC,
    wing: Ramp([0x08140A, 0x10290F, 0x1C4A18, 0x327A22, 0x5CB834, 0xB9F56A]),
    eye: [0xF6FFC0, 0xA6F02A],
};

/// Piel a bloques con vetas encendidas.
fn veined(l: Look, seed: u32) -> Paint {
    let base = slab_by(l.skin, seed, 0.6, 0.06);
    brush(move |s| {
        let [u, v] = crate::paint::skin(s);
        let line = (cloud(u * 0.42, v * 0.5, seed ^ 7) - 0.5).abs();
        let spot = cloud(u * 0.2 + 5.0, v * 0.2, seed ^ 31);
        if line < 0.024 && spot > 0.54 { l.hot.glow(0.4 + (spot - 0.5) * 1.6) } else { base(s) }
    })
}

fn rex(l: Look) -> Model {
    let mut m = skeleton(&REX);
    let hide = |seed: u32| slab_by(l.skin, seed, 0.6, 0.06);
    let (claw, tooth) = (bony(Ramp([0x6A6152, 0x968C78, 0xBDB39D, 0xDBD3C0, 0xF1ECDF, 0xFFFFFF]), 3), bony(crate::paint::BONE, 5));
    let spine = |lo: f32, hi: f32, seed: u32| ember(l.skin, l.hot, lo, hi, 1, seed);

    let c = of(&mut m, "petCuerpo");
    c.block([0.0, 10.0, -1.6], [6.6, 6.4, 6.6], &veined(l, 11));
    c.block([0.0, 9.6, 2.0], [6.0, 5.8, 4.4], &hide(13));
    c.block([0.0, 6.6, -1.4], [4.4, 0.9, 6.2], &bands(l.belly, 1.5, 2, 15));
    c.block([0.0, 10.8, -4.6], [5.2, 4.8, 1.8], &hide(17));
    // Púas del lomo, que acaban encendidas.
    for (i, (bone, z, y, tall)) in [("petCuerpo", -4.0, 13.2, 2.2), ("petCuerpo", -1.8, 13.4, 2.7), ("petCuerpo", 0.4, 13.3, 2.8), ("petCuerpo", 2.6, 12.6, 2.5)].into_iter().enumerate() {
        tilted(of(&mut m, bone), [0.0, y + tall * 0.32, z], [1.2, tall, 1.5], [28.0, 0.0, 0.0], &spine(y + 0.4, y + tall, 19 + i as u32));
    }
    let widths = [4.6, 4.2, 3.7, 3.2, 2.7, 2.2, 1.7, 1.2];
    tail_blocks(&mut m, &REX, widths, 0.98, |i| if i % 3 == 1 { veined(l, 31 + i as u32) } else { hide(31 + i as u32) });
    for (i, w) in widths.into_iter().enumerate().take(7) {
        let at = link(&REX, i as f32 + 0.5);
        let c = of(&mut m, &format!("petCola{i}"));
        c.block([0.0, at[1] - w * 0.48, at[2]], [w * 0.66, 0.5, REX.link + 0.2], &bands(l.belly, 1.3, 2, 41));
        let tall = 2.3 - i as f32 * 0.2;
        let y = at[1] + w * 0.5;
        tilted(c, [0.0, y + tall * 0.25, at[2]], [0.95, tall, 1.2], [28.0, 0.0, 0.0], &spine(y + 0.2, y + tall * 0.8, 43 + i as u32));
    }
    let hand = Limb { thigh: [1.3, 1.5], shin: [1.1, 1.2], paw: [1.3, 0.8, 1.4], claws: 2, nail: [0.45, 0.7, 1.1] };
    let foot = Limb { thigh: [3.3, 4.8], shin: [2.3, 2.6], paw: [3.3, 1.2, 3.8], claws: 3, nail: [0.8, 1.0, 1.7] };
    limbs(&mut m, &REX, [hand, foot], &hide(51), &hide(53), &claw);
    // Espolones, y una grieta encendida en el muslo.
    for (name, k) in [("TI", 1.0), ("TD", -1.0)] {
        let p = joint(&m, &format!("petPie{name}"));
        tilted(of(&mut m, &format!("petPie{name}")), [p[0], p[1] - 1.0, p[2] + 1.4], [0.7, 1.6, 0.7], [-40.0, 0.0, 0.0], &claw);
        let h = joint(&m, &format!("petMuslo{name}"));
        of(&mut m, &format!("petMuslo{name}")).block([h[0] + 1.7 * k, h[1] - 1.4, h[2] - 0.2], [0.3, 3.0, 2.6], &veined(l, 55));
    }

    for i in 0..3 {
        let p = mid(REX.neck[i]);
        let w = 4.8 - i as f32 * 0.25;
        let c = of(&mut m, &format!("petCuello{i}"));
        c.block([0.0, p[1] + 0.3, p[2] - 0.5], [w, 4.4 - i as f32 * 0.2, 3.2], &hide(61 + i as u32));
        c.block([0.0, p[1] - 1.7, p[2] - 0.8], [w * 0.6, 0.8, 2.6], &bands(l.belly, 1.3, 2, 65));
        tilted(c, [0.0, p[1] + 2.9, p[2] + 0.2], [0.95, 1.9, 1.2], [38.0, 0.0, 0.0], &spine(p[1] + 2.4, p[1] + 4.2, 67));
    }
    // Cabezón de mandíbula enorme, con cuernos sobre los ojos.
    let c = of(&mut m, "petCabeza");
    c.block([0.0, 16.2, -9.6], [6.4, 5.4, 5.6], &hide(71));
    c.block([0.0, 15.0, -14.6], [5.0, 3.2, 5.6], &hide(73));
    c.block([0.0, 16.8, -13.7], [2.6, 1.0, 5.0], &hide(75));
    c.block([0.0, 14.0, -15.0], [4.5, 0.9, 4.4], &slab_by(l.belly, 77, 0.3, 0.05));
    for k in [1.0, -1.0] {
        c.block([2.9 * k, 14.2, -9.8], [1.2, 3.4, 3.8], &hide(79));
        // Arruga encendida del hocico y ollares.
        c.block([2.52 * k, 15.7, -14.6], [0.14, 0.5, 3.6], &brush(move |s| l.hot.glow(0.45 + (s.uv()[0] * 7.0).sin() * 0.15)));
        c.block([1.3 * k, 16.6, -16.8], [1.2, 0.9, 1.2], &hide(81));
        c.block([1.3 * k, 16.5, -17.42], [0.7, 0.45, 0.12], &dot(rgb(0x060404)));
        tilted(c, [2.4 * k, 18.75, -12.2], [3.2, 1.1, 3.2], [-6.0, 0.0, -18.0 * k], &hide(83));
        bar(c, [2.3 * k, 18.4, -9.6], [3.3 * k, 21.2, -8.4], 1.5, 1.6, 0.2, &spine(19.0, 23.0, 85));
        bar(c, [3.3 * k, 21.0, -8.5], [3.4 * k, 23.0, -9.4], 0.9, 1.0, 0.2, &spine(19.0, 23.0, 87));
        // Dientes como puñales.
        teeth(c, [2.1 * k, 13.6, -11.2], [2.1 * k, 13.6, -16.8], 6, 1.5, 0.62, -1.0, &tooth);
    }
    teeth(c, [-1.5, 13.6, -17.1], [1.5, 13.6, -17.1], 4, 1.3, 0.58, -1.0, &tooth);
    let eye = brush(move |s| if s.w > 2 && s.face == Face::North && (s.at[0].abs() - 2.1).abs() < 0.24 { rgb(0x0A0605) } else if s.y == 0 { lit(l.eye[0]) } else { lit(l.eye[1]) });
    stare(&mut m, "", [2.4, 17.55, -12.1], [1.9, 1.15, 1.6], [0.0, 0.0, -16.0], &eye, &hide(89));
    let c = of(&mut m, "petBoca");
    c.block([0.0, 12.2, -12.6], [4.4, 1.7, 8.4], &hide(91));
    c.block([0.0, 13.1, -12.4], [3.4, 0.2, 7.4], &dot(rgb(0x6E1A1C)));
    c.block([0.0, 13.3, -11.6], [1.7, 0.4, 5.0], &dot(rgb(0xA83A3C)));
    c.block([0.0, 11.2, -12.4], [3.0, 0.5, 7.0], &bands(l.belly, 1.4, 2, 93));
    for k in [1.0, -1.0] {
        teeth(c, [1.85 * k, 12.9, -11.6], [1.85 * k, 12.9, -16.4], 5, 1.2, 0.54, 1.0, &tooth);
    }
    breath(&mut m, "", [0.0, 13.6, -17.0], l.hot);

    let look = Hide { bone: l.skin, skin: l.wing, claw: Ramp([0x6A6152, 0x968C78, 0xBDB39D, 0xDBD3C0, 0xF1ECDF, 0xFFFFFF]), look: Skin::Torn(0.7), thick: 1.15 };
    for k in [1.0, -1.0] {
        folding(&mut m, k, "petCuerpo", [2.1 * k, 12.8, -2.2], look, &hide(95), &claw, 1.2);
    }
    m
}

/// El chorro largo del rex de fuego: seis llamaradas que salen una tras otra y
/// crecen según se alejan.
fn torrent(m: &mut Model, hot: Ramp) {
    let at = [0.0, 13.7, -17.4];
    for n in 0..7 {
        let age = format!("math.mod(query.life_time * 1.7 + {:.3}, 1)", n as f32 / 7.0);
        let name = format!("petFuegoChorro{n}");
        let b = m.bone(&name, "petCabeza", at).moves(format!("math.sin(query.life_time * 500 + {}) * {age} * 2.4", n * 97), format!("{age} * {age} * 5"), format!("-1 - {age} * 33"));
        b.rotates("", "", format!("query.life_time * 460 + {}", n * 51));
        b.scales(format!("{} * (0.4 + {age} * 1.5) * math.min(1, (1 - {age}) * 3.4)", q(STAR))).glows();
        let flame = brush(move |s| {
            let d = chance((s.at[0] * 1.6).floor() as i32 + n * 7, (s.at[1] * 1.6).floor() as i32 + (s.at[2] * 1.6).floor() as i32 * 13, 5);
            hot.glow(0.42 + d * 0.62)
        });
        b.block(at, [3.0, 3.0, 5.4], &flame);
        b.block(at, [4.2, 1.7, 4.2], &flame);
        b.block(at, [1.7, 4.2, 4.2], &flame);
    }
}
/// La bola de veneno: se hincha en la boca, vuela en arco goteando y deja un
/// charco que burbujea.
fn spittle(m: &mut Model, hot: Ramp) {
    let (mouth, land) = ([0.0, 13.6, -16.6], [0.0, 0.0, -50.0]);
    let goo = |seed: u32| slab_by(hot, seed, 0.5, 0.34);
    let lump = |b: &mut crate::model::Bone, at: [f32; 3], w: f32, seed: u32| {
        for s in [[w, w * 0.74, w * 0.74], [w * 0.74, w, w * 0.74], [w * 0.74, w * 0.74, w]] {
            b.block(at, s, &goo(seed));
        }
    };
    let b = m.bone("petFuegoBuche", "petCabeza", mouth).rotates("", "", "query.life_time * 200").scales(format!("{} * math.clamp(1 - {} * 14, 0, 1)", q(STAR), q(STAR + 1)));
    b.glow = true;
    lump(b, mouth, 3.4, 3);
    let from = [0.0, 13.6, -21.0];
    for n in 0..4 {
        let (name, u) = (format!("petFuegoBola{n}"), format!("math.clamp({} - {:.2}, 0, 1)", q(STAR + 1), n as f32 * 0.075));
        let b = m.bone(&name, "lexPet", from).moves("", format!("{u} * {:.1} + {u} * (1 - {u}) * 17", land[1] - from[1]), format!("{u} * {:.1}", land[2] - from[2]));
        b.rotates("query.life_time * -420", "", "").scales(format!("{} * math.clamp({u} * 14, 0, 1)", q(STAR))).glows();
        lump(b, from, [3.5, 1.7, 1.2, 0.8][n], 5 + n as u32);
    }
    let b = m.bone("petFuegoCharco", "lexPet", [0.0, 0.15, land[2]]);
    b.motion.scale = [q(STAR + 2), "1".into(), q(STAR + 2)];
    b.glow = true;
    disc(b, [0.0, 0.15, land[2]], 7.0, move |r, a, s| {
        let edge = 0.72 + (cloud((a / 60.0).rem_euclid(6.0), 1.0, 9) - 0.5) * 0.6;
        let spot = chance((s.at[0] * 1.3).floor() as i32, (s.at[2] * 1.3).floor() as i32, 7);
        if r > edge { CLEAR } else if r > edge - 0.14 { hot.glow(0.3) } else { hot.glow(0.5 + spot * 0.4) }
    });
    for (i, (x, z)) in [(-2.6, -1.4), (1.8, 2.2), (0.4, -2.8), (3.0, -0.6), (-1.6, 2.6)].into_iter().enumerate() {
        let age = format!("math.mod(query.life_time * 1.3 + {:.2}, 1)", i as f32 * 0.21);
        let at = [x, 0.4, land[2] + z];
        let name = format!("petFuegoBurbuja{i}");
        m.bone(&name, "lexPet", at).moves("", format!("{age} * 4"), "").scales(format!("{} * math.sin({age} * 180)", q(STAR + 2))).glows();
        of(m, &name).block(at, [1.3; 3], &goo(11 + i as u32));
    }
}

// --- la viuda negra ---

const WIDOW: Beast = Beast {
    core: [0.0, 5.4],
    front: [2.7, 5.4],
    hind: [-1.7, 5.4],
    waist: [-2.4, 6.0],
    wide: [2.1, 2.1],
    fore: [6.6, 7.8],
    belly: 1.8,
    neck: [[2.6, 5.6], [2.6, 5.6], [2.6, 5.6], [2.6, 5.6]],
    jaw: [4.6, 4.9],
    tail: [-11.6, 5.6],
    link: 1.5,
    rise: [-20.0, -16.0, -6.0],
    wag: 1.4,
    size: 0.98,
    ..PLAIN
};
const GLOSS: Ramp = Ramp([0x050506, 0x0B0B0D, 0x141417, 0x212126, 0x3F3F49, 0xA2A2B2]);
const BLOOD: Ramp = Ramp([0x4A0206, 0x86060C, 0xC01016, 0xF0252A, 0xFF6A62, 0xFFD0C8]);

fn widow() -> Model {
    let mut m = Model::new();
    root(&mut m, WIDOW.size);
    m.bone("petCuerpo", "lexPet", mid(WIDOW.core)).moves("", q(BODY_Y), "").rotates(q(BODY_P), q(BODY_W), q(BODY_R));
    m.bone("petLomo", "petCuerpo", mid(WIDOW.waist)).rotates(q(REAR_P), q(REAR_W), "");
    m.bone("petCabeza", "petCuerpo", mid(WIDOW.neck[3])).rotates(q(HEAD_P), q(HEAD_W), "");
    let shell = |seed: u32| slab_by(GLOSS, seed, 0.75, 0.02);
    let red = |seed: u32| slab_by(BLOOD, seed, 0.3, 0.1);

    let c = of(&mut m, "petCuerpo");
    c.block([0.0, 5.7, -0.6], [5.0, 3.0, 5.2], &shell(11));
    c.block([0.0, 7.3, -0.4], [3.4, 0.7, 3.6], &shell(13));
    c.block([0.0, 6.0, 2.2], [1.8, 1.6, 1.2], &shell(15));
    // El abdomen: una bola brillante y enorme, con el reloj de arena encendido.
    let c = of(&mut m, "petLomo");
    let mark = |back: f32, side: f32, long: f32| (side.abs() < 0.42 + (back.abs() / long) * 1.7) && back.abs() < long;
    let bulb = move |seed: u32| {
        let base = slab_by(GLOSS, seed, 0.42, 0.02);
        brush(move |s| {
            let hit = match s.face {
                Face::Up => s.at[1] > 11.0 && mark(s.at[2] - 6.4, s.at[0], 2.7),
                Face::Down => s.at[1] < 4.4 && mark(s.at[2] - 6.4, s.at[0], 2.6),
                Face::South => s.at[2] > 10.0 && mark(s.at[1] - 8.0, s.at[0], 2.6),
                _ => false,
            };
            // Un brillo de charol arriba a un lado.
            if hit { BLOOD.glow(0.62 + (chance((s.at[0] * 2.0) as i32, (s.at[2] * 2.0) as i32, 3) - 0.5) * 0.2) } else { base(s) }
        })
    };
    for (i, size) in [[9.4, 4.8, 5.6], [8.0, 6.8, 7.2], [5.0, 9.4, 5.4], [6.4, 8.4, 6.8], [5.2, 5.0, 9.6], [6.8, 6.2, 8.6]].into_iter().enumerate() {
        c.block([0.0, 7.8, 6.4], size, &bulb(21 + i as u32));
    }
    c.block([0.0, 5.6, 10.6], [2.2, 1.8, 1.8], &shell(27));
    for k in [1.0, -1.0] {
        c.block([0.6 * k, 5.5, 11.8], [0.6, 0.7, 1.2], &red(29));
        // Manchas rojas por los lados.
        c.block([4.72 * k, 8.6, 5.2], [0.3, 1.3, 1.1], &red(31));
        c.block([4.72 * k, 7.4, 7.2], [0.3, 1.1, 1.3], &red(33));
    }
    // Su hilo, para descolgarse: sale de las hileras y siempre sube derecho.
    let spin = [0.0, 5.6, 11.8];
    let b = m.bone("petFuegoHilo", "petLomo", spin).rotates(format!("0 - {} - {}", q(BODY_P), q(REAR_P)), "", "");
    b.motion.scale = [format!("math.min(1, {} * 12)", q(STAR)), q(STAR), format!("math.min(1, {} * 12)", q(STAR))];
    b.cube([-0.14, spin[1], spin[2] - 0.14], [0.28, 58.0, 0.28], &brush(move |s| {
        let up = (s.at[1] - spin[1]) / 58.0;
        if chance((s.at[1] * 2.0) as i32, 1, 5) < (up - 0.45) * 1.8 { CLEAR } else { rgb(if (s.at[1] as i32) % 5 == 0 { 0xFFFFFF } else { 0xD5D9E2 }) }
    }));
    // El que va dejando al andar.
    let silk = dot([232, 236, 244, 150]);
    for i in 0..LINKS {
        let up = if i == 0 { "petLomo".to_string() } else { format!("petCola{}", i - 1) };
        let at = link(&WIDOW, i as f32);
        let b = m.bone(&format!("petCola{i}"), &up, at).rotates(q(TAIL + i * 2), q(TAIL + i * 2 + 1), "");
        if i == 0 {
            // Al descolgarse, el que arrastra lo recoge.
            b.motion.scale = std::array::from_fn(|_| format!("1 - {}", q(STAR + 2)));
        }
        b.block([at[0], at[1], at[2] + WIDOW.link / 2.0], [0.2, 0.2, WIDOW.link + 0.1], &silk);
    }

    // Cabeza: ocho ojos, quelíceros con colmillos y palpos.
    let c = of(&mut m, "petCabeza");
    c.block([0.0, 5.9, -4.6], [4.2, 3.4, 3.4], &shell(41));
    c.block([0.0, 7.6, -4.6], [2.8, 0.6, 2.6], &shell(43));
    for (x, y, w) in [(0.75, 6.5, 0.95), (1.75, 6.9, 0.62), (1.55, 5.75, 0.5), (0.5, 7.4, 0.5)] {
        for k in [1.0, -1.0] {
            c.block([x * k, y, -6.35], [w, w, 0.36], &brush(|s| if s.x == 0 && s.y == 0 && s.w > 2 { lit(0xFFFFFF) } else { lit(0xFF1E22) }));
        }
    }
    for (side, k) in [("I", 1.0), ("D", -1.0)] {
        let p = [0.85 * k, 4.9, -5.9];
        m.bone(&format!("petQuelicero{side}"), "petCabeza", p).rotates(format!("{} * -0.8", q(JAW)), "", format!("({} * 0.6 + {} * 0.4) * {k:.0}", q(CLAW + 2), q(JAW)));
        let c = of(&mut m, &format!("petQuelicero{side}"));
        c.block([p[0], 4.2, -6.2], [1.3, 2.2, 1.5], &shell(45));
        bar(c, [p[0], 3.2, -6.6], [p[0] - 0.3 * k, 1.6, -6.3], 0.6, 0.6, 0.1, &red(47));
        let p = [1.7 * k, 5.2, -5.4];
        m.bone(&format!("petPalpo{side}"), "petCabeza", p).rotates(format!("{} * -1 - 14", q(if k > 0.0 { CLAW } else { CLAW + 1 })), format!("({} * 0.6 + {}) * {:.1}", q(CLAW + 2), q(CLAW + 3), -k * 0.5), "");
        let c = of(&mut m, &format!("petPalpo{side}"));
        bar(c, p, [2.6 * k, 5.6, -8.0], 0.9, 0.9, 0.1, &shell(49));
        bar(c, [2.6 * k, 5.6, -7.9], [2.2 * k, 3.8, -9.8], 0.75, 0.75, 0.1, &shell(51));
        c.block([2.2 * k, 3.6, -9.9], [0.8, 0.7, 0.8], &red(53));
    }

    // Ocho patas de tres piezas: suben, bajan y acaban en aguja.
    let [long, down] = WIDOW.fore;
    for i in 0..8 {
        let k = if i % 2 == 0 { 1.0 } else { -1.0 };
        let (h, v) = (WIDOW.hip(i), CRAWL + i * 3);
        let [turn, thigh, shin] = ["petPataGiro", "petPataMuslo", "petPataCana"].map(|n| format!("{n}{i}"));
        m.bone(&turn, "petCuerpo", h).rotates("", qx(v, k), "");
        m.bone(&thigh, &turn, h).rotates("", "", qx(v + 1, -k));
        let c = of(&mut m, &thigh);
        let at = |x: f32| [h[0] + x * k, h[1], h[2]];
        let w = if i < 2 || i > 5 { 1.35 } else { 1.15 };
        c.block(at(long * 0.18), [long * 0.42, w * 1.1, w * 1.1], &shell(61));
        c.block(at(long * 0.6), [long * 0.72, w, w], &shell(63 + i as u32));
        c.block(at(long), [1.0, w * 1.24, w * 1.24], &red(65));
        c.block([at(long * 0.55)[0], h[1] + w * 0.7, h[2]], [0.4, 0.8, 0.4], &shell(67));
        let knee = at(long);
        m.bone(&shin, &thigh, knee).rotates("", "", qx(v + 2, k));
        let c = of(&mut m, &shin);
        c.block([knee[0] + down * 0.3 * k, knee[1], knee[2]], [down * 0.62, w * 0.82, w * 0.82], &shell(69));
        c.block([knee[0] + down * 0.62 * k, knee[1], knee[2]], [0.7, w * 0.95, w * 0.95], &red(71));
        c.block([knee[0] + down * 0.8 * k, knee[1], knee[2]], [down * 0.36, w * 0.5, w * 0.5], &shell(73));
        c.block([knee[0] + down * 0.97 * k, knee[1], knee[2]], [down * 0.08, w * 0.3, w * 0.3], &dot(rgb(0xD8D8E0)));
    }
    m
}

// --- la lista ---

const TYRANT: &[(Act, f32)] = &[(Act::Roar, 1.7), (Act::Fire, 1.4), (Act::Stomp, 1.5), (Act::Sniff, 1.0), (Act::Pounce, 1.1), (Act::Scratch, 0.8), (Act::Stretch, 0.8), (Act::Shake, 0.7), (Act::Flutter, 0.8), (Act::Stroll, 1.4), (Act::Sit, 0.8), (Act::Chase, 0.7), (Act::Sleep, 0.7)];
const HUNT: &[(Act, f32)] = &[(Act::Roar, 1.6), (Act::Flutter, 1.2), (Act::Sniff, 1.1), (Act::Pounce, 1.3), (Act::Shake, 0.7), (Act::Stroll, 1.6), (Act::Circle, 1.0), (Act::Sit, 0.9), (Act::Sleep, 0.5)];
const RUNNERS: Temper = temper(Nature::Runner, TYRANT, 1.65, 1.3, 1.0);

fn rex_of_fire() -> Model {
    let mut m = rex(EMBER_REX);
    torrent(&mut m, EMBER_REX.hot);
    m
}
fn rex_of_venom() -> Model {
    let mut m = rex(VENOM_REX);
    spittle(&mut m, VENOM_REX.hot);
    m
}

pub static ALL: [Pet; 3] = [
    pet("pet-rexfire", "Rex Alado de Fuego", shines(RUNNERS, Star::Blaze, 15.0), Rig::Rex(REX), rex_of_fire),
    pet("pet-rexvenom", "Rex Alado Tóxico", shines(RUNNERS, Star::Venom, 12.0), Rig::Rex(REX), rex_of_venom),
    pet("pet-blackwidow", "Viuda Negra", shines(temper(Nature::Walker, HUNT, 1.55, 0.0, 0.4), Star::Thread, 25.0), Rig::Crawler(WIDOW), widow),
];
