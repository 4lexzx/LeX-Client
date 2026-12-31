//! Hierros: cinturón, cadenas y hombreras. Se eligen con lo del torso y van con su reloj,
//! para poder llevar a la vez algo a la espalda.

use super::*;
use crate::torso::armored;

const C: Clock = TORSO;

fn base(id: &str, lasts: f32) -> Model {
    let mut m = Model::new();
    m.before = C.each_frame(id, lasts);
    m.bone("lexCuerpo", "body", [0.0, 24.0, 0.0]);
    m
}
fn own(i: usize) -> M {
    C.own(i)
}

const IRON: Ramp = Ramp([0x101217, 0x1E222B, 0x323846, 0x4E576A, 0x7A869D, 0xBCC7DA]);
const BLOOD: Ramp = Ramp([0x3A0608, 0x5E0B10, 0x8C1218, 0xBC2024, 0xE4463C, 0xFF9A84]);
const RUST: Ramp = Ramp([0x15100E, 0x272020, 0x3B3433, 0x565050, 0x7E7A7C, 0xB4B2B8]);

/// Cinturón de calaveras: tres por delante y tres por detrás, con huesos que
/// cuelgan. A ratos se encienden y se ríen por turnos, y al final a la vez.
pub fn belt() -> Model {
    let mut m = base("body-skullbelt", 5.2);
    let c = C.turn();
    let laugh = |a: f32, b: f32| arc(&c, a, a + 0.03, b - 0.03, b);
    let all = laugh(0.56, 0.9);
    m.before.push(C.set(0, (laugh(0.05, 0.22) + &all) * C.now()));
    m.before.push(C.set(1, (laugh(0.2, 0.37) + &all) * C.now()));
    m.before.push(C.set(2, (laugh(0.35, 0.52) + &all) * C.now()));
    m.before.push(C.set(3, max(sin(&c * 7200.0), 0.0)));
    let b = m.bone("lexCinto", "lexCuerpo", [0.0, 13.0, 0.0]);
    b.rotates("", step(0.0) * go() * 1.5 + trail(2) * 0.2, step(90.0) * go() * 1.3).moves("", thump(0) * -0.35 + kick(1) * 0.3, "");
    let hide = brush(|s| {
        let edge = s.face.side() && (s.y == 0 || s.y == s.h - 1);
        let stitch = s.face.side() && (s.y == 1 || s.y == s.h - 2) && s.x % 3 == 0;
        LEATHER.at(if s.face == Face::Up { 0.08 } else if edge { 0.42 } else if stitch { 0.7 } else { 0.22 + (chance(s.x, s.y, 7) - 0.5) * 0.12 })
    });
    b.cube([-4.46, 12.1, -3.1], [8.92, 1.9, 6.2], &hide);
    let stud = plate_metal(IRON, 0.66, 3);
    for x in [-4.0, -1.95, 1.95, 4.0] {
        for z in [-3.1, 3.1] {
            thorn(b, [x, 13.05, z], [x, 13.05, z * 1.32], 0.8, 2, &stud);
        }
    }
    // Las calaveras: la de en medio, más grande.
    for (i, (name, x, front, k)) in [("lexMedio", 0.0, true, 0.86), ("lexIzq", 3.0, true, 0.52), ("lexDer", -3.0, true, 0.52), ("lexAtras", 0.0, false, 0.62), ("lexAtrasIzq", 3.0, false, 0.46), ("lexAtrasDer", -3.0, false, 0.46)].into_iter().enumerate() {
        let z = if front { -3.55 - k * 0.35 } else { 3.5 + k * 0.3 };
        let at = [x, 13.1, z];
        let holder = format!("{name}Sitio");
        let b = m.bone(&holder, "lexCinto", at);
        if !front {
            b.scales(caped(0.001, 1.0));
        }
        skull(&mut m, name, &holder, at, k, 0.5, BONE, [0xE0421A, 0xFFE08A]);
        let mine = own([2, 0, 1, 2, 0, 1][i]);
        let b = of(&mut m, name);
        if !front {
            b.turn([0.0, 180.0, 0.0]);
        }
        b.rotates(&mine * own(3) * -9.0 + thump(1) * 6.0, "", sin(life() * 61.0 + i as f32 * 70.0) * 1.4 + step(i as f32 * 60.0) * go() * 4.0 + &mine * sin(life() * 260.0) * 4.0);
        of(&mut m, &format!("{name}Boca")).rotates(&mine * own(3) * -24.0 + sin(life() * 77.0 + i as f32 * 50.0) * 1.2 - 1.2 - thump(0) * 11.0, "", "");
        of(&mut m, &format!("{name}Ojos")).scales(grown(0.72 + sin(life() * 110.0 + i as f32 * 80.0) * 0.08 + &mine * 0.62));
        if front {
            sparks(&mut m, &format!("{name}Chispa"), &holder, [x, 13.4, z - 0.6], 2, 3.0, 0.36, [EMBER.glow(0.8), EMBER.glow(0.5)], mine);
        }
    }
    // Lo que cuelga por delante: dos eslabones y un hueso, a cada lado.
    for (k, side) in SIDES {
        for (n, x) in [(0, 4.15), (1, 1.75)] {
            let mut parent = "lexCinto".to_string();
            for i in 0..3 {
                let f = i as f32;
                let p = [k * x, 12.25 - f * 1.05, -3.35];
                let me = format!("lexCuelga{side}{n}{i}");
                let b = m.bone(&me, &parent, p);
                // El muslo lo empuja hacia delante a cada paso.
                b.rotates(abs(step(k * 90.0 + f * -25.0)) * go() * (-15.0 + f * 3.0) + sin(life() * 74.0 + f * -40.0 + k * 50.0) * 1.8 - kick(1) * 10.0 + low() * if i == 0 { -24.0 } else { 0.0 }, "", sin(life() * 59.0 + k * 40.0 + n as f32 * 90.0 - f * 30.0) * 3.0 + trail(2) * 0.7 + step(f * -30.0) * go() * 5.0);
                if i < 2 {
                    link(b, p, plus(p, [0.0, -1.25, 0.0]), i == 0, 0.75, |t| IRON.at(t));
                } else {
                    let bone = solid(BONE, 0.62, 4);
                    let l = if n == 0 { 3.0 } else { 2.2 };
                    b.cube([p[0] - 0.25, p[1] - l, p[2] - 0.25], [0.5, l, 0.5], &bone);
                    for e in [-0.1, -l + 0.1] {
                        b.block([p[0] - 0.3, p[1] + e, p[2]], [0.55, 0.6, 0.6], &bone).block([p[0] + 0.3, p[1] + e, p[2]], [0.55, 0.6, 0.6], &bone);
                    }
                }
                parent = me;
            }
        }
    }
    m
}

