//! Capas con relieve de lugares: el volcán, la pagoda, la ciudad de noche, la fortaleza de
//! hielo, el cementerio y el planeta de los anillos.

use std::f32::consts::TAU;

use super::relief::*;
use crate::carve::*;
use crate::craft::{P2, jagged, near};
use crate::forge::letters;
use crate::model::Model;
use crate::paint::{BONE, CLEAR, GOLD, ICE, Ramp, chance, cloud, lit, rgb, smoke};

/// Un volcán en plena erupción: la lava baja por la ladera y gotea por el bajo.
pub fn volcano() -> Model {
    const ROCK: Ramp = Ramp([0x1A1216, 0x2E2127, 0x473338, 0x654A4B, 0x8C6A64, 0xBE978A]);
    const LAVA: [u32; 4] = [0xFFF4B0, 0xFFC23C, 0xFF7A1C, 0xC93410];
    // La ladera: por dónde va el borde a cada lado, y cuánto sobresale (es medio cono).
    fn slope(x: f32) -> f32 {
        let a = x.abs();
        if a < 1.15 { 17.5 - (1.15 - a) * 0.75 } else { 8.4 + 9.1 * (1.0 - (a - 1.15) / 4.6).max(0.0).powf(1.55) + (x * 3.1).sin() * 0.14 }
    }
    fn tall(p: P2) -> f32 {
        let half = 1.15 + 4.6 * (1.0 - ((p[1] - 8.4) / 9.1).clamp(0.0, 1.0).powf(1.0 / 1.55));
        0.35 + 1.45 * (1.0 - (p[0] / half).powi(2)).max(0.0).sqrt() * (half / 5.75).powf(0.6)
    }
    let sky = |p: P2, _: f32| {
        let t = (24.0 - p[1]) / 13.0;
        let ash = smoke(p[0] * 0.34, p[1] * 0.5, 14);
        let base = fade(&[0x0C0709, 0x1C0D10, 0x3A1212, 0x6A1D12, 0xA83A14, 0xE86C1E, 0xFFB04A], t + (ash - 0.5) * 0.3, p);
        if random(p, 9) > 0.994 { rgb(0xFF9A3A) } else { base }
    };
    let rock = |d: &Dot| {
        // Crestas que bajan desde la cima, con luz a un lado.
        let run = d.at[0] / (1.2 + (17.6 - d.at[1]).max(0.0) * 0.42);
        let ridge = (run * 5.2 + cloud(d.at[0] * 0.8, d.at[1] * 0.6, 22) * 1.6).sin();
        if d.far < 0.16 {
            // El borde, encendido por el cielo de detrás.
            return rgb(0xE0702E);
        }
        if d.at[1] > 15.4 && chance((d.at[0] * 4.0).floor() as i32, (d.at[1] * 4.0).floor() as i32, 3) > 0.62 {
            return rgb(0xB2401C);
        }
        ROCK.at(0.44 + ridge * 0.3 - run * 0.1 + d.grain(0.16, 8))
    };
    let drip = |x: f32| {
        // Goterones de distinto largo.
        let i = ((x + 5.0) / 0.95).floor();
        let u = ((x + 5.0) / 0.95).fract() * 2.0 - 1.0;
        let long = 0.35 + chance(i as i32, 0, 77) * 1.7;
        8.35 - long * (1.0 - u * u).max(0.0).sqrt()
    };
    // Dos relámpagos dentro de la ceniza: solo se ven cuando saltan.
    let bolts = [(jagged([-3.6, 23.2], [-0.9, 18.8], 0.8, 3, 5), 0.1), (jagged([3.5, 22.8], [1.2, 18.6], 0.8, 3, 9), 0.55)];
    let ash = move |low: u32| {
        let bolts = bolts.clone();
        move |d: &Dot| {
            let up = (d.d * TAU).sin();
            let close = (1.0 - (d.at[1] - 17.6) / 6.4).clamp(0.0, 1.0);
            let p = [d.at[0], d.at[1]];
            for (line, on) in &bolts {
                if (d.time - on).rem_euclid(1.0) < 0.26 {
                    let far = near(line, p).0;
                    if far < 0.34 {
                        return lit(if far < 0.16 { 0xFFFFFF } else { 0xB79BFF });
                    }
                }
            }
            // El cráter la alumbra por debajo.
            let glow = (-up * 0.6 + 0.1) * close + if d.far < 0.2 { 0.06 } else { 0.0 };
            if glow > 0.42 + mesh(p) * 0.3 {
                return rgb(0xFF8A30);
            }
            if glow > 0.24 + mesh(p) * 0.3 {
                return rgb(0xB23A18);
            }
            fade(&[0x82727A, 0x5E5059, 0x3E3239, low], 0.5 - up * 0.42 + (cloud(d.at[0] * 1.6, d.at[1] * 1.6, 5) - 0.5) * 0.5, p)
        }
    };
    let billow = |far: f32| if far < 0.3 { 0.0 } else if far < 0.8 { 0.35 } else { 0.7 };
    // Un río de lava: pegado a la ladera, un pelo por encima.
    let river = |line: &[P2], wide: P2| {
        let line = crate::craft::curve(line, 26);
        Shape::new(
            [-6.0, 7.0, 0.0],
            [6.0, 18.0, 2.6],
            move |v| {
                let (d, t) = near(&line, [v[0], v[1]]);
                let far = wide[0] + (wide[1] - wide[0]) * t - d;
                Hit { on: far > 0.0 && v[2] > 0.0 && v[2] <= tall([v[0], v[1]]) + 0.3, far, t, d: t * 9.0 }
            },
            |d| {
                // Va hacia abajo: lo más caliente, en el centro.
                let wave = ((d.d * 0.55 - d.time) * TAU).sin() * 0.16 + (cloud(d.at[0] * 2.6, d.at[1] * 2.0 + d.time * 2.0, 6) - 0.5) * 0.4;
                let heat = d.far * 1.9 + wave + 0.25;
                lit(LAVA[if heat > 0.95 { 0 } else if heat > 0.6 { 1 } else if heat > 0.32 { 2 } else { 3 }])
            },
        )
        .lit()
    };
    let spray = |to: P2, high: f32, r: f32| {
        let line = (0..=8)
            .map(|i| {
                let t = i as f32 / 8.0;
                ([to[0] * t, 16.8 + (to[1] - 16.8) * t + high * 4.0 * t * (1.0 - t), 1.1 + t * 0.6], r * (1.0 - t * 0.35))
            })
            .collect();
        vein(line, 1.0, |d| lit(LAVA[if d.t < 0.3 { 0 } else if d.t < 0.65 { 1 } else { 2 }])).lit()
    };
    cut(move |p| p[1] > 8.6, sky)
        .with([
            puffs(vec![[-4.6, 22.6, 1.5], [-3.0, 21.6, 1.5], [3.2, 21.9, 1.6], [4.7, 22.9, 1.5], [-5.4, 23.6, 1.0], [5.4, 23.9, 1.0]], 0.5, billow, ash(0x241A1F)),
            puffs(vec![[0.0, 18.8, 0.9], [-0.7, 19.8, 1.3], [0.9, 20.2, 1.4], [-1.6, 21.1, 1.5], [1.7, 21.6, 1.6], [0.0, 22.3, 1.7], [-2.6, 22.9, 1.4], [2.8, 23.3, 1.3], [0.2, 23.8, 1.4]], 1.0, billow, ash(0x2A2026)),
        ])
        .with([below(-5.0, 5.0, |_| 8.25, slope, |p, _| tall(p) + (((p[0] / (1.2 + (17.6 - p[1]).max(0.0) * 0.42)) * 5.2).sin() * 0.22).max(0.0), rock)])
        // La boca, llena hasta el borde.
        .with([flat((0..12).map(|i| (i as f32 / 12.0 * TAU).sin_cos()).map(|(s, c)| [c * 1.05, 16.95 + s * 0.42]).collect(), raised(1.15), |d| lit(LAVA[if d.far > 0.2 { 0 } else { 1 }])).lit()])
        .with([
            river(&[[0.05, 16.8], [-0.5, 15.2], [0.35, 13.4], [-0.45, 11.4], [0.25, 9.6], [0.1, 8.1]], [0.42, 0.86]),
            river(&[[-0.4, 15.0], [-1.5, 13.2], [-1.7, 11.6], [-3.0, 10.0], [-3.2, 8.1]], [0.26, 0.52]),
            river(&[[0.3, 13.6], [1.5, 12.2], [1.9, 10.6], [3.2, 9.4], [3.5, 8.1]], [0.24, 0.5]),
        ])
        .with([spray([-2.7, 16.6], 1.5, 0.2), spray([2.9, 16.2], 1.6, 0.2), spray([-1.5, 18.6], 0.7, 0.16), spray([1.4, 19.0], 0.6, 0.16)])
        .with([[-2.9, 18.4, 0.3], [2.6, 18.8, 0.34], [-3.9, 16.4, 0.26], [3.9, 16.8, 0.28]].map(|[x, y, r]| ball([x, y, 1.0], [r; 3], |d| if d.y < 0.0 { rgb(0xFF8A2A) } else { rgb(0x4A363A) })))
        // El bajo, de lava que cae.
        .with([below(-5.0, 5.0, drip, |x| 8.75 + (x * 2.3).sin() * 0.14, raised(0.6), |d| {
            let heat = 0.5 + ((d.at[1] * 0.5 + d.time + chance((d.at[0] * 1.05) as i32, 1, 7)) * TAU).sin() * 0.3 - (8.5 - d.at[1]).max(0.0) * 0.2;
            lit(LAVA[if heat > 0.7 { 0 } else if heat > 0.42 { 1 } else if heat > 0.12 { 2 } else { 3 }])
        })
        .lit()])
        .sew()
}

