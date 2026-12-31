//! Las que no pisan: guivernos, pájaros, lo que flota y las de túnica.

use std::f32::consts::{PI, TAU};

use super::brain::{Act, Brain, Nature, Star, ease};
use super::rig::*;
use crate::paint::chance;

/// Una pata suelta: giros del mundo de muslo, caña y pie (0 = colgando recta).
fn hang(out: &mut Pose, i: usize, [a, b, c]: [f32; 3], toes: f32, body: f32) {
    out[LEG + i * 4..LEG + i * 4 + 4].copy_from_slice(&[a - body, b - a, c - b, toes]);
}
/// Un sobresalto cada `every` segundos: a qué lado y cuánto (0–1). Siempre a
/// destiempo, para que no canse.
fn jolt(clock: f32, every: f32, long: f32, seed: u32) -> (f32, f32) {
    let n = (clock / every).floor();
    let dice = |k: i32| chance(n as i32, k, seed);
    let from = dice(1) * (every - long);
    let on = during(clock - n * every, from, from + long, 0.07);
    (if dice(2) < 0.5 { -1.0 } else { 1.0 }, if dice(3) < 0.72 { on } else { 0.0 })
}

// --- guivernos ---

pub(super) fn wyvern(b: &Beast, m: &Brain) -> Pose {
    let (t, c) = (m.since, m.clock);
    let v = m.drift;
    // Para el rizo se tumba en el aire, como si volara deprisa.
    let flip = m.flip().unwrap_or_default();
    let hover = (1.0 - ease(1.5, 5.4, v)) * (1.0 - flip.level);
    let beat = m.flap * TAU;
    let gaze = [m.gaze[0].x, m.gaze[1].x];
    let lead = (m.spin * 0.06).clamp(-26.0, 26.0);
    let mut out = [0.0; COUNT];
    let mut own = 0.0;
    let (mut show, mut tuck) = (0.0, 0.0);
    // Lo que se ladea de más en las curvas, y lo que cuelga boca abajo.
    let (mut bank, mut hung, mut peek) = (0.0, 0.0, 0.0);
    let (mut neck, mut head) = ([0.0; 2], [0.0; 3]);
    let mut arch = 7.0 + (c * 1.07).sin() * 6.0 - (beat - 0.9).sin() * 4.0;
    out[JAW] = 2.0 + (c * 0.8).sin().max(0.0) * 5.0;
    let mut tail = Sway { lift: 0.0, wave: 9.0 * b.wag, beat: m.wag, late: 0.62, ripple: 7.0, curl: 8.0 * hover + (c * 0.7).sin() * 10.0, side: (c * 0.43).sin() * 12.0, wind: 0.0 };
    // Bracitos recogidos en el pecho y patas colgando, o hacia atrás al correr.
    let sway = (m.lean[0].x * 1.7).clamp(-26.0, 26.0) + (c * 1.9).sin() * 4.0;
    let twitch = |k: f32| ((c * 0.7 + k).sin() - 0.72).max(0.0) * 30.0 * (c * 23.0).sin();
    let mut arms = [0.0, 1.9].map(|k: f32| [20.0 + sway * 0.5 + (c * 2.1 + k).sin() * 7.0, -58.0 + (c * 2.1 + k - 0.6).sin() * 10.0 + twitch(k), -34.0 + (c * 2.1 + k - 1.2).sin() * 13.0 - twitch(k + 0.4)]);
    let mut legs = [0.0, 1.9].map(|k: f32| {
        let own = sway + (c * 2.3 + k).sin() * 8.0 + (beat - 0.9).sin() * 6.0;
        [-36.0 * hover + 50.0 * (1.0 - hover) + own, 30.0 * hover + 84.0 * (1.0 - hover) + own * 1.3, 34.0 * hover + 104.0 * (1.0 - hover) + own * 1.5]
    });
    match m.act {
        Act::Roar | Act::Fire | Act::Cheer | Act::Howl => {
            let pull = during(t, 0.0, 0.5, 0.2);
            let on = during(t, 0.36, m.long - 0.1, 0.16);
            let shake = (t * 76.0).sin() * on;
            own = -10.0 * pull + 12.0 * on + shake;
            neck[0] = -26.0 * pull + 16.0 * on;
            arch += 14.0 * pull - 9.0 * on;
            head = [12.0 * pull - 14.0 * on + shake, 0.0, shake * 1.4];
            out[JAW] = 44.0 * on;
            tail = Sway { lift: 18.0 * on, wave: 8.0 + 12.0 * on, beat: t * 8.0, ..tail };
            for a in &mut arms {
                *a = [a[0] - 34.0 * on, a[1] - 26.0 * on + shake * 3.0, a[2] - 20.0 * on];
            }
            show = on * 0.6;
            if m.act == Act::Fire {
                out[FIRE] = during(t, 0.5, m.long - 0.15, 0.14);
                neck[1] = 18.0 * ((t - 0.5) * 3.4).sin() * on;
            }
        }
        // Un tonel, con las alas recogidas.
        Act::Flutter => {
            let u = m.part();
            // Se ladea un pelo hacia el otro lado, gira, y al acabar se pasa y vuelve.
            out[BODY_R] = 360.0 * (1.034 * ease(0.14, 0.8, u) - 0.034 * ease(0.8, 1.0, u)) - 15.0 * ease(0.0, 0.16, u) * (1.0 - ease(0.16, 0.36, u));
            tuck = during(u, 0.08, 0.86, 0.2);
            own = -8.0 * tuck;
        }
        Act::Stretch => {
            let on = during(t, 0.0, m.long, 0.6);
            show = on;
            neck[0] = -20.0 * on;
            out[JAW] += 30.0 * during(t, 0.6, 1.9, 0.4);
            tail.lift = 24.0 * on;
        }
        Act::Shake => {
            let on = during(t, 0.0, m.long, 0.2);
            let w = t * 48.0;
            out[BODY_R] = 12.0 * w.sin() * on;
            head[2] = -26.0 * (w - 0.9).sin() * on;
            tail = Sway { wave: 16.0 * on + 4.0, beat: w - 1.4, late: 0.55, ..tail };
        }
        Act::Loop => {
            // Un aletazo para entrar, la vuelta planeando con el cuello y la cola curvados
            // por el aro, y al salir frena abriendo las alas.
            neck[0] = -20.0 * flip.tuck - 12.0 * flip.open;
            head[0] = 10.0 * flip.open;
            arch *= 1.0 - flip.tuck;
            out[JAW] += 24.0 * flip.open;
            show = 0.7 * flip.open;
            tail = Sway { lift: 22.0 * flip.tuck, wave: 9.0 * b.wag * (1.0 - 0.6 * flip.tuck), ripple: 7.0 - 4.0 * flip.tuck, ..tail };
        }
        Act::Star if m.doing(Star::Orbit) => {
            // Vueltas a toda velocidad, ladeado como un halcón; al final frena de golpe
            // abriendo las alas y escupe fuego.
            let on = during(t, 0.15, 5.1, 0.6);
            let stop = during(t, 4.95, m.long, 0.22);
            let fire = during(t, 5.25, m.long - 0.12, 0.14);
            bank = -m.spin * 0.08 * on;
            tuck = 0.3 * on * (0.5 + 0.5 * (t * 2.3).sin());
            own = 8.0 * on - 16.0 * stop + (t * 70.0).sin() * fire;
            neck[0] = -10.0 * stop;
            head[0] = 10.0 * stop;
            (out[STAR], out[FIRE], out[JAW]) = (on, fire, out[JAW] + 42.0 * fire);
            show = 0.5 * stop;
            tail = Sway { wave: 9.0 - 4.0 * on, ripple: 7.0 - 3.0 * on, ..tail };
        }
        Act::Star if m.doing(Star::Hang) => {
            // Media vuelta de lado, se agarra a su hueso y se envuelve en las alas. Al
            // rato las abre un poco y se asoma; luego se suelta.
            hung = during(t, 0.85, m.long - 0.5, 0.65);
            peek = during(t, 3.9, 5.9, 0.35);
            out[BODY_R] = 180.0 * ease(0.8, 1.45, t) + 180.0 * ease(m.long - 1.15, m.long - 0.5, t);
            own = -16.0 * hung;
            neck[1] = 34.0 * ((t - 3.9) * 3.1).sin() * peek;
            head[2] = 16.0 * ((t - 3.9) * 3.1).cos() * peek;
            out[JAW] += 26.0 * during(t, 4.4, 5.2, 0.2);
            tail = Sway { curl: 90.0 * hung, wave: 9.0 * (1.0 - hung * 0.6), ..tail };
            let grip = [3.0 + (c * 1.7).sin() * 3.0, 0.0, 0.0];
            legs = legs.map(|l| std::array::from_fn(|i| l[i] + (grip[i] - l[i]) * hung));
            arms = arms.map(|a| std::array::from_fn(|i| a[i] + ([12.0, -70.0, -50.0][i] - a[i]) * hung));
            out[STAR] = during(t, 0.75, m.long - 0.75, 0.25);
        }
        _ => {}
    }
    // Erguido cuando flota y tumbado hacia delante cuando corre.
    let calm = (-b.tilt * hover - 8.0 - m.climb * 3.0 - m.lean[0].x * 0.3).clamp(-b.tilt - 16.0, 32.0) + (beat - 0.3).sin() * 3.5;
    let pitch = calm + own;
    out[BODY_Y] = -beat.cos() * 1.3 + (c * 1.3).sin() * 0.5;
    out[BODY_P] = pitch;
    out[BODY_R] += (bank - m.spin * 0.13 - m.lean[1].x * 0.6).clamp(-40.0 - bank.abs(), 40.0 + bank.abs()).clamp(-62.0, 62.0) + (c * 0.9).sin() * 2.5;
    out[BODY_W] = (c * 0.57).sin() * 6.0 * hover;
    let rear = 10.0 * hover + (beat - 0.7).sin() * 5.0;
    (out[REAR_P], out[REAR_W]) = (rear, -lead * 0.4 + (c * 1.1).sin() * 5.0);
    // El cuello deshace lo que se yergue el cuerpo: la cabeza va a nivel.
    let nod = beat.sin() * 3.0;
    bend(&mut out, -pitch * 0.62 + gaze[1] * 0.3 - nod + neck[0], gaze[0] * 0.42 + lead * 0.6 + (c * 0.83).sin() * 7.0 + neck[1], arch);
    out[HEAD_P] = -pitch * 0.38 + gaze[1] * 0.7 + nod * 0.6 + head[0];
    out[HEAD_W] = gaze[0] * 0.58 + lead * 0.4 - (c * 0.83).sin() * 5.0 + head[1];
    out[HEAD_R] = (c * 0.6).sin() * 5.0 + head[2];
    for i in 0..2 {
        hang(&mut out, i, arms[i], 16.0 + twitch(i as f32 + 2.0), pitch);
        hang(&mut out, i + 2, legs[i], 20.0 + (c * 2.3 + i as f32).sin() * 8.0, pitch + rear);
    }
    tail.put(b, &mut out);
    let mut w = wings(m, 1.0 - tuck * 0.75, show, m.flap);
    let glide = [16.0, 12.0, -5.0, 8.0, 1.0, -8.0, -10.0, w[7]];
    w = std::array::from_fn(|i| w[i] + (glide[i] - w[i]) * flip.tuck);
    if hung > 0.0 {
        let breath = (c * 1.9).sin();
        let shut = [-76.0 + breath * 3.0 + peek * 30.0, 16.0, 0.0, 0.0, 1.0, -34.0 - breath * 3.0 + peek * 16.0, -40.0 + peek * 22.0 + (c * 1.9 - 0.7).sin() * 3.0, 0.0];
        w = std::array::from_fn(|i| w[i] + (shut[i] - w[i]) * hung);
    }
    out[WING..WING + 8].copy_from_slice(&w);
    (out[OPEN], out[LIDS], out[TURN]) = (1.0 - tuck * 0.6, m.lids.max(0.5 * hung * (1.0 - peek)), spun(c * 160.0));
    (out[EAR], out[EAR + 1]) = (flick(m.ears[0]) * 24.0 * (c * 40.0).sin() - 20.0 * (1.0 - hover), flick(m.ears[1]) * -24.0 * (c * 40.0).sin() - 20.0 * (1.0 - hover));
    // Lo que baja a dormirse a tus pies se tumba según toca el suelo.
    let down = if m.doing(Star::Curl) { 1.0 - m.fly.x.clamp(0.0, 1.0) } else { 0.0 };
    if down > 0.001 {
        let low = super::ground::curled(b, m);
        out = std::array::from_fn(|i| if i == TURN { out[i] } else { out[i] + (low[i] - out[i]) * down });
    }
    out
}

