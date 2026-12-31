//! Telas y correas: la bufanda de ninja, el haori de llamas y el arnés de kunáis.

use super::cut::over;
use super::*;
use crate::craft::P2;

const NIGHT_CLOTH: Ramp = Ramp([0x0A0A0F, 0x14141C, 0x20212C, 0x31323F, 0x4A4B5C, 0x7A7C92]);
const IVORY: Ramp = Ramp([0x6E6250, 0x9C8F78, 0xC6B99E, 0xE2D8C0, 0xF3ECDA, 0xFFFDF6]);
const KUNAI: Ramp = Ramp([0x0F1217, 0x1E232C, 0x363E4B, 0x5B667A, 0x9CA9BE, 0xF0F5FC]);

/// Tela: pliegues en diagonal y grano. `d`, a lo largo; `v`, a lo ancho.
fn folds(r: Ramp, base: f32, d: f32, v: f32, seed: u32) -> Rgba {
    let fold = (d * 1.15 + v * 1.9 + cloud(d * 0.3, v * 0.6, seed) * 5.0).sin();
    r.at(base + fold * 0.12 + if fold > 0.86 { 0.1 } else { 0.0 } + (chance((d * 4.0) as i32, (v * 4.0) as i32, seed) - 0.5) * 0.07)
}

// --- bufanda ---

/// Las dos vueltas: a qué altura va cada una, media altura, y medio ancho y medio fondo. La
/// de abajo se mete bajo la barbilla y la de arriba la roza.
const WRAPS: [(f32, f32, P2); 2] = [(23.05, 1.1, [4.75, 3.8]), (24.5, 0.9, [4.95, 4.95])];
/// La vuelta en la que cae un punto: cuál es, a qué altura de ella, de −1 a 1, y su pliegue.
fn wrapped([x, y, z]: V3) -> Option<(usize, f32, f32)> {
    let front = (-z / 4.0).clamp(0.0, 1.0);
    [1usize, 0].into_iter().find_map(|i| {
        let (at, half, [wide, deep]) = WRAPS[i];
        // Cuelgan un poco por delante y cada una cae hacia un lado.
        let v = (y - at + front * 0.5 + x * [0.05, -0.06][i]) / half;
        if v.abs() > 1.0 {
            return None;
        }
        let d = x.atan2(-z) * 4.6;
        let fold = (d * 0.5 + v * 2.4 + cloud(d * 0.3, v, 4 + i as u32 * 5) * 4.0).sin();
        let grow = if v.abs() > 0.76 { -0.25 } else if fold > 0.4 { 0.25 } else { 0.0 };
        // De esquinas apenas redondas: así no asoman las de la cabeza.
        let r = (x.abs() / (wide + grow)).powi(12) + (z.abs() / (deep + grow)).powi(12);
        (r <= 1.0).then_some((i, v, fold))
    })
}
/// El pico que cae sobre el pecho: lo que falta para salirse de él.
fn tip([x, y, z]: V3) -> Option<f32> {
    let t = (22.7 - y) / 4.3;
    let wide = 3.3 * (1.0 - t).clamp(0.0, 1.0).powf(0.72);
    let fold = if (y * 1.3 + x.abs() * 1.1).sin() > 0.5 { 0.25 } else { 0.0 };
    (t > 0.0 && x.abs() < wide && (-2.76 - fold..-2.2).contains(&z)).then_some(wide - x.abs())
}

