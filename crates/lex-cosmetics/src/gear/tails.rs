//! Colas y patas: huesos encadenados que no se quedan quietos.

use super::*;

const CHITIN: Ramp = Ramp([0x09090C, 0x14141A, 0x22222C, 0x353543, 0x535368, 0x9696B4]);
const SCALE: Ramp = Ramp([0x14060A, 0x290C12, 0x45131B, 0x681C26, 0x952E31, 0xCF5A4C]);
const BLOOD: Ramp = Ramp([0x4A0508, 0x7A0A10, 0xB0141A, 0xE0262A, 0xFF5A4C, 0xFFB0A0]);

/// Una cola: un hueso por tramo de `line`, cada uno colgado del anterior y el
/// primero de `lexRabada`, que con capa la saca `aside` grados hacia un lado.
/// `turn` da lo que gira cada tramo respecto al de antes: cuánto se levanta y
/// cuánto se va a un lado. Devuelve hacia dónde mira el lomo en cada tramo.
fn tail(m: &mut Model, name: &str, line: &[V3], aside: f32, size: impl Fn(f32) -> [f32; 2], turn: impl Fn(usize) -> [M; 2], f: impl Fn(&Along) -> Rgba + Clone + Send + Sync + 'static) -> Vec<V3> {
    let n = line.len() - 1;
    let each: Vec<f32> = line.windows(2).map(|w| long(minus(w[1], w[0]))).collect();
    let total: f32 = each.iter().sum();
    let (mut parent, mut back, mut from, mut tops) = ("lexRabada".to_string(), BACK, 0.0, Vec::new());
    // Y sale más abajo y más pegada, para no asomar a través de la tela.
    m.bone(&parent, "lexCuerpo", line[0]).rotates("", caped(aside, 0.0), "").moves("", caped(-1.2, 0.0), caped(-0.9, 0.0));
    for i in 0..n {
        let d = unit(minus(line[i + 1], line[i]));
        back = unit(minus(back, times(d, dot(back, d))));
        tops.push(back);
        let me = format!("{name}{i}");
        let b = m.bone(&me, &parent, line[i]);
        let [up, side] = turn(i);
        b.rotates(up, &side * -d[2], side * -d[1]);
        let (g, start) = (f.clone(), from);
        let middle = between(line[i], line[i + 1], 0.5);
        for (a, e, at) in [(line[i], middle, 0.0), (middle, line[i + 1], each[i] / 2.0)] {
            let g = g.clone();
            let t = (start + at + each[i] / 4.0) / total;
            limb(b, &[a, e], back, |_| size(t), move |a| g(&Along { t: ((start + at + a.d) / total).clamp(0.0, 1.0), d: start + at + a.d, ..*a }));
        }
        from += each[i];
        parent = me;
    }
    tops
}

/// Un hueso para las púas del tramo `i`, que bajo la capa no salen.
fn spined<'a>(m: &'a mut Model, name: &str, i: usize, at: V3) -> &'a mut Bone {
    let b = m.bone(&format!("{name}Pua{i}"), &format!("{name}{i}"), at);
    if i < 3 {
        b.scales(caped(0.001, 1.0));
    }
    b
}

