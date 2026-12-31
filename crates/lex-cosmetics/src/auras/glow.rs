//! Auras de luz de verdad: sin borde y sin superficie. Se ve a través de ellas, y lo que
//! alumbran se suma a lo que hay detrás.

use super::*;
use crate::light::art::{Levels, bell, ease, patches, shining};
use crate::model::Rgba;

const FILM: Levels = Levels { lit: 12, dark: 1 };
const SIDES: [(f32, &str); 2] = [(1.0, "I"), (-1.0, "D")];

// --- aurora boreal ---

/// Rayos verticales que salen de un borde de abajo nítido y se pierden hacia arriba: verdes
/// al pie, azules en medio y violetas en lo alto.
fn beams(u: f32, v: f32) -> Rgba {
    let (y, all) = FILM.at(v);
    let foot = 0.05 + patches(u, 7, 21) * 0.1;
    let tall = 0.6 + patches(u, 11, 4) * 0.4;
    let h = ((y - foot) / (1.0 - foot) / tall).max(0.0);
    let ray = ((patches(u, 16, 1) * 0.46 + patches(u, 39, 2) * 0.34 + patches(u, 90, 3) * 0.2 - 0.25) * 2.0).clamp(0.0, 1.0);
    let low = ease((y - foot) / 0.07 + 0.5);
    let body = ((-h * 3.2).exp() * 0.62 + (1.0 - h).max(0.0) * 0.42) * ((1.0 - h) / 0.45).clamp(0.0, 1.0);
    let rim = bell(y - foot - 0.03, 0.035) * 0.5;
    let c = blend(&[(0.0, 0xC4FFB4), (0.1, 0x55FF9C), (0.3, 0x2EE8C8), (0.48, 0x6A7BFF), (0.7, 0xC04BFF), (1.0, 0xFF4FC0)], h.min(1.0));
    shining(c, low * (body * (0.24 + 0.76 * ray) + rim * (0.3 + 0.7 * ray)) * all)
}
/// El resplandor entre los rayos: tiñe lo que hay detrás, y por eso se ve también de día.
fn haze(u: f32, v: f32) -> Rgba {
    let (y, all) = FILM.at(v);
    let foot = 0.05 + patches(u, 5, 31) * 0.08;
    let tall = 0.65 + patches(u, 6, 34) * 0.35;
    let h = ((y - foot) / (1.0 - foot) / tall).max(0.0);
    let low = ease((y - foot) / 0.12 + 0.5);
    let body = (-h * 1.1).exp() * ((1.0 - h) / 0.55).clamp(0.0, 1.0);
    let c = blend(&[(0.0, 0x35F08A), (0.3, 0x14BFB4), (0.55, 0x5B4CE6), (0.8, 0x9A2CE0), (1.0, 0xC42CB4)], h.min(1.0));
    shining(c, low * body * (0.4 + 0.6 * patches(u, 13, 37)) * 0.62 * all)
}

/// Aurora boreal: una cortina de luz a tu espalda que se pliega despacio, como las de
/// verdad. Corriendo se queda atrás en dos velos. Cada cierto tiempo se aviva: los rayos
/// suben y los pliegues corren por ella.
pub fn aurora() -> Model {
    const N: usize = 11;
    const STEP: f32 = 1.75;
    const TALL: f32 = 36.0;
    // Más floja en medio: por ahí se te ve la espalda.
    const MUCH: [f32; N] = [0.26, 0.36, 0.58, 0.86, 1.0, 1.0, 0.9, 0.74, 0.54, 0.34, 0.17];
    // Lo que mide el dibujo entero antes de repetirse.
    const TURN: f32 = 52.0;
    let stir = own(0);
    let mut m = around(
        5.6,
        vec![
            (0, arc(&go(), 0.04, 0.3, 0.7, 0.98) * now()),
            turning(1, [36.0, 84.0, 64.0, 32.0, 96.0], own(0) * 80.0),
            // Cuánto se pliega y cuánto se va hacia atrás, cerca del centro y en las puntas.
            (2, form(0, [15.0 + own(0) * 8.0, M::N(12.0), M::N(17.0), M::N(11.0), M::N(12.0)])),
            (3, by(0, [2.5, 6.4, 4.0, 4.0, 9.0])),
            (4, form(2, [19.0 + own(0) * 10.0, M::N(19.0), M::N(22.0), M::N(12.0), M::N(15.0)])),
            (5, by(2, [3.0, 7.2, 8.0, 5.0, 9.0])),
        ],
    );
    let rays = m.light([512, 64 * FILM.rows()], true, beams);
    let mist = m.light([256, 48 * FILM.rows()], false, haze);
    let breath = sin(life() * 47.0) * 0.08;
    m.lights[rays].slides(rest(life() * 0.013, 1.0), "").burns(clamp(0.8 + &breath + &stir * 0.2, 0.0, 1.0));
    m.lights[mist].slides(rest(life() * -0.009, 1.0), "").burns(clamp(0.78 - &breath + &stir * 0.22, 0.0, 1.0));

    let bob = drift(40.0, 0.0);
    let at = spot(0, [p!(0.0, 7.0 + &bob * 0.8, 6.4), p!(0.0, 7.4 + &bob, 6.8), p!(0.0, 1.0 + falling() * 13.0, 6.6), p!(0.0, 3.6 + &bob * 0.4, 6.2), p!(0.0, 13.0, 3.4)]);
    let pitch = by(1, [0.0, -9.0, 6.0, 0.0, 0.0]);
    let size = form(0, [1.0 + &stir * 0.06, M::N(1.0), 1.0 + burst() * 0.12, M::N(0.8), M::N(0.42)]);
    let b = placed(&mut m, "auAurora", at, [pitch, M::N(0.0), M::N(0.0)], size.clone());
    // Los rayos suben al avivarse.
    b.motion.scale[1] = (size * (1.0 + &stir * 0.22)).into();
    for (c, (light, z, from, up, tall)) in [(mist, 2.4, 140.0, 0.6, 1.0), (rays, 0.0, 0.0, 0.0, 1.0), (rays, 1.5, 215.0, 4.2, 0.85)].into_iter().enumerate() {
        for (k, side) in SIDES {
            let mut parent = "auAurora".to_string();
            for j in 0..N {
                let (f, name) = (j as f32, format!("auLuz{c}{side}{j}"));
                let (much, back) = if j < N / 2 { (own(2), own(3)) } else { (own(4), own(5)) };
                // La onda la cruza de un lado a otro.
                let wave = sin(own(1) + (from + k * f * 41.0)) * much;
                let x = k * f * STEP;
                let low = x.min(x + k * STEP);
                let u = 0.5 + low / TURN + c as f32 * 0.31;
                m.bone(&name, &parent, [x, 0.0, z])
                    .rotates("", if j == 0 { wave } else { wave - back * k }, "")
                    .pane(light, [low, up, z], [STEP, TALL * tall, 0.0], Face::North, FILM.strip(u, u + STEP / TURN, MUCH[j]));
                parent = name;
            }
        }
    }
    m
}
