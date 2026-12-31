//! Auras que nacen solo de la espalda: nada en el suelo ni alrededor. De pie flotan detrás de
//! ti y, al andar o correr, se te van quedando atrás.

use super::beings::Trail;
use super::forces::lightning;
use super::light::BLAST;
use super::*;
use crate::craft::{P2, jagged, near};
use crate::forge::hoop;
use crate::model::Rgba;
use std::f32::consts::{PI, TAU};

/// El mismo color, pero encendido.
fn lamp(c: Rgba) -> Rgba {
    [c[0], c[1], c[2], lit(0)[3]]
}

// --- cintas de luz ---

/// Una cinta de luz: el filo claro, un destello que la recorre y la punta deshecha.
fn ribbon(long: f32, stops: &'static [(f32, u32)], seed: f32) -> Paint {
    brush(move |s| {
        let t = (s.at[2] / long).clamp(0.0, 1.0);
        if t > 0.8 && chance(s.x + (s.at[2] * 3.0) as i32, s.y, 11) < (t - 0.8) * 3.0 {
            return CLEAR;
        }
        let c = blend(stops, t);
        let run = (t * 2.0 - s.time + seed).rem_euclid(1.0);
        let edge = s.w > 2 && (s.x == 0 || s.x == s.w - 1);
        if run < 0.09 { lit(0xFFFFFF) } else if edge { lamp(mix(c, rgb(0xFFFFFF), 0.5)) } else { lamp(c) }
    })
}

/// Cintas de luz: cinco cintas finas que nacen entre los hombros y caen en arco. Cada cierto
/// tiempo se abren en abanico. Corriendo ondean detrás, largas.
pub fn ribbons() -> Model {
    const N: usize = 9;
    const LONG: f32 = 3.0;
    const TONES: [&[(f32, u32)]; 5] = [
        &[(0.0, 0xE8FFFF), (0.2, 0x38E0FF), (0.6, 0x3C78FF), (1.0, 0x7A3CFF)],
        &[(0.0, 0xF2F0FF), (0.2, 0x5A8CFF), (0.6, 0x7A48FF), (1.0, 0xC03CFF)],
        &[(0.0, 0xFFFFFF), (0.2, 0x8C6CFF), (0.6, 0xC44CFF), (1.0, 0xFF4CD8)],
        &[(0.0, 0xF2F0FF), (0.2, 0xB45CFF), (0.6, 0xF04CE0), (1.0, 0xFF5C9C)],
        &[(0.0, 0xE8FFFF), (0.2, 0xF05CE8), (0.6, 0xFF4C9C), (1.0, 0xFF7C5C)],
    ];
    let mut m = around(4.8, vec![
        (0, rest(own(0) + var("dt") * (95.0 + var("v") * 260.0 + now() * 120.0), 3600.0)),
        (1, arc(&go(), 0.04, 0.25, 0.75, 0.97) * now()),
    ]);
    let open = own(1);
    for (i, tones) in TONES.into_iter().enumerate() {
        let (f, g) = (i as f32, i % 3);
        let k = f - 2.0;
        let low = k.abs();
        let at = spot(
            g,
            [
                p!(k * 1.05, 20.8 - low * 0.9, 2.7),
                p!(k * 1.35, 20.2 - low * 1.5, 2.7),
                p!(k * 1.1, 20.4 - low, 2.7),
                p!(k * 1.0, 16.4 - low * 0.7, 4.6),
                p!(k * 0.9, 20.0, 2.6),
            ],
        );
        let wave = move |j: usize, amp: f32| sin(own(0) - j as f32 * 50.0 + f * 76.0) * amp;
        let pitch = form(g, [68.0 - low * 7.0 + &open * 14.0, 5.0 - low * 2.0 + wave(0, 5.0), -58.0 + falling() * 136.0, M::N(46.0 - low * 5.0), M::N(-88.0)]);
        let yaw = form(g, [k * 20.0 + &open * (k * 13.0), M::N(k * 5.0), M::N(k * 14.0), M::N(k * 22.0), M::N(k * 4.0)]);
        let side = |j: usize| form(g, [wave(j, 7.0) - &open * (k * 2.0), wave(j + 2, 8.0), wave(j, 6.0), wave(j, 4.0), wave(j, 6.0)]);
        let up = |j: usize| form(g, [-15.0 + wave(j + 1, 4.0) + own(1) * 8.0, wave(j, 7.0), wave(j, 5.0), -13.0 + wave(j, 3.0), wave(j + 1, 2.0)]);
        let paint = ribbon(LONG * N as f32, tones, f * 0.23);
        let size = by(g, [1.0, 1.0, 0.95, 0.8, 0.46]);
        Trail { name: format!("auCinta{i}_"), n: N, long: LONG, side: &side, up: &up }.free(&mut m, at, [pitch, yaw, M::N(0.0)], size.clone(), |j, b| {
            if j == 0 {
                // Con la carrera se estiran.
                let long = (size.clone() * (1.0 + share(1, g) * 0.35)).to_string();
                b.motion.scale[2] = long;
            }
            let t = (j as f32 + 0.5) / N as f32;
            let wide = 0.45 + 1.35 * (PI * (t * 0.86 + 0.1)).sin().max(0.0).powf(0.8);
            b.block([0.0, 0.0, LONG * (j as f32 + 0.5)], [wide, 0.3, LONG * 1.08], &paint);
        });
    }
    m
}