// --- pájaros ---

pub(super) fn bird(_: &Beast, m: &Brain) -> Pose {
    let (t, c) = (m.since, m.clock);
    let v = m.drift;
    let fly = m.fly.x.clamp(0.0, 1.0);
    let beat = m.flap * TAU;
    let hover = 1.0 - ease(1.0, 4.6, v);
    let gaze = [m.gaze[0].x, m.gaze[1].x];
    let lead = (m.spin * 0.06).clamp(-26.0, 26.0);

    // Volando: el cuerpo se tumba con la velocidad y sube con cada golpe de ala.
    let mut air = [0.0; COUNT];
    let pitch = (-15.0 * hover - m.climb * 4.5 - m.lean[0].x * 0.4).clamp(-48.0, 42.0);
    air[BODY_Y] = -(beat + 0.35).cos() * 1.5;
    air[BODY_P] = pitch + beat.sin() * 4.0;
    air[BODY_R] = (-m.spin * 0.13 - m.lean[1].x * 0.8).clamp(-42.0, 42.0) + (c * 0.9).sin() * 3.0;
    let mut call = 0.0;
    if matches!(m.act, Act::Roar | Act::Howl | Act::Cheer) {
        call = ((t * 2.1).fract() * PI).sin().powi(2) * during(t, 0.0, m.long, 0.1);
    }
    // Anuncia con un graznido que se te va a subir.
    if m.act == Act::Star {
        call = ((t * 2.1).fract() * PI).sin().powi(2) * during(t, 0.0, 0.95, 0.1);
    }
    // Mira la hora: levanta la pata y recoge la cadena.
    let time = if m.act == Act::Clock { during(t, 0.0, m.long, 0.42) } else { 0.0 };
    let peer = during(t, 0.4, m.long - 0.25, 0.25) * f32::from(m.act == Act::Clock);
    // El cuello se estira hacia delante y la cabeza va a nivel.
    bend(&mut air, 30.0 - pitch * 0.5 + (beat - 0.6).sin() * 4.0 - 10.0 * call, gaze[0] * 0.3 + lead * 0.5, 4.0);
    (air[HEAD_P], air[HEAD_W]) = (-30.0 - pitch * 0.5 + gaze[1] * 0.8 - beat.sin() * 2.0 - 14.0 * call, gaze[0] * 0.6 + lead * 0.5);
    air[HEAD_R] = (c * 0.7).sin() * 6.0;
    air[JAW] = 34.0 * call + 3.0;
    air[REAR_P] = 5.0 - pitch * 0.25 + (beat - 1.4).sin() * 8.0 + m.climb * 2.0;
    air[REAR_W] = -lead * 0.5 + (c * 1.3).sin() * 4.0;
    air[FAN] = 0.55 + hover * 0.45 + (beat - 1.0).sin() * 0.12;
    for i in 0..2 {
        // Las patas cuelgan abiertas y se recogen al correr.
        let own = (c * 2.3 + i as f32 * 1.4).sin() * 6.0 + m.lean[0].x + (beat - 1.1).sin() * 5.0;
        let body = air[BODY_P];
        let mut leg = [-8.0 * hover + 40.0 * (1.0 - hover) + own, 16.0 * hover + 62.0 * (1.0 - hover) + own * 1.4, 12.0 * hover + 60.0 * (1.0 - hover) + own];
        if i == 0 {
            // La del reloj, delante del pico.
            for (a, to) in leg.iter_mut().zip([-84.0, -104.0, -70.0]) {
                *a += (to + own * 0.3 - *a) * time;
            }
        }
        hang(&mut air, i + 2, leg, 20.0 + own, body);
    }
    // Inclina la cabeza hacia la esfera, y de un golpe la mira con el otro ojo.
    let turns = (t * 0.62).fract();
    let eye = 2.0 * ease(0.52, 0.575, turns) * (1.0 - ease(0.945, 1.0, turns)) - 1.0;
    air[HEAD_P] += (34.0 - gaze[1] * 0.8) * peer;
    air[HEAD_W] += (-10.0 - gaze[0] * 0.6 + eye * 7.0) * peer;
    air[HEAD_R] += eye * 15.0 * peer;

    // Posado: movimientos secos y cortos, como un pájaro de verdad.
    let mut out = [0.0; COUNT];
    let breath = (c * 2.6).sin();
    let snap = |v: f32, by: f32| (v / by).round() * by;
    out[BODY_Y] = 0.15 + breath * 0.1 - m.thud * 1.3;
    out[BODY_P] = -21.0 + breath * 0.9 + m.thud * 9.0;
    out[BODY_R] = (c * 0.5).sin() * 1.6;
    let mut neck = [6.0 + breath * 1.4, 0.0];
    // La cabeza no gira suave: va a saltitos.
    out[HEAD_W] = snap(gaze[0], 14.0);
    out[HEAD_P] = 14.0 + snap(gaze[1], 9.0);
    out[HEAD_R] = snap((c * 0.6).sin() * 22.0, 11.0);
    out[REAR_P] = -4.0 + ((c * 0.45).sin() * 9.0 - 7.6).max(0.0) * 14.0 * (c * 24.0).sin();
    out[FAN] = 0.1;
    let mut open = 0.0;
    match m.act {
        Act::Preen => {
            // Se atusa las plumas del ala.
            let on = during(t, 0.0, m.long, 0.3);
            let nib = (t * 17.0).sin();
            neck = [14.0 * on, -46.0 * on];
            out[HEAD_W] = -70.0 * on + nib * 4.0 * on;
            out[HEAD_P] = 8.0 + (30.0 + nib * 6.0) * on;
            out[HEAD_R] = 16.0 * on;
            out[JAW] = (4.0 + nib * 4.0) * on;
            out[BODY_R] = -7.0 * on;
            open = 0.16 * on;
        }
        Act::Clock => {
            // Se asoma por tu oreja a ver el reloj, y luego mira al frente y grazna.
            let on = during(t, 0.0, m.long - 0.9, 0.35);
            let turns = (t * 0.8).fract();
            let look = 2.0 * ease(0.46, 0.54, turns) * (1.0 - ease(0.93, 1.0, turns)) - 1.0;
            let said = during(t, m.long - 0.75, m.long - 0.1, 0.12);
            out[BODY_R] += 17.0 * on;
            out[BODY_P] += 13.0 * on;
            neck = [neck[0] + 16.0 * on - 8.0 * said, -44.0 * on];
            out[HEAD_W] = out[HEAD_W] * (1.0 - on) - 34.0 * on;
            out[HEAD_P] = out[HEAD_P] * (1.0 - on) + (38.0 + look * 5.0) * on - 12.0 * said;
            out[HEAD_R] = out[HEAD_R] * (1.0 - on) + look * 13.0 * on;
            out[JAW] = 30.0 * said;
            out[FAN] += 0.35 * on;
            open = 0.14 * on;
        }
        Act::Peck => {
            let on = during(t, 0.0, m.long, 0.18);
            let tap = (t * 15.0).sin().max(0.0);
            out[BODY_P] += (26.0 + tap * 10.0) * on;
            neck[0] += (12.0 + tap * 14.0) * on;
            out[HEAD_P] += (14.0 + tap * 14.0) * on;
            out[REAR_P] += 14.0 * on;
        }
        Act::Roar | Act::Howl => {
            // Grazna tres veces, con todo el cuerpo.
            out[BODY_P] += 20.0 * call;
            out[BODY_Y] += 0.5 * call;
            neck[0] -= 10.0 * call;
            out[HEAD_P] -= 18.0 * call;
            out[JAW] = 36.0 * call;
            out[REAR_P] += 12.0 * call;
            out[FAN] += 0.5 * call;
            open = 0.2 * call;
        }
        Act::Shake => {
            let on = during(t, 0.0, m.long, 0.2);
            let w = t * 54.0;
            out[BODY_R] = 9.0 * w.sin() * on;
            out[HEAD_R] = -24.0 * (w - 0.8).sin() * on;
            out[FAN] = 0.8 * on;
            open = (0.18 + 0.1 * w.sin()) * on;
        }
        Act::Flutter | Act::Cheer => {
            let on = during(t, 0.0, m.long, 0.18);
            open = on;
            out[BODY_P] -= 12.0 * on;
            out[BODY_Y] += 0.5 * on;
            out[FAN] = on;
            out[JAW] = 34.0 * call;
        }
        Act::Sleep => {
            let deep = ((c * 1.3).sin() + 1.0) * 0.5;
            out[BODY_Y] = -0.9 + deep * 0.3;
            neck = [16.0, -18.0];
            out[HEAD_P] = 26.0 + deep * 3.0;
            (out[HEAD_W], out[HEAD_R]) = (-14.0, 0.0);
        }
        _ => {}
    }
    bend(&mut out, neck[0], neck[1], 3.0);
    // De pie, el pie sigue plano aunque el cuerpo se incline.
    let body = out[BODY_P];
    for i in 0..2 {
        hang(&mut out, i + 2, [16.0, -14.0, 0.0], 0.0, body);
    }
    let mut all: Pose = std::array::from_fn(|i| out[i] + (air[i] - out[i]) * fly);
    let open = open + (1.0 - open) * fly;
    let seat = if m.perched { 1.0 - fly } else { 0.0 };
    (all[SEAT], all[REEL]) = (seat, 1.0 - 0.72 * time * (1.0 - seat));
    // El reloj destella cuando lo mira.
    all[STAR] = peer * during((c * 0.9).fract(), 0.0, 0.5, 0.2);
    let glide = ease(5.4, 7.4, v);
    let power = 1.0 - glide * 0.4;
    // El ala: cada parte llega más tarde que la anterior, y al subir se encoge.
    let at = |late: f32| (beat - late).sin();
    let rise = (beat - 0.2).cos().max(0.0);
    all[WING] = (15.0 + at(0.0) * 52.0 * power) * open - 62.0 * (1.0 - open);
    all[WING + 1] = (v * 1.6 + rise * 14.0 - 4.0) * open + 66.0 * (1.0 - open);
    all[WING + 2] = at(0.5) * 12.0 * open;
    all[WING + 3] = (rise * 30.0 * power + glide * 8.0) * open;
    all[WING + 4] = open;
    all[WING + 5] = -at(0.8) * 30.0 * power * open;
    all[WING + 6] = -at(1.45) * 36.0 * power * open;
    all[WING + 7] = (m.spin * 0.05 + m.lean[1].x * 0.35).clamp(-16.0, 16.0) * open;
    (all[OPEN], all[LIDS], all[TURN]) = (open, m.lids, spun(c * 160.0));
    all
}

