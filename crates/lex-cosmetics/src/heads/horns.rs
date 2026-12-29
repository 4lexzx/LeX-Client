//! Cuernos.

use super::*;

/// El hueso de un cuerno, con lo que se mueve con los pasos y los golpes.
fn horn_bone<'a>(m: &'a mut Model, name: &str, k: f32, at: V3, more: [M; 3]) -> &'a mut Bone {
    let [x, y, z] = more;
    let b = m.bone(name, "lexCabeza", at);
    // Rígidos, pero vivos: respiran, y vibran al aterrizar y al pegar.
    let shake = (thump(0) + hit() * 0.4) * buzz(2300.0, k * 60.0);
    b.rotates(sin(life() * 80.0) * 0.7 + &shake * 1.8 - pace() * 2.0 + x, y, (sin(life() * 80.0 + 40.0) * 0.8 + &shake * 1.4 + kick(1) * 3.0) * k + z);
    b
}

/// Demonio: cortos, gruesos y curvos. Crecen al rojo vivo.
pub fn demon() -> Model {
    let mut m = base("head-horns", 4.6);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.05, 0.3, 0.72, 0.95) * C.now()));
    let k_paint = Keratin { body: INK, tip: Ramp([0x3A0A08, 0x6B100B, 0xA31C10, 0xDB3A18, 0xFF7430, 0xFFC27A]), turn: 0.62, rings: 0.95, deep: 1.0, seed: 4 };
    for (k, side) in SIDES {
        let line = curve(&flips(&[[2.3, 30.9, -2.0], [3.3, 32.7, -3.0], [4.9, 34.6, -3.5], [5.1, 36.9, -2.9], [3.7, 38.9, -1.8]], k), 9);
        let size = |t: f32| [3.0 * (1.0 - t * 0.87), 2.8 * (1.0 - t * 0.86)];
        let name = format!("lexCuerno{side}");
        let b = horn_bone(&mut m, &name, k, [k * 2.6, 31.8, -2.3], [own(0) * (buzz(2700.0, 0.0) * 1.3 - 5.0), M::N(0.0), own(0) * (k * 7.0)]);
        b.scales(1.0 + own(0) * 0.42 + kick(0) * 0.1);
        limb(b, &line, BACK, size, move |a| if a.t > 0.95 { EMBER.glow(0.9) } else if a.t < 0.6 && cracked(a, 21, 0.05) { rgb(0x4E100C) } else { k_paint.at(a) });
        climbing(&mut m, &format!("lexCuernoLuz{side}"), &name, &line, 5, size, |t| below(t * 0.8 + 0.08, own(0)), move |a| if a.t > 0.62 || cracked(a, 21, 0.085) { EMBER.glow(0.35 + a.t * 0.6 + (a.v.abs() * -0.15)) } else { CLEAR });
        sparks(&mut m, &format!("lexAscua{side}"), &name, line[9], 3, 4.2, 0.42, [lit(0xFF7A2A), lit(0xFFC46A)], 0.55 + own(0) * 0.9 + pace() * 0.3);
    }
    m
}

