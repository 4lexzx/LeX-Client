//! Lo que no es de este mundo: el vacío, la magia, el espacio y el código.

use super::*;
use std::f32::consts::TAU;

/// De cara a quien mira; nadando, a quien viene detrás.
fn facing(g: usize) -> [M; 2] {
    let swim = share(4, g);
    [var("mx") * (1.0 - &swim) - &swim * 90.0, var("my") * (1.0 - &swim)]
}
fn polar_at(s: &Spot) -> (f32, f32) {
    let (x, z) = (s.at[0], s.at[2]);
    ((x * x + z * z).sqrt(), z.atan2(x) / TAU + 0.5)
}

// --- vacío ---

const ABYSS: Ramp = Ramp([0x22063F, 0x4A0F8C, 0x8425DC, 0xB956FF, 0xE6B0FF, 0xFFFFFF]);

/// Vacío: tres agujeros negros te rondan y se tragan lo que encuentran. Cada
/// cierto tiempo se juntan en uno sobre tu cabeza, que lo aspira todo y revienta.
/// Agachado se abre uno bajo tus pies; corriendo te siguen en fila.
pub fn void() -> Model {
    let c = go();
    let (join, blast) = (own(1), own(2));
    let mut m = around(4.8, vec![
        (1, arc(&c, 0.03, 0.26, 0.56, 0.62) * now()),
        (2, rise(&c, 0.57, 0.8) * now()),
        turning(0, [42.0, 60.0, 190.0, 80.0, 60.0], &join * 300.0),
    ]);
    // El hoyo: negro del todo, con la luz doblada alrededor.
    let pit = brush(|s| {
        let (x, y) = (s.at[0], s.at[1]);
        let far = (x * x + y * y).sqrt();
        let turn = y.atan2(x) / TAU + 0.5;
        let n = loopy(far * 0.8, turn * 10.0 + s.time * 5.0, 10, 3);
        match far {
            f if f < 3.4 => lit(0x000000),
            f if f < 3.8 => lit(0xFFFFFF),
            f if f < 4.2 => ABYSS.glow(0.76),
            f if f < 4.6 + n * 0.5 => ABYSS.glow(0.5),
            f if f < 5.1 + n * 0.8 => ABYSS.glow(0.26),
            f if f < 5.6 + n * 1.5 && n > 0.42 => ABYSS.glow(0.08),
            _ => CLEAR,
        }
    });
    // El disco de lo que está cayendo: cuatro brazos que dan un cuarto de vuelta.
    let disc = brush(|s| {
        let (far, turn) = polar_at(s);
        if !(3.0..9.6).contains(&far) { return CLEAR; }
        let arms = ((turn * 4.0 + far * 0.24 - s.time) * TAU).sin() * 0.5 + 0.5;
        let fine = loopy(far * 1.4, turn * 16.0 - s.time * 4.0, 16, 8);
        let heat = 1.18 - (far - 3.0) / 6.6 * 1.1 + (arms - 0.5) * 0.55 + (fine - 0.5) * 0.4;
        if heat < 0.3 { CLEAR } else { ABYSS.glow(heat - 0.14) }
    });
    let shard = brush(|s| if s.face.side() && (s.x == 0 || s.y == 0) { ABYSS.glow(0.7) } else { rgb(0x0A0414) });
    for i in 0..3usize {
        let (f, g) = (i as f32, i % 3);
        let a = own(0) + f * 120.0;
        let bob = drift(63.0, f * 101.0);
        let first = if i == 0 { 1.0 } else { 0.0 };
        let tall = [22.5, 11.0, 28.0][i];
        let flat = own(0) + f * 180.0;
        let at = spot(
            g,
            [
                ring(&a, 13.6 * (1.0 - &join) + &bob * 0.8, (tall + &bob * 2.0) * (1.0 - &join) + &join * 41.0),
                p!(sin(life() * 130.0 + f * 100.0) * 1.6 + [8.6, -8.0, 6.4][i], 25.0 - f * 7.0 + &bob, 6.0 + f * 5.0),
                ring(&a, 13.0 + burst() * 5.0, 7.0 + f * 10.0 + falling() * 6.0),
                if i == 0 { p!(0.0, 0.5, 0.0) } else { ring(&flat, 10.6, 6.0 + &bob * 1.4) },
                p!((f - 1.0) * 5.8, 24.0 - (f - 1.0).abs() * 7.0, 3.2 + first * 1.4),
            ],
        );
        // Al juntarse queda uno solo.
        let gone = if i == 0 { 0.86 + &join * 0.72 } else { 0.86 - rise(&join, 0.7, 1.0) * 0.86 };
        let size = form(g, [gone, M::N(0.8 - f * 0.1), 0.86 + burst() * 0.25, M::N(if i == 0 { 1.42 } else { 0.62 }), M::N(0.44)]);
        let name = format!("auVacio{i}");
        piece(&mut m, &name, at, p!(0.0, 0.0, 0.0), size);
        let [x, y] = facing(g);
        // Bajo los pies está tumbado.
        let lying = share(3, g) * first;
        let b = m.bone(&format!("auHoyo{i}"), &name, [0.0; 3]);
        b.rotates(x * (1.0 - &lying) + &lying * 90.0, y * (1.0 - &lying), "");
        card(b, [0.0; 3], 14.0, 14.0, &pit);
        let b = m.bone(&format!("auDisco{i}"), &name, [0.0; 3]);
        let tilt = 1.0 - &lying;
        b.rotates((20.0 + sin(life() * 40.0 + f * 80.0) * 14.0) * &tilt - share(4, g) * 60.0, "", (f * 14.0 - 12.0 + sin(life() * 33.0 + f * 50.0) * 10.0) * &tilt);
        floor_card(b, [0.0, 0.05, 0.0], 20.0, &disc);
        // Lo que se traga: cae en espiral, cada vez más deprisa.
        for j in 0..4usize {
            let h = (i * 4 + j) as f32;
            let t = rest(life() * (0.3 + (j % 3) as f32 * 0.06) + h * 0.37, 1.0);
            let far = (1.0 - &t * &t) * (9.0 + (j % 2) as f32 * 3.0);
            let a = h * 83.0 + &t * &t * 520.0;
            let [x, y, z] = ring(&a, &far, &far * (0.55 - (j % 3) as f32 * 0.42));
            let b = m.bone(&format!("auTrozo{i}{j}"), &name, [0.0; 3]);
            b.moves(x, y, z).rotates(life() * 170.0 + h * 40.0, life() * 130.0, "").scales(sin(&t * 180.0) * 0.6 + 0.4);
            b.block([0.0; 3], [1.7 - (j % 2) as f32 * 0.5; 3], &shard);
        }
    }
    // Y revienta.
    let wave = brush(|s| {
        let (far, turn) = polar_at(s);
        let n = loopy(far, turn * 20.0, 20, 6);
        let edge = 14.6 - far + (n - 0.5) * 1.6;
        match edge {
            e if e < 0.0 => CLEAR,
            e if e < 0.7 => lit(0xFFFFFF),
            e if e < 1.6 => ABYSS.glow(0.72),
            e if e < 2.6 => ABYSS.glow(0.4),
            e if e < 4.2 && n > 0.5 => ABYSS.glow(0.15),
            _ => CLEAR,
        }
    });
    let b = piece(&mut m, "auOnda", p!(0.0, 41.0 - &blast * 24.0, 0.0), p!(0.0, life() * 90.0, 0.0), &blast * (1.0 - floor(&blast * 0.999 + 0.02)) * 1.5);
    floor_card(b, [0.0; 3], 31.0, &wave);
    m
}

