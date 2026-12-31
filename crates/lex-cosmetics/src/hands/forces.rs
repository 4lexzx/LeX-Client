//! Las fuerzas: rayos, energía, hielo, agua, viento, estrellas y un cubo que no es
//! de aquí.

use super::*;

const SPARK: Ramp = Ramp([0x0A2A8A, 0x1450D8, 0x2B8BFF, 0x6CC4FF, 0xB8EBFF, 0xFFFFFF]);
const TIDE: Ramp = Ramp([0x0A1C58, 0x0F3790, 0x1762C6, 0x3398EA, 0x86D2FC, 0xF4FCFF]);
const GALE: Ramp = Ramp([0x44606F, 0x6A8A9B, 0x97B6C5, 0xC0D9E4, 0xE4F1F6, 0xFFFFFF]);
const COSMOS: Ramp = Ramp([0x16093F, 0x3B1487, 0x7A2BD0, 0xD25AF0, 0x8FD0FF, 0xFFFFFF]);
const TESSER: Ramp = Ramp([0x0A2C9C, 0x1158DC, 0x1D93FF, 0x5CCBFF, 0xB6F1FF, 0xFFFFFF]);

/// Rayos: te recorren la piel y saltan de los puños al aire. A ratos cargan, el
/// puño se vuelve una bola de luz y descargan contra el suelo.
pub fn bolt() -> Model {
    let mut m = base("hand-bolt", 5.0);
    let c = C.turn();
    m.before.push(C.set(0, keys(&c, &[(0.04, 0.0), (0.34, 1.0), (0.4, 1.5), (0.6, 0.8), (0.92, 0.0)]) * C.now()));
    m.before.push(C.set(1, clamp((&c - 0.38) * 2.6, 0.0, 1.0) * C.now()));
    m.before.push(C.set(2, arc(&c, 0.37, 0.385, 0.54, 0.6) * C.now()));
    for (k, side) in SIDES {
        let seed = if k > 0.0 { 5 } else { 19 };
        crawl(of(&mut m, &format!("lexAire{side}")), k, 11.7, 11.4, 4.84, SPARK, seed, 7);
        let flat = calm(&mut m, k, side);
        let at = spot(k, 0.5, 13.0, 0.0);
        let b = m.bone(&format!("lexRayos{side}"), &flat, at);
        b.scales(1.0 + own(0) * 0.36 + hit() * 0.4 - sea() * 0.3).rotates("", floor(life() * 3.6) * 47.0, "");
        for (axis, n) in [(0, 0), (2, 6)] {
            arcs(b, at, 10.4, axis, seed + n, 5, SPARK);
        }
        // La carga: el puño se llena de chispas que no se están quietas.
        let b = m.bone(&format!("lexCarga{side}"), &flat, at);
        b.scales(grown(own(0) * (0.8 + buzz(1500.0, 0.0) * 0.07))).rotates("", floor(life() * 15.0) * 71.0, floor(life() * 12.0) * 40.0);
        for (axis, n) in [(0, 40), (2, 47)] {
            arcs(b, at, 9.6, axis, seed + n, 16, SPARK);
        }
        let b = m.bone(&format!("lexCargaPiel{side}"), &format!("lexAire{side}"), at);
        b.scales(shown(below(0.25, own(0))) * (1.0 + own(0) * 0.06));
        crawl(b, k, 11.4, 6.4, 5.3, SPARK, seed + 60, 16);
        glint(&mut m, &format!("lexFulgor{side}"), &flat, spot(k, 0.4, 12.2, -2.6), 6.0, 0xE6F8FF, own(0) * (0.62 + buzz(1900.0, 40.0) * 0.16));
        // La descarga: tres rayos hasta el suelo.
        for (i, (x, z, lean)) in [(0.6, 0.0, 6.0), (1.4, 1.6, 13.0), (0.6, -1.8, 9.0)].into_iter().enumerate() {
            let p = spot(k, x, 12.4, z);
            let b = m.bone(&format!("lexCae{side}{i}"), &flat, p);
            b.scales(shown(both(below(0.5, own(2)), below(rest(life() * (3.1 + i as f32) + i as f32 * 0.4, 1.0), 0.72))));
            b.rotates("", floor(life() * 11.0) * 63.0, lean * k);
            falling(b, p, 12.4, 3.4, seed + 40 + i as u32);
        }
        let flash = spot(k, 0.0, 12.6, 0.0);
        wave_ring(&mut m, &format!("lexOnda{side}"), &flat, flash, [[7.4, 0.0, 0.0], [0.0, 0.0, 7.4]], 0.45, SPARK, own(1));
        burst(&mut m, &format!("lexChispa{side}"), &flat, flash, 9, 8.5, 0.45, [SPARK.glow(1.0), SPARK.glow(0.6)], own(1));
    }
    m
}
/// Un rayo que baja `tall` desde `at`, en aspa, distinto en cada dibujo.
fn falling(b: &mut Bone, at: V3, tall: f32, wide: f32, seed: u32) {
    let all: Vec<Vec<Vec<[f32; 2]>>> = (0..8u32)
        .map(|t| {
            let r = |j: i32| chance(j, t as i32, seed) - 0.5;
            let main = jagged([0.0, 0.0], [r(0) * wide * 0.7, -tall], 0.16, 4, seed + t);
            let middle = main[main.len() / 2];
            let branch = jagged(middle, [middle[0] + (r(1) + 0.5).signum() * wide * 0.42, middle[1] - tall * 0.3], 0.2, 3, seed + t * 3 + 1);
            vec![main, branch]
        })
        .collect();
    for axis in [0, 2] {
        let all = all.clone();
        let paint = brush(move |s| {
            let p = [s.at[axis] - at[axis], s.at[1] - at[1]];
            let list = &all[((s.time * 8.0) as usize).min(7)];
            let (d, e) = (near(&list[0], p).0, near(&list[1], p).0 + 0.05);
            if d.min(e) < 0.13 { SPARK.glow(1.0) } else if d < 0.34 || e < 0.27 { SPARK.glow(0.56) } else { CLEAR }
        });
        let (size, faces) = if axis == 0 { ([wide, tall, 0.04], [Face::North, Face::South]) } else { ([0.04, tall, wide], [Face::East, Face::West]) };
        b.block([at[0], at[1] - tall / 2.0, at[2]], size, &paint).only(&faces);
    }
}