/// End: largos y en lira. Desaparecen y aparecen en otra postura.
pub fn ender() -> Model {
    let mut m = base("head-hornsend", 5.4);
    let c = C.turn();
    // Cuánto faltan, y en qué postura: 1 echados atrás, 2 abiertos a los lados.
    let gone = |a: f32| arc(&c, a - 0.05, a - 0.005, a + 0.005, a + 0.05);
    m.before.push(C.set(0, max(max(gone(0.12), gone(0.44)), gone(0.78)) * C.now()));
    m.before.push(C.set(1, pick(below(C.now(), 0.5), 0.0, pick(below(&c, 0.12), 0.0, pick(below(&c, 0.44), 1.0, pick(below(&c, 0.78), 2.0, 0.0))))));
    let puff = |a: f32| clamp((&c - a) * 7.0, 0.0, 1.0) * C.now();
    m.before.push(C.set(2, pick(below(&c, 0.12), 0.0, pick(below(&c, 0.44), puff(0.12), pick(below(&c, 0.78), puff(0.44), puff(0.78))))));
    let skin = Keratin { body: VOID, tip: Ramp([0x3A1A6B, 0x5A2A9E, 0x8440D8, 0xB566FF, 0xDDA6FF, 0xF9E8FF]), turn: 0.74, rings: 0.6, deep: 0.5, seed: 11 };
    let (back, open) = (pick(equal(own(1), 1.0), 1.0, 0.0), pick(equal(own(1), 2.0), 1.0, 0.0));
    for (k, side) in SIDES {
        let line = curve(&flips(&[[2.9, 30.7, -0.4], [5.1, 32.2, -0.6], [7.0, 34.9, 0.2], [7.1, 38.1, 1.4], [5.7, 41.2, 2.2]], k), 10);
        let size = |t: f32| [2.5 * (1.0 - t * 0.84), 2.5 * (1.0 - t * 0.84)];
        let name = format!("lexCuerno{side}");
        let b = horn_bone(&mut m, &name, k, [k * 3.2, 31.4, -0.4], [&back * -58.0, M::N(0.0), (&open * 52.0 + &back * 8.0) * k]);
        b.scales(1.0 - own(0) * 0.98 + kick(0) * 0.08);
        limb(b, &line, BACK, size, move |a| if a.t > 0.12 && a.t < 0.8 && cracked(a, 33, 0.045) { lit(0xB45CFF) } else if a.t > 0.94 { lit(0xF2C8FF) } else { skin.at(a) });
        burst(&mut m, &format!("lexHumo{side}"), "lexCabeza", [k * 5.2, 35.0, 0.4], 9, 5.2, 0.7, [lit(0xB45CFF), rgb(0x1E1534)], own(2));
    }
    // Partículas del End, dando vueltas despacio.
    for i in 0..4 {
        let f = i as f32;
        let b = m.bone(&format!("lexOrbita{i}"), "lexCabeza", [0.0, 32.0, 0.0]);
        b.rotates(sin(life() * 50.0 + f * 90.0) * 9.0, life() * (64.0 + f * 9.0) + f * 90.0, "");
        b.block([7.6, 34.0 + f * 1.3, 0.0], [0.6; 3], &plain([lit(0xC77DFF), lit(0x7A3BD6)][i % 2])).spun([7.6, 34.0 + f * 1.3, 0.0], [40.0, 30.0, 45.0]);
    }
    m
}

