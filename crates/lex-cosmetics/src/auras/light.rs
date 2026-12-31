//! Auras de luz: finas, a los lados o pegadas al contorno, y el cuerpo siempre a la vista.

use super::beings::Trail;
use super::forces::lightning;
use super::realms::globe;
use super::*;
use crate::craft::P2;
use std::f32::consts::TAU;

/// Un número cualquiera entre 0 y 1 que cambia a saltos.
fn dice(step: &M, seed: f32) -> M {
    abs(sin(step * 97.3 + seed))
}

// --- energía dorada ---

pub(super) const BLAST: Ramp = Ramp([0xB34A06, 0xE88A10, 0xFFC02A, 0xFFE266, 0xFFF6B8, 0xFFFFFF]);

/// Solo el contorno de la llama: lenguas que suben por los lados y se juntan sobre la cabeza.
fn blaze(tall: f32) -> Paint {
    brush(move |s| {
        let v = s.at[1] / tall;
        if !(0.0..1.0).contains(&v) {
            return CLEAR;
        }
        let x = s.at[0] - (s.time * TAU + v * 6.0).sin() * 1.1 * v;
        let off = if x < 0.0 { 0.0 } else { 0.46 };
        let big = (v * 5.0 - s.time + off).rem_euclid(1.0);
        let small = (v * 11.0 - s.time * 2.0 + off * 1.7).rem_euclid(1.0);
        let body = 10.6 * (1.0 - v).powf(0.64) * (0.72 + 0.28 * (v * 5.0).min(1.0));
        let edge = body + big.powf(1.7) * 2.7 * (1.0 - v * 0.62) + small.powi(2) * 0.8 - 0.7;
        let d = edge - x.abs();
        // Fina arriba y algo más gorda abajo.
        let fat = 1.0 - v * 0.35;
        match d {
            d if d < 0.0 => CLEAR,
            d if d < 0.55 * fat => BLAST.glow(0.16),
            d if d < 1.15 * fat => BLAST.glow(0.42),
            d if d < 1.8 * fat => BLAST.glow(0.66),
            d if d < 2.4 * fat => BLAST.glow(0.94),
            // Hilos sueltos que suben por dentro.
            d if d < 6.0 && loopy(x * 2.2 + 30.0, v * 12.0 - s.time * 4.0, 4, 6) > 0.8 => BLAST.glow(0.5),
            _ => CLEAR,
        }
    })
}

