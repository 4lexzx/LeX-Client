//! Lo que arde: fuego, cadena, espiral azul, llama maldita y magma.

use super::*;

const IRON: Ramp = Ramp([0x101217, 0x1E222B, 0x323846, 0x4E576A, 0x7A869D, 0xBCC7DA]);
const EDGE: Ramp = Ramp([0x2A303C, 0x4A5364, 0x7C889C, 0xAEB9CA, 0xDCE4EE, 0xFFFFFF]);
const SPIRIT: Ramp = Ramp([0x0B2390, 0x1548D2, 0x2580FF, 0x4FBCFF, 0xA2E8FF, 0xF4FEFF]);
/// Al revés que el fuego: por dentro negra y por el borde violeta.
const CURSE: Ramp = Ramp([0xF2CCFF, 0xB44CFF, 0x6A1CCB, 0x32106C, 0x130722, 0x050109]);
const BASALT: Ramp = Ramp([0x0B0909, 0x181312, 0x29211F, 0x3F3431, 0x5C4F4A, 0x8A7B74]);

/// Manos de fuego: las llamas suben por la piel y te rodean el puño, con ascuas que
/// se van volando. A ratos se encogen y revientan.
pub fn fire() -> Model {
    let mut m = base("hand-fire", 5.2);
    let c = C.turn();
    m.before.push(C.set(0, keys(&c, &[(0.04, 0.0), (0.2, -0.5), (0.26, 0.85), (0.4, 0.5), (0.76, 0.45), (0.95, 0.0)]) * C.now()));
    m.before.push(C.set(1, clamp((&c - 0.21) * 2.8, 0.0, 1.0) * C.now()));
    for (k, side) in SIDES {
        let air = format!("lexAire{side}");
        licking(of(&mut m, &air), k, 11.7, 8.6, 4.76, FIRE, if k > 0.0 { 3 } else { 14 });
        let flat = calm(&mut m, k, side);
        let list = [[2.2, 11.2, 0.3, 3.6, 7.0], [0.4, 11.4, 2.4, 3.9, 8.2], [0.2, 11.4, -2.4, 3.9, 7.4], [1.9, 11.3, -1.9, 2.8, 5.6], [2.0, 11.3, 2.0, 2.8, 6.0], [0.4, 10.9, 0.0, 4.6, 4.4]];
        blaze(&mut m, &format!("lexLlama{side}"), &flat, k, &list, FIRE, 3, own(0));
        sparks(&mut m, &format!("lexChispa{side}"), &flat, spot(k, 1.0, 13.0, 0.0), 5, 10.0, 0.5, [EMBER.glow(0.95), EMBER.glow(0.6)], M::N(1.0) + own(0) * 0.5);
        burst(&mut m, &format!("lexEstalla{side}"), &flat, spot(k, 0.6, 12.6, 0.0), 10, 7.5, 0.6, [EMBER.glow(1.0), EMBER.glow(0.55)], own(1));
        wave_ring(&mut m, &format!("lexOnda{side}"), &flat, spot(k, 0.0, 12.6, 0.0), [[6.0, 0.0, 0.0], [0.0, 0.0, 6.0]], 0.5, EMBER, own(1));
    }
    m
}

