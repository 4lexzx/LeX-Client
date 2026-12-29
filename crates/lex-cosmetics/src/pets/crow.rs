//! El cuervo del reloj. Vuela a tu lado, y de vez en cuando da una vuelta y se te
//! posa en la cabeza, con el reloj colgando junto a tu oreja.

use super::brain::{Act, Nature, Star};
use super::kit::*;
use super::rig::*;
use super::{Pet, pet, shines, temper};
use crate::craft::{P2, Plane};
use crate::model::{Bone, Face, Model, Paint, Spot, V3};
use crate::paint::{CLEAR, GOLD, Ramp, brush, lit, rgb};

const RAVEN: Ramp = Ramp([0x0B0F19, 0x121827, 0x1A2339, 0x232E4A, 0x31405F, 0x5F77A6]);
const BEAK: Ramp = Ramp([0x232B3A, 0x37435A, 0x52617C, 0x74869F, 0xA0B2C8, 0xD8E3EE]);
const TALON: Ramp = Ramp([0x2B2E37, 0x41454F, 0x5B606B, 0x7B818C, 0xA4A9B2, 0xE4E7EB]);

const CROW: Beast = Beast {
    core: [0.0, 6.2],
    waist: [-2.0, 6.2],
    hind: [-0.2, 4.6],
    wide: [1.45, 1.45],
    back: [1.7, 1.8],
    ankle: 1.1,
    belly: 2.2,
    neck: [[2.4, 7.4], [3.0, 8.2], [3.5, 9.0], [3.9, 9.7]],
    jaw: [6.2, 10.2],
    tail: [-0.2, 1.3],
    link: 1.6,
    size: 0.62,
    ..PLAIN
};

/// Una pluma: el raquis claro, las barbas a manchas y la punta más oscura.
fn quill(seed: u32, light: f32) -> Paint {
    brush(move |s| RAVEN.at(tone(s, seed, 0.75) + light))
}
/// Pluma larga del ala, con el filo de delante claro.
fn vane(seed: u32, light: f32) -> Paint {
    brush(move |s| {
        let edge = if matches!(s.face, Face::North | Face::South) && s.w > 8 && s.y < 1 { 0.2 } else { 0.0 };
        RAVEN.at(tone(s, seed, 0.2) + light + edge)
    })
}

/// Hacia dónde apunta una pluma del ala, contando desde atrás hacia fuera.
fn along(from: P2, angle: f32, long: f32) -> P2 {
    let (s, c) = angle.to_radians().sin_cos();
    [from[0] + s * long, from[1] - c * long]
}