/// Energía desatada: el contorno dorado de quien se enciende, y piedras que se levantan del
/// suelo. Cada cierto tiempo sube de golpe, con chispas.
pub fn unleashed() -> Model {
    const TALL: f32 = 46.0;
    let power = own(0);
    let mut m = around(4.4, vec![(0, arc(&go(), 0.02, 0.1, 0.8, 0.98) * now()), turning(1, [38.0, 50.0, 130.0, 40.0, 40.0], own(0) * 190.0)]);
    let shiver = sin(life() * 900.0) * 0.014;
    let look = blaze(TALL);
    let at = spot(0, [p!(0.0, -0.6, 0.0), p!(0.0, 0.0, 1.5), p!(0.0, -6.0 + falling() * 11.0, 0.0), p!(0.0, -0.4, 0.0), p!(0.0, 4.0, 0.0)]);
    let yaw = var("my") * (1.0 - share(1, 0) - share(4, 0));
    let b = placed(&mut m, "auContorno", at, [by(0, [0.0, -38.0, 0.0, 0.0, 0.0]), yaw, M::N(0.0)], form(0, [1.0 + &power * 0.18 + &shiver, 0.88 + &shiver, 1.0 + burst() * 0.2 + &shiver, 0.74 + &shiver, M::N(0.52)]));
    card(b, [0.0, TALL / 2.0, 0.0], 29.0, TALL, &look);
    // En marcha se ve también de lado.
    let turned = look.clone();
    let side = brush(move |s| turned(&Spot { at: [s.at[2], s.at[1], 0.0], ..*s }));
    let b = m.bone("auContornoB", "auContorno", [0.0; 3]);
    b.scales(clamp(share(1, 0), 0.0, 1.0));
    side_card(b, [0.0, TALL / 2.0, 0.0], 29.0, TALL, &side);
    // El suelo cede: un aro fino con sus rayas.
    let ground = brush(|s| {
        let (x, z) = (s.at[0], s.at[2]);
        let (far, turn) = (x.hypot(z), z.atan2(x) / TAU + 0.5);
        let run = (far / 12.0 - s.time).rem_euclid(1.0);
        let ray = (turn * 28.0).fract();
        if (far - 11.4).abs() < 0.3 { BLAST.glow(0.6) } else if (8.6..13.4).contains(&far) && (ray - 0.5).abs() < 0.09 && run < 0.6 { BLAST.glow(0.34) } else { CLEAR }
    });
    let b = placed(&mut m, "auPresion", p!(0.0, 0.35, 0.0), p!(0.0, own(1) * -0.4, 0.0), &power * share(0, 0) * 1.2);
    floor_card(b, [0.0; 3], 27.0, &ground);
    let stone = brush(|s| if s.face == Face::Down { BLAST.glow(0.5) } else { mix(rgb(0x5E5148), rgb(0x9C8A78), cloud(s.at[0] * 1.4 + 9.0, s.at[1] * 1.4 + s.at[2], 5) * 0.8 + if s.face == Face::Up { 0.3 } else { 0.0 }) });
    for i in 0..8usize {
        let (f, g) = (i as f32, i % 3);
        let t = rest(life() * (0.3 + (i % 3) as f32 * 0.07) + f * 0.37, 1.0);
        let a = own(1) + f * 45.0;
        let r = 8.4 + (i % 3) as f32 * 1.7;
        let at = spot(
            g,
            [
                ring(&a, r, &t * 23.0),
                p!((f - 3.5) * 2.0, 3.0 + (i * 3 % 8) as f32 * 3.0, 6.0 + &t * 15.0),
                ring(&a, 4.0 + &t * 8.0, &t * -9.0 + 3.0),
                ring(&a, 7.6, &t * 9.0),
                p!(if i % 2 == 0 { 4.6 } else { -4.6 }, 6.0 + &t * 20.0, 1.0),
            ],
        );
        let b = placed(&mut m, &format!("auPiedra{i}"), at, [life() * 80.0 + f * 40.0, life() * 55.0 + f * 70.0, M::N(0.0)], sin(&t * 180.0) * by(g, [1.0, 0.8, 0.9, 0.7, 0.4]));
        let big = 1.1 + (i * 5 % 4) as f32 * 0.32;
        b.block([0.0; 3], [big, big * 0.8, big * 0.9], &stone);
    }
    let zap = [lightning(8.0, 15.0, 8, 61, &[1, 2, 5]), lightning(8.0, 15.0, 8, 67, &[0, 3, 6])];
    for i in 0..4usize {
        let f = i as f32;
        let step = floor(life() * 5.0 + f * 0.4);
        let at = ring(&(&step * 137.0 + f * 90.0), 7.5 + (i % 2) as f32 * 2.0, 4.0 + dice(&step, f * 31.0) * 16.0);
        let b = placed(&mut m, &format!("auChispa{i}"), at, [M::N(0.0), var("my"), dice(&step, f * 77.0) * 90.0 - 45.0], own(0));
        card(b, [0.0, 7.5, 0.0], 8.0, 15.0, &zap[i % 2]);
    }
    m
}

// --- cometas ---

