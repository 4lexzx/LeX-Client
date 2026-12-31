//! De anime, en el brazo: uno entero de acero, un disco para jugar cartas y las marcas de una
//! maldición.

use super::shell::{around, carve, polish};
use super::*;
use crate::craft::P2;

const PLATED: Ramp = Ramp([0x11141A, 0x333B49, 0x657084, 0x9DAABC, 0xD6DFEA, 0xFFFFFF]);
const TRANSMUTE: Ramp = Ramp([0x0A3C8C, 0x1770E0, 0x3FB0FF, 0x8EDCFF, 0xD4F6FF, 0xFFFFFF]);
const SHELLWHITE: Ramp = Ramp([0x4C5464, 0x7E8798, 0xAFB8C6, 0xD8DEE7, 0xF1F4F8, 0xFFFFFF]);
const CURSED: Ramp = Ramp([0x5A0208, 0x9A0612, 0xE0101E, 0xFF3A3C, 0xFF8E84, 0xFFE8E2]);

/// Cuánto sobresale el brazo de acero en cada punto.
fn steel(side: u8, u: f32, y: f32) -> f32 {
    let (a, joint) = (u.abs(), -0.5);
    // La hombrera, redonda por abajo.
    let cap = if side == 0 { 21.6 + a * a * 0.22 } else { 22.4 };
    if y > cap {
        return if y > 23.9 && a > 1.9 { 0.0 } else { 1.0 };
    }
    if y > cap - 0.3 {
        return joint;
    }
    if y > 20.6 {
        return if a < 1.8 && side != 3 { 1.0 } else { 0.0 };
    }
    if y > 19.4 {
        // El codo: hueco, con la bisagra a los lados.
        return if side == 0 && u.hypot(y - 20.0) < 1.1 { 1.0 } else { joint };
    }
    if y > 16.2 {
        // El antebrazo: planchas que se estrechan hacia la muñeca, con una ranura de lado a lado.
        let slit = side == 0 && (y - 17.9 - u * 0.62).abs() < 0.16;
        return if slit || a > 1.95 { joint } else if side == 3 { 0.0 } else { 1.0 };
    }
    if y > 15.5 {
        return joint;
    }
    match side {
        0 | 2 if y < 13.5 => {
            // Los dedos, con sus dos falanges.
            let gap = ((u + 2.5) / 1.25).rem_euclid(1.0) * 1.25;
            if (side == 0 && gap < 0.25 && u > -2.2) || (12.5..12.75).contains(&y) { joint } else { 0.0 }
        }
        0 => if a < 1.8 && (13.9..15.2).contains(&y) { 1.0 } else { 0.0 },
        1 => if a < 0.9 && (12.6..15.0).contains(&y) { if (13.7..13.95).contains(&y) { 0.0 } else { 1.0 } } else { 0.0 },
        _ => 0.0,
    }
}
/// Brazo de acero: el derecho, entero, de planchas pulidas, con la hombrera remachada, la
/// bisagra del codo y los dedos articulados. A ratos junta el rayo azul y le sale una hoja del
/// antebrazo.
pub fn automail() -> Model {
    let mut m = base("hand-automail", 5.2);
    let c = C.turn();
    // 0: la hoja; 1: los rayos; 2: el destello.
    m.before.push(C.set(0, keys(&c, &[(0.16, 0.0), (0.24, 1.08), (0.28, 1.0), (0.8, 1.0), (0.88, 0.0)]) * C.now()));
    m.before.push(C.set(1, (arc(&c, 0.03, 0.08, 0.24, 0.32) + arc(&c, 0.74, 0.79, 0.88, 0.94)) * C.now()));
    m.before.push(C.set(2, arc(&c, 0.22, 0.25, 0.28, 0.4) * C.now()));
    let (k, side) = SIDES[1];
    let hand = format!("lexMano{side}");
    let b = m.bone("lexAcero", &hand, spot(k, 0.0, 18.0, 0.0));
    carve(b, k, [11.5, 24.5], steel, |side, [u, y], face, relief| {
        let joint = steel(side, u, y) < -0.1;
        if joint {
            // Por dentro: varillas y cables.
            let rod = (u * 1.6).rem_euclid(1.0);
            return PLATED.at(if (15.5..16.2).contains(&y) || (19.4..20.6).contains(&y) { if rod < 0.3 { 0.34 } else { 0.06 } } else { 0.05 });
        }
        // Remaches: en la hombrera y en el eje del codo.
        let bolt = |c: P2, r: f32| -> Option<f32> {
            let (dx, dy) = (u - c[0], y - c[1]);
            let far = dx.hypot(dy);
            if far < r { Some(0.86 + (dy - dx) * 0.3) } else if far < r + 0.13 { Some(0.14) } else { None }
        };
        let bolts: [P2; 4] = [[-1.55, 23.3], [-0.52, 23.0], [0.52, 23.0], [1.55, 23.3]];
        if face.side() {
            if let Some(t) = bolts.into_iter().find_map(|c| bolt(c, 0.2)).filter(|_| side != 3) {
                return PLATED.at(t);
            }
            if side == 0 && (19.2..21.2).contains(&y) {
                if let Some(t) = bolt([0.0, 20.0], 0.42) { return PLATED.at(t); }
            }
        }
        let worn = (cloud(u * 1.3 + side as f32 * 5.0, y * 1.1, 4) - 0.5) * 0.14;
        PLATED.smooth(0.52 + polish(face, u, 2.3) + relief + worn - if side == 3 { 0.16 } else { 0.0 })
    });
    // La hoja: nace del antebrazo y pasa del puño.
    let root = spot(k, 2.86, 18.8, 0.0);
    let b = m.bone("lexFilo", &hand, root);
    b.motion.scale = [shown(below(0.02, own(0))).to_string(), grown(own(0)).to_string(), "1".into()];
    let line = [(0.0f32, 1.3f32, 0.3f32), (1.2, 2.3, 0.44), (5.0, 2.1, 0.44), (9.4, 1.9, 0.4), (11.4, 1.1, 0.28), (12.6, 0.02, 0.06)].map(|(d, wide, thick)| (plus(root, [0.0, -d, 0.0]), wide, thick));
    blade(b, &line, [0.0, 0.0, 1.0], -0.2, |v, run, _, _| PLATED.smooth(if v > 0.55 { 0.96 } else if v < -0.8 { 0.3 } else { 0.5 + v * 0.2 + (run * 1.1).sin() * 0.05 }));
    let b = m.bone("lexRayos", &hand, spot(k, 1.6, 15.6, 0.0));
    b.scales(grown(own(1) * (1.0 + buzz(1500.0, 0.0) * 0.1))).rotates("", floor(life() * 15.0) * 71.0, "");
    arcs(b, spot(k, 1.6, 15.6, 0.0), 7.6, 0, 5, 5, TRANSMUTE);
    arcs(b, spot(k, 1.6, 15.6, 0.0), 7.6, 2, 9, 5, TRANSMUTE);
    glint(&mut m, "lexDestello", &hand, spot(k, 3.4, 9.6, 0.0), 5.0, 0xE6F6FF, own(2));
    sparks(&mut m, "lexChispa", &hand, spot(k, 1.8, 15.0, 0.0), 5, 7.0, 0.4, [TRANSMUTE.glow(0.9), TRANSMUTE.glow(0.55)], own(1));
    m
}