// --- nueve colas ---

const FOX: Ramp = Ramp([0x6E0A06, 0xB41C08, 0xEE4A0E, 0xFF8A22, 0xFFC85A, 0xFFF4C8]);

/// Nueve colas de energía roja que salen de la cintura y se abren en abanico. Cada cierto
/// tiempo se yerguen todas. Corriendo te siguen, y al caer se levantan.
pub fn tails() -> Model {
    const N: usize = 8;
    const LONG: f32 = 3.3;
    let mut m = around(5.0, vec![
        (0, rest(own(0) + var("dt") * (74.0 + var("v") * 250.0 + now() * 150.0), 3600.0)),
        (1, arc(&go(), 0.04, 0.22, 0.76, 0.96) * now()),
    ]);
    let stand = own(1);
    let fur = |seed: f32| {
        brush(move |s| {
            let t = (s.at[2] / (LONG * N as f32)).clamp(0.0, 1.0);
            // Lenguas que corren hacia la punta.
            let lick = loopy(s.at[2] * 0.7 - s.time * 4.0 + seed * 3.0, s.at[0] * 1.6 + s.at[1] * 1.3 + 20.0, 16, 7);
            let edge = s.face.side() && (s.y == 0 || s.y == s.h - 1) || !s.face.side() && (s.x == 0 || s.x == s.w - 1);
            if t > 0.86 { return FOX.glow(0.82 + t * 0.15); }
            FOX.glow(0.16 + t * 0.44 + (lick - 0.5) * 0.36 + if edge { 0.2 } else { 0.0 })
        })
    };
    for i in 0..9usize {
        let (f, g) = (i as f32, i % 3);
        let k = f - 4.0;
        let low = k.abs();
        let row = (i % 3) as f32 - 1.0;
        let at = spot(
            g,
            [
                p!(k * 0.5, 13.6 + (i % 2) as f32 * 0.9, 2.5),
                p!(k * 0.55, 13.6 + (i % 2) as f32 * 0.9, 2.5),
                p!(k * 0.5, 13.6, 2.5),
                p!(k * 0.5, 10.6, 5.4),
                p!(k * 0.45, 14.0, 2.4),
            ],
        );
        let wave = move |j: usize, amp: f32| sin(own(0) - j as f32 * 44.0 + f * 131.0) * amp;
        let pitch = form(g, [58.0 - low * 10.0 + &stand * (low * 5.0 + 16.0) + wave(0, 4.0), 6.0 + row * 9.0 + wave(0, 6.0), -56.0 + falling() * 140.0 + row * 8.0, 34.0 - low * 6.0 + wave(0, 2.0), M::N(-86.0)]);
        let yaw = form(g, [k * 20.0 - &stand * (k * 4.0), M::N(k * 6.5), M::N(k * 15.0), M::N(k * 19.0), M::N(k * 3.0)]);
        // Primero hacia fuera y luego, la punta, hacia arriba.
        let bend = |j: usize| if j < 4 { -9.0 } else { 15.0 };
        let side = |j: usize| form(g, [wave(j, 8.0) + k * 0.6, wave(j + 1, 9.0), wave(j, 6.0), wave(j, 5.0) + k * 1.4, wave(j, 7.0)]);
        let up = |j: usize| form(g, [M::N(bend(j)) + wave(j + 2, 5.0) + own(1) * 3.0, wave(j, 7.0), wave(j, 6.0), M::N(bend(j) * 0.8) + wave(j, 3.0), wave(j, 2.0)]);
        let paint = fur(f);
        let grow = 0.86 + (4.0 - low) * 0.05;
        Trail { name: format!("auCola{i}_"), n: N, long: LONG, side: &side, up: &up }.free(&mut m, at, [pitch, yaw, M::N(0.0)], by(g, [grow, grow, grow, grow * 0.8, 0.4]), |j, b| {
            let t = (j as f32 + 0.5) / N as f32;
            let thick = 0.5 + 1.75 * (PI * (t * 0.92 + 0.05)).sin().max(0.0).powf(0.9);
            let z = LONG * (j as f32 + 0.5);
            b.block([0.0, 0.0, z], [thick, thick * 0.74, LONG * 1.14], &paint);
            b.block([0.0, 0.0, z], [thick * 0.7, thick * 1.06, LONG * 1.0], &paint);
        });
    }
    m
}

