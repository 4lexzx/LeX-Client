//! Fuerzas: fuego, hielo, rayos, sombras, sangre y lava.

use super::*;
use crate::craft::*;

// --- fuego ---

const BLAZE: Ramp = Ramp([0x6E1206, 0xB8290A, 0xF0560F, 0xFF9420, 0xFFCF4E, 0xFFF7C8]);

/// Fuego: arde el suelo a tu alrededor y suben brasas. Cada cierto tiempo las
/// llamas dan la vuelta creciendo hasta la cabeza. Corriendo se te quedan en la
/// espalda, tumbadas por el viento, y al saltar salen de los pies.
pub fn fire() -> Model {
    let mut m = around(4.6, vec![(1, go() * 1080.0), turning(0, [22.0, 40.0, 90.0, 30.0, 30.0], now() * 60.0)]);
    let looks = [flame(0, [0.0; 3], 7.0, 13.0, BLAZE, 2), flame(0, [0.0; 3], 7.0, 13.0, BLAZE, 5), flame(0, [0.0; 3], 7.0, 13.0, BLAZE, 11)];
    let sides = [flame(2, [0.0; 3], 7.0, 13.0, BLAZE, 3), flame(2, [0.0; 3], 7.0, 13.0, BLAZE, 7)];
    // El suelo quemado.
    let scorch = brush(|s| {
        let (x, z) = (s.at[0], s.at[2]);
        let far = (x * x + z * z).sqrt();
        let spin = z.atan2(x) / std::f32::consts::TAU;
        let n = loopy(far * 0.55 - s.time * 4.0, (spin + 0.5) * 9.0, 9, 5) * 0.6 + cloud(x * 0.6, z * 0.6, 8) * 0.5;
        let edge = 1.0 - ((far - 9.4) / 3.4).abs();
        let heat = edge * 1.05 + (n - 0.55) * 1.5;
        if heat < 0.34 { CLEAR } else { BLAZE.glow(heat - 0.22) }
    });
    let b = piece(&mut m, "auSuelo", p!(0.0, 0.42, 0.0), p!(0.0, own(0) * -1.0, 0.0), clamp(by(0, [1.0, 0.0, 0.0, 0.78, 0.0]), 0.0, 1.2));
    floor_card(b, [0.0; 3], 26.0, &scorch);
    for i in 0..11usize {
        let (f, g) = (i as f32, i % 3);
        let k = if i % 2 == 0 { 1.0 } else { -1.0 };
        let a = own(0) + f * (360.0 / 11.0);
        // La ola que da la vuelta tres veces, cada vez más alta.
        let crest = max(cos(own(1) - f * (360.0 / 11.0)), 0.0) * now();
        let shiver = sin(life() * 290.0 + f * 97.0);
        let at = spot(
            g,
            [
                ring(&a, 10.6 + &shiver * 0.5 - &crest * 1.6, &crest * go() * 9.0),
                p!(k * (2.4 + (i % 4) as f32 * 1.25), 2.0 + (i * 4 % 11) as f32 * 2.1, 3.6 + (i % 5) as f32 * 1.5),
                ring(&(own(0) * 2.0 + f * (360.0 / 11.0)), 4.6 + (i % 2) as f32 * 2.0 + burst() * 5.0, 1.0),
                ring(&a, 8.6, 0.0),
                p!(k * (4.6 + (i % 2) as f32 * 1.2), 28.0 - f * 1.9, 2.0),
            ],
        );
        // Al subir empujan hacia abajo; al caer, envuelven.
        let lean = form(g, [&shiver * 4.0, -66.0 + &shiver * 6.0, 180.0 * (1.0 - falling()), &shiver * 3.0, M::N(-168.0)]);
        let size = form(g, [0.72 + (i % 3) as f32 * 0.17 + &shiver * 0.07 + &crest * 0.75, 0.62 + (i % 3) as f32 * 0.13 + &shiver * 0.08, 0.7 + burst() * 0.5 + &shiver * 0.08, 0.48 + (i % 2) as f32 * 0.14 + &shiver * 0.05, 0.3 + &shiver * 0.03]);
        let turned = var("my") * (1.0 - share(1, g) - share(4, g));
        let b = piece(&mut m, &format!("auFuego{i}"), at, [lean, turned, M::N(0.0)], size);
        card(b, [0.0, 6.5, 0.0], 7.0, 13.0, &looks[i % 3]);
        // De lado solo hace falta en marcha.
        let name = format!("auFuego{i}");
        let b = m.bone(&format!("auFuegoB{i}"), &name, [0.0; 3]);
        b.scales(clamp(share(1, g) + share(4, g), 0.0, 1.0));
        side_card(b, [0.0, 6.5, 0.0], 7.0, 13.0, &sides[i % 2]);
    }
    // Brasas que suben girando, se apagan y vuelven a salir.
    let coal = [brush(|_| lit(0xFFD257)), brush(|_| lit(0xFF8A1F)), brush(|_| lit(0xE8420E))];
    for i in 0..12usize {
        let (f, g) = (i as f32, i % 3);
        let t = rest(life() * (0.34 + (i % 4) as f32 * 0.07) + f * 0.27, 1.0);
        let a = own(0) * -1.0 + f * 137.0 + &t * 130.0;
        let at = spot(
            g,
            [
                ring(&a, 6.6 + (i % 4) as f32 * 2.0 + &t * 2.0, &t * 36.0),
                p!(sin(life() * 190.0 + f * 77.0) * 6.0, 4.0 + (i * 5 % 12) as f32 * 2.0 + &t * 5.0, 5.0 + &t * 24.0),
                ring(&a, 5.0 + burst() * 12.0, 30.0 - &t * 34.0 + falling() * 20.0),
                ring(&a, 7.0 + (i % 3) as f32 * 1.5, &t * 17.0),
                p!(sin(&a) * 6.4, 27.0 - &t * 26.0, cos(&a) * 3.0),
            ],
        );
        let size = (1.0 - &t) * by(g, [1.0, 1.1, 1.15, 0.8, 0.6]);
        piece(&mut m, &format!("auBrasa{i}"), at, [&t * 400.0, &t * 300.0, M::N(0.0)], size).block([0.0; 3], [1.0; 3], &coal[i % 3]);
    }
    m
}

