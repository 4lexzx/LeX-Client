//! Los dos dragones largos: el negro, corto y gordo, que ondula a tu lado y dibuja
//! con fuego un ojo sobre tu cabeza; y el de hielo, finísimo, que no para de
//! rodearte y sube en espiral dejando escarcha.

use super::brain::{Act, Nature, Star};
use super::kit::*;
use super::rig::*;
use super::{Pet, pet, shines, temper};
use crate::craft::Plane;
use crate::model::{Bone, Model, Paint, V3};
use crate::paint::{CLEAR, ICE, Ramp, brush, chance, lit, rgb};

/// Catorce trozos, uno colgado del otro, y la cabeza. Delante de todo va
/// `petTuyo`, que no se mueve de tus pies: ahí va lo que se queda contigo.
fn long_body(b: &Snake) -> Model {
    let mut m = Model::new();
    m.bone("petTuyo", "", [0.0; 3]);
    root(&mut m, b.size);
    of(&mut m, "lexPet").parent = "petTuyo".into();
    for i in 0..PIECES {
        let up = if i == 0 { "lexPet".to_string() } else { format!("petTrozo{}", i - 1) };
        m.bone(&format!("petTrozo{i}"), &up, [0.0, b.axis, i as f32 * b.piece]).rotates(q(piece(i)), q(piece(i) + 1), "");
    }
    m.bone("petCabeza", "lexPet", [0.0, b.axis, 0.0]).rotates(q(HEAD_P), q(HEAD_W), q(HEAD_R));
    m
}
/// Los bigotes: largos, de cinco trozos a cada lado.
fn whiskers(m: &mut Model, b: &Snake, wide: [f32; 2], skin: impl Fn(usize) -> Paint) {
    let [x, up, ahead, long] = b.whisker;
    for (n, (side, k)) in [("I", 1.0), ("D", -1.0)].into_iter().enumerate() {
        for j in 0..WHISKERS {
            let parent = if j == 0 { "petCabeza".to_string() } else { format!("petBigote{side}{}", j - 1) };
            let (v, z) = (WHISKER + n * WHISKERS * 2 + j * 2, -ahead + long * j as f32);
            let w = wide[0] + (wide[1] - wide[0]) * j as f32 / (WHISKERS - 1) as f32;
            m.bone(&format!("petBigote{side}{j}"), &parent, [x * k, up, z]).rotates(q(v), q(v + 1), "").block([x * k, up, z + long / 2.0], [w, w, long + 0.25], &skin(j));
        }
    }
}
/// Cuatro patas cortas de tres trozos, que nadan con el cuerpo y se pegan a él al
/// correr. `at` son los trozos de los que salen.
fn paddles(m: &mut Model, b: &Snake, at: [usize; 2], girth: impl Fn(usize) -> f32, by: f32, [skin, plate, claw]: [&Paint; 3]) {
    for (n, at) in at.into_iter().enumerate() {
        let (w, z) = (girth(at), (at as f32 + 0.5) * b.piece);
        for (side, k) in [("I", 1.0), ("D", -1.0)] {
            let tag = format!("{}{side}", ["A", "T"][n]);
            let phase = n as f32 * 120.0 + if k > 0.0 { 0.0 } else { 90.0 };
            let wave = |late: f32| format!("math.sin(query.life_time * 190 + {:.0}) * (13 - {} * 7)", phase - late, q(OPEN));
            let hip = [w * 0.42 * k, b.axis - w * 0.16, z];
            m.bone(&format!("petMuslo{tag}"), &format!("petTrozo{at}"), hip).turn([0.0, 0.0, 26.0 * k]).rotates(format!("{} * 46 - 6 + {}", q(OPEN), wave(0.0)), "", "");
            let c = of(m, &format!("petMuslo{tag}"));
            c.block([hip[0], hip[1] - 1.1 * by, hip[2]], [2.2 * by, 3.4 * by, 2.7 * by], skin);
            c.block([hip[0] + 1.0 * by * k, hip[1] - 0.7 * by, hip[2] + 0.2], [0.5, 2.4 * by, 2.1 * by], plate);
            let knee = [hip[0], hip[1] - 2.5 * by, hip[2]];
            m.bone(&format!("petPata{tag}"), &format!("petMuslo{tag}"), knee).rotates(format!("-38 + {} * 22 + {}", q(OPEN), wave(55.0)), "", "");
            of(m, &format!("petPata{tag}")).block([knee[0], knee[1] - 1.0 * by, knee[2]], [1.7 * by, 2.6 * by, 1.8 * by], skin);
            let foot = [knee[0], knee[1] - 2.3 * by, knee[2]];
            m.bone(&format!("petPie{tag}"), &format!("petPata{tag}"), foot).rotates(format!("34 + {}", wave(110.0)), "", "");
            let c = of(m, &format!("petPie{tag}"));
            c.block([foot[0], foot[1] - 0.35 * by, foot[2] - 0.4 * by], [2.4 * by, 1.0 * by, 2.4 * by], plate);
            for x in [-0.8, 0.0, 0.8] {
                tilted(c, [foot[0] + x * by, foot[1] - 0.75 * by, foot[2] - 1.9 * by], [0.5, 0.55, 1.5 * by], [16.0, -x * 12.0, 0.0], claw);
            }
        }
    }
}
/// Una melena: placas que salen en corona de `at` y se van hacia atrás, unas más
/// largas que otras. `spread` son los grados a cada lado de la de arriba.
fn mane(c: &mut Bone, at: V3, each: i32, spread: f32, r: [f32; 2], back: f32, wide: f32, seed: u32, [base, tips]: [Ramp; 2]) {
    for i in -each..=each {
        let a = (i as f32 / each as f32 * spread).to_radians();
        let long = 0.74 + 0.42 * chance(i, 1, seed);
        let on = |t: f32| {
            let far = r[0] + (r[1] - r[0]) * t * long;
            [at[0] + a.sin() * far, at[1] + a.cos() * far, at[2] + back * t * long]
        };
        let (n, light) = ((i + each) as u32, if i % 2 == 0 { 0.06 } else { -0.05 });
        bar(c, on(0.0), on(0.66), wide, 0.55, 0.1, &slab_by(base, seed + n, 0.5, light));
        bar(c, on(0.58), on(1.0), wide * 0.58, 0.45, 0.1, &slab_by(tips, seed + n + 40, 0.4, light + 0.1));
    }
}

