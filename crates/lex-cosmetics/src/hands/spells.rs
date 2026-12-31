//! Lo que se conjura: círculos de magia, un dragón, shurikens, almas, una zarpa,
//! hojas de arce y talismanes.

use super::*;
use crate::heads::SILK;

const ARCANE: Ramp = Ramp([0x6A1E02, 0xB84208, 0xF07414, 0xFF9E30, 0xFFCB68, 0xFFF6D2]);
const JADE: Ramp = Ramp([0x03241C, 0x07443A, 0x0C6B55, 0x1A9A74, 0x4CCB98, 0xC0F8DC]);
const FLAMEHAIR: Ramp = Ramp([0x5A0A06, 0x8E160A, 0xC92E10, 0xF05A1E, 0xFF9440, 0xFFD890]);
const NIGHTSTEEL: Ramp = Ramp([0x14171D, 0x252A34, 0x3D4553, 0x606B7F, 0x9AA7BC, 0xEAF1FA]);
const GHOST: Ramp = Ramp([0x04332F, 0x0A5F55, 0x149480, 0x3AD0B0, 0x96F8DE, 0xF2FFFB]);
const MAPLE: Ramp = Ramp([0x5E0F0A, 0x93200E, 0xC93C12, 0xEE6A1C, 0xFFA23A, 0xFFDC8C]);

// --- círculos de magia ---

/// Cerca de una circunferencia de radio `r`.
fn on_ring(far: f32, r: f32, thin: f32) -> bool {
    (far - r).abs() < thin
}
/// Una letra de tres por cinco puntos, simétrica, distinta para cada `i`.
fn rune(i: i32, u: f32, v: f32) -> bool {
    if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
        return false;
    }
    let (x, y) = ((u * 3.0) as i32, (v * 5.0) as i32);
    let x = if i % 3 == 0 { x } else { x.min(2 - x) };
    chance(i * 7 + x, y, 77) > 0.4
}
/// Un aro de letras entre `inner` y `outer`, con `n` letras.
fn script(p: [f32; 2], inner: f32, outer: f32, n: i32, thin: f32) -> Option<f32> {
    let far = p[0].hypot(p[1]);
    if on_ring(far, inner, thin) || on_ring(far, outer, thin) {
        return Some(0.92);
    }
    let turn = (p[1].atan2(p[0]) / TAU).rem_euclid(1.0) * n as f32;
    let v = (far - inner - thin * 2.0) / (outer - inner - thin * 4.0);
    rune(turn as i32, (turn.fract() - 0.16) / 0.68, v).then_some(0.72)
}
/// Un polígono de `n` puntas que salta de `skip` en `skip`, de radio `r`.
fn star_line(n: usize, skip: usize, r: f32, from: f32) -> Vec<Vec<[f32; 2]>> {
    // Con dos cuadrados o dos triángulos no sale de un trazo: uno por vuelta.
    let mut loops = Vec::new();
    let mut seen = vec![false; n];
    for start in 0..n {
        if seen[start] { continue; }
        let (mut i, mut line) = (start, Vec::new());
        loop {
            let (s, c) = ((i as f32 / n as f32 + from) * TAU).sin_cos();
            line.push([c * r, s * r]);
            if seen[i] { break; }
            seen[i] = true;
            i = (i + skip) % n;
        }
        loops.push(line);
    }
    loops
}
fn off(line: &[Vec<[f32; 2]>], p: [f32; 2]) -> f32 {
    line.iter().map(|l| near(l, p).0).fold(9.0, f32::min)
}