/// Bufanda ninja: dos vueltas ceñidas al cuello, su pico en el pecho y dos colas largas que
/// vuelan al correr. A ratos se levanta el viento, las colas se alzan como dos alas y les
/// arden las puntas.
pub fn scarf() -> Model {
    let mut m = base("torso-scarf", 5.8);
    let c = C.turn();
    m.before.push(C.set(0, keys(&c, &[(0.03, 0.0), (0.18, 1.0), (0.66, 0.92), (0.94, 0.0)]) * C.now()));
    m.before.push(C.set(1, keys(&c, &[(0.1, 0.0), (0.38, 1.3), (0.72, 1.3), (0.9, 0.0)]) * C.now()));
    let tail = Hang { links: 7, rest: 9.0, run: 64.0, fall: 4.4, swim: 4.0, low: 6.0, force: 70.0, brake: 7.5, quick: 14.0, wave: 1.1, aside: 1.9 };
    m.before.extend(C.hang(tail, [own(0) * 62.0, own(0) * sin(life() * 300.0) * 10.0]));
    // Las dos vueltas y el pico, tallados con sus pliegues.
    let b = m.bone("lexCuello", "lexTorso", [0.0, 23.4, 0.0]);
    b.rotates(thump(0) * 0.8 + sin(life() * 74.0) * 0.3, "", "").scales(1.0 + armored() * 0.13);
    let inside = |[x, y, z]: V3| y < 24.0 && x.abs() < 4.2 && z.abs() < 2.2;
    voxels(b, [[-5.5, 18.0, -5.5], [5.5, 26.0, 5.5]], 0.25, move |p| if inside(p) { Bit::Core } else if wrapped(p).is_some() || tip(p).is_some() { Bit::Full } else { Bit::Air }, |p, _| {
        let grain = (chance((p[0] * 4.0) as i32, (p[1] * 4.0) as i32, 3) - 0.5) * 0.07;
        match (wrapped(p), tip(p)) {
            (Some((i, v, fold)), _) => SILK.at([0.4, 0.5][i] + grain + if v.abs() > 0.8 { 0.2 } else { fold * 0.12 }),
            (_, Some(edge)) => SILK.at(grain + if edge < 0.36 { 0.68 } else { 0.42 + (p[1] * 1.3 + p[0].abs() * 1.1).sin() * 0.1 }),
            _ => SILK.at(0.3),
        }
    });
    // El nudo, a un lado de la nuca.
    let knot = [2.2, 23.7, 5.1];
    let b = m.bone("lexNudo", "lexTorso", knot);
    b.block(knot, [1.9, 1.9, 1.0], &felt(SILK, 0.5, 3)).block(plus(knot, [0.0, 0.0, 0.3]), [1.0, 2.1, 0.8], &felt(SILK, 0.62, 5));
    let links = 7usize;
    let long = 2.2;
    for (n, (side, wide)) in [(1.0f32, 2.3f32), (-1.0, 1.9)].into_iter().enumerate() {
        let from = plus(knot, [side * 0.5, -0.5, 0.3]);
        let name = format!("lexCola{n}x");
        let end = links as f32 * long - n as f32 * 0.0;
        let paint = brush(move |s| {
            let (x, d) = (s.at[0] - from[0], from[1] - s.at[1]);
            // Deshilachada al final, con tres rayas y un aro claros cerca de la punta.
            let torn = end - chance((x * 4.0).floor() as i32, 3, 7 + n as u32) * 1.8;
            if d > torn { return CLEAR; }
            let stripe = [end - 3.0, end - 3.9, end - 4.8].iter().any(|v| (d - v).abs() < 0.17);
            if stripe { IVORY.at(0.8) } else if s.x == 0 || s.x == s.w - 1 { SILK.at(0.62) } else { folds(SILK, 0.44 - d / end * 0.1, d, x, 11 + n as u32) }
        });
        strip(&mut m, &name, "lexNudo", from, links, long, move |t| wide * (1.0 - t * 0.12), move |i| {
            let [x, z] = C.link(i);
            let f = i as f32;
            [x + sin(life() * 118.0 - f * 52.0 + n as f32 * 130.0) * (1.6 + min(pace(), 1.2) * 1.6), sin(life() * 73.0 - f * 40.0 + n as f32 * 90.0) * 2.4, z + if i == 0 { side * (5.0 + own(0) * 26.0) } else { M::N(side * 0.6) }]
        }, &paint);
        // Las brasas, que suben desde la punta.
        for i in 2..links {
            let f = i as f32;
            let p = plus(from, [0.0, -f * long, 0.0]);
            let me = format!("{name}{i}");
            let b = m.bone(&format!("{me}b"), &me, p);
            b.scales(shown(below((links as f32 - f) * 0.2 - 0.12, own(1))));
            let w = wide * (1.0 - (f + 0.5) / links as f32 * 0.12) + 0.06;
            b.cube([p[0] - w / 2.0, p[1] - long - 0.12, p[2] - 0.2], [w, long + 0.24, 0.4], &brush(move |s| {
                let (x, d) = (s.at[0] - from[0], from[1] - s.at[1]);
                let torn = end - chance((x * 4.0).floor() as i32, 3, 7 + n as u32) * 1.8;
                if d > torn { return CLEAR; }
                let near = 1.0 - (torn - d) / (end * 0.72);
                let boil = |t: f32| cloud(x * 1.1 + 3.0, d * 0.7 + t * 3.0, 5 + n as u32);
                let hot = boil(s.time) * (1.0 - s.time) + boil(s.time - 1.0) * s.time;
                let edge = (1.0 - x.abs() / (w / 2.0)) * 0.5;
                let v = near * 0.9 + hot * 0.7 - edge;
                if v > 0.62 { EMBER.glow((0.3 + v * 0.55).min(1.0)) } else { CLEAR }
            }));
        }
        let last = format!("{name}{}", links - 1);
        sparks(&mut m, &format!("lexChispa{n}x"), &last, plus(from, [0.0, -end + 0.6, 0.0]), 5, 5.5, 0.42, [EMBER.glow(0.96), EMBER.glow(0.6)], own(1));
    }
    m
}

