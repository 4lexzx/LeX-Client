//! Lo raro: sangre, veneno, un simbionte, una araña, código y sonido.

use super::*;

const GORE: Ramp = Ramp([0x2A0206, 0x54060D, 0x860D16, 0xBC1822, 0xE8383A, 0xFF9A90]);
const ACID: Ramp = Ramp([0x0E3A0C, 0x1C6A12, 0x38A81A, 0x70E02A, 0xBCFF5A, 0xF6FFD0]);
const GOO: Ramp = Ramp([0x020204, 0x07070C, 0x0F0F17, 0x1B1B28, 0x32324A, 0x7C7CA8]);
const MATRIX: Ramp = Ramp([0x02240C, 0x06501C, 0x0C8A30, 0x1FD050, 0x86FF9E, 0xF0FFF2]);

/// Algo espeso que baja por el brazo: arriba, manchas; abajo, chorretones que
/// llegan al puño. `flows` lo hace correr.
fn drips(k: f32, low: f32, high: f32, wide: f32, r: Ramp, seed: u32, glows: bool) -> Paint {
    brush(move |s| {
        let (u, y) = (round(s, k, wide), s.at[1]);
        // Cada chorretón baja hasta su altura, con la punta gorda.
        let n = (u * 1.05).floor();
        let (x, own) = ((u * 1.05).fract() - 0.5, chance(n as i32, 1, seed));
        let end = low + own * (high - low) * 0.72 + (s.time * TAU + own * 9.0).sin() * 0.22;
        let neck = 0.24 + own * 0.16;
        let drop = ((x * 0.95).hypot((y - end - 0.42) * 0.9)) < 0.42;
        let top = high - cloud(u * 0.8, 4.0, seed ^ 3) * 2.4;
        let run = x.abs() < neck && y > end + 0.3;
        let pool = y > top - 1.5 - cloud(u * 1.2, 2.0, seed ^ 8) * 1.8;
        if y > top || !(drop || run || pool) { return CLEAR; }
        // El brillo corre hacia abajo.
        let shine = ((y * 0.9 + own * 5.0) / 2.0 + s.time).rem_euclid(1.0) < 0.16 && x < 0.04 && x > -0.24;
        let tone = 0.52 + if x < -neck * 0.4 { 0.16 } else if x > neck * 0.5 { -0.16 } else { 0.0 } + (cloud(u * 1.4, y * 0.8, seed) - 0.5) * 0.24;
        if shine { if glows { r.glow(0.98) } else { r.at(0.98) } } else if glows { r.glow(tone) } else { r.at(tone) }
    })
}
/// Una gota que cae cada cierto tiempo y salpica un poco.
#[allow(clippy::too_many_arguments)]
fn dripping(m: &mut Model, name: &str, parent: &str, at: V3, from: f32, speed: f32, color: Rgba, tall: f32) {
    let x = rest(life() * speed + from, 1.0);
    let b = m.bone(name, parent, at);
    // Se forma, se estira y cae.
    let fall = clamp((&x - 0.35) * 1.6, 0.0, 1.0);
    b.moves("", &fall * &fall * -tall, "");
    let size = min(&x * 3.2, 1.0) * shown(below(&x, 0.96));
    b.motion.scale = [grown(size.clone()).into(), grown(size.clone() * (1.0 + (1.0 - abs(&x * 5.0 - 1.6)) * 0.0 + &fall * 0.6)).into(), grown(size).into()];
    b.block(at, [0.52, 0.74, 0.52], &plain(color));
}