/// Magia arcana. La izquierda lleva un sello de cuatro capas que ronda el brazo; la
/// derecha, dos pulseras de letras y un círculo en la palma. Por turnos: el sello se
/// despliega como un escudo, capa a capa, o un aro de chispas abre una puerta a unas
/// montañas de noche.
pub fn runes() -> Model {
    let mut m = base("hand-runes", 6.6);
    let c = C.turn();
    m.before.extend(C.by_turns());
    let (a, b) = ((1.0 - C.other()) * C.now(), C.other() * C.now());
    // 0: el escudo; 1: el aro de la puerta; 2: la puerta abierta; 3: por dónde ronda.
    m.before.push(C.set(0, arc(&c, 0.04, 0.24, 0.78, 0.92) * &a));
    m.before.push(C.set(1, arc(&c, 0.05, 0.36, 0.86, 0.93) * &b));
    m.before.push(C.set(2, arc(&c, 0.34, 0.5, 0.76, 0.88) * &b));
    m.before.push(C.set(3, (-90.0 - sin(life() * 31.0) * 50.0) * (1.0 - own(0)) * (1.0 - own(1)) - own(0) * 24.0 - own(1) * 126.0));
    m.before.push(C.set(4, clamp((&c - 0.86) * 7.0, 0.0, 1.0) * C.now()));
    let (k, side) = SIDES[0];
    let flat = calm(&mut m, k, side);
    let center = spot(k, 0.2, 13.2, 0.0);
    m.bone("lexRonda", &flat, center).rotates("", own(3) * k, "");
    let at = plus(center, [0.0, 0.0, -3.7]);
    let all = "lexSello";
    m.bone(all, "lexRonda", at).rotates(sin(life() * 47.0) * 5.0, sin(life() * 61.0) * 5.0, "").moves("", own(0) * 0.8 + sin(life() * 66.0) * 0.3, own(0) * -1.1).scales(max(0.56 + sin(life() * 88.0) * 0.02 + own(0) * 0.5 + hit() * 0.22 - own(1) * 0.5 - sea() * 0.2, 0.02));
    // Cuatro capas, cada una a su paso y con su dibujo. Con el escudo se separan.
    let squares = star_line(8, 2, 4.42, 0.0);
    let inner = star_line(8, 2, 4.0, 0.0);
    let hexagram = star_line(6, 2, 1.3, 0.25);
    type Draw = Box<dyn Fn([f32; 2]) -> Option<f32> + Send + Sync>;
    let layers: [(f32, f32, f32, Draw); 4] = [
        (5.75, 0.0, 34.0, Box::new(|p| {
            let far = p[0].hypot(p[1]);
            let tick = (p[1].atan2(p[0]) / TAU * 52.0).rem_euclid(1.0) < 0.3 && (5.3..5.62).contains(&far);
            if on_ring(far, 5.62, 0.07) || tick { Some(0.95) } else { script(p, 4.52, 5.24, 26, 0.07) }
        })),
        (5.0, -0.22, -52.0, Box::new(move |p| {
            // Dos cuadrados cruzados, de doble línea, con un círculo en cada punta.
            let d = off(&squares, p);
            let e = off(&inner, p);
            let turn = ((p[1].atan2(p[0]) / TAU * 8.0).round() / 8.0 * TAU).sin_cos();
            let q = (p[0] - turn.1 * 4.3).hypot(p[1] - turn.0 * 4.3);
            if on_ring(q, 0.46, 0.09) || q < 0.14 { Some(1.0) } else if q < 0.46 { None } else if d < 0.085 { Some(0.85) } else if e < 0.05 { Some(0.5) } else { None }
        })),
        (3.2, -0.44, 71.0, Box::new(|p| {
            // Ocho círculos que se cruzan: una flor.
            let far = p[0].hypot(p[1]);
            if far > 3.12 { return None; }
            let petal = (0..8).any(|i| {
                let (s, c) = (i as f32 / 8.0 * TAU).sin_cos();
                on_ring((p[0] - c * 1.55).hypot(p[1] - s * 1.55), 1.5, 0.06)
            });
            if on_ring(far, 3.0, 0.09) { Some(0.95) } else if petal && far > 1.5 { Some(0.66) } else { None }
        })),
        (1.7, -0.66, -96.0, Box::new(move |p| {
            let far = p[0].hypot(p[1]);
            if on_ring(far, 1.5, 0.08) || far < 0.24 { Some(1.0) } else if off(&hexagram, p) < 0.075 { Some(0.88) } else { None }
        })),
    ];
    for (i, (half, z, speed, draw)) in layers.into_iter().enumerate() {
        let p = plus(at, [0.0, 0.0, z]);
        let b = m.bone(&format!("lexCapa{i}"), all, p);
        b.rotates("", "", life() * speed + own(0) * (speed * 2.4)).moves("", "", own(0) * (i as f32 * -0.75));
        b.scales(1.0 + own(0) * [0.0, 0.05, 0.14, 0.34][i] + sin(life() * 74.0 + i as f32 * 80.0) * 0.015);
        sheet(b, p, [0.0; 3], [half; 2], 0.08, move |q, _| draw(q).map_or(CLEAR, |t| ARCANE.glow(t)));
    }
    // El que solo sale con el escudo: un aro de pétalos por fuera.
    let b = m.bone("lexPetalos", all, at);
    b.rotates("", "", life() * -27.0 - own(0) * 90.0).moves("", "", own(0) * 0.9).scales(grown(own(0)));
    sheet(b, at, [0.0; 3], [7.9; 2], 0.08, |p, _| {
        let far = p[0].hypot(p[1]);
        let turn = (p[1].atan2(p[0]) / TAU * 16.0).rem_euclid(1.0) - 0.5;
        let petal = 6.1 + (1.0 - (turn * 2.0).powi(2)).max(0.0) * 1.45;
        let dot = (far - 6.75).hypot(turn * 2.6) < 0.2;
        if on_ring(far, 6.05, 0.07) || on_ring(far, petal, 0.1) { ARCANE.glow(0.82) } else if dot { ARCANE.glow(1.0) } else { CLEAR }
    });
    // La puerta: el aro se dibuja a tramos, gira y suelta chispas.
    let door = plus(center, [0.0, 0.2, -5.4]);
    m.bone("lexPuerta", "lexRonda", door).scales(max(1.0 - own(4) * 1.1, 0.001));
    m.bone("lexAro", "lexPuerta", door).rotates("", "", life() * 330.0);
    for i in 0..8 {
        let f = i as f32;
        let b = m.bone(&format!("lexTramo{i}"), "lexAro", door);
        b.scales(shown(below((f + 0.5) / 8.0, own(1))));
        // Dos hebras: una llena y otra a trazos.
        hoop(b, door, [5.6, 0.0, 0.0], [0.0, 5.6, 0.0], 3, [f / 8.0, (f + 1.0) / 8.0], [0.34, 0.42], move |a| {
            let n = chance((a.d * 5.0) as i32, (a.v * 2.0) as i32 + i * 9, 3);
            ARCANE.glow(0.62 + n * 0.4)
        });
        hoop(b, door, [6.2, 0.0, 0.0], [0.0, 6.2, 0.0], 3, [f / 8.0, (f + 1.0) / 8.0], [0.16, 0.7], move |a| {
            let n = chance((a.d * 2.2) as i32, (a.v * 3.0).floor() as i32 + i * 5, 8);
            if n > 0.46 { CLEAR } else { ARCANE.glow(0.45 + n) }
        });
        // La chispa que sale despedida, a favor del giro.
        let (s, q) = ((f + 0.5) / 8.0 * TAU).sin_cos();
        let p = plus(door, [q * 5.9, s * 5.9, 0.0]);
        let x = rest(life() * 2.3 + f * 0.31, 1.0);
        let b = m.bone(&format!("lexChispa{i}"), "lexAro", p);
        b.moves(&x * (q * 2.4 + s * 3.6), &x * (s * 2.4 - q * 3.6), &x * (((i % 3) as f32 - 1.0) * 1.8));
        b.scales(grown((1.0 - &x) * shown(below((f + 0.5) / 8.0, own(1)))));
        b.block(p, [0.42, 0.42, 0.42], &lamp(0xFF9E30, 0xFFF6D2));
    }
    // Lo que se ve al otro lado: luna, estrellas y montañas nevadas.
    let p = plus(door, [0.0, 0.0, 0.02]);
    let b = m.bone("lexFondo", "lexPuerta", p);
    b.scales(grown(own(2)));
    sheet(b, p, [0.0; 3], [5.4; 2], 0.1, |[x, y], _| {
        let far = x.hypot(y);
        if far > 5.35 { return CLEAR; }
        if far > 5.0 { return ARCANE.glow(0.5); }
        let ridge = |w: f32, seed: u32, high: f32| {
            let t = x * w + seed as f32 * 3.1;
            high + ((t).sin().abs() * 1.5 + (t * 2.3).sin().abs() * 0.7 + (chance((x * 4.0).floor() as i32, 1, seed) - 0.5) * 0.24)
        };
        let (far_hill, near_hill) = (ridge(0.8, 2, -1.9), ridge(1.25, 5, -4.0));
        let moon = (x + 1.9).hypot(y - 2.3);
        if y < near_hill {
            lit(if y > near_hill - 0.34 { 0x5C6EB8 } else { 0x121A3E })
        } else if y < far_hill {
            lit(if y > far_hill - 0.75 && (x * 2.0 + y * 3.0).sin() > -0.4 { 0xDCE8FF } else { 0x3A4C92 })
        } else if moon < 1.15 {
            lit(if (x + 2.2).hypot(y - 2.6) < 0.3 { 0xE6D8A4 } else { 0xFFF6D6 })
        } else if chance((x * 5.0).floor() as i32, (y * 5.0).floor() as i32, 6) > 0.955 {
            lit(0xF4F8FF)
        } else {
            lit(if y > 2.6 { 0x0B1030 } else if y > 0.4 { 0x141C4C } else { 0x24306E })
        }
    });
    glint(&mut m, "lexDestello", all, plus(at, [0.0, 0.0, -1.4]), 9.0, 0xFFCB68, own(0) * (arc(&c, 0.2, 0.27, 0.3, 0.4) + 0.12 + sin(life() * 210.0) * 0.1));
    burst(&mut m, "lexCierra", "lexRonda", at, 12, 9.0, 0.42, [ARCANE.glow(1.0), ARCANE.glow(0.55)], own(4));

    // La derecha: dos pulseras de letras que suben y bajan, y el círculo de la palma.
    let (k, side) = SIDES[1];
    let air = format!("lexAire{side}");
    for (i, (y, far, way)) in [(15.2, 3.55, 1.0f32), (18.0, 3.35, -1.0)].into_iter().enumerate() {
        let f = i as f32;
        let p = spot(k, 0.0, y, 0.0);
        let b = m.bone(&format!("lexPulsera{i}"), &air, p);
        b.rotates(sin(life() * 66.0 + f * 120.0) * 7.0, life() * (76.0 * way) + (own(0) + own(1)) * (240.0 * way), sin(life() * 53.0 + f * 90.0) * 7.0);
        b.moves("", sin(life() * 58.0 + f * 140.0) * 0.6 - own(0) * (2.2 + f * 1.7), "").scales(1.0 + own(0) * 0.42 + own(1) * 0.18 + hit() * 0.22);
        hoop(b, p, [far, 0.0, 0.0], [0.0, 0.0, far], 16, [0.0, 1.0], [1.15, 0.08], |a| {
            let turn = a.t * 20.0;
            if a.v.abs() > 0.74 { ARCANE.glow(0.92) } else if rune(turn as i32, (turn.fract() - 0.14) / 0.72, 0.5 - a.v * 0.72) { ARCANE.glow(0.74) } else { CLEAR }
        });
    }
    let p = spot(k, 0.0, 10.9, 0.0);
    let flat = calm(&mut m, k, side);
    let b = m.bone("lexPalma", &flat, p);
    b.rotates("", life() * -64.0, "").moves("", sin(life() * 70.0) * 0.25 - own(0) * 0.8, "").scales(0.92 + own(0) * 0.5 + own(1) * 0.2);
    let triangles = star_line(6, 2, 2.1, 0.0);
    sheet(b, p, [-90.0, 0.0, 0.0], [3.1; 2], 0.08, move |p, _| {
        let far = p[0].hypot(p[1]);
        let t = if on_ring(far, 3.0, 0.07) || on_ring(far, 0.8, 0.08) { Some(0.95) } else if far < 2.15 { (off(&triangles, p) < 0.075).then_some(0.8) } else { script(p, 2.2, 2.9, 16, 0.05) };
        t.map_or(CLEAR, |t| ARCANE.glow(t))
    });
    for (k, side) in SIDES {
        sparks(&mut m, &format!("lexMota{side}"), &format!("lexLlano{side}"), spot(k, 0.8, 11.6, 0.0), 4, 7.0, 0.34, [ARCANE.glow(1.0), ARCANE.glow(0.6)], 0.9 + own(0) * 0.6);
    }
    m
}

