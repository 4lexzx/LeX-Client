//! Las que no tienen patas: la serpiente de neón y la cobra real.

use super::brain::{Act, Nature, Star, Temper};
use super::kit::*;
use super::rig::*;
use super::{Pet, moving, pet, shines, temper};
use crate::craft::{P2, Plane, curve, inside, near};
use crate::model::{Face, Model, Paint, Rgba, Spot, V3};
use crate::paint::{CLEAR, Ramp, brush, chance, lit, rgb};

const IVORY: Ramp = Ramp([0x7E6F55, 0xA9987A, 0xCFC09F, 0xE8DDC2, 0xF7F0DF, 0xFFFFFF]);

/// El cuerpo de una cobra: una junta en el suelo, cinco trozos erguidos, la
/// cabeza y ocho de cola tumbados hacia atrás. `rise` es lo que mide cada trozo
/// erguido.
fn coiled(b: &Beast, rise: f32) -> Model {
    let mut m = Model::new();
    root(&mut m, b.size);
    let y = b.core[1];
    m.bone("petCuerpo", "lexPet", [0.0, y, 0.0]).moves("", q(BODY_Y), "").rotates("", q(BODY_W), "");
    let mut up = "petCuerpo".to_string();
    for i in 0..RAISED {
        let me = format!("petAlto{i}");
        m.bone(&me, &up, [0.0, y + rise * i as f32, 0.0]).rotates(q(LEG + i * 2), "", q(LEG + i * 2 + 1));
        up = me;
    }
    let top = y + rise * RAISED as f32;
    m.bone("petCabeza", &up, [0.0, top, 0.0]).rotates(q(HEAD_P), q(HEAD_W), q(HEAD_R));
    m.bone("petBoca", "petCabeza", [0.0, top + 0.5, -1.2]).rotates(q(JAW), "", "");
    tail_bones(&mut m, b, "petCuerpo");
    m
}
/// La lengua, partida en dos: sale con `FIRE` y la punta tiembla.
fn tongue(m: &mut Model, at: V3, long: f32, ink: u32) {
    let b = m.bone("petLengua", "petBoca", at).rotates("math.sin(query.life_time * 900) * 5", "math.sin(query.life_time * 310) * 7", "");
    b.motion.scale = ["1".into(), "1".into(), q(FIRE)];
    b.glow = true;
    let p = dot(lit(ink));
    b.block([at[0], at[1], at[2] - long * 0.35], [0.5, 0.3, long * 0.7], &p);
    let end = [at[0], at[1], at[2] - long * 0.68];
    m.bone("petLenguaPunta", "petLengua", end).rotates("math.sin(query.life_time * 900 - 80) * 12 - 6", "", "").glows();
    let b = of(m, "petLenguaPunta");
    for k in [1.0, -1.0] {
        bar(b, end, [end[0] + 0.85 * k, end[1] + 0.25, end[2] - long * 0.42], 0.34, 0.3, 0.05, &p);
    }
}

// --- la serpiente de neón ---

const FANG: Ramp = Ramp([0x9C958A, 0xC4BEB2, 0xE0DBD0, 0xF2EEE6, 0xFCFAF5, 0xFFFFFF]);
const NEON: Beast = Beast { core: [0.0, 3.0], waist: [0.0, 3.0], tail: [0.0, 3.0], link: 3.7, belly: 3.0, wag: 1.0, size: 1.02, ..PLAIN };
const INDIGO: Ramp = Ramp([0x05041C, 0x090730, 0x0E0B45, 0x17135F, 0x25207F, 0x5148B8]);
const ROYAL: Ramp = Ramp([0x0D1542, 0x14235F, 0x1B3580, 0x23479E, 0x315FCB, 0x6C95F2]);
const MAUVE: Ramp = Ramp([0x4A2272, 0x6A3496, 0x8A47B8, 0xA45CD2, 0xC07DE8, 0xE6B8FF]);
const PINK: Ramp = Ramp([0x7A1160, 0xB01C90, 0xE838D2, 0xFF5BEA, 0xFF9CF4, 0xFFE0FF]);