/// Una hoja de arce, con su rabillo.
fn maple(at: [f32; 3], size: f32, turn: f32, tones: Ramp) -> Shape {
    let half: [P2; 9] = [[0.0, 1.0], [0.16, 0.55], [0.4, 0.66], [0.38, 0.3], [0.98, 0.42], [0.62, -0.02], [0.72, -0.3], [0.2, -0.3], [0.09, -0.75]];
    let line = both(&half.map(|p| [p[0] * size, p[1] * size]));
    flat(line, raised(at[2]), move |d| {
        let (x, y) = (d.x / size, d.y / size);
        let vein = x.abs() < 0.07 || (y - x.abs() * 0.45 + 0.05).abs() < 0.07;
        tones.at(if vein { 0.94 } else if d.far < 0.1 * size { 0.36 } else { 0.6 + (x - y) * 0.16 })
    })
    .set([at[0], at[1], 0.0], turn)
}

/// Una pagoda al atardecer, con el arce rojo por los hombros y las hojas haciendo el bajo.
pub fn pagoda() -> Model {
    const TILE: Ramp = Ramp([0x0D1518, 0x1A2A2E, 0x294247, 0x3D5F62, 0x5D8782, 0x93BBA8]);
    const BEAM: Ramp = Ramp([0x3A0E0C, 0x651A14, 0x93291C, 0xBE4127, 0xE0663A, 0xFF9C62]);
    const LEAF: [Ramp; 3] = [
        Ramp([0x5C0B12, 0x941520, 0xC92429, 0xEC4631, 0xFF7347, 0xFFB07A]),
        Ramp([0x7A2408, 0xB3400D, 0xDF6418, 0xF98A2B, 0xFFB34E, 0xFFDF92]),
        Ramp([0x8A5208, 0xBC7A10, 0xE3A021, 0xF9C43E, 0xFFDE6E, 0xFFF3B4]),
    ];
    const TRUNK: Ramp = Ramp([0x160D10, 0x271719, 0x3B2423, 0x54342F, 0x73493D, 0x9A6A54]);
    let sky = |p: P2, _: f32| {
        let t = (24.0 - p[1]) / 11.5;
        let base = fade(&[0x3A1D52, 0x6B2A60, 0xA83E5C, 0xDD5E4C, 0xF88A45, 0xFFB65A, 0xFFDD8C], t, p);
        // El sol, con bandas de bruma.
        let d = (p[0] - 1.9).hypot(p[1] - 17.6);
        let mist = ((p[1] * 1.5).sin() > 0.55) && p[1] < 17.4;
        let base = if d < 3.0 && !mist { fade(&[0xFFFBE0, 0xFFF0B0, 0xFFD874], d / 3.0 + (17.6 - p[1]) * 0.08, p) } else { dust(base, 0xFFD37E, (1.0 - (d - 3.0) / 2.2).clamp(0.0, 1.0) * 0.6, p) };
        // Montes cada vez más cerca.
        let far = 13.8 + (p[0] * 0.8 + 1.0).sin() * 0.8 + (p[0] * 1.9).sin() * 0.3;
        let mid = 12.5 + (p[0] * 0.7 - 1.4).sin() * 0.9 + (p[0] * 2.3 + 0.6).sin() * 0.25;
        if p[1] < mid {
            fade(&[0x7A3A5E, 0x9A4C62, 0xC87062], (mid - p[1]) / 2.6, p)
        } else if p[1] < far {
            fade(&[0xB25A68, 0xD47C66, 0xF0A068], (far - p[1]) / 1.8, p)
        } else {
            base
        }
    };
    let x0 = -1.3;
    // Un piso: la pared y, encima, el tejado de puntas levantadas.
    let floor = |y: f32, wall: f32, roof: f32| -> Vec<Shape> {
        let eave = both(&[[0.0, 1.35], [wall * 0.62, 1.32], [wall * 0.8, 0.95], [roof * 0.72, 0.42], [roof * 0.92, 0.36], [roof + 0.12, 0.72], [roof + 0.16, 0.44], [roof * 0.94, 0.0], [0.0, -0.06]]);
        vec![
            block([x0, y + 0.62, 0.4], [wall * 2.0, 1.3, 0.8], move |d| {
                let u = (d.x + 20.0).rem_euclid(0.85);
                if u < 0.17 || d.y.abs() > 0.5 {
                    BEAM.at(0.5 + d.y * 0.2)
                } else if (d.y + 0.05).abs() < 0.36 {
                    // Papel con luz detrás.
                    if (u - 0.51).abs() < 0.06 || (d.y + 0.05).abs() < 0.06 { rgb(0xA8521C) } else { lit(0xFFD98A) }
                } else {
                    BEAM.at(0.3)
                }
            }),
            flat(eave, |p, far| if far < 0.2 { 1.55 } else { 1.3 + (0.9 - p[1]).max(0.0) * 0.25 }, move |d| {
                if d.y < 0.14 {
                    return BEAM.at(0.66);
                }
                let rib = ((d.x / (1.0 + (1.2 - d.y) * 0.35)) * 3.3).rem_euclid(1.0);
                TILE.at(if d.far < 0.16 { 0.86 } else if rib < 0.3 { 0.2 } else { 0.42 + d.y * 0.2 })
            })
            .at([x0, y + 1.2, 0.0]),
        ]
    };
    let foliage = |seed: u32| {
        move |d: &Dot| {
            let n = cloud(d.at[0] * 2.2, d.at[1] * 2.2, seed) * 0.6 + chance((d.at[0] * 4.0).floor() as i32, (d.at[1] * 4.0).floor() as i32, seed) * 0.4;
            let up = (d.d * TAU).sin() * d.t.min(0.6);
            LEAF[if n > 0.66 { 2 } else if n > 0.42 { 1 } else { 0 }].at(0.42 + up * 0.4 + (n - 0.5) * 0.5 - if d.far < 0.14 { 0.2 } else { 0.0 })
        }
    };
    let bush = |far: f32| if far < 0.3 { 0.0 } else if far < 0.7 { 0.4 } else { 0.7 };
    let twig = |line: &[[f32; 4]]| vein(bend(line, 20), 1.0, |d| TRUNK.at(0.42 + d.far * 1.2 + d.grain(0.2, 2)));
    let leaves = [
        [5.7, 23.3, 1.6, 0.85, 20.0],
        [4.5, 23.8, 1.5, 0.75, -20.0],
        [5.2, 22.0, 1.4, 0.8, 160.0],
        [6.1, 21.2, 1.1, 0.65, 200.0],
        [3.5, 22.7, 1.7, 0.8, 30.0],
        [2.6, 23.7, 1.4, 0.65, 60.0],
        [4.0, 21.2, 1.3, 0.75, 190.0],
        [1.6, 22.7, 1.5, 0.7, -10.0],
        [2.4, 21.6, 1.2, 0.6, 170.0],
        [0.5, 23.6, 1.4, 0.65, 15.0],
        [-0.6, 22.8, 1.2, 0.55, 150.0],
        [-1.6, 23.8, 1.3, 0.6, 40.0],
        [4.9, 19.9, 0.8, 0.6, 215.0],
        [3.3, 19.7, 0.6, 0.5, 120.0],
        [-3.6, 20.2, 0.4, 0.5, 70.0],
        [0.9, 14.9, 0.4, 0.45, 200.0],
        [-4.4, 16.4, 0.4, 0.45, 250.0],
    ];
    let mut s = cut(|p| p[1] > 9.0, sky)
        .with([below(-5.0, 5.0, |_| 8.4, |x| 10.9 + (x * 0.9 + 0.8).sin() * 0.5, raised(0.3), |d| fade(&[0x8A4A3A, 0x5E2E34, 0x3A1E2A], d.far / 2.2, [d.at[0], d.at[1]]))])
        // El pie de piedra y las escaleras.
        .with([
            block([x0, 10.3, 0.5], [5.6, 0.9, 1.2], |d| if d.y > 0.25 { rgb(0xB9A99A) } else { fade(&[0x8E7F78, 0x6C5F5F], chance((d.at[0] * 1.5) as i32, (d.at[1] * 3.0) as i32, 5), [d.at[0], d.at[1]]) }),
            block([x0, 9.6, 0.7], [1.7, 1.9, 1.6], |d| if (d.at[1] / 0.42).rem_euclid(1.0) < 0.45 { rgb(0xD9C8B2) } else { rgb(0x7C6A66) }),
        ]);
    for (y, wall, roof) in [(10.7, 2.1, 3.35), (12.95, 1.75, 2.85), (15.1, 1.45, 2.4), (17.15, 1.15, 1.95)] {
        s = s.with(floor(y, wall, roof));
    }
    s.with([
        stroke(vec![[x0, 19.6], [x0, 22.4]], [0.2, 0.13], 0.9, |d| GOLD.at(if (d.y / 0.42).rem_euclid(1.0) < 0.35 { 0.9 } else { 0.45 })),
        ball([x0, 20.4, 0.6], [0.42, 0.24, 0.5], |_| GOLD.at(0.8)),
        ball([x0, 21.2, 0.6], [0.34, 0.2, 0.5], |_| GOLD.at(0.8)),
    ])
    .with([puffs(vec![[3.0, 11.0, 1.4], [4.5, 11.9, 1.5], [3.9, 10.0, 1.5], [5.2, 10.4, 1.1]], 0.7, bush, foliage(4)), puffs(vec![[-4.7, 11.0, 1.2], [-4.2, 10.0, 1.2], [-5.3, 10.0, 0.9]], 0.6, bush, foliage(8))])
    .with([puffs(vec![[-4.7, 8.7, 1.1], [-3.2, 8.5, 1.3], [-1.5, 8.3, 1.2], [0.2, 8.4, 1.3], [1.8, 8.2, 1.2], [3.4, 8.4, 1.3], [4.7, 8.7, 1.1]], 0.9, bush, foliage(12))])
    .with([
        twig(&[[6.4, 20.6, 1.0, 0.5], [5.6, 22.4, 1.1, 0.46], [3.9, 23.0, 1.2, 0.4], [1.7, 22.9, 1.2, 0.32], [-0.4, 23.4, 1.1, 0.24], [-2.4, 23.3, 1.0, 0.14]]),
        twig(&[[3.9, 23.0, 1.2, 0.3], [3.4, 21.9, 1.2, 0.24], [4.2, 20.7, 1.1, 0.14]]),
        twig(&[[1.7, 22.9, 1.2, 0.24], [1.6, 21.9, 1.1, 0.18], [2.4, 21.1, 1.0, 0.13]]),
    ])
    .with(leaves.into_iter().enumerate().map(|(i, [x, y, z, size, turn])| maple([x, y, z], size, turn, LEAF[[0, 1, 0, 2, 0, 1][i % 6]])))
    .sew()
}