// --- el dragón ---

/// Dragón chino: uno solo, de jade y oro, enroscado en el brazo derecho. Se desliza
/// por él, respira y mira alrededor. A ratos da una vuelta entera, se le encienden
/// las escamas y escupe fuego.
pub fn dragon() -> Model {
    let mut m = base("hand-dragon", 6.4);
    let c = C.turn();
    // 0: enfadado; 1: hasta dónde le llega la luz; 2: el fuego; 3: por dónde va.
    m.before.push(C.set(0, arc(&c, 0.34, 0.46, 0.84, 0.95) * C.now()));
    m.before.push(C.set(1, keys(&c, &[(0.04, 0.0), (0.4, 1.3), (0.86, 1.3), (0.97, 0.0)]) * C.now()));
    m.before.push(C.set(2, arc(&c, 0.48, 0.54, 0.76, 0.84) * C.now()));
    m.before.push(C.set(3, sin(life() * 26.0) * 20.0 + sin(life() * 41.0) * 8.0 + smooth(clamp((&c - 0.05) * 2.7, 0.0, 1.0)) * 360.0));
    let (k, side) = SIDES[1];
    let air = format!("lexAire{side}");
    let gold = solid(OLDGOLD, 0.66, 3);
    // Una escama: filas al tresbolillo, con la tripa de oro.
    let row = |a: &Along| {
        let n = (a.d * 1.6).floor();
        ((a.v * 1.7 + (n % 2.0) * 0.5).rem_euclid(1.0), (a.d * 1.6).rem_euclid(1.0))
    };
    let scale = move |a: &Along| {
        let (x, y) = row(a);
        if matches!(a.spot.face, Face::North | Face::Down) {
            OLDGOLD.at(0.42 + if (a.d * 1.5).rem_euclid(1.0) < 0.3 { -0.24 } else { 0.1 })
        } else if x < 0.2 {
            JADE.at(0.2)
        } else {
            JADE.at(0.5 + if y > 0.62 { 0.3 } else if y < 0.24 { -0.16 } else { 0.0 } + if a.v < -0.6 { 0.1 } else { 0.0 })
        }
    };
    let glow = move |a: &Along| {
        let (x, y) = row(a);
        if y > 0.62 || x < 0.2 { lit(0xB8FFD8) } else { CLEAR }
    };
    let line = helix(k, |t| 3.2 + (1.0 - t) * 0.05, [24.0, 15.3], 0.14, 1.88, 28);
    let size = |t: f32| [0.6 + (t * 1.3).min(1.0) * 1.55, 0.5 + (t * 1.3).min(1.0) * 1.2];
    let axis = spot(k, 0.0, 19.0, 0.0);
    // Siete tramos que lo siguen uno detrás de otro: así repta.
    for j in 0..7 {
        let f = j as f32;
        let part = &line[j * 4..=j * 4 + 4];
        let from = f / 7.0;
        let me = format!("lexTramo{j}");
        let b = m.bone(&me, &air, axis);
        b.rotates("", own(3) * k + sin(life() * 84.0 - (6.0 - f) * 42.0) * 3.2, "").moves("", sin(life() * 84.0 - (6.0 - f) * 42.0 + 90.0) * 0.16, "").scales(1.0 + sin(life() * 96.0 - f * 50.0) * 0.018);
        wound(b, k, part, move |t| size(from + t / 7.0), scale);
        // La cresta, de fuego.
        for i in [1, 3] {
            let n = j * 4 + i;
            let (p, d) = (line[n], unit(minus(line[n + 1], line[n])));
            let out = outward(k, p);
            let at = plus(p, times(out, size(n as f32 / 28.0)[1] * 0.45));
            thorn(b, at, plus(at, minus(times(out, 1.05), times(d, 0.95))), 0.62, 2, &solid(FLAMEHAIR, 0.5 + (i % 2) as f32 * 0.14, 3));
        }
        let b = m.bone(&format!("lexEscama{j}"), &me, spot(k, 0.0, part[2][1], 0.0));
        b.scales(shown(below(0.05 + f * 0.15, own(1))));
        wound(b, k, part, move |t| size(from + t / 7.0).map(|v| v + 0.1), glow);
    }
    // El mechón de la cola.
    let end = unit(minus(line[0], line[1]));
    let b = m.bone("lexCola", "lexTramo0", line[0]);
    b.rotates(sin(life() * 130.0) * 12.0, sin(life() * 104.0) * 12.0, "");
    for (n, lean) in [(0, 0.9), (1, 0.0), (2, -0.7)] {
        thorn(b, line[0], plus(line[0], plus(times(end, 2.8 - n as f32 * 0.3), [0.0, lean + 0.7, 0.0])), 0.8, 3, &solid(FLAMEHAIR, 0.5 + n as f32 * 0.1, 3));
    }
    // Dos patas agarradas al brazo, con sus uñas.
    for (n, j, up) in [(9usize, 2, 1.0f32), (20, 5, -1.0)] {
        let p = line[n];
        let (out, d) = (outward(k, p), unit(minus(line[n + 1], line[n])));
        let knee = plus(p, plus(times(out, 0.75), [0.0, up * 1.5, 0.0]));
        let foot = plus(p, plus(times(out, 0.15), plus(times(d, 1.1), [0.0, up * 2.3, 0.0])));
        let b = m.bone(&format!("lexPata{n}"), &format!("lexTramo{j}"), p);
        b.rotates(sin(life() * 84.0 - n as f32 * 20.0) * 5.0, "", "");
        limb(b, &[p, knee, foot], out, |t| [0.95 - t * 0.25; 2], |a| JADE.at(0.52 + daylight(a.spot.face) + if (a.d * 2.0).rem_euclid(1.0) < 0.3 { -0.18 } else { 0.0 }));
        for h in [-1.0f32, 0.0, 1.0] {
            thorn(b, foot, plus(foot, plus(times(d, 0.9 - h.abs() * 0.2), plus(times(out, -0.1), [0.0, h * 0.75, 0.0]))), 0.36, 2, &gold);
        }
    }
    // La cabeza: mira hacia fuera, por encima del puño.
    let at = plus(line[28], times(outward(k, line[28]), 0.5));
    let head = "lexCabeza";
    let b = m.bone(head, "lexTramo6", at);
    b.turn(aim(unit([k, 0.25, -0.2]), unit([-0.3 * k, 1.0, 0.35])));
    b.rotates(sin(life() * 66.0) * 4.0 - own(0) * 9.0 - hit() * 12.0, sin(life() * 47.0) * 9.0 + sin(life() * 29.0) * 6.0, sin(life() * 38.0) * 4.0).scales(1.16 + own(0) * 0.12);
    let face = |base: f32| brush(move |s| JADE.at(base + daylight(s.face) + if s.y == 0 && s.face.side() { 0.2 } else { 0.0 } + if (s.x + s.y * 2) % 5 == 0 { -0.12 } else { 0.0 }));
    let p = |x: f32, y: f32, z: f32| plus(at, [x, y, z]);
    b.block(p(0.0, 0.35, -0.5), [2.5, 1.8, 2.7], &face(0.5)).block(p(0.0, 0.25, -2.5), [1.8, 1.05, 2.0], &face(0.62));
    b.block(p(0.0, 0.85, -3.3), [1.5, 0.5, 0.8], &gold);
    for h in [1.0f32, -1.0] {
        b.block(p(h * 0.85, 1.25, -1.35), [0.85, 0.5, 1.5], &gold);
        thorn(b, p(h * 0.7, -0.2, -3.2), p(h * 0.75, -1.2, -3.3), 0.42, 2, &solid(PALE, 0.8, 2));
        // Astas, con su punta de más.
        let horn = curve(&[p(h * 0.8, 1.1, 0.2), p(h * 1.4, 2.2, 1.4), p(h * 1.7, 2.6, 3.2)], 4);
        limb(b, &horn, UP, |t| [0.62 - t * 0.36; 2], |a| OLDGOLD.at(0.6 + daylight(a.spot.face) + if (a.d * 1.6).rem_euclid(1.0) < 0.3 { -0.2 } else { 0.0 }));
        thorn(b, horn[2], plus(horn[2], [h * 0.9, 0.9, 0.3]), 0.45, 2, &gold);
    }
    let b = m.bone("lexOjos", head, p(0.0, 0.75, -1.5));
    b.motion.scale = [(1.0 + own(0) * 0.3).into(), (max(1.0 + own(0) * 0.35 - clamp(sin(life() * 57.0) * 30.0 - 29.0, 0.0, 0.95), 0.05)).into(), (1.0 + own(0) * 0.3).into()];
    for h in [1.0f32, -1.0] {
        b.block(p(h * 1.22, 0.75, -1.5), [0.24, 0.55, 0.75], &lamp(0xFF9A20, 0xFFF2B0));
    }
    // La melena, a los lados y por la nuca, que se riza.
    for (i, (x, y, dx, dy)) in [(1.2, 0.9, 1.5, 0.9), (-1.2, 0.9, -1.5, 0.9), (1.3, -0.1, 1.9, -0.5), (-1.3, -0.1, -1.9, -0.5), (0.0, 1.2, 0.0, 1.5)].into_iter().enumerate() {
        let (f, from) = (i as f32, p(x, y, 0.8));
        let b = m.bone(&format!("lexMelena{i}"), head, from);
        b.rotates(sin(life() * 118.0 + f * 70.0) * 9.0, sin(life() * 97.0 + f * 50.0) * 9.0, "").scales(1.0 + own(0) * 0.3 + min(pace(), 1.2) * 0.15);
        thorn(b, from, plus(from, [dx, dy, 2.6]), 1.15, 3, &brush(|s| FLAMEHAIR.at(0.5 + daylight(s.face) + if s.x % 2 == 0 { 0.16 } else { -0.08 })));
    }
    // La mandíbula, con su barba.
    let hinge = p(0.0, -0.35, -0.2);
    let b = m.bone("lexBoca", head, hinge);
    b.rotates(-4.0 - own(0) * 34.0 + sin(life() * 74.0) * 2.0 - hit() * 26.0, "", "");
    b.block(p(0.0, -0.6, -1.8), [1.6, 0.5, 3.0], &solid(OLDGOLD, 0.44, 5));
    thorn(b, p(0.0, -0.8, -2.8), p(0.0, -2.2, -2.3), 0.7, 2, &solid(FLAMEHAIR, 0.55, 4));
    // Los bigotes: dos hilos de oro que ondean.
    for (h, s) in [(1.0f32, 'a'), (-1.0, 'b')] {
        let (mut parent, mut from) = (head.to_string(), p(h * 0.85, 0.35, -3.1));
        for i in 0..4 {
            let f = i as f32;
            let me = format!("lexBigote{s}{i}");
            let to = plus(from, times(unit([h * (0.9 - f * 0.2), 0.35, 0.35 + f * 0.35]), 1.15));
            let b = m.bone(&me, &parent, from);
            b.rotates(sin(life() * 130.0 - f * 55.0 + h * 40.0) * (6.0 + f * 3.0), sin(life() * 101.0 - f * 48.0) * (6.0 + f * 3.0), "");
            beam(b, from, to, BACK, [0.28 - f * 0.03; 2], 0.05, &solid(OLDGOLD, 0.82, 2));
            (parent, from) = (me, to);
        }
    }
    // El fuego que escupe: tres llamas tumbadas, una detrás de otra.
    for i in 0..3 {
        let f = i as f32;
        let from = p(0.0, -0.2, -3.2 - f * 1.3);
        let b = m.bone(&format!("lexFuego{i}"), head, from);
        b.turn([90.0, 0.0, 0.0]).rotates("", life() * (90.0 + f * 40.0), "").scales(grown(own(2) * (1.0 + sin(life() * 340.0 + f * 110.0) * 0.14)));
        flame(b, from, 2.0 + f * 1.1, 5.4 + f * 1.2, FIRE, 51 + i as u32);
    }
    sparks(&mut m, "lexChispa", head, p(0.0, 0.0, -5.0), 5, 6.0, 0.5, [EMBER.glow(1.0), EMBER.glow(0.6)], own(2));
    m
}