/// Cadena infernal: enrollada al brazo derecho, del hombro al puño, con una punta
/// que cuelga y acaba en gancho. A ratos se pone al rojo desde el puño, echa llamas
/// y da un latigazo.
pub fn chain() -> Model {
    let mut m = base("hand-chain", 5.8);
    let c = C.turn();
    m.before.push(C.set(2, keys(&c, &[(0.3, 0.0), (0.44, 118.0), (0.5, -74.0), (0.58, 34.0), (0.68, 0.0)]) * C.now()));
    let hang = Hang { links: 6, rest: 0.0, run: 12.0, fall: 2.4, swim: 0.0, low: 0.0, force: 88.0, brake: 7.5, quick: 15.0, wave: 0.6, aside: 2.2 };
    m.before.extend(C.hang(hang, [own(2), M::N(0.0)]));
    // Hasta dónde llega el rojo: del puño (0) al hombro (1). Y las llamas.
    m.before.push(C.set(0, 0.34 + sin(life() * 70.0) * 0.07 + keys(&c, &[(0.04, 0.0), (0.26, 0.85), (0.8, 0.85), (0.95, 0.0)]) * C.now() + hit() * 0.4));
    m.before.push(C.set(1, arc(&c, 0.12, 0.3, 0.78, 0.94) * C.now()));
    let cold = |t: f32| IRON.at(t + 0.06);
    let (k, side) = SIDES[1];
    let hand = format!("lexMano{side}");
    let n = 34;
    let line = coil(k, 2.52, [12.7, 22.6], 0.15, 3.1, n);
    for i in 0..n {
        let d = times(unit(minus(line[i + 1], line[i])), 0.24);
        let (p, q) = (minus(line[i], d), plus(line[i + 1], d));
        let (middle, flat) = (between(p, q, 0.5), i % 2 == 0);
        link(of(&mut m, &hand), p, q, outward(k, middle), flat, 1.25, cold);
        // El mismo eslabón al rojo, cuando el calor llega hasta él.
        let b = m.bone(&format!("lexCalor{i}"), &hand, middle);
        b.scales(shown(below(0.06 + i as f32 / 34.0, own(0))));
        let more = times(d, 0.3);
        hot_link(b, minus(p, more), plus(q, more), outward(k, middle), flat, 1.42);
    }
    let flat = calm(&mut m, k, side);
    // El puño siempre lleva fuego; el resto del brazo, solo cuando le toca.
    blaze(&mut m, "lexLlama", &flat, k, &[[1.8, 11.6, 0.2, 3.2, 5.8], [0.3, 11.7, 2.2, 3.3, 6.4], [0.2, 11.7, -2.2, 3.3, 5.8]], FIRE, 11, own(1) * 0.75 - 0.2);
    for (i, [x, y, z, wide, tall]) in [[2.4, 15.6, 0.0, 2.8, 5.2], [0.0, 16.8, 2.4, 2.8, 5.4], [-0.4, 17.4, -2.4, 2.8, 5.0], [2.2, 19.2, 1.0, 2.4, 4.6], [1.0, 21.6, -1.2, 2.4, 4.4]].into_iter().enumerate() {
        let (f, at) = (i as f32, spot(k, x, y, z));
        let b = m.bone(&format!("lexBrazo{i}"), &hand, at);
        b.rotates(level(k) + min(pace(), 1.2) * -36.0 + sin(life() * 170.0 + f * 90.0) * 6.0, "", sin(life() * 140.0 + f * 70.0) * 6.0);
        b.scales(grown(own(1) * (0.95 + sin(life() * (270.0 + f * 31.0)) * 0.12)));
        flame(b, at, wide, tall, FIRE, 21 + i as u32);
    }
    sparks(&mut m, "lexChispa", &flat, spot(k, 1.0, 13.0, 0.0), 5, 10.0, 0.46, [EMBER.glow(0.95), EMBER.glow(0.55)], 0.7 + own(1) * 0.7);
    // Lo que cuelga: a plomo aunque el brazo se balancee.
    let mut parent = flat;
    for i in 0..6 {
        let f = i as f32;
        let p = spot(k, 0.9, 12.0 - f * 1.32, 0.0);
        let me = format!("lexPunta{i}");
        let [x, z] = C.link(i);
        let b = m.bone(&me, &parent, p);
        b.rotates(x + sin(var("k") + (k * 90.0 - f * 24.0)) * go() * 7.0 - sea() * if i == 0 { 70.0 } else { 6.0 }, "", z * 0.7);
        let (a, e) = (plus(p, [0.0, 0.2, 0.0]), plus(p, [0.0, -1.5, 0.0]));
        link(b, a, e, BACK, i % 2 == 0, 1.2, cold);
        if i == 5 {
            // El gancho del final.
            let line = curve(&[e, plus(e, [-0.1, -1.0, 0.0]), plus(e, [-0.8, -1.75, 0.0]), plus(e, [-1.7, -1.35, 0.0]), plus(e, [-1.9, -0.4, 0.0])], 6);
            limb(b, &line, BACK, |t| [0.72 - t * 0.5, 0.72 - t * 0.46], |a| EDGE.at(0.46 + daylight(a.spot.face) + if a.v < -0.3 { 0.3 } else { 0.0 }));
        }
        let b = m.bone(&format!("{me}c"), &me, between(a, e, 0.5));
        b.scales(shown(below(0.3 + f * 0.1, own(0))));
        hot_link(b, plus(a, [0.0, 0.06, 0.0]), plus(e, [0.0, -0.06, 0.0]), BACK, i % 2 == 0, 1.37);
        parent = me;
    }
    m
}