/// Sangre: te corre por los brazos y gotea. A ratos la de la derecha se endurece en
/// una cuchilla, y al soltarse salpica.
pub fn blood() -> Model {
    let mut m = base("hand-blood", 5.6);
    let c = C.turn();
    // 0: cuánto ha salido la cuchilla; 1: la salpicadura; 2: los pinchos.
    m.before.push(C.set(0, keys(&c, &[(0.08, 0.0), (0.3, 1.0), (0.8, 1.0), (0.88, 0.0)]) * C.now()));
    m.before.push(C.set(1, clamp((&c - 0.82) * 5.0, 0.0, 1.0) * C.now()));
    m.before.push(C.set(2, arc(&c, 0.26, 0.38, 0.78, 0.88) * C.now()));
    for (k, side) in SIDES {
        let hand = format!("lexMano{side}");
        let seed = if k > 0.0 { 4 } else { 15 };
        cuff(of(&mut m, &hand), k, 16.6, 9.8, 4.72, &drips(k, 11.7, if k > 0.0 { 19.6 } else { 21.4 }, 4.72, GORE, seed, false));
        // El puño, empapado: por debajo y por los nudillos.
        of(&mut m, &hand).block(spot(k, 0.0, 12.0, 0.0), [4.66, 0.5, 4.66], &brush(move |s| {
            let [u, v] = [s.at[0] * 1.3, s.at[2] * 1.3];
            if s.face == Face::Up { CLEAR } else if cloud(u, v + s.at[1], seed) > 0.62 { CLEAR } else { GORE.at(0.5 + daylight(s.face) + (cloud(u * 2.0, v * 2.0, 6) - 0.5) * 0.4) }
        }));
        let flat = calm(&mut m, k, side);
        for (i, (x, z, speed)) in [(1.6, 1.0, 0.62), (-0.6, -1.4, 0.48), (0.8, -0.2, 0.75), (-1.4, 1.5, 0.41)].into_iter().enumerate() {
            dripping(&mut m, &format!("lexGota{side}{i}"), &flat, spot(k, x, 11.6, z), i as f32 * 0.29 + k * 0.1, speed, GORE.at(0.6), 9.4);
        }
        burst(&mut m, &format!("lexSalpica{side}"), &flat, spot(k, 0.6, 11.4, 0.0), 12, 8.0, 0.55, [GORE.at(0.66), GORE.at(0.4)], own(1));
    }
    // La cuchilla: sale del puño derecho, crece tramo a tramo y se dobla atrás.
    let (k, side) = SIDES[1];
    let hand = format!("lexMano{side}");
    let line = curve(&[spot(k, 1.9, 15.6, 0.4), spot(k, 2.7, 12.0, 0.2), spot(k, 3.0, 7.6, -0.9), spot(k, 2.6, 3.4, -3.4)], 9);
    for j in 0..3 {
        let f = j as f32 / 3.0;
        let part = &line[j * 3..=j * 3 + 3];
        let b = m.bone(&format!("lexFilo{j}"), &hand, part[0]);
        b.scales(grown(clamp((own(0) - f) * 3.0, 0.0, 1.0)));
        limb(b, part, [k, 0.0, 0.0], move |t| { let t = f + t / 3.0; [2.3 * (1.0 - t.powf(1.7) * 0.92) * (0.6 + (t * 3.0).min(0.4)), 0.55 * (1.0 - t * 0.6)] }, |a| {
            // El filo por delante, casi blanco; ondas por dentro.
            let wave = (a.d * 1.6 + a.v * 1.8 + a.spot.time * TAU).sin();
            GORE.at(if a.v < -0.7 { 0.97 } else if a.v < -0.42 { 0.8 } else { 0.5 + wave * 0.17 })
        });
    }
    for (i, (y, z)) in [(17.6, 1.4), (19.2, -0.8), (20.9, 0.9)].into_iter().enumerate() {
        let p = spot(k, 2.3, y, z);
        let b = m.bone(&format!("lexPincho{i}"), &hand, p);
        b.scales(grown(own(2)));
        thorn(b, p, plus(p, [k * 2.1, 1.3 - i as f32 * 0.3, z * 0.6]), 0.95, 3, &solid(GORE, 0.62, 4));
    }
    m
}

