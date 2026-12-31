//! De oriente, a la espalda: estandartes de guerra, un pergamino sellado, un
//! shuriken gigante que se pliega, una sombrilla de papel, farolillos y una
//! alabarda de dragón.

use std::f32::consts::TAU;

use super::*;
use crate::hands::sheet;
use crate::heads::{LACQUER, SILK};

const BANNER: Ramp = Ramp([0x2A060B, 0x540C13, 0x82141B, 0xAE1F24, 0xD43A34, 0xF4806A]);
const PAPER: Ramp = Ramp([0x5E4A30, 0x8C7450, 0xBBA278, 0xDCC8A0, 0xF0E4C6, 0xFFFBEE]);
const STEELY: Ramp = Ramp([0x0E1117, 0x1C212B, 0x323947, 0x566072, 0x9AA6BA, 0xEEF3FA]);
const BAMBOO: Ramp = Ramp([0x33240F, 0x5A421C, 0x86662E, 0xB08C46, 0xD2B26C, 0xF0DCA4]);
const JADEGOLD: Ramp = Ramp([0x064A38, 0x0E8060, 0x26B888, 0x6EE8B4, 0xC8FFD8, 0xFFFFF0]);
const LANTERN: Ramp = Ramp([0x5A0606, 0x980E0A, 0xD62414, 0xFF5226, 0xFF9A48, 0xFFE8A8]);

/// Tres comas que giran dentro de un aro de radio 1: el blasón.
pub(crate) fn tomoe(x: f32, y: f32) -> bool {
    let r = x.hypot(y);
    if (0.98..1.16).contains(&r) {
        return true;
    }
    (0..3).any(|i| {
        let a = i as f32 * TAU / 3.0 + 0.5;
        let (s, c) = a.sin_cos();
        let along = ((y.atan2(x) - a) / TAU).rem_euclid(1.0) / 0.34;
        (x - c * 0.46).hypot(y - s * 0.46) < 0.33 || (along < 1.0 && (r - 0.64 - along * 0.2).abs() < 0.19 * (1.0 - along * 0.8))
    })
}
/// «Guerrero», en dos letras.
const BU: [&str; 11] = ["......#.#..", ".####.#..#.", "......#....", "###########", "......#....", "...#..#....", ".#.####....", ".#.#...#...", ".#.#...#..#", ".#####..#.#", "##.......##"];
const SHI: [&str; 11] = [".....#.....", ".....#.....", ".....#.....", "###########", ".....#.....", ".....#.....", ".....#.....", ".....#.....", ".....#.....", ".#########.", "..........."];
fn drawn(rows: &[&str; 11], x: f32, y: f32) -> bool {
    let (i, j) = ((x * 4.0 + 5.5).floor(), (5.5 - y * 4.0).floor());
    i >= 0.0 && j >= 0.0 && rows.get(j as usize).and_then(|r| r.as_bytes().get(i as usize)) == Some(&b'#')
}