/// Carnero: dos caracolas a los lados. Embisten dos veces.
pub fn ram() -> Model {
    let mut m = base("head-ram", 4.2);
    let c = C.turn();
    // Coge impulso y embiste: 1 es el choque.
    m.before.push(C.set(0, keys(&c, &[(0.0, 0.0), (0.2, -0.75), (0.27, 1.0), (0.45, 0.0), (0.58, -0.75), (0.65, 1.0), (0.9, 0.0)]) * C.now()));
    m.before.push(C.set(1, pick(below(&c, 0.27), 0.0, pick(below(&c, 0.65), clamp((&c - 0.27) * 4.4, 0.0, 1.0), clamp((&c - 0.65) * 4.4, 0.0, 1.0))) * C.now()));
    of(&mut m, "lexCabeza").rotates(own(0) * 24.0, "", "").moves("", max(own(0), 0.0) * -1.0, own(0) * -3.4);
    let skin = Keratin { body: RAMHORN, tip: PALE, turn: 0.86, rings: 0.92, deep: 1.35, seed: 8 };
    for (k, side) in SIDES {
        let line: Vec<V3> = (0..=17)
            .map(|i| {
                let t = i as f32 / 17.0;
                let r = [(0.0, 2.9), (0.2, 4.3), (0.42, 4.2), (0.68, 3.1), (0.88, 2.1), (1.0, 1.7)];
                let j = r.iter().rposition(|p| p.0 <= t).unwrap_or(0).min(r.len() - 2);
                let r = r[j].1 + (r[j + 1].1 - r[j].1) * (t - r[j].0) / (r[j + 1].0 - r[j].0);
                let (s, co) = (122.0 - 452.0 * t).to_radians().sin_cos();
                [k * (3.4 + 4.6 * t.powf(0.8)), 29.2 + s * r, 1.0 + co * r]
            })
            .collect();
        let size = |t: f32| [3.2 * (1.0 - t * 0.78), 3.3 * (1.0 - t * 0.78)];
        let b = horn_bone(&mut m, &format!("lexCuerno{side}"), k, [k * 3.6, 31.0, 0.0], [M::N(0.0), M::N(0.0), M::N(0.0)]);
        limb(b, &line, [k, 0.0, 0.0], size, move |a| skin.at(a));
    }
    // El golpe: una onda delante de la frente.
    wave_ring(&mut m, "lexOnda", "lexCabeza", [0.0, 31.5, -7.5], [[8.5, 0.0, 0.0], [0.0, 8.5, 0.0]], 0.5, PALE, own(1) * (1.0 - own(1)) * 4.0 * (0.25 + own(1) * 0.75));
    burst(&mut m, "lexPolvo", "lexCabeza", [0.0, 31.5, -7.0], 10, 7.0, 0.7, [rgb(0xE2D5B8), rgb(0x9A8B72)], own(1));
    m
}

/// Dragón: dos cuernos hacia atrás, otros menores y una cresta que se eriza.
pub fn dragon() -> Model {
    let mut m = base("head-dragonhorns", 5.0);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.04, 0.2, 0.76, 0.96) * C.now()));
    let skin = Keratin { body: HIDE, tip: PALE, turn: 0.52, rings: 0.75, deep: 0.9, seed: 15 };
    let angry = buzz(2500.0, 0.0) * own(0);
    for (k, side) in SIDES {
        for (n, (points, n_seg, thick, open)) in [
            (vec![[2.5, 30.9, 0.4], [3.7, 33.5, 1.4], [5.0, 35.3, 4.2], [5.7, 35.9, 7.8], [5.4, 37.2, 11.0], [4.7, 39.2, 13.0]], 11, 2.9, 1.0),
            (vec![[3.6, 29.6, 1.4], [5.5, 30.7, 3.0], [6.9, 31.0, 5.8], [7.0, 32.2, 8.6]], 6, 1.9, 1.5),
            (vec![[3.7, 26.3, 0.4], [5.4, 26.0, 1.7], [6.4, 26.2, 3.9], [6.6, 27.1, 5.8]], 5, 1.4, 1.9),
        ]
        .into_iter()
        .enumerate()
        {
            let line = curve(&flips(&points, k), n_seg);
            let b = horn_bone(&mut m, &format!("lexCuerno{n}{side}"), k, line[0], [own(0) * (9.0 - n as f32 * 3.0) + &angry * 1.2, own(0) * (k * -11.0 * open) + sin(life() * 70.0 + n as f32 * 50.0) * (k * open), own(0) * (k * 6.0 * open)]);
            limb(b, &line, [0.0, 1.0, 0.0], move |t| [thick * (1.0 - t * 0.85); 2], move |a| skin.at(a));
        }
    }
    // La cresta: una fila de púas con piel entre ellas, de la frente a la nuca.
    let plate = scales(HIDE);
    let spine = |s: f32| -> (V3, f32) {
        // Recorre la coronilla de delante a atrás y baja por la nuca.
        if s < 0.72 { ([0.0, 32.55, -3.6 + s / 0.72 * 7.4], 0.0) } else { ([0.0, 32.3 - (s - 0.72) / 0.28 * 5.0, 4.5], 62.0) }
    };
    of(&mut m, "lexCabeza").cube([-1.5, 32.0, -4.4], [3.0, 0.8, 8.9], &plate).cube([-1.3, 26.8, 3.9], [2.6, 5.4, 0.9], &plate);
    for i in 0..7 {
        let t = i as f32 / 6.0;
        let (at, down) = spine(t);
        let tall = [2.4, 3.3, 3.9, 4.0, 3.6, 3.0, 2.2][i];
        // Se levantan por turnos, de delante a atrás.
        let up = clamp(own(0) * 1.6 - t * 0.6, 0.0, 1.0);
        let b = m.bone(&format!("lexCresta{i}"), "lexCabeza", at).turn([-(46.0 + down * 0.9), 0.0, 0.0]);
        b.rotates(&up * 44.0 + sin(life() * 85.0 - t * 200.0) * 2.2 - pace() * 7.0 + kick(i % 4) * 14.0 + &up * buzz(2300.0, t * 300.0) * 2.0, "", "");
        b.scales(1.0 + &up * 0.5);
        let web = move |p: [f32; 2], _: f32| {
            // Una púa curva y, detrás, piel que la une a la siguiente.
            let h = p[1] / tall;
            let middle = 0.5 - h * h * 1.0;
            let half = 0.55 * (1.0 - h * 0.9);
            if !(0.0..=1.0).contains(&h) {
                CLEAR
            } else if (p[0] - middle).abs() < half {
                skin_tone(h, p[0] - middle)
            } else if p[0] < middle && p[0] > middle - 1.5 * (1.0 - h * 1.5) && h < 0.62 {
                HIDE.at(0.5 - h * 0.35 + (chance((p[1] * 3.0) as i32, i as i32, 6) - 0.5) * 0.2)
            } else {
                CLEAR
            }
        };
        cutout(b, at, [0.0, 90.0, 0.0], [[-2.2, -0.4], [1.6, tall]], 0.0, 0.5, GRAIN, web);
    }
    m
}
fn skin_tone(h: f32, across: f32) -> Rgba {
    let light = if across > 0.12 { 0.14 } else { -0.06 };
    if h > 0.6 { PALE.at(0.3 + h * 0.4 + light) } else { HIDE.at(0.42 + h * 0.4 + light) }
}