/// Veneno: baba verde que hierve, burbujas que suben y revientan. A ratos se le
/// hinchan todas a la vez y explotan.
pub fn toxic() -> Model {
    let mut m = base("hand-toxic", 5.4);
    let c = C.turn();
    m.before.push(C.set(0, keys(&c, &[(0.05, 0.0), (0.42, 1.0), (0.46, -0.98), (0.62, -0.9), (0.9, 0.0)]) * C.now()));
    m.before.push(C.set(1, clamp((&c - 0.43) * 3.0, 0.0, 1.0) * C.now()));
    let skin_ = |r: Ramp| {
        brush(move |s| {
            // Una pompa: el borde, un brillo arriba y transparente por dentro.
            let [u, v] = s.uv();
            let far = (u - 0.5).hypot(v - 0.5);
            if s.edge() { r.glow(0.74) } else if u < 0.5 && v < 0.46 && far < 0.42 && u + v > 0.36 { r.glow(0.98) } else { CLEAR }
        })
    };
    for (k, side) in SIDES {
        let hand = format!("lexMano{side}");
        let seed = if k > 0.0 { 9 } else { 26 };
        cuff(of(&mut m, &hand), k, 16.2, 9.0, 4.72, &drips(k, 11.7, 19.0, 4.72, ACID, seed, true));
        // Bultos que laten sobre la piel.
        for (i, (x, y, z, size)) in [(2.4, 17.0, 0.8, 1.35), (2.4, 14.2, -1.1, 1.1), (0.5, 15.6, 2.4, 1.2), (0.7, 18.0, -2.4, 1.25), (2.4, 12.6, 1.4, 0.9)].into_iter().enumerate() {
            let (f, at) = (i as f32, spot(k, x, y, z));
            let b = m.bone(&format!("lexBulto{side}{i}"), &hand, at);
            b.scales(grown(0.86 + sin(life() * (97.0 + f * 21.0) + f * 80.0) * 0.17 + own(0) * 0.86 + hit() * 0.3));
            ball(b, at, size * 0.5, |[x, y, _], _| ACID.glow(if x < -0.2 && y > 0.3 { 0.99 } else { 0.62 + y * 0.18 }));
        }
        let flat = calm(&mut m, k, side);
        // Las pompas: suben, se bambolean y revientan arriba.
        for i in 0..5 {
            let f = i as f32;
            let at = spot(k, -0.8 + (i % 3) as f32 * 1.4, 13.0, (i as f32 * 1.7) % 3.4 - 1.7);
            let x = rest(life() * (0.3 + f * 0.035) + f * 0.23 + k * 0.08, 1.0);
            let b = m.bone(&format!("lexPompa{side}{i}"), &flat, at);
            b.moves(sin(&x * 420.0 + f * 70.0) * 0.8, &x * 10.5, cos(&x * 380.0 + f * 50.0) * 0.8);
            b.scales(grown(min(&x * 2.6, 1.0) * shown(below(&x, 0.94)) * (0.72 + (i % 3) as f32 * 0.2) + arc(&x, 0.86, 0.93, 0.94, 0.97) * 0.4));
            b.block(at, [1.5; 3], &skin_(ACID));
        }
        for (i, (x, z, speed)) in [(1.4, -1.0, 0.44), (-0.8, 1.2, 0.56), (0.4, 0.4, 0.36)].into_iter().enumerate() {
            dripping(&mut m, &format!("lexGota{side}{i}"), &flat, spot(k, x, 11.6, z), i as f32 * 0.37 + k * 0.13, speed, ACID.glow(0.72), 9.4);
        }
        burst(&mut m, &format!("lexSalpica{side}"), &flat, spot(k, 0.6, 15.0, 0.0), 14, 9.0, 0.66, [ACID.glow(0.95), ACID.glow(0.55)], own(1));
        wave_ring(&mut m, &format!("lexOnda{side}"), &flat, spot(k, 0.0, 14.6, 0.0), [[6.8, 0.0, 0.0], [0.0, 0.0, 6.8]], 0.5, ACID, own(1));
    }
    m
}