// --- haori ---

/// «Llama», para la espalda.
const FLAME_SIGN: [&str; 11] = [".....#.....", "..#..#..#..", "..#..#.#...", "....#.#....", "..##...##..", ".....#.....", "..#..#..#..", ".#...#.#...", "....#.#....", "...#...#...", ".##.....##."];

/// Hasta dónde sube la llama del bajo, según por dónde de la tela. `more`: lo que sube de más.
fn tongue(u: f32, more: f32, time: f32) -> f32 {
    let w = |f: f32, from: f32| (u * f + from).sin();
    let sharp = |v: f32| 1.0 - v.abs();
    let sway = (time * TAU + u * 1.3).sin() * 0.32 * more;
    2.0 + sharp(w(0.83, 0.4 + sway)) * 2.6 + sharp(w(1.57, 2.0 - sway)) * 1.3 + more * (1.4 + sharp(w(1.21, time * TAU)) * 1.5)
}
/// El color de la tela a la altura `h` sobre el bajo.
fn blazing(u: f32, h: f32, seed: u32) -> Rgba {
    let top = tongue(u, 0.0, 0.0);
    let t = h / top;
    if t < 0.4 {
        rgb(0xFFC43A)
    } else if t < 0.62 {
        rgb(0xF98A1E)
    } else if t < 0.84 {
        rgb(0xDF4416)
    } else if t < 1.0 {
        rgb(0x9A1C12)
    } else {
        folds(NIGHT_CLOTH, 0.42, h * 0.5, u * 0.8, seed)
    }
}
/// Lo mismo, ardiendo de verdad: solo la llama, más alta y viva.
fn alight(u: f32, h: f32, time: f32) -> Rgba {
    let top = tongue(u, 1.0, time);
    let lick = |t: f32| cloud(u * 1.2 + 5.0, h * 0.8 - t * 3.0, 6);
    let hole = lick(time) * (1.0 - time) + lick(time - 1.0) * time;
    let t = h / top;
    if t > 1.0 || (t > 0.45 && hole > 0.62) { CLEAR } else { EMBER.glow(1.0 - t * 0.62 + (hole - 0.5) * 0.16) }
}