/// Estandartes de guerra: dos banderas altas en la espalda, con su blasón. Ondean
/// solas y se van atrás al correr; a ratos se levanta viento y el blasón se enciende.
pub fn banners() -> Model {
    let mut m = base("body-banners", 6.4);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.04, 0.2, 0.74, 0.95) * C.now()));
    m.before.push(C.set(1, keys(&c, &[(0.12, 0.0), (0.4, 1.0), (0.74, 1.0), (0.9, 0.0)]) * C.now()));
    baldric(&mut m, 1.0, SILK, M::N(1.0));
    baldric(&mut m, -1.0, SILK, M::N(1.0));
    slung(&mut m, [0.0, 14.0, 3.2], false, M::N(0.0), [0.0; 3].map(M::N));
    let gold = plate_metal(OLDGOLD, 0.55, 3);
    let b = m.bone("lexHerraje", "lexCuerpo", [0.0, 14.5, 2.9]);
    b.scales(caped(0.001, 1.0));
    b.cube([-3.2, 12.8, 2.3], [6.4, 3.6, 1.1], &solid(LACQUER, 0.5, 3)).cube([-3.4, 14.1, 2.8], [6.8, 1.0, 0.9], &gold);
    // Lo pintado en la tela, a tantas unidades del centro y del borde de arriba.
    let art = |u: f32, v: f32| tomoe(u / 1.62, (3.0 - v) / 1.62) || drawn(&BU, u, 7.0 - v) || drawn(&SHI, u, 10.4 - v);
    for (k, side) in SIDES {
        let foot = [k * 2.1, 12.4, 3.7];
        let pole = format!("lexAsta{side}");
        let b = m.bone(&pole, "lexColgada", foot);
        b.turn([-5.0, 0.0, 8.0 * k]).rotates(min(pace(), 1.2) * -8.0 - own(0) * 4.0, "", (caped(10.0, 0.0) + sin(life() * 51.0 + k * 40.0) * 0.9 + thump(0) * 3.0) * k);
        // El palo, con sus nudos y sus anillas de oro.
        limb(b, &[foot, plus(foot, [0.0, 13.0, 0.0]), plus(foot, [0.0, 25.2, 0.0])], BACK, |_| [0.66; 2], |a| {
            let knot = (a.d * 0.24).rem_euclid(1.0) < 0.08;
            if knot { OLDGOLD.at(0.7 + daylight(a.spot.face)) } else { LACQUER.at(0.5 + if a.v < -0.3 { 0.36 } else { 0.0 } + daylight(a.spot.face)) }
        });
        let top = foot[1] + 24.6;
        beam(b, [foot[0] - k * 0.5, top, foot[2]], [foot[0] + k * 5.8, top, foot[2]], BACK, [0.5, 0.5], 0.0, &solid(LACQUER, 0.6, 4));
        b.block([foot[0] + k * 5.9, top, foot[2]], [0.5, 0.8, 0.8], &gold);
        thorn(b, plus(foot, [0.0, 25.2, 0.0]), plus(foot, [0.0, 27.6, 0.0]), 0.95, 3, &gold);
        // La tela: cuatro tiras que se siguen, del palo hacia fuera.
        let middle = foot[0] + k * 2.95;
        let cloth = brush(move |s| {
            let (u, v) = (middle - s.at[0], top - s.at[1]);
            let torn = 12.9 - chance((u * 2.0).floor() as i32, 4, 9) * 1.1;
            if v > torn { return CLEAR; }
            let edge = u.abs() > 2.18 || v < 0.6 || v > torn - 0.5;
            let fold = (u * 1.9 + v * 0.12).sin() * 0.07 + (chance(s.x, s.y / 2, 7) - 0.5) * 0.07;
            if art(u, v) { PAPER.at(0.86 + fold) } else if edge { LACQUER.at(0.46 + fold * 2.0) } else { BANNER.at(0.52 - v * 0.012 + fold) }
        });
        let light = brush(move |s| {
            let (u, v) = (middle - s.at[0], top - s.at[1]);
            if !matches!(s.face, Face::North | Face::South) || !art(u, v) { CLEAR } else { EMBER.glow(1.02 - v * 0.035) }
        });
        let mut parent = pole;
        for i in 0..4 {
            let f = i as f32;
            let x = foot[0] + k * (0.45 + f * 1.25);
            let me = format!("lexTela{side}{i}");
            let b = m.bone(&me, &parent, [x, top, foot[2]]);
            let blown = if i == 0 { 7.0 + min(pace(), 1.3) * 34.0 + own(0) * 40.0 + clamp(var("f"), -6.0, 14.0) * air() * 2.0 } else { min(pace(), 1.3) * 3.0 + own(0) * 4.0 };
            b.rotates("", blown * -k + sin(life() * 205.0 + var("p") * 0.4 - f * 66.0 + k * 50.0) * (1.6 + f * 1.5) * (0.7 + min(pace(), 1.3) * 1.1 + own(0) * 1.7), "");
            let low = [x.min(x + k * 1.25), top - 13.0, foot[2] - 0.1];
            b.cube(low, [1.25, 13.0, 0.2], &cloth);
            let b = m.bone(&format!("{me}b"), &me, [x, top, foot[2]]);
            b.scales(shown(below(0.1 + f * 0.24, own(1))));
            b.cube(plus(low, [0.0, 0.0, -0.05]), [1.25, 13.0, 0.3], &light);
            parent = me;
        }
        sparks(&mut m, &format!("lexAscua{side}"), "lexColgada", [k * 7.0, 25.0, 5.0], 5, 11.0, 0.42, [EMBER.glow(0.95), EMBER.glow(0.6)], own(1));
    }
    m
}