/// Espiral de fuego azul: dos cintas de llamas que trepan por el brazo sin parar. A
/// ratos giran como locas, se abren y salen disparadas hacia arriba.
pub fn spiral() -> Model {
    let mut m = base("hand-soulfire", 5.4);
    let c = C.turn();
    m.before.push(C.set(0, keys(&c, &[(0.04, 0.0), (0.2, -0.16), (0.34, 0.42), (0.72, 0.36), (0.92, 0.0)]) * C.now()));
    m.before.push(C.set(1, smooth(clamp((&c - 0.04) * 1.1, 0.0, 1.0)) * 1440.0));
    m.before.push(C.set(2, clamp((&c - 0.66) * 3.4, 0.0, 1.0) * C.now()));
    for (k, side) in SIDES {
        let air = format!("lexAire{side}");
        let turn = format!("lexGiro{side}");
        let b = m.bone(&turn, &air, spot(k, 0.0, 14.0, 0.0));
        b.rotates("", (life() * 210.0 + own(1)) * k, "").moves("", own(2) * 1.4, "").scales(1.0 + own(0) + hit() * 0.25 - sea() * 0.12);
        for (n, from) in [0.0f32, 0.5].into_iter().enumerate() {
            let line = helix(k, |t| 3.35 - t * 0.35, [12.0, 19.6], from, 1.15, 16);
            let seed = 5 + n as u32 * 8;
            wound(b, k, &line, |_| [4.2, 0.12], move |a| {
                // Abajo la brasa, y hacia arriba las lenguas, más largas a mitad.
                let up = (a.v * 0.5 + 0.5).clamp(0.0, 1.0);
                let ends = (a.t * 5.0).min((1.0 - a.t) * 3.4).clamp(0.0, 1.0);
                let lick = boil(a.spot.time, |t| cloud(a.d * 0.85 + t * 2.0, up * 2.0 - t * 3.0, seed));
                let edge = (0.2 + lick * 0.86) * ends;
                if up > edge { CLEAR } else { SPIRIT.glow(1.05 - up / edge.max(0.05) * 0.8 + (lick - 0.5) * 0.2) }
            });
        }
        let flat = calm(&mut m, k, side);
        blaze(&mut m, &format!("lexLlama{side}"), &flat, k, &[[1.2, 10.9, 0.6, 3.4, 4.8], [-0.4, 10.9, -0.8, 3.4, 4.4]], SPIRIT, 33, own(0) * 0.8);
        sparks(&mut m, &format!("lexChispa{side}"), &flat, spot(k, 1.0, 14.0, 0.0), 5, 11.0, 0.44, [SPIRIT.glow(0.95), SPIRIT.glow(0.55)], M::N(1.0) + own(0));
        burst(&mut m, &format!("lexEstalla{side}"), &flat, spot(k, 0.0, 18.0, 0.0), 10, 9.0, 0.6, [SPIRIT.glow(1.0), SPIRIT.glow(0.5)], own(2));
    }
    m
}

