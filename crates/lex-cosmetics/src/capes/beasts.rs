//! Capas con relieve de criaturas: el dragón de la luna, el kraken y su barco, el fénix y el
//! rostro del oni.

use std::f32::consts::TAU;

use super::relief::*;
use crate::carve::*;
use crate::craft::{P2, near};
use crate::forge::letters;
use crate::model::{Model, Rgba, V3};
use crate::paint::{BONE, CLEAR, GOLD, Ramp, chance, cloud, lit, rgb, smoke};

const JADE: Ramp = Ramp([0x051517, 0x0B2E2C, 0x124A42, 0x1C7260, 0x3CAC85, 0xA0EFC0]);
const EMBER: Ramp = Ramp([0x3A0710, 0x741018, 0xB4241B, 0xE8551F, 0xFF9A35, 0xFFE08A]);

/// Nube de las de los grabados: borde claro y una voluta dentro.
fn kumo(rim: u32, tones: [u32; 3]) -> impl Fn(&Dot) -> Rgba + Send + Sync {
    move |d| {
        let up = (d.d * TAU).sin();
        if !d.front() {
            return rgb(tones[if up > 0.0 { 0 } else { 1 }]);
        }
        let curl = (0.5 + (d.d - 0.25).rem_euclid(1.0) * 0.34 - d.t).abs() < 0.045;
        if d.far < 0.17 {
            rgb(rim)
        } else if d.far < 0.3 || curl {
            rgb(tones[2])
        } else {
            fade(&tones, 0.42 - up * 0.42, [d.at[0], d.at[1]])
        }
    }
}
/// Lo que sobresale una bola, por escalones.
fn dome(far: f32) -> f32 {
    if far < 0.28 { 0.0 } else if far < 0.75 { 0.25 } else { 0.5 }
}

/// Escamas a lo largo de un cuerpo, con el vientre a la derecha según avanza.
fn scaled(back: Ramp, belly: Ramp) -> impl Fn(&Dot) -> Rgba + Send + Sync {
    move |d| {
        if d.t < -0.5 {
            let ring = (d.d / 0.5).rem_euclid(1.0);
            return belly.at(if ring < 0.26 { 0.16 } else { 0.5 + ring * 0.34 });
        }
        let (v, side) = (d.d / 0.5, (d.t + 0.5) * 2.4);
        let row = v.floor();
        let u = (side + row * 0.5).rem_euclid(1.0) - 0.5;
        let w = v.rem_euclid(1.0);
        let rim = w > 0.92 - u.abs() * u.abs() * 1.7;
        back.at(if rim { 0.06 } else { 0.3 + w * 0.3 - u.abs() * 0.22 + (d.t + 0.2) * 0.16 })
    }
}

