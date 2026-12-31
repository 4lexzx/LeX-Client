//! Lo que sí se pone, fino y pegado al brazo: garras, vendas, brazales y el
//! guantelete, que va en una sola mano.

use super::shell::{carve, polish};
use super::*;
use crate::craft::P2;
use crate::heads::{LACQUER, SILK};

const EDGE: Ramp = Ramp([0x2A303C, 0x4A5364, 0x7C889C, 0xAEB9CA, 0xDCE4EE, 0xFFFFFF]);
const WRAP: Ramp = Ramp([0x121218, 0x20202A, 0x31313F, 0x474759, 0x646479, 0x9494AC]);
const NIGHTSTEEL: Ramp = Ramp([0x14171D, 0x252A34, 0x3D4553, 0x606B7F, 0x9AA7BC, 0xEAF1FA]);
/// El azul de las telas de samurái.
const INDIGO: Ramp = Ramp([0x0A0F22, 0x111A38, 0x1A2850, 0x263A6E, 0x3A5494, 0x6E8AC8]);
/// El oro del guantelete: gastado, entre bronce y oro.
const AGED: Ramp = Ramp([0x26140A, 0x6E430F, 0xB37A1E, 0xE4B03A, 0xFBDB74, 0xFFF8D2]);
const MAIL: Ramp = Ramp([0x0C0D11, 0x191B22, 0x2A2E39, 0x424857, 0x687086, 0xA4AEC4]);

/// Garras de acero: tres hojas en cada mano, planas y con filo, que salen de entre los
/// nudillos, se abren en abanico y se curvan en el último tercio. A ratos se esconden en el
/// brazo y saltan las tres de golpe, con un destello.
pub fn claws() -> Model {
    let mut m = base("hand-claws", 5.0);
    let c = C.turn();
    // 0: cuánto asoman; 1: el destello; 2: lo que se abren.
    m.before.push(C.set(0, 1.0 + keys(&c, &[(0.04, 0.0), (0.12, -1.0), (0.36, -1.0), (0.378, 0.07), (0.41, 0.0)]) * C.now()));
    m.before.push(C.set(1, arc(&c, 0.368, 0.39, 0.42, 0.58) * C.now()));
    m.before.push(C.set(2, 5.0 + low() * 6.0 + hit() * 7.0 + arc(&c, 0.62, 0.7, 0.8, 0.92) * C.now() * 7.0));
    const LONG: f32 = 8.2;
    for (k, side) in SIDES {
        let hand = format!("lexMano{side}");
        for i in 0..3 {
            let f = i as f32 - 1.0;
            let x = f * 1.22;
            // La ranura por la que salen.
            of(&mut m, &hand).block(spot(k, x, 11.98, -0.5), [0.56, 0.1, 1.76], &solid(EDGE, 0.0, 3));
            let at = spot(k, x, 13.6, -0.5);
            let me = format!("lexGarra{side}{i}");
            let b = m.bone(&me, &hand, at);
            b.moves("", (1.0 - own(0)) * (LONG - 0.6), "").rotates(sin(life() * 53.0 + i as f32 * 60.0) * 0.6 - low() * 8.0, "", own(2) * (-f * k));
            // Un poco giradas: así se les ve la hoja tanto de frente como de lado.
            let lean = (38.0 - f * 16.0).to_radians();
            let line: Vec<(V3, f32, f32)> = (0..=8)
                .map(|j| {
                    let t = j as f32 / 8.0;
                    let wide = if t < 0.45 { 1.32 + t * 0.2 } else { 1.41 * (1.0 - ((t - 0.45) / 0.55).powf(1.7)) };
                    (spot(k, x, 12.6 - LONG * (t - t.powi(4) * 0.06), -0.55 + 0.3 * t + 1.9 * t.powi(3)), wide, 0.46 * (1.0 - t * 0.55))
                })
                .collect();
            blade(b, &line, [k * lean.sin(), 0.0, lean.cos()], -0.3, |v, d, top, _| {
                // Lomo oscuro, hoja satinada y el filo casi blanco.
                let satin = (chance((v * 9.0 + 20.0) as i32, 3, 5) - 0.5) * 0.09;
                let shine = ((d * 0.62 - v * 0.7 - 0.6).sin() * 0.5 + 0.5).powi(8) * 0.24;
                let tone = if v < -0.3 { 0.3 } else if v > 0.62 { 0.97 } else { 0.6 };
                EDGE.at((tone + satin + shine + if top { 0.05 } else { -0.13 }).clamp(0.0, 1.0))
            });
            glint(&mut m, &format!("lexDestello{side}{i}"), &me, spot(k, x, 5.6, 0.3), 3.8, 0xE6F2FF, own(1));
        }
        // De vez en cuando, un brillo que recorre la de en medio.
        let at = spot(k, 0.0, 8.4, 0.2);
        glint(&mut m, &format!("lexBrillo{side}"), &format!("lexGarra{side}1"), at, 2.4, 0xE6F2FF, clamp(sin(life() * 71.0 + k * 70.0) * 12.0 - 11.0, 0.0, 1.0) * clamp(own(0), 0.0, 1.0));
        // Chispas al salir.
        burst(&mut m, &format!("lexChispa{side}"), &hand, spot(k, 0.0, 11.4, 0.0), 6, 4.6, 0.26, [lit(0xFFE6A0), lit(0xFFB040)], clamp((&c - 0.36) * 6.0, 0.0, 1.0) * C.now());
    }
    m
}