/// Simbionte: algo negro y vivo que te sube por el brazo derecho hasta el hombro,
/// con la piel asomando entre medias y tentáculos que tantean el aire. A ratos abre
/// los ojos y la boca en el dorso de la mano.
pub fn symbiote() -> Model {
    let mut m = base("hand-symbiote", 5.6);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.05, 0.24, 0.8, 0.95) * C.now()));
    m.before.push(C.set(1, (arc(&c, 0.26, 0.34, 0.38, 0.46) + arc(&c, 0.5, 0.58, 0.62, 0.72)) * C.now()));
    let (k, side) = SIDES[1];
    let hand = format!("lexMano{side}");
    // Venas gruesas que se abren y se juntan, cada vez más finas hacia arriba.
    let goo = brush(move |s| {
        let (u, y) = (round(s, k, 4.72), s.at[1]);
        let up = (y - 12.0) / 12.2;
        let line = (cloud(u * 0.62, y * 0.42, 6) - cloud(u * 0.62 + 5.0, y * 0.42 + 3.0, 21)).abs();
        let much = 0.36 - up * 0.27;
        let whole = y < 14.4 + cloud(u * 0.9, 2.0, 6) * 2.6;
        if !whole && line > much { return CLEAR; }
        let rim = !whole && line > much - 0.05;
        let shine = (u * 1.1 + y * 0.8 + cloud(u * 0.5, y * 0.5, 14) * 7.0).sin();
        GOO.at(if rim { 0.12 } else { 0.34 } + if shine > 0.84 { 0.62 } else if shine > 0.62 { 0.28 } else { 0.0 } + (chance(s.x, s.y, 5) - 0.5) * 0.08)
    });
    let b = of(&mut m, &hand);
    cuff(b, k, 17.9, 12.4, 4.72, &goo);
    b.block(spot(k, 0.0, 11.75, 0.0), [4.4, 0.3, 4.4], &solid(GOO, 0.36, 3));
    let slime = |a: &Along| {
        let shine = if a.v < -0.45 { 0.42 } else { 0.0 };
        GOO.at(0.36 + shine + daylight(a.spot.face) + (chance((a.d * 3.0) as i32, 1, 3) - 0.5) * 0.14)
    };
    for (j, (at, d, long, wide)) in [
        ([1.9, 22.6, 1.4], [0.8, 0.9, 0.7], 7.4, 1.0),
        ([2.0, 19.4, -1.2], [1.0, 0.5, -0.6], 6.6, 0.95),
        ([0.2, 20.6, 2.1], [0.1, 0.7, 1.0], 6.8, 0.95),
        ([2.1, 15.8, 1.2], [1.0, 0.1, 0.6], 5.6, 0.85),
        ([0.4, 16.8, -2.1], [0.2, 0.4, -1.0], 5.2, 0.8),
        ([1.2, 11.8, 1.2], [0.4, -1.0, 0.5], 5.0, 0.8),
        ([-0.8, 11.8, -1.0], [-0.1, -1.0, -0.4], 4.4, 0.7),
    ]
    .into_iter()
    .enumerate()
    {
        let (g, d) = (j as f32, unit([d[0] * k, d[1], d[2]]));
        let (mut parent, mut p) = (hand.clone(), spot(k, at[0], at[1], at[2]));
        for i in 0..5 {
            let f = i as f32;
            let me = format!("lexTentaculo{j}{i}");
            let q = plus(p, times(d, long / 5.0));
            let b = m.bone(&me, &parent, p);
            // Cada trozo se retuerce un poco después que el anterior.
            let wild = 7.0 + f * 3.2;
            let push = if i == 0 { min(pace(), 1.2) * -26.0 - air() * 16.0 } else { M::N(0.0) };
            b.rotates(sin(life() * (118.0 + g * 13.0) - f * 48.0 + g * 77.0) * wild + push - own(0) * 5.0, sin(life() * 71.0 - f * 35.0 + g * 40.0) * wild, sin(life() * (96.0 + g * 9.0) - f * 52.0 + g * 120.0) * wild);
            if i == 0 {
                b.scales(max(0.92 + sin(life() * 63.0 + g * 80.0) * 0.1 + own(0) * 0.42 + hit() * 0.4, 0.05));
            }
            let slim = move |t: f32| [wide * (1.0 - (f + t) / 5.0 * 0.86) + 0.1; 2];
            limb(b, &[p, between(p, q, 0.5), q], BACK, slim, slime);
            (parent, p) = (me, q);
        }
    }
    // La cara, en el dorso: dos ojos blancos y una boca llena de dientes.
    let at = spot(k, 2.62, 14.6, 0.0);
    let turn = [0.0, k * -90.0, 0.0];
    m.bone("lexCara", &hand, at).scales(grown(own(0) * 1.2));
    cutout(of(&mut m, "lexCara"), at, turn, [[-2.3, -0.3], [2.3, 2.5]], 0.0, 0.3, GRAIN, |[x, y], _| {
        let a = x.abs();
        // Rasgados y con el borde en picos.
        let (low, high) = (0.15 + a * 0.42, 0.75 + a * 0.72 + if (a * 2.6).rem_euclid(1.0) < 0.4 { 0.3 } else { 0.0 });
        if a < 0.35 || a > 2.15 || y < low || y > high { CLEAR } else { lit(if y > high - 0.35 { 0xC9D2EE } else { 0xFFFFFF }) }
    });
    for (part, up) in [("Alta", 1.0f32), ("Baja", -1.0)] {
        let b = m.bone(&format!("lexBoca{part}"), "lexCara", plus(at, [0.0, -0.7, 0.0]));
        b.moves("", own(1) * (0.75 * up), "");
        cutout(b, at, turn, [[-2.2, -2.4], [2.2, 0.0]], 0.0, 0.4, GRAIN, move |[x, y], _| {
            let y = (y + 1.2) * up;
            let gum = 0.95 - x.abs() * 0.24;
            let tooth = 0.62 - ((x * 1.25).rem_euclid(1.0) - 0.5).abs() * 1.7;
            if y < 0.0 || y > gum { CLEAR } else if y < tooth.max(0.0) { lit(0xF6F2E2) } else if y > gum - 0.3 { GOO.at(0.7) } else { lit(0xA01028) }
        });
    }
    // La lengua, larga, que solo sale con la boca abierta.
    let p = plus(at, [0.4 * k, -0.7, 0.0]);
    let (mut parent, mut from) = ("lexCara".to_string(), p);
    for i in 0..4 {
        let f = i as f32;
        let me = format!("lexLengua{i}");
        let to = plus(from, [k * (0.9 - f * 0.3), -0.5 - f * 0.22, 0.0]);
        let b = m.bone(&me, &parent, from);
        if i == 0 {
            b.scales(grown(own(1)));
        }
        b.rotates(sin(life() * 260.0 - f * 60.0) * 10.0, "", sin(life() * 210.0 - f * 50.0) * 10.0);
        beam(b, from, to, BACK, [0.9 - f * 0.16, 0.34], 0.1, &brush(|s| lit(if s.x == s.w / 2 { 0xB0203C } else { 0xE8506A })));
        (parent, from) = (me, to);
    }
    m
}