// --- ventisca ---

const FLAKE: [&[&str]; 2] = [
    &["....#....", ".#..#..#.", "..#.#.#..", "...###...", "####o####", "...###...", "..#.#.#..", ".#..#..#.", "....#...."],
    &["..#.#.#..", "...###...", "#...#...#", ".#.###.#.", "####o####", ".#.###.#.", "#...#...#", "...###...", "..#.#.#.."],
];

/// Un cristal con dos puntas, a lo largo de Y.
fn crystal(b: &mut Bone, long: f32, wide: f32, paint: &Paint) {
    let mut part = |y: f32, tall: f32, w: f32| {
        b.block([0.0, y * long, 0.0], [w * wide, tall * long, w * wide], paint).spun([0.0; 3], [0.0, 45.0, 0.0]);
    };
    part(0.03, 0.38, 1.0);
    for (y, tall, w) in [(0.27, 0.12, 0.8), (0.37, 0.1, 0.55), (0.45, 0.09, 0.28), (-0.22, 0.14, 0.82), (-0.34, 0.12, 0.6), (-0.44, 0.1, 0.32)] {
        part(y, tall, w);
    }
}

/// Ventisca: seis carámbanos y copos que dan vueltas. Cada cierto tiempo se
/// clavan todos en el suelo, y con ellos una flor de escarcha. Agachado te
/// encierran en una punta de hielo; corriendo vuelan de punta, como lanzas.
pub fn frost() -> Model {
    let (stab, bloom) = (own(1), own(2));
    let mut m = around(4.8, vec![
        (1, arc(&go(), 0.12, 0.2, 0.74, 0.88)),
        (2, arc(&go(), 0.18, 0.28, 0.76, 0.92)),
        turning(0, [46.0, 80.0, 210.0, 26.0, 70.0], now() * -30.0),
    ]);
    let ice = brush(|s| {
        // Caras talladas: una clara, otra oscura, con el canto encendido.
        let tone = match s.face {
            Face::North => 0.78,
            Face::East => 0.52,
            Face::South => 0.36,
            Face::West => 0.6,
            Face::Up => 0.95,
            Face::Down => 0.3,
        };
        let vein = cloud(s.at[0] * 0.9 + s.at[2] * 0.7, s.at[1] * 0.8 + s.at[0], 9);
        // Un canto encendido y una veta que cruza.
        if s.w > 2 && s.x == 0 { ICE.glow(0.99) } else if (vein - 0.5).abs() < 0.035 { ICE.glow(tone + 0.3) } else { ICE.at(tone - 0.06 + (vein - 0.5) * 0.4 + s.at[1] * 0.02) }
    });
    for i in 0..6usize {
        let (f, g) = (i as f32, i % 3);
        let k = if i % 2 == 0 { 1.0 } else { -1.0 };
        let j = (i / 2) as f32;
        let a = own(0) + f * 60.0;
        let bob = drift(66.0, f * 71.0);
        let high = 15.0 + (i % 2) as f32 * 6.0 + &bob * 1.8;
        let at = spot(
            g,
            [
                ring(&a, 13.0 + &bob - &stab * now() * 1.5, &high + rise(&go(), 0.0, 0.1) * now() * 7.0 * (1.0 - &stab) - &stab * now() * (&high - 5.4)),
                p!(k * (7.0 + j * 2.4), 20.0 - j * 4.4 + &bob, 2.0 + j * 5.0),
                ring(&a, 12.0 + burst() * 8.0, 13.0 + (i % 2) as f32 * 5.0),
                ring(&a, 7.4, 9.6),
                ring(&(own(0) + f * 60.0), 5.6, 24.0 - (i % 2) as f32 * 9.0),
            ],
        );
        // De pie, clavados, de punta hacia delante, abiertos como una estrella, o
        // inclinados hacia dentro.
        let yaw = face(g, [outward(&a), ahead(), outward(&a), outward(&a), outward(&a)]);
        let tip = form(g, [&bob * 7.0 + &stab * now() * 9.0, M::N(84.0), 78.0 + &bob * 10.0, M::N(-26.0), M::N(0.0)]);
        let size = by(g, [1.08, 0.86, 1.05, 1.22, 0.6]);
        let b = piece(&mut m, &format!("auCarambano{i}"), at, [tip, yaw, M::N(0.0)], size);
        crystal(b, 12.5, 2.7, &ice);
        for (x, y, long) in [(1.5, -2.2, 5.6), (-1.3, 1.4, 4.4)] {
            let from = b.cubes.len();
            crystal(b, long, 1.3, &ice);
            for c in &mut b.cubes[from..] {
                c.origin[0] += x;
                c.origin[1] += y;
                c.pivot = [x, y, 0.0];
                c.rotation = [0.0, 45.0, x * 14.0];
            }
        }
    }
    // Copos: siempre de cara a quien mira.
    let flakes: [Paint; 2] = [0, 1].map(|n| drawn(FLAKE[n], &[('#', 0xDDF6FF), ('o', 0xFFFFFF)]));
    for i in 0..14usize {
        let (f, g) = (i as f32, i % 3);
        let t = rest(life() * (0.22 + (i % 5) as f32 * 0.03) + f * 0.31, 1.0);
        let a = own(0) * -1.6 + f * 77.0 + &t * 200.0;
        let k = if i % 2 == 0 { 1.0 } else { -1.0 };
        let at = spot(
            g,
            [
                ring(&a, 8.5 + (i % 5) as f32 * 2.0, 36.0 - &t * 35.0),
                p!(k * (3.0 + (i % 4) as f32 * 2.2) + sin(life() * 200.0 + f * 40.0) * 1.6, 5.0 + (i * 5 % 14) as f32 * 1.6, 4.0 + &t * 24.0),
                ring(&a, 9.0 + burst() * 9.0 + (i % 3) as f32 * 2.0, 2.0 + &t * 32.0),
                ring(&a, 9.0 + (i % 3) as f32 * 1.6, 22.0 - &t * 21.0),
                p!(k * (5.0 + (i % 3) as f32), 29.0 - &t * 25.0, 2.0 + sin(&a) * 2.0),
            ],
        );
        let size = sin(&t * 180.0) * (0.62 + (i % 3) as f32 * 0.22) * by(g, [1.0, 0.85, 1.0, 0.8, 0.5]);
        let swim = share(4, g);
        let b = piece(&mut m, &format!("auCopo{i}"), at, [var("mx") * (1.0 - &swim) - &swim * 90.0, var("my") * (1.0 - &swim), &t * (k * 240.0)], size);
        card(b, [0.0; 3], 3.0, 3.0, &flakes[i % 2]);
    }
    // La escarcha del suelo: seis brazos con ramas.
    let rime = brush(|s| {
        let (x, z) = (s.at[0], s.at[2]);
        let far = (x * x + z * z).sqrt();
        let turn = z.atan2(x).to_degrees().rem_euclid(60.0) - 30.0;
        let (along, off) = (far * turn.to_radians().cos(), (far * turn.to_radians().sin()).abs());
        let arm = off < 0.5 && far < 14.6;
        let twig = |from: f32, long: f32| off < long && (along - from - off * 0.9).abs() < 0.42;
        let hex = (far * (turn.abs() - 30.0).to_radians().cos() - 5.0).abs() < 0.4;
        if arm || twig(4.0, 2.6) || twig(8.0, 3.8) || twig(11.4, 2.0) || hex { if off < 0.2 || far < 2.0 { lit(0xF4FDFF) } else { ICE.glow(0.86 - far * 0.022) } } else { CLEAR }
    });
    let b = piece(&mut m, "auEscarcha", p!(0.0, 0.42, 0.0), p!(0.0, own(0) * -0.4, 0.0), clamp(form(0, [0.52 + &bloom * now() * 0.55, M::N(0.0), M::N(0.0), M::N(0.7), M::N(0.0)]), 0.0, 1.2));
    floor_card(b, [0.0; 3], 30.0, &rime);
    m
}