/// El ala abierta: brazo, antebrazo y mano, cada uno con sus plumas en tres
/// capas. Se abre y se cierra creciendo desde el hombro.
fn open_wing(m: &mut Model, k: f32, at: V3) {
    let side = if k > 0.0 { "I" } else { "D" };
    let [arm, flat] = shoulder(m, k, "petCuerpo", at, true);
    of(m, &arm).scales(format!("math.clamp({} * 1.7 - 0.12, 0, 1)", q(OPEN)));
    let plane = Plane { at, side: k };
    let (elbow, wrist): (P2, P2) = ([3.6, 0.9], [7.4, 0.2]);
    let mut names = vec![flat];
    for (i, joint) in [elbow, wrist].into_iter().enumerate() {
        let name = format!("petVela{}{side}", i + 1);
        let (a, b) = [(0.6, 0.35), (0.35, 0.75)][i];
        m.bone(&name, &names[i], plane.point([joint[0], 0.0])).rotates("", format!("({} * {a:.2} + {} * {b:.2}) * {:.0}", q(WING + 5), q(WING + 6), -k), "");
        names.push(name);
    }
    let bone = |s: u32| quill(s, 0.1);
    // Cada hueso: su barra, y las plumas largas, medianas y cortas.
    let long: [&[(P2, f32, f32, f32)]; 3] = [
        &[([0.5, 0.4], -7.0, 4.6, 1.5), ([1.6, 0.6], -4.0, 5.2, 1.5), ([2.7, 0.7], -1.0, 5.7, 1.5)],
        &[([3.8, 0.7], 1.0, 6.0, 1.45), ([4.8, 0.6], 3.0, 6.3, 1.45), ([5.8, 0.5], 6.0, 6.6, 1.45), ([6.8, 0.3], 9.0, 6.9, 1.4)],
        &[([7.5, 0.1], 13.0, 7.6, 1.35), ([8.2, 0.0], 21.0, 8.1, 1.3), ([8.9, -0.2], 31.0, 8.2, 1.25), ([9.6, -0.5], 42.0, 7.8, 1.2), ([10.2, -0.9], 54.0, 7.0, 1.1), ([10.6, -1.3], 67.0, 5.8, 1.0)],
    ];
    for (i, (from, to, wide)) in [([-0.4, 0.2], elbow, 1.5), (elbow, wrist, 1.3), (wrist, [10.9, -1.3], 1.0)].into_iter().enumerate() {
        let b = of(m, &names[i]);
        plane.bar(b, from, to, wide, 1.0 - i as f32 * 0.18, 0.1, 0.35, &bone(71 + i as u32));
        for (j, &(p, angle, far, w)) in long[i].iter().enumerate() {
            let n = (i * 4 + j) as u32;
            let z = -0.34 + (n % 2) as f32 * 0.14 - i as f32 * 0.02;
            let light = if n % 2 == 0 { -0.03 } else { 0.05 };
            let end = along(p, angle, far);
            plane.bar(b, p, end, w, 0.26, z, 0.0, &vane(81 + n, light));
            // La punta, más estrecha: el borde del ala queda mellado.
            if i > 0 {
                plane.bar(b, end, along(end, angle + 3.0, 1.0), w * 0.6, 0.22, z, 0.1, &vane(81 + n, light - 0.12));
            }
        }
        // Dos capas de plumas cortas por encima.
        let rows = [3, 4, 4][i];
        for j in 0..rows {
            let u = (j as f32 + 0.35) / rows as f32;
            let p = [from[0].max(0.2) + (to[0] - from[0].max(0.2)) * u, from[1] + (to[1] - from[1]) * u + 0.2];
            let angle = [[-4.0, -2.0, 0.0, 0.0], [2.0, 4.0, 6.0, 8.0], [14.0, 26.0, 40.0, 56.0]][i][j];
            let far = [2.9, 3.4, 3.7][i];
            plane.bar(b, p, along(p, angle, far), 1.45, 0.3, 0.02 + (j % 2) as f32 * 0.1, 0.0, &vane(101 + j as u32 + i as u32 * 5, if j % 2 == 0 { 0.1 } else { 0.16 }));
            if i < 2 {
                plane.bar(b, p, along(p, angle, 1.7), 1.4, 0.3, 0.26 + (j % 2) as f32 * 0.08, 0.0, &vane(121 + j as u32 + i as u32 * 5, 0.24));
            }
        }
    }
}