/// La cabeza de un dragón que mira a la derecha: lo que ocupa, desde la nuca, a tamaño 1.
fn dragon_head(at: V3, size: f32, hide: Ramp, hair: Ramp) -> Vec<Shape> {
    let big = move |line: &[P2]| -> Vec<P2> { line.iter().map(|p| [p[0] * size, p[1] * size]).collect() };
    let put = move |s: Shape| s.at(at);
    let skin = move |d: &Dot| {
        let (x, y) = (d.x / size, d.y / size);
        if (x - 1.02).hypot((y - 0.56) * 1.3) < 0.27 {
            // El ojo, rasgado.
            return if (x - 1.05).abs() < 0.07 { rgb(0x160A04) } else { lit(if y > 0.6 { 0xFFF3A0 } else { 0xFFB020 }) };
        }
        if (x - 2.78).hypot(y - 0.48) < 0.13 {
            return rgb(0x04100F);
        }
        let brow = near(&[[0.2, 0.74], [0.9, 0.86], [1.5, 0.62]], [x, y]).0 < 0.1;
        let lip = d.y < 0.24 * size && d.far < 0.17 && x > 0.6;
        let scale = ((x * 3.1).sin() * (y * 4.3 + x).cos()) * 0.12;
        hide.at(if brow || lip { 0.92 } else if d.far < 0.15 { 0.7 } else { 0.42 + y * 0.2 + scale })
    };
    let jaw = move |d: &Dot| if d.far < 0.14 * size { hide.at(0.75) } else { GOLD.at(0.42 + ((d.x * 5.0).sin() > 0.3) as i32 as f32 * 0.2) };
    let mut out = Vec::new();
    // La melena, detrás.
    for (x, y, turn, long) in [(-0.5, 0.9, 150.0, 1.9), (-0.8, 0.4, 172.0, 2.2), (-0.8, -0.1, 192.0, 2.1), (-0.5, -0.6, 214.0, 1.8), (0.1, -0.9, 240.0, 1.3), (0.8, -1.0, 256.0, 1.0)] {
        let l: f32 = long * size;
        out.push(flat(vec![[0.0, -0.32 * size], [l * 0.45, -0.3 * size], [l, 0.12 * size], [l * 0.5, 0.26 * size], [0.0, 0.34 * size]], raised(0.8), move |d| hair.at(0.3 + d.x / l * 0.6 - (d.far < 0.13) as i32 as f32 * 0.2)).set([at[0] + x * size, at[1] + y * size, 0.0], turn));
    }
    // Dentro de la boca arde.
    out.push(put(flat(big(&[[0.5, -0.5], [1.2, 0.0], [2.75, 0.1], [2.5, -0.6], [1.6, -0.75]]), raised(0.6), move |d| {
        let k = (d.x / size - 0.6) / 2.0;
        lit(if k > 0.7 { 0x8E1410 } else if k > 0.35 { 0xE2421B } else { 0xFFB23A })
    })));
    let tooth = |x: f32, y: f32, tall: f32| flat(big(&[[-0.13, 0.0], [0.13, 0.0], [0.03, tall]]), raised(1.2), |_| rgb(0xFFF8E2)).at([at[0] + x * size, at[1] + y * size, 0.0]);
    out.extend([(1.62, -0.56, 0.36), (2.06, -0.5, 0.4), (2.42, -0.46, 0.34)].map(|t| tooth(t.0, t.1, t.2)));
    out.push(put(flat(big(&[[-0.9, -0.1], [0.7, -0.35], [1.2, -0.46], [1.9, -0.6], [2.45, -0.46], [2.62, -0.7], [2.2, -1.08], [1.3, -1.18], [0.3, -0.98], [-0.6, -0.7]]), domed(0.8, 0.2, 1.05), jaw)));
    out.push(put(flat(big(&[[-0.95, -0.2], [-0.85, 0.7], [-0.2, 1.15], [0.5, 1.22], [1.0, 1.0], [1.5, 0.74], [2.2, 0.68], [2.72, 0.9], [3.08, 0.6], [3.02, 0.2], [2.7, 0.02], [1.9, 0.05], [1.2, -0.08], [0.7, -0.35]]), domed(1.2, 0.24, 1.55), skin)));
    out.extend([(1.35, 0.02, -0.3), (1.78, 0.08, -0.34), (2.22, 0.08, -0.36), (2.66, 0.08, -0.5)].map(|t| tooth(t.0, t.1, t.2)));
    // Los cuernos, hacia atrás.
    for (from, z) in [([0.3, 1.0], 1.0), ([-0.1, 0.95], 1.6)] {
        let p = |x: f32, y: f32, r: f32| [at[0] + (from[0] + x) * size, at[1] + (from[1] + y) * size, z, r * size];
        out.push(vein(bend(&[p(0.0, 0.0, 0.3), p(-0.8, 0.5, 0.25), p(-1.5, 0.6, 0.2), p(-2.1, 1.15, 0.07)], 14), 1.0, |d| d.horn(BONE, 5.0)));
    }
    // Los bigotes.
    for line in [[[2.9, 0.5, 0.14], [3.5, 1.0, 0.13], [3.75, 0.35, 0.12], [4.3, 0.6, 0.06]], [[2.5, -0.3, 0.14], [3.1, -0.75, 0.13], [3.3, -1.5, 0.12], [3.8, -1.7, 0.06]]] {
        out.push(vein(bend(&line.map(|p| [at[0] + p[0] * size, at[1] + p[1] * size, 1.2, (p[2] * size).max(0.13)]), 18), 1.0, |d| GOLD.at(0.5 + d.t * 0.4)));
    }
    out
}