/// De punta ardiente: carbón con lava dentro y fuego de verdad en las puntas.
pub fn burning() -> Model {
    let mut m = base("head-hornsfire", 5.0);
    let c = C.turn();
    // Llamarada, apagón y vuelta a prender.
    m.before.push(C.set(0, (keys(&c, &[(0.0, 0.0), (0.12, 1.0), (0.46, 1.25), (0.5, -1.0), (0.78, -1.0), (0.83, 0.9), (0.97, 0.0)])) * C.now()));
    m.before.push(C.set(1, arc(&c, 0.5, 0.54, 0.72, 0.8) * C.now()));
    let skin = Keratin { body: ASH, tip: Ramp([0x5A0F06, 0xA8240A, 0xE84E10, 0xFF8A1F, 0xFFC247, 0xFFF3B0]), turn: 0.8, rings: 0.7, deep: 0.7, seed: 19 };
    for (k, side) in SIDES {
        let line = curve(&flips(&[[2.7, 30.7, -1.4], [4.8, 32.0, -1.9], [6.3, 34.4, -2.4], [6.1, 37.0, -2.8], [5.0, 38.8, -3.0]], k), 9);
        let size = |t: f32| [3.0 * (1.0 - t * 0.7), 2.9 * (1.0 - t * 0.7)];
        let name = format!("lexCuerno{side}");
        let b = horn_bone(&mut m, &name, k, [k * 3.0, 31.4, -1.6], [M::N(0.0), M::N(0.0), M::N(0.0)]);
        limb(b, &line, BACK, size, move |a| {
            let hot = 0.035 + a.t * 0.075 + (a.spot.time * std::f32::consts::TAU + a.d * 0.8).sin() * 0.012;
            if a.t > 0.9 || cracked(a, 41, hot) { FIRE.glow(0.5 + a.t * 0.45) } else { skin.at(a) }
        });
        // El fuego se inclina con la marcha y se estira al caer.
        for (n, (at, wide, tall)) in [(9, 3.0, 5.2), (6, 2.2, 3.4)].into_iter().enumerate() {
            let b = m.bone(&format!("lexLlama{n}{side}"), &name, line[at]);
            b.rotates(min(pace(), 1.2) * -40.0 + sin(life() * 130.0 + k * 50.0) * 4.0, "", trail(2) * 0.9 + sin(life() * 110.0 + n as f32 * 80.0) * 5.0);
            b.motion.scale = {
                let on = grown((1.0 + own(0)) * (1.0 - sea() * 0.75));
                [(&on * 0.75 + 0.25 * &on * &on).to_string(), (&on * (1.0 + clamp(var("f"), 0.0, 12.0) * 0.05 + kick(0) * 0.4)).to_string(), on.to_string()]
            };
            flame(b, minus(line[at], [0.0, 0.5, 0.0]), wide, tall, FIRE, 3 + n as u32 * 4);
        }
        sparks(&mut m, &format!("lexAscua{side}"), &name, line[9], 3, 6.5, 0.4, [lit(0xFF8A1F), lit(0xFFE08A)], 1.0 - own(1));
        sparks(&mut m, &format!("lexHumo{side}"), &name, line[9], 3, 5.0, 0.9, [rgb(0x3A3A3E), rgb(0x55555C)], own(1) * 1.3);
    }
    m
}