/// La bandeja del disco, de frente y con la raíz abajo: su borde, y en qué casilla cae.
fn tray([x, y]: P2) -> Option<(f32, Option<(usize, P2)>)> {
    // Se curva un poco, como un ala.
    let bow = (y / 8.8).powi(2) * 0.7;
    let v = x - bow;
    let half = 1.95 - ((1.9 - y) / 1.2).max(0.0) * 0.8;
    let top = 8.8 - (v - 0.4).max(0.0) * 0.8;
    let d = (half - v.abs()).min(top - y).min(y - 0.6);
    if d <= 0.0 { return None; }
    let row = (y - 1.62) / 1.38;
    let cell = (0.0..5.0).contains(&row).then(|| (row as usize, [v / 1.4, (row.fract() - 0.5) * 2.0]));
    Some((d, cell.filter(|(_, [a, b])| a.abs() < 1.0 && b.abs() < 0.86)))
}
/// Disco de duelo: en el antebrazo izquierdo, con el eje redondo y la bandeja plegada a lo
/// largo del brazo. A ratos se abre hacia delante y saca cinco cartas de luz, una a una.
pub fn duel() -> Model {
    const CARDS: [[u32; 2]; 5] = [[0xF2A63C, 0xFFE2A6], [0x2FB59A, 0xB6FFEA], [0xC4588E, 0xFFD0E6], [0x6C7CF0, 0xDCE2FF], [0xF0D048, 0xFFFBD0]];
    let mut m = base("hand-duel", 6.0);
    let c = C.turn();
    // 0: abierto; 1–5: las cartas.
    m.before.push(C.set(0, keys(&c, &[(0.04, 0.0), (0.14, 1.07), (0.18, 1.0), (0.86, 1.0), (0.95, 0.0)]) * C.now()));
    for i in 0..5 {
        let f = i as f32;
        m.before.push(C.set(1 + i, arc(&c, 0.2 + f * 0.07, 0.27 + f * 0.07, 0.78 + f * 0.01, 0.84 + f * 0.01) * C.now()));
    }
    let (k, side) = SIDES[0];
    let hand = format!("lexMano{side}");
    let out = |x: f32, y: f32, z: f32| spot(k, 2.0 + x, y, z);
    let at = [15.0f32, 0.0];
    let b = of(&mut m, &hand);
    // Dos correas y la base que abraza el brazo.
    for y in [13.6, 16.9] {
        cuff(b, k, y, 0.7, 4.64, &solid(INK, 0.4, 3));
    }
    b.block(out(0.42, at[0], 0.0), [0.5, 4.6, 3.7], &plate_metal(SHELLWHITE, 0.5, 3));
    // La bandeja gira sobre el eje.
    let hub = out(0.85, at[0], 0.0);
    let b = m.bone("lexBandeja", &hand, hub);
    b.rotates(own(0) * 82.0 + thump(0) * 1.4, "", sin(life() * 63.0) * 0.3);
    cutout(b, hub, [0.0, 90.0 * k, 0.0], [[-2.2, 0.5], [2.9, 9.0]], 0.0, 0.5, 8.0, |p, _| match tray(p) {
        None => CLEAR,
        // La casilla: su marco oscuro, el fondo azul claro y la marca roja del lateral.
        Some((_, Some((i, [a, b])))) => {
            let edge = (1.0 - a.abs()) * 1.4;
            let edge = edge.min((0.86 - b.abs()) * 0.69);
            if edge < 0.13 { rgb(0x2B3A58) } else if a < -0.72 { rgb(if i % 2 == 0 { 0xD3262E } else { 0xE2574C }) } else { SKY.smooth(0.72 + b * 0.1 + (a * 2.0 + b).sin() * 0.05) }
        }
        Some((d, None)) => SHELLWHITE.smooth(if d < 0.14 { 0.96 } else if d < 0.27 { 0.34 } else { 0.66 + p[1] * 0.012 }),
    });
    // El eje: tres coronas y la piedra roja del centro.
    let b = m.bone("lexEje", &hand, hub);
    let line = [(-0.35f32, 2.0f32), (0.42, 2.0), (0.62, 1.72), (0.64, 1.3), (0.84, 1.14), (0.98, 0.7), (1.02, 0.0)].map(|(x, r)| (plus(hub, [k * x, 0.0, 0.0]), r));
    tube(b, &line, UP, 16, |turn, d, r, _| {
        let light = ((turn * TAU).cos() * 0.5 + 0.5) * 0.24;
        if r > 1.72 && d > 0.7 || r > 1.96 { SHELLWHITE.smooth(0.5 + light * 1.2) } else if r > 1.3 { NIGHT.smooth(0.34 + light) } else if r > 0.72 { SHELLWHITE.smooth(0.6 + light) } else { lit(if turn > 0.6 && turn < 0.8 && r > 0.2 { 0xFFC0B4 } else { 0xF0202C }) }
    });
    // Las cartas de luz, a lo largo de la bandeja y de cara hacia fuera.
    for (i, [ink, pale]) in CARDS.into_iter().enumerate() {
        let f = i as f32;
        let y = 1.62 + 1.38 * (f + 0.5);
        let p = plus(hub, [k * 0.5, y, -(y / 8.8f32).powi(2) * 0.7]);
        let b = m.bone(&format!("lexCarta{i}"), "lexBandeja", p);
        b.scales(grown(own(1 + i))).moves(own(1 + i) * ((1.5 + f * 0.12) * k) + sin(life() * 140.0 + f * 60.0) * 0.12, "", "").rotates("", sin(life() * 80.0 + f * 50.0) * 6.0, "");
        // De canto a la bandeja abierta: queda de pie.
        sheet(b, p, [90.0, 90.0 * k, 0.0], [0.95, 1.4], 0.06, move |[x, y], _| {
            let (a, h) = (x.abs(), y.abs());
            if a > 0.82 || h > 1.27 { lit(pale) } else if y > -0.1 && a < 0.62 && h < 1.0 { if (x + y * 0.5).hypot(y - 0.45) < 0.36 { lit(0xFFFFFF) } else { rgb(0x1C2440) } } else if a < 0.62 && y < -0.3 && (y * 4.0).rem_euclid(1.0) < 0.5 { lit(pale) } else { lit(ink) }
        });
    }
    glint(&mut m, "lexBrillo", &hand, plus(hub, [k * 1.3, 0.0, 0.0]), 4.4, 0xFF9A90, arc(&c, 0.12, 0.15, 0.18, 0.28) * C.now());
    m
}

