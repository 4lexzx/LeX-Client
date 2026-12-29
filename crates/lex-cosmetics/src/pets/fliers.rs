//! Los guivernos y el murciélago de huesos. Se dibujan tumbados, con el pecho
//! hacia abajo: al flotar el cuerpo se yergue.

use super::brain::{Act, Nature, Star};
use super::kit::*;
use super::rig::*;
use super::{Pet, beats, pet, shines, temper};
use crate::model::{Model, Spot};
use crate::paint::{CLEAR, FIRE, Ramp, brush, chance, lit, rgb};

const INK: Ramp = Ramp([0x070708, 0x0E0E10, 0x17171A, 0x232328, 0x3A3A42, 0x85858F]);
const PEARL: Ramp = Ramp([0x83827F, 0xA9A8A4, 0xCBCAC5, 0xE3E2DE, 0xF4F3F0, 0xFFFFFF]);
const FOG: Ramp = Ramp([0x2A2A2E, 0x44444A, 0x64646B, 0x88888F, 0xB0B0B6, 0xE8E8EC]);
const MARBLE: Ramp = Ramp([0x6E6E76, 0x9A9AA2, 0xC0C0C6, 0xDCDCE0, 0xF0F0F2, 0xFFFFFF]);
const OLD_BONE: Ramp = Ramp([0x5A5140, 0x857A62, 0xB0A486, 0xD2C8AA, 0xEAE3CB, 0xFFFDF2]);

// --- el guiverno del olvido ---

const OBLIVION: Beast = Beast {
    core: [0.0, 8.0],
    waist: [-2.2, 8.0],
    front: [3.0, 6.8],
    hind: [-3.4, 6.6],
    wide: [2.0, 1.8],
    fore: [2.3, 2.1],
    back: [3.0, 2.8],
    ankle: 1.0,
    belly: 2.0,
    neck: [[3.9, 8.6], [5.1, 9.4], [6.3, 10.2], [7.3, 10.8]],
    jaw: [9.2, 10.2],
    chin: [15.2, 9.3, 1.4],
    stout: 1.0,
    tail: [-5.0, 8.4],
    link: 2.7,
    rise: [-4.0, 2.0, 8.0],
    wag: 0.9,
    size: 0.96,
    tilt: 66.0,
    ..PLAIN
};