/// Una estrella de cuatro puntas con filo.
fn star([x, y]: [f32; 2], size: f32) -> Rgba {
    let r = x.hypot(y);
    let a = y.atan2(x);
    let turn = (a + r * 0.11).rem_euclid(TAU / 4.0);
    let part = (turn - TAU / 8.0).abs() / (TAU / 8.0);
    let edge = size * (0.36 + 0.64 * part.powf(2.6));
    if r > edge || r < size * 0.13 {
        CLEAR
    } else if edge - r < 0.34 {
        NIGHTSTEEL.at(0.94)
    } else if r < size * 0.24 {
        NIGHTSTEEL.at(0.7)
    } else {
        NIGHTSTEEL.at(0.3 + if turn < TAU / 8.0 { 0.2 } else { 0.0 })
    }
}
/// Vendas ninja: tela pegada a la piel, con huecos por los que se ve el brazo y las
/// puntas sueltas. El izquierdo lleva un kunai; el derecho, un shuriken que a ratos
/// se suelta, da vueltas alrededor del brazo y vuelve a su sitio.
pub fn ninja() -> Model {
    let mut m = base("hand-ninja", 5.4);
    let c = C.turn();
    let ribbon = Hang { links: 5, rest: 10.0, run: 58.0, fall: 4.2, swim: 6.0, low: 8.0, force: 66.0, brake: 7.5, quick: 14.0, wave: 1.2, aside: 2.0 };
    m.before.extend(C.hang(ribbon, [arc(&c, 0.1, 0.24, 0.6, 0.8) * C.now() * 34.0, M::N(0.0)]));
    // Lo que se separa el shuriken, y las vueltas que da.
    m.before.push(C.set(0, arc(&c, 0.08, 0.2, 0.76, 0.9) * C.now()));
    m.before.push(C.set(1, smooth(clamp((&c - 0.12) * 1.32, 0.0, 1.0)) * 1080.0));
    m.before.push(C.set(2, arc(&c, 0.22, 0.34, 0.6, 0.74) * C.now()));
    for (k, side) in SIDES {
        let hand = format!("lexMano{side}");
        let seed = if k > 0.0 { 4 } else { 7 };
        let high = if k > 0.0 { 19.6 } else { 21.4 };
        // Una venda larga en espiral, de los nudillos para arriba: cada vuelta pisa un
        // poco la de abajo, y alguna deja ver la piel. Los dedos quedan al aire.
        let cloth = brush(move |s| {
            let (u, y) = (round(s, k, 4.64), s.at[1]);
            if y > high - cloud(u * 0.6, 2.0, seed) * 0.8 || !s.face.side() { return CLEAR; }
            // Dos vueltas a la vez: así sube inclinada y casa en la esquina.
            let band = y * 0.74 + u / (4.64 * 4.0) * 2.0 * k + (u * 0.9 + y).sin() * 0.05;
            let (n, t) = (band.floor(), band.rem_euclid(1.0));
            let bare = chance(n as i32, 9, seed) < 0.24 && t < 0.42 && (u * 0.34 + n * 1.7).sin() > -0.2;
            if bare { return CLEAR; }
            let weave = ((s.x + s.y) % 2) as f32 * 0.07 + (chance((u * 1.4) as i32, n as i32, seed) - 0.5) * 0.12;
            WRAP.at(0.46 + (chance(n as i32, 3, seed) - 0.5) * 0.2 + weave + if t < 0.17 { -0.34 } else if t > 0.82 { 0.3 } else { t * 0.1 })
        });
        of(&mut m, &hand).block(spot(k, 0.0, (13.0 + high) / 2.0, 0.0), [4.64, high - 13.0, 4.64], &cloth);
        for y in [14.4, high - 0.5] {
            cuff(of(&mut m, &hand), k, y, 0.5, 4.8, &solid(SILK, 0.5, 3));
        }
        let turn = [0.0, k * -90.0, 0.0];
        if k > 0.0 {
            // El kunai, atado al antebrazo.
            let at = spot(k, 2.55, 17.8, 0.0);
            let b = of(&mut m, &hand);
            cutout(b, at, turn, [[-1.1, -3.4], [1.1, 3.4]], 0.0, 0.42, GRAIN, |[x, y], _| {
                let a = x.abs();
                // La hoja, hacia la mano; el mango vendado y la argolla.
                let blade = if y < -0.2 { (3.35 + y).min((-0.2 - y) * 2.2 + 0.25) * 0.5 } else { 0.0 };
                let ring = (x.hypot(y - 2.75) - 0.5).abs() < 0.2;
                if a < blade.min(0.95) {
                    NIGHTSTEEL.at(if a < 0.13 { 0.24 } else if x > 0.0 { 0.72 } else { 0.92 })
                } else if ring {
                    NIGHTSTEEL.at(0.66)
                } else if a < 0.36 && (-0.3..2.2).contains(&y) {
                    SILK.at(if (y * 2.0).rem_euclid(1.0) < 0.5 { 0.62 } else { 0.34 })
                } else {
                    CLEAR
                }
            });
            for y in [17.0, 18.6] {
                cuff(b, k, y, 0.34, 5.02, &solid(WRAP, 0.2, 3));
            }
            glint(&mut m, "lexFulgor", &hand, plus(at, [k * 0.5, -1.6, 0.0]), 4.2, 0xE6F2FF, own(2) * (0.7 + sin(&c * 2300.0) * 0.3));
        } else {
            // El shuriken: gira con el brazo como eje y a la vez sobre sí mismo.
            let center = spot(k, 0.4, 16.6, 0.0);
            let orbit = "lexVuelta";
            m.bone(orbit, &hand, center).rotates("", own(1) * k, "");
            let at = spot(k, 2.7, 16.6, 0.0);
            let b = m.bone("lexShuriken", orbit, at);
            b.moves(own(0) * (3.6 * k), own(0) * (1.2 + sin(life() * 170.0) * 0.8), "");
            b.rotates(life() * 32.0 + own(1) * 5.0, "", own(0) * (78.0 * k)).scales(1.0 + own(0) * 0.4 + hit() * 0.25);
            cutout(b, at, turn, [[-2.4, -2.4], [2.4, 2.4]], 0.0, 0.34, GRAIN, |p, _| star(p, 2.35));
            // La estela del filo, solo mientras vuela.
            let b = m.bone("lexFilo", orbit, center);
            b.moves("", own(0) * 1.6, "").scales(grown(own(0)));
            hoop(b, center, [k * 6.6, 0.0, 0.0], [0.0, 0.0, 6.6], 9, [-0.02 * k, -0.42 * k], [0.4, 0.16], |a| {
                if a.v.abs() > 1.0 - a.t { CLEAR } else { lit(if a.t < 0.3 { 0xF4F9FF } else if a.t < 0.65 { 0xB8C8DE } else { 0x76869E }) }
            });
            glint(&mut m, "lexDestello", &hand, plus(at, [k * 0.5, 0.0, 0.0]), 4.6, 0xE6F2FF, (arc(&c, 0.03, 0.07, 0.09, 0.15) + arc(&c, 0.88, 0.91, 0.93, 0.99)) * C.now());
            burst(&mut m, "lexHumo", &hand, spot(k, 1.0, 16.6, 0.0), 7, 5.0, 1.2, [WRAP.at(0.86), WRAP.at(0.6)], clamp((&c - 0.09) * 5.0, 0.0, 1.0) * C.now());
        }
        // Las puntas sueltas: dos, una más corta.
        for (n, (y, z, links)) in [(high - 0.5, 1.6, 5), (14.4, 1.4, 4)].into_iter().enumerate() {
            let mut parent = hand.clone();
            for i in 0..links {
                let f = i as f32;
                let p = spot(k, 2.5, y - f * 1.75, z);
                let name = format!("lexCinta{side}{n}{i}");
                let [x, w] = C.link(i);
                let sway = if i == 0 { level(k) } else { step(k * 90.0 - f * 34.0) * go() * 7.0 };
                let b = m.bone(&name, &parent, p);
                b.rotates(x * if n == 0 { 1.0 } else { 0.72 } + sway, "", &w * 0.7 + if i == 0 { max(&w * -k, 0.0) * (0.6 * k) - 5.0 * k } else { M::N(0.0) });
                let last = i + 1 == links;
                b.cube([p[0] - 0.12, p[1] - 1.85, p[2] - 0.55], [0.24, 1.95, 1.1], &brush(move |s| {
                    let up = (s.at[1] - (p[1] - 1.85)) / 1.95;
                    // La última acaba deshilachada.
                    if last && up < chance(s.x, 5, 8) * 0.55 { return CLEAR; }
                    SILK.at(0.48 + daylight(s.face) + if s.x == 0 { 0.2 } else { 0.0 } + ((up + f) * 5.0).sin() * 0.12)
                }));
                parent = name;
            }
        }
    }
    m
}