// --- el dragón negro ---

const SHADOW: Snake = Snake { piece: 1.75, axis: 6.0, size: 0.54, whisker: [1.5, 6.3, 6.9, 2.3], wave: [0.45, 3.3] };
const GIRTH: [f32; PIECES] = [4.2, 4.7, 4.9, 5.0, 4.9, 4.8, 4.6, 4.3, 4.0, 3.6, 3.1, 2.6, 2.1, 1.7];
const SPINES: [f32; PIECES] = [0.0, 0.0, 2.8, 2.9, 2.8, 2.6, 2.4, 2.2, 2.0, 1.8, 1.6, 1.3, 1.1, 0.0];
const INK: Ramp = Ramp([0x09090D, 0x111116, 0x1A1A21, 0x26262F, 0x383844, 0x5C5C6C]);
const IRON: Ramp = Ramp([0x25252D, 0x383842, 0x4F4F5B, 0x6A6A78, 0x8D8D9C, 0xC8C8D4]);
const ASH: Ramp = Ramp([0x46464F, 0x5F5F6A, 0x7B7B87, 0x9A9AA6, 0xBCBCC7, 0xEAEAF0]);
const FANG: Ramp = Ramp([0x8F8C86, 0xB4B1AA, 0xD2CFC8, 0xE8E6E0, 0xF6F5F1, 0xFFFFFF]);
const SPARK: Ramp = Ramp([0x8A2E04, 0xD0560A, 0xFF8A1A, 0xFFC03A, 0xFFE88A, 0xFFFFF0]);