/// Llama maldita: fuego negro con el borde violeta y humo. A ratos algo abre los
/// ojos dentro, y luego la boca.
pub fn cursed() -> Model {
    let mut m = base("hand-shadow", 5.8);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.1, 0.24, 0.84, 0.95) * C.now()));
    m.before.push(C.set(1, arc(&c, 0.36, 0.46, 0.76, 0.86) * (0.75 + sin(&c * 2600.0) * 0.25) * C.now()));
    // Un parpadeo a medio camino.
    m.before.push(C.set(2, 1.0 - arc(&c, 0.28, 0.3, 0.31, 0.34)));
    for (k, side) in SIDES {
        let air = format!("lexAire{side}");
        licking(of(&mut m, &air), k, 11.6, 8.0, 4.78, CURSE, if k > 0.0 { 41 } else { 52 });
        let flat = calm(&mut m, k, side);
        let list = [[2.1, 11.0, 0.4, 3.8, 8.0], [0.2, 11.0, 2.5, 4.2, 9.4], [0.2, 11.0, -2.5, 4.2, 8.8], [2.0, 11.2, 2.0, 2.9, 6.4], [2.0, 11.2, -2.0, 2.9, 6.0], [0.3, 10.6, 0.0, 4.6, 4.4]];
        blaze(&mut m, &format!("lexLlama{side}"), &flat, k, &list, CURSE, 44, own(0) * 0.42);
        // El humo: bocanadas que suben, giran y se deshacen.
        for i in 0..5 {
            let f = i as f32;
            let at = spot(k, 0.4, 15.0, 0.0);
            let x = rest(life() * 0.34 + f * 0.2 + k * 0.07, 1.0);
            let b = m.bone(&format!("lexHumo{side}{i}"), &flat, at);
            b.moves(sin(&x * 250.0 + f * 80.0) * 1.7, &x * 9.0, cos(&x * 210.0 + f * 65.0) * 1.7).rotates(&x * 200.0, &x * 260.0 + f * 40.0, "");
            b.scales(grown(sin(&x * 180.0) * (0.9 + own(0) * 0.4)));
            b.block(at, [1.25; 3], &brush(|s| CURSE.at(if s.edge() { 0.66 } else { 0.86 })));
        }
        // La cara, por delante y por detrás.
        for (n, z) in [(0, -3.0f32), (1, 3.0)] {
            let at = spot(k, 0.35, 14.4, z);
            let eyes = m.bone(&format!("lexOjos{side}{n}"), &flat, at);
            eyes.motion.scale = [grown(own(0)).into(), grown(own(0) * own(2)).into(), "1".into()];
            eyes.moves("", sin(life() * 90.0) * 0.25, "");
            sheet(eyes, at, [0.0; 3], [2.1, 1.0], 0.3, |[x, y], _| {
                let a = x.abs();
                // Rasgados: suben hacia fuera y acaban en punta.
                let (low, high) = (-0.62 + (a - 0.3) * 0.5, -0.35 + (a - 0.3) * 0.86 - (a - 1.0).max(0.0) * 0.5);
                if !(0.3..1.95).contains(&a) || y < low || y > high { CLEAR } else { lit(if y > (low + high) / 2.0 { 0xFFF4FF } else { 0xE48CFF }) }
            });
            let at = spot(k, 0.35, 12.5, z);
            let b = m.bone(&format!("lexBoca{side}{n}"), &flat, at);
            b.motion.scale = [grown(own(0)).into(), grown(own(1)).into(), "1".into()];
            sheet(b, at, [0.0; 3], [1.9, 1.0], 0.3, |[x, y], _| {
                let a = x.abs();
                let half = 0.85 * (1.0 - (a / 1.9).powi(2));
                let tooth = ((x * 1.4).rem_euclid(1.0) - 0.5).abs() * 0.95;
                if y.abs() > half { CLEAR } else if half - y.abs() < tooth { lit(0xF6E2FF) } else { lit(0xA32BFF) }
            });
        }
        sparks(&mut m, &format!("lexChispa{side}"), &flat, spot(k, 0.8, 13.0, 0.0), 4, 10.0, 0.5, [CURSE.glow(0.12), CURSE.glow(0.3)], M::N(1.0));
    }
    m
}