/// Plegada sobre el costado: escudo de plumas y las largas cruzadas hacia la cola.
fn shut_wing(m: &mut Model, k: f32) {
    let side = if k > 0.0 { "I" } else { "D" };
    let name = format!("petPlegada{side}");
    m.bone(&name, "petCuerpo", [2.0 * k, 7.6, -1.4]).scales(format!("math.clamp(1.12 - {} * 2.2, 0, 1)", q(OPEN))).motion.rotation = [String::new(), String::new(), format!("math.clamp({}, 0, 0.5) * {:.0}", q(OPEN), 60.0 * k)];
    let c = of(m, &name);
    let mut put = |at: V3, size: V3, turn: V3, seed: u32, light: f32| tilted(c, flip(at, k), size, [turn[0], turn[1] * k, turn[2] * k], &quill(seed, light));
    put([2.5, 7.5, -2.3], [0.9, 3.0, 2.8], [0.0, 6.0, -9.0], 131, 0.12);
    put([2.65, 7.1, 0.0], [0.8, 3.1, 3.2], [-4.0, 2.0, -7.0], 133, 0.04);
    for i in 0..3 {
        let f = i as f32;
        put([2.95 - f * 0.12, 7.75 - f * 1.05, 0.5 + f * 0.35], [0.45, 1.35, 3.8], [-7.0 - f * 3.0, -2.0, -7.0], 135 + i, 0.16 - f * 0.07);
    }
    for i in 0..4 {
        let f = i as f32;
        put([2.55 - f * 0.22, 7.35 - f * 0.55, 3.9 + f * 0.25], [0.4, 1.25, 6.2 - f * 0.5], [-8.0 - f * 2.0, -9.0, -5.0], 141 + i, 0.03 - f * 0.05);
    }
}