/// Araña y telaraña: en una sola mano. La tela te envuelve el puño y una araña negra
/// da vueltas por el brazo moviendo las patas. A ratos se descuelga de su hilo, se
/// balancea y vuelve a subir.
pub fn web() -> Model {
    let mut m = base("hand-web", 6.4);
    let c = C.turn();
    // 0: cuánto se ha descolgado; 1: por qué lado del brazo va; 2: a qué altura.
    m.before.push(C.set(0, keys(&c, &[(0.12, 0.0), (0.34, 1.0), (0.74, 1.0), (0.92, 0.0)]) * C.now()));
    m.before.push(C.set(1, sin(life() * 23.0) * 74.0 * (1.0 - arc(&c, 0.0, 0.1, 0.94, 1.0) * C.now())));
    m.before.push(C.set(2, (sin(life() * 31.0) * 2.6 + 1.2) * (1.0 - arc(&c, 0.0, 0.1, 0.94, 1.0) * C.now()) - arc(&c, 0.0, 0.1, 0.94, 1.0) * C.now() * 4.6));
    let (k, side) = SIDES[0];
    let hand = format!("lexMano{side}");
    // El centro, en el dorso: los hilos salen de ahí y siguen por las otras caras, y
    // entre ellos cuelgan las vueltas.
    let silk = brush(move |s| {
        let wide = 4.72;
        // Lo que se aparta del centro del dorso, doblando las esquinas.
        let x = (round(s, k, wide) - wide * 1.5 + wide * 6.0).rem_euclid(wide * 4.0) - wide * 2.0;
        let y = s.at[1] - 15.9;
        let (r, a) = (x.hypot(y), (y.atan2(x) / TAU + 0.02) * 11.0);
        let part = (a - a.floor() - 0.5).abs() * 2.0;
        let far = 4.4 + chance(a.floor() as i32, 3, 5) * 2.6;
        if r > far || s.at[1] < 11.7 { return CLEAR; }
        // Al borde de cada hilo, `part` vale 1.
        let spoke = (1.0 - part) * r * TAU / 22.0 < 0.1;
        let lap = (r * (1.0 - (1.0 - part * part) * 0.13) * 0.92 + 0.3).rem_euclid(1.0) < 0.17 && r < far - 0.7;
        if r < 0.5 { lit(0xFFFFFF) } else if spoke { lit(0xF6FAFF) } else if lap { lit(0xCBD8EA) } else { CLEAR }
    });
    of(&mut m, &hand).block(spot(k, 0.0, 16.0, 0.0), [4.72, 11.0, 4.72], &silk).only(&WALLS);
    // Y unas vueltas flojas alrededor de la muñeca.
    let line = coil(k, 2.42, [12.2, 14.6], 0.3, 2.4, 26);
    limb(of(&mut m, &hand), &line, UP, |_| [0.12; 2], |_| lit(0xE8EFFA));
    // Hebras sueltas que ondean.
    for (i, (y, z, long)) in [(17.4, 1.8, 4.6), (15.0, -1.6, 3.8), (12.0, 0.8, 3.4)].into_iter().enumerate() {
        let (f, p) = (i as f32, spot(k, 2.3, y, z));
        let b = m.bone(&format!("lexHebra{i}"), &hand, p);
        b.rotates(level(k) + sin(life() * 87.0 + f * 90.0) * 12.0 + min(pace(), 1.2) * 52.0, "", (sin(life() * 64.0 + f * 50.0) * 8.0 - 16.0) * k);
        b.cube([p[0] - 0.06, p[1] - long, p[2] - 0.06], [0.12, long, 0.12], &plain(lit(0xF2F6FC)));
    }
    // La araña: el abdomen con su marca, la cabeza con ocho ojos y ocho patas.
    let axis = spot(k, 0.0, 16.0, 0.0);
    let flat = calm(&mut m, k, side);
    m.bone("lexRonda", &flat, axis).rotates("", own(1) * -k, "");
    let at = spot(k, 3.0, 16.0, 0.0);
    let spider = "lexArana";
    let fur = Ramp([0x08080B, 0x121217, 0x1E1E26, 0x30303C, 0x4A4A5A, 0x7C7C92]);
    let b = m.bone(spider, "lexRonda", at);
    b.moves(own(0) * (1.6 * k), own(2) - own(0) * 6.4, "").rotates("", "", sin(life() * 92.0) * own(0) * 13.0);
    let b = m.bone("lexBicho", spider, at);
    b.rotates("", own(0) * (life() * 40.0), "").scales(1.12 + hit() * 0.2);
    // Mira hacia abajo: la cabeza, al puño.
    let belly = plus(at, [0.15 * k, 1.0, 0.0]);
    ball(b, belly, 1.25, move |[x, y, z], _| {
        let mark = x * k > 0.5 && (z.abs() < 0.34 - (y - 0.1).abs() * 0.5 || (z.abs() < 0.16 && y.abs() < 0.5));
        if mark { lit(0xFF2A2A) } else { fur.at(0.42 + y * 0.14 + if z < -0.3 { 0.14 } else { 0.0 }) }
    });
    let head = plus(at, [0.0, -0.75, 0.0]);
    ball(b, head, 0.78, move |[_, y, _], _| fur.at(0.5 - y * 0.16));
    for (y, z, size) in [(-0.45, 0.3, 0.3), (-0.45, -0.3, 0.3), (-0.15, 0.55, 0.22), (-0.15, -0.55, 0.22)] {
        b.block(plus(head, [k * 0.62, y, z]), [0.26, size, size], &plain(lit(0xFF3B30)));
    }
    for i in 0..8 {
        let (n, way) = ((i % 4) as f32, if i < 4 { 1.0f32 } else { -1.0 });
        let root = plus(at, [0.0, -0.5 + n * 0.24, way * 0.6]);
        let lean = 0.9 - n * 0.6;
        let knee = plus(root, [k * 0.75, -lean * 1.15, way * 1.35]);
        let foot = plus(root, [k * -0.65, -lean * 2.1, way * 2.45]);
        let me = format!("lexPata{i}");
        let b = m.bone(&me, "lexBicho", root);
        // Camina: las patas van por turnos. Colgada, se encogen y se abren.
        let gait = sin(life() * 460.0 + n * 90.0 + if i < 4 { 0.0 } else { 45.0 }) * (1.0 - own(0));
        b.rotates(&gait * 13.0 + own(0) * (sin(life() * 74.0 + n * 40.0) * 7.0 * way), "", &gait * (5.0 * way));
        limb(b, &[root, knee, foot], [k, 0.0, 0.0], |t| [0.4 - t * 0.2; 2], move |a| fur.at(0.44 + daylight(a.spot.face) + if (a.d * 1.1).rem_euclid(1.0) < 0.24 { 0.3 } else { 0.0 }));
    }
    // El hilo del que se descuelga: se estira con ella.
    let top = plus(at, [0.0, 1.9, 0.0]);
    let b = m.bone("lexHilo", spider, top);
    b.motion.scale = ["1".into(), grown(own(0)).into(), "1".into()];
    b.cube([top[0] - 0.07, top[1], top[2] - 0.07], [0.14, 11.0, 0.14], &plain(lit(0xF2F6FC)));
    m
}