fn black_dragon() -> Model {
    let (p, y) = (SHADOW.piece, SHADOW.axis);
    let mut m = long_body(&SHADOW);
    let claw = slab_by(FANG, 7, 0.3, 0.1);
    for i in 0..PIECES {
        let (w, mid, n) = (GIRTH[i], (i as f32 + 0.5) * p, i as u32);
        let light = if i % 2 == 0 { 0.02 } else { -0.05 };
        let c = of(&mut m, &format!("petTrozo{i}"));
        c.block([0.0, y, mid], [w, w * 0.9, p + 0.8], &slab_by(INK, 11 + n, 0.5, light));
        // Tejas grises en el lomo y placas en los costados: cada una monta en la
        // siguiente.
        tilted(c, [0.0, y + w * 0.45, mid + 0.15], [w * 0.7, 0.6, p * 1.3], [13.0, 0.0, 0.0], &slab_by(IRON, 31 + n, 0.55, light - 0.04));
        pair(c, [w * 0.49, y + w * 0.12, mid + 0.15], [0.55, w * 0.46, p * 1.2], [0.0, 11.0, -8.0], &slab_by(INK, 51 + n, 0.6, light + 0.2));
        c.block([0.0, y - w * 0.43, mid], [w * 0.6, 0.5, p + 0.3], &bands(ASH, p / 2.0, 2, 41));
        let tall = SPINES[i];
        if tall > 0.0 {
            let at = |t: f32| [0.0, y + w * 0.42 + tall * t, mid - 0.4 + tall * t * 0.7];
            bar(c, at(0.0), at(0.62), 0.85, 1.35, 0.1, &slab_by(IRON, 71 + n, 0.5, 0.02));
            bar(c, at(0.55), at(1.0), 0.6, 0.8, 0.1, &slab_by(ASH, 91 + n, 0.4, 0.12));
        }
    }
    paddles(&mut m, &SHADOW, [3, 8], |i| GIRTH[i], 0.96, [&slab_by(INK, 3, 0.5, 0.04), &slab_by(IRON, 5, 0.5, 0.0), &claw]);
    mane(of(&mut m, "petTrozo0"), [0.0, y, 0.7], 5, 142.0, [1.7, 5.2], 3.6, 2.0, 101, [INK, IRON]);
    mane(of(&mut m, "petTrozo1"), [0.0, y, 2.5], 4, 128.0, [1.8, 4.7], 3.2, 1.9, 131, [INK, IRON]);

    // --- cabeza: ancha, de morro gris, con cejas que tapan medio ojo ---
    let (skin, plate, muzzle) = (slab_by(INK, 15, 0.5, 0.06), slab_by(IRON, 17, 0.6, 0.02), slab_by(IRON, 19, 0.45, 0.16));
    let c = of(&mut m, "petCabeza");
    mane(c, [0.0, y + 0.4, -1.0], 4, 118.0, [2.0, 4.7], 3.0, 1.9, 161, [IRON, ASH]);
    c.block([0.0, y + 0.6, -2.0], [4.9, 4.2, 4.4], &skin);
    tilted(c, [0.0, y + 2.95, -2.3], [3.0, 0.7, 4.2], [9.0, 0.0, 0.0], &plate);
    pair(c, [2.5, y - 0.3, -1.7], [0.7, 2.6, 3.2], [0.0, 12.0, -6.0], &plate);
    // El morro.
    c.block([0.0, y + 0.15, -5.4], [3.5, 2.2, 3.8], &muzzle);
    tilted(c, [0.0, y + 1.45, -5.2], [1.7, 0.7, 3.8], [7.0, 0.0, 0.0], &plate);
    c.block([0.0, y + 0.35, -7.5], [3.7, 1.9, 1.0], &slab_by(IRON, 21, 0.4, 0.26));
    for k in [1.0, -1.0] {
        c.block([1.05 * k, y + 1.45, -7.35], [1.1, 0.6, 1.1], &slab_by(IRON, 23, 0.4, 0.2));
        c.block([1.05 * k, y + 0.85, -8.02], [0.6, 0.5, 0.1], &dot(rgb(0x08080B)));
        teeth(c, [1.62 * k, y - 0.9, -4.0], [1.62 * k, y - 0.9, -7.2], 4, 0.9, 0.5, -1.0, &claw);
        c.block([1.35 * k, y - 1.35, -7.45], [0.6, 1.7, 0.6], &claw);
    }
    // Ojos blancos, sesgados, con la pupila hacia delante.
    let (at, size) = ([2.05, y + 1.62, -3.75], [1.5, 1.3, 1.7]);
    stare(&mut m, "", at, size, [0.0, 0.0, -9.0], &glare(at, size, [0xFFFFFF, 0xC9CCDA, 0x08080C]), &skin);
    let c = of(&mut m, "petCabeza");
    pair(c, [1.85, y + 2.62, -3.9], [2.7, 0.85, 2.5], [15.0, -6.0, -21.0], &slab_by(INK, 25, 0.6, 0.26));
    // Astas: una rama larga hacia atrás y otra corta que sale de ella.
    for k in [1.0, -1.0] {
        chain(c, &flips(&[[1.35, y + 2.9, -1.4], [2.1, y + 4.7, 0.4], [2.7, y + 5.6, 2.6], [2.5, y + 7.1, 4.4]], k), [1.05, 0.55], [1.05, 0.55], &horn(IRON, y + 2.6, y + 7.4, 1));
        chain(c, &flips(&[[2.1, y + 4.7, 0.4], [3.3, y + 6.0, 0.2], [3.5, y + 7.2, 1.1]], k), [0.75, 0.42], [0.75, 0.42], &horn(ASH, y + 4.0, y + 7.6, 1));
    }
    m.bone("petBoca", "petCabeza", [0.0, y - 0.8, -2.2]).rotates(q(JAW), "", "");
    let c = of(&mut m, "petBoca");
    c.block([0.0, y - 1.45, -4.9], [3.1, 1.0, 5.2], &skin);
    c.block([0.0, y - 0.92, -4.9], [2.3, 0.16, 4.4], &brush(|s| lit(if s.y % 3 == 0 { 0xFFB23A } else { 0xE8500E })));
    for (x, z, long) in [(0.0, -7.0, 3.0), (0.9, -6.2, 2.3), (-0.9, -6.2, 2.3), (0.0, -5.0, 1.8)] {
        bar(c, [x, y - 1.8, z], [x * 1.1, y - 1.8 - long * 0.6, z + 0.6], 0.85, 0.7, 0.1, &slab_by(IRON, 27, 0.4, 0.0));
        bar(c, [x * 1.1, y - 1.8 - long * 0.55, z + 0.6], [x * 1.2, y - 1.8 - long, z + 1.4], 0.5, 0.45, 0.0, &slab_by(ASH, 29, 0.3, 0.1));
    }
    for k in [1.0, -1.0] {
        teeth(c, [1.3 * k, y - 1.0, -4.2], [1.3 * k, y - 1.0, -7.0], 4, 0.8, 0.44, 1.0, &claw);
    }
    breath(&mut m, "", [0.0, y - 0.6, -7.6], SPARK);
    whiskers(&mut m, &SHADOW, [0.62, 0.36], |j| slab_by(if j < 3 { IRON } else { ASH }, 33 + j as u32, 0.3, 0.1));

    // La cola: un abanico de hojas.
    let end = PIECES as f32 * p;
    let c = of(&mut m, &format!("petTrozo{}", PIECES - 1));
    for (n, (turn, tip, long)) in [(0.0, 0.0, 6.4), (27.0, 6.0, 5.8), (-27.0, 6.0, 5.8), (54.0, 0.0, 4.6), (-54.0, 0.0, 4.6), (0.0, 34.0, 4.8), (0.0, -34.0, 4.2)].into_iter().enumerate() {
        let n = n as u32;
        leaf(c, [0.0, y, end - 1.0], [tip, turn], long, 2.1, 0.6, [&slab_by(INK, 141 + n, 0.5, if n % 2 == 0 { 0.1 } else { 0.2 }), &slab_by(IRON, 151 + n, 0.5, 0.12)]);
    }
    // Chispas que se le escapan del lomo.
    for (n, at) in [1usize, 4, 7, 10, 13, 6].into_iter().enumerate() {
        let (k, from) = (if n % 2 == 0 { 1.0 } else { -1.0 }, [1.4, y + 1.6, (at as f32 + 0.5) * p]);
        let age = format!("math.mod(query.life_time * 0.8 + {:.2}, 1)", n as f32 * 0.37);
        let b = m.bone(&format!("petFuegoChispa{n}"), &format!("petTrozo{at}"), flip(from, k));
        b.moves(format!("math.sin(query.life_time * 260 + {}) * 0.9", n * 70), format!("{age} * 6"), format!("{age} * 2.4")).scales(format!("1 - {age}")).glows();
        b.block(flip(from, k), [0.75; 3], &dot(lit([0xFFE88A, 0xFFB23A, 0xFF7A1A][n % 3])));
    }
    emblem(&mut m);
    m
}
/// El ojo de dragón, en llamas: dos ruedas de fuego y el ojo en medio, sobre tu
/// cabeza.
fn emblem(m: &mut Model) {
    let at = [0.0, 45.6, 0.0];
    // Sin emblema tampoco están las ruedas: si no, contarían al encuadrarlo.
    let there = format!("math.min({} * 1000, 1)", q(STAR));
    m.bone("petEmblema", "petTuyo", at).moves("", "math.sin(query.life_time * 90) * 0.5", "").rotates("", "math.sin(query.life_time * 50) * 20", "").scales(q(STAR)).glows();
    for (n, (name, by)) in [("petRueda", 0.25), ("petRuedaB", -0.25)].into_iter().enumerate() {
        m.bone(name, "petEmblema", at).rotates("", "", qx(TURN, by)).scales(there.clone()).glows();
        let z = if n == 0 { 0.12 } else { -0.12 };
        Plane { at, side: 1.0 }.sheet(of(m, name), [-8.5, -8.5], [8.5, 8.5], z, move |p, _| {
            let (x, y) = (fat(p[0]) + 0.25, fat(p[1]) + 0.25);
            let (r, a) = (x.hypot(y), y.atan2(x).to_degrees().rem_euclid(360.0));
            // Doce lenguas, cada una de su altura, torcidas hacia donde gira.
            let turn = a / 30.0 + (r - 5.6) * 0.16 * by.signum() + n as f32 * 0.5;
            let tall = 1.0 + 1.9 * chance(turn.floor() as i32 % 12, 7, 5 + n as u32);
            let far = 5.9 + tall * (1.0 - (turn.rem_euclid(1.0) * 2.0 - 1.0).abs()).max(0.0);
            if r < 5.1 || r > far { CLEAR } else { SPARK.glow(1.05 - (r - 5.1) / (far - 4.6) * 0.8) }
        });
    }
    m.bone("petOjoFuego", "petEmblema", at).motion.scale = [there, "1 - math.clamp(math.sin(query.life_time * 130) * 12 - 11, 0, 0.9)".into(), "1".into()];
    of(m, "petOjoFuego").glow = true;
    Plane { at, side: 1.0 }.sheet(of(m, "petOjoFuego"), [-5.0, -3.5], [5.0, 3.5], 0.0, |p, _| {
        let (x, y) = (fat(p[0]) + 0.25, fat(p[1]) + 0.25);
        let lid = 3.0 * (1.0 - (x / 4.9).powi(2)).max(0.0).powf(0.8);
        let (iris, slit) = (x.hypot(y * 0.85), 0.7 * (1.0 - (y / 3.0).powi(2)));
        if y.abs() > lid { CLEAR } else if x.abs() < slit { rgb(0x1A0502) } else if y.abs() > lid - 0.55 { lit(0xFF8A1A) } else if iris < 2.1 { SPARK.glow(0.42 + iris * 0.1) } else { lit(0xFFFBE8) }
    });
}