/// La ciudad de noche: rascacielos encendidos a distinta altura y el tráfico entre medias.
pub fn city() -> Model {
    const WALL: Ramp = Ramp([0x070612, 0x0F0D22, 0x191636, 0x26214E, 0x38306E, 0x57499A]);
    const SIGN: [u32; 4] = [0x2BF0FF, 0xFF3DAE, 0xFFD23B, 0x8A5BFF];
    let sky = |p: P2, time: f32| {
        let t = (24.0 - p[1]) / 11.0;
        let base = stars(fade(&[0x08051A, 0x110930, 0x220E4C, 0x3F156C, 0x701F88, 0xB0308F, 0xF25C8E], t, p), p, 0.01 * (1.0 - t).max(0.0), 90, time);
        // Un aro de luna entre los edificios y las torres del fondo.
        let d = (p[0] + 0.3).hypot(p[1] - 18.4);
        let base = if d < 2.3 { fade(&[0xFFF0FA, 0xFFB8E4, 0xF36BC0], d / 2.6 + (18.4 - p[1]) * 0.14, p) } else { dust(base, 0xE052B4, (1.0 - (d - 2.3) / 1.8).clamp(0.0, 1.0) * 0.6, p) };
        let i = (p[0] / 0.75).floor() as i32;
        let top = 13.4 + chance(i, 0, 21) * 2.6;
        if p[1] < top {
            let [x, y] = pixel(p);
            let on = x.rem_euclid(3) == 1 && y.rem_euclid(3) == 1 && chance(x, y, 22) > 0.45;
            return if on { rgb(if chance(x, y, 23) > 0.5 { 0xFFB6E0 } else { 0x9FD8FF }) } else { rgb(if i % 2 == 0 { 0x351258 } else { 0x2A0E4A }) };
        }
        base
    };
    // Un edificio: su sitio, su ancho, hasta dónde llega y lo que sobresale.
    let tower = |x: f32, wide: f32, top: f32, z: f32, seed: u32, warm: bool| {
        block([x, (top + 8.0) / 2.0, 0.0], [wide, top - 8.0, z * 2.0], move |d| {
            let across = if d.front() { d.at[0] } else { d.at[2] };
            let rim = (wide / 2.0 - d.x.abs()).min(top - d.at[1]) < 0.15;
            let q = |v: f32, each: f32| ((v / each).floor(), (v / each).rem_euclid(1.0));
            let ((i, u), (j, v)) = (q(across + 40.0, 0.5), q(d.at[1], 0.625));
            if matches!(d.face, crate::model::Face::Up | crate::model::Face::Down) || (d.front() && rim) {
                return WALL.at(0.92);
            }
            if (0.25..0.99).contains(&u) && (0.2..0.8).contains(&v) {
                let n = chance(i as i32, j as i32, seed);
                // Alguna se enciende y se apaga.
                let on = n > 0.42 && (n < 0.94 || ((d.time + n * 40.0) * TAU).sin() > 0.0);
                if on {
                    let tone = chance(j as i32, i as i32, seed ^ 5);
                    return lit(if warm { if tone > 0.7 { 0xFFF3C4 } else if tone > 0.3 { 0xFFC25C } else { 0xFF8A4A } } else if tone > 0.7 { 0xE6FBFF } else if tone > 0.3 { 0x62D8FF } else { 0x3A86FF });
                }
                return WALL.at(0.1);
            }
            WALL.at(0.42 + (across - x) * 0.05 - if d.front() { 0.0 } else { 0.16 })
        })
        .lit()
    };
    let neon = |line: Vec<P2>, w: f32, z: f32, color: u32, off: f32| stroke(line, [w, w], z, move |d| if (d.time + off).rem_euclid(1.0) < 0.12 { rgb(0x3A2A5A) } else if d.far > w * 0.4 { lit(0xFFFFFF) } else { lit(color) }).lit();
    let ring = |x: f32, y: f32, r: f32| (0..=14).map(|i| (i as f32 / 14.0 * TAU).sin_cos()).map(|(s, c)| [x + s * r, y + c * r]).collect::<Vec<P2>>();
    let screen = |d: &Dot| {
        if d.x.abs() > 1.52 || d.y.abs() > 0.92 {
            return rgb(0x3A2E6E);
        }
        // La pantalla: el ojo de un lince que mira a los lados.
        let look = (d.time * TAU).sin() * 0.55;
        let (x, y) = (d.x, d.y);
        let lid = 0.86 - x * x * 0.3;
        if y.abs() > lid * 0.92 {
            return if ((y * 4.0 + d.time * 8.0) as i32) % 2 == 0 { lit(0x4A1C9A) } else { lit(0x5D27BE) };
        }
        let r = (x - look).hypot(y);
        if (x - look).abs() < 0.13 && y.abs() < 0.62 { rgb(0x08040F) } else if r < 0.72 { lit(if r < 0.4 { 0xFFF6A8 } else { 0xFFC02E }) } else { lit(0xF3ECFF) }
    };
    // La calle, con los faros que van y los pilotos que vienen.
    let street = |d: &Dot| {
        let deep = (11.6 - d.at[1]).max(0.05);
        let u = d.at[0] / (0.4 + deep * 0.62);
        let run = (6.0 / (deep + 0.7) + d.time * 2.0).rem_euclid(1.0);
        let back = (6.0 / (deep + 0.7) - d.time * 2.0).rem_euclid(1.0);
        if u.abs() > 1.0 {
            // El reflejo de los letreros en las aceras mojadas.
            let n = cloud(d.at[0] * 3.0, d.at[1] * 0.7, 6);
            return if n > 0.62 { lit(SIGN[((d.at[0] + 6.0) * 1.3) as usize % 4]) } else { rgb(0x140D2C) };
        }
        if (u - 0.45).abs() < 0.13 && run < 0.5 {
            return lit(0xFFF3D0);
        }
        if (u + 0.45).abs() < 0.13 && back < 0.5 {
            return lit(0xFF3048);
        }
        if u.abs() < 0.06 { rgb(0xC9A23A) } else { rgb(if u.abs() > 0.9 { 0x6A4AB0 } else { 0x1B1436 }) }
    };
    let steps = |x: f32| {
        let i = ((x + 5.0) / 0.9).floor() as i32;
        7.1 + chance(i, 0, 61) * 1.5
    };
    let drops = move |d: &Dot| {
        let edge = d.at[1] - steps(d.at[0]);
        if edge < 0.3 { lit(if ((d.at[0] + 5.0) / 0.9) as i32 % 2 == 0 { 0x2BF0FF } else { 0xFF3DAE }) } else { WALL.at(0.3 + (d.at[1] - 7.0) * 0.12) }
    };
    let beacon = |x: f32, y: f32, off: f32| ball([x, y, 0.6], [0.24; 3], move |d| if (d.time + off).rem_euclid(1.0) < 0.5 { lit(0xFF4A4A) } else { rgb(0x5A1420) }).lit();
    let mut m = cut(|p| p[1] > 8.5, sky)
        .alive()
        .with([tower(-1.9, 1.7, 15.6, 0.4, 3, true), tower(1.6, 1.8, 16.4, 0.4, 4, false)])
        .with([below(-5.0, 5.0, |_| 8.0, |x| 11.6 - x.abs() * 0.12, raised(0.5), street).lit()])
        .with([tower(-4.3, 2.4, 19.0, 0.9, 5, false), tower(4.2, 2.6, 20.6, 1.0, 6, true)])
        .with([tower(-4.6, 1.5, 20.8, 0.8, 7, false), tower(4.4, 1.5, 22.2, 0.8, 8, true)])
        .with([tower(-3.0, 1.6, 13.4, 1.4, 9, true), tower(3.0, 1.5, 14.0, 1.5, 10, false)])
        .with([stroke(vec![[-4.6, 20.8], [-4.6, 23.4]], [0.13, 0.13], 0.5, |_| WALL.at(0.8)), stroke(vec![[4.4, 22.2], [4.4, 24.6]], [0.13, 0.13], 0.5, |_| WALL.at(0.8)), beacon(-4.6, 23.5, 0.0), beacon(4.4, 24.7, 0.5)])
        .with([block([4.1, 17.9, 0.9], [3.4, 2.2, 1.0], screen).lit()])
        // Letreros: un cartel vertical que asoma por un lado, unos rayos y unos aros.
        .with([
            block([-5.9, 17.0, 0.5], [0.9, 4.2, 0.5], |d| if d.x.abs() > 0.3 || d.y.abs() > 1.95 { lit(0xFF3DAE) } else { rgb(0x1C0E33) }).lit(),
            neon(vec![[-6.1, 18.6], [-5.7, 18.2], [-6.1, 17.8], [-5.7, 17.4]], 0.13, 0.95, 0x2BF0FF, 0.3),
            neon(ring(-5.9, 16.4, 0.24), 0.13, 0.95, 0xFFD23B, 0.7),
            neon(vec![[-5.9, 15.7], [-5.9, 15.3]], 0.13, 0.95, 0xFF3DAE, 0.0),
            neon(vec![[-4.9, 14.6], [-4.4, 15.6], [-3.9, 14.6], [-4.9, 14.6]], 0.13, 1.15, 0x2BF0FF, 0.45),
            neon(vec![[2.3, 12.6], [3.7, 12.6]], 0.14, 1.7, 0xFF3DAE, 0.2),
            neon(vec![[2.3, 12.1], [3.3, 12.1]], 0.13, 1.7, 0x2BF0FF, 0.6),
        ])
        .with([below(-5.0, 5.0, steps, |_| 8.7, raised(0.9), drops).lit()])
        .sew();
    // Dos coches que pasan volando, cada uno a su altura.
    for (i, (strip, y, way, speed, off, color)) in [(3, 16.7, 1.0, 0.16, 0.0, 0x2BF0FF), (1, 21.2, -1.0, 0.11, 0.4, 0xFF3DAE)].into_iter().enumerate() {
        let b = m.bone(&format!("lexCapaCoche{i}"), &format!("lexCapa{strip}"), [0.0, y, 4.4]);
        let body = crate::paint::brush(move |s| if s.face.side() && s.y > 0 { lit(0xE9F6FF) } else { WALL.at(0.86) });
        let trail = crate::paint::brush(move |s| {
            let u = if way > 0.0 { s.at[0] } else { -s.at[0] };
            // Se deshace hacia atrás.
            if u < 0.5 && chance(s.x, s.y, 3) < 1.1 + u / 2.6 { lit(color) } else { CLEAR }
        });
        b.block([0.0, y, 4.4], [1.1, 0.4, 0.5], &body).block([way * -1.7, y, 4.4], [2.4, 0.25, 0.0], &trail);
        let gone = format!("math.mod(query.life_time * {speed} + {off}, 1)");
        b.moves(format!("({gone} * 11 - 5.5) * {way:.0}"), "", "");
        // Sale y entra por detrás de los bordes.
        b.scales(format!("math.clamp(math.min({gone}, 1 - {gone}) * 12, 0, 1)"));
    }
    m
}