/// Código: columnas de signos verdes que caen por los brazos, en dos capas. A ratos
/// se cuelga: todo se parte en rodajas que saltan, y arranca otra vez.
pub fn code() -> Model {
    let mut m = base("hand-code", 5.2);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.14, 0.2, 0.52, 0.58) * C.now()));
    m.before.push(C.set(1, clamp((&c - 0.55) * 3.4, 0.0, 1.0) * C.now()));
    // Un signo de tres por cinco, que cambia al caer.
    let rain = |k: f32, wide: f32, low: f32, tall: f32, seed: u32, bright: f32| {
        brush(move |s| {
            let (u, y) = (round(s, k, wide), s.at[1] - low);
            let (px, py) = ((u * FINE) as i32, ((tall - y) * FINE) as i32);
            let (col, row) = (px.div_euclid(4), py.div_euclid(6));
            let (x, z) = (px.rem_euclid(4), py.rem_euclid(6));
            let rows = (tall * FINE / 6.0).ceil();
            // Por dónde va la cabeza de cada columna: cae y vuelve a empezar.
            let speed = 1.0 + (chance(col, 3, seed) * 2.0).floor();
            let head = (chance(col, 1, seed) + s.time * speed).fract() * rows;
            let behind = (head - row as f32).rem_euclid(rows);
            let long = rows * (0.32 + chance(col, 2, seed) * 0.4);
            if x == 3 || z == 5 || behind > long { return CLEAR; }
            let sign = chance(col * 13 + x, row * 17 + z + if behind < 1.0 { (s.time * 8.0) as i32 * 31 } else { 0 }, seed) > 0.46;
            if !sign { CLEAR } else if behind < 1.0 { MATRIX.glow(0.98) } else { MATRIX.glow((0.8 - behind / long * 0.6) * bright) }
        })
    };
    for (k, side) in SIDES {
        let air = format!("lexAire{side}");
        let seed = if k > 0.0 { 3 } else { 31 };
        // Cinco rodajas: enteras no se nota; al colgarse, cada una va a lo suyo.
        for i in 0..5 {
            let f = i as f32;
            let (low, tall) = (11.6 + f * 2.0, 2.0);
            let at = spot(k, 0.0, low + 1.0, 0.0);
            let b = m.bone(&format!("lexRodaja{side}{i}"), &air, at);
            let jump = floor(life() * (13.0 + f * 2.0)) * (97.0 + f * 31.0);
            b.moves(sin(&jump) * own(0) * 1.7, "", cos(&jump) * own(0) * 1.4).scales(1.0 + sin(&jump * 1.7) * own(0) * 0.16);
            for (wide, n, bright) in [(4.8, 0, 0.84), (5.9, 7, 1.0)] {
                let whole = rain(k, wide, 11.6, 10.0, seed + n, bright);
                b.block(at, [wide, tall, wide], &whole).only(&WALLS);
            }
        }
        // Letras sueltas que suben.
        let flat = calm(&mut m, k, side);
        for i in 0..5 {
            let f = i as f32;
            let at = spot(k, 0.6, 12.6, 0.0);
            let x = rest(life() * (0.22 + f * 0.03) + f * 0.21 + k * 0.09, 1.0);
            let b = m.bone(&format!("lexSigno{side}{i}"), &flat, at);
            b.moves(cos(f * 80.0 + &x * 90.0) * 3.9, &x * 11.0, sin(f * 80.0 + &x * 90.0) * 3.9).rotates("", floor(&x * 8.0) * 45.0, "").scales(grown(sin(&x * 180.0) + own(0) * 0.4));
            sheet(b, at, [0.0; 3], [0.5, 0.835], 0.1, move |[x, y], _| {
                let (u, v) = (((x + 0.5) * 3.0) as i32, ((y + 0.835) * 3.0) as i32);
                if chance(u + i * 9, v, seed + 4) > 0.42 { MATRIX.glow(0.9) } else { CLEAR }
            });
        }
        burst(&mut m, &format!("lexTrozo{side}"), &flat, spot(k, 0.4, 15.0, 0.0), 12, 8.5, 0.56, [MATRIX.glow(0.95), MATRIX.glow(0.6)], own(1));
        wave_ring(&mut m, &format!("lexOnda{side}"), &flat, spot(k, 0.0, 14.0, 0.0), [[6.6, 0.0, 0.0], [0.0, 0.0, 6.6]], 0.4, MATRIX, own(1));
    }
    m
}