/// Dos hilos de neón en zigzag por el lomo, cian a su izquierda y magenta a su
/// derecha; un pulso claro los recorre de la nuca a la cola.
fn circuit(x: f32, along: f32, half: f32, time: f32) -> Option<Rgba> {
    let v = (along * 2.0).floor();
    let zig = (v.rem_euclid(10.0) - 5.0).abs() / 5.0;
    if (x.abs() - half * (0.3 + 0.48 * zig)).abs() > 0.4 || chance(v as i32, (x > 0.0) as i32, 7) > 0.88 {
        return None;
    }
    let hot = (along / 27.0 - time).rem_euclid(1.0) < 0.2;
    Some(lit(match (x > 0.0, hot) {
        (true, true) => 0xD6FFFF,
        (true, false) => 0x35DFFF,
        (false, true) => 0xFFD6FF,
        (false, false) => 0xFF48EE,
    }))
}
/// Un trozo de cuerpo: barriga y flancos azules con un ribete claro por placa, la
/// raya malva y el lomo de noche con el neón. `first` es lo que hay hasta la nuca.
fn neon_skin(axis: usize, y: f32, from: f32, len: f32, first: f32, sign: f32, wide: f32, seed: u32) -> Paint {
    let (blue, dark, edge) = (slab_by(ROYAL, seed, 0.0, 0.0), slab_by(INDIGO, seed ^ 5, 0.0, 0.0), slab_by(MAUVE, seed ^ 9, 0.0, 0.14));
    let (back, front) = if axis == 1 { (Face::South, Face::North) } else { (Face::Up, Face::Down) };
    brush(move |s: &Spot| {
        let t = (s.at[axis] - from) / len;
        // Cuánto le falta para llegar al lomo.
        let deep = if axis == 1 { wide * 0.5 - s.at[2] } else { y + wide * 0.46 - s.at[1] };
        if s.face == back {
            return circuit(s.at[0], first + sign * t * len, wide * 0.5, s.time).unwrap_or_else(|| dark(s));
        }
        if s.face != front && s.face.side() | (axis == 2) {
            if deep < 0.55 {
                return dark(s);
            }
            if deep < 1.1 {
                return edge(s);
            }
        }
        // Dos placas por trozo; en los flancos el ribete cae hacia atrás.
        let slope = if s.face == front { 0.0 } else { (wide - deep) * 0.045 };
        let row = ((t + slope) * 2.0).rem_euclid(1.0);
        if row > 0.78 { ROYAL.at(0.78 + tone(s, seed, 0.0) * 0.1) } else if row < 0.12 { ROYAL.at(0.06) } else { blue(s) }
    })
}