/// Tres cometas en órbita, con la cola larga y fina. Cada cierto tiempo suben trenzados por
/// encima de tu cabeza y vuelven a caer.
pub fn comets() -> Model {
    const N: usize = 11;
    const LONG: f32 = 2.1;
    const TAILS: [Ramp; 3] = [
        Ramp([0x0B2A8A, 0x1657D8, 0x1FA2FF, 0x5FE0FF, 0xC4FAFF, 0xFFFFFF]),
        Ramp([0x7A2A04, 0xC95A08, 0xFF9A1C, 0xFFCF4A, 0xFFF0AE, 0xFFFFFF]),
        Ramp([0x4A0B7A, 0x8A18C9, 0xD63AF0, 0xFF7FE6, 0xFFCDF6, 0xFFFFFF]),
    ];
    let climb = own(1);
    let mut m = around(4.8, vec![(1, arc(&go(), 0.04, 0.4, 0.58, 0.9) * now()), turning(0, [118.0, 130.0, 250.0, 165.0, 130.0], own(1) * 300.0), (2, rest(own(2) + var("dt") * 260.0, 3600.0))]);
    let bend = |r: f32| (LONG / r).to_degrees();
    for (i, tones) in TAILS.into_iter().enumerate() {
        let (f, g) = (i as f32, i % 3);
        let way = if i == 1 { -1.0 } else { 1.0 };
        let far = 11.8 + f * 0.5;
        let a = own(0) * way + f * 120.0;
        let tilt = &a + f * 130.0;
        let high = [8.0, 17.0, 26.0][i];
        let r = far - &climb * 5.0;
        let at = spot(
            g,
            [
                [cos(&a) * &r, high + sin(&tilt) * 4.4 * (1.0 - &climb) + &climb * (30.0 + f * 5.0 - high), sin(&a) * &r],
                p!([7.2, -7.2, 0.0][i], [20.0, 13.0, 36.0][i] + sin(own(2) + f * 120.0) * 1.4, -4.0),
                ring(&a, 9.0 + burst() * 5.0, 4.0 + f * 10.0 + falling() * 6.0),
                ring(&a, 9.0, 1.4 + f * 3.4),
                p!([5.2, -5.2, 0.0][i], [30.0, 26.0, 34.0][i], [0.0, 0.0, 4.6][i]),
            ],
        );
        let yaw = face(g, [along(&a, way), ahead(), along(&a, way), along(&a, way), ahead()]);
        let pitch = form(g, [cos(&tilt) * (-20.0 * way) * (1.0 - &climb), sin(own(2) + f * 120.0 + 60.0) * 6.0, M::N(-22.0), M::N(0.0), M::N(-90.0)]);
        let swim = move |j: usize, amp: f32| sin(own(2) - j as f32 * 46.0 + f * 90.0) * amp;
        let side = |j: usize| form(g, [bend(far) * way + own(1) * (bend(6.9) - bend(far)) * way, swim(j, 7.0), M::N(bend(10.5) * way), M::N(bend(9.0) * way), swim(j, 6.0)]);
        let up = |j: usize| form(g, [swim(j, 2.0), swim(j + 2, 3.0), M::N(0.0), M::N(0.0), M::N(0.0)]);
        let star = brush(move |s| {
            // Cuatro puntas finas.
            let (u, v) = (s.at[0].hypot(s.at[2]), s.at[1].abs());
            let d = 1.0 - (u / 3.9).max(0.0).sqrt() - (v / 3.9).max(0.0).sqrt();
            if d < 0.0 { CLEAR } else { tones.glow(0.52 + d * 1.1) }
        });
        let core = brush(move |s| if s.edge() { tones.glow(0.78) } else { lit(0xFFFFFF) });
        Trail { name: format!("auCometa{i}_"), n: N, long: LONG, side: &side, up: &up }.free(&mut m, at, [pitch, yaw, M::N(0.0)], by(g, [1.0, 0.92, 1.0, 0.86, 0.56]), |j, b| {
            let t = j as f32 / (N - 1) as f32;
            if j == 0 {
                globe(b, 1.05, &core);
                card(b, [0.0; 3], 7.8, 7.8, &star);
                side_card(b, [0.0; 3], 7.8, 7.8, &star);
            }
            let thick = 1.5 * (1.0 - t).powf(1.25) + 0.16;
            let tail = brush(move |s| {
                let v = (s.at[2] / LONG / N as f32).clamp(0.0, 1.0);
                // Al final se deshace en chispas.
                if v > 0.62 && chance(s.x + (s.at[2] * 3.0) as i32, s.y, 9) < (v - 0.62) * 2.0 { CLEAR } else { tones.glow(0.92 - v * 0.95) }
            });
            b.block([0.0, 0.0, LONG * (j as f32 + 0.5)], [thick, thick, LONG * 1.12], &tail);
        });
    }
    m
}

// --- corriente de agua ---

const DEEP: Ramp = Ramp([0x0B2352, 0x133F8C, 0x1D66C4, 0x3A9AE8, 0x8CD2F8, 0xF4FCFF]);