/// Pergamino sellado: un rollo enorme cruzado en la espalda. A ratos se desenrolla
/// hasta el suelo, se encienden los sellos uno a uno, estalla en humo y se recoge.
pub fn scroll() -> Model {
    let mut m = base("body-scroll", 7.2);
    let c = C.turn();
    // 0: lo desenrollado; 1: los sellos; 2: el humo.
    m.before.push(C.set(0, keys(&c, &[(0.04, 0.0), (0.26, 1.0), (0.76, 1.0), (0.93, 0.0)]) * C.now()));
    m.before.push(C.set(1, keys(&c, &[(0.26, 0.0), (0.54, 1.3), (0.7, 1.3), (0.78, 0.0)]) * C.now()));
    m.before.push(C.set(2, clamp((&c - 0.56) * 3.6, 0.0, 1.0) * C.now()));
    baldric(&mut m, -1.0, SILK, M::N(1.0));
    let at = [0.0, 16.6, 5.0];
    // Con capa se pone de pie, a un lado.
    slung(&mut m, at, true, caped(-68.0, 0.0), [caped(7.4, 0.0), caped(-1.0, 0.0), winged(1.6, 0.0)]);
    let b = m.bone("lexRollo", "lexColgada", at);
    b.turn([0.0, 0.0, -17.0]).rotates("", "", own(0) * caped(85.0, 17.0));
    let paper = |a: &Along| {
        let line = (a.v.abs() - 0.86).abs() < 0.03;
        if line { SILK.at(0.62) } else { PAPER.at(0.58 + daylight(a.spot.face) * 1.4 + (cloud(a.d * 1.4, a.v * 9.0, 4) - 0.5) * 0.24) }
    };
    b.block(at, [11.4, 3.3, 3.3], &brush(|s| PAPER.at(if (s.x.min(s.w - 1 - s.x).min(s.y.min(s.h - 1 - s.y))) % 2 == 0 { 0.3 } else { 0.62 })));
    hoop(b, at, [0.0, 2.05, 0.0], [0.0, 0.0, 2.05], 8, [0.0, 1.0], [11.6, 0.5], paper);
    let gold = plate_metal(OLDGOLD, 0.58, 3);
    // La faja de seda con su sello, y los remates.
    hoop(b, at, [0.0, 2.25, 0.0], [0.0, 0.0, 2.25], 8, [0.0, 1.0], [3.0, 0.5], |a| if a.v.abs() > 0.78 { OLDGOLD.at(0.75 + daylight(a.spot.face)) } else { SILK.at(0.5 + daylight(a.spot.face) + (a.v * 6.0).sin() * 0.06) });
    sheet(b, plus(at, [0.0, 0.0, 2.64]), [0.0; 3], [1.15, 1.0], 0.12, |[x, y], _| if tomoe(x / 0.84, y / 0.84) { OLDGOLD.at(0.95) } else { CLEAR });
    for k in [1.0f32, -1.0] {
        hoop(b, plus(at, [k * 5.9, 0.0, 0.0]), [0.0, 2.35, 0.0], [0.0, 0.0, 2.35], 8, [0.0, 1.0], [0.9, 0.7], |a| LACQUER.at(0.56 + daylight(a.spot.face) + if a.v.abs() > 0.5 { 0.24 } else { 0.0 }));
        b.block(plus(at, [k * 6.6, 0.0, 0.0]), [1.6, 1.5, 1.5], &gold).block(plus(at, [k * 7.5, 0.0, 0.0]), [0.7, 2.0, 2.0], &solid(LACQUER, 0.66, 3));
    }
    // El papel: el rodillo baja y va dejando la hoja escrita.
    let sheet_top = [at[0], at[1] - 0.4, at[2] + 2.2];
    let ink = |x: f32, v: f32| {
        // Columnas de letras y, en medio, el círculo del sello.
        let r = x.hypot(v - 7.4);
        let ring = (r - 3.3).abs() < 0.16 || (r - 2.6).abs() < 0.12;
        let column = ((x.abs() - 3.7).abs() < 0.5) && chance((x * 4.0).floor() as i32, (v * 4.0).floor() as i32, 21) > 0.42 && (v * 0.62).rem_euclid(1.0) > 0.24;
        ring || tomoe(x / 1.9, (v - 7.4) / 1.9) || (column && !(4.0..10.8).contains(&v)) || (x.abs() < 0.5 && (v < 3.2 || v > 11.6) && chance((x * 4.0).floor() as i32, (v * 4.0).floor() as i32, 22) > 0.4)
    };
    for i in 0..6 {
        let f = i as f32;
        let p = plus(sheet_top, [0.0, -f * 2.4, 0.0]);
        let b = m.bone(&format!("lexHoja{i}"), if i == 0 { "lexEspalda".to_string() } else { format!("lexHoja{}", i - 1) }.as_str(), p);
        b.rotates(sin(life() * 110.0 - f * 48.0) * 1.6 + min(pace(), 1.2) * if i == 0 { 14.0 } else { 3.0 }, "", "");
        if i == 0 {
            b.scales(shown(below(0.02, own(0))));
        } else {
            b.scales(shown(below((f + 0.35) / 6.0, own(0))));
        }
        b.cube([p[0] - 4.7, p[1] - 2.42, p[2] - 0.08], [9.4, 2.44, 0.16], &brush(move |s| {
            let (x, v) = (s.at[0] - at[0], sheet_top[1] - s.at[1]);
            if x.abs() > 4.45 { SILK.at(0.55) } else if ink(x, v) { rgb(0x2A1410) } else { PAPER.at(0.72 + (cloud(x * 0.9, v * 0.9, 5) - 0.5) * 0.22) }
        }));
        let b = m.bone(&format!("lexSello{i}"), &format!("lexHoja{i}"), p);
        b.scales(shown(below(0.1 + f * 0.17, own(1))));
        b.cube([p[0] - 4.7, p[1] - 2.42, p[2] - 0.13], [9.4, 2.44, 0.26], &brush(move |s| {
            let (x, v) = (s.at[0] - at[0], sheet_top[1] - s.at[1]);
            if matches!(s.face, Face::North | Face::South) && ink(x, v) { EMBER.glow(0.98 - (chance(s.x, s.y, 3)) * 0.3) } else { CLEAR }
        }));
    }
    let b = m.bone("lexRodillo", "lexEspalda", sheet_top);
    b.moves("", own(0) * -14.6, min(pace(), 1.2) * own(0) * 6.0).scales(shown(below(0.02, own(0))));
    b.block(plus(sheet_top, [0.0, 0.0, 0.3]), [9.8, 1.0, 1.0], &solid(PAPER, 0.5, 3)).block(plus(sheet_top, [0.0, 0.0, 0.3]), [11.2, 0.6, 0.6], &solid(LACQUER, 0.6, 3));
    for (n, y) in [9.0f32, 12.5].into_iter().enumerate() {
        burst(&mut m, &format!("lexHumo{n}x"), "lexEspalda", [0.0, y, 8.4], 8, 9.0, 1.7, [rgb(0xE8E4DC), rgb(0xB9B2A8)], own(2));
    }
    wave_ring(&mut m, "lexOnda", "lexEspalda", [0.0, 9.6, 8.0], [[9.0, 0.0, 0.0], [0.0, 9.0, 0.0]], 0.5, EMBER, own(2));
    m
}