/// Cola de demonio: fina, en ese, con la punta de flecha. A ratos se yergue como
/// la de un escorpión, se enciende y da tres latigazos.
pub fn demon() -> Model {
    let mut m = base("body-demontail", 5.4);
    let c = C.turn();
    let hang = Hang { links: 7, rest: 0.0, run: 36.0, fall: 2.2, swim: -8.0, low: 12.0, force: 48.0, brake: 6.5, quick: 13.0, wave: 0.5, aside: 2.4 };
    m.before.extend(C.hang(hang, [M::N(0.0), M::N(0.0)]));
    m.before.push(C.set(0, arc(&c, 0.05, 0.24, 0.82, 0.96) * C.now()));
    let lash = |t: f32| arc(&c, t - 0.045, t, t + 0.01, t + 0.085);
    m.before.push(C.set(1, (lash(0.4) + lash(0.54) + lash(0.68)) * C.now()));
    let line = curve(&[[0.0, 12.7, 2.4], [0.0, 10.3, 2.9], [0.0, 7.9, 3.4], [0.0, 5.9, 5.1], [0.0, 5.2, 7.7], [0.0, 6.3, 10.2], [0.0, 8.8, 11.5], [0.0, 11.7, 11.3]], 9);
    let size = |t: f32| [1.5 - t * 0.85; 2];
    let turn = |i: usize| {
        let f = i as f32;
        let [x, z] = if i < 7 { C.link(i) } else { [M::N(0.0), M::N(0.0)] };
        // Corriendo se estira hacia atrás, y nadando, a lo largo de las piernas.
        let straight = if i > 3 { min(pace(), 1.2) * (1.0 - sea()) * -9.0 } else { M::N(0.0) } - sea() * [0.0, 4.0, 14.0, 20.0, 22.0, 22.0, 24.0, 24.0, 16.0][i];
        let rear = match i {
            0 => own(0) * caped(8.0, 26.0) + own(1) * 9.0,
            1 | 2 => own(0) * caped(6.0, 9.0),
            3 | 4 => own(0) * 17.0 - own(1) * 15.0,
            _ => own(0) * 11.0 - own(1) * 27.0,
        };
        let up = x + straight + rear + sin(life() * 68.0 - f * 44.0) * (1.4 + f * 0.55) - kick(1) * 4.0 + thump(1) * 3.0;
        let side = z + sin(life() * 53.0 - f * 37.0) * (1.8 + f * 0.6) + step(f * -35.0) * go() * (1.5 + f * 0.4) + own(0) * sin(life() * 210.0 - f * 32.0) * 3.0;
        [up, side]
    };
    // Con capa sale por un lado, para no ponerse delante de su dibujo.
    let tops = tail(&mut m, "lexCola", &line, -50.0, size, turn, |a| {
        let ring = (a.d * 0.95).rem_euclid(1.0);
        let light = if a.spot.face == Face::South { 0.16 } else if a.spot.face == Face::North { -0.12 } else if a.v < -0.4 { 0.1 } else { 0.0 };
        HIDE.at(0.52 + light + if ring < 0.24 { -0.26 } else if ring < 0.48 { 0.14 } else { 0.0 } + (chance((a.d * 4.0) as i32, (a.v * 3.0) as i32, 6) - 0.5) * 0.12)
    });
    // Púas por el lomo.
    for i in 1..8 {
        let at = plus(line[i], times(tops[i], 0.6 - i as f32 * 0.03));
        let d = unit(minus(line[i + 1], line[i]));
        thorn(spined(&mut m, "lexCola", i, line[i]), at, plus(at, plus(times(tops[i], 1.15 - i as f32 * 0.07), times(d, 0.7))), 0.7 - i as f32 * 0.03, 2, &solid(PALE, 0.6, 4));
    }
    // La punta de flecha.
    let end = line[9];
    let d = unit(minus(line[9], line[8]));
    let head = |[x, y]: [f32; 2]| -> Option<f32> {
        let a = x.abs();
        let blade = (4.5 - y) * 0.52 - a;
        let barb = if y < 0.9 { (a - 0.75 + (y - 0.9) * 0.15).min(2.15 - a).min(y + 1.1 - (2.15 - a) * 0.55) } else { 9.0 };
        let edge = blade.min(barb);
        let neck = 0.42 - a;
        (edge > 0.0).then_some(edge).or((neck > 0.0 && y < 1.2).then_some(0.5))
    };
    let lie = aim(d, tops[8]);
    let b = of(&mut m, "lexCola8");
    cutout(b, end, lie, [[-2.4, -1.25], [2.4, 4.5]], 0.0, 0.75, GRAIN, move |p, _| match head(p) {
        None => CLEAR,
        Some(e) => HIDE.at(if e < 0.27 { 0.98 } else if p[0].abs() < 0.26 { 0.2 } else { 0.62 - p[1] * 0.03 }),
    });
    let b = m.bone("lexBrasa", "lexCola8", end);
    b.scales(grown(own(0) * (1.0 + own(1) * 0.22)));
    cutout(b, end, lie, [[-2.4, -1.25], [2.4, 4.5]], 0.0, 0.92, GRAIN, move |p, _| match head(p) {
        Some(e) if e > 0.24 => EMBER.glow(0.5 + e * 0.5),
        _ => CLEAR,
    });
    sparks(&mut m, "lexChispa", "lexCola8", plus(end, times(d, 2.0)), 4, 3.4, 0.45, [EMBER.glow(0.8), EMBER.glow(0.5)], own(0));
    m
}

