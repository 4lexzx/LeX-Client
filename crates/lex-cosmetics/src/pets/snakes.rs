//! Las que no tienen patas: la serpiente de neón y la cobra real.

use super::brain::{Act, Nature, Star, Temper};
use super::kit::*;
use super::rig::*;
use super::{Pet, moving, pet, shines, temper};
use crate::craft::{P2, Plane, curve, inside, near};
use crate::model::{Face, Model, Paint, Spot, V3};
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
const NEON: Beast = Beast { core: [0.0, 1.6], waist: [0.0, 1.6], tail: [0.0, 1.6], link: 3.4, belly: 1.5, wag: 0.7, size: 0.72, coil: 1.0, ..PLAIN };
const NIGHT: Ramp = Ramp([0x04050D, 0x080B1B, 0x0E132C, 0x151C42, 0x212C63, 0x4254A4]);
const DUSK: Ramp = Ramp([0x0B1028, 0x131A3E, 0x1D2759, 0x2A3779, 0x3F51A6, 0x7488DC]);
const PINK: Ramp = Ramp([0x7A1160, 0xB01C90, 0xE838D2, 0xFF5BEA, 0xFF9CF4, 0xFFE0FF]);
/// El filo del lomo, de la nuca a la punta de la cola.
const TUBE: [u32; 8] = [0xFF4FD8, 0xF04DEB, 0xCB52FA, 0x9D60FF, 0x6F7BFF, 0x48A2FF, 0x36C8FF, 0x3CEBFF];

/// El cuerpo de una culebra fina: como el de la cobra, pero cada doblez se reparte
/// entre dos mitades y la curva sale limpia.
fn slender(b: &Beast, rise: f32) -> Model {
    let mut m = Model::new();
    root(&mut m, b.size);
    let y = b.core[1];
    m.bone("petCuerpo", "lexPet", [0.0, y, 0.0]).moves("", q(BODY_Y), "").rotates("", q(BODY_W), "");
    let mut up = "petCuerpo".to_string();
    for i in 0..RAISED {
        let (me, at, by) = (format!("petAlto{i}"), y + rise * i as f32, if i == 0 { 1.0 } else { 0.5 });
        m.bone(&me, &up, [0.0, at, 0.0]).rotates(qx(LEG + i * 2, by), "", qx(LEG + i * 2 + 1, by));
        up = me;
        if i + 1 < RAISED {
            let half = format!("petAlto{i}b");
            m.bone(&half, &up, [0.0, at + rise * 0.5, 0.0]).rotates(qx(LEG + i * 2 + 2, 0.5), "", qx(LEG + i * 2 + 3, 0.5));
            up = half;
        }
    }
    let top = y + rise * RAISED as f32;
    m.bone("petCabeza", &up, [0.0, top, 0.0]).rotates(q(HEAD_P), q(HEAD_W), q(HEAD_R));
    m.bone("petBoca", "petCabeza", [0.0, top + 0.1, -0.8]).rotates(q(JAW), "", "");
    tail_bones(&mut m, b, "petCuerpo");
    // Los codos de la cola, a medio giro, para que no se abra al doblar.
    for i in 0..LINKS {
        let from = if i == 0 { "petCuerpo".to_string() } else { format!("petCola{}", i - 1) };
        m.bone(&format!("petCodo{i}"), &from, link(b, i as f32)).rotates(qx(TAIL + i * 2, 0.5), qx(TAIL + i * 2 + 1, 0.5), "");
    }
    m
}
/// Un anillo del cuerpo: el lomo de noche y los flancos, que se aclaran un poco
/// hacia la barriga. `axis` es por dónde corre: 1 si está erguido, 2 si va tumbado.
fn band(axis: usize, y: f32, wide: f32, seed: u32, lift: f32) -> Paint {
    let (back, front) = if axis == 1 { (Face::South, Face::North) } else { (Face::Up, Face::Down) };
    brush(move |s: &Spot| {
        let n = lift + (chance(s.x / 2, s.y / 2, seed) - 0.5) * 0.07;
        // 0 en el lomo, 1 en la barriga.
        let down = if axis == 1 { 0.5 - s.at[2] / wide } else { 0.5 + (y - s.at[1]) / wide };
        if s.face == back {
            NIGHT.at(0.2 + n)
        } else if s.face == front {
            DUSK.at(0.5 + n)
        } else if s.face == Face::Down {
            NIGHT.at(0.02)
        } else if down > 0.74 {
            DUSK.at(0.36 + n)
        } else {
            NIGHT.at(0.26 + down * 0.34 + n)
        }
    })
}
/// El filo de neón: rosa en la nuca, cian en la cola, y un pulso claro que lo
/// recorre. En `from` faltan `first` hasta la nuca.
fn tube(axis: usize, from: f32, first: f32, sign: f32) -> Paint {
    brush(move |s: &Spot| {
        let along = first + sign * (s.at[axis] - from);
        let hue = TUBE[((along / 50.0).clamp(0.0, 0.999) * 8.0) as usize];
        if (along / 26.0 - s.time).rem_euclid(1.0) < 0.13 { lit(0xFFE6FF) } else { lit(hue) }
    })
}