// --- runas ---

const AMBER: Ramp = Ramp([0x5A2A06, 0x9C5208, 0xE08A12, 0xFFC03A, 0xFFE68A, 0xFFFBE2]);
const SLATE: Ramp = Ramp([0x0B0D13, 0x161A24, 0x232A38, 0x343E50, 0x4C596E, 0x748299]);

const SIGNS: [[&str; 7]; 8] = [
    ["#...#", "##.##", "#.#.#", "##.##", "#...#", "#...#", "#...#"],
    ["..#..", ".###.", "#.#.#", "..#..", "..#..", "..#..", "..#.."],
    ["#.#.#", "#.#.#", ".###.", "..#..", "..#..", "..#..", "..#.."],
    ["..#..", ".#.#.", "#...#", ".#.#.", "..#..", ".#.#.", "#...#"],
    ["#...#", "##.##", "#.#.#", "#.#.#", "#.#.#", "##.##", "#...#"],
    ["#..#.", "#.#.#", "##.#.", "#.#..", "##...", "#....", "#...."],
    ["..##.", ".#...", "#....", "#####", "....#", "...#.", ".##.."],
    ["###..", "#..#.", "#..#.", "###..", "##...", "#.#..", "#..##"],
];
fn sign(n: usize, x: i32, y: i32) -> bool {
    (0..5).contains(&x) && (0..7).contains(&y) && SIGNS[n % 8][y as usize].as_bytes()[x as usize] == b'#'
}