/// Haori de llamas: abrigo negro abierto con el bajo y las mangas en llamas. Los faldones
/// van con las piernas; a ratos el fuego del dibujo se enciende de verdad y sube por la
/// tela.
pub fn haori() -> Model {
    let mut m = base("torso-haori", 6.2);
    let c = C.turn();
    m.before.push(C.set(0, keys(&c, &[(0.03, 0.0), (0.22, 1.0), (0.72, 1.0), (0.95, 0.0)]) * C.now()));
    let coat = Hang { links: 2, rest: 3.0, run: 26.0, fall: 3.2, swim: 6.0, low: 9.0, force: 80.0, brake: 8.0, quick: 12.0, wave: 0.8, aside: 1.0 };
    m.before.extend(C.hang(coat, [own(0) * 16.0, M::N(0.0)]));
    let (hem, waist) = (4.4, 12.8);
    let ivory = brush(|s| IVORY.at(0.62 + daylight(s.face) + if s.x == 0 { 0.16 } else { 0.0 } + if s.y % 5 == 0 { -0.12 } else { 0.0 }));
    // Una tabla de tela en la cara `z` (o en el costado, si `across` es 2).
    let cloth = move |across: usize, from: f32, sign: bool| {
        brush(move |s| {
            let (u, h) = (s.at[across] + from, s.at[1] - hem);
            if sign && s.face == Face::South {
                let (i, j) = ((5.5 - u * 2.0).floor(), (5.5 - (s.at[1] - 18.6) * 2.0).floor());
                let r = u.hypot(s.at[1] - 18.6);
                if i >= 0.0 && j >= 0.0 && FLAME_SIGN.get(j as usize).and_then(|l| l.as_bytes().get(i as usize)) == Some(&b'#') {
                    return rgb(0xF98A1E);
                }
                if (3.55..3.95).contains(&r) { return rgb(0xDF4416); }
            }
            blazing(u, h, 5)
        })
    };
    let fire = move |across: usize, from: f32| brush(move |s| if s.face.side() { alight(s.at[across] + from, s.at[1] - hem, s.time) } else { CLEAR });
    // El cuerpo del abrigo.
    let b = m.bone("lexAbrigo", "lexTorso", [0.0, waist, 0.0]);
    b.motion.scale = [over(5.15, 5.35), over(11.3, 12.5), over(3.55, 3.75)];
    for k in [1.0f32, -1.0] {
        b.cube([k * 3.15 - 1.75, waist, -3.35], [3.5, 11.3, 0.4], &cloth(0, 20.0, false));
        b.cube([k * 4.95 - 0.2, waist, -3.1], [0.4, 10.9, 6.2], &cloth(2, 9.0, false));
        // La solapa clara, del cuello al bajo.
        b.cube([k * 1.35 - 0.45, waist, -3.55], [0.9, 11.4, 0.5], &ivory);
        b.cube([k * 3.2 - 1.7, 23.7, -3.35], [3.4, 0.4, 6.7], &cloth(0, 20.0, false));
    }
    hoop(b, [0.0, 24.1, 0.3], [4.9, 0.0, 0.0], [0.0, 0.0, 4.7], 10, [0.02, 0.48], [1.7, 0.6], |a| IVORY.at(0.6 + daylight(a.spot.face)));
    let b = m.bone("lexEspalda", "lexAbrigo", [0.0, 24.0, 3.1]);
    b.scales(caped(0.001, 1.0));
    b.cube([-4.9, waist, 2.95], [9.8, 11.3, 0.4], &cloth(0, 0.0, true));
    // Los faldones: dos delante, uno a cada lado y tres atrás.
    let flap = |m: &mut Model, name: String, parent: &str, hinge: V3, size: [f32; 2], across: usize, from: f32, turn: [M; 3]| {
        let [x, y, z] = turn;
        let b = m.bone(&name, parent, hinge);
        b.rotates(x, y, z);
        let tall = hinge[1] - hem + 0.15;
        let thick = 0.4;
        let full = if across == 0 { [size[0], tall, thick] } else { [thick, tall, size[0]] };
        b.cube([hinge[0] - full[0] / 2.0, hem, hinge[2] - full[2] / 2.0], full, &cloth(across, from, false));
        // El fuego crece desde el bajo.
        let low = [hinge[0], hem, hinge[2]];
        let b = m.bone(&format!("{name}Arde"), &name, low);
        b.motion.scale = [shown(below(0.02, own(0))).to_string(), grown(own(0) * (1.0 + sin(life() * 260.0 + from * 40.0) * 0.06)).to_string(), "1".into()];
        let full = if across == 0 { [size[0], tall, thick + 0.14] } else { [thick + 0.14, tall, size[0]] };
        b.cube([hinge[0] - full[0] / 2.0, hem - 0.05, hinge[2] - full[2] / 2.0], full, &fire(across, from));
    };
    for (k, side) in SIDES {
        flap(&mut m, format!("lexFaldon{side}"), "lexAbrigo", at(k, 3.15, waist, -3.15), [3.5, 0.0], 0, 20.0, [min(leg(k) * 0.9, 0.0) - 1.5 - own(0) * 9.0 + low() * -22.0 - kick(1) * 8.0 + sin(life() * 67.0 + k * 50.0) * 1.2, M::N(0.0), (sin(life() * 53.0 + k * 40.0) * 1.0 + 1.5 + own(0) * 6.0) * -k]);
        flap(&mut m, format!("lexCostado{side}"), "lexAbrigo", at(k, 4.95, waist, 0.0), [6.2, 0.0], 2, 9.0, [M::N(0.0), M::N(0.0), (3.0 + abs(leg(k)) * 0.16 + own(0) * 11.0 + kick(1) * 8.0 + sin(life() * 61.0) * 1.0) * -k]);
        // La solapa sigue por el faldón.
        let b = of(&mut m, &format!("lexFaldon{side}"));
        b.cube([k * 1.35 - 0.45, hem, -3.55], [0.9, waist - hem, 0.5], &ivory);
        // Las mangas, anchas, con su fuego.
        let arm = format!("lexHombro{side}");
        let (o, cuff) = (at(k, 6.35, 19.0, 0.0), 13.4);
        let sleeve = move |wide: f32| {
            brush(move |s| {
                let u = match s.face { Face::East | Face::West => s.at[2] + 40.0, _ => s.at[0] };
                if s.face == Face::Down { NIGHT_CLOTH.at(0.02) } else { blazing(u * 1.1 + wide * 0.0, (s.at[1] - cuff) * 1.25, 8) }
            })
        };
        let b = m.bone(&format!("lexManga{side}"), &arm, at(k, 6.0, 18.8, 0.0));
        b.motion.scale = [over(5.3, 6.4), over(5.4, 6.5), over(5.6, 6.4)];
        b.block([o[0], 21.4, 0.0], [5.3, 5.6, 5.6], &sleeve(5.3));
        let b = m.bone(&format!("lexPuno{side}"), &format!("lexManga{side}"), at(k, 6.35, 18.8, 0.0));
        b.rotates(min(pace(), 1.2) * 4.0 - hit() * 6.0 + sin(life() * 71.0 + k * 40.0) * 0.8, "", (own(0) * 3.0 + kick(1) * 5.0) * -k);
        b.motion.scale[1] = over(6.5, 5.4);
        b.block([o[0] + k * 0.1, (cuff + 18.9) / 2.0, 0.2], [5.9, 18.9 - cuff, 6.4], &sleeve(5.9));
        let b = m.bone(&format!("lexMangaArde{side}"), &format!("lexPuno{side}"), at(k, 6.45, cuff, 0.2));
        b.motion.scale = [shown(below(0.02, own(0))).to_string(), grown(own(0)).to_string(), "1".into()];
        b.block([o[0] + k * 0.1, cuff + 4.0, 0.2], [6.04, 8.0, 6.54], &brush(move |s| {
            let u = match s.face { Face::East | Face::West => s.at[2] + 40.0, _ => s.at[0] };
            if s.face.side() { alight(u * 1.1, (s.at[1] - cuff) * 1.25, s.time) } else { CLEAR }
        })).only(&[Face::North, Face::South, Face::East, Face::West]);
        sparks(&mut m, &format!("lexAscua{side}"), &arm, at(k, 7.4, 13.6, 0.0), 4, 9.0, 0.42, [EMBER.glow(0.96), EMBER.glow(0.6)], own(0));
    }
    for i in 0..3 {
        let x = (i as f32 - 1.0) * 3.27;
        let [swing, side] = C.link(0);
        let lag = C.var("a1") - C.var("a0");
        flap(&mut m, format!("lexAtras{i}"), "lexEspalda", [x, waist, 3.15], [3.3, 0.0], 0, 0.0, [swing + lag * (i as f32 * 0.3) + max(leg(if i == 0 { -1.0 } else { 1.0 }), 0.0) * if i == 1 { 0.3 } else { 0.55 } + sin(life() * 97.0 - i as f32 * 60.0) * (1.4 + min(pace(), 1.2) * 2.4), M::N(0.0), side * 0.5 - (i as f32 - 1.0) * (2.0 + own(0) * 7.0)]);
    }
    sparks(&mut m, "lexBrasa", "lexTorso", [0.0, 6.0, 4.6], 6, 15.0, 0.44, [EMBER.glow(0.96), EMBER.glow(0.6)], own(0));
    m
}