// --- shurikens ---

/// Una estrella de cuatro puntas con filo: negra por dentro y clara en el borde.
fn star([x, y]: [f32; 2], size: f32) -> Rgba {
    let r = x.hypot(y);
    let a = y.atan2(x);
    // Cada punta, curvada hacia un lado, como un molinillo.
    let turn = (a + r * 0.11).rem_euclid(TAU / 4.0);
    let part = (turn - TAU / 8.0).abs() / (TAU / 8.0);
    let edge = size * (0.36 + 0.64 * part.powf(2.6));
    if r > edge || r < size * 0.13 {
        CLEAR
    } else if edge - r < size * 0.075 + 0.14 {
        NIGHTSTEEL.at(0.94)
    } else if r < size * 0.24 {
        NIGHTSTEEL.at(0.7)
    } else {
        NIGHTSTEEL.at(0.3 + if turn < TAU / 8.0 { 0.2 } else { 0.0 })
    }
}
/// Shuriken gigante: en una sola mano. Gira pegado al antebrazo, con tres pequeños
/// alrededor. A ratos sale volando, corta el aire en círculo y vuelve.
pub fn shuriken() -> Model {
    let mut m = base("hand-shuriken", 5.2);
    let c = C.turn();
    // 0: lejos de la mano; 1: por qué parte del círculo va; 2: el tirón de antes.
    m.before.push(C.set(0, arc(&c, 0.16, 0.26, 0.74, 0.86) * C.now()));
    m.before.push(C.set(1, smooth(clamp((&c - 0.2) * 1.7, 0.0, 1.0)) * 720.0));
    m.before.push(C.set(2, arc(&c, 0.03, 0.12, 0.14, 0.2) * C.now()));
    let (k, side) = SIDES[0];
    let flat = calm(&mut m, k, side);
    let at = spot(k, 3.0, 15.0, 0.0);
    let big = "lexGrande";
    let b = m.bone(big, &flat, at);
    // Vuela por fuera: un círculo que empieza y acaba en el brazo.
    b.moves(own(0) * ((1.0 - cos(own(1))) * (5.4 * k) + 1.4 * k), sin(life() * 71.0) * 0.35 + own(0) * -1.8 - own(2) * 1.0, own(0) * sin(own(1)) * -6.4 + own(2) * 1.6);
    b.rotates(own(0) * 0.0 + sin(life() * 47.0) * 4.0, (sin(life() * 33.0) * 14.0 - 24.0) * (k * (1.0 - own(0))), own(0) * (74.0 * k)).scales(1.0 + own(0) * 0.1 + hit() * 0.18);
    let b = m.bone("lexHoja", big, at);
    b.rotates(life() * 118.0 + own(1) * 3.0 + own(2) * 160.0, "", "");
    let turn = [0.0, k * -90.0, 0.0];
    cutout(b, at, turn, [[-4.9, -4.9], [4.9, 4.9]], 0.0, 0.42, GRAIN, |p, _| star(p, 4.85));
    // El centro: un aro de latón con cuero rojo, por los dos lados.
    for x in [-0.32, 0.32] {
        sheet(b, plus(at, [x, 0.0, 0.0]), turn, [1.35; 2], 0.1, |[x, y], _| {
            let r = x.hypot(y);
            if r > 1.3 || r < 0.62 { CLEAR } else if r > 1.0 { OLDGOLD.at(0.74) } else { SILK.at(if (y.atan2(x) / TAU * 10.0).rem_euclid(1.0) < 0.5 { 0.6 } else { 0.36 }) }
        });
    }
    // El corte en el aire, solo mientras vuela.
    let b = m.bone("lexCorte", big, at);
    b.rotates(life() * 830.0, "", "").scales(grown(own(0)));
    hoop(b, at, [0.0, 5.0, 0.0], [0.0, 0.0, 5.0], 12, [0.0, 0.7], [0.16, 0.34], |a| if a.v.abs() > 1.0 - a.t * 0.8 { CLEAR } else { lit(if a.t < 0.3 { 0xF4F9FF } else if a.t < 0.65 { 0xB8C8DE } else { 0x76869E }) });
    // Los pequeños.
    for i in 0..3 {
        let f = i as f32;
        let p = spot(k, 0.4, 12.6 + f * 2.5, 0.0);
        let me = format!("lexChico{i}");
        let a = life() * (118.0 * -k) + f * 120.0;
        let b = m.bone(&me, &flat, p);
        orbit(b, k, &a, [3.4, 4.3], sin(life() * 77.0 + f * 100.0) * 0.6);
        b.rotates(16.0 + sin(life() * 90.0 + f * 60.0) * 14.0, life() * 520.0, "").scales(0.9 + own(0) * 0.3);
        cutout(b, p, [-90.0, 0.0, 0.0], [[-1.5, -1.5], [1.5, 1.5]], 0.0, 0.24, GRAIN, |p, _| star(p, 1.48));
    }
    glint(&mut m, "lexDestello", &flat, plus(at, [k * 0.8, 1.6, -1.2]), 5.0, 0xE6F2FF, (arc(&c, 0.09, 0.13, 0.15, 0.22) + arc(&c, 0.85, 0.88, 0.9, 0.97)) * C.now());
    m
}