/// Runas: un círculo mágico gira en el suelo y ocho losas con su runa te rondan.
/// Cada cierto tiempo un aro sube y baja por tu cuerpo y las losas arden. Al
/// agacharte se cierran como un muro; al saltar, el círculo te hace de suelo.
pub fn runes() -> Model {
    let c = go();
    let (scan, flare) = (own(1), own(2));
    let mut m = around(4.8, vec![
        (1, arc(&c, 0.08, 0.44, 0.52, 0.9)),
        (2, arc(&c, 0.04, 0.16, 0.82, 0.96)),
        turning(0, [30.0, 40.0, 120.0, 16.0, 40.0], &flare * 70.0),
    ]);
    // El círculo de fuera: dos aros y las runas entre ellos.
    let outer = brush(|s| {
        let (far, turn) = polar_at(s);
        let spin = turn * 16.0;
        let n = spin.floor() as usize;
        let (gx, gy) = (((spin.fract() - 0.5) * TAU * 11.6 / 16.0 / 0.42 + 2.5).floor() as i32, ((13.1 - far) / 0.42).floor() as i32);
        let hot = ((s.time - turn).rem_euclid(1.0) * 1.3).min(1.0);
        if (far - 14.3).abs() < 0.36 || (far - 9.6).abs() < 0.22 {
            AMBER.glow(0.96 - hot * 0.42)
        } else if (far - 13.7).abs() < 0.16 {
            AMBER.glow(0.34)
        } else if sign(n * 3 + 1, gx, gy) {
            AMBER.glow(1.0 - hot * 0.5)
        } else {
            CLEAR
        }
    });
    // Y el de dentro, que gira al revés: dos triángulos cruzados.
    let inner = brush(|s| {
        let (far, turn) = polar_at(s);
        let deg = turn * 360.0;
        let tri = |from: f32| {
            let t = (deg - from).rem_euclid(120.0) - 60.0;
            (far * t.to_radians().cos() - 4.5).abs()
        };
        let node = (0..6).map(|k| { let a = (k as f32 * 60.0 + 180.0).to_radians(); ((s.at[0] - a.cos() * 9.0).powi(2) + (s.at[2] - a.sin() * 9.0).powi(2)).sqrt() }).fold(9.0f32, f32::min);
        if node < 1.45 { return if node > 0.9 { AMBER.glow(0.95) } else if node < 0.45 { lit(0xFFFFFF) } else { CLEAR }; }
        if far < 9.0 && (tri(0.0) < 0.24 || tri(60.0) < 0.24) { AMBER.glow(0.72) } else if (far - 4.2).abs() < 0.2 { AMBER.glow(0.5) } else { CLEAR }
    });
    let hold = [
        spot(0, [p!(0.0, 0.4, 0.0), p!(0.0, 13.0, 3.0), p!(0.0, -0.6 - burst() * 1.5, 0.0), p!(0.0, 0.4, 0.0), p!(0.0, 20.0, 0.0)]),
        [by(0, [0.0, -38.0, 0.0, 0.0, 0.0]), M::N(0.0), sin(life() * 60.0) * by(0, [0.0, 7.0, 4.0, 0.0, 3.0])],
    ];
    let [at, turn] = hold;
    piece(&mut m, "auSello", at, turn, form(0, [1.0 + &flare * 0.08, M::N(0.62), 0.9 + burst() * 0.4, M::N(0.8), M::N(0.42)]));
    let b = m.bone("auSelloA", "auSello", [0.0; 3]);
    b.rotates("", own(0) * -1.0, "");
    floor_card(b, [0.0; 3], 30.0, &outer);
    let b = m.bone("auSelloB", "auSello", [0.0; 3]);
    b.rotates("", own(0) * 1.7, "").moves("", "0.12", "");
    floor_card(b, [0.0; 3], 22.0, &inner);
    // Las losas.
    for i in 0..8usize {
        let (f, g) = (i as f32, i % 3);
        let k = if i % 2 == 0 { 1.0 } else { -1.0 };
        let j = (i / 2) as f32;
        let a = own(0) + f * 45.0;
        let bob = sin(life() * 88.0 + f * 135.0);
        let slab = brush(move |s| {
            let big = s.h > 20 && s.w > 12 && (s.face == Face::North || s.face == Face::South);
            if big {
                let (gx, gy) = ((s.x - (s.w - 10) / 2).div_euclid(2), (s.y - (s.h - 14) / 2).div_euclid(2));
                // Mal encajadas, que son de piedra: el hueco del grabado, y la luz.
                if sign(i, gx, gy) { return AMBER.glow(0.74 + ((s.time + f * 0.13) * TAU).sin() * 0.24); }
                if sign(i, gx - 1, gy) || sign(i, gx, gy - 1) || sign(i, gx + 1, gy) || sign(i, gx, gy + 1) { return SLATE.at(0.05); }
            }
            let line = (cloud(s.at[0] * 0.8 + f * 7.0, s.at[1] * 0.8, 12) - 0.5).abs() < 0.022;
            SLATE.at(if line { 0.12 } else { 0.5 + bevel(s, 0.26) + (cloud(s.at[0] * 1.5, s.at[1] * 1.5 + f, 5) - 0.5) * 0.24 })
        });
        let at = spot(
            g,
            [
                ring(&a, 13.2 - &flare * 1.4, (17.0 + (i % 2) as f32 * 5.0) * (1.0 - &flare * 0.0) + &bob * 1.8),
                p!(k * (8.4 + j * 1.5), 25.5 - j * 6.0 + &bob * 0.6, 4.0 + j * 3.4),
                ring(&a, 11.0 + burst() * 6.0, 5.0 + (i % 2) as f32 * 9.0 + falling() * 5.0),
                ring(&a, 9.2, 5.6),
                p!(k * 6.2, 28.0 - j * 5.6, 1.5),
            ],
        );
        let yaw = face(g, [outward(&a), ahead(), outward(&a), outward(&a), ahead()]);
        let pitch = form(g, [&bob * 6.0, M::N(-16.0), &bob * 10.0 + 12.0, M::N(0.0), M::N(-90.0)]);
        let size = form(g, [1.0 + &flare * 0.16, M::N(0.82), M::N(1.0), M::N(1.36), M::N(0.56)]);
        // En lo suyo dan una vuelta sobre sí mismas, una detrás de otra.
        let spin = smooth(&((&c - 0.12 - f * 0.05) * 3.4)) * 360.0 * now();
        let b = piece(&mut m, &format!("auLosa{i}"), at, [pitch, yaw + spin, &bob * 4.0], size);
        b.block([0.0; 3], [4.4, 6.4, 0.9], &slab);
        b.block([0.9, 3.5, 0.0], [2.4, 0.9, 0.9], &slab);
        b.block([-1.0, -3.6, 0.0], [2.0, 1.0, 0.9], &slab);
    }
    // El aro que te recorre.
    let hoop = brush(|s| {
        let (far, turn) = polar_at(s);
        let tick = (turn * 32.0).fract() < 0.34;
        if (far - 10.4).abs() < 0.3 { lit(0xFFF7D0) } else if (far - 9.7).abs() < 0.28 { AMBER.glow(0.62) } else if tick && (8.4..9.4).contains(&far) { AMBER.glow(0.4) } else { CLEAR }
    });
    let b = piece(&mut m, "auAro", p!(0.0, &scan * 34.0 + 0.8, 0.0), p!(0.0, life() * 140.0, 0.0), &flare * now());
    floor_card(b, [0.0; 3], 22.0, &hoop);
    let b = m.bone("auAroB", "auAro", [0.0; 3]);
    b.rotates("", life() * -260.0, "").moves("", "-1.3", "").scales("0.86");
    floor_card(b, [0.0; 3], 22.0, &hoop);
    m
}