/// Shuriken gigante: cuatro hojas largas y curvas en cruz, sujetas a un aro. A ratos se
/// descuelga, gira como una sierra con su corro de viento y vuelve a la espalda.
pub fn windmill() -> Model {
    let mut m = base("body-shuriken", 5.6);
    let c = C.turn();
    // 0: fuera de la espalda; 1: el giro; 2: el borrón.
    m.before.push(C.set(0, keys(&c, &[(0.03, 0.0), (0.16, 1.0), (0.8, 1.0), (0.94, 0.0)]) * C.now()));
    m.before.push(C.set(1, rest(rise(&c, 0.05, 0.92) * 7.0 + 0.003 * rise(&c, 0.9, 0.92), 1.0) * 360.0 * C.now()));
    m.before.push(C.set(2, arc(&c, 0.26, 0.38, 0.62, 0.74) * C.now()));
    presses(&mut m, 7);
    baldric(&mut m, 1.0, LEATHER, M::N(1.0));
    // Con capa va encima de ella y con alas, por detrás de las dos: siempre en su sitio.
    let at = [0.0, 15.8, 3.6];
    slung(&mut m, [0.0, 18.0, 3.6], true, M::N(0.0), [M::N(0.0), M::N(0.0), caped(0.2, 0.0) + winged(1.6, 0.0)]);
    let b = m.bone("lexEje", "lexColgada", at);
    b.moves("", own(0) * 1.6, own(0) * winged(6.4, 4.6)).rotates("", "", own(1) + step(0.0) * go() * 1.4 + thump(0) * 2.0 + 21.0);
    for i in 0..4 {
        let me = format!("lexHoja{i}");
        let b = m.bone(&me, "lexEje", at);
        b.turn([0.0, 0.0, i as f32 * 90.0]);
        // De la raíz a la punta: estrecha, un escalón, y se va ensanchando y curvando hasta
        // acabar en pico por el lado de dentro.
        let line = [(0.95f32, 0.0f32, 0.95f32), (1.75, 0.02, 0.9), (1.8, 0.2, 1.5), (3.2, 0.42, 1.66), (4.7, 0.52, 1.9), (6.0, 0.36, 2.06), (7.1, -0.1, 1.94), (7.95, -0.78, 1.42), (8.5, -1.5, 0.66), (8.75, -2.05, 0.02)]
            .map(|(y, x, wide)| (plus(at, [x, y, 0.0]), wide, 0.5 * (wide / 1.6).min(1.0)));
        blade(b, &line, [1.0, 0.0, 0.0], 0.34, |v, run, _, s| {
            // El filo va por fuera de la curva.
            let grain = (chance((run * 5.0) as i32, (v * 5.0) as i32, 6) - 0.5) * 0.08;
            if v > 0.34 {
                STEELY.smooth(0.8 + (v - 0.34) * 0.3 + grain)
            } else if v < -0.9 {
                STEELY.at(0.62)
            } else {
                // Un surco a lo largo de la hoja.
                let groove = (v + 0.3).abs() < 0.12 && (1.6..6.6).contains(&run);
                STEELY.smooth(if groove { 0.08 } else { 0.3 + (v + 0.9) * 0.08 + grain + if s.face == Face::South && run < 0.8 { -0.12 } else { 0.0 } })
            }
        });
    }
    // El aro del centro, con un remache por hoja.
    let b = of(&mut m, "lexEje");
    hoop(b, at, [1.16, 0.0, 0.0], [0.0, 1.16, 0.0], 12, [0.0, 1.0], [0.92, 0.5], |a| STEELY.at(match a.spot.face {
        Face::South => 0.4 + if a.v > 0.5 { 0.26 } else { 0.0 },
        Face::North => 0.12,
        _ => 0.66 + if (a.t * 4.0).rem_euclid(1.0) < 0.16 { -0.4 } else { 0.0 },
    }));
    // El corro de viento: arcos que se persiguen.
    let b = m.bone("lexCorro", "lexColgada", at);
    b.moves("", own(0) * 1.6, own(0) * winged(6.4, 4.6)).rotates("", "", life() * -540.0).scales(grown(own(2)));
    for (n, (r, from, len)) in [(9.6f32, 0.0f32, 0.3f32), (9.6, 0.5, 0.3), (7.4, 0.25, 0.24), (7.4, 0.75, 0.24)].into_iter().enumerate() {
        hoop(b, plus(at, [0.0, 0.0, if n < 2 { 0.0 } else { 0.7 }]), [r, 0.0, 0.0], [0.0, r, 0.0], 9, [from, from + len], [0.22, 0.6], |a| if a.v.abs() < 0.3 + a.t * 0.8 { lit(if a.t > 0.6 { 0xFFFFFF } else { 0xB8D2EA }) } else { CLEAR });
    }
    glint(&mut m, "lexBrillo", "lexEje", plus(at, [0.0, 0.0, 1.2]), 4.6, 0xEAF4FF, arc(&c, 0.08, 0.11, 0.13, 0.22) * C.now());
    m
}