// --- almas ---

/// Un espectro: cráneo hueco, boca abierta y cola de humo. Mira hacia adelante.
fn wraith(m: &mut Model, name: &str, parent: &str, at: V3, k: f32, seed: u32) {
    let [x, y, z] = at;
    let face = brush(move |s| {
        let (px, py) = ((s.at[0] - x) / k, (s.at[1] - y) / k);
        if s.face == Face::North {
            let a = px.abs();
            let eye = (0.2..0.78).contains(&a) && (-0.1 + a * 0.24..0.52 + a * 0.12).contains(&py);
            let mouth = a < 0.36 && (-1.15..-0.42).contains(&py);
            if eye || mouth { return lit(0x02110F); }
        }
        // Se deshace por detrás.
        let gone = cloud(px * 2.4 + s.at[2] * 1.6, py * 2.0, seed) + (s.at[2] - z) / k * 0.4;
        if gone > 0.86 { CLEAR } else { GHOST.glow(0.8 + py * 0.14 + if s.edge() { 0.12 } else { -0.05 }) }
    });
    let b = m.bone(name, parent, at);
    b.block(at, [2.0 * k, 2.0 * k, 1.8 * k], &face).block(plus(at, [0.0, -1.0 * k, -0.1 * k]), [1.3 * k, 1.0 * k, 1.3 * k], &face);
    let from = plus(at, [0.0, -0.2 * k, 0.4 * k]);
    let b = m.bone(&format!("{name}Cola"), name, from);
    b.turn([-82.0, 0.0, 0.0]).rotates(sin(life() * 150.0 + seed as f32 * 40.0) * 12.0, "", sin(life() * 121.0 + seed as f32 * 70.0) * 14.0);
    flame(b, from, 2.5 * k, 5.6 * k, GHOST, seed);
}
/// Almas en pena: dos rondan cada mano, con la boca abierta. A ratos se juntan y se
/// vuelven una calavera de verdad, que grita.
pub fn souls() -> Model {
    let mut m = base("hand-souls", 5.8);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.12, 0.3, 0.8, 0.92) * C.now()));
    m.before.push(C.set(1, arc(&c, 0.36, 0.44, 0.68, 0.78) * (0.8 + sin(&c * 3100.0) * 0.2) * C.now()));
    m.before.push(C.set(2, clamp((&c - 0.38) * 2.6, 0.0, 1.0) * C.now()));
    for (k, side) in SIDES {
        let flat = calm(&mut m, k, side);
        licking(of(&mut m, &format!("lexAire{side}")), k, 11.6, 6.4, 4.76, GHOST, if k > 0.0 { 9 } else { 23 });
        blaze(&mut m, &format!("lexLlama{side}"), &flat, k, &[[1.6, 11.2, 0.8, 3.0, 4.8], [-0.2, 11.0, -1.2, 3.4, 4.6]], GHOST, 27, own(0) * 0.6);
        for i in 0..2 {
            let f = i as f32;
            let at = spot(k, 0.9, 13.2 + f * 4.4, 0.0);
            let ring = format!("lexRonda{side}{i}");
            let a = life() * (74.0 + f * 17.0) + f * 180.0 + k * 40.0;
            let near_ = 1.0 - own(0) * 0.85;
            m.bone(&ring, &flat, at).moves(cos(&a) * (3.7 * k) * &near_, sin(life() * 82.0 + f * 110.0) * 1.3 - own(0) * (f * 3.6 + 0.6), sin(&a) * 4.7 * &near_).rotates("", 180.0 - &a * k, "").scales(grown(1.0 - own(0) * 0.96));
            wraith(&mut m, &format!("lexAlma{side}{i}"), &ring, at, 0.92 - f * 0.14, 3 + i as u32 * 6 + if k > 0.0 { 0 } else { 3 });
            of(&mut m, &format!("lexAlma{side}{i}")).rotates(sin(life() * 90.0 + f * 60.0) * 12.0 - 8.0, "", sin(life() * 71.0 + f * 80.0) * 12.0);
        }
        // Todas juntas.
        let at = spot(k, 3.7, 14.2, -0.8);
        let name = format!("lexCalavera{side}");
        let all = format!("lexJuntas{side}");
        m.bone(&all, &flat, at).scales(grown(own(0) * (1.0 + own(1) * 0.12))).moves(0.6 * k, own(0) * 0.8, "").rotates("", sin(life() * 60.0) * 8.0, own(1) * buzz(1900.0, 0.0) * 4.0);
        skull(&mut m, &name, &all, at, 0.98, 1.1, GHOST, [0xFFFFFF, 0xE8FFF8]);
        of(&mut m, &format!("{name}Boca")).rotates(own(1) * -36.0 - 3.0, "", "");
        for (i, (x, z, wide, tall)) in [(0.0, 1.2, 3.4, 5.6), (1.1, 0.5, 2.2, 4.2), (-1.1, 0.5, 2.2, 4.4)].into_iter().enumerate() {
            let p = plus(at, [x, 0.6, z]);
            let b = m.bone(&format!("lexMelena{side}{i}"), &all, p);
            b.rotates(-22.0 + sin(life() * 170.0 + i as f32 * 90.0) * 7.0, "", sin(life() * 140.0 + i as f32 * 60.0) * 6.0);
            flame(b, p, wide, tall, GHOST, 41 + i as u32);
        }
        wave_ring(&mut m, &format!("lexGrito{side}"), &flat, plus(at, [0.0, -1.0, 0.0]), [[7.6, 0.0, 0.0], [0.0, 0.0, 7.6]], 0.5, GHOST, own(2));
        sparks(&mut m, &format!("lexMota{side}"), &flat, spot(k, 0.6, 13.0, 0.0), 3, 9.0, 0.44, [GHOST.glow(0.95), GHOST.glow(0.6)], M::N(0.9));
    }
    m
}