// --- galaxia ---

/// Una bola de cubos.
pub(super) fn globe(b: &mut Bone, r: f32, paint: &Paint) {
    b.block([0.0; 3], [r * 1.62; 3], paint);
    b.block([0.0; 3], [r * 2.04, r * 1.26, r * 1.26], paint);
    b.block([0.0; 3], [r * 1.26, r * 2.04, r * 1.26], paint);
    b.block([0.0; 3], [r * 1.26, r * 1.26, r * 2.04], paint);
}
fn world(kind: usize) -> Paint {
    brush(move |s| {
        let [x, y, z] = s.at;
        let n = cloud(x * 0.9 + z * 0.6 + kind as f32 * 9.0, y * 0.9 + z * 0.5, 4);
        let fine = cloud(x * 1.8 + z * 1.3, y * 1.8 - z, 7);
        match kind {
            // De lava.
            0 => if (n - 0.5).abs() < 0.075 { lit(0xFFB23A) } else if (n - 0.5).abs() < 0.13 { lit(0xE8480E) } else { mix(rgb(0x2A1512), rgb(0x55302A), fine) },
            // Gigante de gas.
            1 => {
                let band = (y * 2.1 + (n - 0.5) * 1.1).sin() * 0.5 + 0.5;
                blend(&[(0.0, 0x8A4A22), (0.35, 0xC98444), (0.65, 0xF0C58A), (1.0, 0xFFF0CE)], band)
            }
            // De hielo.
            2 => blend(&[(0.0, 0x1C4E9A), (0.4, 0x3E8ED8), (0.7, 0x9AD8FA), (1.0, 0xFFFFFF)], (n * 0.8 + fine * 0.35 + y.abs() * 0.09).min(1.0)),
            // Como el nuestro.
            3 => if fine > 0.68 { rgb(0xF4F8FF) } else if n > 0.52 { mix(rgb(0x2E8B3A), rgb(0x8A7B3E), fine) } else { mix(rgb(0x123C8E), rgb(0x2A74D8), n * 1.6) },
            // Una luna muerta.
            _ => if n < 0.3 { rgb(0x4E4C5C) } else { mix(rgb(0x7C7A8C), rgb(0xC9C7D6), fine) },
        }
    })
}