/// Esfera de energía: en una sola mano. Gira tan deprisa que arrastra el aire. A
/// ratos se aparta de la palma, le salen cuatro aspas de viento y revienta.
pub fn energy() -> Model {
    let mut m = base("hand-energy", 5.8);
    let c = C.turn();
    // Cuánto crece, las aspas, cuánto se aparta y el estallido.
    m.before.push(C.set(0, keys(&c, &[(0.03, 0.0), (0.2, 0.42), (0.72, 0.5), (0.8, -0.6), (0.84, -0.6), (0.97, 0.0)]) * C.now()));
    m.before.push(C.set(1, arc(&c, 0.2, 0.32, 0.7, 0.78) * C.now()));
    m.before.push(C.set(2, arc(&c, 0.05, 0.24, 0.84, 0.97) * C.now()));
    m.before.push(C.set(3, clamp((&c - 0.8) * 5.0, 0.0, 1.0) * C.now()));
    let (k, side) = SIDES[0];
    let flat = calm(&mut m, k, side);
    let at = spot(k, 0.2, 9.0, 0.0);
    let all = "lexEsfera";
    let b = m.bone(all, &flat, at);
    b.moves(own(2) * (3.4 * k), own(2) * 0.6 + sin(life() * 96.0) * 0.22, own(2) * -1.6);
    b.scales(1.0 + own(0) + sin(life() * 420.0) * 0.02 + hit() * 0.3);
    // La bola: bandas de remolino sobre azul.
    let b = m.bone("lexBola", all, at);
    b.rotates(life() * 70.0, life() * -460.0, "");
    ball(b, at, 2.5, |[x, y, z], time| {
        let (turn, up) = (z.atan2(x) / TAU, y);
        let band = (turn * 4.0 + up * 0.9 - time).rem_euclid(1.0);
        let thin = (turn * 5.0 - up * 1.4 + time * 2.0).rem_euclid(1.0);
        if band < 0.2 { SPARK.glow(1.0) } else if band < 0.36 || thin < 0.14 { SPARK.glow(0.74) } else { SPARK.glow(0.36 + (1.0 - up.abs()) * 0.14) }
    });
    // Lo que la rodea: tres hilos de viento, cada uno por su eje.
    for (i, (u, v, speed)) in [([1.0, 0.25, 0.0], [0.0, 0.25, 1.0], 530.0), ([0.9, 0.0, 0.45], [0.0, 1.0, 0.0], -610.0), ([0.0, 0.8, 0.6], [1.0, 0.0, 0.0], 570.0)].into_iter().enumerate() {
        let (u, v) = (times(unit(u), 3.25), times(unit(v), 3.25));
        let b = m.bone(&format!("lexHilo{i}"), all, at);
        let spin = life() * speed;
        match i {
            0 => b.rotates("", spin, ""),
            1 => b.rotates("", "", spin),
            _ => b.rotates(spin, "", ""),
        };
        hoop(b, at, u, v, 14, [0.0, 0.62], [0.5, 0.1], |a| {
            let w = (a.t * 3.4).min(1.0);
            if a.v.abs() > w { CLEAR } else { SPARK.glow(0.5 + a.t * 0.5) }
        });
    }
    // El remolino que se ve de frente y por detrás.
    let b = m.bone("lexEspiral", all, at);
    b.rotates("", "", life() * 390.0);
    sheet(b, at, [0.0; 3], [4.4; 2], 0.1, |[x, y], _| {
        let (r, a) = (x.hypot(y), y.atan2(x) / TAU);
        let arm = (a * 3.0 + r * 0.42).rem_euclid(1.0);
        if !(2.3..4.3).contains(&r) || arm > 0.2 * (4.4 - r) / 2.1 { CLEAR } else { SPARK.glow(0.98 - (r - 2.3) * 0.22) }
    });
    // Las aspas, solo cuando toca.
    let b = m.bone("lexAspas", all, at);
    b.rotates(12.0, life() * 900.0, "").scales(grown(own(1)));
    sheet(b, at, [-90.0, 0.0, 0.0], [6.0; 2], 0.12, |[x, y], _| {
        let (r, a) = (x.hypot(y), y.atan2(x));
        let turn = (a + r * 0.13).rem_euclid(TAU / 4.0) / (TAU / 4.0);
        let edge = (1.0 - r / 6.0).max(0.0).powf(0.8) * 0.62;
        if r < 1.6 || turn > edge { CLEAR } else if turn < 0.09 || turn > edge - 0.07 { SPARK.glow(1.0) } else { SPARK.glow(0.44 + (1.0 - r / 6.0) * 0.35) }
    });
    // Un aire fino que sube por el antebrazo hasta la bola.
    let b = m.bone("lexSube", &format!("lexAire{side}"), spot(k, 0.0, 14.0, 0.0));
    b.rotates("", life() * -330.0, "").scales(1.0 + own(1) * 0.16);
    let line = helix(k, |t| 3.05 + (1.0 - t) * 0.3, [11.4, 17.6], 0.0, 1.1, 14);
    wound(b, k, &line, |t| [0.75 * (1.0 - t) + 0.12, 0.08], |a| SPARK.glow(0.92 - a.t * 0.5));
    burst(&mut m, "lexEstalla", all, at, 14, 13.0, 0.8, [SPARK.glow(1.0), SPARK.glow(0.6)], own(3));
    for (n, axes) in [("lexOnda", [[10.0, 0.0, 0.0], [0.0, 0.0, 10.0]]), ("lexCruce", [[9.0, 0.0, 0.0], [0.0, 9.0, 0.0]])] {
        wave_ring(&mut m, n, all, at, axes, 0.6, SPARK, own(3));
    }
    m
}