fn oblivion() -> Model {
    let mut m = skeleton(&OBLIVION);
    let hide = |seed: u32| slab_by(INK, seed, 0.55, 0.03);
    let plates = |seed: u32| bands(PEARL, 1.5, 2, seed);
    let claw = bony(PEARL, 3);
    let c = of(&mut m, "petCuerpo");
    c.block([0.0, 8.3, -1.4], [5.2, 4.6, 6.0], &hide(11));
    c.block([0.0, 6.05, -1.4], [4.2, 1.3, 6.1], &plates(13));
    c.block([0.0, 7.2, -4.45], [3.6, 2.6, 0.5], &bands(PEARL, 1.5, 1, 13));
    pair(c, [2.4, 8.9, -3.0], [1.6, 3.4, 2.8], [0.0, 0.0, -10.0], &hide(15));
    let c = of(&mut m, "petLomo");
    c.block([0.0, 8.2, 3.0], [4.2, 4.0, 4.6], &hide(17));
    c.block([0.0, 6.3, 3.0], [3.4, 1.1, 4.7], &plates(19));
    let widths = [3.2, 3.0, 2.7, 2.4, 2.1, 1.8, 1.5, 1.1];
    tail_blocks(&mut m, &OBLIVION, widths, 0.95, |i| hide(21 + i as u32));
    for (i, w) in widths.into_iter().enumerate() {
        // La panza clara llega hasta la punta de la cola.
        let at = link(&OBLIVION, i as f32 + 0.5);
        let c = of(&mut m, &format!("petCola{i}"));
        c.block([0.0, at[1] - w * 0.4, at[2]], [w * 0.84, w * 0.34, OBLIVION.link + 0.3], &plates(31 + i as u32));
        if i % 2 == 0 {
            spike(c, [0.0, at[1] + w * 0.46, at[2]], 0.9, 0.5, &hide(41));
        }
    }
    spike(of(&mut m, "petCola7"), link(&OBLIVION, 8.3), 2.2, 0.5, &hide(43));
    let arm = Limb { thigh: [1.7, 1.9], shin: [1.4, 1.5], paw: [1.9, 1.0, 2.2], claws: 3, nail: [0.4, 0.6, 1.2] };
    limbs(&mut m, &OBLIVION, [arm, Limb { thigh: [2.2, 2.8], shin: [1.6, 1.8], paw: [2.1, 1.0, 2.8], ..arm }], &hide(51), &hide(53), &claw);

    for i in 0..3 {
        let p = mid(OBLIVION.neck[i]);
        let c = of(&mut m, &format!("petCuello{i}"));
        let w = 3.4 - i as f32 * 0.3;
        c.block([0.0, p[1] + 0.3, p[2] - 0.6], [w, w * 0.95, 2.5], &hide(61 + i as u32));
        c.block([0.0, p[1] - w * 0.36, p[2] - 0.7], [w * 0.84, w * 0.36, 2.4], &plates(65 + i as u32));
    }
    // Cabeza estrecha y larga, con cuernos blancos a franjas echados hacia atrás.
    let c = of(&mut m, "petCabeza");
    c.block([0.0, 12.0, -9.2], [5.0, 4.0, 4.8], &hide(71));
    c.block([0.0, 11.4, -13.0], [3.4, 2.5, 4.4], &hide(73));
    c.block([0.0, 12.5, -12.9], [2.0, 0.6, 4.2], &hide(75));
    c.block([0.0, 10.55, -13.0], [3.5, 0.9, 4.5], &slab_by(PEARL, 77, 0.2, 0.06));
    let horned = |from: f32, to: f32| {
        let bone = bony(PEARL, 79);
        brush(move |s: &crate::model::Spot| {
            let t = (s.at[2] - from) / (to - from);
            if (0.0..1.0).contains(&t) && (t * 5.0).fract() < 0.3 { rgb(0x17171A) } else { bone(s) }
        })
    };
    for k in [1.0, -1.0] {
        chain(c, &flips(&[[1.6, 13.6, -8.4], [2.3, 15.8, -6.4], [3.0, 17.0, -3.4], [3.3, 17.2, -0.2]], k), [1.3, 0.6], [1.3, 0.6], &horned(-8.4, 0.0));
        chain(c, &flips(&[[2.3, 12.4, -7.6], [3.5, 13.3, -5.4], [4.1, 13.4, -2.8]], k), [1.0, 0.5], [1.0, 0.5], &horned(-7.6, -2.8));
        c.block([2.2 * k, 10.7, -8.8], [1.1, 1.8, 3.0], &hide(81));
        c.block([1.0 * k, 12.4, -15.0], [0.5, 0.4, 0.4], &dot(rgb(0x030304)));
        teeth(c, [1.45 * k, 10.2, -11.4], [1.45 * k, 10.2, -14.9], 4, 0.9, 0.36, -1.0, &claw);
        tilted(c, [1.9 * k, 13.75, -10.6], [2.4, 0.8, 2.8], [-10.0, 0.0, -18.0 * k], &hide(83));
    }
    let eye = brush(|s| lit(if s.y == 0 { 0xFFFFFF } else { 0xDDE6FF }));
    stare(&mut m, "", [1.9, 12.75, -11.35], [1.7, 1.0, 0.7], [0.0, 0.0, -18.0], &eye, &hide(85));
    let c = of(&mut m, "petBoca");
    c.block([0.0, 9.8, -11.9], [3.0, 0.8, 5.7], &slab_by(PEARL, 87, 0.3, 0.0));
    c.block([0.0, 10.24, -11.8], [1.9, 0.14, 4.8], &dot(rgb(0x3B2A3C)));
    for k in [1.0, -1.0] {
        c.block([1.0 * k, 10.5, -14.2], [0.36, 0.8, 0.36], &claw);
    }
    breath(&mut m, "", [0.0, 10.3, -15.2], FOG);

    // Alas enormes, de arcos profundos y piel gris que deja pasar la luz.
    let f = fan(
        &[[0.0, 0.0], [4.6, 2.2], [8.6, 7.2]],
        &[&[[13.4, 8.4], [18.6, 5.0], [22.4, -1.6]], &[[12.0, 5.0], [15.2, 0.0], [16.4, -6.2]], &[[9.6, 3.4], [10.6, -2.2], [10.0, -8.4]], &[[7.2, 3.0], [6.2, -2.6], [4.6, -7.6]]],
        [0.6, -6.0],
        0.34,
    );
    let ink = slab_by(INK, 91, 0.4, 0.0);
    for k in [1.0, -1.0] {
        let mut ribs = f.ribs([1.8, 1.3], [1.0, 0.5], &ink);
        ribs.push(Rib { line: vec![[8.6, 7.0], [7.6, 9.8]], thick: [1.0, 0.5], z: 0.0, paint: claw.clone() });
        ribs.push(Rib { line: vec![[8.7, 7.2], [10.2, 9.6]], thick: [0.8, 0.4], z: 0.0, paint: ink.clone() });
        sail(&mut m, k, "petCuerpo", [1.7 * k, 10.2, -2.4], true, &[5.0, 9.4, 13.4, 17.6], f.frame(), &ribs, panes(&f, MARBLE, 0x141416, 0.6, 93));
        // Al dormirse las recoge.
        of(&mut m, if k > 0.0 { "petAlaI" } else { "petAlaD" }).scales(format!("0.42 + {} * 0.58", q(OPEN)));
    }
    m
}