/// Galaxia: una espiral de estrellas en la cintura y cinco mundos, cada uno en
/// su órbita. Cada cierto tiempo se alinean y barren el cielo como una aguja.
/// Al saltar las órbitas se ponen de pie; corriendo te siguen como un cometa.
pub fn galaxy() -> Model {
    let c = go();
    let line = own(1);
    let mut m = around(5.4, vec![
        (1, arc(&c, 0.05, 0.24, 0.74, 0.94) * now()),
        turning(0, [40.0, 60.0, 150.0, 120.0, 50.0], 0.0),
        turning(2, [22.0, 30.0, 70.0, 60.0, 30.0], &line * 60.0),
        (3, &c * 900.0),
    ]);
    let spiral = brush(|s| {
        let (far, turn) = polar_at(s);
        if !(5.2..18.4).contains(&far) { return CLEAR; }
        let arm = ((turn * 2.0 - (far / 5.0).ln() * 1.25) * TAU).cos() * 0.5 + 0.5;
        let dust = cloud(s.at[0] * 1.1 + 40.0, s.at[2] * 1.1, 6);
        let star = chance(s.x, s.y, 77);
        let edge = 1.0 - (far - 5.2) / 13.2;
        let light = arm.powf(1.5) * (0.62 + edge * 0.6) + (dust - 0.5) * 0.7;
        if star > 0.965 && far < 17.6 && light > 0.05 {
            // Titilan, cada una a su aire.
            let on = ((s.time + star * 40.0) * TAU).sin() > -0.4;
            return if on { lit(0xFFFFFF) } else { lit(0x9AB4FF) };
        }
        if light < 0.42 { return CLEAR; }
        let hue = blend(&[(0.0, 0x35207E), (0.3, 0x5A35C8), (0.55, 0x4E7CF6), (0.78, 0xE070E8), (1.0, 0xFFE2F4)], ((light - 0.36) * 1.1 + edge * 0.28).clamp(0.0, 1.0));
        [hue[0], hue[1], hue[2], lit(0)[3]]
    });
    let at = spot(0, [p!(0.0, 14.0 + drift(50.0, 0.0) * 1.2, 0.0), p!(0.0, 13.0, 5.0), p!(0.0, 12.0 + falling() * 8.0, 0.0), p!(0.0, 2.2, 0.0), p!(0.0, 19.0, 0.6)]);
    let turn = [by(0, [10.0, -36.0, 14.0, 0.0, 0.0]) + drift(41.0, 0.0) * by(0, [6.0, 5.0, 6.0, 0.0, 2.0]), M::N(0.0), drift(37.0, 90.0) * by(0, [10.0, 8.0, 10.0, 0.0, 2.0])];
    piece(&mut m, "auGalaxia", at, turn, form(0, [0.86 + &line * 0.3, M::N(0.6), 0.9 + burst() * 0.35, M::N(0.7), M::N(0.38)]));
    let b = m.bone("auEspiral", "auGalaxia", [0.0; 3]);
    b.rotates("", own(2), "");
    floor_card(b, [0.0; 3], 37.0, &spiral);
    // Las órbitas, dibujadas mientras se alinean.
    let paths = brush(|s| {
        let (far, turn) = polar_at(s);
        let near = [8.0f32, 10.5, 13.0, 15.5, 18.0].iter().map(|r| (far - r).abs()).fold(9.0, f32::min);
        if near < 0.17 && (turn * 90.0).fract() < 0.72 { lit(0xAFC4FF) } else { CLEAR }
    });
    let b = piece(&mut m, "auOrbitas", p!(0.0, 16.0, 0.0), p!(0.0, 0.0, 0.0), &line);
    floor_card(b, [0.0; 3], 37.0, &paths);
    let belt = brush(|s| {
        let (far, _) = polar_at(s);
        match far {
            f if (3.4..4.0).contains(&f) => rgb(0xE9C993),
            f if (4.3..5.2).contains(&f) => rgb(0xB98A55),
            f if (5.2..5.6).contains(&f) => rgb(0xFFF0CE),
            _ => CLEAR,
        }
    });
    let sizes = [1.95, 2.6, 1.9, 2.2, 1.5];
    for i in 0..5usize {
        let (f, g) = (i as f32, i % 3);
        let k = if i % 2 == 0 { 1.0 } else { -1.0 };
        // Los de cerca van más deprisa.
        let a = own(0) * (1.7 - f * 0.22) + f * 147.0;
        let r = 9.6 + f * 1.5;
        let tilt = &a + f * 80.0;
        let sweep = own(3);
        let free = ring(&a, r, 16.0 + sin(&tilt) * (4.0 + f * 1.3) + (f - 2.0) * 1.6);
        let lined = ring(&sweep, 8.0 + f * 2.5, 16.0);
        let still: P = std::array::from_fn(|n| &free[n] + (&lined[n] - &free[n]) * &line);
        let at = spot(
            g,
            [
                still,
                p!(sin(life() * 120.0 + f * 80.0) * 2.0 + k * (5.0 + f * 0.7), 25.0 - f * 3.0 + cos(life() * 140.0 + f * 60.0) * 1.4, 6.0 + f * 4.4),
                [cos(&a) * (r + burst() * 4.0), 17.0 + sin(&a) * (r + burst() * 4.0), sin(&a + f * 70.0) * 5.0],
                ring(&(own(0) * 1.3 + f * 72.0), 9.2, 3.4 + sin(&a) * 0.8),
                p!(k * 5.9, 28.0 - f * 4.4, 1.4 + drift(80.0, f * 60.0) * 0.6),
            ],
        );
        let name = format!("auMundo{i}");
        let b = piece(&mut m, &name, at, p!(12.0, life() * (50.0 + f * 14.0), 0.0), by(g, [1.0, 0.95, 1.05, 0.86, 0.56]) + &line * 0.2);
        globe(b, sizes[i], &world(i));
        if i == 1 {
            let b = m.bone("auAnillos", &name, [0.0; 3]);
            b.rotates("18", "", "16");
            floor_card(b, [0.0; 3], 11.6, &belt);
        }
    }
    // Estrellas que se encienden y se apagan.
    const TWINKLE: &[&str] = &["...#...", "...#...", "..ooo..", "##oOo##", "..ooo..", "...#...", "...#..."];
    let star = drawn(TWINKLE, &[('#', 0xB9CCFF), ('o', 0xE9F0FF), ('O', 0xFFFFFF)]);
    for i in 0..10usize {
        let (f, g) = (i as f32, i % 3);
        let k = if i % 2 == 0 { 1.0 } else { -1.0 };
        let t = rest(life() * (0.42 + (i % 4) as f32 * 0.06) + f * 0.37, 1.0);
        // Cada vez que se apaga sale en otro sitio.
        let round = floor(life() * (0.42 + (i % 4) as f32 * 0.06) + f * 0.37);
        let a = &round * 97.0 + f * 137.0;
        let at = spot(
            g,
            [
                ring(&a, 9.0 + (i % 4) as f32 * 2.2, 4.0 + (i * 7 % 10) as f32 * 3.2),
                p!(sin(&a) * 7.0, 6.0 + (i * 7 % 10) as f32 * 2.2, 3.0 + &t * 24.0),
                ring(&a, 10.0 + (i % 4) as f32 * 2.0 + burst() * 5.0, 2.0 + (i * 7 % 10) as f32 * 3.4),
                ring(&a, 8.0 + (i % 3) as f32 * 1.4, 1.0 + (i * 7 % 10) as f32 * 1.2),
                p!(k * (5.0 + (i % 3) as f32 * 0.8), 28.0 - &t * 24.0, 2.0),
            ],
        );
        let [x, y] = facing(g);
        let b = piece(&mut m, &format!("auEstrella{i}"), at, [x, y, &t * 90.0], sin(&t * 180.0) * by(g, [1.0, 1.0, 1.1, 0.8, 0.5]) * (0.7 + (i % 3) as f32 * 0.25));
        card(b, [0.0; 3], 2.4, 2.4, &star);
    }
    m
}