fn neon_snake() -> Model {
    let rise = 4.6;
    let mut m = coiled(&NEON, rise);
    let y = NEON.core[1];
    let up = RAISED as f32 * rise;
    of(&mut m, "petCuerpo").block([0.0, y, 0.2], [6.2, 5.7, 5.8], &neon_skin(2, y, -2.7, 5.8, up, 1.0, 6.2, 3));
    for i in 0..RAISED {
        let (w, at) = ([6.1, 5.7, 5.2, 4.8, 4.4][i], y + rise * i as f32);
        let p = neon_skin(1, y, at, rise, up - at + y, -1.0, w * 0.94, 11 + i as u32);
        let c = of(&mut m, &format!("petAlto{i}"));
        c.block([0.0, at + rise * 0.5, 0.0], [w, rise + 0.5, w * 0.94], &p);
        // El borde de cada placa, que monta sobre la de arriba.
        let brim = slab_by(ROYAL, 31 + i as u32, 0.0, 0.34);
        c.block([0.0, at + rise * 0.9, -w * 0.08], [w + 0.34, 0.62, w * 0.86], &brim);
    }
    for i in 0..LINKS {
        let w = [6.1, 6.1, 5.8, 5.3, 4.6, 3.8, 2.9, 1.9][i];
        let at = i as f32 * NEON.link;
        let c = of(&mut m, &format!("petCola{i}"));
        c.block([0.0, y, at + NEON.link / 2.0], [w, w * 0.92, NEON.link + 0.7], &neon_skin(2, y, at, NEON.link, up + at, 1.0, w, 51 + i as u32));
    }
    // La punta, encendida.
    let end = LINKS as f32 * NEON.link;
    let c = of(&mut m, "petCola7");
    for (z, w) in [(0.7, 1.5), (1.9, 1.05), (2.9, 0.6)] {
        c.block([0.0, y, end + z], [w, w, 1.3], &brush(move |s| PINK.glow(0.45 + z * 0.16 + (s.time * std::f32::consts::TAU).sin() * 0.1)));
    }

    // Cabeza de víbora: ancha atrás, en cuña, con el hocico cuadrado.
    let top = y + rise * RAISED as f32;
    let skin = |seed: u32, light: f32| slab_by(INDIGO, seed, 0.3, 0.06 + light);
    let (lip, ivory) = (slab_by(ROYAL, 75, 0.0, 0.36), slab_by(FANG, 81, 0.2, 0.3));
    // Arriba, el rombo de neón: cian por un lado y magenta por el otro.
    let crown = |seed: u32| {
        let base = slab_by(INDIGO, seed, 0.3, 0.06);
        brush(move |s: &Spot| {
            if s.face != Face::Up {
                return base(s);
            }
            let (x, z) = (s.at[0].abs(), -s.at[2]);
            let line = if z < 1.5 { 1.2 + (z + 3.0) * 0.5 } else { 3.4 - (z - 1.5) * 0.36 };
            if (x - line).abs() < 0.42 && chance((z * 2.0) as i32, (s.at[0] > 0.0) as i32, 9) < 0.84 { lit(if s.at[0] > 0.0 { 0x35DFFF } else { 0xFF48EE }) } else { base(s) }
        })
    };
    let c = of(&mut m, "petCabeza");
    c.block([0.0, top + 2.3, -0.6], [8.0, 4.6, 5.0], &crown(71));
    pair(c, [3.7, top + 1.7, -0.5], [2.3, 3.6, 4.6], [0.0, 9.0, 0.0], &skin(72, 0.03));
    c.block([0.0, top + 2.5, -4.4], [7.0, 3.9, 3.4], &crown(73));
    c.block([0.0, top + 2.3, -7.9], [5.4, 3.1, 4.6], &skin(74, 0.04));
    tilted(c, [0.0, top + 4.1, -6.7], [4.4, 0.8, 5.6], [7.0, 0.0, 0.0], &crown(75));
    // Cejas del mismo azul, afiladas.
    pair(c, [2.95, top + 4.35, -3.9], [2.3, 0.8, 4.8], [-7.0, -6.0, -13.0], &skin(76, 0.3));
    // El labio, azul claro, de la comisura a la nariz.
    c.block([0.0, top + 0.72, -4.4], [7.3, 0.6, 3.5], &lip);
    c.block([0.0, top + 0.72, -7.95], [5.8, 0.6, 4.9], &lip);
    pair(c, [3.75, top + 0.72, -0.8], [2.4, 0.6, 4.3], [0.0, 9.0, 0.0], &lip);
    // El paladar, de rosa encendido: solo se ve al abrir la boca.
    c.block([0.0, top + 0.36, -5.6], [4.6, 0.14, 7.4], &dot(PINK.glow(0.62)));
    for k in [1.0, -1.0] {
        c.block([1.15 * k, top + 2.9, -10.25], [0.75, 0.55, 0.12], &dot(rgb(0x02010C)));
        // Dos colmillos largos y dientes pequeños detrás.
        c.block([1.9 * k, top - 0.35, -9.2], [0.95, 1.7, 0.95], &ivory);
        c.block([1.9 * k, top - 1.6, -9.05], [0.55, 1.2, 0.55], &ivory);
        c.block([0.75 * k, top + 0.1, -9.8], [0.5, 0.75, 0.4], &ivory);
        teeth(c, [2.5 * k, top + 0.3, -5.6], [2.5 * k, top + 0.3, -8.2], 3, 0.75, 0.45, -1.0, &ivory);
    }
    // Ojos grandes de lavanda: dan la vuelta a la esquina, se ven de frente y de lado.
    let eye = brush(|s: &Spot| {
        let u = s.uv()[0];
        let slit = if s.face == Face::North { false } else { (0.36..0.6).contains(&u) };
        if slit { rgb(0x05030F) } else if s.y * 5 < s.h * 2 { lit(0xFFF2FF) } else { lit(0xDDB4F2) }
    });
    stare(&mut m, "", [3.35, top + 2.75, -4.95], [1.0, 1.9, 2.5], [0.0, 0.0, 0.0], &eye, &skin(78, 0.1));
    let c = of(&mut m, "petBoca");
    c.block([0.0, top - 0.35, -4.9], [5.6, 1.3, 8.0], &skin(79, 0.0));
    c.block([0.0, top + 0.02, -4.9], [5.9, 0.5, 8.2], &lip);
    c.block([0.0, top + 0.32, -4.9], [4.4, 0.16, 7.2], &dot(PINK.glow(0.42)));
    for k in [1.0, -1.0] {
        c.block([1.95 * k, top + 0.75, -8.3], [0.55, 1.1, 0.55], &ivory);
    }
    tongue(&mut m, [0.0, top + 0.6, -7.6], 6.4, 0xFF5BEA);

    // Al sisear, un anillo de neón le sube por el cuello y sale por la boca.
    for i in 0..RAISED {
        let (w, at) = ([6.1, 5.7, 5.2, 4.8, 4.4][i], y + rise * (i as f32 + 0.45));
        let name = format!("petFuegoAro{i}");
        let on = format!("math.clamp(1.3 - math.abs({} - {}) * 1.1, 0, 1)", q(STAR), i + 2);
        let b = m.bone(&name, &format!("petAlto{i}"), [0.0, at, 0.0]);
        (b.motion.scale, b.glow) = ([on.clone(), on.clone(), on], true);
        let (paint, out) = (dot(PINK.glow(0.8)), w * 0.5 + 0.35);
        for k in [1.0, -1.0] {
            b.block([out * k, at, 0.0], [0.5, 0.8, out * 2.0 + 0.5], &paint);
            b.block([0.0, at, out * 0.94 * k], [out * 2.0 + 0.5, 0.8, 0.5], &paint);
        }
    }
    echo(&mut m, "", [0.0, top + 0.6, -10.0], STAR + 1, PINK);
    m
}