// --- el guiverno infernal ---

const INFERNO: Beast = Beast {
    core: [0.0, 7.0],
    waist: [-1.4, 7.0],
    front: [1.9, 5.9],
    hind: [-2.7, 5.7],
    wide: [1.6, 1.3],
    fore: [1.6, 1.5],
    back: [1.9, 1.7],
    ankle: 0.8,
    belly: 2.0,
    neck: [[2.6, 7.4], [3.1, 7.7], [3.6, 8.0], [4.1, 8.3]],
    jaw: [5.9, 8.4],
    tail: [-3.6, 7.2],
    link: 2.4,
    rise: [-6.0, 4.0, 14.0],
    wag: 1.3,
    size: 1.0,
    tilt: 62.0,
    ..PLAIN
};
const BASALT: Ramp = Ramp([0x0B0808, 0x141010, 0x1E1718, 0x2B2122, 0x413335, 0x7A6466]);
const EMBERS: Ramp = Ramp([0x2A0605, 0x450A08, 0x5F100C, 0x7E1914, 0xA42A20, 0xE0604E]);
const CORAL: Ramp = Ramp([0x7A1A14, 0xB82E22, 0xFF4A3A, 0xFF7A62, 0xFFA088, 0xFFE2D2]);

fn inferno() -> Model {
    let mut m = skeleton(&INFERNO);
    let hide = |seed: u32, light: f32| slab_by(BASALT, seed, 0.5, light);
    let red = |seed: u32, light: f32| slab_by(EMBERS, seed, 0.4, light);
    let claw = slab_by(PEARL, 3, 0.2, 0.2);
    // De la brasa de la base al blanco de la punta, siguiendo la altura.
    let hot = |lo: f32, hi: f32, seed: u32| {
        brush(move |s: &Spot| {
            let t = (s.at[1] - lo) / (hi - lo);
            let t = 0.1 + t * 0.95 + (tone(s, seed, 0.3) - 0.36) * 0.7;
            if t > 0.5 { CORAL.glow(t) } else { CORAL.at(t) }
        })
    };

    // Cuerpo delgado, con la barriga roja a placas.
    let c = of(&mut m, "petCuerpo");
    c.block([0.0, 7.2, -0.7], [4.3, 3.9, 4.8], &hide(11, 0.0));
    c.block([0.0, 7.3, -2.9], [3.7, 3.6, 1.6], &hide(12, 0.05));
    c.block([0.0, 5.3, -1.1], [2.5, 0.6, 5.2], &bands(EMBERS, 1.25, 2, 13));
    c.block([0.0, 6.4, -3.75], [2.5, 2.4, 0.4], &bands(EMBERS, 1.25, 1, 13));
    pair(c, [2.05, 8.3, -2.2], [1.2, 2.4, 2.6], [0.0, 0.0, -12.0], &hide(14, 0.12));
    let c = of(&mut m, "petLomo");
    c.block([0.0, 7.1, 2.4], [3.7, 3.4, 3.4], &hide(15, -0.02));
    c.block([0.0, 5.4, 2.4], [2.1, 0.5, 3.2], &bands(EMBERS, 1.25, 2, 16));
    for (i, (bone, y, z, tall)) in [("petCuerpo", 9.2, -2.4, 1.6), ("petCuerpo", 9.2, -0.5, 1.9), ("petLomo", 8.9, 1.5, 1.7), ("petLomo", 8.6, 3.2, 1.3)].into_iter().enumerate() {
        let c = of(&mut m, bone);
        bar(c, [0.0, y - 0.3, z], [0.0, y + tall * 0.6, z + 0.8], 0.8, 1.2, 0.1, &red(17 + i as u32, 0.1));
        bar(c, [0.0, y + tall * 0.5, z + 0.7], [0.0, y + tall, z + 1.6], 0.55, 0.6, 0.1, &hot(y - 0.8, y + tall + 1.6, 18));
    }
    // La cola, larga y fina, a tramos de rojo oscuro; en la punta, una llama.
    tail_blocks(&mut m, &INFERNO, [2.4, 2.1, 1.9, 1.7, 1.5, 1.35, 1.2, 1.1], 0.95, |i| if i == 0 { hide(21, 0.0) } else { red(21 + i as u32, if i % 2 == 0 { 0.06 } else { -0.08 }) });
    for i in [1, 3, 5] {
        let at = link(&INFERNO, i as f32 + 0.5);
        let c = of(&mut m, &format!("petCola{i}"));
        bar(c, [0.0, at[1] + 0.6, at[2] - 0.6], [0.0, at[1] + 1.9 - i as f32 * 0.14, at[2] + 0.7], 0.55, 0.8, 0.1, &hide(27, 0.2));
    }
    tail_fire(&mut m);
    let arm = Limb { thigh: [1.4, 1.6], shin: [1.1, 1.2], paw: [1.5, 0.8, 1.6], claws: 3, nail: [0.36, 0.5, 0.8] };
    limbs(&mut m, &INFERNO, [arm, Limb { thigh: [1.7, 2.1], shin: [1.3, 1.5], paw: [1.8, 0.9, 2.1], ..arm }], &hide(31, 0.05), &hide(33, 0.1), &claw);
    for i in 0..3 {
        let p = mid(INFERNO.neck[i]);
        let c = of(&mut m, &format!("petCuello{i}"));
        c.block([0.0, p[1] + 0.3, p[2] - 0.2], [3.0, 3.0, 1.8], &hide(35 + i as u32, 0.03));
        c.block([0.0, p[1] - 1.1, p[2] - 0.4], [1.9, 0.6, 1.6], &red(36, 0.05));
    }

    // Cabezón, con dos cuernos cortos y gordos que acaban al rojo blanco.
    let c = of(&mut m, "petCabeza");
    c.block([0.0, 11.1, -6.0], [6.4, 5.4, 5.4], &hide(41, 0.03));
    c.block([0.0, 9.95, -9.6], [4.2, 2.6, 3.4], &hide(43, 0.08));
    tilted(c, [0.0, 11.3, -9.3], [2.0, 0.7, 3.4], [9.0, 0.0, 0.0], &hide(45, 0.18));
    c.block([0.0, 8.78, -9.4], [4.3, 0.42, 3.5], &red(47, 0.2));
    tilted(c, [0.0, 13.95, -6.3], [3.4, 0.7, 4.0], [6.0, 0.0, 0.0], &hide(48, 0.14));
    pair(c, [3.05, 9.6, -5.6], [0.9, 2.6, 3.4], [0.0, 8.0, 6.0], &red(49, 0.0));
    for k in [1.0, -1.0] {
        let line = flips(&[[2.1, 13.0, -5.4], [3.3, 15.5, -4.7], [3.8, 17.7, -5.0], [3.4, 19.5, -6.2]], k);
        for (i, w) in [2.5, 2.05, 1.3].into_iter().enumerate() {
            bar(c, line[i], line[i + 1], w, w, 0.3, &hot(13.2, 20.4, 51 + i as u32));
        }
        // Púas de la mejilla, echadas hacia atrás.
        bar(c, flip([3.0, 11.9, -4.2], k), flip([4.9, 12.9, -2.2], k), 1.3, 1.3, 0.1, &hide(54, 0.12));
        bar(c, flip([4.7, 12.8, -2.4], k), flip([5.6, 13.9, -1.2], k), 0.8, 0.8, 0.1, &hot(11.6, 14.2, 55));
        bar(c, flip([3.0, 9.6, -4.4], k), flip([4.6, 9.4, -2.6], k), 1.0, 1.0, 0.1, &hide(56, 0.1));
        c.block([1.0 * k, 10.7, -11.32], [0.6, 0.5, 0.1], &dot(lit(0xFF4A3A)));
        c.block([1.75 * k, 8.1, -10.75], [0.55, 1.2, 0.55], &claw);
        teeth(c, [1.9 * k, 8.6, -8.2], [1.9 * k, 8.6, -10.2], 2, 0.7, 0.42, -1.0, &claw);
        tilted(c, [2.15 * k, 13.05, -8.7], [3.0, 0.95, 1.5], [0.0, 0.0, -20.0 * k], &hide(57, 0.2));
    }
    // Ojos blancos ribeteados de rojo, con la pupila pegada a la nariz.
    let eye = twin(0.8, 2.5, &["...rr", ".rwww", "wkwww", "wkwwr", ".rrr."], [('w', lit(0xFFFFFF)), ('r', lit(0xFF3A2C)), ('k', rgb(0x140405)), ('.', BASALT.at(0.1))], hide(59, 0.0));
    stare(&mut m, "", [2.05, 11.55, -8.85], [2.5, 2.0, 0.35], [0.0, 0.0, -9.0], &eye, &hide(61, 0.0));
    let c = of(&mut m, "petBoca");
    c.block([0.0, 8.05, -8.5], [3.6, 1.0, 4.6], &hide(63, 0.06));
    c.block([0.0, 8.6, -8.5], [2.7, 0.14, 4.0], &brush(|s| CORAL.glow(0.3 + (s.uv()[1] * 6.0).sin() * 0.2)));
    for k in [1.0, -1.0] {
        c.block([1.3 * k, 8.8, -10.4], [0.42, 0.7, 0.42], &claw);
    }
    breath(&mut m, "", [0.0, 8.7, -11.2], FIRE);

    // Alas a tres paños, de rojo oscuro con el filo negro.
    let f = fan(&[[0.0, 0.0], [3.4, 2.4], [6.0, 6.2]], &[&[[10.0, 7.4], [13.6, 4.8], [15.8, 0.2]], &[[9.0, 4.0], [11.3, -0.6], [11.8, -5.4]], &[[6.9, 2.0], [7.1, -2.8], [6.2, -7.4]]], [0.5, -5.0], 0.24);
    for k in [1.0, -1.0] {
        let mut ribs = f.ribs([1.5, 1.15], [0.95, 0.5], &hide(71, 0.05));
        ribs.push(Rib { line: vec![[6.0, 6.0], [5.7, 8.6]], thick: [0.9, 0.5], z: 0.0, paint: hot(5.4, 9.8, 73) });
        sail(&mut m, k, "petCuerpo", [1.6 * k, 9.0, -1.6], true, &[4.2, 7.2, 10.4, 13.2], f.frame(), &ribs, panes(&f, EMBERS, 0x0D0606, 0.75, 73));
    }
    m
}
/// La llama de la punta de la cola, y las ascuas que va soltando: al dar vueltas
/// deja una estela.
fn tail_fire(m: &mut Model) {
    let end = link(&INFERNO, 8.0);
    let (y, z) = (end[1], end[2]);
    let glow = |t: f32| dot(CORAL.glow(t));
    m.bone("petFuegoCola", "petCola7", end).rotates("", "", "math.sin(query.life_time * 310) * 16").glows();
    of(m, "petFuegoCola").motion.scale = ["0.95 + math.sin(query.life_time * 760) * 0.1".into(), "0.95 + math.cos(query.life_time * 690) * 0.1".into(), format!("1 + math.sin(query.life_time * 530) * 0.16 + {} * 0.5", q(STAR))];
    let b = of(m, "petFuegoCola");
    b.block([0.0, y, z + 0.5], [1.9, 1.9, 1.8], &glow(0.9));
    b.block([0.0, y, z + 1.9], [1.5, 1.5, 1.8], &glow(0.72));
    b.block([0.0, y, z + 3.3], [1.0, 1.0, 1.6], &glow(0.5));
    b.block([0.0, y, z + 4.5], [0.55, 0.55, 1.2], &glow(0.34));
    for (i, a) in [20.0, 110.0, 200.0, 290.0f32].into_iter().enumerate() {
        let (s, c) = a.to_radians().sin_cos();
        let long = [2.7, 2.1, 2.5, 1.9][i];
        bar(b, [s * 0.7, y + c * 0.7, z + 0.2], [s * 1.5, y + c * 1.5, z + long], 0.95, 0.95, 0.0, &glow(0.5));
        bar(b, [s * 1.4, y + c * 1.4, z + long - 0.2], [s * 1.7, y + c * 1.7, z + long + 1.0], 0.5, 0.5, 0.0, &glow(0.3));
    }
    for n in 0..6 {
        let age = format!("math.mod(query.life_time * 1.3 + {:.2}, 1)", n as f32 / 6.0);
        let name = format!("petFuegoAscua{n}");
        let far = format!("({age} * (4 + {} * 13))", q(STAR));
        m.bone(&name, "petCola7", [0.0, y, z + 2.0])
            .moves(format!("math.sin(query.life_time * 240 + {}) * 0.9", n * 80), format!("math.cos(query.life_time * 200 + {}) * 0.9", n * 110), far)
            .rotates(format!("query.life_time * {}", 300 + n * 40), "", format!("query.life_time * {}", 260 - n * 30))
            .scales(format!("(1 - {age}) * (0.55 + {} * 0.75)", q(STAR)))
            .glows()
            .block([0.0, y, z + 2.0], [1.3; 3], &glow([0.95, 0.6, 0.4][n % 3]));
    }
}