/// Brazales de samurái: tela azul noche pegada al brazo, listones lacados de la muñeca
/// al codo y una placa con su blasón en el dorso; los dedos, al aire. A ratos los
/// listones se abren como un abanico, uno detrás de otro, y se cierran de golpe.
pub fn samurai() -> Model {
    let mut m = base("hand-samurai", 5.0);
    let c = C.turn();
    let cord = Hang { links: 3, rest: 0.0, run: 16.0, fall: 3.4, swim: 10.0, low: 0.0, force: 70.0, brake: 8.0, quick: 14.0, wave: 0.9, aside: 2.0 };
    m.before.extend(C.hang(cord, [M::N(0.0), M::N(0.0)]));
    // Por dónde va el brillo que los recorre.
    m.before.push(C.set(0, (&c - 0.52) * 3.4));
    let cloth = brush(|s| {
        if !s.face.side() { return CLEAR; }
        // Olas menudas, tono sobre tono.
        let [u, v] = [s.x as f32 / GRAIN, s.y as f32 / GRAIN];
        let row = (v * 1.6).floor();
        let x = ((u * 0.8 + (row % 2.0) * 0.5).rem_euclid(1.0) - 0.5) * 1.25;
        let r = x.hypot((v * 1.6).rem_euclid(1.0) * 0.62);
        INDIGO.at(if (r * 3.2).rem_euclid(1.0) < 0.34 { 0.62 } else { 0.3 })
    });
    let mail = brush(|s| {
        let ring = (s.x + (s.y / 2 % 2) * 2).rem_euclid(3) == 0 || s.y % 2 == 0;
        if !s.face.side() { CLEAR } else { MAIL.at(if ring { 0.66 } else { 0.18 }) }
    });
    let (silk, gold) = (solid(SILK, 0.55, 3), solid(OLDGOLD, 0.7, 3));
    // Un listón: laca negra con el brillo a lo largo, filo de oro y dos remaches.
    let slat = |[x, y]: [f32; 2]| {
        let (a, low) = (x.abs(), -5.5 + (x / 0.92).powi(2) * 0.5);
        if y < low || a > 0.92 { return CLEAR; }
        let rivet = [-0.62f32, -4.72].iter().any(|h| x.hypot(y - h) < 0.27);
        // Los cordones van con él: cerrados, casan unos con otros.
        let tie = [-1.75f32, -3.75].iter().any(|h| (y - h).abs() < 0.2);
        if rivet { OLDGOLD.at(0.92) } else if tie { SILK.at(if (x * 2.0 + y).rem_euclid(1.0) < 0.5 { 0.74 } else { 0.5 }) } else if a > 0.7 || y < low + 0.24 || y > -0.2 { OLDGOLD.at(0.52 - x * 0.16) } else { LACQUER.at(if (-0.42..-0.14).contains(&x) { 0.94 } else if x > 0.42 { 0.2 } else { 0.48 }) }
    };
    for (k, side) in SIDES {
        let hand = format!("lexMano{side}");
        let b = of(&mut m, &hand);
        cuff(b, k, 17.7, 6.4, 4.58, &cloth);
        cuff(b, k, 21.7, 1.7, 4.6, &mail);
        cuff(b, k, 20.8, 0.42, 4.84, &gold);
        cuff(b, k, 22.6, 0.36, 4.8, &silk);
        // La placa del dorso, con el borde de oro y el blasón: una flor.
        let turn = [0.0, k * -90.0, 0.0];
        let at = spot(k, 2.42, 13.5, 0.0);
        cutout(b, at, turn, [[-1.95, -1.4], [1.95, 1.4]], 0.0, 0.32, GRAIN, |[x, y], _| {
            let far = (x.abs() / 1.95).powf(3.0) + (y.abs() / 1.4).powf(3.0);
            if far > 1.0 { CLEAR } else if far > 0.5 { OLDGOLD.at(0.6 + y * 0.1) } else { LACQUER.at(0.5 + y * 0.12) }
        });
        sheet(b, plus(at, [k * 0.19, 0.0, 0.0]), turn, [1.0; 2], 0.1, |[x, y], _| {
            let (r, a) = (x.hypot(y), y.atan2(x) - TAU / 4.0);
            let petal = 0.98 * (0.55 + 0.45 * (a * 2.5).cos().abs());
            if r > petal { CLEAR } else if r < 0.28 { SILK.at(0.75) } else { OLDGOLD.at(0.95 - r * 0.2) }
        });
        cuff(b, k, 12.5, 0.32, 4.64, &silk);
        // Dos listones por cara, colgados del codo; por la de dentro no hace falta.
        for j in 0..6 {
            let (f, off) = (j as f32, if j % 2 == 0 { -1.12f32 } else { 1.12 });
            // De delante atrás, pasando por fuera.
            let (at, turn) = match j / 2 {
                0 => (spot(k, off * k, 20.6, -2.44), [0.0; 3]),
                1 => (spot(k, 2.44, 20.6, off), [0.0, k * -90.0, 0.0]),
                _ => (spot(k, -off * k, 20.6, 2.44), [0.0, 180.0, 0.0]),
            };
            let me = format!("lexListon{side}{j}");
            let b = m.bone(&me, &hand, at);
            let open = keys(&c, &[(0.06 + f * 0.035, 0.0), (0.24 + f * 0.035, 26.0), (0.4, 23.0), (0.47, 24.0), (0.505, -2.5), (0.56, 0.0)]) * C.now() + hit() * 9.0 + thump(0) * 5.0;
            match j / 2 {
                0 => b.rotates(open * -1.0, "", ""),
                1 => b.rotates("", "", open * -k),
                _ => b.rotates(open, "", ""),
            };
            cutout(b, at, turn, [[-1.0, -5.6], [1.0, 0.0]], 0.0, 0.3, GRAIN, move |p, _| slat(p));
            // El brillo, cuando pasa por él.
            let b = m.bone(&format!("{me}b"), &me, at);
            b.scales(shown(both(below(own(0), 0.4 + f * 0.2), below(0.1 + f * 0.2, own(0)))));
            sheet(b, plus(at, [0.0, -2.8, 0.0]), [0.0, turn[1], 0.0], [0.7, 2.6], 0.44, |[x, y], _| if (x + y * 0.5 + 6.0).rem_euclid(1.5) < 0.62 { lit(0xFFF6D8) } else { CLEAR });
        }
        glint(&mut m, &format!("lexDestello{side}"), &hand, plus(at, [k * 0.8, 0.0, 0.0]), 4.0, 0xFFF1D0, arc(&c, 0.49, 0.53, 0.56, 0.7) * C.now());
        // El lazo, con sus borlas.
        let mut parent = hand;
        for i in 0..3 {
            let f = i as f32;
            let p = spot(k, 2.6, 16.1 - f * 1.4, 2.3);
            let me = format!("lexCordon{side}{i}");
            let [x, z] = C.link(i);
            let sway = if i == 0 { level(k) } else { step(k * 90.0 - f * 30.0) * go() * 6.0 };
            let b = m.bone(&me, &parent, p);
            b.rotates(x + sway, "", &z * 0.6 + if i == 0 { max(&z * -k, 0.0) * (0.5 * k) - 4.0 * k } else { M::N(0.0) });
            b.cube([p[0] - 0.17, p[1] - 1.45, p[2] - 0.17], [0.34, 1.5, 0.34], &silk);
            if i == 0 {
                for z in [0.62, -0.62] {
                    b.block(plus(p, [0.0, 0.1, z]), [0.34, 0.7, 1.0], &silk).spun(plus(p, [0.0, 0.1, z]), [z * 32.0, 0.0, 0.0]);
                }
            } else if i == 2 {
                b.block(plus(p, [0.0, -1.45, 0.0]), [0.6, 0.4, 0.6], &gold);
                b.cube([p[0] - 0.32, p[1] - 3.0, p[2] - 0.32], [0.64, 1.5, 0.64], &brush(|s| SILK.at(0.5 + if s.x % 2 == 0 { 0.2 } else { -0.1 } + daylight(s.face))));
            }
            parent = me;
        }
    }
    m
}