fn neon_snake() -> Model {
    let rise = 4.4;
    let mut m = slender(&NEON, rise);
    let (y, up) = (NEON.core[1], RAISED as f32 * rise);
    let thick = [3.1, 3.1, 2.9, 2.6, 2.3];
    let dark = |seed: u32| slab_by(NIGHT, seed, 0.0, -0.3);

    // Placas finas montadas sobre un cuerpo más oscuro; por el lomo, el filo encendido.
    of(&mut m, "petCuerpo").block([0.0, y, 0.0], [2.9, 2.7, 2.8], &dark(3));
    for i in 0..RAISED * 2 {
        let (piece, h, from) = (i / 2, rise * 0.5, y + rise * 0.5 * i as f32);
        let w = thick[piece];
        let c = of(&mut m, &format!("petAlto{piece}{}", if i % 2 == 1 && piece + 1 < RAISED { "b" } else { "" }));
        c.block([0.0, from + h * 0.5, 0.0], [w - 0.4, h + 0.9, (w - 0.4) * 0.92], &dark(5 + i as u32));
        for n in 0..2 {
            let at = from + h * (n as f32 + 0.5) / 2.0;
            c.block([0.0, at, 0.0], [w, 0.84, w * 0.92], &band(1, y, w * 0.92, (11 + i * 2 + n) as u32, if n == 0 { 0.0 } else { 0.12 }));
        }
        c.block([0.0, from + h * 0.5, w * 0.46 + 0.1], [0.5, h + 0.5, 0.4], &tube(1, y, up, -1.0));
    }
    for i in 0..LINKS {
        let (w, at) = ([3.1, 3.1, 3.0, 2.8, 2.5, 2.1, 1.6, 1.1][i], i as f32 * NEON.link);
        let c = of(&mut m, &format!("petCola{i}"));
        c.block([0.0, y, at + NEON.link * 0.5], [w - 0.4, (w - 0.4) * 0.9, NEON.link + 0.5], &dark(31 + i as u32));
        for n in 0..3 {
            let z = at + NEON.link * (n as f32 + 0.5) / 3.0;
            c.block([0.0, y, z], [w, w * 0.9, 0.86], &band(2, y, w * 0.9, (41 + i * 3 + n) as u32, if (i * 3 + n) % 2 == 0 { 0.0 } else { 0.12 }));
        }
        c.block([0.0, y + w * 0.45 + 0.1, at + NEON.link * 0.5], [0.5, 0.4, NEON.link + 0.4], &tube(2, 0.0, up, 1.0));
        let c = of(&mut m, &format!("petCodo{i}"));
        c.block([0.0, y, at], [w - 0.2, (w - 0.2) * 0.9, 1.5], &dark(71 + i as u32));
        c.block([0.0, y + w * 0.45 + 0.08, at], [0.5, 0.4, 1.2], &tube(2, 0.0, up, 1.0));
    }
    // La punta, encendida.
    let end = LINKS as f32 * NEON.link;
    let c = of(&mut m, "petCola7");
    for (z, w) in [(0.5, 0.8), (1.5, 0.5)] {
        c.block([0.0, y, end + z], [w, w, 1.2], &dot(lit(TUBE[7])));
    }

    // Cabeza de víbora, pequeña y plana: ancha en la nuca y en cuña hasta el hocico.
    let top = y + up;
    let skin = |seed: u32, light: f32| slab_by(NIGHT, seed, 0.24, light);
    let (lip, ivory) = (slab_by(DUSK, 95, 0.0, 0.2), slab_by(FANG, 81, 0.2, 0.3));
    let c = of(&mut m, "petCabeza");
    c.block([0.0, top + 1.05, -0.3], [3.7, 1.9, 3.2], &skin(83, 0.0));
    pair(c, [1.75, top + 0.85, -0.1], [1.5, 1.5, 3.1], [0.0, 13.0, 0.0], &skin(84, 0.02));
    c.block([0.0, top + 1.0, -2.9], [3.4, 1.6, 2.6], &skin(85, 0.0));
    c.block([0.0, top + 0.85, -5.3], [2.5, 1.2, 2.8], &skin(86, 0.02));
    tilted(c, [0.0, top + 1.72, -3.3], [2.3, 0.5, 6.0], [8.0, 0.0, 0.0], &skin(87, 0.06));
    pair(c, [1.5, top + 1.86, -2.5], [0.9, 0.42, 3.6], [9.0, 9.0, -16.0], &skin(88, 0.34));
    // El filo sube por la nuca y muere entre los ojos.
    tilted(c, [0.0, top + 2.08, -0.7], [0.5, 0.36, 3.4], [4.0, 0.0, 0.0], &dot(lit(TUBE[0])));
    c.block([0.0, top + 0.2, -2.9], [3.5, 0.32, 2.7], &lip);
    c.block([0.0, top + 0.2, -5.3], [2.62, 0.32, 2.9], &lip);
    pair(c, [1.8, top + 0.2, -0.4], [1.5, 0.32, 2.9], [0.0, 13.0, 0.0], &lip);
    c.block([0.0, top + 0.02, -3.6], [2.3, 0.12, 5.6], &dot(PINK.at(0.05)));
    for k in [1.0, -1.0] {
        c.block([0.62 * k, top + 1.0, -6.7], [0.4, 0.3, 0.1], &dot(rgb(0x010106)));
        // Colmillos finos, algo echados hacia atrás.
        bar(c, [0.86 * k, top + 0.1, -6.1], [0.82 * k, top - 1.15, -5.75], 0.36, 0.36, 0.0, &ivory);
        bar(c, [0.82 * k, top - 1.1, -5.76], [0.8 * k, top - 1.7, -5.5], 0.22, 0.22, 0.0, &ivory);
        c.block([1.4 * k, top - 0.12, -3.2], [0.24, 0.5, 0.24], &ivory);
        c.block([1.4 * k, top - 0.08, -2.4], [0.22, 0.4, 0.22], &ivory);
    }
    // Una rendija de lavanda, y nada más.
    let eye = brush(|s: &Spot| if s.uv()[0] > 0.3 && s.uv()[0] < 0.75 || s.face == Face::North { lit(0xF3E2FF) } else { lit(0xB98CF0) });
    stare(&mut m, "", [1.62, top + 1.26, -3.0], [0.46, 0.46, 1.7], [13.0, 6.0, 0.0], &eye, &skin(89, 0.0));
    let c = of(&mut m, "petBoca");
    c.block([0.0, top - 0.24, -2.4], [3.1, 0.5, 3.6], &skin(90, 0.0));
    c.block([0.0, top - 0.24, -5.2], [2.2, 0.46, 2.7], &skin(91, 0.02));
    c.block([0.0, top - 0.04, -2.4], [3.2, 0.18, 3.7], &lip);
    c.block([0.0, top - 0.04, -5.2], [2.3, 0.18, 2.8], &lip);
    c.block([0.0, top + 0.06, -3.7], [1.9, 0.08, 5.0], &over(dot(rgb(0x3A0A34)), |s| (s.at[0].abs() > 0.7).then(|| PINK.at(0.05))));
    for k in [1.0, -1.0] {
        c.block([0.8 * k, top + 0.28, -6.2], [0.22, 0.56, 0.22], &ivory);
    }
    tongue(&mut m, [0.0, top + 0.1, -5.4], 5.2, 0xFF5BEA);

    // Al sisear, un anillo de neón le sube por el cuello y sale por la boca.
    for i in 0..RAISED * 2 {
        let (piece, at) = (i / 2, y + rise * (0.25 + 0.5 * i as f32));
        let w = thick[piece];
        let on = format!("math.clamp(1.3 - math.abs({} - {:.2}) * 1.1, 0, 1) * {}", q(STAR), 1.8 + i as f32 * 0.5, q(STAR + 2));
        let b = m.bone(&format!("petFuegoAro{i}"), &format!("petAlto{piece}{}", if i % 2 == 1 && piece + 1 < RAISED { "b" } else { "" }), [0.0, at, 0.0]);
        (b.motion.scale, b.glow) = ([on.clone(), on.clone(), on], true);
        let (paint, out) = (dot(PINK.glow(0.8)), w * 0.5 + 0.35);
        for k in [1.0, -1.0] {
            b.block([out * k, at, 0.0], [0.4, 0.6, out * 2.0 + 0.4], &paint);
            b.block([0.0, at, out * k], [out * 2.0 + 0.4, 0.6, 0.4], &paint);
        }
    }
    echo(&mut m, "", [0.0, top + 0.2, -7.0], STAR + 1, PINK);
    m
}