// --- el dragón de hielo ---

const FROST: Snake = Snake { piece: 2.15, axis: 6.0, size: 0.52, whisker: [1.35, 6.3, 9.6, 3.3], wave: [0.85, 2.1] };
const SLIM: [f32; PIECES] = [3.1, 3.5, 3.8, 3.9, 3.9, 3.8, 3.7, 3.5, 3.3, 3.0, 2.7, 2.3, 1.9, 1.5];
const CREST: [f32; PIECES] = [2.6, 3.4, 3.9, 4.1, 4.1, 3.9, 3.7, 3.4, 3.1, 2.8, 2.4, 2.0, 1.6, 0.0];
const DEEP: Ramp = Ramp([0x15234C, 0x1E3570, 0x2C55A6, 0x3C73CB, 0x5B9AEA, 0xA3D0FC]);
const CYAN: Ramp = Ramp([0x17648F, 0x268AB8, 0x3FB3DA, 0x6CD6EF, 0xB0F0FB, 0xF6FEFF]);
const SNOW: Ramp = Ramp([0x8FB4CE, 0xB0CFE2, 0xCDE3F0, 0xE3F1F9, 0xF5FBFE, 0xFFFFFF]);

fn ice_dragon() -> Model {
    let (p, y) = (FROST.piece, FROST.axis);
    let mut m = long_body(&FROST);
    for i in 0..PIECES {
        let (w, mid, n) = (SLIM[i], (i as f32 + 0.5) * p, i as u32);
        let light = if i % 2 == 0 { 0.05 } else { -0.04 };
        let c = of(&mut m, &format!("petTrozo{i}"));
        c.block([0.0, y, mid], [w, w * 0.94, p + 0.8], &slab_by(DEEP, 11 + n, 0.4, light));
        c.block([0.0, y + w * 0.1, mid - p * 0.3], [w + 0.34, w * 0.8, 0.8], &slab_by(DEEP, 31 + n, 0.5, light + 0.16));
        c.block([0.0, y - w * 0.44, mid], [w * 0.62, 0.5, p + 0.4], &bands(SNOW, p / 2.0, 2, 41));
        // Una sola fila de púas, como una vela rota: base cian y punta blanca.
        let tall = CREST[i];
        if tall > 0.0 {
            let at = |t: f32| [0.0, y + w * 0.4 + tall * t, mid - 0.7 + tall * t * 0.62];
            bar(c, at(0.0), at(0.55), 0.7, p * 0.95, 0.1, &slab_by(CYAN, 51 + n, 0.5, -0.1));
            bar(c, at(0.45), at(0.84), 0.6, p * 0.58, 0.1, &slab_by(CYAN, 71 + n, 0.5, 0.12));
            bar(c, at(0.78), at(1.0), 0.5, p * 0.32, 0.12, &slab_by(SNOW, 91 + n, 0.3, 0.2));
        }
        // Aletitas en los flancos, una sí y otra no.
        if i % 3 == 1 && i < 11 {
            for k in [1.0, -1.0] {
                leaf(c, [w * 0.45 * k, y - w * 0.12, mid - 0.4], [-6.0, 42.0 * k], 3.0, 1.5, 0.45, [&slab_by(CYAN, 111 + n, 0.5, -0.05), &slab_by(SNOW, 121 + n, 0.3, 0.1)]);
            }
        }
    }
    let claw = slab_by(CYAN, 7, 0.3, 0.42);
    paddles(&mut m, &FROST, [2, 8], |i| SLIM[i], 0.86, [&slab_by(DEEP, 3, 0.4, 0.05), &slab_by(DEEP, 5, 0.5, 0.22), &claw]);

    // --- cabeza: hocico de cocodrilo y dos cuernos larguísimos hacia atrás ---
    let (skin, light, fang) = (slab_by(DEEP, 15, 0.4, 0.04), slab_by(DEEP, 17, 0.5, 0.24), slab_by(SNOW, 19, 0.3, 0.2));
    let c = of(&mut m, "petCabeza");
    c.block([0.0, y + 0.5, -1.7], [4.3, 3.6, 4.2], &skin);
    tilted(c, [0.0, y + 2.4, -2.2], [2.7, 0.7, 4.2], [10.0, 0.0, 0.0], &light);
    c.block([0.0, y + 0.1, -6.3], [2.9, 1.8, 5.8], &skin);
    tilted(c, [0.0, y + 1.2, -6.0], [1.5, 0.6, 5.8], [5.0, 0.0, 0.0], &light);
    c.block([0.0, y + 0.35, -9.4], [3.2, 1.9, 1.5], &light);
    for k in [1.0, -1.0] {
        c.block([0.9 * k, y + 1.45, -9.3], [0.9, 0.6, 1.2], &light);
        c.block([0.9 * k, y + 0.8, -10.18], [0.6, 0.5, 0.1], &dot(rgb(0x0A1430)));
        teeth(c, [1.3 * k, y - 0.8, -4.4], [1.3 * k, y - 0.8, -9.4], 6, 0.85, 0.46, -1.0, &fang);
        // Los cuernos y, en la mejilla, tres aletas que se abren.
        chain(c, &flips(&[[1.2, y + 2.2, -1.2], [2.0, y + 3.7, 1.7], [2.5, y + 4.3, 4.8], [2.6, y + 5.3, 7.6]], k), [1.15, 0.5], [1.3, 0.5], &horn(CYAN, -1.0, 7.8, 2));
        for (n, (up, tip, long)) in [(1.6, 16.0, 4.0), (0.3, -4.0, 4.4), (-0.9, -24.0, 3.4)].into_iter().enumerate() {
            leaf(c, [1.9 * k, y + up, -1.0], [tip, 40.0 * k], long, 1.5, 0.45, [&slab_by(CYAN, 131 + n as u32, 0.5, -0.06), &slab_by(SNOW, 135 + n as u32, 0.3, 0.1)]);
        }
    }
    let (at, size) = ([1.85, y + 1.35, -3.6], [1.3, 1.2, 1.6]);
    stare(&mut m, "", at, size, [0.0, 0.0, -8.0], &glare(at, size, [0xE6FEFF, 0x5FE9FF, 0x0A2348]), &skin);
    let c = of(&mut m, "petCabeza");
    pair(c, [1.75, y + 2.2, -3.6], [2.0, 0.7, 2.6], [12.0, -6.0, -18.0], &slab_by(CYAN, 23, 0.5, -0.06));
    m.bone("petBoca", "petCabeza", [0.0, y - 0.6, -2.0]).rotates(q(JAW), "", "");
    let c = of(&mut m, "petBoca");
    c.block([0.0, y - 1.25, -5.7], [2.5, 0.9, 7.2], &skin);
    c.block([0.0, y - 1.75, -5.4], [1.8, 0.4, 6.2], &slab_by(SNOW, 25, 0.3, 0.0));
    c.block([0.0, y - 0.76, -5.6], [1.8, 0.14, 6.2], &dot(rgb(0x2B6FB8)));
    for k in [1.0, -1.0] {
        teeth(c, [1.05 * k, y - 0.8, -4.8], [1.05 * k, y - 0.8, -9.0], 5, 0.7, 0.42, 1.0, &fang);
    }
    // Perilla de carámbanos.
    for (x, z, long) in [(0.0, -8.2, 2.9), (0.75, -7.0, 2.1), (-0.75, -7.0, 2.1)] {
        chain(c, &[[x, y - 1.6, z], [x, y - 1.6 - long * 0.55, z + 0.5], [x, y - 1.6 - long, z + 1.4]], [0.75, 0.42], [0.7, 0.4], &horn(CYAN, y - 1.0, y - 1.6 - long, 1));
    }
    breath(&mut m, "", [0.0, y - 0.4, -9.6], ICE);
    whiskers(&mut m, &FROST, [0.62, 0.34], |j| slab_by(SNOW, 27 + j as u32, 0.2, 0.18));

    // La cola: dos lóbulos anchos y, entre ellos, una púa.
    let end = PIECES as f32 * p;
    let c = of(&mut m, &format!("petTrozo{}", PIECES - 1));
    for k in [1.0, -1.0] {
        for (n, (tip, turn, long, wide)) in [(5.0, 24.0, 8.2, 3.0), (-3.0, 46.0, 6.4, 2.5), (-12.0, 66.0, 4.2, 1.9)].into_iter().enumerate() {
            let n = n as u32;
            leaf(c, [0.0, y, end - 1.4], [tip, turn * k], long, wide, 0.6 - n as f32 * 0.06, [&slab_by(CYAN, 141 + n, 0.6, -0.12 + n as f32 * 0.06), &slab_by(SNOW, 145 + n, 0.3, 0.1)]);
        }
    }
    leaf(c, [0.0, y, end - 1.0], [24.0, 0.0], 5.4, 1.5, 0.5, [&slab_by(CYAN, 149, 0.5, 0.0), &fang]);

    // Los tres aros de escarcha que deja al subir: salen uno detrás de otro y se
    // rompen a la vez.
    for (n, (high, far)) in [(6.0, 9.4), (17.0, 8.6), (28.0, 7.8)].into_iter().enumerate() {
        let name = format!("petAro{n}");
        let s = q(STAR);
        let b = m.bone(&name, "petTuyo", [0.0, high, 0.0]).rotates("", qx(TURN, if n % 2 == 0 { 0.25 } else { -0.25 }), "").scales(format!("math.clamp(({s} - {:.2}) * 9, 0, 1) * math.clamp((0.96 - {s}) * 12, 0, 1)", 0.24 + n as f32 * 0.19));
        for i in 0..9 {
            let (a, tall) = (i as f32 * 40.0, [2.6, 1.5, 2.0][i % 3]);
            let on = |r: f32, up: f32| around([0.0, high + up, 0.0], a + up * 3.0, r);
            bar(b, on(far - 0.4, -tall * 0.5), on(far + 0.3, tall * 0.45), 1.0, 1.0, 0.0, &slab_by(CYAN, 161 + i as u32, 0.6, 0.1));
            bar(b, on(far + 0.25, tall * 0.35), on(far + 0.7, tall), 0.55, 0.55, 0.0, &brush(|s| lit(if s.y < 2 { 0xFFFFFF } else { 0xC4F4FF })));
        }
    }
    m
}

const COIL: &[(Act, f32)] = &[(Act::Roar, 1.0), (Act::Fire, 1.2), (Act::Circle, 1.3)];
const SWIM: &[(Act, f32)] = &[(Act::Roar, 0.9), (Act::Fire, 1.5), (Act::Circle, 1.6)];

pub static ALL: [Pet; 2] = [
    pet("pet-blackdragon", "Dragón Negro", shines(temper(Nature::Flyer, COIL, 1.12, 1.5, 0.13), Star::Emblem, 26.0), Rig::Serpent(SHADOW), black_dragon),
    pet("pet-icedragon", "Dragón de Hielo", shines(temper(Nature::Swimmer, SWIM, 1.1, 1.45, 0.0), Star::Spiral, 22.0), Rig::Serpent(FROST), ice_dragon),
];