// --- tambores del trueno ---

/// La cara de un tambor: aro dorado, piel clara y tres comas en remolino.
fn drum() -> Paint {
    brush(|s| {
        let (x, y) = (s.at[0], s.at[1]);
        let far = x.hypot(y);
        if s.face.side() && s.face != Face::North && s.face != Face::South {
            // El costado: laca roja con remaches.
            return if s.at[2].abs() > 0.45 { GOLD.at(0.66) } else if (s.x + s.y) % 3 == 0 { GOLD.at(0.9) } else { rgb(0x9E1A1C) };
        }
        if far > 1.98 {
            return GOLD.at(0.5 + y * 0.12);
        }
        if far > 1.7 {
            return rgb(0x7C1014);
        }
        for n in 0..3 {
            let a = (n as f32 * 120.0 + 90.0).to_radians();
            let c = [a.cos() * 0.82, a.sin() * 0.82];
            let near = (x - c[0]).hypot(y - c[1]);
            // La cola sigue el borde.
            let turn = (y.atan2(x) - a).rem_euclid(TAU);
            if near < 0.42 || (turn < 1.35 && (far - 1.06).abs() < 0.24 * (1.0 - turn / 1.5)) {
                return rgb(0x17131C);
            }
        }
        mix(rgb(0xF6EAD0), rgb(0xD9C090), (far / 1.7).powi(2))
    })
}