/// Una luna enorme, el dragón que la rodea y las nubes por las que asoma.
pub fn moondragon() -> Model {
    let sky = |p: P2, time: f32| {
        let t = (24.0 - p[1]) / 15.0;
        let moon = Moon { at: [0.7, 18.0], r: 3.6, tones: [0xFFFBE6, 0xFCE9B2, 0xEFC77C, 0xC9955A], halo: 0x6C62B8 };
        let base = fade(&[0x060818, 0x0A0F2C, 0x121743, 0x1F2560, 0x36347C, 0x57489A, 0x8061B2], t, p);
        moon.over(stars(base, p, 0.013 * (1.0 - t * 0.7), 71, time), p)
    };
    let body = bend(
        &[
            [-6.0, 11.0, 0.5, 0.14],
            [-4.5, 12.1, 0.45, 0.32],
            [-2.0, 11.5, 0.45, 0.5],
            [0.8, 11.0, 0.5, 0.64],
            [3.3, 11.9, 0.5, 0.74],
            [4.3, 14.0, 0.5, 0.8],
            [2.5, 15.6, 0.5, 0.82],
            [-0.6, 15.2, 0.5, 0.82],
            [-3.3, 15.9, 0.5, 0.82],
            [-4.3, 18.3, 0.5, 0.78],
            [-2.8, 20.5, 0.55, 0.74],
            [-0.6, 20.7, 0.7, 0.7],
            [1.0, 21.0, 0.8, 0.74],
        ],
        80,
    );
    let leg = |line: [[f32; 4]; 3]| snake(bend(&line, 12), scaled(JADE, GOLD));
    let claw = |from: P2, to: P2| vein(vec![([from[0], from[1], 0.7], 0.2), ([to[0], to[1], 0.6], 0.07)], 1.0, |d| BONE.at(0.6 + d.t * 0.35));
    cut(|p| p[1] > 8.6, sky)
        .alive()
        .with([puffs(vec![[-4.4, 10.6, 1.4], [-2.4, 11.0, 1.5], [-0.3, 10.4, 1.4], [1.8, 10.9, 1.6], [3.9, 10.6, 1.5]], 0.25, |_| 0.0, kumo(0x7C78CC, [0x4B479C, 0x39367F, 0x272460]))])
        .with([crest(body.clone(), 1.0, 0.95, 0.66, |d| EMBER.at(0.24 + d.t * 0.62)), snake(body, scaled(JADE, GOLD))])
        .with([leg([[-4.0, 17.2, 0.7, 0.55], [-5.3, 16.8, 0.7, 0.45], [-5.5, 15.8, 0.7, 0.34]]), claw([-5.6, 15.7], [-6.5, 15.5]), claw([-5.5, 15.6], [-6.1, 14.7]), claw([-5.4, 15.6], [-5.3, 14.6]), claw([-5.3, 15.9], [-4.6, 15.2])])
        .with([leg([[3.9, 13.0, 0.7, 0.55], [5.0, 12.2, 0.7, 0.45], [5.6, 12.9, 0.7, 0.34]]), claw([5.7, 13.0], [6.5, 12.8]), claw([5.6, 13.1], [6.3, 13.8]), claw([5.6, 13.1], [5.4, 14.0])])
        .with(dragon_head([1.5, 21.4, 0.0], 1.12, JADE, EMBER))
        .with([
            ball([5.0, 18.8, 0.7], [0.62; 3], |d| lit(if d.x + d.y * -1.0 < -0.3 { 0xFFFFFF } else { [0x7FE0FF, 0xB8F4FF][(((d.time + d.y) * TAU).sin() > 0.0) as usize] })),
            flat(vec![[-0.7, 0.1], [-0.5, 0.9], [-0.2, 0.6], [0.0, 1.5], [0.25, 0.65], [0.55, 1.0], [0.7, 0.1], [0.0, -0.5]], raised(0.35), |d| lit(if d.far < 0.16 { 0x2A7DE0 } else { 0x55C2FF })).at([5.0, 18.9, 0.0]).lit(),
        ])
        .with([
            puffs(vec![[-4.9, 9.3, 1.2], [-3.1, 9.6, 1.4], [-1.2, 9.2, 1.3], [0.7, 9.5, 1.5], [2.7, 9.2, 1.3], [4.6, 9.5, 1.3]], 0.6, dome, kumo(0xC4C4F6, [0x8A86D8, 0x6A64BC, 0x453F8E])),
            puffs(vec![[-4.2, 8.2, 1.3], [-2.2, 8.3, 1.5], [-0.1, 8.0, 1.4], [1.9, 8.3, 1.5], [3.9, 8.1, 1.4]], 1.0, dome, kumo(0xFFFFFF, [0xEFEFFF, 0xC6C5F2, 0x8D87CE])),
        ])
        .sew()
}