// --- rayos ---

const VOLT: Ramp = Ramp([0x0F2C8C, 0x1F56E0, 0x3E95FF, 0x82CDFF, 0xD2F2FF, 0xFFFFFF]);

/// Un rayo vertical con sus ramas: en cada dibujo es otro, y en algunos no está.
fn lightning(wide: f32, tall: f32, frames: usize, seed: u32, dark: &'static [usize]) -> Paint {
    let bolts: Vec<Vec<Vec<P2>>> = (0..frames)
        .map(|f| {
            let s = seed * 31 + f as u32 * 7;
            let main = jagged([0.0, 0.2], [(chance(1, 2, s) - 0.5) * wide * 0.3, tall - 0.2], wide * 0.27, 4, s);
            let mut all = vec![main.clone()];
            for (i, at) in [3usize, 7, 10, 13].into_iter().enumerate() {
                let from = main[at];
                let side = if chance(i as i32, 5, s) > 0.5 { 1.0 } else { -1.0 };
                let to = [(from[0] + side * wide * (0.2 + chance(i as i32, 6, s) * 0.18)).clamp(-wide * 0.47, wide * 0.47), from[1] - tall * (0.08 + chance(i as i32, 7, s) * 0.1)];
                all.push(jagged(from, to, wide * 0.07, 2, s + i as u32));
            }
            all
        })
        .collect();
    brush(move |s| {
        let f = ((s.time * frames as f32) + 0.01) as usize % frames;
        if dark.contains(&f) { return CLEAR; }
        let p = [s.at[0], s.at[1]];
        let mut best = 9.0f32;
        for (i, line) in bolts[f].iter().enumerate() {
            let (d, t) = near(line, p);
            best = best.min(if i == 0 { d } else { d * (1.2 + t * 1.2) + 0.1 });
        }
        match best {
            d if d < 0.24 => lit(0xFFFFFF),
            d if d < 0.5 => VOLT.glow(0.7),
            d if d < 0.82 => VOLT.glow(0.38),
            d if d < 1.15 && (s.x + s.y) % 2 == 0 => VOLT.glow(0.12),
            _ => CLEAR,
        }
    })
}