/// Tambores del trueno: un aro con ocho tambores a tu espalda, que suenan por turnos y sueltan
/// un rayo. Cada cierto tiempo redoblan todos. Corriendo se queda atrás, inclinado.
pub fn drums() -> Model {
    const R: f32 = 10.6;
    let mut m = around(4.0, vec![turning(0, [9.0, 22.0, 70.0, 12.0, 14.0], now() * 60.0), (1, arc(&go(), 0.06, 0.14, 0.8, 0.96) * now())]);
    let roll = own(1);
    let at = spot(0, [p!(0.0, 22.4 + drift(46.0, 0.0) * 0.6, 5.2), p!(0.0, 21.4 + drift(90.0, 0.0) * 0.6, 8.4), p!(0.0, 21.0 + falling() * 4.0, 5.2), p!(0.0, 16.4, 8.6), p!(0.0, 21.0, 4.0)]);
    let turn = [form(0, [drift(38.0, 60.0) * 3.0, -26.0 + drift(110.0, 0.0) * 4.0, drift(60.0, 0.0) * 9.0, M::N(-8.0), M::N(0.0)]), drift(31.0, 0.0) * by(0, [5.0, 6.0, 9.0, 2.0, 1.0]), own(0)];
    placed(&mut m, "auTambores", at, turn, form(0, [0.94 + &roll * 0.06, M::N(0.86), 0.94 + burst() * 0.12, M::N(0.76), M::N(0.36)]));
    {
        let b = m.bone("auAroT", "auTambores", [0.0; 3]);
        hoop(b, [0.0; 3], [R, 0.0, 0.0], [0.0, R, 0.0], 24, [0.0, 1.0], [0.5, 0.5], |a| if (a.t * 72.0) as i32 % 3 == 0 { rgb(0x7C1014) } else { GOLD.at(0.62) });
    }
    let skin = drum();
    let zap = [lightning(6.0, 11.0, 8, 71, &[2, 5]), lightning(6.0, 11.0, 8, 77, &[0, 4]), lightning(6.0, 11.0, 8, 83, &[3, 7])];
    for i in 0..8usize {
        let f = i as f32;
        let a = f * 45.0;
        let (q, c) = a.to_radians().sin_cos();
        // Suena cuando le toca y, en el redoble, todos.
        let own_turn = clamp(1.0 - rest(life() * 2.8 + (8.0 - f), 8.0) * 1.1, 0.0, 1.0);
        let hit = max(own_turn, own(1) * clamp(sin(life() * 1500.0 + f * 140.0) * 2.0, 0.0, 1.0));
        let name = format!("auTambor{i}");
        let b = m.bone(&name, "auTambores", [0.0; 3]);
        b.moves(c * R, q * R, &hit * -0.5).rotates("", "", own(0) * -1.0).scales(1.0 + &hit * 0.24);
        for (w, h) in [(4.3, 2.4), (2.4, 4.3), (3.5, 3.5)] {
            b.block([0.0; 3], [w, h, 1.5 - (w - 3.4f32).abs() * 0.04], &skin);
        }
        let b = m.bone(&format!("auDescarga{i}"), "auTambores", [0.0; 3]);
        b.moves(c * (R + 1.6), q * (R + 1.6), 0.2).rotates("", "", 90.0 - a).scales(hit * 0.8);
        card(b, [0.0, 5.5, 0.0], 6.0, 11.0, &zap[i % 3]);
    }
    m
}

// --- velocista ---

/// Una descarga tumbada hacia atrás, desde el cuerpo: en cada dibujo, otra. `axis` es el eje a
/// lo alto de la lámina.
fn streak(long: f32, seed: u32, tones: Ramp, axis: usize) -> Paint {
    const F: usize = 8;
    let bolts: Vec<Vec<Vec<P2>>> = (0..F)
        .map(|f| {
            let s = seed * 41 + f as u32 * 13;
            let main = jagged([0.0, 0.0], [long - 0.3, (chance(1, 2, s) - 0.5) * 2.4], 3.2, 4, s);
            let mut all = vec![main.clone()];
            for (i, at) in [5usize, 9, 12].into_iter().enumerate() {
                let from = main[at];
                let up = if chance(i as i32, 5, s) > 0.5 { 1.0 } else { -1.0 };
                all.push(jagged(from, [(from[0] + 5.0).min(long - 0.2), (from[1] + up * 1.8).clamp(-2.4, 2.4)], 0.9, 2, s + i as u32));
            }
            all
        })
        .collect();
    brush(move |s| {
        let f = ((s.time * F as f32) + 0.01) as usize % F;
        if (f as u32 + seed) % 5 == 0 { return CLEAR; }
        let p = [s.at[2], s.at[axis]];
        let best = bolts[f].iter().enumerate().map(|(i, line)| (near(line, p), i)).map(|((d, t), i)| if i == 0 { d + t * 0.12 } else { d * (1.3 + t) + 0.1 }).fold(9.0f32, f32::min);
        match best {
            d if d < 0.24 => lit(0xFFFFFF),
            d if d < 0.5 => tones.glow(0.72),
            d if d < 0.8 => tones.glow(0.34),
            _ => CLEAR,
        }
    })
}