// --- la zarpa ---

/// Zarpa fantasma: una mano enorme de energía alrededor de la derecha, con la tuya
/// dentro. Mueve los dedos a su aire. A ratos se abre y da un zarpazo.
pub fn claw() -> Model {
    let mut m = base("hand-claw", 5.2);
    let c = C.turn();
    // 0: abierta (1) o cerrada (menos de 0); 1: el zarpazo.
    m.before.push(C.set(0, keys(&c, &[(0.05, 0.0), (0.26, 1.0), (0.42, 1.0), (0.48, -1.0), (0.66, -0.8), (0.9, 0.0)]) * C.now() - hit() * 0.5));
    m.before.push(C.set(1, clamp((&c - 0.43) * 4.2, 0.0, 1.0) * C.now()));
    let (k, side) = SIDES[1];
    let air = format!("lexAire{side}");
    // Hueca: el borde encendido, vetas por dentro y se ve lo que hay detrás.
    let veil = |seed: u32, full: f32| {
        brush(move |s| {
            let [u, v] = skin(s);
            let vein = boil(s.time, |t| (cloud(u * 0.9 + seed as f32, v * 0.8 - t * 3.0, seed) - cloud(u * 0.9 + 6.0, v * 0.8 - t * 3.0, seed ^ 5)).abs());
            if s.edge() { GHOST.glow(0.97) } else if s.x == 1 || s.y == 1 || s.x == s.w - 2 || s.y == s.h - 2 { GHOST.glow(0.62) } else if vein < full { GHOST.glow(0.42) } else { CLEAR }
        })
    };
    // La palma no tiene forma fija: es niebla que cae por el puño y, en los nudillos,
    // se vuelve dedos.
    let mist = brush(|s| {
        let (u, h) = (round(s, SIDES[1].0, 5.5), s.at[1] - 10.9);
        let flow = boil(s.time, |t| cloud(u * 1.15, h * 0.42 + t * 3.0, 6));
        let top = 2.6 + cloud(u * 0.7, 4.0, 8) * 4.4;
        // Cuatro bultos por lado: uno en cada dedo.
        let knuckle = 0.5 + (u / 5.5 * 4.0 * std::f32::consts::PI).sin().abs() * 0.9;
        if h > top { CLEAR } else if h < knuckle { GHOST.glow(if h > knuckle - 0.34 { 0.98 } else { 0.72 }) } else if flow > 0.6 { GHOST.glow(0.95 - h * 0.08) } else if flow > 0.5 { GHOST.glow(0.62 - h * 0.05) } else { CLEAR }
    });
    // El antebrazo: llamas pegadas.
    licking(of(&mut m, &air), k, 13.6, 9.0, 4.9, GHOST, 17);
    let palm = "lexPalma";
    let at = spot(k, 0.0, 14.2, 0.0);
    let b = m.bone(palm, &air, at);
    b.scales(1.0 + sin(life() * 80.0) * 0.02 + own(0) * 0.07).rotates("", "", own(0) * (-7.0 * k));
    b.block(spot(k, 0.1, 13.9, 0.0), [5.5, 6.0, 5.5], &mist).only(&WALLS);
    for (i, z) in [-2.1f32, -0.7, 0.7, 2.1].into_iter().enumerate() {
        let f = i as f32;
        // Tres falanges, la última una garra curva.
        let (mut parent, mut p) = (palm.to_string(), spot(k, 0.5, 11.1, z));
        for j in 0..3 {
            let g = j as f32;
            let me = format!("lexDedo{i}{j}");
            let b = m.bone(&me, &parent, p);
            let curl = 15.0 + g * 5.0 + sin(life() * 88.0 - f * 46.0 - g * 30.0) * 7.0 - own(0) * (19.0 + g * 5.0);
            b.rotates(if j == 0 { own(0) * (z * 4.4) + sin(life() * 53.0 + f * 40.0) * 2.0 } else { M::N(0.0) }, "", curl * k);
            let tall = [2.5, 2.1, 0.0][j];
            if j < 2 {
                b.block(plus(p, [0.0, -tall / 2.0 - 0.05, 0.0]), [1.42 - g * 0.1, tall, 1.28 - g * 0.08], &veil(12 + i as u32 + j as u32 * 4, 0.1));
            } else {
                let tip = curve(&[p, plus(p, [0.1 * k, -1.2, 0.0]), plus(p, [-0.35 * k, -2.5, 0.0]), plus(p, [-1.2 * k, -3.6, 0.0])], 5);
                limb(b, &tip, BACK, |t| [1.24 * (1.0 - t * 0.84), 1.2 * (1.0 - t * 0.84)], |a| GHOST.glow(0.66 + a.t * 0.4 + if a.v < -0.4 { 0.16 } else { 0.0 }));
            }
            (parent, p) = (me, plus(p, [0.0, -tall, 0.0]));
        }
    }
    // El pulgar, por delante.
    let p = spot(k, -0.4, 13.0, -2.5);
    let b = m.bone("lexPulgar", palm, p);
    b.rotates(own(0) * 16.0 + sin(life() * 71.0) * 5.0 - 6.0, "", "");
    let thumb = curve(&[p, plus(p, [0.0, -0.9, -1.4]), plus(p, [0.0, -2.8, -2.0]), plus(p, [-0.6 * k, -4.6, -1.6])], 6);
    limb(b, &thumb, [k, 0.0, 0.0], |t| [1.35 * (1.0 - t * 0.8), 1.35 * (1.0 - t * 0.8)], |a| if a.t < 0.5 && a.v.abs() < 0.4 && (a.d * 2.0).rem_euclid(1.0) < 0.5 { GHOST.glow(0.36) } else { GHOST.glow(0.62 + a.t * 0.4) });
    // El zarpazo: tres medias lunas que cruzan por delante y se apagan.
    let flat = calm(&mut m, k, side);
    let at = spot(k, 1.0, 10.0, -5.2);
    let b = m.bone("lexZarpazo", &flat, at);
    b.scales(grown(arc(&own(1), 0.02, 0.2, 0.5, 0.96) * 1.1)).rotates("", "", (own(1) * 70.0 - 50.0) * k).moves("", own(1) * -2.0, own(1) * -1.4);
    sheet(b, at, [0.0; 3], [5.6; 2], 0.12, |[x, y], _| {
        for i in 0..3 {
            let (cx, r) = (-3.4 + i as f32 * 2.0, 5.4);
            let far = (x - cx + 4.2).hypot(y);
            let thick = 0.5 * (1.0 - (y / 4.6).powi(2));
            if (far - r).abs() < thick { return GHOST.glow(if (far - r).abs() < thick * 0.45 { 1.0 } else { 0.66 }); }
        }
        CLEAR
    });
    sparks(&mut m, "lexMota", &flat, spot(k, 0.4, 12.0, 0.0), 5, 10.0, 0.46, [GHOST.glow(0.98), GHOST.glow(0.6)], M::N(1.0));
    m
}