// --- código ---

const TERMINAL: Ramp = Ramp([0x05240F, 0x0A5522, 0x12A03C, 0x2FE866, 0x9CFFB0, 0xF2FFF4]);
const GLYPHS: [[&str; 6]; 12] = [
    [".##.", "#..#", "#.##", "##.#", "#..#", ".##."],
    ["..#.", ".##.", "..#.", "..#.", "..#.", ".###"],
    ["..##", ".#..", "#...", ".#..", ".#..", "..##"],
    ["##..", "..#.", "...#", "..#.", "..#.", "##.."],
    ["...#", "..#.", ".#..", "..#.", "...#", "...."],
    ["#...", ".#..", "..#.", ".#..", "#...", "...."],
    ["...#", "..#.", "..#.", ".#..", ".#..", "#..."],
    [".#.#", "####", ".#.#", ".#.#", "####", ".#.#"],
    ["....", "####", "....", "####", "....", "...."],
    [".#..", "....", "....", ".#..", ".#..", "#..."],
    ["####", "...#", ".###", "..#.", ".#..", "#..."],
    ["#..#", "#..#", "####", "...#", "..#.", ".#.."],
];
pub(crate) fn glyph(n: usize, x: i32, y: i32) -> bool {
    (0..4).contains(&x) && (0..6).contains(&y) && GLYPHS[n % 12][y as usize].as_bytes()[x as usize] == b'#'
}