/// Agua pintada con pincel: azules planos, rayas claras que corren y espuma por arriba.
/// `long` es lo que mide entera; se afina hacia el final.
fn brushed(long: f32) -> Paint {
    brush(move |s| {
        const P: f32 = 10.0;
        let (u, h) = (s.at[2], s.at[1]);
        let run = u / P - s.time;
        let thin = (1.0 - (u / long).powi(2) * 0.86) * (0.5 + 0.5 * (u / 5.0).min(1.0));
        let crest = 2.5 + ((run * 2.0).rem_euclid(1.0).powf(1.8) - 0.4) * 1.0;
        let foot = -2.5 - ((run * 3.0 + 0.3) * TAU).sin() * 0.36;
        let (top, low) = (crest * thin, foot * thin);
        if h > top || h < low {
            return CLEAR;
        }
        let far = top - h;
        let curl = ((run * 4.0) * TAU).sin() * 0.22;
        if far < (0.85 + curl) * thin {
            return if far < 0.3 || chance((u * 3.0) as i32, (h * 3.0) as i32, 3) > 0.16 { lit(0xFFFFFF) } else { lit(0xBFE8FC) };
        }
        if far < (1.2 + curl) * thin {
            return rgb(0x0E3274);
        }
        let t = (h - low) / (top - low);
        // Tres rayas de pincel, cada una a su paso.
        for (at, amp, times, off, color) in [(0.6, 0.07, 1.0, 0.0, 0x9ADCFB), (0.4, 0.08, 2.0, 0.35, 0xE4F7FF), (0.2, 0.05, 1.0, 0.7, 0x5FB6F2)] {
            let line = at + ((run * times + off) * TAU).sin() * amp;
            let gap = ((run * times + off) * TAU * 1.0).cos() > -0.55;
            if gap && (t - line).abs() < 0.05 {
                return lit(color);
            }
        }
        DEEP.at(0.1 + t * 0.62 + ((run * 2.0 + t) * TAU).sin() * 0.06)
    })
}

/// La cresta que va delante: una garra de espuma que se riza.
fn claw_of_foam(back: bool) -> Paint {
    brush(move |s| {
        let p = [s.at[2], s.at[1]];
        // El rizo: una espiral que se abre hacia atrás.
        let c = [-1.2, 1.3];
        let (dx, dy) = (p[0] - c[0], p[1] - c[1]);
        let (r, a) = (dx.hypot(dy), (dy.atan2(-dx) / TAU + 1.0).fract());
        let edge = 1.5 + a * 3.0;
        let wide = 0.7 + a * 1.9;
        let body = r < edge && r > edge - wide && a > 0.06;
        let tooth = ((a * 13.0).fract() - 0.5).abs();
        let foam = r >= edge - 0.1 && r < edge + 0.75 - tooth * 1.5 && a > 0.08 && a < 0.8;
        if foam || (body && r > edge - 0.6) {
            lit(if back { 0xCDEEFD } else { 0xFFFFFF })
        } else if body {
            let line = ((edge - r) * 1.5 + a * 2.0).fract() < 0.3;
            if line { lit(0x9ADCFB) } else { DEEP.at(0.3 + (r / edge) * 0.4 - if back { 0.16 } else { 0.0 }) }
        } else {
            CLEAR
        }
    })
}