/// Rayos: una jaula de relámpagos que saltan a tu alrededor. Cada cierto tiempo
/// caen tres del cielo. Corriendo se te quedan detrás como estelas; agachado se
/// cierran sobre ti; al saltar estallan en estrella.
pub fn storm() -> Model {
    let mut m = around(3.4, vec![turning(0, [50.0, 60.0, 260.0, 90.0, 80.0], now() * 160.0), (1, max(arc(&go(), 0.05, 0.07, 0.16, 0.2), max(arc(&go(), 0.35, 0.37, 0.46, 0.5), arc(&go(), 0.65, 0.67, 0.78, 0.84))) * now())]);
    const F: usize = 8;
    let looks = [lightning(9.0, 22.0, F, 3, &[2, 3]), lightning(9.0, 22.0, F, 8, &[0, 5]), lightning(9.0, 22.0, F, 14, &[4, 6, 7]), lightning(9.0, 22.0, F, 21, &[1, 7])];
    for i in 0..8usize {
        let (f, g) = (i as f32, i % 3);
        let k = if i % 2 == 0 { 1.0 } else { -1.0 };
        let j = (i / 2) as f32;
        let a = own(0) + f * 45.0;
        let wild = sin(life() * 410.0 + f * 137.0);
        let at = spot(
            g,
            [
                ring(&a, 10.6 + &wild * 1.4, 2.0 + (i % 3) as f32 * 4.4),
                p!(k * (3.0 + j * 1.7) + &wild * 0.7, 21.0 - j * 5.4, 4.0 + (i % 3) as f32),
                ring(&a, 4.0 + burst() * 5.0, 9.0 + (i % 3) as f32 * 5.0),
                ring(&a, 10.4, 0.0),
                p!(k * (4.8 + (i % 3) as f32 * 0.8), 15.0 + j * 1.6, 1.5 + &wild * 0.7),
            ],
        );
        // De pie miran a la cámara; en marcha se tumban hacia atrás; en el aire,
        // radios; agachado, una cúpula.
        let radial = share(2, g) + share(3, g);
        let yaw = var("my") * (1.0 - share(1, g) - share(4, g) - &radial) + &radial * (atan2(cos(&a) * -1.0, sin(&a) * -1.0));
        let pitch = form(g, [&wild * 5.0, -86.0 + &wild * 5.0, 84.0 - falling() * 50.0 + &wild * 8.0, -26.0 + &wild * 3.0, M::N(0.0)]);
        let size = form(g, [M::N(0.86 + (i % 2) as f32 * 0.24), M::N(0.95), 0.8 + burst() * 0.4, M::N(0.92), M::N(0.46)]);
        let b = piece(&mut m, &format!("auRayo{i}"), at, [pitch, yaw, &wild * 7.0], size);
        card(b, [0.0, 11.0, 0.0], 9.0, 22.0, &looks[i % 4]);
        // Tumbados se ven también de lado.
        let turned = looks[(i + 1) % 4].clone();
        let side = brush(move |s| turned(&Spot { at: [s.at[2], s.at[1], 0.0], ..*s }));
        let name = format!("auRayo{i}");
        let b = m.bone(&format!("auRayoB{i}"), &name, [0.0; 3]);
        b.scales(clamp(1.0 - share(0, g), 0.0, 1.0));
        side_card(b, [0.0, 11.0, 0.0], 9.0, 22.0, &side);
    }
    // El anillo eléctrico del suelo.
    let ring_paint = |base: f32, seed: u32| {
        brush(move |s| {
            let (x, z) = (s.at[0], s.at[2]);
            let far = (x * x + z * z).sqrt();
            let turn = (z.atan2(x) / std::f32::consts::TAU + 0.5) * 24.0;
            let frame = (s.time * F as f32 + 0.01) as i32;
            let n = |k: i32| chance((k.rem_euclid(24)) * 3, frame, seed) - 0.5;
            let i = turn.floor();
            let here = base + (n(i as i32) + (n(i as i32 + 1) - n(i as i32)) * (turn - i)) * 3.2;
            let off = (far - here).abs();
            if chance(i as i32 / 2, frame, seed + 9) < 0.22 { CLEAR } else if off < 0.32 { lit(0xFFFFFF) } else if off < 0.7 { VOLT.glow(0.62) } else if off < 1.0 { VOLT.glow(0.3) } else { CLEAR }
        })
    };
    let b = piece(&mut m, "auCorriente", form_floor(0.5), p!(0.0, own(0) * -1.0, 0.0), clamp(form(0, [0.92 + own(1) * 0.4, M::N(0.0), 0.7 + burst() * 0.7, M::N(0.95), M::N(0.0)]), 0.0, 1.5));
    floor_card(b, [0.0; 3], 27.0, &ring_paint(11.2, 5));
    let b = piece(&mut m, "auCinturon", p!(0.0, by(0, [15.0, 14.0, 22.0, 9.0, 20.0]) + sin(life() * 75.0) * by(0, [8.0, 3.0, 4.0, 3.0, 1.0]), by(0, [0.0, 2.0, 0.0, 0.0, 0.0])), p!(sin(life() * 90.0) * 9.0 + by(0, [0.0, -28.0, 0.0, 0.0, 0.0]), own(0) * 1.4, sin(life() * 67.0) * 9.0), by(0, [0.8, 0.7, 0.9, 0.78, 0.44]));
    floor_card(b, [0.0; 3], 27.0, &ring_paint(10.6, 17));
    // Los que caen del cielo.
    let strike = lightning(14.0, 64.0, F, 40, &[3]);
    for i in 0..3usize {
        let t = i as f32 * 0.3;
        let hit = arc(&go(), 0.05 + t, 0.06 + t, 0.15 + t, 0.18 + t) * now();
        let a = own(0) * 0.0 + 40.0 + i as f32 * 118.0;
        let b = piece(&mut m, &format!("auTrueno{i}"), ring(&a, 15.0, 0.0), p!(0.0, var("my"), 0.0), hit);
        card(b, [0.0, 32.0, 0.0], 14.0, 64.0, &strike);
    }
    m
}
/// En el suelo, un pelo por encima.
fn form_floor(y: f32) -> P {
    p!(0.0, y, 0.0)
}