/// Una columna de signos que caen: el primero brilla y los demás se apagan.
fn rain(frames: usize, seed: u32) -> Paint {
    brush(move |s| {
        let (row, line) = (s.y.div_euclid(7), s.y.rem_euclid(7));
        let frame = (s.time * frames as f32 + 0.01) as i32;
        let head = (frame + (seed * 5) as i32).rem_euclid(frames as i32);
        let back = (head - row).rem_euclid(frames as i32);
        let long = 9 + (seed % 3) as i32;
        if back >= long { return CLEAR; }
        let flicker = if chance(row, frame, seed + 3) > 0.86 { frame } else { 0 };
        let which = (chance(row, 5 + flicker, seed) * 12.0) as usize;
        if !glyph(which, s.x - (s.w - 4) / 2, line) { return CLEAR; }
        match back {
            0 => lit(0xF2FFF4),
            1 | 2 => TERMINAL.glow(0.78),
            b => TERMINAL.glow(0.66 - b as f32 / long as f32 * 0.5),
        }
    })
}

/// Código: columnas de signos que llueven a tu alrededor. Cada cierto tiempo se
/// cuelan los errores: todo salta de sitio y una jaula de líneas te analiza de
/// arriba abajo. Corriendo, el código se queda atrás; al saltar llueve hacia
/// arriba, y agachado te encierra en la jaula.
pub fn code() -> Model {
    const F: usize = 16;
    let c = go();
    let (cage, glitch) = (own(1), own(2));
    let step = |v: f32, from: f32| floor(sin(life() * v + from) * 2.4);
    let mut m = around(4.4, vec![
        (1, arc(&c, 0.08, 0.2, 0.78, 0.86) * now()),
        (2, max(arc(&c, 0.0, 0.02, 0.1, 0.14), arc(&c, 0.76, 0.8, 0.92, 0.98)) * now()),
        turning(0, [16.0, 30.0, 90.0, 10.0, 20.0], 0.0),
        (3, step(1900.0, 0.0)),
    ]);
    let looks: [Paint; 4] = std::array::from_fn(|n| rain(F, n as u32 * 3 + 1));
    for i in 0..11usize {
        let (f, g) = (i as f32, i % 3);
        let k = if i % 2 == 0 { 1.0 } else { -1.0 };
        let j = (i / 2) as f32;
        let way = if i % 3 == 0 { -0.7 } else { 1.0 };
        let a = own(0) * way + f * (360.0 / 11.0);
        let jump = &glitch * floor(sin(life() * (1500.0 + f * 130.0) + f * 77.0) * 2.4);
        let at = spot(
            g,
            [
                ring(&a, 12.0 + (i % 3) as f32 * 1.6 + &jump * 0.9, 17.0 + (i % 4) as f32 * 1.4 - 2.0 + &jump * 1.2),
                p!(k * (3.4 + j * 1.6), 26.0 - (i * 4 % 11) as f32 * 2.0, 15.0 + (i % 3) as f32 * 2.0),
                ring(&a, 10.0 + (i % 3) as f32 * 1.5 + burst() * 5.0, 15.0 + (i % 4) as f32 * 2.0),
                ring(&a, 10.8, 9.0),
                p!(k * (5.0 + (i % 3) as f32 * 0.9), 17.0 + (i % 4) as f32 * 1.5, 1.8 - (i % 2) as f32 * 1.4),
            ],
        );
        let yaw = face(g, [outward(&a), ahead(), outward(&a), outward(&a), ahead()]);
        let pitch = form(g, [M::N(0.0), M::N(82.0), M::N(180.0), M::N(0.0), M::N(0.0)]);
        let size = by(g, [1.0, 0.78, 1.0, 0.62, 0.5]) * (0.82 + (i % 3) as f32 * 0.12);
        let name = format!("auLluvia{i}");
        let b = piece(&mut m, &name, at, [pitch, yaw, M::N(0.0)], size);
        card(b, [0.0; 3], 2.0, 28.0, &looks[i % 4]);
        // Tumbadas o de canto se ven por el otro lado.
        let turned = looks[i % 4].clone();
        let b = m.bone(&format!("auLluviaB{i}"), &name, [0.0; 3]);
        b.scales(clamp(share(1, g) + share(4, g), 0.0, 1.0));
        side_card(b, [0.0; 3], 2.0, 28.0, &turned);
    }
    // Teclas sueltas.
    for i in 0..7usize {
        let (f, g) = (i as f32, i % 3);
        let k = if i % 2 == 0 { 1.0 } else { -1.0 };
        let key = brush(move |s| {
            let edge = s.x == 0 || s.y == 0 || s.x == s.w - 1 || s.y == s.h - 1;
            let on = ((s.time * 2.0 + f * 0.31) * TAU).sin() > -0.5;
            if glyph(i * 5 + 1, s.x - (s.w - 4) / 2, s.y - (s.h - 6) / 2) { if on { lit(0xE4FFE8) } else { TERMINAL.glow(0.6) } } else if edge { TERMINAL.glow(0.42) } else { rgb(0x06170C) }
        });
        let a = own(0) * -2.4 + f * (360.0 / 7.0);
        let hop = &cage * (1.0 - &cage) * 4.0;
        let at = spot(
            g,
            [
                ring(&a, 10.4 + &hop * 5.0 + &glitch * own(3) * 0.8, 5.0 + (i * 3 % 7) as f32 * 4.2 + sin(life() * 80.0 + f * 60.0) * 1.4),
                p!(k * (4.0 + f) + own(3) * &glitch, 22.0 - f * 2.6, 6.0 + f * 2.6),
                ring(&a, 9.0 + burst() * 9.0, 4.0 + f * 4.4),
                ring(&a, 8.0, 3.0 + (i % 3) as f32 * 4.0),
                p!(k * 5.6, 27.0 - f * 3.4, 0.6),
            ],
        );
        // Giran a saltos, como a trompicones.
        let click = floor(life() * 1.4 + f * 0.37) + smooth(&(rest(life() * 1.4 + f * 0.37, 1.0) * 5.0));
        let b = piece(&mut m, &format!("auTecla{i}"), at, [M::N(0.0), &click * 90.0, M::N(0.0)], by(g, [1.0, 0.9, 1.05, 0.85, 0.46]));
        b.block([0.0; 3], [2.9; 3], &key);
    }
    // La jaula: solo las aristas, y el plano que baja leyendo.
    let bar = brush(|s| if ((s.at[0] + s.at[1] + s.at[2]) * 1.2 + s.time * 8.0).rem_euclid(4.0) < 0.8 { lit(0xF2FFF4) } else { TERMINAL.glow(0.66) });
    let held = max(&cage, share(3, 0));
    let b = piece(&mut m, "auJaula", p!(0.0, 0.6, 0.0), p!(0.0, 0.0, 0.0), form(0, [&cage * (1.0 + (1.0 - &cage) * 0.8), M::N(0.0), M::N(0.0), M::N(0.76), M::N(0.0)]));
    let (w, h, t) = (19.0, 34.5, 0.42);
    for (x, z) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        b.block([x * w / 2.0, h / 2.0, z * w / 2.0], [t, h, t], &bar);
    }
    for y in [0.0, h] {
        for k in [1.0, -1.0] {
            b.block([0.0, y, k * w / 2.0], [w, t, t], &bar);
            b.block([k * w / 2.0, y, 0.0], [t, t, w], &bar);
        }
    }
    let read = brush(|s| {
        let (x, z) = (s.at[0], s.at[2]);
        let rim = x.abs().max(z.abs());
        if rim > 8.9 { lit(0xF2FFF4) } else if rim > 8.0 { TERMINAL.glow(0.6) } else if (x * 1.0).rem_euclid(2.4) < 0.34 || (z * 1.0).rem_euclid(2.4) < 0.34 { TERMINAL.glow(0.3) } else { CLEAR }
    });
    let pass = sin(life() * 130.0) * 0.5 + 0.5;
    let b = piece(&mut m, "auLector", p!(0.0, form(0, [arc(&c, 0.2, 0.46, 0.48, 0.74) * 33.0 + 1.0, M::N(0.0), M::N(0.0), &pass * 24.0 + 1.0, M::N(0.0)]), 0.0), p!(0.0, 0.0, 0.0), form(0, [held, M::N(0.0), M::N(0.0), M::N(0.76), M::N(0.0)]));
    floor_card(b, [0.0; 3], 18.6, &read);
    m
}