/// Un cristal de `at` a `to`: prisma de caras rectas y punta.
fn crystal(b: &mut Bone, at: V3, to: V3, wide: f32, seed: u32) {
    let shine = |base: f32| {
        brush(move |s| {
            let [u, v] = s.uv();
            let facet = if u < 0.3 { 0.3 } else if u > 0.74 { -0.16 } else { 0.0 };
            let streak = if ((u + v * 0.6) * 3.0 + seed as f32).rem_euclid(1.0) < 0.16 { 0.2 } else { 0.0 };
            ICE.glow(base + facet + streak + daylight(s.face) - v * 0.12)
        })
    };
    let body = between(at, to, 0.68);
    beam(b, at, body, BACK, [wide, wide], 0.0, &shine(0.5));
    thorn(b, body, to, wide * 0.94, 3, &shine(0.68));
}
/// Un copo de nieve de radio `size`.
fn flake([x, y]: [f32; 2], size: f32) -> Rgba {
    let r = x.hypot(y);
    let a = (y.atan2(x)).rem_euclid(TAU / 6.0) - TAU / 12.0;
    let (along, side) = (r * a.cos(), (r * a.sin()).abs());
    let twig = |at: f32, len: f32| (0.0..len).contains(&side) && (along - at - side * 0.6).abs() < 0.2;
    if r < size && (side < 0.16 || twig(size * 0.4, size * 0.34) || twig(size * 0.66, size * 0.26)) { ICE.glow(if side < 0.16 { 1.0 } else { 0.78 }) } else { CLEAR }
}
/// Hielo eterno: la escarcha te sube por los brazos (el derecho, hasta el hombro) y
/// le crecen cristales, con copos que dan vueltas. A ratos revientan en esquirlas
/// y vuelven a crecer uno a uno.
pub fn ice() -> Model {
    let mut m = base("hand-ice", 5.8);
    let c = C.turn();
    m.before.push(C.set(0, clamp((&c - 0.24) * 2.4, 0.0, 1.0) * C.now()));
    m.before.push(C.set(1, arc(&c, 0.05, 0.22, 0.25, 0.4) * C.now()));
    for (k, side) in SIDES {
        let hand = format!("lexMano{side}");
        let high = if k < 0.0 { 20.4 } else { 15.4 };
        // La escarcha: dos capas de agujas que suben, con la piel entre medias.
        let frost = brush(move |s| {
            let (u, y) = (round(s, k, 4.72), s.at[1]);
            let needle = ((u * 1.35 + cloud(u * 0.7, 1.0, 4) * 1.6).rem_euclid(1.0) - 0.5).abs() * 2.0;
            let top = high - 1.4 + cloud(u * 0.8, 3.0, 9) * 3.4 - needle * 2.4;
            if y > top { return CLEAR; }
            let vein = (cloud(u * 0.9, y * 0.9, 21) - cloud(u * 0.9 + 4.1, y * 0.9 + 8.3, 9)).abs();
            // Cuanto más arriba, más piel se ve.
            let bare = cloud(u * 1.1 + 3.0, y * 1.1, 33) < (y - 12.5) / (high - 12.0) * 0.62;
            if y > top - 0.5 || vein < 0.05 { ICE.glow(0.98) } else if bare { CLEAR } else { ICE.at(0.62 + (cloud(u * 1.6, y * 1.6, 7) - 0.5) * 0.44) }
        });
        cuff(of(&mut m, &hand), k, 11.72 + 5.0, 10.0, 4.72, &frost);
        let mut list = vec![
            ([1.9, 13.4, 0.2], [5.0, 17.6, 0.8], 1.45),
            ([1.7, 13.0, 1.6], [3.7, 15.4, 4.0], 1.2),
            ([1.7, 13.0, -1.6], [3.9, 15.8, -3.7], 1.15),
            ([0.2, 13.4, 2.0], [0.5, 17.8, 4.2], 1.3),
            ([2.0, 12.4, 0.0], [4.6, 11.2, -0.2], 1.05),
            ([0.8, 12.2, 1.6], [1.8, 9.6, 2.9], 1.0),
            ([0.4, 12.0, -1.5], [1.0, 9.4, -2.4], 0.95),
        ];
        if k < 0.0 {
            list.extend([([2.0, 17.0, -0.6], [4.4, 21.2, -1.6], 1.25), ([1.9, 18.6, 1.2], [3.9, 23.0, 2.4], 1.15), ([0.2, 17.6, 2.0], [-0.2, 21.4, 3.7], 1.05), ([1.4, 21.0, -0.8], [2.9, 26.2, -1.9], 1.35), ([0.4, 21.6, 1.0], [0.9, 27.4, 2.2], 1.45)]);
        }
        for (i, (from, to, wide)) in list.into_iter().enumerate() {
            let f = i as f32;
            let [at, end] = [from, to].map(|p: V3| spot(k, p[0], p[1], p[2]));
            let b = m.bone(&format!("lexCristal{side}{i}"), &hand, at);
            let size = pick(below(&c, 0.25), 1.0 + rise(&c, 0.05, 0.22) * 0.3, rise(&c, 0.4 + f * 0.035, 0.5 + f * 0.035));
            b.scales(max(1.0 + (size - 1.0) * C.now() + sin(life() * 74.0 + f * 65.0) * 0.025 + hit() * 0.14, 0.001));
            crystal(b, at, end, wide, i as u32);
        }
        // Los copos.
        let flat = calm(&mut m, k, side);
        for i in 0..3 {
            let f = i as f32;
            let at = spot(k, 1.0, 14.0 + f * 1.9, 0.0);
            let b = m.bone(&format!("lexCopo{side}{i}"), &flat, at);
            let a = life() * (52.0 * k) + f * 120.0;
            orbit(b, k, &a, [3.6 + f * 0.3, 4.7], sin(life() * 63.0 + f * 90.0) * 1.1);
            b.rotates("", &a * -k, life() * (74.0 + f * 20.0)).scales(1.0 + own(1) * 0.5);
            sheet(b, at, [0.0; 3], [1.4; 2], 0.12, |p, _| flake(p, 1.35));
        }
        let at = spot(k, 0.6, 13.2, 0.0);
        burst(&mut m, &format!("lexEsquirla{side}"), &hand, at, 13, 9.5, 0.7, [ICE.glow(1.0), ICE.glow(0.6)], own(0));
        wave_ring(&mut m, &format!("lexOnda{side}"), &flat, spot(k, 0.0, 13.0, 0.0), [[6.6, 0.0, 0.0], [0.0, 0.0, 6.6]], 0.45, ICE, own(0));
        glint(&mut m, &format!("lexDestello{side}"), &hand, spot(k, 3.4, 14.6, 0.6), 4.0, 0xBFEFFF, own(1) * (0.7 + buzz(700.0, 0.0) * 0.3) + clamp(sin(life() * 83.0 + k * 60.0) * 9.0 - 8.2, 0.0, 0.8));
    }
    m
}