// --- lo que flota y no tiene cuerpo ---

pub(super) fn spirit(_: &Beast, m: &Brain) -> Pose {
    let (t, c) = (m.since, m.clock);
    let v = m.drift;
    let mut out = [0.0; COUNT];
    out[BODY_Y] = (c * 1.5).sin() * 1.1 + (c * 0.67).sin() * 0.6;
    out[BODY_P] = (v * 3.6 + m.lean[0].x * 0.9).clamp(-26.0, 34.0) + (c * 0.9).sin() * 5.0;
    out[BODY_R] = (-m.lean[1].x * 1.3 - m.spin * 0.05).clamp(-28.0, 28.0) + (c * 0.7).sin() * 6.0;
    (out[HEAD_W], out[HEAD_P]) = (m.gaze[0].x, m.gaze[1].x);
    out[HEAD_R] = (c * 0.57).sin() * 7.0;
    out[LIDS] = m.lids;
    // Lo que late, lo que se abre y lo que se traga.
    let breath = (c * 2.1).sin() * 0.03;
    let (mut size, mut disc, mut near) = (1.0 + breath, 1.0 + (c * 1.3).sin() * 0.04, 1.0);
    match m.act {
        Act::Roar | Act::Cheer | Act::Howl => {
            let pull = during(t, 0.0, 0.5, 0.2);
            let on = during(t, 0.36, m.long - 0.1, 0.14);
            size += 0.24 * on - 0.2 * pull + (t * 60.0).sin() * 0.02 * on;
            disc += 0.4 * on - 0.3 * pull;
            near += 0.5 * on - 0.4 * pull;
            out[JAW] = on;
        }
        Act::Star if m.doing(Star::Burst) => {
            // Se lo traga todo girando cada vez más deprisa, se queda en un punto,
            // tiembla, y revienta en luz.
            let suck = ease(0.1, 1.85, t) * (1.0 - ease(2.0, 2.2, t));
            let boom = ease(2.0, 2.14, t) * (1.0 - ease(2.35, 3.3, t));
            size = size * (1.0 - 0.7 * suck) + 0.4 * boom;
            disc = disc * (1.0 - 0.84 * suck) + 0.7 * boom;
            near = near * (1.0 - 0.92 * suck) + 0.8 * boom;
            out[FIRE] = ease(2.0, 2.12, t) * (1.0 - ease(2.2, 2.75, t));
            out[STAR] = ease(2.02, 3.5, t);
            out[JAW] = 0.9 * boom;
            out[BODY_R] += (t * 70.0).sin() * 4.0 * suck * suck;
        }
        Act::Flutter => out[BODY_W] = 360.0 * ease(0.0, 1.0, m.part()),
        Act::Sleep => {
            out[BODY_Y] -= 2.0;
            (size, disc) = (0.92 + breath * 2.0, 0.8 + breath);
            out[LIDS] = 1.0;
        }
        _ => {}
    }
    (out[REAR_P], out[REAR_W], out[OPEN]) = (size, disc, near);
    out[TURN] = spun(c * 96.0 + m.whirl);
    out[ORBIT] = (m.orbit + m.whirl * 0.5) % 360.0;
    out
}