/// Velocista: chispas doradas que te saltan de la espalda y, en cuanto corres, se estiran detrás
/// de ti como el rastro de quien va más deprisa que nadie.
pub fn speed() -> Model {
    const LONG: f32 = 27.0;
    const RED: Ramp = Ramp([0x6E0606, 0xB81208, 0xF03A12, 0xFF7A2C, 0xFFC27A, 0xFFFFFF]);
    let mut m = around(3.2, vec![(0, arc(&go(), 0.06, 0.12, 0.7, 0.92) * now())]);
    let blow = own(0);
    let from: [[f32; 2]; 10] = [[3.4, 21.4], [-3.4, 21.0], [1.3, 19.4], [-1.4, 17.4], [5.4, 15.6], [-5.4, 16.2], [2.0, 12.8], [-2.0, 11.4], [1.9, 5.4], [-1.9, 7.2]];
    for (i, [x, y]) in from.into_iter().enumerate() {
        let (f, g) = (i as f32, i % 3);
        let tones = if i % 4 == 3 { RED } else { BLAST };
        // A golpes: cada una se enciende y se apaga a su aire.
        let step = floor(life() * 9.0 + f * 0.37);
        let luck = |n: f32| abs(sin(&step * 97.3 + f * 53.0 + n));
        let on = clamp(luck(0.0) * 3.0 - 0.7, 0.0, 1.0);
        let at = spot(
            g,
            [
                p!(x * 0.86, y.max(12.6) + luck(30.0) * 2.0, 2.5),
                p!(x, y + luck(30.0) * 1.6, 2.4),
                p!(x * 0.9, y + luck(30.0) * 1.6, 2.4),
                p!(x * 0.9, y * 0.62 + 2.0, 5.0),
                p!(x * 0.7, y, 2.2),
            ],
        );
        // De pie salen hacia fuera, abiertas; en marcha, rectas hacia atrás.
        let pitch = form(g, [(y - 15.0) * 9.0 + luck(60.0) * 30.0 - 10.0, luck(60.0) * 8.0 - 4.0, -62.0 + falling() * 128.0, M::N(28.0), luck(60.0) * 7.0 - 91.5]);
        let yaw = form(g, [x * 15.0 + luck(80.0) * 24.0 - 12.0, luck(80.0) * 8.0 - 4.0, M::N(x * 4.0), M::N(x * 11.0), M::N(x * 2.0)]);
        let long = form(g, [&on * (0.26 + &blow * 0.5), 0.72 + luck(10.0) * 0.5, 0.5 + luck(10.0) * 0.3, &on * 0.22, 0.34 + luck(10.0) * 0.16]);
        let name = format!("auRacha{i}");
        let b = placed(&mut m, &name, at, [pitch, yaw, M::N(0.0)], M::N(1.0));
        let fat = form(g, [&on * (0.62 + &blow * 0.4), M::N(0.92), M::N(0.8), &on * 0.5, M::N(0.34)]).to_string();
        b.motion.scale = [fat.clone(), fat, long.to_string()];
        side_card(b, [0.0, 0.0, LONG / 2.0], LONG, 6.0, &streak(LONG, 3 + i as u32 % 5, tones, 1));
        // Y tumbada, para que se vea también desde arriba y desde atrás.
        b.block([0.0, 0.0, LONG / 2.0], [6.0, 0.04, LONG], &streak(LONG, 11 + i as u32 % 5, tones, 0)).only(&[Face::Up, Face::Down]);
    }
    m
}

// --- reloj ---

/// La esfera: dos aros, doce marcas y los dientes de fuera. Por el centro se ve a través.
fn dial(faint: bool) -> Paint {
    brush(move |s| {
        let (x, y) = (s.at[0], s.at[1]);
        let far = x.hypot(y);
        let turn = (x.atan2(y) / TAU).rem_euclid(1.0);
        let hour = (turn * 12.0 + 0.5).fract() - 0.5;
        let tick = (turn * 60.0 + 0.5).fract() - 0.5;
        let across = hour * TAU / 12.0 * far;
        let which = ((turn * 12.0 + 0.5) as i32).rem_euclid(12);
        let lamp = |c: u32| if faint { lit(0x1C7FA8) } else { lit(c) };
        if (10.4..11.0).contains(&far) { return lamp(0x8CF4FF); }
        if (11.0..11.9).contains(&far) { return if (turn * 36.0).fract() < 0.5 { lamp(0x2BB8E8) } else { CLEAR }; }
        if faint { return CLEAR; }
        if (6.6..6.95).contains(&far) { return lit(0x1E9AD0); }
        // Cada tres, una marca doble y dorada.
        if (7.6..9.7).contains(&far) {
            let big = which % 3 == 0;
            if big && (across.abs() - 0.42).abs() < 0.24 { return lit(0xFFE9A0); }
            if !big && across.abs() < 0.2 && far > 8.2 { return lit(0x6FE4FF); }
        }
        if (9.75..10.1).contains(&far) && tick.abs() * TAU / 60.0 * far < 0.2 { return lit(0x3AC4F0); }
        CLEAR
    })
}