/// El agua de los grabados japoneses: rayas azules que corren y una cresta de
/// espuma en garfios.
fn stream(a: &Along) -> Rgba {
    let x = (a.d - a.spot.time * 2.6) / 2.6 * TAU;
    let ends = (a.t * 5.0).min((1.0 - a.t) * 3.6).clamp(0.0, 1.0);
    let hook = ((x * 2.0).sin() * 0.5 + 0.5).powi(2) * 0.4 + (x.sin() * 0.5 + 0.5) * 0.24;
    let (top, low) = ((0.3 + hook) * ends, -(0.62 + (x + 1.6).sin() * 0.16) * ends);
    if a.v > top || a.v < low {
        // Gotas sueltas por encima de la cresta.
        let drop = ends > 0.8 && a.v > top + 0.12 && ((x * 2.0 + 0.7).sin() > 0.93) && a.v < top + 0.32;
        return if drop { TIDE.glow(0.95) } else { CLEAR };
    }
    if a.v > top - 0.2 {
        TIDE.glow(0.98)
    } else if a.v > top - 0.36 {
        TIDE.glow(0.72)
    } else if a.v < low + 0.14 {
        TIDE.glow(0.06)
    } else {
        // Las rayas siguen la forma de la ola.
        let line = ((a.v - top) * 3.6 + (x * 0.5).sin() * 0.0).rem_euclid(1.0);
        TIDE.glow(if line < 0.3 { 0.1 } else if line < 0.66 { 0.38 } else { 0.56 })
    }
}
/// Agua viva: una corriente que te rodea los brazos y no para. A ratos se hincha
/// como una ola, se cierra sobre el puño y salpica.
pub fn water() -> Model {
    let mut m = base("hand-water", 5.6);
    let c = C.turn();
    m.before.push(C.set(0, keys(&c, &[(0.04, 0.0), (0.28, 0.32), (0.52, 0.36), (0.62, -0.32), (0.7, -0.28), (0.94, 0.0)]) * C.now()));
    m.before.push(C.set(1, clamp((&c - 0.6) * 2.8, 0.0, 1.0) * C.now()));
    m.before.push(C.set(2, smooth(clamp((&c - 0.02) * 1.06, 0.0, 1.0)) * 1080.0));
    for (k, side) in SIDES {
        let air = format!("lexAire{side}");
        let turn = format!("lexGiro{side}");
        m.bone(&turn, &air, spot(k, 0.0, 14.0, 0.0)).rotates("", (life() * 132.0 + own(2)) * -k, "").moves("", sin(life() * 71.0 + k * 40.0) * 0.4 + own(1) * -1.4, "");
        for (n, (from, y, wide)) in [(0.0, [11.6, 19.4], 3.3), (0.46, [11.4, 16.0], 2.5)].into_iter().enumerate() {
            let b = m.bone(&format!("lexCorriente{side}{n}"), &turn, spot(k, 0.0, 14.0, 0.0));
            b.scales(1.0 + own(0) * (1.0 - n as f32 * 0.3) + hit() * 0.22);
            let line = helix(k, move |t| 3.3 + (t * 9.0).sin() * 0.24 + n as f32 * 0.5, y, from, 1.3 - n as f32 * 0.42, 18 - n * 5);
            wound(b, k, &line, move |_| [wide, 0.16], stream);
        }
        // Las gotas que da vueltas con ella, y las que caen del puño.
        let flat = calm(&mut m, k, side);
        for i in 0..5 {
            let f = i as f32;
            let at = spot(k, 1.0, 12.4 + f * 1.5, 0.0);
            let b = m.bone(&format!("lexGota{side}{i}"), &flat, at);
            let a = life() * ((150.0 + f * 14.0) * -k) + f * 77.0;
            orbit(b, k, &a, [3.7, 4.6], sin(life() * 120.0 + f * 60.0) * 0.9);
            b.scales(0.8 + sin(life() * 200.0 + f * 50.0) * 0.2 + own(0) * 0.6).rotates(life() * 90.0, life() * 70.0, "");
            b.block(at, [0.72; 3], &lamp(0x3398EA, 0xE8F8FF));
        }
        for i in 0..3 {
            let x = rest(life() * 0.72 + i as f32 * 0.37 + k * 0.1, 1.0);
            let at = spot(k, -1.0 + i as f32 * 1.1, 11.8, 0.6 - i as f32 * 0.7);
            let b = m.bone(&format!("lexCae{side}{i}"), &flat, at);
            b.moves("", &x * &x * -9.0, "").scales(grown(min(&x * 5.0, 1.0) * (1.0 - &x * 0.6)));
            b.block(at, [0.5, 0.95, 0.5], &lamp(0x3398EA, 0xD8F4FF));
        }
        burst(&mut m, &format!("lexSalpica{side}"), &flat, spot(k, 0.4, 13.0, 0.0), 14, 9.0, 0.72, [TIDE.glow(0.98), TIDE.glow(0.6)], own(1));
        wave_ring(&mut m, &format!("lexOnda{side}"), &flat, spot(k, 0.0, 12.6, 0.0), [[7.0, 0.0, 0.0], [0.0, 0.0, 7.0]], 0.7, TIDE, own(1));
    }
    m
}