// --- hojas de arce ---

const LEAF: [&str; 13] = [
    "......a......",
    ".....aba.....",
    ".....aba.....",
    ".a..aabaa..a.",
    ".aaaabbbaaaa.",
    "..abbbcbbba..",
    "aabbbbcbbbbaa",
    ".aabbcccbbaa.",
    "...abbcbba...",
    "..aabbcbbaa..",
    "...aa.c.aa...",
    "......c......",
    "......c......",
];
/// Hojas de arce: un remolino de otoño alrededor de cada brazo. A ratos el viento
/// las lanza hacia arriba y vuelven a caer despacio.
pub fn leaves() -> Model {
    let mut m = base("hand-leaves", 6.0);
    let c = C.turn();
    m.before.push(C.set(0, keys(&c, &[(0.04, 0.0), (0.2, -0.3), (0.34, 1.0), (0.6, 0.8), (0.96, 0.0)]) * C.now()));
    m.before.push(C.set(1, smooth(clamp((&c - 0.12) * 1.3, 0.0, 1.0)) * 1080.0));
    for (k, side) in SIDES {
        let flat = calm(&mut m, k, side);
        for i in 0..7 {
            let f = i as f32;
            let at = spot(k, 0.9, 11.6 + f * 1.3, 0.0);
            let b = m.bone(&format!("lexHoja{side}{i}"), &flat, at);
            let a = life() * ((62.0 + (i % 3) as f32 * 9.0) * k) + own(1) * k + f * 137.0;
            let far = 1.0 + own(0) * 0.42 + hit() * 0.3;
            b.moves(cos(&a) * ((3.3 + (i % 2) as f32 * 0.8) * k) * &far, sin(life() * (70.0 + f * 9.0) + f * 60.0) * 1.1 + own(0) * (1.0 + f * 0.7), sin(&a) * (4.2 + (i % 2) as f32 * 0.7) * &far);
            b.rotates(sin(life() * (131.0 + f * 7.0) + f * 40.0) * 46.0 - 30.0, &a * -1.0, sin(life() * 97.0 + f * 80.0) * 38.0);
            b.scales(0.9 + (i % 3) as f32 * 0.16);
            let tone = (i % 4) as f32 * 0.13;
            let art = letters(&LEAF, &[('a', [1, 0, 0, 255]), ('b', [2, 0, 0, 255]), ('c', [3, 0, 0, 255])], [0.0, 0.0], 0.25);
            sheet(b, at, [0.0; 3], [1.625; 2], 0.12, move |p, _| match art(p)[0] {
                1 => MAPLE.glow(0.3 + tone),
                2 => MAPLE.glow(0.5 + tone),
                3 => MAPLE.glow(0.84),
                _ => CLEAR,
            });
        }
        // Dos hilos de viento que las llevan.
        let b = m.bone(&format!("lexViento{side}"), &format!("lexAire{side}"), spot(k, 0.0, 15.0, 0.0));
        b.rotates("", (life() * 95.0 + own(1)) * -k, "").scales(1.0 + own(0) * 0.3);
        for from in [0.0, 0.5] {
            let line = helix(k, |_| 3.5, [12.0, 18.0], from, 0.62, 9);
            wound(b, k, &line, |t| [0.42 * (1.0 - (t * 2.0 - 1.0).abs()) + 0.06, 0.06], |a| lit(if a.t < 0.5 { 0xFFE9C0 } else { 0xFFC98A }));
        }
    }
    m
}