/// Rocas de magma: pedazos de volcán que flotan alrededor del puño derecho y gotean
/// lava. A ratos se juntan de golpe, formando un puño de piedra, y estallan.
pub fn magma() -> Model {
    let mut m = base("hand-magma", 5.6);
    let c = C.turn();
    // Lo lejos que están: 1 en su sitio, 0 pegadas al puño.
    m.before.push(C.set(0, 1.0 + (keys(&c, &[(0.05, 0.0), (0.16, 0.25), (0.23, -1.0), (0.5, -1.0), (0.56, 0.9), (0.72, 0.2), (0.9, 0.0)])) * C.now()));
    m.before.push(C.set(1, clamp((&c - 0.5) * 3.0, 0.0, 1.0) * C.now()));
    m.before.push(C.set(2, arc(&c, 0.2, 0.26, 0.48, 0.56) * C.now()));
    let rock = |seed: u32| {
        brush(move |s| {
            let [u, v] = skin(s);
            let crack = (cloud(u * 0.9 + seed as f32, v * 0.9, seed) - cloud(u * 0.9 + 5.0, v * 0.9 + 3.0, seed ^ 3)).abs();
            let beat = (s.time * TAU + u + v).sin() * 0.14;
            if crack < 0.075 { FIRE.glow(0.84 + beat) } else if crack < 0.14 { FIRE.at(0.3 + beat) } else { BASALT.at(0.46 + daylight(s.face) + (chance(s.x, s.y, seed) - 0.5) * 0.2 + if s.y == 0 { 0.16 } else { 0.0 }) }
        })
    };
    let (k, side) = SIDES[1];
    let flat = calm(&mut m, k, side);
    let corro = format!("lexCorro{side}");
    m.bone(&corro, &flat, spot(k, 0.0, 13.6, 0.0)).rotates("", life() * (26.0 * k) + own(2) * sin(life() * 2400.0) * 2.0, "").scales(1.0 + hit() * 0.14);
    // Dirección, distancia de más y tamaño de cada piedra.
    for (i, (dir, far, size)) in [
        ([1.0, 0.1, 0.15], 2.3, [2.0, 3.0, 2.7]),
        ([-0.95, 0.2, -0.3], 2.2, [1.8, 2.7, 2.6]),
        ([0.15, -0.05, 1.0], 2.4, [2.9, 2.5, 1.9]),
        ([-0.1, 0.15, -1.0], 2.3, [2.7, 2.8, 1.9]),
        ([0.1, -1.0, 0.05], 1.6, [3.0, 1.6, 2.8]),
        ([0.8, 0.95, 0.6], 2.6, [1.7, 1.6, 1.7]),
        ([-0.6, 1.0, 0.7], 2.8, [1.5, 1.5, 1.5]),
        ([0.5, 1.0, -0.8], 2.7, [1.6, 1.4, 1.5]),
    ]
    .into_iter()
    .enumerate()
    {
        let f = i as f32;
        let dir = unit([dir[0] * k, dir[1], dir[2]]);
        // Pegada, toca justo la piel.
        let at = plus(spot(k, 0.0, 13.6, 0.0), times(dir, if i < 5 { 2.55 } else { 3.6 }));
        let b = m.bone(&format!("lexRoca{side}{i}"), &corro, at);
        let out = own(0) * far;
        b.moves(&out * dir[0], &out * dir[1] + sin(life() * 74.0 + f * 77.0) * 0.45 * own(0), &out * dir[2]);
        b.rotates((sin(life() * 41.0 + f * 60.0) * 16.0 + f * 9.0) * own(0), (life() * 22.0 + f * 70.0) * 0.0 + sin(life() * 33.0 + f * 40.0) * 22.0 * own(0), "");
        b.block(at, size, &rock(3 + i as u32));
        // Una segunda pieza torcida: ninguna es un cubo.
        b.block(plus(at, [0.2 * k, 0.15, -0.1]), [size[0] * 0.8, size[1] * 0.82, size[2] * 0.86], &rock(13 + i as u32)).spun(at, [14.0 + f * 7.0, 28.0 - f * 9.0, 18.0]);
        if i < 4 {
            // La lava que gotea.
            let x = rest(life() * (0.42 + f * 0.05) + f * 0.31, 1.0);
            let at = plus(at, [0.0, -size[1] * 0.4, 0.0]);
            let b = m.bone(&format!("lexGota{side}{i}"), &format!("lexRoca{side}{i}"), at);
            b.moves("", &x * &x * -8.0, "").scales(grown(min(&x * 6.0, 1.0) * (1.0 - &x)));
            b.block(at, [0.62, 1.0, 0.62], &plain(FIRE.glow(0.86)));
        }
    }
    // El corazón: la mano al rojo, con llamas entre las piedras.
    licking(of(&mut m, &format!("lexAire{side}")), k, 11.6, 6.4, 4.7, FIRE, 61);
    blaze(&mut m, &format!("lexLlama{side}"), &flat, k, &[[1.4, 12.2, 1.4, 3.0, 5.4], [-0.6, 12.2, -1.4, 3.0, 5.0]], FIRE, 63, own(2) * 0.7);
    sparks(&mut m, &format!("lexChispa{side}"), &flat, spot(k, 0.6, 14.0, 0.0), 4, 9.0, 0.5, [EMBER.glow(0.95), EMBER.glow(0.55)], M::N(1.0) + own(2));
    burst(&mut m, &format!("lexEstalla{side}"), &flat, spot(k, 0.0, 13.6, 0.0), 12, 9.5, 0.75, [EMBER.glow(1.0), BASALT.at(0.4)], own(1));
    wave_ring(&mut m, &format!("lexOnda{side}"), &flat, spot(k, 0.0, 13.0, 0.0), [[7.0, 0.0, 0.0], [0.0, 0.0, 7.0]], 0.55, EMBER, own(1));
    m
}