// --- la cobra real ---

const PHARAOH: Beast = Beast { core: [0.0, 1.9], waist: [0.0, 1.9], tail: [0.0, 1.9], link: 3.4, belly: 1.9, wag: 1.1, size: 0.98, ..PLAIN };
const JET: Ramp = Ramp([0x060608, 0x0C0C10, 0x15151B, 0x212129, 0x3A3A46, 0x7C7C90]);
const OLD_GOLD: Ramp = Ramp([0x4A2C08, 0x7A4B0E, 0xB07418, 0xDFA52E, 0xF8D565, 0xFFF5C4]);
const EMERALD: [u32; 2] = [0x9CFFB4, 0x1BE05C];

fn king_cobra() -> Model {
    let rise = 3.7;
    let mut m = coiled(&PHARAOH, rise);
    let y = PHARAOH.core[1];
    let (skin, gold) = (slab_by(JET, 5, 0.6, 0.06), slab_by(OLD_GOLD, 7, 0.36, 0.12));
    // Negra, con un collar de oro por trozo y la barriga de placas.
    let body = |axis: usize, from: f32, len: f32, seed: u32| -> Paint {
        let (dark, gold) = (slab_by(JET, seed, 0.6, 0.06), slab_by(OLD_GOLD, seed, 0.3, 0.1));
        let front = if axis == 1 { Face::North } else { Face::Down };
        brush(move |s: &Spot| {
            let t = (s.at[axis] - from) / len;
            if s.face == front && s.at[0].abs() < 1.35 {
                let row = (t * 3.0).rem_euclid(1.0);
                return if row < 0.22 { OLD_GOLD.at(0.08) } else { OLD_GOLD.at(0.36 + row * 0.34) };
            }
            if (0.62..0.86).contains(&t) { gold(s) } else { dark(s) }
        })
    };
    of(&mut m, "petCuerpo").block([0.0, y, 0.2], [4.1, 3.8, 4.3], &skin);
    for i in 0..RAISED {
        let (w, at) = ([4.0, 3.9, 3.7, 3.5, 3.2][i], y + rise * i as f32);
        of(&mut m, &format!("petAlto{i}")).block([0.0, at + rise * 0.5, 0.0], [w, rise + 0.6, w * 0.88], &body(1, at, rise, 11 + i as u32));
    }
    for i in 0..LINKS {
        let w = [3.9, 3.8, 3.6, 3.3, 2.9, 2.4, 1.8, 1.2][i];
        let at = i as f32 * PHARAOH.link;
        of(&mut m, &format!("petCola{i}")).block([0.0, y, at + PHARAOH.link / 2.0], [w, w * 0.92, PHARAOH.link + 0.7], &body(2, at, PHARAOH.link, 51 + i as u32));
    }
    let end = LINKS as f32 * PHARAOH.link;
    let c = of(&mut m, "petCola7");
    c.block([0.0, y, end + 0.5], [1.5, 1.5, 1.0], &gold);
    c.block([0.0, y, end + 1.5], [0.8, 0.8, 1.4], &gold);

    // La capucha: una sola silueta cortada en tres, un trozo por hueso, que se
    // abre en abanico desde el cuello. Se corta justo donde dobla
    // cada hueso, y el de arriba queda detrás de la cabeza como un escudo.
    let shape: Vec<P2> = [vec![[1.0, 3.6]], curve(&[[1.7, 3.6], [2.8, 6.6], [5.2, 10.4], [7.0, 14.2], [6.6, 17.6], [3.6, 19.6]], 14), vec![[1.0, 19.6]]].concat();
    let rim: Vec<P2> = shape[1..shape.len() - 1].to_vec();
    for (i, (from, to)) in [(1usize, (3.6, 9.7)), (2, (8.9, 13.4)), (3, (12.6, 19.6))] {
        for (side, k) in [("I", 1.0), ("D", -1.0)] {
            let name = format!("petCapucha{i}{side}");
            m.bone(&name, &format!("petAlto{i}"), [1.3 * k, y + rise * i as f32, 0.6]).rotates("", format!("(1 - {}) * {:.0} + math.sin(query.life_time * 97 - {}) * 3", q(OPEN), -k * 66.0, i * 40), "");
            let c = of(&mut m, &name);
            let plane = Plane { at: [0.0, y, 0.6 + i as f32 * 0.07], side: k };
            let (line, edge) = (shape.clone(), rim.clone());
            // Por dentro, costillas de oro finas que caen hacia el borde.
            plane.plate(c, [1.0, from], [7.5, to], 0.0, 0.7, 2.0, move |p, _| {
                if !inside(&line, p) {
                    return CLEAR;
                }
                let grain = (chance((p[0] * 2.0).floor() as i32, (p[1] * 2.0).floor() as i32, 91) - 0.5) * 0.12;
                let far = near(&edge, p).0;
                let row = (p[1] * 0.62 + p[0] * 0.3).rem_euclid(1.0);
                if far < 0.62 { OLD_GOLD.at(0.66 + grain) } else if row < 0.2 && p[0] > 1.9 { OLD_GOLD.at(0.3 + grain) } else { JET.at(0.4 + grain) }
            });
            // Por fuera, dos ojos pintados.
            let (line, edge) = (shape.clone(), rim.clone());
            let back = brush(move |s: &Spot| {
                let p = plane.flat(s.at);
                if !inside(&line, p) {
                    return CLEAR;
                }
                let grain = (chance((p[0] * 2.0).floor() as i32, (p[1] * 2.0).floor() as i32, 93) - 0.5) * 0.12;
                let spot = ((p[0] - 4.3) / 1.6).hypot((p[1] - 14.2) / 2.1);
                if near(&edge, p).0 < 0.62 { OLD_GOLD.at(0.62 + grain) } else if spot < 0.42 { lit(EMERALD[1]) } else if spot < 0.8 { rgb(0x040406) } else if spot < 1.12 { OLD_GOLD.at(0.6 + grain) } else { JET.at(0.36 + grain) }
            });
            let (a, b) = (plane.point([1.0, from]), plane.point([7.5, to]));
            c.cube([a[0].min(b[0]), a[1], a[2] + 0.38], [6.5, to - from, 0.02], &back).only(&[Face::South]);
        }
    }
    // Mientras baila, dos espirales giran en la capucha: no hay quien deje de mirar.
    for (side, k) in [("I", 1.0), ("D", -1.0)] {
        let at = [4.35 * k, y + 14.6, -0.1];
        let name = format!("petFuegoEspiral{side}");
        m.bone(&name, &format!("petCapucha3{side}"), at).rotates("", "", qx(TURN, 1.5 * k)).scales(q(STAR)).glows();
        let c = of(&mut m, &name);
        let from = c.cubes.len();
        disc(c, at, 2.35, move |r, a, _| {
            let arm = (a / 360.0 * 2.0 + r * 1.5 * k).rem_euclid(1.0);
            if r > 1.0 { CLEAR } else if r < 0.16 { lit(0xF4FFE0) } else if arm < 0.46 { lit(if r > 0.6 { EMERALD[1] } else { EMERALD[0] }) } else { rgb(0x04140A) }
        });
        for c in &mut c.cubes[from..] {
            (c.pivot, c.rotation) = (at, [90.0, 0.0, 0.0]);
        }
    }

    // Cabeza de cuña con corona y máscara de oro.
    let top = y + rise * RAISED as f32;
    let c = of(&mut m, "petCabeza");
    c.block([0.0, top + 1.8, -0.7], [5.6, 3.6, 5.0], &skin);
    c.block([0.0, top + 1.35, -4.4], [4.2, 2.5, 3.2], &skin);
    c.block([0.0, top + 0.75, -5.2], [3.2, 1.6, 2.6], &gold);
    c.block([0.0, top + 2.75, -4.0], [1.3, 0.7, 4.2], &gold);
    pair(c, [2.05, top + 3.25, -2.4], [2.6, 0.8, 3.0], [-10.0, 0.0, -18.0], &gold);
    pair(c, [2.5, top + 1.0, 0.7], [1.6, 2.6, 3.0], [0.0, 14.0, 0.0], &skin);
    // La corona: aro, siete puntas y una esmeralda.
    c.block([0.0, top + 4.1, 0.0], [5.2, 1.3, 4.4], &brush(move |s| if s.face == Face::Up && !s.edge() { JET.at(0.1) } else { OLD_GOLD.at(tone(s, 97, 0.4) + 0.2) }));
    for (x, z, tall) in [(0.0, -2.0, 2.4), (2.2, -1.9, 1.7), (2.3, 0.0, 1.5), (2.2, 1.9, 1.7), (0.0, 2.0, 1.5)] {
        for k in if x == 0.0 { &[1.0][..] } else { &[1.0, -1.0] } {
            c.block([x * k, top + 4.7 + tall / 2.0, z], [0.9, tall, 0.7], &gold);
            c.block([x * k, top + 4.9 + tall, z], [0.5, 0.6, 0.5], &slab_by(OLD_GOLD, 99, 0.3, 0.5));
        }
    }
    c.block([0.0, top + 4.2, -2.3], [1.2, 1.2, 0.4], &brush(|s| lit(if s.x + s.y < s.w / 2 { 0xE0FFE8 } else { EMERALD[1] })));
    let eye = brush(|s| if (s.uv()[0] - 0.5).abs() < 0.17 { rgb(0x02110A) } else if s.y == 0 { lit(EMERALD[0]) } else { lit(EMERALD[1]) });
    stare(&mut m, "", [2.25, top + 2.15, -2.5], [1.4, 1.3, 1.5], [0.0, 0.0, 0.0], &eye, &skin);
    let ivory = bony(IVORY, 81);
    let c = of(&mut m, "petCabeza");
    for k in [1.0, -1.0] {
        c.block([1.2 * k, top - 0.6, -5.6], [0.55, 1.8, 0.55], &ivory);
        c.block([0.8 * k, top + 1.75, -6.05], [0.45, 0.4, 0.2], &dot(rgb(0x050507)));
    }
    let c = of(&mut m, "petBoca");
    c.block([0.0, top - 0.3, -3.3], [3.9, 0.9, 4.4], &skin);
    c.block([0.0, top + 0.18, -3.4], [2.8, 0.16, 3.8], &dot(rgb(0x5E1420)));
    tongue(&mut m, [0.0, top + 0.36, -5.0], 5.0, 0xFF2A3C);
    m
}

// --- la lista ---

const COBRAS: &[(Act, f32)] = &[(Act::Strike, 2.0), (Act::Roar, 1.3), (Act::Sniff, 1.0), (Act::Flutter, 1.5), (Act::Shake, 1.0), (Act::Stretch, 0.6), (Act::Stroll, 1.4), (Act::Chase, 0.7), (Act::Sit, 1.2), (Act::Sleep, 0.9)];
const CREEP: Temper = temper(Nature::Walker, COBRAS, 1.35, 0.0, 0.95);

pub static ALL: [Pet; 2] = [
    moving(pet("pet-neonsnake", "Serpiente Neón", shines(CREEP, Star::Hiss, 12.0), Rig::Cobra(NEON), neon_snake), 8, 9.0),
    pet("pet-cobra", "Cobra Real", shines(CREEP, Star::Dance, 22.0), Rig::Cobra(PHARAOH), king_cobra),
];