// --- el guantelete ---

const GEMS: [Ramp; 6] = [
    Ramp([0x22083E, 0x4A1282, 0x7C24C8, 0xA84CF5, 0xCF90FF, 0xF6E6FF]),
    Ramp([0x061C48, 0x0C3C92, 0x1A66DC, 0x3F96FF, 0x8CC8FF, 0xE6F5FF]),
    Ramp([0x3C0408, 0x740A12, 0xBE1420, 0xF03A3A, 0xFF8274, 0xFFE4DC]),
    Ramp([0x4A1C02, 0x8C3A06, 0xD06410, 0xFF9428, 0xFFC068, 0xFFF0D2]),
    Ramp([0x043016, 0x0A5C2A, 0x149646, 0x34D06A, 0x88F2A6, 0xE6FFEC]),
    Ramp([0x4A3602, 0x8C6A08, 0xD0A416, 0xFFD838, 0xFFEC88, 0xFFFBE0]),
];
/// Las seis: en qué cara van (0 fuera, 1 delante), lo corrido a lo ancho, la altura, lo que
/// sobresale y el radio. Cuatro en los nudillos, la del pulgar y la grande del dorso.
const SET: [(u8, P2, f32, f32); 6] = [
    (0, [-1.72, 14.36], 2.58, 0.46), (0, [-0.58, 14.02], 2.58, 0.46), (0, [0.58, 14.02], 2.58, 0.46), (0, [1.72, 14.36], 2.58, 0.46), (1, [0.1, 14.95], 2.84, 0.42), (0, [0.0, 16.6], 2.64, 0.8),
];
/// Una piedra redonda, tallada: la mesa clara, las facetas de arriba con luz y las de abajo en
/// sombra. `flank`: va en la cara de fuera.
fn gem(b: &mut Bone, at: V3, r: f32, colors: Ramp, flank: bool) {
    let stone = brush(move |s| {
        if s.face == Face::Up { return lit(colors.0[4]); }
        if s.face == Face::Down { return rgb(colors.0[1]); }
        let [x, y] = [if flank { s.at[2] - at[2] } else { s.at[0] - at[0] } / r, (s.at[1] - at[1]) / r];
        if x.abs() + y.abs() > 1.42 { return CLEAR; }
        let wide = x.abs().max(y.abs()).max((x.abs() + y.abs()) * 0.74);
        lit(if (x + 0.3).hypot(y - 0.34) < 0.26 { 0xFFFFFF } else if wide < 0.5 { colors.0[4] } else if y > x.abs() * 0.4 { colors.0[4] } else if y < -x.abs() * 0.8 { colors.0[2] } else { colors.0[3] })
    });
    let thick = 0.5;
    b.block(at, if flank { [thick, r * 2.0, r * 2.0] } else { [r * 2.0, r * 2.0, thick] }, &stone);
}
/// Hasta dónde llega el metal del guantelete en cada punto.
fn raised(side: u8, u: f32, y: f32) -> f32 {
    const JOINT: f32 = -0.5;
    // El puño del guante, que baja en pico sobre la mano.
    let low = 18.3 + u.abs() * 0.34;
    if y > low {
        return if y > 21.0 || y < low + 0.3 { 1.0 } else if y > 20.75 { JOINT } else { 0.0 };
    }
    // La muñeca, hundida.
    if y > 18.0 { return JOINT; }
    if let Some((_, [a, b], _, r)) = SET.iter().find(|(s, [a, b], _, r)| *s == side && (u - a).hypot(y - b) < r + 0.32) {
        // El engarce: un aro alrededor de cada piedra.
        return if (u - a).hypot(y - b) < *r - 0.1 { 0.0 } else if side == 1 { 2.0 } else { 1.0 };
    }
    match side {
        0 => {
            // La placa del dorso, dentada, y los dedos por debajo de los nudillos.
            let (a, b) = (u, y - 16.6);
            let teeth = ((b.atan2(a) / TAU * 12.0).rem_euclid(1.0) - 0.5).abs() < 0.3;
            if a.hypot(b) < if teeth { 1.72 } else { 1.4 } { return 1.0; }
            if y > 13.5 { return 0.0; }
            let gap = ((u + 2.5) / 1.25).rem_euclid(1.0) * 1.25;
            if (gap < 0.25 && u > -2.2) || (12.5..12.75).contains(&y) { JOINT } else { 0.0 }
        }
        1 => {
            // El pulgar, por delante.
            let round = if y < 13.4 { (13.4 - y) * 0.9 } else { 0.0 };
            if (12.7..15.8).contains(&y) && (u - 0.1).abs() < 0.94 - round * 0.5 { if (13.9..14.15).contains(&y) { 0.0 } else { 1.0 } } else { 0.0 }
        }
        2 if (13.4..13.65).contains(&y) || (15.9..16.15).contains(&y) => JOINT,
        _ => 0.0,
    }
}
/// Guantelete de las gemas: uno solo, en la izquierda. Metal dorado y viejo, ceñido al brazo,
/// con los nudillos, el pulgar y el dorso engastados. A ratos se encienden una a una, cada una
/// suelta una luz que gira alrededor del puño, y revientan juntas.
pub fn gauntlet() -> Model {
    let mut m = base("hand-gems", 6.2);
    let c = C.turn();
    for i in 0..6 {
        let f = i as f32;
        m.before.push(C.set(i, arc(&c, 0.05 + f * 0.08, 0.1 + f * 0.08, 0.79, 0.84) * C.now()));
    }
    m.before.push(C.set(6, clamp((&c - 0.8) * 5.0, 0.0, 1.0) * C.now()));
    let (k, side) = SIDES[0];
    let b = m.bone("lexGuante", &format!("lexMano{side}"), spot(k, 0.0, 17.0, 0.0));
    carve(b, k, [11.5, 21.5], raised, |side, [u, y], face, relief| {
        if raised(side, u, y) < -0.1 {
            // Las juntas, casi negras.
            return AGED.at(0.08);
        }
        if side == 3 && y < 18.0 {
            // La palma: malla fina.
            return AGED.at(0.2 + if ((u * 4.0).floor() + (y * 4.0).floor()) as i32 % 2 == 0 { 0.12 } else { 0.0 });
        }
        // Lo grabado: dos flechas en el puño, un arco alrededor de la placa y el filo del dorso.
        let cut = if y > 18.6 {
            let v = (y - 19.0 - u.abs() * 0.4) / 0.62;
            (0.0..2.0).contains(&v) && v.rem_euclid(1.0) < 0.26
        } else {
            side == 0 && (14.9..18.2).contains(&y) && (u.hypot(y - 16.6) - 1.98).abs() < 0.07 || side == 2 && (u.abs() - 1.5).abs() < 0.07 && y > 13.8
        };
        let worn = (cloud(u * 1.2 + side as f32 * 9.0, y * 1.1, 7) - 0.5) * 0.2;
        AGED.smooth(if cut { 0.16 } else { 0.56 + polish(face, u, 2.3) + relief + worn })
    });
    let hand = format!("lexMano{side}");
    for (i, (face, [u, y], out, r)) in SET.into_iter().enumerate() {
        let f = i as f32;
        let flank = face == 0;
        let at = if flank { spot(k, out, y, u) } else { spot(k, u, y, -out) };
        let b = m.bone(&format!("lexGema{i}"), &hand, at);
        // Late por turnos.
        let beat = clamp(sin(life() * 95.0 - f * 60.0) * 5.0 - 4.0, 0.0, 1.0) * 0.14;
        b.scales(1.0 + beat + own(i) * 0.36 + hit() * 0.2);
        gem(b, at, r, GEMS[i], flank);
        let near = plus(at, if flank { [k * 0.7, 0.0, 0.0] } else { [0.0, 0.0, -0.7] });
        glint(&mut m, &format!("lexDestello{i}"), &hand, near, 3.4, GEMS[i].0[4], arc(&c, 0.04 + f * 0.08, 0.09 + f * 0.08, 0.1 + f * 0.08, 0.2 + f * 0.08) * C.now());
    }
    // Las seis luces: cada vez más deprisa.
    let flat = calm(&mut m, k, side);
    let center = spot(k, 0.8, 13.6, 0.0);
    m.bone("lexCorro", &flat, center).rotates("", &c * &c * 1500.0, "").scales(1.0 + own(6) * 0.8);
    for (i, r) in GEMS.into_iter().enumerate() {
        let f = i as f32;
        for j in 0..5 {
            // La luz y su estela, cada trozo más pequeño y más oscuro.
            let g = j as f32;
            let (s, q) = ((f / 6.0 - g * 0.026) * TAU).sin_cos();
            let p = plus(center, [q * 4.9, 0.0, s * 4.9]);
            let b = m.bone(&format!("lexLuz{i}x{j}"), "lexCorro", p);
            b.moves("", sin(life() * 160.0 + f * 60.0 - g * 12.0) * 1.4, "").scales(grown(own(i) * (1.0 - own(6))));
            if j == 0 {
                b.rotates(life() * 170.0, life() * 130.0, "");
                b.block(p, [1.15; 3], &lamp(r.0[3], r.0[5]));
            } else {
                b.block(p, [0.9 - g * 0.15; 3], &plain(lit(r.0[if j < 3 { 4 } else { 3 }])));
            }
        }
        burst(&mut m, &format!("lexChispa{i}"), &flat, center, 3, 10.0, 0.6, [lit(r.0[4]), lit(r.0[3])], own(6));
    }
    wave_ring(&mut m, "lexOnda", &flat, center, [[8.5, 0.0, 0.0], [0.0, 0.0, 8.5]], 0.5, GEMS[5], own(6));
    m
}