// --- arnés ---

/// Un kunái que apunta hacia abajo desde `o`, que es donde empieza la hoja.
fn kunai(b: &mut Bone, o: V3, turn: V3) {
    cutout(b, o, turn, [[-0.8, -3.3], [0.8, 0.5]], 0.0, 0.34, FINE, |[x, y], _| {
        let half = if y > -0.7 { (0.5 - y) * 0.6 } else { 0.74 * (1.0 + (y + 0.7) / 2.65).max(0.0) };
        if x.abs() > half { CLEAR } else if x.abs() > half - 0.17 { KUNAI.at(0.98) } else if x.abs() < 0.1 { KUNAI.at(0.2) } else { KUNAI.at(if x < 0.0 { 0.74 } else { 0.48 }) }
    });
    together(b, o, turn, |b| {
        b.block(plus(o, [0.0, 1.35, 0.0]), [0.44, 2.0, 0.44], &brush(|s| if s.y % 3 == 0 { SILK.at(0.3) } else { SILK.at(0.62) }));
    });
    cutout(b, o, turn, [[-0.62, 2.3], [0.62, 3.5]], 0.0, 0.3, FINE, |[x, y], _| {
        let r = x.hypot(y - 2.9);
        if (0.27..0.6).contains(&r) { KUNAI.at(if x < 0.0 { 0.86 } else { 0.56 }) } else { CLEAR }
    });
}