/// Sombrilla de papel: cerrada a la espalda, con su borla. A ratos se levanta sobre
/// tu cabeza, se abre girando y le caen chispas de oro por el borde.
pub fn umbrella() -> Model {
    let mut m = base("body-umbrella", 7.0);
    let c = C.turn();
    // 0: arriba; 1: abierta; 2: el giro.
    m.before.push(C.set(0, keys(&c, &[(0.03, 0.0), (0.2, 1.0), (0.8, 1.0), (0.96, 0.0)]) * C.now()));
    m.before.push(C.set(1, keys(&c, &[(0.16, 0.0), (0.27, 1.1), (0.33, 1.0), (0.74, 1.0), (0.84, 0.0)]) * C.now()));
    m.before.push(C.set(2, rest(keys(&c, &[(0.18, 0.0), (0.5, 1.4), (0.82, 2.003)]), 1.0) * 360.0 * C.now()));
    let cord = Hang { links: 2, rest: 0.0, run: 40.0, fall: 3.0, swim: 5.0, low: 0.0, force: 70.0, brake: 7.0, quick: 13.0, wave: 1.0, aside: 1.8 };
    m.before.extend(C.hang(cord, [M::N(0.0), M::N(0.0)]));
    baldric(&mut m, 1.0, SILK, M::N(1.0));
    let o = [0.4, 17.0, 4.6];
    slung(&mut m, o, true, caped(-20.0, 0.0), [caped(6.6, 0.0), M::N(0.0), winged(1.8, 0.0)]);
    let b = m.bone("lexSombrilla", "lexColgada", o);
    // De pie sobre la cabeza, un poco echada hacia delante.
    b.turn([0.0, 0.0, 23.0]).rotates(own(0) * 9.0, "", own(0) * caped(-3.0, -23.0)).moves(own(0) * caped(-6.6, -0.4), own(0) * 10.4, own(0) * 0.8);
    let p = |x: f32, y: f32, z: f32| plus(o, [x, y, z]);
    limb(b, &[p(0.0, -10.2, 0.0), p(0.0, 0.0, 0.0), p(0.0, 10.0, 0.0)], BACK, |_| [0.7; 2], |a| {
        let knot = (a.d * 0.33).rem_euclid(1.0) < 0.1;
        BAMBOO.at(0.5 + daylight(a.spot.face) + if knot { -0.3 } else if a.v < -0.3 { 0.24 } else { 0.0 })
    });
    let gold = plate_metal(OLDGOLD, 0.6, 3);
    thorn(b, p(0.0, 10.0, 0.0), p(0.0, 12.2, 0.0), 1.1, 3, &gold);
    b.block(p(0.0, -10.4, 0.0), [1.0, 0.7, 1.0], &gold);
    // Las varillas con su papel: diez gajos.
    m.bone("lexCopa", "lexSombrilla", p(0.0, 9.7, 0.0)).rotates("", own(2), "");
    let long = 9.4;
    for i in 0..10 {
        let hinge = p(0.0, 9.7, -0.28);
        let b = m.bone(&format!("lexGajo{i}"), "lexCopa", p(0.0, 9.7, 0.0));
        b.turn([0.0, i as f32 * 36.0, 0.0]).rotates(-3.0 - own(1) * 65.0, "", "");
        b.motion.scale = [(0.2 + own(1) * 0.8).into(), "1".into(), (0.7 + own(1) * 0.3).into()];
        let center = plus(hinge, [0.0, -long / 2.0, 0.0]);
        sheet(b, center, [0.0; 3], [3.1, long / 2.0], 0.14, move |[x, y], _| {
            let v = long / 2.0 - y;
            let half = v * 0.302 + 0.16;
            // El borde, en ondas.
            if x.abs() > half || v > long - (x / half).powi(2) * 0.3 { return CLEAR; }
            let a = (i as f32 + x / half * 0.5) / 10.0;
            let rib = half - x.abs() < 0.2;
            // Un anillo blanco, nubes de oro y el centro negro.
            let curl = {
                let (u, w) = ((a * 10.0).rem_euclid(1.0) - 0.5, (v - 5.0) / 2.0);
                let r = u.hypot(w) * 6.0 + u.atan2(w) * 0.5;
                r < 3.3 && r.rem_euclid(1.0) < 0.42
            };
            if v < 1.7 { LACQUER.at(0.5) } else if v < 2.1 { OLDGOLD.at(0.8) } else if rib { BANNER.at(0.22) } else if v > long - 0.5 { OLDGOLD.at(0.85) } else if (7.4..8.3).contains(&v) { PAPER.at(0.86) } else if curl { OLDGOLD.at(0.92) } else { BANNER.at(0.66 - v * 0.02) }
        });
    }
    // La borla del mango.
    let mut parent = "lexSombrilla".to_string();
    for i in 0..2 {
        let q = p(0.0, -10.6 - i as f32 * 1.5, 0.0);
        let me = format!("lexBorla{i}");
        let [x, z] = C.link(i);
        let b = m.bone(&me, &parent, q);
        b.rotates(x, "", z + if i == 0 { -23.0 + own(0) * 23.0 } else { M::N(0.0) });
        b.cube([q[0] - 0.17, q[1] - 1.5, q[2] - 0.17], [0.34, 1.6, 0.34], &solid(SILK, 0.6, 3));
        if i == 1 {
            b.block(plus(q, [0.0, -1.5, 0.0]), [0.7; 3], &gold).cube([q[0] - 0.4, q[1] - 3.6, q[2] - 0.4], [0.8, 1.9, 0.8], &brush(|s| SILK.at(0.5 + if s.x % 2 == 0 { 0.2 } else { -0.1 })));
        }
        parent = me;
    }
    // Chispas que gotean por el borde.
    for i in 0..12 {
        let f = i as f32;
        let (s, q) = (f / 12.0 * TAU).sin_cos();
        let x = rest(life() * 0.7 + f * 0.37, 1.0);
        let at = [q * 8.6, 32.5, s * 8.6 + 2.0];
        let b = m.bone(&format!("lexGota{i}"), "lexCuerpo", at);
        b.moves("", &x * &x * -17.0, "").scales(grown(own(1) * (1.0 - &x) * min(&x * 8.0, 1.0)));
        b.block(at, [0.34, 0.9, 0.34], &plain(EMBER.glow(if i % 2 == 0 { 0.98 } else { 0.76 })));
    }
    m
}