// --- sombras ---

const SHADE: Ramp = Ramp([0x020103, 0x07050C, 0x0E0A18, 0x1B1330, 0x3A2468, 0x7B4BD0]);

/// Sombras: del charco negro que pisas salen tentáculos que se retuercen. Cada
/// cierto tiempo el charco abre los ojos y los tentáculos se alzan. Agachado te
/// envuelven; corriendo se estiran detrás y al saltar cuelgan como los de un
/// pulpo.
pub fn shadows() -> Model {
    let rise_up = own(1);
    let mut m = around(5.0, vec![(1, arc(&go(), 0.05, 0.25, 0.75, 0.96)), turning(0, [9.0, 6.0, 40.0, 5.0, 8.0], &rise_up * 14.0)]);
    let pool = brush(|s| {
        let (x, z) = (s.at[0], s.at[2]);
        let far = (x * x + z * z).sqrt();
        let turn = z.atan2(x) / std::f32::consts::TAU + 0.5;
        // Un remolino: gira un brazo por vuelta de la animación.
        let arms = ((turn * 5.0 + far * 0.13 - s.time) * std::f32::consts::TAU).sin();
        let rim = 11.6 + (turn * std::f32::consts::TAU * 7.0).sin() * 0.9 + (turn * std::f32::consts::TAU * 3.0 + 1.0).cos() * 1.0;
        if far > rim { return CLEAR; }
        if far > rim - 0.7 { return lit(0x5A34A8); }
        let v = arms * 0.5 + 0.5;
        if v > 0.86 { lit(0x2C1A54) } else { SHADE.at(v * 0.42) }
    });
    let b = piece(&mut m, "auCharco", form_floor(0.42), p!(0.0, own(0) * -2.0, 0.0), clamp(form(0, [0.95 + &rise_up * now() * 0.18, M::N(0.0), M::N(0.0), M::N(0.9), M::N(0.0)]), 0.0, 1.3));
    floor_card(b, [0.0; 3], 27.0, &pool);
    // Los ojos del charco.
    let eye = brush(|s| {
        let (x, y) = (s.uv()[0] * 2.0 - 1.0, s.uv()[1] * 2.0 - 1.0);
        let lid = 1.0 - x * x;
        if y.abs() > lid * 0.95 { CLEAR } else if x.abs() < 0.16 { rgb(0x050208) } else if y.abs() > lid * 0.6 { lit(0x8E1030) } else { lit(0xFF3B4E) }
    });
    for i in 0..5usize {
        let f = i as f32;
        let a = f * 72.0 + 20.0;
        let open = clamp(form(0, [&rise_up * now() * 1.0, M::N(0.0), M::N(0.0), M::N(0.8), M::N(0.0)]) * clamp(sin(life() * 70.0 + f * 100.0) * 6.0 + 5.0, 0.0, 1.0), 0.0, 1.0);
        let b = piece(&mut m, &format!("auOjo{i}"), [M::N(a.to_radians().cos() * 8.2), M::N(0.3), M::N(a.to_radians().sin() * 8.2)], p!(0.0, -90.0 - a, 0.0), M::N(1.0));
        b.motion.scale = ["1".into(), "1".into(), open.to_string()];
        b.block([0.0; 3], [3.6, 0.04, 2.2], &eye).only(&[Face::Up]);
    }
    const N: usize = 7;
    const LONG: f32 = 4.1;
    for i in 0..7usize {
        let (f, g) = (i as f32, i % 3);
        let k = if i % 2 == 0 { 1.0 } else { -1.0 };
        let turn = 360.0 / 7.0;
        let a = own(0) + f * turn;
        let c = &rise_up * now();
        let at = spot(
            g,
            [
                ring(&a, 9.0, 0.0),
                p!(k * (1.2 + (i % 4) as f32 * 1.5), 2.5 + f * 3.0, 3.0),
                ring(&a, 3.4 + (i % 2) as f32, 7.0),
                ring(&a, 9.6, 0.0),
                p!(k * (3.4 + (i % 3) as f32), 20.0 - (i % 3) as f32 * 1.5, 2.6),
            ],
        );
        let yaw = face(g, [outward(&a), [M::N(0.0), M::N(1.0)], outward(&a), outward(&a), [M::N(0.0), M::N(1.0)]]);
        let wave = move |j: usize, speed: f32, amp: f32| sin(life() * speed - j as f32 * 46.0 + f * 103.0) * amp;
        // Hacia fuera, luego hacia arriba y con la punta curvada.
        let lean = form(g, [30.0 - &c * 26.0 + wave(0, 92.0, 5.0), 74.0 + wave(0, 210.0, 7.0), 164.0 - falling() * 90.0, M::N(17.0), M::N(178.0)]);
        let size = form(g, [0.72 + (i % 3) as f32 * 0.14 + &c * 0.42, M::N(0.66), 0.8 + burst() * 0.2, M::N(0.92), M::N(0.5)]);
        let name = |j: usize| format!("auTentaculo{i}_{j}");
        let skin = brush(move |s| {
            let edge = s.w > 2 && (s.x == 0 || s.x == s.w - 1);
            let v = cloud(s.at[0] * 1.1 + f, s.at[1] * 0.7 - s.time * 0.0, 5 + i as u32);
            let tip = s.at[1] / (N as f32 * LONG);
            if tip > 0.85 { return if s.x == 0 { lit(0xB58CFF) } else { lit(0x5A34A8) }; }
            if edge && s.face.side() { if v > 0.34 { lit(if tip > 0.6 { 0x8A55E8 } else { 0x4A2C8E }) } else { SHADE.at(0.5) } } else { SHADE.at(v * 0.5 + tip * 0.2) }
        });
        for j in 0..N {
            let wide = 2.7 - j as f32 * 0.34;
            let y = j as f32 * LONG;
            let b = if j == 0 {
                piece(&mut m, &name(0), at.clone(), [lean.clone(), yaw.clone(), M::N(0.0)], size.clone())
            } else {
                let b = m.bone(&name(j), &name(j - 1), [0.0, y, 0.0]);
                let t = j as f32;
                let curl = form(g, [-9.0 + t * 1.0 + wave(j, 92.0, 11.0) + &c * (wave(j, 160.0, 8.0) + 4.0), wave(j, 260.0, 13.0), wave(j, 130.0, 10.0), M::N(-19.0) + wave(j, 60.0, 3.0), wave(j, 200.0, 9.0)]);
                b.rotates(curl, "", wave(j + 2, 71.0, 9.0));
                b
            };
            b.block([0.0, y + LONG / 2.0, 0.0], [wide, LONG * 1.1, wide], &skin);
        }
    }
    // Jirones que suben del charco.
    let rag = brush(|s| if (s.x == 0 || s.y == 0) && s.w > 1 { lit(0x4A2C8E) } else { SHADE.at(0.2) });
    for i in 0..9usize {
        let (f, g) = (i as f32, i % 3);
        let t = rest(life() * (0.24 + (i % 4) as f32 * 0.05) + f * 0.37, 1.0);
        let a = f * 137.0 + life() * 24.0;
        let at = spot(g, [ring(&a, 5.0 + (i % 4) as f32 * 2.4, &t * 30.0), p!(sin(life() * 130.0 + f * 77.0) * 5.0, 3.0 + f * 2.2, 5.0 + &t * 22.0), ring(&a, 6.0 + &t * 6.0, 14.0 - &t * 24.0), ring(&a, 7.0 + (i % 3) as f32 * 1.6, &t * 12.0), p!(sin(&a) * 5.6, 26.0 - &t * 22.0, cos(&a) * 3.0)]);
        piece(&mut m, &format!("auJiron{i}"), at, [&t * 200.0, life() * 60.0 + f * 40.0, &t * 260.0], (1.0 - &t) * by(g, [1.0, 1.0, 1.0, 0.8, 0.55])).block([0.0; 3], [2.0; 3], &rag);
    }
    m
}