/// Arnés de kunáis: correas cruzadas con cinco kunáis, bombas de humo, un pergamino a la
/// cintura y la funda del muslo. A ratos los kunáis saltan entre humo, se abren en abanico
/// detrás de ti, dan una vuelta y vuelven a sus fundas.
pub fn harness() -> Model {
    let mut m = base("torso-harness", 6.4);
    let c = C.turn();
    // 0: en abanico; 1: la vuelta; 2 y 3: el humo al salir y al volver.
    m.before.push(C.set(0, keys(&c, &[(0.1, 0.0), (0.3, 1.0), (0.74, 1.0), (0.88, 0.0)]) * C.now()));
    m.before.push(C.set(1, rise(&c, 0.34, 0.74) * 360.0));
    m.before.push(C.set(2, clamp((&c - 0.08) * 4.0, 0.0, 1.0) * C.now()));
    m.before.push(C.set(3, clamp((&c - 0.84) * 6.0, 0.0, 1.0) * C.now()));
    let strap = brush(|s| {
        let stitch = (s.x == 0 || s.x == s.w - 1) && s.y % 3 != 0;
        LEATHER.at(0.34 + daylight(s.face) + if stitch { 0.36 } else { 0.0 } + (chance(s.x, s.y, 3) - 0.5) * 0.12)
    });
    let metal = plate_metal(KUNAI, 0.66, 3);
    // Las correas, delante y detrás, con su argolla.
    let b = m.bone("lexArnes", "lexTorso", [0.0, 18.8, 0.0]);
    b.motion.scale = [over(4.45, 5.2), over(5.6, 6.5), over(2.72, 3.5)];
    for (k, _) in SIDES {
        let z = if k > 0.0 { -2.75 } else { -2.6 };
        beam(b, at(k, 3.7, 24.1, z), at(k, -4.3, 13.2, z), BACK, [if k > 0.0 { 1.9 } else { 1.4 }, 0.45], 0.0, &strap);
        beam(b, at(k, 3.7, 24.1, 2.45), at(k, -4.3, 13.2, 2.45), BACK, [1.4, 0.4], 0.0, &strap);
        b.cube([k * 3.7 - 0.8, 23.95, -2.7], [1.6, 0.45, 5.4], &strap);
    }
    b.cube([-4.45, 11.9, -2.7], [8.9, 1.7, 5.4], &strap).block([0.0, 12.75, -2.85], [2.3, 1.9, 0.5], &metal).block([0.0, 12.75, -3.1], [1.3, 0.9, 0.3], &solid(KUNAI, 0.2, 3));
    // Los kunáis, en diagonal sobre la correa ancha.
    let hub = [0.0, 19.0, 6.0];
    for i in 0..5 {
        let f = i as f32;
        let t = 0.17 + f * 0.165;
        let o = plus(between([3.7, 24.1, -3.25], [-4.3, 13.2, -3.25], t), [0.2, 0.3, 0.0]);
        // Su funda.
        let b = of(&mut m, "lexArnes");
        b.block(plus(o, [0.35, -1.2, 0.15]), [1.5, 1.9, 0.5], &solid(LEATHER, 0.5, 3 + i)).spun(o, [0.0, 0.0, -16.0]);
        // En el abanico: de un hombro al otro, con la punta hacia fuera.
        let th = -84.0 + f * 42.0;
        let way = own(1) + th;
        let there = [sin(&way) * 9.6 + (hub[0] - o[0]), cos(&way) * 9.6 + (hub[1] - o[1]), M::N(hub[2] - o[2])];
        let me = format!("lexKunai{i}");
        let b = m.bone(&me, "lexTorso", o);
        // Pasa por encima del hombro, no a través de ti.
        let e = own(0);
        let over = &e * (1.0 - &e) * 4.0;
        let [x, y, z] = there.map(|v| v * &e);
        // En su sitio, sigue a la correa cuando se ensancha.
        let rest = |v: f32| armored() * (1.0 - own(0)) * v;
        b.moves(x + &over * ((f - 2.0) * -2.4) + rest(o[0] * 0.168), y + &over * 10.0 + rest((o[1] - 18.8) * 0.16), z - &over * 4.0 + rest(o[2] * 0.287));
        b.rotates("", "", -16.0 * (1.0 - own(0)) + own(0) * (196.0 + own(1) + th) + sin(life() * 80.0 + f * 60.0) * 1.6).scales(1.0 + own(0) * 0.45);
        kunai(b, o, [0.0; 3]);
        glint(&mut m, &format!("lexFilo{i}"), &me, plus(o, [0.0, -2.8, -0.4]), 3.4, 0xF0F5FC, arc(&c, 0.26 + f * 0.03, 0.31 + f * 0.03, 0.33 + f * 0.03, 0.42 + f * 0.03) * C.now());
    }
    // Las estelas de la vuelta.
    let b = m.bone("lexCorro", "lexTorso", hub);
    b.rotates("", "", own(1));
    trailing(&mut m, "lexEstela", "lexCorro", hub, [9.4, 14.8], &[174.0, 132.0, 90.0, 48.0, 6.0], 40.0, KUNAI, arc(&c, 0.38, 0.46, 0.64, 0.73) * C.now());
    // Humo al salir y al volver.
    for (n, i) in [2usize, 3].into_iter().enumerate() {
        burst(&mut m, &format!("lexHumo{n}x"), "lexTorso", [0.0, 18.8, -4.6], 10, 6.5, 1.7, [rgb(0xC4C6CC), rgb(0x8C9099)], own(i));
    }
    // Bombas de humo en la cadera izquierda y el pergamino, detrás.
    let b = of(&mut m, "lexArnes");
    for (n, z) in [-1.6f32, 0.2, 2.0].into_iter().enumerate() {
        let o = [5.3, 12.2, z];
        for size in [[1.7f32, 1.2, 1.2], [1.2, 1.7, 1.2], [1.2, 1.2, 1.7]] {
            b.block(o, size, &solid(NIGHT_CLOTH, 0.5 + n as f32 * 0.05, 3));
        }
        b.block(plus(o, [0.0, 1.0, 0.0]), [0.3, 0.7, 0.3], &solid(SILK, 0.62, 3)).block(plus(o, [0.86, 0.0, 0.0]), [0.06, 0.6, 0.6], &plain(SILK.at(0.62)));
    }
    let b = m.bone("lexRollo", "lexArnes", [0.0, 12.9, 3.7]);
    b.scales(caped(0.001, 1.0)).rotates("", "", 4.0 + step(0.0) * go() * 2.0);
    b.block([0.0, 12.9, 3.7], [6.4, 1.7, 1.7], &felt(IVORY, 0.56, 3)).block([0.0, 12.9, 3.7], [1.6, 1.9, 1.9], &felt(SILK, 0.5, 3)).block([0.0, 12.9, 3.7], [7.6, 0.8, 0.8], &solid(LACQUER, 0.6, 3));
    // La funda del muslo, con vendas y dos mangos.
    let b = m.bone("lexMuslo", "rightLeg", [-1.9, 12.0, 0.0]);
    for (n, y) in [9.2f32, 7.4].into_iter().enumerate() {
        b.block([-2.0, y, 0.0], [4.5, 0.8, 4.6], &brush(move |s| IVORY.at(0.5 + daylight(s.face) + if (s.x + s.y * 3 + n as i32) % 7 == 0 { -0.24 } else { 0.0 })));
    }
    b.block([-4.6, 8.0, -0.3], [0.9, 3.4, 2.4], &solid(NIGHT_CLOTH, 0.56, 4)).block([-4.75, 9.4, -0.3], [0.9, 0.7, 2.6], &solid(NIGHT_CLOTH, 0.76, 4));
    for z in [-0.9f32, 0.3] {
        b.block([-4.6, 10.4, z], [0.42, 1.5, 0.42], &brush(|s| SILK.at(if s.y % 3 == 0 { 0.3 } else { 0.62 }))).block([-4.6, 11.4, z], [0.3, 0.9, 0.9], &metal);
    }
    m
}