/// Corriente: una cinta de agua te rodea en espiral, de los hombros a los pies, con su cresta
/// de espuma delante. Cada cierto tiempo gira deprisa y sube. Agachado se enrosca en el suelo.
pub fn tide() -> Model {
    const N: usize = 25;
    const LONG: f32 = 2.4;
    const FAR: f32 = 10.8;
    // Lo que baja, en grados, y lo que gira de un trozo al siguiente.
    let slope = [18.5f32, 18.5, 14.0, 3.2, 18.5];
    let step = (LONG * 18f32.to_radians().cos() / FAR).to_degrees();
    let whirl = own(1);
    let mut m = around(4.8, vec![(1, arc(&go(), 0.04, 0.26, 0.74, 0.96) * now()), turning(0, [66.0, 90.0, 190.0, 90.0, 90.0], own(1) * 250.0)]);
    let at = spot(0, [p!(0.0, drift(52.0, 0.0) * 0.9 + &whirl * 5.0, 0.0), p!(0.0, 6.0, 5.0), p!(0.0, -4.0 + falling() * 9.0, 0.0), p!(0.0, 0.0, 0.0), p!(0.0, 12.0, 0.6)]);
    let sway = drift(44.0, 90.0);
    placed(&mut m, "auCorrienteEje", at, [form(0, [&sway * 4.0, -34.0 + &sway * 4.0, &sway * 6.0, M::N(0.0), M::N(0.0)]), M::N(0.0), sway * 3.0], form(0, [M::N(1.0), M::N(0.84), 1.0 + burst() * 0.2, M::N(0.88), M::N(0.44)]));
    let a = own(0);
    let water = brushed(LONG * N as f32);
    let name = |j: usize| format!("auAgua{j}");
    for j in 0..N {
        let z = LONG * j as f32;
        let b = if j == 0 {
            let [x, y, z] = ring(&a, FAR, by(0, [26.0, 24.0, 25.0, 4.4, 26.0]));
            // Va hacia donde gira, con el morro hacia arriba.
            let b = m.bone(&name(0), "auCorrienteEje", [0.0; 3]);
            b.moves(x, y, z).rotates(by(0, slope.map(|s| -s)), 180.0 - &a, "");
            b
        } else {
            let b = m.bone(&name(j), &name(j - 1), [0.0, 0.0, z]);
            let wave = sin(life() * 150.0 - j as f32 * 58.0);
            b.rotates(&wave * 2.2, step * 18f32.to_radians().cos() + &wave * 1.6 + own(1) * 1.6, by(j % 3, slope.map(|s| step * s.to_radians().sin())));
            b
        };
        side_card(b, [0.0, 0.0, z + LONG / 2.0], LONG + 0.1, 7.0, &water);
        // Una segunda capa por dentro le da cuerpo.
        if j < N - 5 && j % 2 == 0 {
            let foam = brush(move |s| if chance((s.at[2] * 2.0) as i32, 5, 8) > 0.3 { lit(if s.face == Face::Up { 0xFFFFFF } else { 0xCDEEFD }) } else { CLEAR });
            let thin = 1.0 - (z / (LONG * N as f32)).powi(2) * 0.86;
            b.block([0.0, 2.1 * thin, z + LONG / 2.0], [1.0, 0.5, LONG * 0.9], &foam);
        }
        if j == 0 {
            for (x, back) in [(0.0, false), (-0.7, true), (0.7, true)] {
                side_card(b, [x, 1.0, -0.4], 10.0, 10.0, &claw_of_foam(back));
            }
        }
    }
    let drop = brush(|s| if s.face == Face::Up || s.y == 0 { lit(0xFFFFFF) } else { lit(0x7CCBF6) });
    for i in 0..9usize {
        let f = i as f32;
        let t = rest(life() * (0.62 + (i % 3) as f32 * 0.12) + f * 0.31, 1.0);
        let from = &a - f * 34.0;
        let [x, y, z] = ring(&from, FAR + 0.6 + &t * 3.0, by(0, [25.0 - f * 2.0, 23.0 - f * 2.0, 24.0 - f * 2.0, 4.0, 25.0 - f * 2.0]) + &t * 5.0 - &t * &t * 12.0);
        let b = m.bone(&format!("auGota{i}"), "auCorrienteEje", [0.0; 3]);
        b.moves(x, y, z).rotates(&t * 200.0, "", &t * 140.0).scales(1.0 - &t * 0.8);
        let big = 0.9 - (i % 3) as f32 * 0.2;
        b.block([0.0; 3], [big; 3], &drop);
    }
    m
}

// --- escudo de panal ---

/// La celda: solo la línea, sus seis nudos y una marca dentro.
fn cell(seed: u32) -> Paint {
    brush(move |s| {
        let (x, y) = (s.at[0], s.at[1]);
        let far = (x.abs() * 0.866 + y.abs() * 0.5).max(y.abs());
        let corner = (0..6).map(|k| (k as f32 * 60.0).to_radians().sin_cos()).map(|(q, c)| (x - c * 5.0).hypot(y - q * 5.0)).fold(9.0f32, f32::min);
        let sweep = ((s.time - y / 12.0 + seed as f32 * 0.21).rem_euclid(1.0) - 0.5).abs() < 0.09;
        if far > 4.55 {
            return CLEAR;
        }
        if corner < 0.95 {
            return lit(0xFFFFFF);
        }
        if far > 4.05 {
            return lit(if sweep { 0xFFFFFF } else { 0x35D8FF });
        }
        // Dentro, puntos sueltos y la raya que la recorre.
        if far > 2.95 && far < 3.3 && ((y.atan2(x) / TAU * 18.0).rem_euclid(1.0) < 0.42) {
            return lit(0x2184F0);
        }
        if sweep && s.x % 2 == 0 { lit(0x8FEBFF) } else { CLEAR }
    })
}