/// Farolillos: una caña sobre los hombros con un farol rojo en cada punta. A ratos
/// arden con fuerza y sueltan tres farolillos de papel que suben al cielo.
pub fn lanterns() -> Model {
    let mut m = base("body-lanterns", 7.0);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.04, 0.2, 0.76, 0.95) * C.now()));
    let hang = Hang { links: 2, rest: 0.0, run: 30.0, fall: 2.2, swim: 8.0, low: 0.0, force: 46.0, brake: 4.0, quick: 9.0, wave: 1.2, aside: 2.4 };
    m.before.extend(C.hang(hang, [own(0) * sin(life() * 130.0) * 7.0, own(0) * sin(life() * 97.0) * 7.0]));
    let o = [0.0, 22.6, 4.9];
    let b = m.bone("lexCana", "lexCuerpo", o);
    b.rotates("", trail(2) * 0.3, sin(life() * 47.0) * 1.6 + step(0.0) * go() * 2.6).moves("", thump(0) * -0.5 + kick(0) * 0.4, "");
    let line = curve(&[[-9.6, 23.0, 4.7], [-5.0, 24.0, 4.9], [0.0, 23.6, 5.0], [5.0, 24.0, 4.9], [9.6, 23.0, 4.7]], 10);
    limb(b, &line, BACK, |_| [0.85; 2], |a| {
        let knot = (a.d * 0.28).rem_euclid(1.0) < 0.09;
        BAMBOO.at(0.52 + daylight(a.spot.face) + if knot { -0.34 } else if a.v < -0.3 { 0.22 } else { 0.0 })
    });
    let gold = plate_metal(OLDGOLD, 0.6, 3);
    for (k, side) in SIDES {
        let p = [k * 9.2, 23.0, 4.7];
        let me = format!("lexCuerda{side}");
        let [x, z] = C.link(0);
        let b = m.bone(&me, "lexCana", p);
        b.rotates(x + sin(life() * 67.0 + k * 60.0) * 2.0 + sea() * -30.0, "", z - step(0.0) * go() * 2.6 + sin(life() * 58.0 + k * 90.0) * 2.0);
        b.block(p, [1.2, 1.2, 1.2], &gold).cube([p[0] - 0.14, p[1] - 2.4, p[2] - 0.14], [0.28, 2.4, 0.28], &solid(SILK, 0.6, 3));
        // El farol: la panza con sus aros, la tapa y la base.
        let me2 = format!("lexFarol{side}");
        let at = plus(p, [0.0, -4.8, 0.0]);
        let b = m.bone(&me2, &me, plus(p, [0.0, -2.3, 0.0]));
        let [x, z] = C.link(1);
        b.rotates(x * 0.8, sin(life() * 31.0 + k * 50.0) * 14.0, z * 0.8);
        let paper = brush(move |s| {
            let y = s.at[1] - at[1];
            let rib = (y * 1.45 + 0.2).rem_euclid(1.0) < 0.24;
            let [u, _] = s.uv();
            let mark = s.face.side() && (u - 0.5).abs() < 0.2 && y.abs() < 1.1 && chance((u * 14.0) as i32, (y * 4.0).floor() as i32, 12) > 0.34;
            if !s.face.side() { LANTERN.glow(0.4) } else if mark { LANTERN.glow(1.0) } else if rib { LANTERN.glow(0.16) } else { LANTERN.glow(0.62 - y.abs() * 0.13 - (u - 0.5).abs() * 0.26) }
        });
        for (wide, tall) in [(3.0f32, 4.0f32), (3.9, 3.2), (4.5, 2.0)] {
            b.block(at, [wide, tall, wide], &paper);
        }
        b.block(plus(at, [0.0, 2.15, 0.0]), [2.1, 0.6, 2.1], &gold).block(plus(at, [0.0, -2.15, 0.0]), [2.1, 0.6, 2.1], &gold);
        b.block(plus(at, [0.0, -2.9, 0.0]), [0.6, 0.9, 0.6], &solid(SILK, 0.6, 3));
        b.cube([at[0] - 0.45, at[1] - 5.9, at[2] - 0.45], [0.9, 2.7, 0.9], &brush(|s| SILK.at(0.52 + if s.x % 2 == 0 { 0.2 } else { -0.12 } + daylight(s.face))));
        // Más fuerte: el mismo farol, blanco de luz.
        let b = m.bone(&format!("lexLuz{side}"), &me2, at);
        b.scales(grown(own(0) * (1.0 + buzz(530.0, k * 70.0) * 0.035)));
        for (wide, tall) in [(3.2f32, 3.5f32), (4.1, 2.8), (4.7, 1.7)] {
            b.block(at, [wide, tall, wide], &brush(move |s| {
                let y = s.at[1] - at[1];
                if (y * 1.45 + 0.2).rem_euclid(1.0) < 0.24 { LANTERN.glow(0.5) } else { LANTERN.glow(0.98 - y.abs() * 0.12) }
            }));
        }
        glint(&mut m, &format!("lexDestello{side}"), &me2, plus(at, [0.0, 0.0, 2.6]), 6.0, 0xFFD890, own(0) * (0.6 + buzz(310.0, k * 50.0) * 0.12));
        sparks(&mut m, &format!("lexAscua{side}"), &me2, plus(at, [0.0, 2.0, 0.0]), 4, 7.0, 0.4, [EMBER.glow(0.95), EMBER.glow(0.6)], 0.5 + own(0));
    }
    // Los de papel, que se van al cielo.
    for i in 0..3 {
        let f = i as f32;
        let x = clamp((&c - 0.2 - f * 0.13) * 2.1, 0.0, 1.0);
        let at = [[-4.5, 23.0, 7.0], [4.8, 21.0, 8.0], [0.5, 25.0, 9.0]][i];
        let b = m.bone(&format!("lexSuelto{i}"), "lexCuerpo", at);
        b.moves(sin(&x * 260.0 + f * 120.0) * 2.0, &x * 15.0, &x * 3.0).rotates("", &x * (90.0 + f * 40.0), sin(&x * 300.0 + f * 60.0) * 7.0);
        b.scales(grown(min(&x * 5.0, 1.0) * min((1.0 - &x) * 5.0, 1.0) * C.now()));
        let paper = brush(move |s| {
            let v = (s.at[1] - at[1] + 1.2) / 2.4;
            if s.face == Face::Down { LANTERN.glow(1.0) } else if s.face == Face::Up { LANTERN.glow(0.55) } else if s.x == 0 || s.x == s.w - 1 { LANTERN.glow(0.42) } else { LANTERN.glow(1.0 - v * 0.4) }
        });
        b.block(at, [1.9, 2.4, 1.9], &paper).block(plus(at, [0.0, 1.0, 0.0]), [1.5, 1.2, 1.5], &paper);
    }
    m
}