/// Cadenas cruzadas con un candado, y grilletes en las muñecas. A ratos se
/// tensan, se ponen al rojo desde el candado y las puntas se alzan.
pub fn chains() -> Model {
    let mut m = base("body-chains", 5.4);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.05, 0.16, 0.84, 0.96) * C.now()));
    // Por dónde va el rojo, del candado (0) a las puntas (1).
    m.before.push(C.set(1, keys(&c, &[(0.12, 0.0), (0.4, 1.25), (0.72, 1.25), (0.94, 0.0)]) * C.now()));
    m.before.push(C.set(2, arc(&c, 0.26, 0.42, 0.7, 0.86) * C.now()));
    let cold = |t: f32| RUST.at(t);
    let hot = |t: f32| EMBER.glow(t + 0.12);
    let b = m.bone("lexPecho", "lexCuerpo", [0.0, 18.4, 0.0]);
    b.scales(1.0 - own(0) * 0.025 + own(0) * buzz(1500.0, 0.0) * 0.008).moves("", own(0) * buzz(2300.0, 40.0) * 0.06 - thump(0) * 0.3, "");
    m.bone("lexDetras", "lexPecho", [0.0, 18.4, 3.0]).scales(caped(0.001, 1.0));
    // Las dos bandas, por delante y por detrás, y por encima de los hombros.
    for (k, side) in SIDES {
        for (z, holder) in [(-3.2, "lexPecho"), (3.2, "lexDetras")] {
            let z = if k > 0.0 { z } else { z * 1.08 };
            let (a, e) = ([k * 4.1, 23.6, z], [k * -4.3, 13.2, z]);
            let n = 10;
            for i in 0..n {
                let (t, u) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
                let d = times(unit(minus(e, a)), 0.2);
                let (p, q) = (minus(between(a, e, t), d), plus(between(a, e, u), d));
                link(of(&mut m, holder), p, q, i % 2 == 0, 1.25, cold);
                // El mismo eslabón, encendido cuando el calor llega hasta él.
                let far = ((t + u) / 2.0 - 0.5).abs() * 1.7;
                let b = m.bone(&format!("lexCalor{side}{}{i}", if z < 0.0 { "a" } else { "b" }), holder, between(p, q, 0.5));
                b.scales(shown(below(far + 0.02, own(1))));
                let more = times(d, 0.4);
                link(b, minus(p, more), plus(q, more), i % 2 == 0, 1.42, hot);
            }
        }
        for i in 0..5 {
            let z = -2.9 + i as f32 * 1.3;
            link(of(&mut m, "lexPecho"), [k * 4.1, 24.5, z - 0.15], [k * 4.1, 24.5, z + 1.4], i % 2 == 1, 1.2, cold);
        }
    }
    // El candado.
    let at = [0.0, 18.0, -4.1];
    let b = m.bone("lexCandado", "lexPecho", [0.0, 20.4, -3.8]);
    b.rotates(thump(1) * -9.0 - kick(1) * 7.0 + min(abs(step(0.0)) * go() * -6.0, 0.0), "", sin(life() * 57.0) * 1.8 + trail(2) * 0.8 + own(0) * buzz(1900.0, 0.0) * 2.4);
    let iron = plate_metal(IRON, 0.5, 3);
    b.block(at, [3.5, 2.9, 1.3], &iron).block(at, [2.9, 3.5, 1.2], &iron).block(plus(at, [0.0, 0.0, -0.65]), [2.3, 2.0, 0.3], &solid(IRON, 0.22, 6));
    hoop(b, [0.0, 19.6, -4.1], [1.15, 0.0, 0.0], [0.0, 1.5, 0.0], 6, [0.0, 0.5], [0.55, 0.55], |a| IRON.at(0.66 + daylight(a.spot.face)));
    let hole = |[x, y]: [f32; 2]| (x * x + (y - 0.3) * (y - 0.3)).sqrt() < 0.52 || (x.abs() < 0.26 + (0.2 - y) * 0.12 && (-0.85..0.3).contains(&y));
    cutout(b, plus(at, [0.0, 0.0, -0.86]), [0.0; 3], [[-0.8, -1.0], [0.8, 1.0]], 0.0, 0.2, GRAIN, move |p, _| if hole(p) { EMBER.glow(0.42) } else { CLEAR });
    let b = m.bone("lexOjo", "lexCandado", plus(at, [0.0, 0.0, -0.9]));
    b.scales(grown(own(0) * (1.12 + buzz(410.0, 0.0) * 0.12)));
    cutout(b, plus(at, [0.0, 0.0, -0.9]), [0.0; 3], [[-0.8, -1.0], [0.8, 1.0]], 0.0, 0.34, GRAIN, move |p, _| if hole(p) { EMBER.glow(0.98) } else { CLEAR });
    sparks(&mut m, "lexChispa", "lexCuerpo", [0.0, 18.5, -5.0], 5, 4.4, 0.42, [EMBER.glow(0.85), EMBER.glow(0.5)], own(0));
    for (k, side) in SIDES {
        // Las puntas sueltas de la cintura, que se alzan como serpientes.
        let mut parent = "lexCuerpo".to_string();
        for i in 0..6 {
            let f = i as f32;
            let p = [k * 3.7, 13.0 - f * 1.3, -3.4];
            let me = format!("lexPunta{side}{i}");
            let b = m.bone(&me, &parent, p);
            let snake = if i == 0 { own(2) * -78.0 } else { own(2) * (-9.0 + sin(life() * 330.0 - f * 62.0 + k * 40.0) * 15.0) };
            b.rotates(abs(step(k * 90.0 + f * -22.0)) * go() * if i == 0 { -26.0 } else { 3.0 } + sin(life() * 71.0 - f * 38.0 + k * 40.0) * 1.7 - kick(1) * 7.0 + low() * if i == 0 { -22.0 } else { 1.0 } + snake, "", sin(life() * 56.0 - f * 33.0 + k * 70.0) * 2.2 + trail(1 + i % 3) * 0.5 + own(2) * sin(life() * 250.0 - f * 50.0) * (7.0 * k));
            let (a, e) = (plus(p, [0.0, 0.18, 0.0]), plus(p, [0.0, -1.48, 0.0]));
            link(b, a, e, i % 2 == 0, 1.1, cold);
            if i == 5 {
                // Rota: acaba en un gancho.
                thorn(b, plus(p, [0.0, -1.3, 0.0]), plus(p, [k * 0.7, -2.9, 0.0]), 0.75, 3, &iron);
            }
            let b = m.bone(&format!("{me}c"), &me, plus(p, [0.0, -0.65, 0.0]));
            b.scales(shown(below(0.62 + f * 0.09, own(1))));
            link(b, plus(a, [0.0, 0.06, 0.0]), plus(e, [0.0, -0.06, 0.0]), i % 2 == 0, 1.27, hot);
            parent = me;
        }
        // Los grilletes, en las muñecas.
        let arm = if k > 0.0 { "leftArm" } else { "rightArm" };
        let x = k * 6.0;
        let b = m.bone(&format!("lexGrillete{side}"), arm, [x, 13.6, 0.0]);
        b.block([x, 13.7, 0.0], [4.9, 1.8, 4.9], &iron).block([x, 14.5, 0.0], [5.2, 0.5, 5.2], &solid(IRON, 0.7, 2)).block([x, 12.9, 0.0], [5.2, 0.5, 5.2], &solid(IRON, 0.6, 2));
        for z in [-1.2, 1.2] {
            b.block([k * 8.55, 13.7, z], [0.4, 0.7, 0.7], &solid(IRON, 0.85, 2));
        }
        let mut parent = format!("lexGrillete{side}");
        for i in 0..3 {
            let f = i as f32;
            let p = [k * 8.8, 13.2 - f * 1.15, 0.0];
            let me = format!("lexEslabon{side}{i}");
            let b = m.bone(&me, &parent, p);
            b.rotates(sin(life() * 77.0 - f * 40.0 + k * 90.0) * 4.0 + step(k * 90.0 - f * 40.0) * go() * 13.0, "", sin(life() * 63.0 - f * 40.0) * 4.0 + clamp(var("f"), 0.0, 12.0) * air() * (-3.0 * k));
            link(b, plus(p, [0.0, 0.15, 0.0]), plus(p, [0.0, -1.3, 0.0]), i % 2 == 0, 1.0, cold);
            parent = me;
        }
    }
    m
}