/// El barco fantasma, con el kraken saliendo a por él.
pub fn ghostship() -> Model {
    const PLANK: Ramp = Ramp([0x0D1412, 0x22302A, 0x3A4D40, 0x576E58, 0x7C9572, 0xAEC390]);
    const SAIL: Ramp = Ramp([0x2E4E46, 0x4E786A, 0x7AA38C, 0xA9CDB0, 0xD6F0D2, 0xF6FFF0]);
    const SKIN: Ramp = Ramp([0x24081F, 0x481234, 0x74204B, 0xA93A62, 0xDA6C80, 0xFFBDB4]);
    const SEA: [u32; 5] = [0x7FD9B0, 0x2E8E77, 0x196257, 0x0E4340, 0x082B2C];
    let sky = |p: P2, _: f32| {
        let t = (24.0 - p[1]) / 14.0;
        let moon = Moon { at: [-2.5, 20.4], r: 2.2, tones: [0xF6FFE6, 0xD8F4C2, 0xA3D49D, 0x5E9A78], halo: 0x2F6B58 };
        let base = moon.over(fade(&[0x030C10, 0x06171C, 0x0B272B, 0x133E3D, 0x205C51, 0x3A8468], t, p), p);
        // Jirones de nube por delante de la luna.
        let c = smoke(p[0] * 0.3 + 3.0, p[1] * 1.1, 8);
        if c > 0.67 { rgb(0x0A2226) } else { dust(base, 0x103236, (c - 0.44) * 4.0, p) }
    };
    let wood = |d: &Dot| {
        let sheer = 13.4 + (d.at[0] / 4.2).powi(2) * 1.1;
        let v = (sheer - d.at[1]) / 0.4;
        let seam = chance((d.at[0] / 1.3 + v.floor() * 0.37).floor() as i32, v.floor() as i32, 4);
        let line = v.rem_euclid(1.0) < 0.3 || (d.at[0] / 1.3 + v.floor() * 0.37).rem_euclid(1.0) < 0.1;
        PLANK.at(if line { 0.14 } else { 0.42 + seam * 0.2 } + if d.far < 0.14 { 0.3 } else { 0.0 })
    };
    let glow = |at: P2, w: f32, h: f32| block([at[0], at[1], 0.6], [w, h, 1.3], |d| lit(if ((d.time + d.at[0]) * TAU).sin() > -0.4 { 0xB6FF7A } else { 0x7ADB52 })).lit();
    let mast = |x: f32, from: f32, to: f32| stroke(vec![[x, from], [x, to]], [0.2, 0.13], 0.5, |d| PLANK.at(0.4 + d.x * 1.2));
    let yard = |a: P2, b: P2| stroke(vec![a, b], [0.13, 0.13], 0.8, |_| PLANK.at(0.6));
    let canvas = |line: Vec<P2>| {
        flat(line, |_, far| 0.5 + (far * 1.1).min(0.9), |d| {
            let fold = ((d.at[0] * 4.4 + d.at[1] * 0.5).sin() * 0.5 + 0.5) * 0.24;
            let stain = cloud(d.at[0] * 1.3, d.at[1] * 1.3, 12) * 0.22;
            SAIL.at(0.62 + fold - stain + if d.far < 0.15 { -0.24 } else { 0.0 })
        })
    };
    let tear = |x: f32, y: f32, r: f32| ball([x, y, 0.0], [r, r * 1.5, 4.0], |_| CLEAR).hole();
    let bone = letters(
        &["..#####..", ".#######.", "#########", "#..###..#", "#..###..#", "####.####", ".#######.", "..#.#.#..", "..#.#.#.."],
        const { &[('#', [0x14, 0x24, 0x22, 255])] },
        [0.12, 16.8],
        0.125,
    );
    let marked = move |d: &Dot| {
        let c = bone([d.at[0], d.at[1]]);
        if c[3] > 0 && d.front() { c } else { SAIL.at(0.74 + (d.at[0] * 4.4).sin() * 0.1 - cloud(d.at[0] * 1.3, d.at[1] * 1.3, 12) * 0.2 - if d.far < 0.15 { 0.24 } else { 0.0 }) }
    };
    let arm = |line: &[[f32; 4]]| {
        let line = bend(line, 40);
        snake(line, |d| {
            // Ventosas por dentro.
            if d.t > 0.34 {
                let (u, v) = ((d.d / 0.62).rem_euclid(1.0) - 0.5, (d.t - 0.68) * 1.3);
                let r = u.hypot(v);
                return if r < 0.2 { rgb(0x74204B) } else if r < 0.42 { rgb(0xFFD8C6) } else { SKIN.at(0.7) };
            }
            let spot = cloud(d.at[0] * 2.0, d.at[1] * 2.0, 31) > 0.66;
            SKIN.at(if spot { 0.2 } else { 0.46 - d.t * 0.22 })
        })
    };
    let wave = |x: f32| {
        let u = x.rem_euclid(1.0);
        // Sube despacio y rompe de golpe.
        if u < 0.72 { (u / 0.72).powf(1.7) } else { 1.0 - ((u - 0.72) / 0.28).powf(0.7) }
    };
    let sea = move |low: usize, wide: f32, from: f32| {
        move |d: &Dot| {
            let foam = 0.2 + cloud(d.at[0] * 2.4, from, 9) * 0.3;
            if d.far < foam {
                return rgb(if d.far < foam * 0.5 { 0xFFFFFF } else { 0xC9F6DF });
            }
            let line = ((d.far * 1.7 + (d.at[0] / wide * TAU).sin() * 0.45).rem_euclid(1.0)) < 0.2;
            if line { rgb(SEA[low.saturating_sub(1)]) } else { fade(&SEA[low..], d.far / 3.2, [d.at[0], d.at[1]]) }
        }
    };
    let hem = |x: f32| 7.5 + ((x * 1.25).sin() * 0.5 + (x * 2.6 + 1.0).sin() * 0.3).abs();
    cut(|p| p[1] > 9.0, sky)
        .with([below(-5.0, 5.0, |_| 8.0, move |x| 11.2 + wave(x / 3.1 + 0.2) * 0.9, |_, _| 0.35, sea(2, 3.1, 1.0))])
        // El barco.
        .with([mast(-2.5, 13.8, 18.7), mast(0.1, 13.4, 22.6), mast(2.6, 13.8, 20.4), stroke(vec![[3.6, 14.6], [6.0, 16.3]], [0.2, 0.12], 0.5, |_| PLANK.at(0.55))])
        .with([
            canvas(vec![[-2.6, 18.5], [-4.3, 16.1], [-3.3, 16.3], [-2.6, 15.9], [-1.8, 16.5]]),
            canvas(vec![[-1.0, 21.6], [1.2, 21.6], [1.6, 19.0], [1.1, 19.3], [0.6, 18.9], [0.0, 19.3], [-0.6, 18.9], [-1.4, 19.1]]),
            flat(vec![[-1.5, 18.5], [1.7, 18.5], [2.0, 15.4], [1.5, 15.7], [1.0, 15.1], [0.4, 15.5], [-0.2, 15.0], [-0.8, 15.5], [-1.3, 15.1], [-1.8, 15.5]], |_, far| 0.5 + (far * 1.0).min(1.0), marked),
            canvas(vec![[1.8, 19.6], [3.4, 19.6], [3.8, 17.6], [3.2, 17.9], [2.6, 17.5], [1.9, 17.8]]),
            canvas(vec![[2.1, 17.2], [3.9, 17.2], [4.3, 15.2], [3.7, 15.5], [3.1, 15.1], [2.3, 15.4]]),
            tear(1.0, 20.2, 0.28),
            tear(-1.0, 16.2, 0.3),
            tear(3.2, 18.6, 0.22),
        ])
        .with([yard([-1.2, 21.6], [1.4, 21.6]), yard([-1.7, 18.5], [1.9, 18.5]), yard([1.6, 19.6], [3.6, 19.6]), yard([1.9, 17.2], [4.1, 17.2])])
        .with([
            // La bandera, en lo alto.
            flat(vec![[0.1, 23.6], [1.0, 23.4], [1.9, 23.7], [1.7, 23.1], [1.9, 22.6], [1.0, 22.6], [0.1, 22.8]], raised(0.4), |d| if (d.at[0] - 0.9).hypot(d.at[1] - 23.1) < 0.24 { rgb(0xE9F5DD) } else { rgb(0x0A0E0E) }),
            flat(vec![[-4.5, 16.0], [-2.1, 15.2], [-1.9, 13.4], [-4.0, 13.2]], raised(1.0), wood),
            flat(vec![[-4.1, 14.4], [-3.0, 13.9], [-1.5, 13.55], [0.0, 13.4], [1.5, 13.55], [3.0, 14.0], [4.0, 14.5], [4.7, 15.1], [3.7, 13.1], [2.8, 11.0], [-3.1, 10.8], [-3.8, 12.2]], domed(0.7, 0.4, 1.1), wood),
        ])
        .with([glow([-3.85, 14.85], 0.4, 0.5), glow([-3.2, 14.65], 0.4, 0.5), glow([-2.55, 14.45], 0.4, 0.5)])
        .with([-2.0, -1.0, 0.0, 1.0, 2.0].map(|x| glow([x, 12.5 + (x * 0.24).powi(2)], 0.36, 0.36)))
        .with([ball([-4.7, 16.7, 0.6], [0.36, 0.44, 0.4], |d| lit(if d.t < 0.6 { 0xF4FFD0 } else { 0x9BF25E })).lit()])
        // El mar y los brazos del monstruo.
        .with([below(-5.0, 5.0, |_| 7.8, move |x| 9.9 + wave(x / 2.6 + 0.65) * 1.1, |_, _| 0.75, sea(1, 2.6, 5.0))])
        .with([
            arm(&[[-2.9, 8.3, 0.7, 0.95], [-4.6, 10.0, 0.8, 0.86], [-5.5, 12.3, 0.8, 0.72], [-5.2, 14.6, 0.9, 0.58], [-5.9, 16.8, 0.8, 0.44], [-6.3, 18.6, 0.7, 0.32], [-5.4, 19.2, 0.7, 0.24], [-5.1, 18.3, 0.7, 0.14]]),
            arm(&[[2.6, 8.2, 0.9, 1.0], [4.4, 9.4, 0.9, 0.92], [5.4, 11.4, 0.9, 0.78], [4.9, 13.4, 1.1, 0.62], [5.4, 15.0, 1.0, 0.48], [6.3, 16.6, 0.8, 0.36], [6.0, 18.0, 0.7, 0.26], [5.2, 17.6, 0.7, 0.14]]),
            arm(&[[0.2, 8.2, 0.9, 0.86], [-0.5, 10.0, 1.1, 0.74], [0.5, 11.8, 1.3, 0.62], [1.7, 13.0, 1.4, 0.5], [1.1, 14.6, 1.4, 0.38], [0.0, 14.6, 1.4, 0.26], [0.2, 13.8, 1.4, 0.14]]),
        ])
        .with([below(-5.0, 5.0, hem, move |x| 8.7 + wave(x / 3.6 + 0.4) * 0.9, |_, far| if far < 0.4 { 1.4 } else { 1.15 }, sea(0, 3.6, 9.0))])
        .sew()
}