/// Una fortaleza de hielo bajo la aurora, con cristales a los lados y carámbanos en el bajo.
pub fn icefort() -> Model {
    let sky = |p: P2, time: f32| {
        let t = (24.0 - p[1]) / 14.0;
        let base = stars(fade(&[0x050E22, 0x081A38, 0x0E2C56, 0x174A7A, 0x2C76A2, 0x62B4CE, 0xB6E8F0], t, p), p, 0.014 * (1.0 - t).max(0.0), 33, time);
        // Dos cortinas de aurora.
        let mut out = base;
        for (k, tones) in [(0.0, [0x7CFFC4, 0x38D9A8, 0x2A8FB0]), (1.0, [0xC79BFF, 0x8A6AF0, 0x3F5CC0])] {
            let foot = 18.6 + k * 1.7 + (p[0] * 0.7 + k * 2.4 + time * TAU).sin() * 0.7 + (p[0] * 1.7 + k).sin() * 0.3;
            let up = p[1] - foot;
            if (0.0..3.6).contains(&up) {
                let ray = 0.55 + 0.45 * (p[0] * 5.0 + k * 3.0 + (time * TAU).sin() * 0.8).sin();
                let much = (1.0 - up / 3.6) * (0.35 + ray * 0.6);
                if much > mesh(p) + 0.5 {
                    out = rgb(tones[if up < 0.35 { 0 } else if up < 1.5 { 1 } else { 2 }]);
                }
            }
        }
        out
    };
    let wall = |d: &Dot| {
        let (i, u) = ((d.at[1] / 0.5).floor(), (d.at[1] / 0.5).rem_euclid(1.0));
        let v = (d.across() / 0.9 + i * 0.5).rem_euclid(1.0);
        let joint = u < 0.25 || v < 0.14;
        ICE.at(if joint { 0.3 } else { 0.56 + chance((d.at[0] / 0.9 + i * 0.5).floor() as i32, i as i32, 4) * 0.22 } - d.x * 0.05 + if d.front() { 0.0 } else { -0.14 })
    };
    let tower = |x: f32, half: f32, from: f32, top: f32, z: f32, roof: f32| -> Vec<Shape> {
        let mut out = vec![
            block([x, (from + top) / 2.0, 0.0], [half * 2.0, top - from, z * 2.0], wall),
            // El voladizo de las almenas.
            block([x, top, 0.0], [half * 2.0 + 0.5, 0.5, z * 2.0 + 0.5], |d| ICE.at(0.8 - d.x * 0.08)),
        ];
        // El chapitel: una cara con luz y la otra en sombra.
        out.push(flat(vec![[-half - 0.3, 0.0], [0.0, roof], [half + 0.3, 0.0]], move |p, _| z + 0.25 - p[1] / roof * z * 0.7, |d| {
            let line = (d.y * 1.6 + d.x.abs() * 0.8).rem_euclid(1.0) < 0.2;
            if d.far < 0.14 { rgb(0xF6FEFF) } else { ICE.at(if d.x < 0.0 { 0.72 } else { 0.4 } - if line { 0.14 } else { 0.0 }) }
        })
        .at([x, top + 0.25, 0.0]));
        out
    };
    let window = |x: f32, y: f32, z: f32| {
        flat(vec![[-0.25, -0.5], [0.25, -0.5], [0.25, 0.3], [0.0, 0.62], [-0.25, 0.3]], raised(z), |d| lit(if ((d.time + d.at[0] * 0.3) * TAU).sin() > -0.3 { 0xFFF0B4 } else { 0xFFD070 })).at([x, y, 0.0]).lit()
    };
    // Un cristal que sale hacia ese lado.
    let shard = |x: f32, y: f32, turn: f32, long: f32, wide: f32, z: f32| {
        flat(vec![[0.0, -wide / 2.0], [long * 0.74, -wide * 0.42], [long, 0.06], [long * 0.8, wide * 0.4], [0.0, wide / 2.0]], move |_, far| if far < 0.2 { z - 0.25 } else { z }, move |d| {
            let ridge = d.y - wide * (0.12 - d.x / long * 0.1);
            if d.far < 0.13 { rgb(0xF2FDFF) } else if ridge.abs() < 0.1 { rgb(0xE0F8FF) } else { ICE.at(if ridge > 0.0 { 0.74 } else { 0.44 } - d.x / long * 0.06 + d.grain(0.06, 6)) }
        })
        .set([x, y, 0.0], turn)
    };
    let icicle = |x: f32| {
        let i = ((x + 5.0) / 0.72).floor();
        let u = ((x + 5.0) / 0.72).fract() * 2.0 - 1.0;
        8.5 - (0.5 + chance(i as i32, 0, 45) * 1.6) * (1.0 - u.abs()).max(0.0)
    };
    let snow = |d: &Dot| {
        if d.far < 0.3 { rgb(0xFFFFFF) } else { fade(&[0xF4FBFF, 0xCFE7F7, 0x9CC6E6], d.far / 2.2 + (cloud(d.at[0] * 0.9, d.at[1] * 1.4, 7) - 0.5) * 0.5, [d.at[0], d.at[1]]) }
    };
    let fir = |x: f32, y: f32, s: f32| {
        let half = [[0.0, 2.9], [0.45, 1.9], [0.22, 1.9], [0.75, 1.0], [0.4, 1.0], [1.0, 0.0], [0.2, 0.0], [0.2, -0.4]];
        flat(both(&half.map(|p| [p[0] * s, p[1] * s])), raised(1.0), move |d| {
            let tier = (d.y / s + 0.02).rem_euclid(0.95) / 0.95;
            if d.y < 0.0 { rgb(0x3A2A2C) } else if tier > 0.72 || d.far < 0.13 { rgb(0xEFFAFF) } else { fade(&[0x2C6A78, 0x17465A, 0x0E3046], tier + d.x * 0.3, [d.at[0], d.at[1]]) }
        })
        .at([x, y, 0.0])
    };
    let mut s = cut(|p| p[1] > 8.6, sky).alive();
    s = s.with([shard(-3.7, 10.6, 118.0, 4.2, 1.3, 0.5), shard(3.8, 10.4, 62.0, 4.6, 1.4, 0.5)]);
    for t in [tower(-2.5, 0.75, 10.0, 17.0, 0.8, 2.8), tower(2.6, 0.8, 10.0, 16.0, 0.8, 2.6), tower(0.0, 0.95, 12.0, 19.0, 0.9, 3.6)] {
        s = s.with(t);
    }
    s.with([block([0.0, 12.6, 0.0], [6.4, 4.6, 2.2], wall)])
        .with([-2.7, -1.6, -0.5, 0.6, 1.7, 2.8].map(|x| block([x, 15.1, 0.0], [0.55, 0.7, 2.6], |d| ICE.at(0.86 - d.x * 0.1))))
        // La puerta, con la luz de dentro.
        .with([
            flat(vec![[-1.15, 0.0], [-1.15, 2.0], [-0.7, 2.75], [0.0, 3.1], [0.7, 2.75], [1.15, 2.0], [1.15, 0.0]], raised(1.35), |d| ICE.at(0.9 - d.x * 0.1)).at([0.0, 10.4, 0.0]),
            flat(vec![[-0.8, -0.1], [-0.8, 1.9], [0.0, 2.7], [0.8, 1.9], [0.8, -0.1]], raised(1.6), |d| {
                if (d.x.abs() < 0.07) || (d.y / 0.62).rem_euclid(1.0) < 0.16 { rgb(0x7A5424) } else { lit(if d.y < 1.2 { 0xFFF3C0 } else { 0xFFC860 }) }
            })
            .at([0.0, 10.4, 0.0])
            .lit(),
        ])
        .with([window(-2.5, 15.2, 0.95), window(2.6, 14.3, 0.95), window(0.0, 17.2, 1.05), window(-2.2, 12.8, 1.2), window(2.2, 12.8, 1.2)])
        .with([fir(-3.6, 10.2, 1.0), fir(3.7, 10.0, 1.1), fir(-2.2, 9.6, 0.7)])
        .with([
            shard(-4.3, 9.4, 146.0, 3.0, 1.1, 1.1),
            shard(-4.0, 9.2, 104.0, 3.2, 1.0, 1.3),
            shard(4.4, 9.3, 32.0, 2.9, 1.1, 1.1),
            shard(4.1, 9.0, 78.0, 3.0, 1.0, 1.3),
        ])
        .with([below(-5.0, 5.0, |_| 8.3, |x| 10.1 + (x * 0.8 + 0.4).sin() * 0.35, |_, far| if far < 0.3 { 1.0 } else { 1.4 }, snow)])
        .with([below(-5.0, 5.0, icicle, |_| 8.6, raised(0.9), |d| ICE.at(0.62 + (d.at[0] * 8.7).sin() * 0.24 + (8.4 - d.at[1]) * 0.1))])
        // Nieve en los hombros.
        .with([below(-5.0, 5.0, |x| 23.2 - (x * 1.5).sin().abs() * 0.5 - (x * 3.3 + 1.0).sin().max(0.0) * 0.4, |_| 24.2, raised(0.6), |d| rgb(if d.at[1] < 23.0 { 0xBFDDF2 } else { 0xF6FCFF }))])
        .sew()
}