// --- sangre ---

const GORE: Ramp = Ramp([0x2A0205, 0x55060C, 0x860C15, 0xB5141E, 0xE02A33, 0xFF7A78]);

/// Sangre: dos ríos que te rodean en sentidos contrarios, sobre un charco que
/// late. Cada cierto tiempo el charco saca púas. Corriendo te siguen por los
/// lados y al saltar salpican en corona.
pub fn blood() -> Model {
    let spikes = own(1);
    let mut m = around(4.2, vec![
        (1, arc(&go(), 0.2, 0.26, 0.6, 0.82)),
        turning(0, [74.0, 90.0, 190.0, 120.0, 80.0], now() * 50.0),
        (2, rest(own(2) + var("dt") * (210.0 + var("v") * 240.0), 3600.0)),
    ]);
    let pool = brush(|s| {
        let (x, z) = (s.at[0], s.at[2]);
        let far = (x * x + z * z).sqrt();
        let turn = z.atan2(x);
        let rim = 9.8 + (turn * 5.0 + 0.6).sin() * 1.3 + (turn * 9.0).cos() * 0.8 + (turn * 2.0 + 2.0).sin() * 0.9;
        if far > rim { return CLEAR; }
        // Ondas que salen del centro.
        let wave = ((far * 0.42 - s.time * 2.0) * std::f32::consts::TAU).sin();
        if far > rim - 0.6 { GORE.at(0.24) } else if wave > 0.9 { lit(0xE33A3F) } else { GORE.at(0.42 + wave * 0.12 + if (x + z) < -6.0 { 0.12 } else { 0.0 }) }
    });
    let b = piece(&mut m, "auSangre", form_floor(0.42), p!(0.0, 20.0, 0.0), clamp(form(0, [1.0 + sin(life() * 110.0) * 0.03 + &spikes * now() * 0.12, M::N(0.0), M::N(0.0), M::N(1.18), M::N(0.0)]), 0.0, 1.4));
    floor_card(b, [0.0; 3], 27.0, &pool);
    let flesh = brush(|s| {
        let flow = cloud(s.at[0] * 0.8 + s.at[2] * 0.6, s.at[1] * 0.9 + s.at[2] * 0.4 - s.time * 0.0, 7);
        // Mojada: una raya de luz por arriba y otra, más apagada, por el lado.
        let shine = (s.face == Face::Up && s.x == s.w / 3) || (s.face.side() && s.y == 1 && s.h > 4);
        if shine && flow > 0.3 { lit(if s.face == Face::Up { 0xFFC4BC } else { 0xF0474C }) } else { GORE.at(0.5 + (flow - 0.5) * 0.5 + bevel(s, 0.2)) }
    });
    const N: usize = 16;
    const LONG: f32 = 2.5;
    let bend = |r: f32| (LONG / r).to_degrees();
    for i in 0..2usize {
        let way = if i == 0 { 1.0 } else { -1.0 };
        let f = i as f32;
        let a = own(0) * way + f * 150.0;
        let high = if i == 0 { 21.0 } else { 11.0 };
        let at = spot(
            i,
            [
                ring(&a, 11.8, high + sin(&a * 2.0 + f * 90.0) * 3.8),
                p!(way * 7.6, 20.0 - f * 7.0 + sin(own(2)) * 1.4, -7.0),
                ring(&a, 9.5 + burst() * 5.0, 5.0 + f * 7.0 + burst() * 5.0),
                ring(&a, 9.2, 2.6 + f * 4.4),
                p!(way * 5.7, 29.0, 1.6),
            ],
        );
        let yaw = face(i, [along(&a, way), ahead(), along(&a, way), along(&a, way), ahead()]);
        let pitch = form(i, [cos(&a * 2.0 + f * 90.0) * -26.0 * way, sin(own(2) + 60.0) * 8.0, M::N(-20.0), M::N(0.0), M::N(-90.0)]);
        let ripple = move |j: usize, amp: f32| sin(own(2) - j as f32 * 58.0 + f * 120.0) * amp;
        for j in 0..N {
            let t = j as f32 / (N - 1) as f32;
            // Gorda por delante, con bultos, y al final se deshace en gotas.
            let thick = (2.35 - t * 1.75) * (0.8 + 0.34 * (j as f32 * 2.1 + f).sin().abs());
            let name = |j: usize| format!("auRio{i}_{j}");
            let z = LONG * j as f32;
            let b = if j == 0 {
                piece(&mut m, &name(0), at.clone(), [pitch.clone(), yaw.clone(), M::N(0.0)], by(i, [1.0, 0.95, 1.0, 0.95, 0.6]))
            } else {
                let b = m.bone(&name(j), &name(j - 1), [0.0, 0.0, z]);
                b.rotates(form(i, [ripple(j, 9.0), ripple(j + 1, 8.0), ripple(j, 9.0), ripple(j, 2.0), M::N(0.0)]), form(i, [bend(11.8) * way + ripple(j + 2, 4.0), ripple(j, 14.0), M::N(bend(10.0) * way), M::N(bend(9.2) * way), ripple(j, 11.0)]), "");
                b
            };
            if j < N - 4 {
                b.block([0.0, 0.0, z + LONG / 2.0], [thick, thick * 0.8, LONG * 1.2], &flesh);
                b.block([0.0, 0.0, z + LONG / 2.0], [thick * 0.62, thick * 1.14, LONG * 0.86], &flesh);
            } else {
                b.block([(j % 2) as f32 * 0.8 - 0.4, 0.2, z + LONG / 2.0], [thick * 1.3, thick * 1.3, thick * 1.7], &flesh);
            }
            if j == 0 {
                b.block([0.0, 0.0, -0.7], [1.7, 1.6, 1.6], &flesh);
                b.block([0.0, 0.0, -1.7], [0.9, 0.9, 1.1], &flesh);
            }
        }
    }
    // Púas que salen del charco, y gotas que suben.
    let thorn = brush(|s| if s.face.side() && s.x == 0 { lit(0xFF5A5A) } else { GORE.at(0.36 + s.uv()[1] * 0.3) });
    for i in 0..9usize {
        let f = i as f32;
        let a = f * 40.0 + (i % 2) as f32 * 9.0;
        let late = 0.2 + f * 0.012;
        let up = arc(&go(), late, late + 0.05, 0.6, 0.8) * now();
        let b = piece(&mut m, &format!("auPua{i}"), ring(&M::N(a), 8.6 + (i % 2) as f32 * 2.4, 0.0), p!(17.0, -90.0 - a, 0.0), M::N(1.0));
        // Escondidas no se ven: también se estrechan.
        let wide = clamp(&up * share(0, 0) * 9.0, 0.0, 1.0).to_string();
        b.motion.scale = [wide.clone(), (up * share(0, 0)).to_string(), wide];
        let tall = 8.0 + (i * 5 % 4) as f32 * 1.7;
        for (y, h, w) in [(0.0, 0.42, 1.9), (0.42, 0.32, 1.25), (0.74, 0.26, 0.6)] {
            b.block([0.0, tall * (y + h / 2.0), 0.0], [w, tall * h, w], &thorn);
        }
    }
    for i in 0..10usize {
        let (f, g) = (i as f32, i % 3);
        let t = rest(life() * (0.3 + (i % 4) as f32 * 0.05) + f * 0.29, 1.0);
        let a = f * 137.0 + life() * 16.0;
        let hop = &t * (1.0 - &t) * 4.0;
        let at = spot(g, [ring(&a, 7.0 + (i % 4) as f32 * 1.8, &t * 24.0), p!(sin(f * 77.0) * 6.0, 14.0 - &t * 12.0 + (i % 3) as f32 * 3.0, 4.0 + &t * 20.0), ring(&a, 5.0 + &t * 15.0, 2.0 + &hop * 10.0), ring(&a, 5.0 + (i % 3) as f32 * 2.0, &t * 9.0), p!(sin(&a) * 5.4, 25.0 - &t * 20.0, cos(&a) * 3.0)]);
        piece(&mut m, &format!("auGota{i}"), at, p!(0.0, life() * 90.0, 0.0), sin(&t * 180.0) * by(g, [1.0, 1.0, 1.25, 0.8, 0.6])).block([0.0; 3], [1.3, 1.5, 1.3], &flesh);
    }
    m
}