/// Hielo: racimos de cristales. Estallan y se vuelven a juntar.
pub fn frozen() -> Model {
    let mut m = base("head-hornsice", 5.2);
    let c = C.turn();
    // Se separan de golpe, flotan y encajan otra vez.
    m.before.push(C.set(0, arc(&c, 0.08, 0.15, 0.68, 0.76) * C.now()));
    m.before.push(C.set(1, clamp((&c - 0.09) * 3.4, 0.0, 1.0) * C.now()));
    let glass = |seed: u32| {
        move |a: &Along| {
            // Facetas: una cara clara, otra oscura y el canto blanco.
            let s = &a.spot;
            let facet = match s.face {
                Face::North => 0.62,
                Face::East => 0.36,
                Face::West => 0.5,
                Face::South => 0.42,
                Face::Up => 0.8,
                Face::Down => 0.2,
            };
            let vein = (chance((a.d * 1.4) as i32, (a.v * 2.0) as i32, seed) - 0.5) * 0.24;
            let edge = if s.x == 0 { 0.3 } else if s.x == s.w - 1 { -0.12 } else { 0.0 };
            let tone = facet + vein + edge + a.t * 0.2;
            if tone > 0.93 { lit(0xF2FDFF) } else { ICE.at(tone) }
        }
    };
    for (k, side) in SIDES {
        let from = [k * 3.2, 31.0, -1.0];
        for (i, (dir, tall, wide)) in [([0.62f32, 1.0, -0.12], 9.6f32, 2.5f32), ([1.0, 0.5, 0.1], 6.0, 1.9), ([0.05, 1.0, -0.42], 5.2, 1.7), ([0.8, 0.9, 0.8], 5.4, 1.7), ([1.0, 0.05, 0.5], 3.4, 1.4)].into_iter().enumerate() {
            let d = unit(flip(dir, k));
            let b = m.bone(&format!("lexCristal{i}{side}"), "lexCabeza", from);
            let f = i as f32;
            let away = own(0) * (3.2 + f * 0.5) + kick(i % 4) * 1.2;
            b.moves(&away * d[0], &away * d[1] + own(0) * sin(life() * 120.0 + f * 80.0) * 0.6, &away * d[2]);
            b.rotates(own(0) * sin(life() * 70.0 + f * 60.0) * 16.0, own(0) * (k * 40.0), "");
            let cuts = [0.0, 0.62, 0.84, 1.0];
            let line: Vec<V3> = cuts.iter().map(|t| plus(from, times(d, tall * t))).collect();
            limb(b, &line, BACK, move |t| if t < 0.6 { [wide, wide] } else if t < 0.84 { [wide * 0.68; 2] } else { [wide * 0.34; 2] }, glass(i as u32 + 3));
        }
        // La base helada.
        let snow = Keratin { body: ICE, tip: ICE, turn: 2.0, rings: 0.0, deep: 0.0, seed: 5 };
        let b = of(&mut m, "lexCabeza");
        limb(b, &[[k * 2.2, 31.8, -1.2], [k * 4.6, 31.9, -0.8]], BACK, |_| [2.6, 3.2], move |a| if a.v < -0.3 { rgb(0xF2FDFF) } else { snow.at(a) });
        burst(&mut m, &format!("lexEsquirla{side}"), "lexCabeza", [k * 5.0, 35.0, -1.2], 9, 7.0, 0.5, [lit(0xDDF6FF), rgb(0x7CC6F4)], own(1));
    }
    // Copos que caen despacio alrededor.
    for i in 0..6 {
        let f = i as f32;
        let x = rest(life() * 0.23 + f / 6.0, 1.0);
        let (s, co) = (f * 1.9).sin_cos();
        let at = [co * 6.6, 37.0, s * 6.0];
        let b = m.bone(&format!("lexCopo{i}"), "lexCabeza", at);
        b.moves(sin(&x * 420.0 + f * 70.0) * 1.0, &x * -11.0, "");
        b.scales(grown(min(&x * 5.0, 1.0) * min((1.0 - &x) * 5.0, 1.0)));
        b.block(at, [0.45; 3], &plain(lit(0xE8FAFF)));
    }
    m
}