/// Galaxia: en una sola mano. Dos brazos de estrellas que giran bajo la palma con
/// tres planetas alrededor. A ratos se traga todo, se queda en un punto negro y
/// nace otra vez de una explosión.
pub fn galaxy() -> Model {
    let mut m = base("hand-galaxy", 6.4);
    let c = C.turn();
    // El tamaño de más, el agujero negro, el estallido y las vueltas de más.
    m.before.push(C.set(0, keys(&c, &[(0.04, 0.0), (0.14, 0.12), (0.4, -0.92), (0.58, -0.92), (0.68, 0.45), (0.95, 0.0)]) * C.now()));
    m.before.push(C.set(1, arc(&c, 0.3, 0.42, 0.56, 0.6) * C.now()));
    m.before.push(C.set(2, clamp((&c - 0.58) * 2.8, 0.0, 1.0) * C.now()));
    m.before.push(C.set(3, smooth(clamp((&c - 0.06) * 1.9, 0.0, 1.0)) * 900.0));
    let (k, side) = SIDES[0];
    let flat = calm(&mut m, k, side);
    let at = spot(k, 1.9, 9.0, 0.0);
    let all = "lexGalaxia";
    m.bone(all, &flat, at).rotates(16.0 + sin(life() * 37.0) * 5.0, "", -14.0 + sin(life() * 29.0) * 5.0).moves("", sin(life() * 58.0) * 0.4, "");
    let b = m.bone("lexDisco", all, at);
    b.rotates("", life() * 46.0 + own(3), "").scales(max(1.0 + own(0) + hit() * 0.14, 0.02));
    // Dos capas, para que tenga cuerpo: la de abajo, más ancha y más oscura.
    for (n, y) in [(0.0f32, -0.22f32), (1.0, 0.22)] {
        sheet(b, plus(at, [0.0, y, 0.0]), [-90.0, 0.0, 0.0], [5.0; 2], 0.1, move |[x, y], _| {
            let (r, a) = (x.hypot(y), y.atan2(x) / TAU);
            if r > 5.0 { return CLEAR; }
            let arm = ((a * 2.0 - r * 0.235).rem_euclid(1.0) - 0.5).abs() * 2.0;
            let grain = chance((x * FINE).floor() as i32, (y * FINE).floor() as i32, 7 + n as u32);
            let dust = cloud(x * 1.5 + 9.0, y * 1.5, 5);
            let much = arm * 1.15 + dust * 0.5 - r * 0.15 - n * 0.26;
            if r < 0.95 {
                lit(if r < 0.55 { 0xFFFFFF } else { 0xFFF0C8 })
            } else if grain > 0.982 {
                lit(0xFFFFFF)
            } else if much < 0.42 + grain * 0.3 {
                CLEAR
            } else {
                // De dentro afuera: rosa, violeta y azul.
                let tone = (much - 0.42) * 0.8 + grain * 0.12;
                let far = r / 5.0;
                lit(if tone > 0.62 { if far < 0.4 { 0xFFD9F4 } else { 0xBFE6FF } } else if tone > 0.36 { if far < 0.45 { 0xF07AE0 } else { 0x7FB4FF } } else if tone > 0.16 { if far < 0.55 { 0xA23CE0 } else { 0x4E5CF0 } } else { 0x3A1C96 })
            }
        });
    }
    // El corazón.
    let b = m.bone("lexNucleo", all, at);
    b.scales(1.0 + sin(life() * 130.0) * 0.07 - own(1) * 0.9 + own(2) * 0.0).rotates("", life() * 60.0, "");
    ball(b, at, 1.05, |[_, y, _], _| lit(if y > 0.1 { 0xFFFFFF } else { 0xFFE6B0 }));
    // Tres planetas, cada uno a su paso; el segundo, con su anillo.
    for (i, (far, size, speed, r)) in [(3.3, 0.62, 96.0, FIRE), (4.7, 0.92, 61.0, GOLD), (6.0, 0.74, 43.0, ICE)].into_iter().enumerate() {
        let f = i as f32;
        let b = m.bone(&format!("lexPlaneta{i}"), all, at);
        let a = life() * speed + own(3) * (1.0 - f * 0.2) + f * 140.0;
        let out = max(1.0 + own(0) * 1.02, 0.0) * far;
        b.moves(cos(&a) * &out, sin(life() * 47.0 + f * 80.0) * 0.5, sin(&a) * &out).scales(max(1.0 + own(0), 0.02));
        ball(b, at, size, move |[x, y, _], _| {
            let band = (y * 3.2 + f).sin();
            r.glow(0.52 + if x < -0.2 && y > 0.0 { 0.26 } else { 0.0 } + if band > 0.4 { 0.16 } else { -0.08 })
        });
        if i == 1 {
            sheet(b, at, [-64.0, 0.0, 14.0], [1.9; 2], 0.08, |[x, y], _| if (1.25..1.85).contains(&x.hypot(y)) { lit(if x.hypot(y) > 1.6 { 0xC9A15A } else { 0xFFE6A8 }) } else { CLEAR });
        }
    }
    // El agujero negro, con su aro de luz.
    let b = m.bone("lexNegro", all, at);
    b.scales(grown(own(1) * (1.0 + sin(life() * 260.0) * 0.05))).rotates("", life() * 420.0, "");
    ball(b, at, 1.5, |_, _| rgb(0x050309));
    for (r, turn) in [(3.0, [-90.0, 0.0, 0.0]), (2.5, [-24.0, 0.0, 0.0])] {
        sheet(b, at, turn, [r + 0.2; 2], 0.1, move |[x, y], _| {
            let (d, a) = (x.hypot(y), y.atan2(x) / TAU);
            let gap = (a * 3.0 + d * 0.5).rem_euclid(1.0);
            if d < 1.65 || d > r || gap < 0.18 { CLEAR } else { lit(if d < 2.0 { 0xFFF4D8 } else if d < 2.5 { 0xFFB45A } else { 0xE0528C }) }
        });
    }
    burst(&mut m, "lexNace", all, at, 16, 12.0, 0.66, [COSMOS.glow(1.0), COSMOS.glow(0.6)], own(2));
    wave_ring(&mut m, "lexOnda", all, at, [[10.5, 0.0, 0.0], [0.0, 0.0, 10.5]], 0.55, COSMOS, own(2));
    // Polvo de estrellas que cae de la mano.
    sparks(&mut m, "lexPolvo", &flat, spot(k, 0.6, 12.2, 0.0), 5, 7.0, 0.36, [COSMOS.glow(1.0), COSMOS.glow(0.6)], M::N(0.9));
    m
}