/// Hombreras de placas finas con pinchos, ceñidas al hombro. A ratos los esconden y los sacan de golpe,
/// más largos y con la punta encendida.
pub fn pauldrons() -> Model {
    let mut m = base("body-spikes", 5.0);
    let c = C.turn();
    // Lo que sobresalen los pinchos: se esconden, salen de golpe y se asientan.
    m.before.push(C.set(0, 1.0 + (keys(&c, &[(0.05, 0.0), (0.2, -0.9), (0.3, -0.94), (0.335, 0.5), (0.4, 0.36), (0.74, 0.36), (0.9, 0.0)])) * C.now()));
    m.before.push(C.set(1, arc(&c, 0.12, 0.3, 0.72, 0.9) * C.now()));
    m.before.push(C.set(2, clamp((&c - 0.32) * 3.2, 0.0, 1.0) * C.now()));
    m.before.push(C.set(3, arc(&c, 0.31, 0.335, 0.35, 0.52) * C.now()));
    let plate = |base: f32, seed: u32| {
        brush(move |s| {
            let [u, v] = skin(s);
            let rim = s.face.side() && s.y == s.h - 1;
            let shine = ((u * 0.9 + v * 0.7 + seed as f32).sin() * 0.5 + 0.5).powi(3) * 0.2;
            let dent = if chance((u * 2.0) as i32, (v * 2.0) as i32, seed) > 0.9 { -0.12 } else { 0.0 };
            if rim { OLDGOLD.at(0.62 + shine) } else { IRON.at(base + daylight(s.face) + shine + dent + if s.y == 0 { 0.2 } else { 0.0 }) }
        })
    };
    let horn = Keratin { body: PALE, tip: BLOOD, turn: 0.66, rings: 1.1, deep: 0.7, seed: 8 };
    for (k, side) in SIDES {
        let arm = if k > 0.0 { "leftArm" } else { "rightArm" };
        let x = |from: f32, wide: f32| if k > 0.0 { from } else { -from - wide };
        let me = format!("lexHombro{side}");
        let b = m.bone(&me, arm, [k * 5.0, 24.0, 0.0]);
        let shake = own(3) * buzz(2700.0, k * 50.0) * 3.0;
        b.rotates("", "", (sin(life() * 62.0 + k * 30.0) * 0.8 + thump(0) * -5.0 + kick(0) * 5.0 + hit() * 6.0 + own(1) * 5.0) * -k + shake).moves("", thump(0) * -0.3 + kick(1) * 0.35 + armored() * 0.95, "");
        // Con peto suben y se ensanchan para ir por encima; con brazos finos, se estrechan.
        b.motion.scale = [((1.0 + armored() * 0.2) * (1.0 - raw("variable.lex_slim ?? 0") * 0.16)).to_string(), "1".into(), (1.0 + armored() * 0.3).to_string()];
        // Dos placas montadas y otras dos que bajan por fuera del brazo.
        b.cube([x(4.6, 3.6), 24.9, -2.05], [3.6, 0.5, 4.1], &plate(0.5, 3)).cube([x(4.1, 4.5), 23.1, -2.6], [4.5, 1.9, 5.2], &plate(0.44, 5));
        let low = m.bone(&format!("lexPlaca{side}"), &me, [k * 8.4, 23.2, 0.0]);
        low.rotates("", "", (own(1) * 9.0 + sin(life() * 62.0 + k * 30.0 - 40.0) * 0.8 - thump(1) * 5.0) * -k);
        low.cube([x(7.9, 0.95), 21.2, -2.45], [0.95, 2.1, 4.9], &plate(0.4, 7)).cube([x(8.0, 0.9), 19.6, -2.1], [0.9, 1.8, 4.2], &plate(0.36, 9));
        // La ranura con la brasa, entre placa y placa.
        let b = of(&mut m, &me);
        b.cube([x(4.5, 3.8), 24.72, -2.25], [3.8, 0.36, 4.5], &plain(EMBER.glow(0.35)));
        for z in [-1.8, 0.0, 1.8] {
            b.block([k * 8.62, 24.1, z], [0.25, 0.5, 0.5], &solid(OLDGOLD, 0.7, 3));
        }
        let b = m.bone(&format!("lexBrasa{side}"), &me, [k * 6.4, 24.9, 0.0]);
        b.scales(grown(own(1)));
        b.block([k * 6.4, 24.9, 0.0], [4.0, 0.42, 4.7], &plain(EMBER.glow(0.8)));
        // Los pinchos.
        for (i, (from, to, wide)) in [
            ([6.3, 25.2, 0.0], [7.9, 28.9, 0.0], 1.35),
            ([5.9, 25.1, -1.4], [6.8, 27.4, -2.5], 0.95),
            ([5.9, 25.1, 1.4], [6.8, 27.4, 2.5], 0.95),
            ([8.3, 23.9, -1.4], [10.9, 25.5, -2.1], 0.95),
            ([8.3, 23.9, 1.4], [10.9, 25.5, 2.1], 0.95),
        ]
        .into_iter()
        .enumerate()
        {
            let (a, e) = (flip(from, k), flip(to, k));
            let b = m.bone(&format!("lexPincho{side}{i}"), &me, a);
            b.scales(max(own(0) + sin(life() * 80.0 + i as f32 * 60.0) * 0.012, 0.05));
            let bend = plus(between(a, e, 0.5), [k * -0.25, 0.2, 0.0]);
            let line = curve(&[a, bend, e], 5);
            limb(b, &line, BACK, |t| [wide * (1.0 - t * 0.86); 2], move |a| horn.at(a));
            let tip = m.bone(&format!("lexPunta{side}{i}"), &format!("lexPincho{side}{i}"), line[3]);
            tip.scales(grown(own(1) * own(0) * 0.92));
            limb(tip, &line[3..], BACK, |t| [wide * (0.52 - t * 0.34); 2], |a| EMBER.glow(0.55 + a.t * 0.4));
        }
        let b = m.bone(&format!("lexRemache{side}"), &format!("lexPlaca{side}"), [k * 8.8, 21.9, 0.0]);
        b.scales(max(own(0), 0.05));
        thorn(b, [k * 8.6, 22.0, 0.0], [k * 10.4, 21.8, 0.0], 0.9, 4, &solid(PALE, 0.62, 4));
        burst(&mut m, &format!("lexChispa{side}"), &me, [k * 7.2, 26.2, 0.0], 8, 6.0, 0.45, [EMBER.glow(0.9), EMBER.glow(0.5)], own(2));
    }
    m
}