/// Un color del arcoíris que da luz.
fn neon(h: f32) -> Rgba {
    let [r, g, b, _] = hsv(h.rem_euclid(1.0), 0.86, 1.0);
    [r, g, b, lit(0)[3]]
}
/// Ecualizador RGB: barras de luz alrededor de las muñecas que saltan como con la
/// música, cada una de un color, y una línea que recorre el brazo. A ratos llega el
/// golpe: suben todas y sueltan tres ondas.
pub fn equalizer() -> Model {
    let mut m = base("hand-rgb", 5.0);
    let c = C.turn();
    m.before.push(C.set(0, keys(&c, &[(0.05, 0.0), (0.26, -0.5), (0.31, 1.25), (0.46, 0.3), (0.52, 1.1), (0.66, 0.35), (0.72, 1.0), (0.95, 0.0)]) * C.now()));
    for i in 0..3 {
        m.before.push(C.set(i + 1, clamp((&c - 0.29 - i as f32 * 0.21) * 3.6, 0.0, 1.0) * C.now()));
    }
    for (k, side) in SIDES {
        let air = format!("lexAire{side}");
        // La línea que da vueltas pegada a la piel.
        let line = coil(k, 2.52, [12.4, 21.8], 0.1, 2.6, 28);
        wound(of(&mut m, &air), k, &line, |_| [0.36, 0.14], |a| neon(a.spot.time + a.t * 0.9));
        let n = 14;
        for i in 0..n {
            let f = i as f32;
            let (s, q) = (f / n as f32 * TAU).sin_cos();
            // Un óvalo: por dentro no se mete en el cuerpo.
            let at = spot(k, 0.5 + q * 3.3, 13.2, s * 3.7);
            let b = m.bone(&format!("lexBarra{side}{i}"), &air, at);
            // Cada barra baila con dos compases que no coinciden.
            let dance = abs(sin(life() * (211.0 + (i * 7 % 5) as f32 * 37.0) + f * 71.0)) * 0.5 + abs(sin(life() * (137.0 + (i * 3 % 7) as f32 * 23.0) + f * 113.0)) * 0.42;
            b.motion.scale = ["1".into(), grown(0.14 + dance * (0.72 + own(0) * 0.4) + own(0) * 0.7 + hit() * 0.5).into(), "1".into()];
            let turn = [0.0, -(s * 3.7).atan2(q * 3.3 * k).to_degrees(), 0.0];
            b.cube([at[0] - 0.2, at[1], at[2] - 0.52], [0.4, 6.0, 1.04], &brush(move |s| {
                // Por tramos, como un vúmetro.
                let up = (s.at[1] - 13.2) / 6.0;
                if (s.at[1] * 1.0).rem_euclid(1.0) < 0.25 { CLEAR } else { neon(s.time + f / n as f32 + up * 0.22) }
            })).spun(at, turn);
        }
        let at = spot(k, 0.5, 13.0, 0.0);
        hoop(of(&mut m, &air), at, [3.55, 0.0, 0.0], [0.0, 0.0, 3.95], 16, [0.0, 1.0], [0.26, 0.62], |a| if a.v.abs() < 0.5 { neon(a.spot.time + a.t) } else { INK.at(0.5) });
        for i in 0..3 {
            let b = m.bone(&format!("lexOnda{side}{i}"), &air, at);
            let x = own(i + 1);
            b.scales(pick(below(0.004, &x), &x * 1.0 + 0.3, 0.001) * shown(below(&x, 0.97))).moves("", &x * (i as f32 * 2.2 - 1.0), "");
            hoop(b, at, [6.6, 0.0, 0.0], [0.0, 0.0, 6.6], 16, [0.0, 1.0], [0.36, 0.3], move |a| if (a.d * 0.8).rem_euclid(1.0) < 0.7 { neon(a.spot.time + a.t * 2.0 + i as f32 * 0.33) } else { CLEAR });
        }
    }
    m
}