// --- el murciélago de huesos ---

const BONEBAT: Beast = Beast {
    core: [0.0, 7.0],
    waist: [-1.6, 7.0],
    front: [2.0, 5.8],
    hind: [-3.4, 6.2],
    wide: [1.6, 1.1],
    back: [2.4, 2.4],
    ankle: 0.7,
    belly: 1.8,
    neck: [[3.0, 7.6], [3.8, 7.9], [4.6, 8.2], [5.3, 8.5]],
    jaw: [6.8, 8.2],
    tail: [-4.0, 7.2],
    link: 1.5,
    rise: [-4.0, 4.0, 18.0],
    wag: 1.5,
    size: 1.08,
    tilt: 60.0,
    ..PLAIN
};

fn bone_bat() -> Model {
    let mut m = skeleton(&BONEBAT);
    let bone = |seed: u32| bony(OLD_BONE, seed);
    let dark = dot(rgb(0x0B0907));
    // Espinazo y costillas: por dentro se ve el hueco, con un ascua.
    let c = of(&mut m, "petCuerpo");
    for i in 0..5 {
        c.block([0.0, 8.8, -3.6 + i as f32 * 1.35], [1.2, 1.3, 1.0], &bone(11 + i));
        spike(c, [0.0, 9.6, -3.4 + i as f32 * 1.35], 0.8, 0.4, &bone(17));
    }
    for i in 0..4 {
        let (z, w) = (-3.4 + i as f32 * 1.4, [2.3, 2.6, 2.4, 1.9][i]);
        for k in [1.0, -1.0] {
            bar(c, [0.4 * k, 8.7, z], [w * k, 7.9, z], 0.62, 0.62, 0.15, &bone(21 + i as u32));
            bar(c, [w * k, 8.0, z], [w * 0.92 * k, 5.7, z - 0.3], 0.62, 0.62, 0.15, &bone(25 + i as u32));
            bar(c, [w * 0.92 * k, 5.8, z - 0.3], [0.35 * k, 4.9, z - 0.6], 0.56, 0.56, 0.1, &bone(29 + i as u32));
        }
    }
    c.block([0.0, 4.9, -2.2], [0.8, 0.6, 4.4], &bone(33));
    m.bone("petAscua", "petCuerpo", [0.0, 7.0, -1.6]).scales("1 + math.sin(query.life_time * 260) * 0.16").glows();
    of(&mut m, "petAscua").block([0.0, 7.0, -1.6], [1.9, 1.9, 2.4], &brush(|s| if s.edge() { lit(0x8E0F12) } else { lit(0xFF3B2A) }));
    let c = of(&mut m, "petLomo");
    c.block([0.0, 8.0, 2.6], [1.1, 1.2, 2.6], &bone(35));
    c.block([0.0, 7.2, 3.9], [3.2, 1.6, 1.3], &bone(37));
    tail_blocks(&mut m, &BONEBAT, [1.1, 1.0, 0.95, 0.9, 0.85, 0.8, 0.7, 0.6], 1.0, |i| bone(41 + i as u32));
    let leg = Limb { thigh: [0.8, 0.8], shin: [0.66, 0.66], paw: [1.2, 0.5, 1.2], claws: 3, nail: [0.3, 0.8, 1.0] };
    limbs(&mut m, &BONEBAT, [leg, leg], &bone(51), &bone(53), &bone(55));
    // El fémur del que se cuelga: sale cuando le hace falta.
    let foot = joint(&m, "petPieTI");
    let at = [0.0, foot[1] - 0.95, foot[2] - 0.5];
    m.bone("petVarilla", "petPieTI", at).scales(q(STAR));
    let c = of(&mut m, "petVarilla");
    c.block(at, [8.4, 1.0, 1.0], &bone(151));
    for k in [1.0, -1.0] {
        c.block([4.5 * k, at[1] + 0.55, at[2]], [1.5, 1.3, 1.6], &bone(153));
        c.block([4.5 * k, at[1] - 0.6, at[2]], [1.4, 1.2, 1.5], &bone(155));
    }
    for i in 0..3 {
        let p = mid(BONEBAT.neck[i]);
        of(&mut m, &format!("petCuello{i}")).block([0.0, p[1] + 0.2, p[2] - 0.3], [1.2, 1.3, 1.0], &bone(57 + i as u32));
    }
    // Calavera grande, de orejas largas y ojos enormes.
    let c = of(&mut m, "petCabeza");
    c.block([0.0, 11.0, -6.6], [7.0, 5.6, 5.6], &bone(61));
    c.block([0.0, 13.9, -6.4], [5.2, 0.7, 4.2], &bone(63));
    c.block([0.0, 9.3, -9.8], [3.4, 2.3, 1.6], &bone(65));
    c.block([0.0, 9.6, -10.65], [1.2, 0.9, 0.2], &dark);
    pair(c, [3.3, 9.0, -7.2], [0.9, 1.4, 3.4], [0.0; 3], &bone(67));
    pair(c, [2.0, 12.85, -9.3], [3.2, 0.9, 1.1], [0.0, 0.0, -17.0], &bone(68));
    for k in [1.0, -1.0] {
        c.block([1.95 * k, 11.3, -9.3], [2.6, 2.7, 0.5], &dark);
        c.block([1.05 * k, 7.6, -10.0], [0.62, 1.7, 0.6], &bony(PEARL, 69));
        c.block([0.35 * k, 7.95, -10.2], [0.4, 0.8, 0.4], &bony(PEARL, 71));
    }
    for k in [1.0, -1.0] {
        let name = ear(&mut m, "", k, [2.6 * k, 13.6, -6.0]);
        let e = of(&mut m, &name);
        // Solo el armazón de la oreja.
        chain(e, &flips(&[[1.8, 13.7, -6.0], [2.2, 16.6, -5.8], [3.9, 19.6, -5.2]], k), [0.9, 0.6], [0.8, 0.5], &bone(73));
        chain(e, &flips(&[[3.6, 13.4, -6.0], [4.4, 16.4, -5.6], [3.9, 19.5, -5.2]], k), [0.8, 0.5], [0.7, 0.5], &bone(75));
        bar(e, flip([2.2, 15.4, -5.9], k), flip([4.1, 15.2, -5.8], k), 0.5, 0.4, 0.0, &bone(77));
    }
    let eye = brush(|s| {
        let [u, v] = s.uv();
        let far = ((u - 0.5) * 2.0).hypot((v - 0.5) * 2.0);
        if far < 0.42 { lit(0xFFC9A0) } else if far < 1.0 { lit(0xF01A1A) } else { lit(0x7C0A10) }
    });
    stare(&mut m, "", [1.95, 11.3, -9.6], [1.7, 1.7, 0.3], [0.0; 3], &eye, &dark);
    let c = of(&mut m, "petBoca");
    c.block([0.0, 8.0, -8.2], [3.0, 0.7, 3.8], &bone(79));
    teeth(c, [-1.2, 8.3, -9.9], [1.2, 8.3, -9.9], 5, 0.7, 0.34, 1.0, &bony(PEARL, 81));

    // Alas de puro hueso, con cuatro jirones de piel que aún cuelgan.
    let f = fan(&[[0.0, 0.0], [4.6, 3.4], [7.2, 6.8]], &[&[[12.0, 7.0], [16.0, 3.6], [18.0, -1.8]], &[[10.6, 3.6], [13.0, -1.6], [13.0, -7.2]], &[[8.2, 1.8], [8.2, -3.6], [6.8, -8.6]], &[[5.8, 1.4], [4.2, -3.0], [2.6, -6.4]]], [0.4, -5.2], 0.3);
    let shreds = Ramp([0x14100E, 0x211A17, 0x322824, 0x473A34, 0x64544B, 0x9A8676]);
    for k in [1.0, -1.0] {
        let mut ribs = f.ribs([1.2, 0.9], [0.86, 0.4], &bone(91));
        for p in [[4.6, 3.4], [7.2, 6.8], [12.0, 7.0], [10.6, 3.6], [8.2, 1.8]] {
            // Nudillos.
            ribs.push(Rib { line: vec![[p[0] - 0.55, p[1]], [p[0] + 0.55, p[1]]], thick: [1.3, 1.3], z: 0.0, paint: bone(93) });
        }
        ribs.push(Rib { line: vec![[7.2, 6.6], [6.4, 9.4]], thick: [0.8, 0.4], z: 0.0, paint: bony(PEARL, 95) });
        let (web, f) = (webbing(&f, shreds, 0.35, 97), f.clone());
        sail(&mut m, k, "petCuerpo", [1.0 * k, 9.4, -2.6], true, &[4.8, 8.0, 11.6, 14.8], f.clone().frame(), &ribs, move |p, s| {
            // La piel cuelga de la muñeca en tiras, unas más largas que otras.
            let Some([rim, bone, along]) = f.read(p) else { return CLEAR };
            let up = (p[0] - 7.2).hypot(p[1] - 6.8);
            let left = 0.05 + chance((along * 9.0) as i32, 4, 99) * 0.42 - (0.7 - bone).max(0.0) * 0.4;
            if rim / (rim + up) > left { web(p, s) } else { CLEAR }
        });
    }
    m
}