/// Por dónde pasan las marcas: dos aros en la muñeca, dos en el brazo y un círculo en el hombro.
fn marked(side: u8, u: f32, y: f32) -> bool {
    let ring = |c: f32, half: f32| (y - c).abs() < half;
    // En la cara de fuera, los aros bajan en pico.
    let dip = if side == 0 { (0.62 - u.abs()).max(0.0) * 1.1 } else { 0.0 };
    if ring(14.9 - dip, 0.2) || ring(14.0 - dip * 1.5, 0.3) || ring(19.6 - dip, 0.32) || ring(20.5 - dip, 0.14) {
        return true;
    }
    match side {
        0 => {
            let far = u.hypot(y - 22.4);
            // El círculo del hombro y los trazos que bajan hacia el aro.
            (far - 1.1).abs() < 0.16 || far < 0.34 || (u.abs() - 1.55 - (y - 21.6) * 0.24).abs() < 0.14 && (20.7..23.4).contains(&y) || u.abs() < 0.13 && (15.4..18.4).contains(&y) || (u.abs() - (18.2 - y) * 0.5).abs() < 0.13 && (16.6..18.2).contains(&y)
        }
        1 | 2 => (u - 0.9 - (y - 22.0) * 0.5).abs() < 0.16 && (20.7..23.9).contains(&y) || (u + 0.4 - (y - 22.0) * 0.5).abs() < 0.16 && (20.7..22.6).contains(&y),
        _ => false,
    }
}
/// Marcas malditas: tinta negra en los dos brazos, sin nada encima de la piel. A ratos se
/// encienden en rojo y sueltan un vapor oscuro.
pub fn curse() -> Model {
    let mut m = base("hand-curse", 4.6);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.08, 0.24, 0.72, 0.92) * C.now()));
    for (k, side) in SIDES {
        let (hand, flat) = (format!("lexMano{side}"), calm(&mut m, k, side));
        for (name, wide, hot) in [("lexMarca", 4.62f32, false), ("lexArde", 4.66, true)] {
            let at = spot(k, 0.0, 18.0, 0.0);
            let b = m.bone(&format!("{name}{side}"), &hand, at);
            if hot {
                b.scales(shown(below(0.3 + buzz(1100.0, k * 40.0) * 0.2, own(0))));
            }
            b.block(at, [wide, 12.3, wide], &brush(move |s| {
                let ((face, u, _), y) = (around(k, s.at), s.at[1]);
                if !marked(face, u, y) { CLEAR } else if hot { CURSED.glow(0.66 + (y * 1.7 + u).sin() * 0.16) } else { [0x10, 0x07, 0x0A, 0xFF] }
            }))
            .only(&[Face::North, Face::South, Face::East, Face::West]);
        }
        // El vapor: motas negras y rojas que suben.
        sparks(&mut m, &format!("lexVapor{side}"), &flat, spot(k, 0.4, 15.0, 0.0), 5, 8.0, 0.5, [rgb(0x16060A), CURSED.glow(0.5)], own(0));
    }
    m
}