/// Cubo cósmico: en una sola mano. Un cubo de luz dentro de otro que gira al revés,
/// con humo azul que te sube por el brazo. A ratos se abre en ocho esquinas, deja
/// salir lo de dentro y se vuelve a cerrar.
pub fn cube() -> Model {
    let mut m = base("hand-cube", 5.8);
    let c = C.turn();
    m.before.push(C.set(0, keys(&c, &[(0.08, 0.0), (0.24, 0.55), (0.34, 1.0), (0.68, 1.0), (0.78, -0.12), (0.86, 0.0)]) * C.now()));
    m.before.push(C.set(1, smooth(clamp((&c - 0.1) * 1.5, 0.0, 1.0)) * 720.0));
    m.before.push(C.set(2, clamp((&c - 0.76) * 4.4, 0.0, 1.0) * C.now()));
    let (k, side) = SIDES[0];
    let flat = calm(&mut m, k, side);
    let at = spot(k, 0.3, 8.7, 0.0);
    let all = "lexCubo";
    m.bone(all, &flat, at).moves(own(0) * (1.6 * k), sin(life() * 74.0) * 0.45, "").scales(1.0 + own(0) * 0.12 + hit() * 0.22);
    // Lo de dentro.
    let b = m.bone("lexDentro", all, at);
    b.rotates(life() * -88.0, life() * -121.0, "").scales(1.0 + own(0) * 0.5 + sin(life() * 190.0) * 0.05);
    plasma(b, at, 1.25, TESSER, 8);
    // La caja: ocho esquinas, cada una con sus tres trozos de cara.
    let turning = "lexCaja";
    m.bone(turning, all, at).rotates(life() * 34.0 + own(1), life() * 52.0 + own(1) * 0.5, 45.0);
    let half = 1.62;
    for i in 0..8 {
        let dir: V3 = [if i & 1 == 0 { 1.0 } else { -1.0 }, if i & 2 == 0 { 1.0 } else { -1.0 }, if i & 4 == 0 { 1.0 } else { -1.0 }];
        let p = plus(at, times(dir, half / 2.0 + 0.02));
        let b = m.bone(&format!("lexEsquina{i}"), turning, p);
        let out = own(0) * 1.7;
        b.moves(&out * dir[0], &out * dir[1], &out * dir[2]);
        let glass = brush(move |s| {
            // Los dos bordes de fuera de cada cara, encendidos; lo demás, cristal con venas.
            let q: V3 = std::array::from_fn(|j| (s.at[j] - at[j]).abs());
            let axis = match s.face { Face::East | Face::West => 0, Face::Up | Face::Down => 1, _ => 2 };
            let (u, v) = (q[(axis + 1) % 3], q[(axis + 2) % 3]);
            let outer = q[axis] > half - 0.05;
            let (big, small) = (u.max(v), u.min(v));
            let vein = (cloud(u * 1.4 + axis as f32 * 5.0, v * 1.4 + s.time, 3) - 0.5).abs();
            if !outer { if big > half - 0.3 { TESSER.glow(0.7) } else { TESSER.glow(0.2) } }
            else if big > half - 0.24 { TESSER.glow(0.95) }
            else if small < 0.12 { TESSER.glow(0.3) }
            else if vein < 0.06 { TESSER.glow(0.98) }
            else { TESSER.glow(0.4 + big * 0.12) }
        });
        b.block(p, [half; 3], &glass);
    }
    // El humo que sube por el brazo, y las chispas.
    let b = m.bone("lexHumo", &format!("lexAire{side}"), spot(k, 0.0, 14.0, 0.0));
    b.rotates("", life() * 105.0, "").scales(1.0 + own(0) * 0.2);
    for from in [0.0, 0.5] {
        let line = helix(k, |t| 2.9 + t * 0.5, [10.6, 18.4], from, 0.95, 13);
        wound(b, k, &line, |_| [2.2, 0.1], move |a| {
            let ends = (a.t * 4.0).min((1.0 - a.t) * 2.4).clamp(0.0, 1.0);
            let n = boil(a.spot.time, |t| cloud(a.d * 0.7 - t * 2.0, a.v * 1.4 + from * 9.0, 14));
            if n < 0.66 - ends * 0.22 || a.v.abs() > ends { CLEAR } else { TESSER.glow(0.24 + (n - 0.44) * 1.5) }
        });
    }
    sparks(&mut m, "lexChispa", &flat, at, 5, 8.0, 0.38, [TESSER.glow(1.0), TESSER.glow(0.6)], M::N(1.0) + own(0));
    glint(&mut m, "lexDestello", all, plus(at, [0.0, 0.0, -2.4]), 5.0, 0xE4FAFF, clamp(own(0), 0.0, 1.0) * (0.6 + sin(life() * 340.0) * 0.2));
    wave_ring(&mut m, "lexOnda", all, at, [[7.5, 0.0, 0.0], [0.0, 0.0, 7.5]], 0.45, TESSER, own(2));
    m
}