/// Cola de dragón: gruesa, con escamas, placas y púas en la punta. A ratos la
/// levanta, golpea el suelo y barre de lado a lado.
pub fn dragon() -> Model {
    let mut m = base("body-dragontail", 5.6);
    let c = C.turn();
    let hang = Hang { links: 7, rest: 0.0, run: 24.0, fall: 1.9, swim: -6.0, low: 8.0, force: 42.0, brake: 7.0, quick: 10.0, wave: 0.35, aside: 2.8 };
    m.before.extend(C.hang(hang, [M::N(0.0), M::N(0.0)]));
    m.before.push(C.set(0, keys(&c, &[(0.05, 0.0), (0.27, 1.0), (0.35, 1.1), (0.41, -0.22), (0.52, 0.0)]) * C.now()));
    m.before.push(C.set(1, keys(&c, &[(0.54, 0.0), (0.63, 1.0), (0.76, -1.0), (0.87, 0.0)]) * C.now()));
    m.before.push(C.set(2, rise(&c, 0.4, 0.62) * C.now()));
    let line = curve(&[[0.0, 11.8, 2.0], [0.0, 9.1, 2.9], [0.0, 6.4, 4.5], [0.0, 4.4, 7.2], [0.0, 3.4, 10.3], [0.0, 3.3, 13.4], [0.0, 4.1, 16.3], [0.0, 5.7, 18.6]], 9);
    let size = |t: f32| [3.3 * (1.0 - t).powf(0.75) + 0.75, 2.7 * (1.0 - t).powf(0.75) + 0.7];
    let turn = |i: usize| {
        let f = i as f32;
        let [x, z] = if i < 7 { C.link(i) } else { [M::N(0.0), M::N(0.0)] };
        let lift = match i {
            0 => own(0) * caped(9.0, 24.0),
            1..4 => own(0) * 11.0,
            _ => own(0) * 5.0,
        } - sea() * [0.0, 4.0, 12.0, 16.0, 16.0, 14.0, 12.0, 12.0, 10.0][i];
        let up = x + lift + sin(life() * 49.0 - f * 40.0) * (0.7 + f * 0.35) + thump(1) * 3.0 - kick(1) * 2.5 + low() * if i > 3 { 2.0 } else { 0.0 };
        let side = z + own(1) * (7.0 - f * 0.3) + sin(life() * 40.0 - f * 33.0) * (1.6 + f * 0.55) + step(f * -30.0) * go() * (2.0 + f * 0.35) + sea() * sin(var("p") - f * 40.0) * 5.0;
        [up, side]
    };
    let tops = tail(&mut m, "lexCola", &line, 0.0, size, turn, |a| {
        let s = &a.spot;
        if s.face == Face::North {
            // La panza, en placas anchas.
            let ring = (a.d * 0.8).rem_euclid(1.0);
            return PALE.at(0.42 + if ring < 0.2 { -0.3 } else if ring < 0.42 { 0.16 } else { 0.0 } - a.v.abs() * 0.12);
        }
        // Escamas en hileras a tresbolillo.
        let row = (a.d * 1.7).floor();
        let u = (a.v * 2.0 + if row as i32 % 2 == 0 { 0.5 } else { 0.0 }).rem_euclid(1.0) - 0.5;
        let y = (a.d * 1.7).rem_euclid(1.0);
        let tip = y - 0.55 - u.abs() * 0.7;
        let top = if s.face == Face::South { 0.1 } else { 0.0 };
        SCALE.at(0.46 + top + if tip > 0.0 { -0.28 } else if tip > -0.32 { 0.22 } else { 0.0 } + (chance(row as i32, (a.v * 2.0) as i32, 9) - 0.5) * 0.14)
    });
    let horn = Keratin { body: SCALE, tip: PALE, turn: 0.3, rings: 1.4, deep: 0.8, seed: 5 };
    for i in 0..9 {
        let f = i as f32;
        let [_, deep] = size((f + 0.3) / 9.0);
        let at = plus(between(line[i], line[i + 1], 0.35), times(tops[i], deep * 0.42));
        let d = unit(minus(line[i + 1], line[i]));
        let tall = [1.3, 2.1, 2.6, 2.5, 2.2, 1.9, 1.6, 1.3, 1.0][i];
        let b = spined(&mut m, "lexCola", i, line[i]);
        let to = plus(at, plus(times(tops[i], tall), times(d, tall * 0.8)));
        limb(b, &curve(&[at, plus(between(at, to, 0.5), times(tops[i], 0.25)), to], 3), d, |t| [0.6 * (1.0 - t * 0.7), (1.5 - f * 0.08) * (1.0 - t * 0.8)], move |a| horn.at(a));
    }
    // Las púas de la punta: una recta y dos a cada lado.
    let end = line[9];
    let d = unit(minus(line[9], line[8]));
    let bone = solid(PALE, 0.62, 5);
    let b = of(&mut m, "lexCola8");
    thorn(b, end, plus(end, times(d, 3.6)), 1.1, 4, &bone);
    for k in [1.0, -1.0] {
        thorn(b, plus(end, [k * 0.35, 0.0, -0.3]), plus(end, plus([k * 3.0, 0.0, 0.0], times(d, 1.7))), 0.95, 4, &bone);
        thorn(b, plus(line[8], [k * 0.4, 0.0, 0.3]), plus(line[8], plus([k * 2.8, 0.2, 0.2], times(d, 0.9))), 0.85, 3, &bone);
    }
    // El golpe: la onda y las piedras que saltan.
    let ground = [0.0, 0.7, 13.5];
    let gone = own(2);
    wave_ring(&mut m, "lexOnda", "lexCuerpo", ground, [[9.0, 0.0, 0.0], [0.0, 0.0, 9.0]], 0.7, EMBER, pick(both(below(0.01, &gone), below(&gone, 0.97)), &gone, 0.001));
    burst(&mut m, "lexPiedra", "lexCuerpo", ground, 13, 7.5, 0.8, [rgb(0x3E3532), EMBER.glow(0.55)], gone);
    m
}