/// Un cementerio de noche, con un árbol muerto que se agarra a los hombros.
pub fn graves() -> Model {
    const BARK: Ramp = Ramp([0x130E1A, 0x261E33, 0x3E334E, 0x5C4E6E, 0x857596, 0xBFB0C8]);
    const STONE: Ramp = Ramp([0x232C31, 0x3A474C, 0x58676B, 0x7B8B8C, 0xA3B2AC, 0xD6E2D2]);
    let sky = |p: P2, time: f32| {
        let t = (24.0 - p[1]) / 14.0;
        let moon = Moon { at: [1.7, 18.6], r: 3.3, tones: [0xFFF7D2, 0xF9E29A, 0xE6BC62, 0xA9793E], halo: 0x5B4A7C };
        let base = moon.over(stars(fade(&[0x0B0820, 0x181038, 0x2C1C5A, 0x47307E, 0x664E98, 0x6F8C9C, 0x9ED0A0], t, p), p, 0.012 * (1.0 - t).max(0.0), 17, time), p);
        // Nubes finas y niebla verde a ras de suelo.
        let c = smoke(p[0] * 0.32 + 5.0, p[1] * 1.3, 28);
        let base = if c > 0.68 && p[1] > 14.0 { rgb(0x1D1438) } else { base };
        // La verja.
        let bar = (p[0] / 0.7).rem_euclid(1.0);
        let tip = 12.4 - (bar - 0.5).abs() * 1.6;
        if (p[1] < tip && (bar - 0.5).abs() < 0.13) || (p[1] < tip && p[1] > 11.7 && (bar - 0.5).abs() < (12.4 - p[1]) * 0.36) || (p[1] - 10.9).abs() < 0.1 { rgb(0x0B0912) } else { base }
    };
    let bark = |d: &Dot| {
        let line = (d.at[0] * 3.0 + d.at[1] * 0.7 + cloud(d.at[0], d.at[1], 3) * 3.0).sin();
        BARK.at(0.4 + d.t * 0.12 + line * 0.16 + d.x * 0.0 + if d.far < 0.2 { 0.3 } else { 0.0 })
    };
    let limb = |line: &[[f32; 4]]| vein(bend(line, 26), 1.0, bark);
    let slab = |x: f32, y: f32, w: f32, h: f32, turn: f32, z: f32, words: &'static [&'static str]| {
        let text = letters(words, const { &[('#', [0x1B, 0x22, 0x26, 255])] }, [0.0, h * 0.62], 0.125);
        let line: Vec<P2> = [[-w, 0.0], [-w, h - w * 0.8]].into_iter().chain((1..8).map(|i| (i as f32 / 8.0 * std::f32::consts::PI).sin_cos()).map(|(s, c)| [-c * w, h - w * 0.8 + s * w * 0.8])).chain([[w, h - w * 0.8], [w, 0.0]]).collect();
        flat(line, move |_, far| if far < 0.24 { z } else { z - 0.25 }, move |d| {
            let c = text([d.x, d.y]);
            if c[3] > 0 && d.front() {
                return c;
            }
            let moss = d.y < 0.5 + cloud(d.at[0] * 2.0, 1.0, 5) * 0.8 || cloud(d.at[0] * 1.8, d.at[1] * 1.8, 6) > 0.78;
            if moss { fade(&[0x5C8A4A, 0x3C6238, 0x25422C], chance((d.x * 8.0) as i32, (d.y * 8.0) as i32, 2), [d.at[0], d.at[1]]) } else { STONE.at(0.5 + d.grain(0.24, 9) - d.x * 0.1 + if d.far < 0.24 { 0.16 } else { 0.0 }) }
        })
        .at([x, y, 0.0])
        .turned(turn)
    };
    let eye = |x: f32, y: f32, w: f32, turn: f32, z: f32| {
        flat(vec![[-w, -0.1], [0.0, -0.24], [w, 0.24], [0.0, 0.2]], raised(z), |d| if (d.time * 1.0 - 0.9).abs() < 0.08 { rgb(0x1A1016) } else { lit(if d.x.abs() < 0.12 { 0xFFFFC0 } else { 0xFFA21E }) }).at([x, y, 0.0]).turned(turn).lit()
    };
    let bat = |x: f32, y: f32, s: f32, turn: f32| {
        let half = [[0.0, 0.1], [0.12, 0.36], [0.2, 0.1], [0.7, 0.5], [1.3, 0.34], [1.6, -0.1], [1.15, 0.0], [0.9, -0.24], [0.6, -0.02], [0.3, -0.3], [0.0, -0.4]];
        flat(both(&half.map(|p| [p[0] * s, p[1] * s])), raised(0.5), |_| rgb(0x0C0812)).at([x, y, 0.0]).turned(turn)
    };
    // Una mano de hueso que sale de la tierra.
    let finger = |from: P2, mid: P2, to: P2| vein(bend(&[[from[0], from[1], 1.3, 0.17], [mid[0], mid[1], 1.5, 0.15], [to[0], to[1], 1.6, 0.12]], 8), 1.0, |d| BONE.at(if (d.t - 0.45).abs() < 0.1 { 0.4 } else { 0.78 }));
    let ragged = |x: f32| 7.4 + (x * 1.7).sin().abs() * 0.5 + chance((x * 1.6 + 20.0) as i32, 0, 19) * 1.0;
    let soil = |d: &Dot| {
        if d.far < 0.32 + cloud(d.at[0] * 3.0, 0.0, 3) * 0.3 {
            return fade(&[0x7FB05A, 0x4C7A40, 0x2C5230], d.far * 2.4, [d.at[0], d.at[1]]);
        }
        // Piedras y algún hueso dentro.
        let n = cloud(d.at[0] * 1.5, d.at[1] * 1.8, 44);
        if n > 0.8 { rgb(0xB9AE94) } else if n > 0.74 { rgb(0x7E745F) } else { fade(&[0x4A3530, 0x33242A, 0x1E161F], d.far / 2.6 + (chance((d.at[0] * 4.0) as i32, (d.at[1] * 4.0) as i32, 8) - 0.5) * 0.4, [d.at[0], d.at[1]]) }
    };
    let root = |line: &[[f32; 4]]| vein(bend(line, 12), 1.0, |d| BARK.at(0.6 + d.t * 0.2));
    cut(|p| p[1] > 9.0, sky)
        .with([bat(0.3, 20.3, 0.75, 14.0), bat(3.3, 17.2, 0.6, -10.0), bat(2.0, 19.0, 0.42, 6.0)])
        .with([below(-5.0, 5.0, |_| 8.4, |x| 10.6 + (x * 0.7 + 2.0).sin() * 0.4, raised(0.4), |d| if d.far < 0.3 { rgb(0x86C070) } else { rgb(0x35604A) })])
        .with([slab(2.8, 10.2, 0.8, 2.3, -7.0, 0.8, &[]), slab(4.5, 10.4, 0.6, 1.7, 9.0, 0.7, &[])])
        .with([
            limb(&[[-4.6, 8.4, 0.6, 0.6], [-3.6, 9.6, 0.7, 0.7]]),
            limb(&[[-1.6, 8.6, 0.8, 0.5], [-2.6, 9.7, 0.8, 0.7]]),
            limb(&[[-3.0, 8.4, 0.6, 1.35], [-3.3, 11.4, 0.6, 1.05], [-2.6, 14.2, 0.6, 0.9], [-3.3, 16.9, 0.7, 0.76], [-2.5, 19.4, 0.7, 0.6], [-3.4, 21.7, 0.8, 0.44], [-4.7, 23.5, 0.8, 0.3], [-6.2, 24.0, 0.7, 0.13]]),
            limb(&[[-2.7, 14.4, 0.7, 0.55], [-1.0, 15.7, 0.8, 0.4], [0.4, 15.3, 0.8, 0.28], [1.5, 16.2, 0.7, 0.13]]),
            limb(&[[-1.0, 15.7, 0.8, 0.28], [-0.4, 16.9, 0.8, 0.2], [0.5, 17.5, 0.7, 0.13]]),
            limb(&[[-3.2, 17.0, 0.7, 0.46], [-4.7, 18.1, 0.7, 0.34], [-5.4, 19.6, 0.7, 0.24], [-6.4, 20.3, 0.6, 0.13]]),
            limb(&[[-4.7, 18.1, 0.7, 0.22], [-5.8, 17.9, 0.7, 0.13]]),
            limb(&[[-2.6, 19.4, 0.8, 0.46], [-0.8, 21.1, 0.9, 0.38], [1.2, 22.5, 0.9, 0.3], [3.4, 23.0, 0.9, 0.24], [5.0, 24.1, 0.8, 0.18], [6.2, 23.9, 0.7, 0.13]]),
            limb(&[[1.2, 22.5, 0.9, 0.22], [2.0, 21.4, 0.8, 0.16], [3.1, 21.1, 0.7, 0.13]]),
            limb(&[[3.4, 23.0, 0.9, 0.2], [4.6, 22.3, 0.8, 0.13]]),
            limb(&[[-0.8, 21.1, 0.9, 0.22], [-0.6, 22.8, 0.8, 0.16], [0.2, 23.8, 0.7, 0.13]]),
        ])
        // La cara del tronco.
        .with([eye(-3.55, 13.0, 0.4, -14.0, 1.7), eye(-2.4, 13.05, 0.4, 14.0, 1.7).mirrored(), flat(vec![[-0.75, 0.2], [-0.4, 0.0], [-0.15, 0.24], [0.15, 0.0], [0.4, 0.24], [0.8, 0.1], [0.3, -0.5], [-0.3, -0.45]], raised(1.75), |_| rgb(0x050308)).at([-3.05, 11.7, 0.0])])
        // Un cuervo en la rama.
        .with([
            flat(vec![[-0.9, -0.1], [-0.3, 0.35], [0.1, 0.4], [0.3, 0.75], [0.6, 0.72], [0.98, 0.5], [0.62, 0.42], [0.55, 0.05], [0.1, -0.3], [-0.4, -0.3]], raised(1.2), |d| if (d.x - 0.48).hypot(d.y - 0.56) < 0.11 { lit(0xFF3A2A) } else if d.x > 0.66 { rgb(0x6A5A3A) } else { BARK.at(0.2 + d.far) }).at([0.2, 15.9, 0.0]),
        ])
        .with([slab(0.7, 9.6, 1.05, 3.0, 4.0, 1.3, &["##..#.##.", "#.#.#.#.#", "##..#.##.", "#.#.#.#..", "#.#.#.#.."])])
        .with([
            stroke(vec![[3.6, 9.4], [3.9, 12.6]], [0.32, 0.32], 1.5, |d| STONE.at(0.6 + d.x * 0.1 + d.far * 0.4)),
            stroke(vec![[2.8, 11.7], [4.8, 11.5]], [0.32, 0.32], 1.5, |d| STONE.at(0.62 + d.far * 0.4)),
        ])
        .with([
            finger([-1.3, 9.0], [-1.75, 9.9], [-1.9, 10.7]),
            finger([-1.05, 9.1], [-1.2, 10.3], [-1.35, 11.3]),
            finger([-0.8, 9.1], [-0.75, 10.4], [-0.75, 11.5]),
            finger([-0.55, 9.1], [-0.3, 10.2], [-0.15, 11.1]),
            finger([-0.5, 8.8], [0.1, 9.4], [0.35, 10.1]),
        ])
        .with([below(-5.0, 5.0, ragged, |x| 9.4 + (x * 1.1).sin() * 0.3 + (x * 2.7).sin() * 0.12, |_, far| if far < 0.3 { 1.2 } else { 1.5 }, soil)])
        .with([root(&[[-4.0, 8.4, 1.0, 0.3], [-4.4, 7.2, 1.0, 0.2], [-3.9, 6.3, 0.9, 0.13]]), root(&[[-1.8, 8.4, 1.0, 0.28], [-1.4, 7.0, 1.0, 0.18], [-1.9, 6.2, 0.9, 0.13]]), root(&[[2.4, 8.2, 1.0, 0.24], [2.1, 7.0, 1.0, 0.16], [2.7, 6.4, 0.9, 0.13]])])
        .sew()
}