// --- talismanes ---

/// Lo escrito en un talismán: un sello arriba, trazos de pincel y un borde.
fn charm([x, y]: [f32; 2], seed: u32) -> Rgba {
    let (a, u) = (x.abs(), y / 1.9);
    if a > 0.86 || u.abs() > 0.98 { return CLEAR; }
    let ink = Ramp([0x5A0606, 0x8E0C0C, 0xC21414, 0xE02A20, 0xF25A40, 0xFFB090]);
    let row = ((u + 1.0) * 5.5) as i32;
    let stroke = (-0.72..0.36).contains(&u) && {
        let v = ((u + 1.0) * 5.5).fract();
        let kind = (chance(row, 2, seed) * 4.0) as i32;
        match kind {
            0 => v > 0.55 && a < 0.55,
            1 => a < 0.13 || (v > 0.7 && a < 0.4),
            2 => (a - v * 0.5).abs() < 0.14,
            _ => (a - 0.42).abs() < 0.12 || (v < 0.3 && a < 0.42),
        }
    };
    let seal = { let q = (x).hypot((u - 0.66) * 1.9); (0.3..0.46).contains(&q) || q < 0.13 };
    if a > 0.72 || u.abs() > 0.92 { ink.glow(0.42) } else if stroke || seal { ink.glow(0.5) } else { lit(if chance((x * 6.0) as i32, (y * 6.0) as i32, seed) > 0.84 { 0xEBD9A2 } else { 0xF8EBC0 }) }
}
/// Talismanes: en una sola mano. Seis papeles con conjuros que flotan alrededor del
/// brazo. A ratos se ponen en corro, se encienden uno a uno y arden.
pub fn talismans() -> Model {
    let mut m = base("hand-talisman", 6.0);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.06, 0.22, 0.78, 0.94) * C.now()));
    m.before.push(C.set(1, smooth(clamp((&c - 0.1) * 1.25, 0.0, 1.0)) * 720.0));
    m.before.push(C.set(2, clamp((&c - 0.68) * 3.6, 0.0, 1.0) * C.now()));
    let (k, side) = SIDES[0];
    let flat = calm(&mut m, k, side);
    for i in 0..6 {
        let f = i as f32;
        let at = spot(k, 0.9, 14.6, 0.0);
        let a = life() * (47.0 * k) + own(1) * k + f * 60.0;
        let me = format!("lexPapel{i}");
        let b = m.bone(&me, &flat, at);
        let high = ((i % 3) as f32 - 1.0) * 2.3;
        b.moves(cos(&a) * (3.5 * k) * (1.0 + own(0) * 0.42), high * (1.0 - own(0)) + sin(life() * 73.0 + f * 80.0) * 0.6 + own(0) * 0.8, sin(&a) * 4.5 * (1.0 + own(0) * 0.42));
        // De cara hacia fuera, y ondea como lo que es: papel.
        b.rotates(sin(life() * 104.0 + f * 70.0) * (11.0 * 1.0) * (1.0 - own(0) * 0.7) + min(pace(), 1.2) * 20.0, 90.0 * -k - &a * k, sin(life() * 83.0 + f * 50.0) * 9.0 * (1.0 - own(0) * 0.7));
        sheet(b, at, [0.0; 3], [0.88, 1.92], 0.08, move |p, _| charm(p, 3 + i as u32 * 7));
        // La luz de lo escrito, y el fuego.
        let when = 0.2 + f * 0.075;
        let b = m.bone(&format!("{me}l"), &me, at);
        b.scales(shown(both(below(when, &c * C.now()), below(&c, 0.76))));
        sheet(b, at, [0.0; 3], [0.95, 1.98], 0.18, move |p, _| {
            let ink = charm(p, 3 + i as u32 * 7);
            if ink[3] == 0 || ink[1] > 150 { CLEAR } else { lit(if p[0].abs() > 0.7 { 0xFF7A2A } else { 0xFFE28A }) }
        });
        let from = plus(at, [0.0, -1.7, 0.0]);
        let b = m.bone(&format!("{me}f"), &me, from);
        b.scales(grown(arc(&c, 0.5 + f * 0.035, 0.6 + f * 0.035, 0.74, 0.84) * C.now() * (1.0 + sin(life() * 320.0 + f * 80.0) * 0.12)));
        flame(b, from, 2.3, 4.8, FIRE, 61 + i as u32);
    }
    // El cordón rojo de la muñeca, con dos borlas.
    let hand = format!("lexMano{side}");
    let red = solid(SILK, 0.6, 3);
    cuff(of(&mut m, &hand), k, 15.4, 0.42, 4.72, &red);
    for (n, z) in [(0, 0.5f32), (1, -0.5)] {
        let p = spot(k, 2.5, 15.3, z);
        let b = m.bone(&format!("lexBorla{n}"), &hand, p);
        b.rotates(level(k) + sin(life() * 90.0 + z * 90.0) * 7.0 + min(pace(), 1.2) * 24.0, "", -4.0 * k);
        b.cube([p[0] - 0.1, p[1] - 1.5 - n as f32 * 0.6, p[2] - 0.1], [0.2, 1.5 + n as f32 * 0.6, 0.2], &red);
        b.cube([p[0] - 0.3, p[1] - 3.0 - n as f32 * 0.6, p[2] - 0.3], [0.6, 1.5, 0.6], &brush(|s| if s.y == 0 { OLDGOLD.at(0.8) } else { SILK.at(0.5 + if s.x % 2 == 0 { 0.2 } else { -0.1 }) }));
    }
    burst(&mut m, "lexCeniza", &flat, spot(k, 0.9, 15.0, 0.0), 12, 10.0, 0.5, [EMBER.glow(1.0), INK.at(0.5)], own(2));
    wave_ring(&mut m, "lexOnda", &flat, spot(k, 0.9, 15.0, 0.0), [[8.0, 0.0, 0.0], [0.0, 0.0, 8.0]], 0.45, EMBER, own(2));
    m
}