/// Rotos: uno entero con su grillete, y del otro quedan trozos flotando que a
/// veces vuelven a su sitio.
pub fn broken() -> Model {
    let mut m = base("head-hornsbroken", 5.6);
    let c = C.turn();
    // Cuánto están juntos los trozos.
    m.before.push(C.set(0, arc(&c, 0.06, 0.34, 0.74, 0.78) * C.now()));
    m.before.push(C.set(1, clamp((&c - 0.75) * 4.5, 0.0, 1.0) * C.now()));
    m.before.extend(C.hang(Hang { links: 4, rest: 0.0, run: 26.0, fall: 2.6, swim: 10.0, low: 0.0, force: 80.0, brake: 5.0, quick: 16.0, wave: 0.5, aside: 1.8 }, [M::N(0.0), M::N(0.0)]));
    let skin = Keratin { body: DUSK, tip: PALE, turn: 0.8, rings: 0.62, deep: 1.0, seed: 27 };
    let points = [[3.0, 30.3, -0.6], [6.0, 30.3, -1.2], [8.6, 31.8, -1.9], [9.6, 34.6, -2.4], [8.9, 37.6, -2.2]];
    let size = |t: f32| [3.3 * (1.0 - t * 0.83), 3.2 * (1.0 - t * 0.83)];
    let soul = |a: &Along| cracked(a, 52, 0.045 + a.t * 0.02);
    for (k, side) in SIDES {
        let line = curve(&flips(&points, k), 10);
        let name = format!("lexCuerno{side}");
        let b = horn_bone(&mut m, &name, k, [k * 3.4, 30.4, -0.8], [M::N(0.0), M::N(0.0), M::N(0.0)]);
        let whole = k < 0.0;
        let upto = if whole { 10 } else { 4 };
        limb(b, &line[..=upto], [0.0, 1.0, 0.0], |t| size(t * upto as f32 / 10.0), move |a| {
            let a = &Along { t: a.t * upto as f32 / 10.0, ..*a };
            if !whole && soul(a) { lit(0x4FE8D8) } else if cracked(a, 60, 0.03) { rgb(0x101013) } else { skin.at(a) }
        });
        if whole {
            // Grillete y tres eslabones que cuelgan.
            let at = line[4];
            let along = unit(minus(line[5], line[3]));
            let iron = solid(STEEL, 0.45, 3);
            let b = of(&mut m, &name);
            for (o, w, thick) in [(-0.6, 3.0, 0.3), (0.0, 2.75, 0.45), (0.6, 3.0, 0.3)] {
                beam(b, plus(at, times(along, o - thick)), plus(at, times(along, o + thick)), UP, [w, w], 0.0, &iron);
            }
            let mut parent = name;
            for i in 0..4 {
                let p = [at[0], at[1] - 1.7 - i as f32 * 1.25, at[2]];
                let link = format!("lexEslabon{i}");
                let [x, z] = C.link(i);
                let b = m.bone(&link, &parent, p);
                b.rotates(if i == 0 { x + plumb() } else { x }, "", z);
                // Un eslabón de canto y otro de frente.
                let (w, d) = if i % 2 == 0 { (1.1, 0.4) } else { (0.4, 1.1) };
                b.cube([p[0] - w / 2.0, p[1] - 1.5, p[2] - d / 2.0], [w, 1.6, d], &chain_link());
                parent = link;
            }
        } else {
            // El muñón, con astillas.
            let (end, dir) = (line[4], unit(minus(line[4], line[3])));
            let marrow = solid(PALE, 0.5, 7);
            let b = of(&mut m, &name);
            for (o, l) in [([0.0, 0.8, 0.5], 1.5), ([0.0, -0.7, -0.6], 1.0), ([0.0, 0.5, -0.8], 0.8), ([0.0, -0.4, 0.8], 1.3)] {
                let p = plus(end, o);
                thorn(b, p, plus(p, times(dir, l)), 0.9, 2, &marrow);
            }
            for i in 0..3 {
                let f = i as f32;
                let part = &line[4 + i * 2..=6 + i * 2];
                let (t0, t1) = ((4 + i * 2) as f32 / 10.0, (6 + i * 2) as f32 / 10.0);
                let center = part[1];
                let out = plus(times(unit(minus(part[2], part[0])), 1.5 + f * 1.2), [0.35, 0.3 + f * 0.25, 0.0]);
                let apart = 1.0 - own(0) + own(1) * (1.0 - own(1)) * 3.0;
                let b = m.bone(&format!("lexTrozo{i}"), &name, center);
                b.moves(&apart * (out[0] + 0.0) + &apart * drift(55.0, f * 70.0) * 0.35, &apart * out[1] + &apart * sin(life() * 75.0 + f * 100.0) * 0.5, &apart * (out[2] - 0.3 * f));
                b.rotates(&apart * (8.0 + drift(40.0, f * 90.0) * 9.0), &apart * (f * 9.0 - 8.0), &apart * (12.0 - f * 13.0 + sin(life() * 60.0 + f * 60.0) * 5.0));
                limb(b, part, [0.0, 1.0, 0.0], |t| size(t0 + (t1 - t0) * t), move |a| {
                    let a = &Along { t: t0 + (t1 - t0) * a.t, ..*a };
                    if matches!(a.spot.face, Face::Up | Face::Down) || soul(a) { lit(0x4FE8D8) } else { skin.at(a) }
                });
            }
            burst(&mut m, "lexAstilla", &name, line[7], 10, 6.0, 0.6, [lit(0x8FFFF2), rgb(0x9A8B72)], own(1));
        }
    }
    m
}
/// Un eslabón visto de frente: el hueco de en medio no se pinta.
fn chain_link() -> crate::model::Paint {
    brush(|s| {
        if s.w > 2 && (1..s.w - 1).contains(&s.x) && (1..s.h - 1).contains(&s.y) && s.face.side() {
            return CLEAR;
        }
        STEEL.at(0.45 + if s.y == 0 || s.x == 0 { 0.3 } else { 0.0 } + daylight(s.face))
    })
}