fn crow() -> Model {
    let mut m = skeleton(&Beast { link: 0.0, ..CROW });
    // Posado gira contigo: cuelga de tu cabeza, no del aire.
    let on = |axis: &str| format!("query.target_{axis}_rotation * {}", q(SEAT));
    m.bone("petPercha", "", [0.0, 24.0, 0.0]).rotates(on("x"), on("y"), "");
    let perch = m.bones.pop().unwrap();
    m.bones.insert(0, perch);
    of(&mut m, "lexPet").parent = "petPercha".into();

    // --- cuerpo: un huevo echado hacia delante, cubierto de tejas de plumas ---
    let c = of(&mut m, "petCuerpo");
    c.block([0.0, 6.3, -0.8], [4.6, 4.4, 5.0], &quill(11, 0.0));
    tilted(c, [0.0, 5.9, -3.1], [3.9, 3.9, 2.2], [-14.0, 0.0, 0.0], &quill(12, -0.03));
    c.block([0.0, 4.0, -0.9], [3.4, 1.0, 4.4], &quill(13, -0.1));
    c.block([0.0, 8.5, -1.0], [3.4, 0.9, 4.2], &quill(14, 0.06));
    for i in 0..3 {
        let f = i as f32;
        pair(c, [1.05, 8.95 - f * 0.12, -2.8 + f * 1.65], [2.2, 0.5, 2.7], [10.0, 5.0, -13.0], &quill(21 + i, 0.04 + f * 0.05));
        c.block([0.0, 9.2 - f * 0.12, -2.2 + f * 1.65], [1.2, 0.5, 2.3], &quill(24 + i, 0.14)).spun([0.0, 9.2 - f * 0.12, -2.2 + f * 1.65], [10.0, 0.0, 0.0]);
    }
    // El pecho, erizado: las puntas salen hacia fuera.
    for (n, (x, y, turn, light)) in [(0.0, 7.5, 0.0, 0.14), (1.35, 7.3, -22.0, 0.08), (-1.35, 7.3, 22.0, 0.08), (0.72, 5.9, -9.0, 0.05), (-0.72, 5.9, 9.0, 0.1), (0.0, 4.6, 0.0, 0.02), (1.5, 5.0, -24.0, 0.0), (-1.5, 5.0, 24.0, 0.0)].into_iter().enumerate() {
        tilted(c, [x, y, -4.25 + x.abs() * 0.25], [1.4, 2.2, 0.55], [-19.0, turn, 0.0], &quill(31 + n as u32, light));
    }
    let c = of(&mut m, "petLomo");
    tilted(c, [0.0, 6.4, 2.6], [3.8, 3.6, 3.4], [7.0, 0.0, 0.0], &quill(15, 0.0));
    tilted(c, [0.0, 6.3, 4.6], [2.7, 2.4, 2.2], [12.0, 0.0, 0.0], &quill(16, -0.04));
    pair(c, [0.95, 8.3, 2.7], [2.0, 0.5, 2.8], [8.0, 6.0, -12.0], &quill(17, 0.08));
    tilted(c, [0.0, 8.0, 4.4], [1.9, 0.45, 2.4], [5.0, 0.0, 0.0], &quill(18, 0.14));
    // La cola: cinco plumas en abanico, montadas.
    for i in 0..5 {
        let a = i as f32 - 2.0;
        let name = format!("petPluma{i}");
        m.bone(&name, "petLomo", [a * 0.42, 6.9, 4.8]).rotates("", format!("{} * {:.1}", q(FAN), a * 13.0), "");
        let c = of(&mut m, &name);
        let (long, y) = (5.8 - a.abs() * 0.75, 6.95 - a.abs() * 0.16);
        c.block([a * 0.42, y, 4.4 + long / 2.0], [1.45, 0.35, long], &quill(41 + i as u32, if i % 2 == 0 { 0.02 } else { 0.09 }));
        c.block([a * 0.42, y, 4.4 + long + 0.4], [0.8, 0.3, 1.0], &quill(47 + i as u32, -0.08));
    }

    // --- cuello con golilla ---
    for i in 0..3 {
        let p = mid(CROW.neck[i]);
        let f = i as f32;
        let c = of(&mut m, &format!("petCuello{i}"));
        c.block([0.0, p[1] + 0.3, p[2] - 0.1], [3.5 - f * 0.15, 2.3, 3.4], &quill(51 + i as u32, 0.0));
        tilted(c, [0.0, p[1] + 1.6, p[2] + 1.4], [2.5, 0.5, 2.3], [24.0, 0.0, 0.0], &quill(54 + i as u32, 0.12));
        pair(c, [1.8, p[1] - 0.1, p[2] + 0.3], [0.5, 2.3, 2.0], [-14.0, 16.0, 7.0], &quill(57 + i as u32, 0.07));
        if i < 2 {
            pair(c, [0.75, p[1] - 0.9, p[2] - 1.85], [1.2, 2.1, 0.5], [-27.0, -12.0, 0.0], &quill(61 + i as u32, 0.1));
        }
    }
    // --- cabeza ---
    let c = of(&mut m, "petCabeza");
    c.block([0.0, 11.3, -4.6], [3.9, 3.5, 4.2], &quill(65, 0.0));
    c.block([0.0, 11.1, -7.0], [3.0, 2.6, 1.3], &quill(66, 0.03));
    tilted(c, [0.0, 13.15, -4.7], [3.0, 0.8, 3.8], [5.0, 0.0, 0.0], &quill(67, 0.12));
    pair(c, [1.95, 10.5, -3.6], [0.5, 2.2, 2.6], [-10.0, 12.0, 0.0], &quill(68, 0.08));
    // La ceja, que le da mala cara.
    pair(c, [1.72, 12.85, -6.1], [1.1, 0.55, 2.7], [9.0, -8.0, -15.0], &quill(69, 0.2));
    // Cresta de puntas hacia atrás.
    for (x, y, z, long) in [(0.0, 13.4, -4.6, 1.15), (0.85, 13.2, -3.8, 0.95), (-0.85, 13.2, -3.8, 0.95), (0.0, 13.0, -3.0, 0.9), (1.25, 12.5, -2.9, 0.8), (-1.25, 12.5, -2.9, 0.8)] {
        chain(c, &[[x, y, z], [x * 1.15, y + 0.8 * long, z + 1.5 * long], [x * 1.3, y + 1.0 * long, z + 3.0 * long]], [1.0, 0.55], [0.5, 0.35], &quill(70, 0.15));
    }

    // --- el pico: largo, claro y ganchudo ---
    let horny = |from: f32, seed: u32| {
        brush(move |s: &Spot| {
            let t = ((from - s.at[2]) / 6.0).clamp(0.0, 1.0);
            BEAK.at(tone(s, seed, 0.5) + 0.02 + t * 0.3)
        })
    };
    let beak = horny(-7.4, 72);
    tilted(c, [0.0, 11.25, -8.3], [2.2, 1.6, 2.5], [6.0, 0.0, 0.0], &beak);
    tilted(c, [0.0, 10.95, -10.2], [1.7, 1.35, 2.4], [12.0, 0.0, 0.0], &beak);
    tilted(c, [0.0, 10.35, -11.9], [1.2, 1.15, 1.9], [27.0, 0.0, 0.0], &beak);
    tilted(c, [0.0, 9.6, -12.65], [0.7, 1.1, 0.8], [40.0, 0.0, 0.0], &beak);
    // Las cerdas que tapan la nariz.
    tilted(c, [0.0, 12.15, -7.9], [1.6, 0.5, 2.2], [13.0, 0.0, 0.0], &quill(73, 0.16));
    pair(c, [0.95, 11.6, -7.9], [0.5, 0.9, 1.9], [10.0, 0.0, 0.0], &quill(74, 0.08));
    let fel = brush(|s| lit(if s.x % 5 == 0 { 0x8CFFB0 } else { 0x2FE45F }));
    c.block([0.0, 10.42, -9.0], [1.86, 0.26, 3.9], &fel);
    // Ojos verdes a los lados, con cerco negro.
    let look = brush(|s| {
        let (x, y) = (s.x * 6 / s.w.max(1), s.y * 6 / s.h.max(1));
        if s.w <= 2 {
            return lit(0x2FE45F);
        }
        // Verde entero, con el brillo en la esquina de arriba y sombra abajo.
        let ahead = if s.face == Face::East { x } else { 5 - x };
        if y == 0 || y == 5 || x == 0 || x == 5 { rgb(0x06080D) } else if y == 1 && ahead > 2 { lit(0xD6FFE2) } else if y == 4 { lit(0x18A843) } else { lit(0x2FE45F) }
    });
    stare(&mut m, "", [1.98, 11.75, -5.9], [0.44, 1.8, 1.8], [0.0; 3], &look, &quill(75, 0.05));
    let c = of(&mut m, "petBoca");
    tilted(c, [0.0, 9.98, -8.4], [1.7, 0.7, 2.8], [3.0, 0.0, 0.0], &beak);
    tilted(c, [0.0, 9.95, -10.3], [1.15, 0.55, 1.7], [0.0, 0.0, 0.0], &beak);

    // --- patas: calzones de pluma y garras ---
    let scale = |seed: u32| slab_by(TALON, seed, 0.4, 0.0);
    let nail = slab_by(TALON, 80, 0.3, 0.3);
    for (name, k) in [("TI", 1.0), ("TD", -1.0)] {
        let [hip, knee, heel, _] = ["petMuslo", "petPata", "petPie", "petDedos"].map(|n| joint(&m, &format!("{n}{name}")));
        let c = of(&mut m, &format!("petMuslo{name}"));
        c.block([hip[0], hip[1] - 0.4, hip[2]], [1.8, 2.6, 2.2], &quill(76, 0.0));
        tilted(c, [hip[0] + 0.75 * k, hip[1] - 0.9, hip[2] + 0.2], [0.5, 2.6, 1.9], [0.0, 0.0, 7.0 * k], &quill(77, 0.1));
        of(&mut m, &format!("petPata{name}")).block([knee[0], knee[1] - 0.9, knee[2]], [0.8, 2.1, 0.8], &scale(78));
        let floor = heel[1] - CROW.ankle;
        let c = of(&mut m, &format!("petPie{name}"));
        c.block([heel[0], floor + 0.65, heel[2]], [0.9, 1.3, 0.9], &scale(79));
        c.block([heel[0], floor + 0.25, heel[2] + 1.0], [0.55, 0.5, 1.4], &scale(79));
        c.block([heel[0], floor + 0.3, heel[2] + 1.8], [0.4, 0.6, 0.5], &nail);
        let c = of(&mut m, &format!("petDedos{name}"));
        for a in [-28.0, 0.0, 28.0f32] {
            let (s, co) = a.to_radians().sin_cos();
            bar(c, [heel[0], floor + 0.25, heel[2] - 0.3], [heel[0] - s * 1.9, floor + 0.25, heel[2] - 0.3 - co * 1.9], 0.6, 0.5, 0.0, &scale(79));
            c.block([heel[0] - s * 2.2, floor + 0.3, heel[2] - 0.3 - co * 2.2], [0.42, 0.6, 0.6], &nail);
        }
    }
    for k in [1.0, -1.0] {
        open_wing(&mut m, k, [1.9 * k, 8.1, -2.2]);
        shut_wing(&mut m, k);
    }

    // --- el grillete roto de una pata y, en la otra, la cadena con el reloj ---
    let gold = |seed: u32| slab_by(GOLD, seed, 0.6, 0.12);
    let p = joint(&m, "petPataTD");
    of(&mut m, "petPataTD").block([p[0], p[1] - 1.2, p[2]], [1.25, 0.7, 1.25], &gold(83));
    m.bone("petRota", "petPataTD", [p[0] - 0.75, p[1] - 1.3, p[2]]).rotates("math.sin(query.life_time * 210) * 16", "", "math.sin(query.life_time * 170) * 14 - 8");
    let c = of(&mut m, "petRota");
    for i in 0..2 {
        c.block([p[0] - 0.75, p[1] - 1.8 - i as f32 * 0.95, p[2]], [if i == 0 { 0.75 } else { 0.3 }, 1.1, if i == 0 { 0.3 } else { 0.75 }], &gold(84));
    }
    let foot = joint(&m, "petPieTI");
    let at = [foot[0], CROW.tail[1], -CROW.tail[0]];
    of(&mut m, "petPataTI").block([foot[0], foot[1] + 0.55, foot[2]], [1.25, 0.7, 1.25], &gold(85));
    // El grillete deshace lo que se inclinan la pata y tu cabeza: cuelga derecha.
    let tipped = [BODY_P, REAR_P, LEG + 8, LEG + 9, LEG + 10].map(q).join(" + ");
    m.bone("petGrillete", "petPieTI", at).rotates(format!("-({tipped}) - {}", on("x")), "", "");
    m.bone("petEslabon", "petGrillete", at).rotates("", format!("90 - {} * 90", q(SEAT)), "");
    let names = hanging(&mut m, "petCadena", "petEslabon", at, CROW.link, WHISKERS, 1.0);
    // Al mirar la hora recoge la cadena: se encoge, y el reloj no.
    of(&mut m, &names[0]).scales(q(REEL));
    for (i, n) in names.iter().enumerate() {
        let y = at[1] - CROW.link * (i as f32 + 0.5);
        let c = of(&mut m, n);
        let flat = i % 2 == 0;
        c.block([at[0], y, at[2]], [if flat { 0.95 } else { 0.34 }, CROW.link + 0.35, if flat { 0.34 } else { 0.95 }], &gold(86));
    }
    let end = [at[0], at[1] - CROW.link * WHISKERS as f32, at[2]];
    m.bone("petEslabonB", &names[WHISKERS - 1], end).scales(format!("1 / math.max({}, 0.1)", q(REEL))).rotation = [0.0, -90.0, 0.0];
    watch(&mut m, "petEslabonB", [end[0], end[1] - 3.4, end[2]]);
    m
}