// --- lava ---

const MAGMA: Ramp = Ramp([0x8A1B04, 0xC93A06, 0xF4660E, 0xFF9A24, 0xFFD15A, 0xFFF6C2]);
const BASALT: Ramp = Ramp([0x120C0C, 0x1F1615, 0x302321, 0x453331, 0x5F4A46, 0x84695F]);

/// Anillo de lava: rocas partidas con el magma dentro, en un anillo inclinado
/// que se bambolea, como los de un planeta. Cada cierto tiempo entra en erupción.
/// Agachado, las rocas se juntan en un muro bajo; al saltar, el anillo se abre.
pub fn lava() -> Model {
    let erupt = own(1);
    let mut m = around(4.8, vec![(1, arc(&go(), 0.1, 0.22, 0.6, 0.94)), turning(0, [44.0, 100.0, 170.0, 30.0, 90.0], now() * 90.0)]);
    // El anillo entero: se inclina y se bambolea.
    let wobble = |v: f32, from: f32| sin(life() * v + from);
    let b = piece(
        &mut m,
        "auOrbita",
        spot(0, [p!(0.0, 14.5 + wobble(60.0, 0.0) * 1.2, 0.0), p!(0.0, 14.0, 6.0), p!(0.0, 9.0 + falling() * 10.0, 0.0), p!(0.0, 2.6, 0.0), p!(0.0, 19.0, 1.0)]),
        [by(0, [0.0, -34.0, 0.0, 0.0, 0.0]) + wobble(47.0, 0.0) * by(0, [15.0, 6.0, 8.0, 0.0, 3.0]), M::N(0.0), wobble(47.0, 90.0) * by(0, [15.0, 9.0, 8.0, 0.0, 3.0])],
        M::N(1.0),
    );
    // El río de magma entre las rocas.
    let flow = brush(|s| {
        let (x, z) = (s.at[0], s.at[2]);
        let far = (x * x + z * z).sqrt();
        let turn = (z.atan2(x) / std::f32::consts::TAU + 0.5) * 18.0;
        let n = loopy(far * 0.9 + 3.0, turn + s.time * 6.0, 18, 4);
        let band = 1.0 - ((far - 13.2) / 1.9).abs();
        let heat = band * 1.1 + (n - 0.5) * 1.3;
        if heat < 0.36 { CLEAR } else { MAGMA.glow(heat - 0.2) }
    });
    _ = b;
    let b = m.bone("auMagma", "auOrbita", [0.0; 3]);
    b.rotates("", own(0) * -1.0, "").scales(form(0, [1.0 + &erupt * now() * 0.1, M::N(0.72), 1.0 + burst() * 0.35, M::N(0.74), M::N(0.44)]));
    floor_card(b, [0.0; 3], 31.0, &flow);
    let rock = brush(|s| {
        let [u, v] = [s.at[0] + s.at[2] * 0.7, s.at[1] + s.at[2] * 0.4];
        let line = (cloud(u * 0.8, v * 0.8, 31) - cloud(u * 0.8 + 9.0, v * 0.8, 37)).abs();
        let beat = ((s.time + u * 0.05) * std::f32::consts::TAU).sin() * 0.02;
        if line < 0.085 + beat { MAGMA.glow(0.98 - line * 7.0) } else { BASALT.at(0.44 + bevel(s, 0.2) + (cloud(u * 1.7, v * 1.7, 5) - 0.5) * 0.4) }
    });
    for i in 0..11usize {
        let f = i as f32;
        let a = own(0) + f * (360.0 / 11.0);
        let big = [4.4, 3.2, 3.7, 2.8, 4.6, 3.0, 3.6, 4.2, 2.7, 3.8, 3.3][i];
        let toss = arc(&go(), 0.12 + f * 0.02, 0.3 + f * 0.02, 0.34 + f * 0.02, 0.56 + f * 0.02) * now();
        let r = form(0, [13.2 + wobble(80.0, f * 60.0) * 0.8 + &toss * 3.0, M::N(9.5), 13.2 + burst() * 6.0, M::N(9.8), M::N(5.8)]);
        let y = wobble(95.0, f * 97.0) * 0.9 + &toss * (11.0 + (i % 3) as f32 * 4.0);
        let b = m.bone(&format!("auRoca{i}"), "auOrbita", [0.0; 3]);
        let [x, y, z] = ring(&a, r, y);
        b.moves(x, y, z).rotates(life() * (34.0 + f * 3.0) + f * 50.0 + &toss * 300.0, life() * (27.0 + f * 5.0), "").scales(by(0, [1.0, 0.8, 1.0, 1.05, 0.46]));
        b.block([0.0; 3], [big, big * 0.82, big * 0.9], &rock);
        b.block([big * 0.34, big * 0.26, -big * 0.2], [big * 0.6, big * 0.6, big * 0.62], &rock).spun([0.0; 3], [20.0, 34.0, 12.0]);
    }
    // Goterones: caen del anillo; en erupción salen disparados.
    let drop = brush(|s| MAGMA.glow(0.95 - s.uv()[1] * 0.4));
    for i in 0..10usize {
        let (f, g) = (i as f32, i % 3);
        let t = rest(life() * (0.5 + (i % 4) as f32 * 0.08) + f * 0.31, 1.0);
        let a = own(0) * 0.0 + f * 137.0 + floor(life() * (0.5 + (i % 4) as f32 * 0.08) + f * 0.31) * 71.0;
        let at = spot(g, [ring(&a, 12.8 + &erupt * &t * 6.0, 13.5 - &t * &t * 13.0 + &erupt * &t * 16.0), p!(sin(&a) * 7.0, 13.0 - &t * &t * 12.0, 7.0 + &t * 18.0), ring(&a, 12.0 + &t * 8.0, 9.0 - &t * 14.0), ring(&a, 9.6, 3.0 + sin(&t * 180.0) * 6.0), p!(sin(&a) * 5.6, 22.0 - &t * 16.0, cos(&a) * 3.0)]);
        piece(&mut m, &format!("auGoteron{i}"), at, p!(0.0, life() * 80.0, 0.0), sin(&t * 180.0) * by(g, [1.0, 1.0, 1.1, 0.9, 0.55])).block([0.0; 3], [1.1, 1.9, 1.1], &drop);
    }
    m
}