/// Escudo de panal: celdas de luz que se encienden por turnos a tu alrededor. Al recibir un
/// golpe, y cada cierto tiempo, se cierran todas.
pub fn honeycomb() -> Model {
    let shut = own(1);
    let mut m = around(4.6, vec![(1, max(arc(&go(), 0.06, 0.2, 0.8, 0.95) * now(), var("mh"))), turning(0, [16.0, 22.0, 90.0, 24.0, 20.0], own(1) * 60.0)]);
    let looks = [cell(1), cell(2), cell(3)];
    for i in 0..16usize {
        let (row, col) = (i / 8, i % 8);
        let (f, g) = (i as f32, i % 3);
        let a = own(0) + (col as f32 + row as f32 * 0.5) * 45.0;
        let high = [10.0, 22.5][row];
        // Cada una se enciende un rato; nunca más de seis a la vez.
        let turn = rest(life() * 0.21 + (i * 7 % 16) as f32 / 16.0, 1.0);
        let on = max(arc(&turn, 0.0, 0.06, 0.26, 0.34), own(1));
        let k = if i % 2 == 0 { 1.0 } else { -1.0 };
        let line = (i / 2) as f32;
        let at = spot(
            g,
            [
                ring(&a, 12.2 - &shut * 1.0 + var("mh") * 2.0, high + drift(40.0, f * 40.0) * 0.6),
                p!(k * (6.5 + (line - 3.5).abs() * 1.6), 27.0 - line * 3.6, -3.0 + line * 2.4),
                ring(&a, 11.0 + burst() * 4.0, high - 9.0 + falling() * 8.0),
                ring(&a, 9.4, 4.0 + row as f32 * 8.6),
                p!(k * 5.6, 29.0 - line * 3.2, 0.6),
            ],
        );
        let yaw = face(g, [outward(&a), [M::N(-k), M::N(-0.4)], outward(&a), outward(&a), [M::N(-k), M::N(0.0)]]);
        let pitch = form(g, [M::N(if row == 0 { 7.0 } else { -7.0 }), M::N(0.0), M::N(if row == 0 { 24.0 } else { -4.0 }), M::N(if row == 0 { 4.0 } else { -24.0 }), M::N(0.0)]);
        let size = on * by(g, [1.0, 0.8, 1.0, 0.82, 0.42]);
        let b = placed(&mut m, &format!("auCelda{i}"), at, [pitch, yaw, M::N(0.0)], size);
        card(b, [0.0; 3], 10.6, 9.4, &looks[i % 3]);
    }
    m
}

// --- relámpago negro ---

/// Un rayo negro con el filo rojo, y en cada dibujo otro.
fn flash(wide: f32, tall: f32, frames: usize, seed: u32, dark: &'static [usize]) -> Paint {
    use crate::craft::{jagged, near};
    let bolts: Vec<Vec<Vec<P2>>> = (0..frames)
        .map(|f| {
            let s = seed * 37 + f as u32 * 11;
            let main = jagged([(chance(3, 2, s) - 0.5) * wide * 0.5, 0.3], [(chance(1, 2, s) - 0.5) * wide * 0.5, tall - 0.3], wide * 0.3, 4, s);
            let mut all = vec![main.clone()];
            for (i, at) in [4usize, 9, 12].into_iter().enumerate() {
                let from = main[at];
                let side = if chance(i as i32, 5, s) > 0.5 { 1.0 } else { -1.0 };
                let to = [(from[0] + side * wide * (0.24 + chance(i as i32, 6, s) * 0.2)).clamp(-wide * 0.46, wide * 0.46), (from[1] + tall * (chance(i as i32, 7, s) - 0.5) * 0.4).clamp(0.4, tall - 0.4)];
                all.push(jagged(from, to, wide * 0.08, 2, s + i as u32));
            }
            all
        })
        .collect();
    brush(move |s| {
        let f = ((s.time * frames as f32) + 0.01) as usize % frames;
        if dark.contains(&f) {
            return CLEAR;
        }
        let best = bolts[f].iter().enumerate().map(|(i, line)| (near(line, [s.at[0], s.at[1]]), i)).map(|((d, t), i)| if i == 0 { d } else { d * (1.2 + t) + 0.08 }).fold(9.0f32, f32::min);
        match best {
            d if d < 0.24 => rgb(0x060207),
            d if d < 0.44 => lit(0xFFE3E6),
            d if d < 0.72 => lit(0xFF2440),
            d if d < 0.98 => lit(0x8E0620),
            _ => CLEAR,
        }
    })
}