/// El reloj de bolsillo: caja de ocho lados, dos esferas y las agujas a la hora
/// del mundo.
fn watch(m: &mut Model, parent: &str, at: V3) {
    let r = 3.0;
    m.bone("petReloj", parent, [at[0], at[1] + r, at[2]]).rotates("", format!("math.sin(query.life_time * 63) * (24 - {0} * 14) + {0} * 34", q(SEAT)), "");
    let gold = slab_by(GOLD, 91, 0.5, 0.12);
    let c = of(m, "petReloj");
    // La corona y la anilla de la que cuelga.
    c.block([at[0], at[1] + r + 0.25, at[2]], [1.3, 0.8, 1.0], &gold);
    for (x, y, w, h) in [(-0.62, 1.05, 0.36, 1.1), (0.62, 1.05, 0.36, 1.1), (0.0, 1.5, 1.5, 0.36)] {
        c.block([at[0] + x, at[1] + r + y - 0.35, at[2]], [w, h, 0.36], &gold);
    }
    let n = 14.0;
    let px = r * 2.0 / n;
    Plane { at, side: 1.0 }.plate(c, [-r, -r], [r, r], 0.0, 1.1, n / (r * 2.0), move |p, _| {
        let (x, y) = (p[0].abs(), p[1].abs());
        let far = x.max(y).max((x + y) * 0.74);
        if far > r { return CLEAR }
        if far > r * 0.84 { return GOLD.at(0.34 + (p[1] - p[0]) * 0.055) }
        if far > r * 0.66 { return GOLD.at(0.66 + (p[1] - p[0]) * 0.055) }
        // Las horas: cuatro marcas gordas y ocho puntos.
        let (thin, wide) = (x.min(y), x.max(y));
        if wide > r * 0.48 && thin < px * 0.9 { return rgb(0x3A2E20) }
        if wide > r * 0.42 && (px * 1.4..px * 2.6).contains(&thin) { return rgb(0xA99B80) }
        if p[1] - p[0] < -1.4 { lit(0xD9CFB8) } else { lit(0xF6F0DF) }
    });
    for (name, turns, long, w) in [("petHoras", 720.0, 1.15, 0.62), ("petMinutos", 8640.0, 1.75, 0.46)] {
        m.bone(name, "petReloj", at).rotates("", "", format!("query.time_of_day * {turns:.0}"));
        let c = of(m, name);
        for z in [0.62, -0.62] {
            c.block([at[0], at[1] + long / 2.0 - 0.15, at[2] + z], [w, long + 0.3, 0.14], &dot(rgb(0x0B0B10)));
        }
    }
    of(m, "petReloj").block(at, [0.7, 0.7, 1.45], &gold);
    // Un destello en el canto cuando lo mira.
    let spark = [at[0] - 1.9, at[1] + 1.9, at[2] - 0.8];
    m.bone("petDestello", "petReloj", spark).rotates("", "", "query.life_time * 90").scales(q(STAR)).glows();
    glint(of(m, "petDestello"), spark, 2.4);
}
/// Una estrella de cuatro puntas a píxel gordo.
fn glint(b: &mut Bone, at: V3, far: f32) {
    Plane { at, side: 1.0 }.sheet(b, [-far, -far], [far, far], 0.0, move |p, _| {
        let (x, y) = (fat(p[0]) + 0.25, fat(p[1]) + 0.25);
        let (x, y) = (x.abs(), y.abs());
        let v = x.min(y) * 5.0 + x.max(y);
        if v > far { CLEAR } else if v < far * 0.45 { lit(0xFFFFFF) } else { lit(0xFFEFA0) }
    });
}

const PERCH: &[(Act, f32)] = &[(Act::Clock, 2.0), (Act::Preen, 1.2), (Act::Roar, 1.3), (Act::Shake, 0.8), (Act::Flutter, 0.8), (Act::Peck, 0.9)];

pub static ALL: [Pet; 1] = [pet("pet-crow", "Cuervo del Reloj", shines(temper(Nature::Percher, PERCH, 0.98, 1.5, 0.39), Star::Perch, 13.0), Rig::Bird(CROW), crow)];