/// Una pluma: nace en `at`, hacia `turn` grados, con ese largo y ese ancho.
fn feather(at: V3, turn: f32, [long, wide]: P2, z: f32, tones: Ramp, from: f32) -> Shape {
    let half = [[0.0, 0.14], [0.2, 0.4], [0.55, 0.5], [0.82, 0.4], [1.0, 0.0]];
    let line: Vec<P2> = half.iter().map(|p| [p[0] * long, p[1] * wide]).chain(half.iter().rev().skip(1).map(|p| [p[0] * long, -p[1] * wide])).collect();
    flat(line, move |_, far| if far < 0.16 { z - 0.2 } else { z }, move |d| {
        let t = d.x / long;
        let shaft = d.y.abs() < 0.075;
        let barb = ((d.x * 1.5 - d.y.abs() * 1.7) * 1.5).rem_euclid(1.0) < 0.24;
        let tone = from + t * (0.94 - from);
        if shaft && t < 0.9 { tones.glow(0.96) } else if d.far < 0.13 { tones.at(tone + 0.06) } else { tones.at(tone - if barb { 0.18 } else { 0.0 }) }
    })
    .at(at)
    .turned(turn)
}

/// El fénix, con las alas abiertas de un hombro a otro y la cola haciendo el bajo.
pub fn phoenix() -> Model {
    const RED: Ramp = Ramp([0x5A0A14, 0x94121A, 0xC9221C, 0xEA4A1E, 0xFF8428, 0xFFC95A]);
    const HOT: Ramp = Ramp([0x8E2210, 0xCC430F, 0xF1711A, 0xFF9C2C, 0xFFC447, 0xFFE584]);
    let sky = |p: P2, time: f32| {
        let (x, y) = (p[0], p[1] - 19.4);
        let (r, a) = (x.hypot(y), y.atan2(x) / TAU);
        let base = fade(&[0x6E1C1C, 0x531420, 0x3A0D1C, 0x240815, 0x14050E], r / 11.0, p);
        // Los rayos y el aro del sol.
        let ray = (a * 20.0 + 0.25).rem_euclid(1.0) < 0.5;
        let base = if ray { dust(base, 0x8F2E1E, 0.75 - r / 12.0, p) } else { base };
        if (r - 3.9).abs() < 0.14 || (r - 4.5).abs() < 0.07 {
            return GOLD.at(0.62 + a.sin() * 0.3);
        }
        // Pavesas que suben.
        let q = [p[0], (p[1] - time * 16.0).rem_euclid(16.0)];
        if random(q, 40) > 0.991 { lit(if random(q, 41) > 0.5 { 0xFFC24A } else { 0xFF7A2A }) } else { base }
    };
    let mut wing: Vec<Shape> = Vec::new();
    // Las largas, de abajo arriba; encima las cortas y, sobre el hueso, las menudas.
    for i in 0..7 {
        let k = i as f32 / 6.0;
        let at = [1.0 + k * 2.3, 17.0 + k * 1.9, 0.0];
        wing.push(feather(at, -74.0 + k * 62.0, [4.2 + k * 0.3, 1.5], 0.45 + k * 0.1, RED, 0.16));
    }
    for i in 0..6 {
        let k = i as f32 / 5.0;
        wing.push(feather([3.3 - k * 0.2, 19.0 + k * 0.4, 0.0], 2.0 + k * 84.0, [3.5 + (k * 3.0).sin() * 0.7 + k * 0.5, 1.35], 0.6 + k * 0.1, RED, 0.16));
    }
    for i in 0..7 {
        let k = i as f32 / 6.0;
        wing.push(feather([1.0 + k * 2.4, 17.7 + k * 1.9, 0.0], -66.0 + k * 84.0, [2.3, 1.15], 0.95, HOT, 0.3));
    }
    for i in 0..5 {
        let k = i as f32 / 4.0;
        wing.push(feather([3.1 - k * 0.3, 19.5 + k * 0.5, 0.0], 20.0 + k * 66.0, [2.2, 1.0], 1.1, HOT, 0.3));
    }
    wing.push(snake(bend(&[[0.6, 17.6, 0.9, 0.6], [2.0, 18.7, 0.9, 0.56], [3.3, 20.0, 0.9, 0.4]], 14), |d| {
        let (v, u) = (d.d / 0.45, d.t * 1.6);
        HOT.at(if (v + (u - (u + v.floor() * 0.5).round()).abs()).rem_euclid(1.0) < 0.3 { 0.42 } else { 0.8 })
    }));
    let mut tail: Vec<Shape> = Vec::new();
    for (turn, long) in [(38.0, 5.2), (25.0, 6.6), (12.5, 7.6)] {
        tail.push(feather([0.3, 15.0, 0.0], -90.0 + turn, [long, 1.5], 0.6, RED, 0.24));
    }
    let eye = |turn: f32, long: f32, z: f32| {
        let (s, c) = turn.to_radians().sin_cos();
        let at = [s * long + 0.3 * turn.signum(), 15.0 - c * long, z];
        ball(at, [0.52, 0.6, 0.4], |d| if d.t < 0.42 { lit(0xEFFFFF) } else if d.t < 0.74 { lit([0x35D3FF, 0x7BE8FF][(((d.time + d.at[0] * 0.1) * TAU).sin() > 0.0) as usize]) } else { rgb(0xFFD257) })
    };
    let mut eyes: Vec<Shape> = Vec::new();
    for (turn, long) in [(38.0, 4.5), (25.0, 5.9), (12.5, 6.9)] {
        eyes.extend([eye(turn, long, 0.6).lit(), eye(-turn, long, 0.6).lit()]);
    }
    let both_sides = |all: Vec<Shape>| all.into_iter().flat_map(pair).collect::<Vec<_>>();
    let breast = |d: &Dot| {
        let (v, u) = (d.at[1] / 0.42, d.at[0] / 0.5);
        let row = v.floor();
        let k = (u + row * 0.5).rem_euclid(1.0) - 0.5;
        HOT.at(if v.rem_euclid(1.0) < 0.2 + k * k * 2.2 { 0.3 } else { 0.62 + (d.at[1] - 16.0) * 0.08 })
    };
    cut(|p| p[1] > 9.4 + p[0].abs() * 0.34 + ((p[0] * 2.0).sin() * 0.3).abs(), sky)
        .alive()
        .with(both_sides(tail))
        .with([feather([0.0, 15.0, 0.0], -90.0, [8.2, 1.6], 0.75, RED, 0.24)])
        .with(eyes)
        .with([eye(0.0, 7.4, 0.8).lit()])
        .with(both_sides(wing))
        .with([ball([0.0, 16.4, 0.4], [1.15, 2.1, 1.2], breast)])
        .with([0.0, 14.0, -14.0, 28.0, -28.0].map(|t| feather([t * 0.012, 15.6, 0.0], -90.0 + t, [2.5, 0.9], 1.25, HOT, 0.34)))
        .with([snake(bend(&[[0.0, 17.8, 1.0, 0.8], [0.35, 19.2, 1.0, 0.6], [0.15, 20.5, 1.1, 0.56]], 12), breast)])
        .with([(74.0, 1.9), (96.0, 2.1), (118.0, 1.7), (54.0, 1.4)].map(|(turn, long)| feather([0.25, 21.0, 0.0], turn, [long, 0.7], 0.9, HOT, 0.5)))
        .with([
            ball([0.0, 21.0, 1.0], [0.82, 0.74, 0.9], |d| if (d.at[0] + 0.32).hypot(d.at[1] - 21.12) < 0.17 { lit(0xD9FFFF) } else { HOT.at(0.66 - d.x * 0.24) }),
            flat(vec![[-0.5, 21.35], [-1.2, 21.15], [-1.75, 20.55], [-1.2, 20.7], [-0.5, 20.65]], raised(1.3), |d| GOLD.at(0.5 + d.far * 1.6)),
        ])
        .sew()
}