/// Patas de araña: ocho, con tres articulaciones cada una. Tantean el aire,
/// galopan contigo y se cierran si te agachas. A ratos se alzan y atacan.
pub fn spider() -> Model {
    let mut m = base("body-spider", 6.0);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.04, 0.16, 0.86, 0.97) * C.now()));
    // El caparazón, con su reloj de arena. Con capa no se pone, y las patas salen
    // de los costados, por debajo de ella; con alas, se abren en abanico más abajo.
    let b = m.bone("lexCaparazon", "lexCuerpo", [0.0, 18.4, 2.4]);
    let breath = 1.0 + sin(life() * 96.0) * 0.02 + own(0) * 0.05;
    b.scales(caped(0.001, breath));
    let shell = brush(|s| {
        let [u, v] = skin(s);
        let plate = (v * 0.62).rem_euclid(1.0);
        let edge = if s.y == 0 || s.x == 0 { 0.22 } else if s.y == s.h - 1 { -0.14 } else { 0.0 };
        CHITIN.at(0.42 + daylight(s.face) + edge + if plate < 0.16 { -0.22 } else if plate < 0.32 { 0.16 } else { 0.0 } + (chance((u * 4.0) as i32, (v * 4.0) as i32, 3) - 0.5) * 0.1)
    });
    b.block([0.0, 18.4, 3.0], [4.4, 5.8, 1.5], &shell).block([0.0, 18.4, 3.0], [3.2, 7.6, 1.3], &shell).block([0.0, 18.0, 3.9], [3.2, 4.4, 0.9], &shell);
    let glass = |p: [f32; 2]| p[0].abs() < 0.28 + p[1].abs() * 0.62 && p[1].abs() < 1.75;
    cutout(b, [0.0, 18.0, 4.42], [0.0; 3], [[-1.5, -2.0], [1.5, 2.0]], 0.0, 0.2, GRAIN, move |p, _| if glass(p) { BLOOD.at(0.6 + p[1] * 0.08) } else { CLEAR });
    let b = m.bone("lexReloj", "lexCaparazon", [0.0, 18.0, 4.42]);
    b.scales(grown(own(0) * (1.0 + buzz(330.0, 0.0) * 0.05)));
    cutout(b, [0.0, 18.0, 4.42], [0.0; 3], [[-1.5, -2.0], [1.5, 2.0]], 0.0, 0.34, GRAIN, move |p, _| if glass(p) { BLOOD.glow(0.62 + p[1].abs() * 0.18) } else { CLEAR });
    let joint = brush(|s| if s.edge() { CHITIN.at(0.8) } else { BLOOD.glow(0.55) });
    let legs: [[V3; 4]; 4] = [
        [[1.7, 20.4, 3.7], [5.8, 25.6, 6.6], [9.4, 22.6, 3.8], [10.6, 18.8, 0.8]],
        [[2.0, 19.0, 3.8], [7.4, 22.8, 7.8], [11.4, 17.4, 6.8], [12.2, 12.8, 4.6]],
        [[2.0, 17.6, 3.8], [7.2, 18.8, 8.6], [10.8, 12.4, 9.0], [11.6, 7.8, 8.0]],
        [[1.7, 16.2, 3.7], [5.6, 14.8, 8.6], [7.8, 8.4, 10.4], [8.4, 3.8, 9.8]],
    ];
    for (k, side) in SIDES {
        for (j, leg) in legs.iter().enumerate() {
            let f = j as f32;
            let [hip, knee, ankle, toe] = [0, 1, 2, 3].map(|i| flip(leg[i], k));
            let far = if k > 0.0 { 0.0 } else { 1.0 };
            // El ataque: una detrás de otra, y al final todas.
            let t = 0.22 + (f * 2.0 + far) * 0.055;
            let stab = (arc(&c, t - 0.03, t, t + 0.012, t + 0.075) + arc(&c, 0.7, 0.74, 0.755, 0.84)) * C.now();
            let m_name = format!("lexPata{side}{j}");
            let twitch = clamp(sin(life() * (83.0 + f * 9.0) + f * 140.0 + far * 70.0) * 9.0 - 8.0, 0.0, 1.0);
            let gait = var("k") + f * 88.0 + far * 180.0;
            // Subir y barrer hacia delante, en grados.
            let lift = sin(life() * 66.0 + f * 95.0 + far * 35.0) * 3.0 + &twitch * 9.0 + cos(&gait) * go() * 7.0 + air() * 13.0 - kick(0) * 22.0 - thump(0) * 17.0
                + low() * [-26.0, -14.0, 2.0, 10.0][j]
                + own(0) * [24.0, 20.0, 14.0, 9.0][j]
                - &stab * 24.0
                + winged([-30.0, -24.0, -14.0, -2.0][j], 0.0);
            let sweep = sin(life() * 47.0 + f * 70.0 + far * 90.0) * 2.5 + sin(&gait) * go() * 13.0 - min(pace(), 1.2) * (1.0 - sea()) * 13.0 + low() * [30.0, 42.0, 46.0, 40.0][j] + sea() * (sin(var("p") - f * 55.0 + far * 180.0) * 11.0 - 20.0) + own(0) * [30.0, 24.0, 16.0, 8.0][j] + &stab * 14.0 + trail(2) * (0.7 * k) + winged([22.0, 10.0, 0.0, -8.0][j], 0.0);
            let b = m.bone(&m_name, "lexCuerpo", hip);
            b.rotates("", &sweep * k, &lift * -k).moves(caped(k * (4.5 - leg[0][0]), 0.0), winged(-2.0, 0.0), caped(-1.1, 0.0));
            let chitin = move |t0: f32| {
                move |a: &Along| {
                    let light = if a.v < -0.4 { 0.24 } else if a.v > 0.5 { -0.12 } else { 0.0 };
                    if (0.1..0.2).contains(&(a.t - t0)) { BLOOD.at(0.42 + light) } else { CHITIN.at(0.44 + light + daylight(a.spot.face) + (chance((a.d * 3.0) as i32, a.spot.face as i32, 12) - 0.5) * 0.16) }
                }
            };
            let bend = plus(between(hip, knee, 0.5), [0.0, 0.7, 0.3]);
            limb(b, &curve(&[hip, bend, knee], 3), UP, |t| [1.15 - t * 0.25; 2], chitin(0.62));
            b.block(hip, [1.5; 3], &joint);
            let b = m.bone(&format!("{m_name}b"), &m_name, knee);
            let curl = sin(life() * 71.0 + f * 95.0 + far * 35.0 + 60.0) * 4.0 - &twitch * 12.0 + sin(&gait) * go() * 9.0 + air() * 10.0 - low() * 14.0 - own(0) * 6.0 + &stab * 52.0;
            b.rotates("", "", curl * -k);
            let bend = plus(between(knee, ankle, 0.5), [k * 0.5, 0.3, 0.0]);
            limb(b, &curve(&[knee, bend, ankle], 3), UP, |t| [0.95 - t * 0.3; 2], chitin(0.08));
            b.block(knee, [1.25; 3], &joint);
            // Cerdas.
            for t in [0.3, 0.55, 0.8] {
                let p = between(knee, ankle, t);
                thorn(b, p, plus(p, [k * 1.1, 0.55, 0.35]), 0.34, 2, &plain(CHITIN.at(0.85)));
            }
            let b = m.bone(&format!("{m_name}c"), &format!("{m_name}b"), ankle);
            b.rotates("", "", (sin(life() * 71.0 + f * 95.0 + far * 35.0 + 110.0) * 5.0 + &stab * 26.0 - low() * 10.0) * -k);
            thorn(b, ankle, toe, 0.72, 5, &brush(|s| CHITIN.at(if s.x == 0 { 0.85 } else { 0.5 })));
            b.block(ankle, [0.95; 3], &joint);
            glint(&mut m, &format!("lexTac{side}{j}"), &format!("{m_name}c"), toe, 2.6, 0xFF5A4C, stab);
        }
    }
    m
}