/// Un engranaje de luz, visto de frente.
fn cog(r: f32, teeth: f32) -> Paint {
    brush(move |s| {
        let far = s.at[0].hypot(s.at[1]);
        let turn = (s.at[1].atan2(s.at[0]) / TAU).rem_euclid(1.0) * teeth;
        let rim = if turn.fract() < 0.5 { r } else { r - 0.6 };
        if far > rim || far < r * 0.32 { CLEAR } else if far > r - 1.0 { lit(0xFFD873) } else if (turn / teeth * 5.0).fract() < 0.24 || far < r * 0.5 { lit(0xC98A1E) } else { CLEAR }
    })
}

/// Reloj del tiempo: una esfera de luz a tu espalda con sus agujas y dos engranajes. Cada cierto
/// tiempo se para y corre al revés. En marcha va dejando atrás sus ecos.
pub fn clock() -> Model {
    let mut m = around(4.6, vec![
        (0, rest(own(0) + var("dt") * (by(0, [46.0, 160.0, 220.0, 30.0, 60.0]) - now() * 620.0), 3600.0)),
        (1, arc(&go(), 0.05, 0.2, 0.8, 0.95) * now()),
    ]);
    let back = own(1);
    let at = spot(0, [p!(0.0, 21.8 + drift(42.0, 0.0) * 0.7, 5.0), p!(0.0, 20.6, 7.2), p!(0.0, 21.0 + falling() * 3.0, 5.4), p!(0.0, 15.8, 8.4), p!(0.0, 21.0, 4.0)]);
    let tilt = [form(0, [drift(36.0, 0.0) * 4.0, M::N(-18.0), -14.0 + falling() * 30.0, M::N(-6.0), M::N(0.0)]), drift(29.0, 90.0) * by(0, [6.0, 4.0, 10.0, 2.0, 1.0]), M::N(0.0)];
    placed(&mut m, "auReloj", at, tilt, form(0, [0.96 + &back * 0.1, M::N(0.86), 0.94 + burst() * 0.14, M::N(0.76), M::N(0.36)]));
    let b = m.bone("auEsfera", "auReloj", [0.0; 3]);
    b.rotates("", "", own(0) * -0.08);
    card(b, [0.0; 3], 24.0, 24.0, &dial(false));
    let hand = |long: f32| brush(move |s| if s.at[1] > long - 1.6 || s.x == 0 { lit(0xFFFFFF) } else { lit(0xFFD873) });
    for (name, long, wide, rate, z) in [("auMinutero", 8.6, 0.7, 1.0, 0.35), ("auHorario", 5.4, 1.0, 1.0 / 12.0, 0.65)] {
        let b = m.bone(name, "auReloj", [0.0; 3]);
        b.rotates("", "", own(0) * rate);
        let paint = hand(long);
        b.block([0.0, long / 2.0 - 0.6, z], [wide, long + 1.2, 0.3], &paint);
        b.block([0.0, long * 0.7, z], [wide + 0.9, 1.0, 0.3], &paint);
        b.block([0.0, 0.0, z], [1.7, 1.7, 0.4], &paint);
    }
    for (name, r, teeth, x, y, rate) in [("auRuedaA", 3.6, 12.0, -8.4, -8.0, 3.0), ("auRuedaB", 2.5, 9.0, 9.2, 7.4, -4.0)] {
        let b = m.bone(name, "auReloj", [0.0; 3]);
        b.moves(x, y, 0.5).rotates("", "", own(0) * rate);
        card(b, [0.0; 3], r * 2.0 + 0.4, r * 2.0 + 0.4, &cog(r, teeth));
    }
    // Los ecos: uno detrás de otro, cada vez más pequeños.
    let echo = dial(true);
    for i in 0..3usize {
        let f = i as f32;
        let near = rest(life() * 1.5 + f / 3.0, 1.0);
        let at = p!(0.0, 20.0 - &near * 3.0, 8.0 + &near * 24.0);
        let b = placed(&mut m, &format!("auEco{i}"), at, p!(-18.0, 0.0, own(0) * 0.05), share(1, i % 3) * (1.0 - &near) * 0.84);
        card(b, [0.0; 3], 24.0, 24.0, &echo);
    }
    m
}