/// Un gigante con anillos que se salen de la capa, y rocas del cinturón en el bajo.
pub fn rings() -> Model {
    const GAS: Ramp = Ramp([0x5A2A20, 0x8C4A2E, 0xC07A48, 0xE6AC70, 0xF8D6A2, 0xFFF3D6]);
    const RING: Ramp = Ramp([0x3B2F66, 0x5C4C93, 0x8A78C4, 0xB9A9E6, 0xDDD2FA, 0xFFFFFF]);
    const ORE: Ramp = Ramp([0x0F0C18, 0x1D1829, 0x302840, 0x483D5A, 0x685B7B, 0x958AA6]);
    // Lo inclinado que está, y cómo se ven los anillos: su medio ancho y lo aplastados.
    const TILT: f32 = -17.0;
    const FLATTEN: f32 = 0.24;
    let at = [0.0, 16.4];
    let sky = |p: P2, time: f32| {
        let n = smoke(p[0] * 0.24 + 4.0, p[1] * 0.2, 50);
        let m = smoke(p[0] * 0.3 - 7.0, p[1] * 0.26 + 3.0, 51);
        let base = fade(&[0x05040E, 0x0A0720, 0x160D3C, 0x2C1660, 0x55248C, 0x9A3FA8, 0xE87ABC], (n - 0.34) * 2.1, p);
        let base = dust(base, 0x1E7FA8, (m - 0.56) * 3.0, p);
        stars(base, p, 0.02, 52, time)
    };
    let turn = move |p: P2| {
        let (s, c) = TILT.to_radians().sin_cos();
        let (x, y) = (p[0] - at[0], p[1] - at[1]);
        [x * c + y * s, y * c - x * s]
    };
    let globe = move |d: &Dot| {
        let [x, y] = turn([d.at[0], d.at[1]]);
        // Bandas curvadas, un óvalo de tormenta y la noche por un lado.
        let bow = y + x * x * 0.035;
        let band = (bow * 2.3).sin() * 0.2 + (bow * 5.3 + 1.0).sin() * 0.1 + (cloud(x * 1.1 + bow * 2.0, bow * 5.0, 12) - 0.5) * 0.2;
        let storm = ((x - 1.2) / 0.8).hypot((bow + 1.25) / 0.42);
        let day = 0.62 - (x * 0.13 - y * 0.1);
        if storm < 1.0 {
            return GAS.at(if storm > 0.72 { 0.95 } else { 0.24 } * day * 1.5);
        }
        let shade = ((bow + 0.75).abs() < 0.24) as i32 as f32 * 0.24;
        let t = day + band - shade;
        let night = (x * 0.8 - y * 0.55) - 2.1;
        if night > mesh([d.at[0], d.at[1]]) * 0.8 { rgb(0x2C1530) } else { GAS.at(t) }
    };
    let ring = move |d: &Dot| {
        let [x, y] = turn([d.at[0], d.at[1]]);
        let r = x.hypot(y / FLATTEN);
        let line = (r * 5.2).sin() * 0.14 + (r * 13.0).sin() * 0.08;
        RING.at(0.6 + line - (x * 0.05) + if r > 5.95 || r < 4.45 { 0.12 } else { 0.0 })
    };
    // La mitad de delante, por encima del planeta; la de detrás, pegada a la tela.
    let half = move |front: bool| {
        move |v: [f32; 3]| {
            let [x, y] = turn([v[0], v[1]]);
            let r = x.hypot(y / FLATTEN);
            let far = (r - 4.2).min(6.5 - r);
            let gap = (r - 5.35).abs() < 0.17;
            let z = if front { 2.0..2.5 } else { 0.0..0.5 };
            Hit { on: far > 0.0 && !gap && z.contains(&v[2]) && (y < 0.02) == front, far, t: 0.0, d: 0.0 }
        }
    };
    let moonlet = |x: f32, y: f32, r: f32, tones: [u32; 4]| {
        ball([x, y, 0.3], [r, r, r * 1.2], move |d| {
            let hole = [[-0.3, 0.2, 0.24], [0.3, -0.3, 0.2], [0.2, 0.44, 0.14]].iter().any(|c| (d.x / r - c[0]).hypot(d.y / r - c[1]) < c[2]);
            fade(&tones, 0.42 + (d.x - d.y) / r * 0.4 + if hole { 0.24 } else { 0.0 }, [d.at[0], d.at[1]])
        })
    };
    let rock = |x: f32, y: f32, r: f32, seed: u32| {
        let line: Vec<P2> = (0..9)
            .map(|i| {
                let (s, c) = (i as f32 / 9.0 * TAU + chance(i, 1, seed) * 0.4).sin_cos();
                let far = r * (0.72 + chance(i, 2, seed) * 0.4);
                [c * far, s * far]
            })
            .collect();
        flat(line, move |_, far| 0.4 + (far * 1.1).min(r * 0.9), move |d| {
            // Grietas con mineral que brilla.
            let crack = (cloud(d.at[0] * 1.7, d.at[1] * 1.7, seed) - 0.5).abs() < 0.035;
            if crack && d.far > 0.2 { lit(if ((d.time + d.at[0] * 0.2) * TAU).sin() > 0.0 { 0x7DF9FF } else { 0x35B8E8 }) } else { ORE.at(0.5 + (d.y - d.x) / r * 0.26 + d.grain(0.18, seed)) }
        })
        .at([x, y, 0.0])
        .lit()
    };
    let comet = {
        let line = vec![[4.6, 23.3], [2.0, 21.6]];
        flat(vec![[2.0, 21.35], [1.65, 21.55], [1.8, 21.9], [4.9, 23.6]], raised(0.5), move |d| {
            let t = near(&line, [d.at[0], d.at[1]]).1;
            lit(if t > 0.86 { 0xFFFFFF } else if t > 0.55 { 0xA6F2FF } else { 0x3F9BE0 })
        })
        .lit()
    };
    let bottom = |x: f32| 9.0 + (1.0 - (x / 5.0) * (x / 5.0)) * 0.9;
    cut(move |p| p[1] > bottom(p[0]), sky)
        .alive()
        .with([Shape::new([-6.6, 12.0, 0.0], [6.6, 21.0, 2.6], half(false), ring)])
        .with([ball([at[0], at[1], 0.0], [3.5, 3.5, 2.2], globe)])
        .with([Shape::new([-6.6, 12.0, 0.0], [6.6, 21.0, 2.6], half(true), ring)])
        .with([moonlet(-3.4, 21.6, 1.05, [0xF2F8FF, 0xBFD3EA, 0x7F9BC4, 0x3E5488]), moonlet(3.7, 11.6, 0.8, [0xFFC2A0, 0xE0705A, 0x9C3448, 0x4E1838])])
        .with([comet])
        .with([rock(-4.5, 9.0, 1.2, 3), rock(-2.6, 9.6, 1.0, 4), rock(-0.9, 9.4, 1.25, 5), rock(1.0, 9.7, 1.0, 6), rock(2.8, 9.3, 1.2, 7), rock(4.6, 9.2, 1.1, 8), rock(-3.6, 8.1, 0.75, 9), rock(-1.7, 8.3, 0.6, 10), rock(0.4, 8.2, 0.75, 11), rock(3.7, 7.9, 0.7, 12), rock(1.9, 8.2, 0.55, 13)])
        .sew()
}