/// Torbellino: en una sola mano. Un tornado que cuelga del puño, se dobla cuando
/// corres y arrastra piedras. A ratos crece y se lo lleva todo.
pub fn wind() -> Model {
    let mut m = base("hand-wind", 5.6);
    let c = C.turn();
    m.before.push(C.set(0, keys(&c, &[(0.04, 0.0), (0.24, -0.2), (0.4, 0.5), (0.74, 0.46), (0.95, 0.0)]) * C.now()));
    m.before.push(C.set(1, smooth(clamp((&c - 0.08) * 1.15, 0.0, 1.0)) * 1800.0));
    let lean = Hang { links: 5, rest: 0.0, run: 26.0, fall: 2.0, swim: 16.0, low: 8.0, force: 60.0, brake: 8.0, quick: 9.0, wave: 1.9, aside: 2.4 };
    m.before.extend(C.hang(lean, [M::N(0.0), M::N(0.0)]));
    let (k, side) = SIDES[0];
    let flat = calm(&mut m, k, side);
    // Cinco tramos, cada uno un poco más estrecho que el de arriba y colgado de él.
    let mut parent = flat.clone();
    for i in 0..5 {
        let f = i as f32;
        let (y, tall) = (15.4 - f * 2.7, 2.7);
        let at = spot(k, 0.9, y, 0.0);
        let me = format!("lexTramo{i}");
        let [x, z] = C.link(i);
        let b = m.bone(&me, &parent, at);
        b.rotates(x * 0.8, "", z * 0.8).scales(if i == 0 { 1.0 + own(0) + hit() * 0.2 } else { M::N(1.0) });
        let (wide, thin) = (3.9 - f * 0.62, 3.9 - (f + 1.0) * 0.62);
        for n in 0..2 {
            let g = n as f32;
            let b = m.bone(&format!("{me}v{n}"), &me, at);
            b.rotates("", (life() * (520.0 + f * 70.0 - g * 150.0) + own(1)) * if n == 0 { 1.0 } else { 0.8 }, "");
            let far = move |t: f32| (wide + (thin - wide) * t) * (1.0 - g * 0.24);
            let line: Vec<V3> = (0..=9).map(|j| {
                let t = j as f32 / 9.0;
                let (s, q) = ((t * 0.86 + g * 0.5 + f * 0.13) * TAU).sin_cos();
                [at[0] + q * far(t), at[1] - t * tall, s * far(t)]
            }).collect();
            wound(b, k, &line, move |_| [1.7 - g * 0.5, 0.1], move |a| {
                // Vetas de aire: largas, con huecos, y más finas por las puntas.
                let ends = (a.t * 4.0).min((1.0 - a.t) * 4.0).clamp(0.0, 1.0);
                let line = ((a.v * 1.5 + a.d * 0.12) * 1.6 + f * 0.3).rem_euclid(1.0);
                let break_ = cloud(a.d * 0.9 + f * 3.0, (a.v * 2.4).floor(), 12 + n as u32);
                if a.v.abs() > ends || line > 0.72 || break_ < 0.3 { CLEAR } else { GALE.glow(0.95 - line * 0.5 - g * 0.2) }
            });
        }
        parent = me;
    }
    // Lo que arrastra.
    for i in 0..6 {
        let f = i as f32;
        let at = spot(k, 0.9, 14.0 - f * 1.8, 0.0);
        let b = m.bone(&format!("lexResto{i}"), &format!("lexTramo{}", (i * 5 / 6).min(4)), at);
        let a = life() * (330.0 + f * 28.0) + own(1) + f * 97.0;
        let far = (4.3 - f * 0.4) * (1.0 + own(0) * 0.5);
        b.moves(cos(&a) * &far, sin(life() * 160.0 + f * 55.0) * 0.8, sin(&a) * &far).rotates(life() * 220.0, life() * 170.0 + f * 40.0, "");
        let leaf = i % 2 == 0;
        b.block(at, if leaf { [1.0, 0.16, 0.7] } else { [0.62; 3] }, &if leaf { solid(GREEN, 0.6, 3) } else { solid(STEEL, 0.62, 4) });
    }
    wave_ring(&mut m, "lexOnda", &flat, spot(k, 0.9, 5.0, 0.0), [[6.4, 0.0, 0.0], [0.0, 0.0, 6.4]], 0.5, GALE, clamp((&c - 0.36) * 2.4, 0.0, 1.0) * C.now());
    m
}