/// La cara de un oni, con los cuernos saliendo por los hombros y la barba haciendo el bajo.
pub fn oni() -> Model {
    const SKIN: Ramp = Ramp([0x2E060A, 0x5E0C12, 0x93161A, 0xC82A24, 0xEE5038, 0xFF9168]);
    const HAIR: Ramp = Ramp([0x050409, 0x0C0912, 0x171121, 0x261B35, 0x3B2B50, 0x5C4678]);
    let back = |p: P2, _: f32| {
        // Olas de tela en granate muy oscuro, con hilo de oro.
        let r = 1.25;
        let mut c = rgb(0x12070C);
        for row in 0..30 {
            let cy = 6.0 + row as f32 * r * 0.5;
            let shift = if row % 2 == 0 { 0.0 } else { r };
            let cx = ((p[0] + shift) / (2.0 * r)).round() * 2.0 * r - shift;
            let d = (p[0] - cx).hypot(p[1] - (21.0 - cy + 6.0));
            if d < r && p[1] > 21.0 - cy + 5.95 {
                c = if d > r - 0.13 { rgb(0x7A5420) } else if d > r * 0.6 - 0.1 && d < r * 0.6 + 0.02 { rgb(0x4E2A1C) } else { rgb([0x1C090F, 0x260C13][(d > r * 0.6) as usize]) };
            }
        }
        c
    };
    let tone = |base: f32| {
        move |d: &Dot| {
            let pore = d.grain(0.07, 5);
            let line = if (((d.at[0].abs() * 1.4 - d.at[1]) * 2.1).sin() > 0.9) && d.far > 0.3 { -0.14 } else { 0.0 };
            SKIN.at(base + pore + line + if d.far < 0.16 { -0.16 } else { (d.far * 0.12).min(0.14) })
        }
    };
    let tusk = |d: &Dot| BONE.at(0.56 + d.far * 1.1 + if d.x < 0.0 { 0.12 } else { -0.05 });
    let face = both(&[[0.0, 22.8], [1.6, 22.7], [3.0, 21.9], [3.8, 20.2], [4.0, 18.3], [3.8, 16.2], [3.2, 14.2], [2.2, 12.6], [1.0, 11.7], [0.0, 11.5]]);
    let mouth = both(&[[0.0, 15.7], [1.2, 15.9], [2.4, 15.7], [2.8, 14.8], [2.2, 13.5], [1.1, 12.9], [0.0, 12.8]]);
    let hem = |x: f32| 9.6 + x.abs() * 0.2 - ((x * 1.9).sin() * 0.5).abs();
    let lock = |x: f32, y: f32, turn: f32, long: f32, z: f32| {
        flat(vec![[0.0, -0.5], [long * 0.5, -0.42], [long, 0.0], [long * 0.55, 0.34], [0.0, 0.5]], raised(z), move |d| HAIR.at(0.24 + d.x / long * 0.3 + ((d.y * 9.0).sin() > 0.55) as i32 as f32 * 0.26 + if d.far < 0.13 { 0.2 } else { 0.0 })).set([x, y, 0.0], turn)
    };
    // La melena, alrededor.
    let mut hair: Vec<Shape> = Vec::new();
    for (x, y, turn, long, z) in [(3.6, 21.0, 30.0, 2.6, 0.5), (3.9, 19.6, 8.0, 2.6, 0.5), (4.0, 18.0, -14.0, 2.7, 0.5), (3.9, 16.4, -34.0, 2.9, 0.55), (3.4, 14.8, -50.0, 3.4, 0.6), (2.8, 13.4, -62.0, 4.2, 0.7), (2.0, 12.6, -72.0, 5.0, 0.8), (1.1, 12.2, -82.0, 5.4, 0.9)] {
        hair.extend(pair(lock(x, y, turn, long, z)));
    }
    hair.push(lock(0.0, 12.2, -90.0, 5.6, 1.0));
    for (x, turn, long) in [(0.7, 96.0, 1.5), (1.7, 82.0, 1.7), (2.6, 60.0, 1.8)] {
        hair.extend(pair(lock(x, 22.4, turn, long, 0.8)));
    }
    let tooth = |x: f32, y: f32, tall: f32| flat(vec![[-0.27, 0.0], [0.27, 0.0], [0.22, tall], [-0.22, tall]], raised(1.05), |d| BONE.at(0.8 - d.x.abs() * 1.2)).at([x, y, 0.0]);
    let mut teeth: Vec<Shape> = Vec::new();
    for i in 0..3 {
        let x = 0.3 + i as f32 * 0.58;
        teeth.extend(pair(tooth(x, 15.75 + (i == 2) as i32 as f32 * 0.02, -0.62)));
        teeth.extend(pair(tooth(x, 13.0 + x * 0.1, 0.55)));
    }
    let gem = |d: &Dot| if d.t < 0.4 { lit(0xE8FFF6) } else if d.t < 0.8 { lit([0x3BE8B0, 0x62FFCB][(((d.time) * TAU).sin() > 0.0) as usize]) } else { GOLD.at(0.8) };
    cut(move |p| p[1] > hem(p[0]), back)
        .with(hair)
        .with([flat(face, domed(0.7, 0.45, 1.0), tone(0.5))])
        // La boca, abierta hasta el fondo.
        .with([flat(mouth.clone(), raised(4.0), |_| CLEAR).hole(), flat(mouth.clone(), raised(0.3), |d| if d.y < 13.9 && d.x.abs() < 1.2 { rgb(0xC43A4E) } else { rgb(0x1A0407) })])
        .with(teeth)
        .with(pair(flat(vec![[1.95, 15.9], [2.62, 15.8], [2.1, 14.0]], domed(1.2, 0.2, 1.5), tusk)))
        .with(pair(flat(vec![[2.05, 13.2], [2.9, 13.7], [3.1, 15.4], [2.95, 16.9], [2.5, 15.4]], domed(1.4, 0.2, 1.8), tusk)))
        // Los labios, los pómulos y la nariz.
        .with([stroke([[-2.6, 15.7], [-1.5, 16.15], [0.0, 16.0], [1.5, 16.15], [2.6, 15.7]].into(), [0.24, 0.24], 1.4, |_| SKIN.at(0.7))])
        .with(pair(ball([2.7, 17.3, 0.4], [1.0, 0.8, 1.3], |d| SKIN.at(0.82 - d.t * 0.36 + d.y * 0.1))))
        .with([flat(both(&[[0.0, 19.8], [0.42, 19.3], [0.55, 18.0], [1.2, 17.2], [1.15, 16.5], [0.5, 16.3], [0.0, 16.5]]), |_, far| if far < 0.2 { 1.4 } else if far < 0.42 { 1.8 } else { 2.2 }, |d| if d.x.abs() > 0.45 && d.x.abs() < 0.85 && (d.y - 16.75).abs() < 0.16 { rgb(0x1E0407) } else { SKIN.at(0.62 - d.x.abs() * 0.2 + d.far * 0.3) })])
        // Los ojos, bajo un ceño de fuego.
        .with(pair(flat(vec![[0.6, 18.5], [1.4, 19.3], [3.0, 19.8], [3.4, 19.1], [2.5, 18.2], [1.3, 17.9]], raised(1.1), |d| {
            if d.far < 0.16 {
                rgb(0x180408)
            } else if (d.x.abs() - 1.9).abs() < 0.13 {
                rgb(0x1C0502)
            } else {
                lit(if (d.x.abs() - 1.9).abs() < 0.42 { 0xFFF6B0 } else { 0xFFC02E })
            }
        })))
        .with(pair(flat(vec![[0.2, 19.0], [0.35, 20.2], [1.0, 20.0], [1.5, 21.0], [2.1, 20.6], [2.9, 21.7], [3.2, 20.9], [4.3, 21.6], [3.8, 20.0], [2.4, 19.7], [1.2, 19.0]], domed(1.5, 0.2, 1.85), |d| HAIR.at(0.4 + ((d.x.abs() * 3.0 - d.y * 2.2).sin() > 0.5) as i32 as f32 * 0.24 + if d.far < 0.14 { 0.24 } else { 0.0 }))))
        .with([ball([0.0, 21.4, 1.0], [0.62, 0.72, 0.8], gem).lit()])
        .with(pair(vein(bend(&[[1.9, 21.9, 0.8, 0.85], [3.3, 22.7, 1.0, 0.72], [4.8, 23.0, 1.0, 0.54], [5.9, 24.2, 0.9, 0.34], [6.1, 25.8, 0.8, 0.1]], 26), 1.0, |d| d.horn(BONE, 8.0))))
        .sew()
}