// --- la cobra real ---

const PHARAOH: Beast = Beast { core: [0.0, 1.9], waist: [0.0, 1.9], tail: [0.0, 1.9], link: 3.4, belly: 1.9, wag: 1.1, size: 0.68, ..PLAIN };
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

const VIPER: &[(Act, f32)] = &[(Act::Strike, 2.0), (Act::Shake, 1.4), (Act::Sniff, 1.1), (Act::Stretch, 0.7), (Act::Stroll, 1.5), (Act::Sleep, 0.9)];
const ROYAL: &[(Act, f32)] = &[(Act::Flutter, 2.0), (Act::Sit, 1.4), (Act::Roar, 1.4), (Act::Peck, 0.8), (Act::Stroll, 1.2), (Act::Sleep, 0.6)];
const fn creeps(acts: &'static [(Act, f32)]) -> Temper {
    temper(Nature::Walker, acts, 1.12, 0.0, 0.65)
}

pub static ALL: [Pet; 2] = [
    moving(pet("pet-neonsnake", "Serpiente Neón", shines(creeps(VIPER), Star::Hiss, 12.0), Rig::Cobra(NEON), neon_snake), 8, 9.0),
    pet("pet-cobra", "Cobra Real", shines(creeps(ROYAL), Star::Dance, 22.0), Rig::Cobra(PHARAOH), king_cobra),
];