/// Alabarda del dragón: el filo de media luna sale de la boca de un dragón de oro. A
/// ratos da vueltas en molinete dejando un corro de jade y se clava.
pub fn guandao() -> Model {
    let mut m = base("body-guandao", 6.4);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.04, 0.16, 0.76, 0.92) * C.now()));
    m.before.push(C.set(1, rest(keys(&c, &[(0.06, 0.0), (0.2, -0.06), (0.36, 1.0), (0.46, 1.9), (0.6, 3.0), (0.66, 3.03), (0.74, 3.0)]), 1.0) * 360.0 * C.now()));
    m.before.push(C.set(2, arc(&c, 0.18, 0.3, 0.66, 0.84) * C.now()));
    m.before.push(C.set(3, clamp((&c - 0.6) * 3.2, 0.0, 1.0) * C.now()));
    let tuft = Hang { links: 3, rest: 0.0, run: 44.0, fall: 3.2, swim: 5.0, low: 3.0, force: 75.0, brake: 7.0, quick: 14.0, wave: 0.9, aside: 1.8 };
    m.before.extend(C.hang(tuft, [own(0) * 40.0, own(0) * sin(life() * 420.0) * 40.0]));
    baldric(&mut m, 1.0, LEATHER, M::N(1.0));
    slung(&mut m, [1.0, 17.5, 4.2], true, caped(-20.0, 0.0), [caped(5.2, 0.0), M::N(0.0), winged(1.8, 0.0)]);
    let (foot, top) = ([-5.4, 5.4, 3.6], [4.4, 27.4, 5.0]);
    let up = unit(minus(top, foot));
    let grip = between(foot, top, 0.56);
    let b = m.bone("lexAlabarda", "lexColgada", grip);
    b.moves(own(0) * -1.2, own(0) * 0.6, own(0) * winged(9.0, 5.4)).rotates("", "", own(1) + step(0.0) * go() * 1.2 + thump(0) * 2.0);
    limb(b, &[foot, between(foot, top, 0.33), between(foot, top, 0.66), top], BACK, |_| [0.95; 2], |a| {
        // Laca roja con anillas y una trenza donde se agarra.
        let wrap = (0.4..0.62).contains(&a.t);
        let band = (a.d * 0.22).rem_euclid(1.0) < 0.07;
        if wrap { LACQUER.at(if (a.d * 1.5 + a.v * 0.3).rem_euclid(1.0) < 0.3 { 0.16 } else { 0.62 + daylight(a.spot.face) }) } else if band { OLDGOLD.at(0.76 + daylight(a.spot.face)) } else { SILK.at(0.46 + if a.v < -0.4 { 0.22 } else { 0.0 } + daylight(a.spot.face)) }
    });
    let gold = plate_metal(OLDGOLD, 0.58, 3);
    beam(b, plus(foot, times(up, -0.2)), plus(foot, times(up, 1.4)), BACK, [1.5, 1.5], 0.0, &gold);
    thorn(b, plus(foot, times(up, -0.2)), plus(foot, times(up, -2.6)), 1.2, 3, &solid(STEELY, 0.7, 4));
    // La cabeza del dragón: hocico, quijada, cuernos y melena, mordiendo la hoja.
    let lie = aim(up, BACK);
    let across = unit(cross(up, BACK));
    let q = |x: f32, y: f32, z: f32| plus(top, plus(times(across, x), plus(times(up, y), [0.0, 0.0, z])));
    beam(b, q(0.0, -0.6, 0.0), q(0.0, 1.6, 0.0), BACK, [2.5, 2.1], 0.0, &gold);
    for h in [1.0f32, -1.0] {
        beam(b, q(h * 0.85, 1.2, 0.0), q(h * 1.15, 3.2, 0.0), BACK, [0.95, 1.5], 0.0, &gold);
        thorn(b, q(h * 1.0, 3.0, 0.0), q(h * 0.6, 4.1, 0.0), 0.55, 2, &solid(PALE, 0.8, 2));
        thorn(b, q(h * 1.0, -0.2, 0.0), q(h * 2.5, -2.3, 0.0), 0.8, 3, &gold);
        b.block(q(h * 0.72, 0.9, 1.05), [0.55, 0.55, 0.3], &lamp(0x26B888, 0xE8FFF0)).block(q(h * 0.72, 0.9, -1.05), [0.55, 0.55, 0.3], &lamp(0x26B888, 0xE8FFF0));
    }
    // La hoja: ancha, con la punta vuelta hacia atrás y una uña en el lomo.
    let blade = |[x, y]: [f32; 2]| -> Option<f32> {
        let t = (y - 1.4) / 10.6;
        if !(0.0..1.0).contains(&t) { return None; }
        let bow = (t * 2.2).sin() * -1.7 + t * t * 2.6;
        let half = (0.75 + (t * 3.4).min(1.0) * 1.05) * (1.0 - ((t - 0.5).max(0.0) * 2.0).powf(1.7));
        let v = (x - bow) / half.max(0.08);
        // La uña del lomo.
        let hook = (0.42..0.56).contains(&t) && (1.0..1.0 + (t - 0.4) * 9.0).contains(&v);
        (v.abs() <= 1.0 || hook).then_some(v)
    };
    cutout(b, top, lie, [[-4.2, 1.2], [4.2, 12.2]], 0.0, 0.5, GRAIN, move |p, _| match blade(p) {
        None => CLEAR,
        Some(v) if v < -0.6 => STEELY.at(0.98),
        Some(v) if v < -0.3 => STEELY.at(0.78),
        Some(v) => {
            // Un dragón grabado en oro a lo largo.
            let snake = ((p[1] * 1.15).sin() * 0.36 + 0.2 - v).abs() < 0.17 && (3.0..9.6).contains(&p[1]);
            if snake { OLDGOLD.at(0.85) } else { STEELY.at(0.5 + v * -0.12 + (cloud(p[0] * 2.0, p[1] * 0.7, 3) - 0.5) * 0.24) }
        }
    });
    let b = m.bone("lexFilo", "lexAlabarda", top);
    b.motion.scale = ["1".into(), "1".into(), grown(own(2)).to_string()];
    cutout(b, top, lie, [[-4.2, 1.2], [4.2, 12.2]], 0.0, 0.66, GRAIN, move |p, _| match blade(p) {
        Some(v) if v < -0.52 - chance((p[1] * 4.0) as i32, 0, 9) * 0.26 => JADEGOLD.glow(0.98 - p[1] * 0.03),
        _ => CLEAR,
    });
    // El penacho rojo, bajo la cabeza.
    let mut parent = "lexAlabarda".to_string();
    for i in 0..3 {
        let g = i as f32;
        let p = plus(plus(top, times(up, -1.6)), [0.0, -g * 1.5, 0.4]);
        let me = format!("lexPenacho{i}");
        let [x, z] = C.link(i);
        let b = m.bone(&me, &parent, p);
        b.rotates(x, "", z);
        let wide = 1.9 - g * 0.35;
        b.cube([p[0] - wide / 2.0, p[1] - 1.7, p[2] - wide / 2.0], [wide, 1.9, wide], &brush(move |s| {
            let strand = (s.x * 7 + s.face as i32) % 3;
            if i == 2 && s.y > s.h - 2 - strand { CLEAR } else { SILK.at(0.4 + strand as f32 * 0.13 + daylight(s.face)) }
        }));
        parent = me;
    }
    // El molinete.
    let center = plus(grip, [0.0, 0.0, 0.3]);
    let edge = minus(plus(top, times(up, 7.0)), grip);
    let edge = edge[1].atan2(edge[0]).to_degrees();
    trailing(&mut m, "lexCorro", "lexAlabarda", center, [10.6, 19.6], &[edge + 6.0], 212.0, JADEGOLD, arc(&c, 0.2, 0.3, 0.6, 0.67) * C.now());
    wave_ring(&mut m, "lexOnda", "lexCuerpo", [0.0, 1.2, 0.0], [[15.0, 0.0, 0.0], [0.0, 0.0, 15.0]], 0.7, JADEGOLD, own(3));
    m
}