// --- las de túnica: flotan a ras de suelo y se hunden en él ---

pub(super) fn reaper(b: &Beast, m: &Brain) -> Pose {
    // El ángel lo hace todo más despacio.
    let (t, c) = (m.since, m.clock * if m.temper.star == Star::Shroud { 0.66 } else { 1.0 });
    // Las que viven en un pozo salen de él y flotan; las otras dos vuelan siempre.
    let digs = m.temper.nature == Nature::Ghost;
    let low = m.crouch.x.clamp(0.0, 1.0);
    let (rise, fall) = ((m.climb * 0.22).clamp(0.0, 1.0), (-m.climb * 0.22).clamp(0.0, 1.0));
    let v = m.drift;
    let go = ease(0.4, 3.6, v);
    let gaze = [m.gaze[0].x, m.gaze[1].x];
    let lead = (m.spin * 0.07).clamp(-28.0, 28.0);
    let sunk = m.sunk.x;
    let mut out = [0.0; COUNT];
    let float = if digs { 5.4 * (1.0 - ease(0.0, 0.3, sunk)) } else { 0.0 };
    out[BODY_Y] = 0.9 + float + (c * 1.7).sin() * 0.95 + (c * 0.73).sin() * 0.5;
    out[BODY_P] = (v * 4.4 + m.lean[0].x * 0.9).clamp(-18.0, 34.0) + (c * 1.13).sin() * 2.6 + low * 9.0 - rise * 9.0;
    out[BODY_R] = (-m.lean[1].x * 1.2 - m.spin * 0.06).clamp(-26.0, 26.0) + (c * 0.83).sin() * 3.4;
    out[BODY_W] = (c * 0.47).sin() * 7.0 * (1.0 - go) + lead * 0.4;
    // La cabeza: a nivel, mirando, y de repente se tuerce de golpe.
    let (side, snap) = jolt(c, 5.6, 0.95, 7);
    let snap = if m.act == Act::Stand || m.act == Act::Stroll { snap } else { 0.0 };
    let mut neck = [gaze[1] * 0.3 - out[BODY_P] * 0.5, gaze[0] * 0.4 + lead * 0.4];
    out[HEAD_P] = gaze[1] * 0.6 - out[BODY_P] * 0.45 + (c * 1.7 - 0.7).sin() * 2.0 - fall * 12.0;
    out[HEAD_W] = gaze[0] * 0.5 + lead * 0.4;
    out[HEAD_R] = (c * 0.61).sin() * 4.0 + side * snap * (33.0 + (c * 60.0).sin() * 2.0);
    out[JAW] = 2.0 + (c * 0.9).sin().max(0.0) * 5.0 + snap * 14.0;
    // Brazos: cuelgan con el vaivén de lo que pesa.
    let sway = (m.lean[0].x * 1.6).clamp(-24.0, 24.0) + v * 5.0;
    for i in 0..2 {
        let late = c * 1.7 - 0.8 - i as f32 * 1.1;
        // Al caer se le van los brazos arriba; agachada, los cruza.
        out[ARM + i * 3] = sway + late.sin() * 7.0 - 34.0 * low + 12.0 * rise;
        out[ARM + i * 3 + 1] = 7.0 + (late * 0.7).cos() * 4.0 + go * 6.0 + 78.0 * fall - 10.0 * low;
        out[ARM + i * 3 + 2] = -16.0 + (late - 0.7).sin() * 8.0 - go * 10.0 - 52.0 * low;
        let own = sway * 1.2 + (c * 1.9 + i as f32 * 1.7).sin() * 9.0;
        let knee = own * 1.5 + 14.0 + (c * 1.9 + i as f32 * 1.7 - 0.8).sin() * 9.0;
        hang(&mut out, i + 2, [own - 4.0 - 46.0 * low - 16.0 * fall, knee + 40.0 * low + 12.0 * fall, own * 1.3 + 34.0], 14.0, 0.0);
    }
    // La guadaña respira con el cuerpo.
    out[SCYTHE] = (c * 1.7 - 0.5).sin() * 2.6 + go * 8.0;
    out[SCYTHE + 1] = (c * 0.8).sin() * 4.0;
    out[SCYTHE + 2] = (c * 1.1).sin() * 3.0 - m.lean[1].x * 0.5;
    let (mut show, mut wrap, mut gone) = (0.0, 0.0, 0.0);
    let mut hem = Sway { wave: 5.0, beat: c * 1.9, late: 0.9, ripple: 5.5, lift: 0.0, ..Default::default() };
    match m.act {
        Act::Star if m.doing(Star::Tilt) => {
            // Se queda clavada en el aire; la cabeza se tuerce de un golpe y te mira sin
            // parpadear, castañeteando, hasta que se endereza de otro tirón.
            let on = ease(0.2, 0.31, t) * (1.0 - ease(2.66, 2.8, t));
            let creep = ease(0.6, 2.4, t);
            let shiver = (t * 54.0).sin() * on;
            let chatter = during(t, 1.1, 2.5, 0.12) * (t * 40.0).sin().abs();
            for i in [BODY_P, BODY_W, BODY_R] {
                out[i] *= 1.0 - on * 0.8;
            }
            neck = [neck[0] * (1.0 - on) + 5.0 * on, neck[1]];
            out[HEAD_R] = m.hand * on * (44.0 + 13.0 * creep) + shiver * 1.1;
            out[HEAD_P] = out[HEAD_P] * (1.0 - on) + 7.0 * on;
            out[HEAD_W] *= 1.0 - on * 0.6;
            out[JAW] = 3.0 + on * 8.0 + chatter * 13.0;
            for i in 0..2 {
                // Los brazos caen muertos y los dedos se crispan.
                out[ARM + i * 3] *= 1.0 - on;
                out[ARM + i * 3 + 1] += (4.0 - out[ARM + i * 3 + 1]) * on;
                out[ARM + i * 3 + 2] = out[ARM + i * 3 + 2] * (1.0 - on) + shiver * 3.0;
            }
        }
        Act::Star if m.doing(Star::Hide) => {
            // Saluda con la guadaña, se hunde girando y sale segando por donde menos te
            // lo esperas; luego se ríe.
            let (down, hail) = (ease(0.0, 0.9, sunk), during(t, 0.0, 0.6, 0.22));
            let up = ease(2.95, 3.12, t) * (1.0 - ease(3.6, 4.1, t));
            let wind = during(t, 2.4, 3.16, 0.1);
            let cut = ease(3.04, 3.24, t) * (1.0 - ease(3.6, 4.15, t));
            out[BODY_W] += 360.0 * ease(0.35, 1.25, t) - 360.0 * f32::from(t > 2.1) + 34.0 * wind - 44.0 * cut;
            out[BODY_P] += -9.0 * hail + 12.0 * cut;
            out[BODY_Y] += 5.0 * during(t, 3.0, 3.7, 0.28);
            out[SCYTHE] += -30.0 * down.max(wind) - 22.0 * hail + 10.0 * cut;
            out[SCYTHE + 1] += 66.0 * wind - 88.0 * cut;
            out[SCYTHE + 2] += 40.0 * down + 26.0 * hail - 30.0 * cut;
            out[SLASH] = during(t, 3.06, 3.5, 0.1);
            let laugh = during(t, 4.05, m.long - 0.1, 0.18);
            let ha = (t * 15.0).sin().abs();
            out[BODY_P] -= 8.0 * laugh;
            out[HEAD_P] += -10.0 * down - (14.0 + 6.0 * ha) * laugh;
            out[BODY_Y] += ha * 1.1 * laugh;
            out[JAW] += (8.0 + 24.0 * ha) * laugh + 32.0 * up;
            show = up;
            out[HOLE] = during(t, 0.0, 3.8, 0.24);
        }
        Act::Star if m.doing(Star::Shroud) => {
            // Se envuelve en las alas, gira cada vez más deprisa hasta deshacerse en
            // humo, y aparece al otro lado abriéndolas de golpe.
            wrap = ease(0.1, 0.8, t) * (1.0 - ease(2.36, 2.6, t));
            gone = ease(1.3, 1.64, t) * (1.0 - ease(2.2, 2.42, t));
            show = ease(2.36, 2.66, t) * (1.0 - ease(4.7, 5.5, t));
            let (into, from) = (((t - 0.5) / 1.3).clamp(0.0, 1.0), ((t - 2.05) / 0.9).clamp(0.0, 1.0));
            out[BODY_W] += if t < 2.05 { 620.0 * into * into } else { -260.0 * (1.0 - from) * (1.0 - from) } * m.hand;
            out[BODY_Y] += 2.6 * wrap + 2.2 * show;
            out[BODY_P] += 9.0 * wrap - 11.0 * show;
            out[HEAD_P] += 22.0 * wrap - 12.0 * show;
            // Al abrirlas mira al frente, que se le vea la cara.
            out[HEAD_W] *= 1.0 - 0.7 * show;
            neck = [neck[0] + 10.0 * wrap - 6.0 * show, neck[1] * (1.0 - 0.7 * show)];
            out[JAW] += 24.0 * during(t, 2.46, 3.56, 0.2);
            for i in 0..2 {
                out[ARM + i * 3] += -26.0 * wrap - 34.0 * show;
                out[ARM + i * 3 + 1] += 62.0 * show;
                out[ARM + i * 3 + 2] += -20.0 * wrap + 8.0 * show;
            }
            hem = Sway { wave: 5.0 + 9.0 * wrap, beat: c * 1.9 + 5.0 * into, ripple: 9.0, ..hem };
            // El humo salta dos veces: donde se va y donde aparece.
            out[STAR] = if t < 2.05 { ((t - 1.08) / 0.95).clamp(0.0, 1.0) } else { ((t - 2.12) / 1.1).clamp(0.0, 1.0) };
            out[STAR + 1] = ease(2.36, 3.4, t);
            // Se apagan antes de acabar: al volver a su postura no se repiten del revés.
            out[STAR + 2] = during(t, 1.0, 3.6, 0.08);
        }
        Act::Star if m.doing(Star::Ritual) => {
            // Se enciende un círculo en el suelo, se eleva sobre él dando una vuelta y
            // llama a lo que sea que vive debajo.
            let on = during(t, 0.35, m.long - 0.3, 0.85);
            let call = during(t, 1.9, 5.0, 0.3);
            let shake = (t * 46.0).sin() * call;
            out[BODY_Y] += 9.0 * on + (t * 2.6).sin() * 1.2 * on;
            out[BODY_P] -= 9.0 * on;
            out[BODY_W] += 360.0 * m.hand * ease(0.6, m.long - 0.7, t);
            neck[0] -= 12.0 * call;
            out[HEAD_P] += 8.0 * on - 32.0 * call + shake;
            out[HEAD_R] *= 1.0 - on;
            out[JAW] = out[JAW] * (1.0 - on) + 38.0 * call;
            for i in 0..2 {
                let beat = (t * 3.1 + i as f32 * 0.9).sin();
                out[ARM + i * 3] += -34.0 * on - 34.0 * call + beat * 7.0 * on;
                out[ARM + i * 3 + 1] += 58.0 * on + 26.0 * call;
                out[ARM + i * 3 + 2] += -22.0 * on + beat * 9.0 * on + shake * 2.0;
            }
            show = on;
            hem = Sway { wave: 5.0 + 6.0 * on, beat: c * 1.9 + t * 3.0, ripple: 9.0, lift: -8.0 * on, ..hem };
            out[STAR] = during(t, 0.0, m.long, 0.6);
            out[STAR + 1] = (t * 0.55).fract();
            out[STAR + 2] = call;
        }
        Act::Reap => {
            // Coge impulso, siega de lado a lado y se recompone.
            let back = during(t, 0.0, 0.62, 0.34);
            let cut = ease(0.56, 0.74, t);
            let home = ease(1.05, m.long, t);
            let swing = 54.0 * back - 98.0 * cut * (1.0 - home);
            out[BODY_W] += 50.0 * back - 76.0 * cut * (1.0 - home);
            out[SCYTHE + 1] += swing;
            out[SCYTHE] += -16.0 * back + 12.0 * cut * (1.0 - home);
            out[SCYTHE + 2] += 14.0 * back - 34.0 * cut * (1.0 - home);
            out[BODY_P] += -8.0 * back + 14.0 * cut * (1.0 - home);
            out[SLASH] = ease(0.56, 0.68, t) * (1.0 - ease(0.8, 1.12, t));
            out[JAW] += 26.0 * during(t, 0.4, 1.3, 0.2);
            for i in 0..2 {
                out[ARM + i * 3] += -50.0 * back - 70.0 * cut * (1.0 - home);
                out[ARM + i * 3 + 2] += -30.0 * back;
            }
        }
        Act::Hide | Act::Peek => {
            // Gira al hundirse, con la guadaña en alto: es lo último que se ve.
            let down = ease(0.0, 0.9, sunk);
            out[SCYTHE] += -30.0 * down;
            out[SCYTHE + 2] += 40.0 * down;
            out[HEAD_P] -= 10.0 * down;
            if m.act == Act::Hide {
                out[BODY_W] += 360.0 * ease(0.2, 1.0, t) - 360.0 * f32::from(t > 1.7);
                let out_now = ease(2.6, 2.8, t) * (1.0 - ease(3.3, 4.2, t));
                out[SCYTHE + 1] += -70.0 * out_now;
                out[SLASH] = during(t, 2.62, 3.1, 0.1);
                out[JAW] += 30.0 * out_now;
                show = out_now;
            } else {
                // Asomada hasta los ojos, mira a un lado y a otro.
                let look = during(t, 1.4, 3.0, 0.15);
                neck[1] += 20.0 * ((t - 1.4) * 4.2).sin() * look;
                out[HEAD_W] += 34.0 * ((t - 1.4) * 4.2).sin() * look;
                show = during(t, 3.2, m.long, 0.2);
                out[JAW] += 30.0 * show;
            }
            let end = if m.act == Act::Hide { 3.2 } else { 3.75 };
            out[HOLE] = during(t, 0.0, end, 0.22);
        }
        Act::Roar | Act::Cheer | Act::Howl => {
            let pull = during(t, 0.0, 0.5, 0.2);
            let on = during(t, 0.36, m.long - 0.1, 0.15);
            let shake = (t * 70.0).sin() * on;
            out[BODY_P] += -12.0 * pull + 9.0 * on;
            out[BODY_Y] += 1.6 * on;
            neck[0] += -14.0 * pull + 10.0 * on;
            out[HEAD_P] += -10.0 * pull - 4.0 * on + shake;
            out[HEAD_R] = shake * 3.0;
            out[JAW] = 40.0 * on;
            for i in 0..2 {
                out[ARM + i * 3] += -62.0 * on;
                out[ARM + i * 3 + 1] += 46.0 * on;
                out[ARM + i * 3 + 2] += -34.0 * on + shake * 4.0;
            }
            out[SCYTHE] -= 24.0 * on;
            out[SCYTHE + 2] += 30.0 * on;
            show = on;
            hem = Sway { wave: 12.0, beat: t * 11.0, ripple: 11.0, ..hem };
        }
        Act::Flutter => show = during(t, 0.0, m.long, 0.3),
        Act::Strike => {
            // Un zarpazo por delante, una mano tras otra.
            for i in 0..2 {
                let at = 0.28 * i as f32;
                let up = during(t, at, at + 0.45, 0.2);
                let hit = ease(at + 0.4, at + 0.52, t) * (1.0 - ease(at + 0.6, at + 1.1, t));
                out[ARM + i * 3] += -128.0 * up - 40.0 * hit;
                out[ARM + i * 3 + 1] += 28.0 * up - 20.0 * hit;
                out[ARM + i * 3 + 2] += -46.0 * up + 30.0 * hit;
                out[BODY_W] += if i == 0 { -22.0 } else { 22.0 } * hit;
                out[BODY_P] += 9.0 * hit;
            }
            out[JAW] += 24.0 * during(t, 0.3, 1.2, 0.2);
        }
        _ => {}
    }
    out[HOLE] = out[HOLE].max((sunk * 8.0).clamp(0.0, 1.0));
    // Dos ojos la vigilan todo desde el pozo, y parpadean.
    out[PEEP] = ease(0.86, 0.97, sunk) * (1.0 - 0.9 * during((t * 1.3).fract(), 0.0, 0.16, 0.07));
    out[BODY_Y] -= sunk * b.deep;
    // Ya hundida del todo no se dibuja: en el juego podría verse por un hueco.
    out[REAR_P] = (1.0 - ease(0.93, 0.985, sunk)) * (1.0 - gone);
    if m.temper.star == Star::Shroud {
        // Con esa capucha, la cabeza gira poco: es solemne.
        neck[1] *= 0.5;
        out[HEAD_W] *= 0.5;
        out[HEAD_R] *= 0.4;
    }
    bend(&mut out, neck[0], neck[1], 0.0);
    // El manto se queda atrás: arrastra al correr y se levanta al caer.
    hem.lift += out[BODY_P] * -0.5 + fall * 30.0 - low * 6.0;
    hem.put(b, &mut out);
    let mut w = wings(m, 1.0, show, m.flap);
    if m.temper.star == Star::Shroud {
        // Las suyas son enormes y van siempre abiertas: baten despacio y de una pieza.
        let at = |late: f32| (m.flap * TAU - late).sin();
        let shiver = (c * 30.0).sin() * show;
        w = [9.0 + at(0.0) * 13.0 - 9.0 * show, 1.0 - at(0.5) * 7.0 - 11.0 * show, 0.0, 0.0, 1.0, 3.0 * show - at(1.0) * 6.0, shiver * 2.0 - at(1.6) * 9.0, w[7]];
    }
    if wrap > 0.0 {
        let shut = [-86.0 + (c * 1.9).sin() * 2.0, 8.0, 0.0, 0.0, 1.0, -36.0, -42.0, 0.0];
        w = std::array::from_fn(|i| w[i] + (shut[i] - w[i]) * wrap);
    }
    out[WING..WING + 8].copy_from_slice(&w);
    (out[OPEN], out[LIDS]) = (show, m.lids);
    out[TURN] = spun(c * 74.0);
    out[ORBIT] = m.orbit;
    out[ORBIT + 1] = 1.0 - ease(0.05, 0.7, sunk);
    out
}