// --- la lista ---

const PROUD: &[(Act, f32)] = &[(Act::Roar, 1.2), (Act::Fire, 1.4), (Act::Circle, 1.2), (Act::Loop, 0.9), (Act::Flutter, 0.9), (Act::Stretch, 0.8), (Act::Shake, 0.6)];
const NIGHT: &[(Act, f32)] = &[(Act::Roar, 1.2), (Act::Loop, 1.1), (Act::Flutter, 1.3), (Act::Circle, 1.2), (Act::Stretch, 0.9), (Act::Shake, 0.8)];
pub static ALL: [Pet; 3] = [
    pet("pet-eclipsewyvern", "Guiverno del Olvido", shines(beats(temper(Nature::Flyer, PROUD, 1.75, 1.35, 0.95), 0.62), Star::Curl, 32.0), Rig::Wyvern(OBLIVION), oblivion),
    pet("pet-infernowyvern", "Guiverno Infernal", shines(beats(temper(Nature::Flyer, PROUD, 1.52, 1.2, 0.85), 1.5), Star::Orbit, 19.0), Rig::Wyvern(INFERNO), inferno),
    pet("pet-bonebat", "Murciélago de Huesos", shines(beats(temper(Nature::Flyer, NIGHT, 1.65, 1.3, 0.85), 1.5), Star::Hang, 24.0), Rig::Wyvern(BONEBAT), bone_bat),
];