/// Relámpago negro: descargas negras de filo rojo que saltan pegadas al cuerpo, y nada más.
/// Cada cierto tiempo revientan todas a la vez.
pub fn blackflash() -> Model {
    const F: usize = 8;
    let blow = own(0);
    let mut m = around(3.0, vec![(0, max(arc(&go(), 0.1, 0.16, 0.5, 0.75) * now(), burst()))]);
    let small = [flash(6.0, 9.0, F, 3, &[2, 3, 6]), flash(6.0, 9.0, F, 5, &[0, 1, 5]), flash(6.0, 9.0, F, 9, &[4, 6, 7])];
    let large = [flash(9.0, 21.0, F, 13, &[3]), flash(9.0, 21.0, F, 17, &[6])];
    for i in 0..11usize {
        let (f, g) = (i as f32, i % 3);
        let k = if i % 2 == 0 { 1.0 } else { -1.0 };
        // A cada poco, en otro sitio.
        let step = floor(life() * 3.1 + f * 0.37);
        let (u, v, w) = (dice(&step, f * 53.0), dice(&step, f * 17.0 + 40.0), dice(&step, f * 29.0 + 80.0));
        let at = spot(
            g,
            [
                p!(k * (4.6 + &u * 3.8), 2.0 + &v * 27.0, &w * 7.0 - 3.5),
                p!(k * (3.0 + &u * 5.0), 5.0 + &v * 22.0, 3.0 + &w * 13.0),
                p!(k * (3.0 + &u * 7.0), &v * 16.0 - 6.0 + falling() * 14.0, &w * 9.0 - 4.5),
                p!(k * (4.0 + &u * 5.0), &v * 12.0, &w * 8.0 - 4.0),
                p!(k * (3.4 + &u * 1.6), 5.0 + &v * 22.0, 1.4),
            ],
        );
        let roll = &w * 130.0 - 65.0;
        let yaw = var("my") * (1.0 - share(4, g));
        let b = placed(&mut m, &format!("auNegro{i}"), at, [M::N(0.0), yaw, roll], by(g, [0.9, 0.96, 0.96, 0.8, 0.4]) * (0.7 + &u * 0.5));
        card(b, [0.0; 3], 6.0, 9.0, &{
            // El dibujo va centrado en su sitio.
            let look = small[i % 3].clone();
            brush(move |s| look(&Spot { at: [s.at[0], s.at[1] + 4.5, 0.0], ..*s }))
        });
    }
    // El estallido: seis a la vez, desde el pecho hacia fuera.
    for i in 0..6usize {
        let f = i as f32;
        let turn = f * 60.0 + 30.0 + floor(life() * 4.0) * 23.0;
        let at = spot(0, [p!(0.0, 17.0, 2.0), p!(0.0, 17.0, 4.0), p!(0.0, 6.0, 0.0), p!(0.0, 9.0, 2.0), p!(0.0, 18.0, 2.0)]);
        let b = placed(&mut m, &format!("auEstallido{i}"), at, [M::N(0.0), var("my") * (1.0 - share(4, 0)), turn], &blow * by(0, [0.92, 0.8, 0.9, 0.7, 0.34]));
        card(b, [0.0, 14.5, 0.0], 9.0, 21.0, &{
            let look = large[i % 2].clone();
            brush(move |s| look(&Spot { at: [s.at[0], s.at[1] - 4.0, 0.0], ..*s }))
        });
    }
    m
}