/// Ónice pulido con vetas de oro y una diadema. Un pulso de luz sube tres veces.
pub fn onyx() -> Model {
    let mut m = base("head-hornsonyx", 4.8);
    let c = C.turn();
    // Tres subidas: por dónde va cada una.
    m.before.push(C.set(0, rest(&c * 2.999, 1.0)));
    m.before.push(C.set(1, exp(own(0) * -5.0) * C.now()));
    let polish = Ramp([0x050506, 0x0C0C0F, 0x16161B, 0x24242C, 0x3D3D49, 0x8E8EA6]);
    let gold = |a: &Along| cracked(a, 71, 0.042);
    for (k, side) in SIDES {
        let line = curve(&flips(&[[1.9, 31.2, -3.2], [3.4, 33.3, -3.0], [4.8, 36.0, -1.6], [4.6, 39.2, 0.0], [3.1, 42.0, 0.4]], k), 10);
        let size = |t: f32| [2.2 * (1.0 - t * 0.82), 2.2 * (1.0 - t * 0.82)];
        let name = format!("lexCuerno{side}");
        let b = horn_bone(&mut m, &name, k, line[0], [M::N(0.0), M::N(0.0), M::N(0.0)]);
        limb(b, &line, BACK, size, move |a| {
            if a.t > 0.93 || gold(a) {
                return OLDGOLD.at(0.62 + a.v * -0.2 + a.t * 0.2);
            }
            // Un reflejo largo, como en la piedra pulida.
            let shine = if (-0.45..-0.05).contains(&a.v) { 0.45 } else if a.v > 0.6 { -0.12 } else { 0.0 };
            polish.at(0.36 + shine * (0.65 + (a.d * 1.1).sin() * 0.35) + daylight(a.spot.face) * 1.3)
        });
        // Anillos de oro en la base.
        for (t, w) in [(0usize, 2.6), (1, 2.35)] {
            let d = unit(minus(line[t + 1], line[t]));
            let p = plus(line[t], times(d, 0.6));
            beam(b, p, plus(p, times(d, 0.5)), BACK, [w, w], 0.0, &solid(OLDGOLD, 0.62, 2));
        }
        climbing(&mut m, &format!("lexVeta{side}"), &name, &line, 5, size, |t| both(below(t * 0.62 + 0.04, own(0)), below(own(0), t * 0.62 + 0.34)), move |a| if gold(a) || a.t > 0.93 { lit(0xFFE9A0) } else if cracked(a, 71, 0.085) { lit(0xC88A24) } else { CLEAR });
    }
    // La diadema: una cinta de oro con una piedra en la frente.
    let band = brush(|s| OLDGOLD.at(0.5 + daylight(s.face) + if s.y == 0 { 0.25 } else if s.y == s.h - 1 { -0.2 } else { 0.0 } + (chance(s.x / 2, 3, 9) - 0.5) * 0.2));
    of(&mut m, "lexCabeza").cube([-4.7, 30.5, -4.7], [9.4, 0.85, 9.4], &band);
    let b = m.bone("lexGema", "lexCabeza", [0.0, 30.9, -5.0]);
    b.scales(1.0 + own(1) * 0.5 + sin(life() * 95.0) * 0.03);
    b.block([0.0, 30.9, -4.95], [1.9, 1.9, 0.6], &solid(OLDGOLD, 0.6, 4)).spun([0.0, 30.9, -4.95], [0.0, 0.0, 45.0]);
    jewel(b, [0.0, 30.9, -5.25], 1.3, [0.0, 0.0, 45.0], Ramp([0x2A0508, 0x5A0A10, 0x9E1420, 0xE02A34, 0xFF6A60, 0xFFD8CC]));
    m
}
