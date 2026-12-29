//! Cascos y capuchas.

use super::hats::loosely;
use super::*;
use crate::craft::near;

const LACQUER: Ramp = Ramp([0x08080B, 0x111117, 0x1D1D26, 0x2D2D3A, 0x4A4A60, 0x8585A3]);
const SILK: Ramp = Ramp([0x2E0509, 0x540A12, 0x86131D, 0xB8212A, 0xE2413F, 0xFF8A78]);
const IRON: Ramp = Ramp([0x0B0C10, 0x171920, 0x262A34, 0x3B404E, 0x5E6678, 0xA3ADC2]);
const SHROUD: Ramp = Ramp([0x08080B, 0x131318, 0x212128, 0x33333E, 0x4C4C5B, 0x80809A]);
const HULL: Ramp = Ramp([0x4A4F5E, 0x737989, 0x9CA2B0, 0xC2C7D1, 0xE2E5EB, 0xFFFFFF]);
const GLASS: Ramp = Ramp([0x3A1D08, 0x7A4210, 0xB9701C, 0xE9A233, 0xFFD36B, 0xFFF6CF]);

/// Kabuto: laca negra, cordones rojos y cuernos de oro. Pliega los cuernos, los
/// abre de golpe y se le eriza el cubrenucas.
pub fn samurai() -> Model {
    let mut m = base("head-samurai", 4.8);
    let c = C.turn();
    m.before.push(C.set(0, keys(&c, &[(0.03, 0.0), (0.22, -1.0), (0.34, -1.0), (0.42, 0.4), (0.5, 0.24), (0.82, 0.24), (0.94, 0.0)]) * C.now()));
    m.before.push(C.set(1, keys(&c, &[(0.2, 0.0), (0.34, -0.3), (0.44, 1.0), (0.8, 0.9), (0.95, 0.0)]) * C.now()));
    m.before.push(C.set(2, arc(&c, 0.36, 0.43, 0.5, 0.8) * C.now()));
    let cord = Hang { links: 3, rest: 24.0, run: 46.0, fall: 4.0, swim: 6.0, low: 4.0, force: 70.0, brake: 8.0, quick: 14.0, wave: 0.8, aside: 1.4 };
    m.before.extend(C.hang(cord, [own(1) * 22.0, M::N(0.0)]));
    loosely(&mut m, 0.25, [own(0) * 4.0, M::N(0.0), M::N(0.0)], M::N(0.0));
    let gold = plate_metal(OLDGOLD, 0.52, 2);
    let bowl = brush(|s| {
        let [u, v] = skin(s);
        // Costillas con remaches de oro.
        let rib = (u * 0.78 + 0.4).rem_euclid(1.0);
        let edge = if s.h > 3 && s.y == 0 { 0.2 } else { 0.0 };
        if s.face.side() && rib < 0.2 && (v * 0.8).rem_euclid(1.0) < 0.3 {
            OLDGOLD.at(0.72)
        } else {
            LACQUER.at(0.38 + daylight(s.face) + edge + if rib < 0.2 { 0.3 } else if rib < 0.42 { -0.12 } else { 0.0 })
        }
    });
    let b = of(&mut m, "lexCabeza");
    b.cube([-5.15, 30.9, -5.15], [10.3, 2.9, 10.3], &bowl).cube([-4.6, 33.8, -4.6], [9.2, 1.5, 9.2], &bowl).cube([-3.4, 35.3, -3.4], [6.8, 0.9, 6.8], &bowl);
    b.cube([-5.3, 30.4, -5.3], [10.6, 0.65, 10.6], &gold).cube([-1.0, 36.2, -1.0], [2.0, 0.5, 2.0], &gold).cube([-0.5, 36.7, -0.5], [1.0, 0.7, 1.0], &gold);
    // La visera, con su filo de oro.
    cutout(b, [0.0, 31.9, 0.0], [-90.0 + 14.0, 0.0, 0.0], [[-5.0, -8.25], [5.0, -5.0]], 0.0, 0.45, GRAIN, |[x, z], _| {
        let long = 8.1 - (x.abs() / 5.0).powi(3) * 1.9;
        if -z > long { CLEAR } else if long + z < 0.45 { OLDGOLD.at(0.7) } else { LACQUER.at(0.46 + (x * 1.4).sin() * 0.1) }
    });
    for (k, side) in SIDES {
        // Las alas de los lados de la cara.
        cutout(of(&mut m, "lexCabeza"), [k * 5.0, 28.9, -4.9], [0.0, k * -34.0, 0.0], [[k.min(0.0) * 3.4, 0.0], [k.max(0.0) * 3.4, 3.4]], 0.0, 0.5, GRAIN, move |[x, y], _| {
            let x = x.abs();
            let (dx, dy) = ((x - 1.7).abs(), (y - 1.7).abs());
            let far = dx.max(dy).max((dx + dy) * 0.72);
            if far > 1.68 {
                CLEAR
            } else if far > 1.25 {
                OLDGOLD.at(0.66 + if y > 1.7 { 0.12 } else { -0.12 })
            } else if dx.hypot(dy) < 0.62 {
                OLDGOLD.at(0.82)
            } else {
                SILK.at(0.5 + (y - 1.7) * 0.12)
            }
        });
        // Los cuernos del casco.
        let at = [k * 0.8, 32.6, -6.0];
        let b = m.bone(&format!("lexKuwagata{side}"), "lexCabeza", at);
        b.rotates(own(0) * 6.0 - pace() * 2.0, "", (own(0) * 37.0 + sin(life() * 84.0) * 1.1 + kick(1) * 5.0 - thump(0) * 5.0) * k);
        cutout(b, at, [0.0; 3], [[k.min(0.0) * 7.0, -1.0], [k.max(0.0) * 7.0, 11.25]], 0.0, 0.5, GRAIN, move |[x, y], _| {
            let p = [x.abs(), y];
            let line = [[0.0, 0.2], [1.6, 0.5], [3.3, 1.8], [4.6, 4.2], [5.1, 7.0], [4.8, 9.6]];
            let (d, t) = near(&line, p);
            let half = 0.5 + t * 0.85;
            // La muesca redonda de la punta.
            let bite = (p[0] - 4.75f32).hypot(p[1] - 10.3) < 0.85;
            if d > half || bite || p[0] < 0.0 { CLEAR } else { OLDGOLD.at(0.56 + t * 0.14 + if d > half - 0.3 { 0.2 } else { 0.0 } + (chance((y * 4.0) as i32, 0, 3) - 0.5) * 0.12) }
        });
    }
    // La piedra de la frente.
    let at = [0.0, 32.8, -6.1];
    let b = m.bone("lexGema", "lexCabeza", at);
    b.scales(1.0 + own(2) * 0.32);
    b.block(at, [2.7, 2.7, 0.7], &gold).spun(at, [0.0, 0.0, 45.0]);
    jewel(b, [0.0, 32.8, -6.4], 1.7, [0.0, 0.0, 45.0], Ramp([0x2A0508, 0x5A0A10, 0xA81522, 0xE8303A, 0xFF7A6C, 0xFFE2D8]));
    glint(&mut m, "lexDestello", "lexGema", [0.0, 32.8, -7.1], 3.4, 0xFFF1D0, own(2) * (0.75 + buzz(900.0, 0.0) * 0.25));
    // El cubrenucas: tres filas de láminas cosidas, cada una más abierta.
    for j in 0..3 {
        let (f, y) = (j as f32, 30.7 - j as f32 * 1.5);
        let b = m.bone(&format!("lexShikoro{j}"), "lexCabeza", [0.0, y, 0.0]);
        let open = 1.0 + own(1) * (0.07 + f * 0.05) + clamp(var("f"), 0.0, 12.0) * air() * (0.004 + f * 0.004);
        b.motion.scale = [open.to_string(), String::new(), open.to_string()];
        b.moves("", own(1) * (0.35 + f * 0.75) + (var(["h1", "h2", "h3"][j]) * 0.02) + sin(life() * 90.0 - f * 50.0) * 0.06, "");
        let w = 5.4 + f * 0.72;
        let a = w * 0.52;
        for [p, q] in [[[w, -2.7], [w, a]], [[w, a], [a, w + 0.2]], [[a, w + 0.2], [-a, w + 0.2]], [[-a, w + 0.2], [-w, a]], [[-w, a], [-w, -2.7]]] {
            panel(b, [p, q], y, -25.0 - f * 4.0, [-2.25, 0.0], 0.4, GRAIN, |[u, y], _| {
                let col = (u * 1.25).rem_euclid(1.0);
                if y < -1.95 {
                    OLDGOLD.at(0.66)
                } else if y > -1.15 {
                    // Los cordones, y la laca entre ellos.
                    if col < 0.62 { SILK.at(0.62 + (y + 0.6) * 0.3 - if col > 0.4 { 0.18 } else { 0.0 }) } else { LACQUER.at(0.2) }
                } else {
                    LACQUER.at(if col < 0.2 { 0.1 } else if y > -1.4 { 0.8 } else { 0.5 })
                }
            });
        }
    }
    // El lazo de atrás.
    let silk = solid(SILK, 0.55, 3);
    let b = of(&mut m, "lexCabeza");
    b.cube([-0.7, 30.3, 5.2], [1.4, 1.3, 1.9], &silk);
    for k in [1.0, -1.0] {
        cutout(b, [k * 0.5, 30.9, 6.7], [0.0, 0.0, k * 10.0], [[k.min(0.0) * 2.6, -1.0], [k.max(0.0) * 2.6, 1.0]], 0.0, 0.6, GRAIN, |[x, y], _| {
            let (dx, dy) = ((x.abs() - 1.3) / 1.3, y / 0.95);
            let r = dx.hypot(dy);
            if r > 1.0 { CLEAR } else if r < 0.4 { SILK.at(0.12) } else { SILK.at(0.6 + dy * 0.2) }
        });
    }
    for (k, side) in SIDES {
        let mut parent = "lexCabeza".to_string();
        for i in 0..3 {
            let p = [k * 0.75, 30.3 - i as f32 * 1.9, 6.8];
            let [x, z] = C.link(i);
            let me = format!("lexCordon{side}{i}");
            let b = m.bone(&me, &parent, p);
            b.rotates(if i == 0 { max(x + plumb(), 18.0) } else { x }, "", z + if i == 0 { M::N(k * 9.0) } else { M::N(0.0) });
            b.cube([p[0] - 0.35, p[1] - 1.95, p[2] - 0.3], [0.7, 2.0, 0.6], &silk);
            if i == 2 {
                b.cube([p[0] - 0.55, p[1] - 2.2, p[2] - 0.5], [1.1, 0.5, 1.0], &gold).cube([p[0] - 0.6, p[1] - 3.9, p[2] - 0.55], [1.2, 1.7, 1.1], &brush(|s| SILK.at(0.5 + if s.x % 2 == 0 { 0.16 } else { -0.12 } + daylight(s.face))));
            }
            parent = me;
        }
    }
    m
}

/// Un destello en cruz que solo sale cuando toca.
#[allow(clippy::too_many_arguments)]
pub fn glint(m: &mut Model, name: &str, parent: &str, at: V3, size: f32, color: u32, much: M) {
    let b = m.bone(name, parent, at);
    b.rotates("", "", life() * 40.0);
    b.scales(grown(much));
    let ray = brush(move |s| {
        let [u, v] = s.uv();
        let far = (u - 0.5).abs().max((v - 0.5).abs()) * 2.0;
        if far < 0.35 { lit(0xFFFFFF) } else { lit(color) }
    });
    for (w, h) in [(size, 0.32), (0.32, size), (size * 0.34, size * 0.34)] {
        b.block(at, [w, h, 0.12 + h * 0.03], &ray);
    }
}

/// Segador: capucha raída, con la punta caída. La cara se hunde en la sombra y
/// se encienden dos ojos.
pub fn reaper() -> Model {
    let mut m = base("head-reaper", 5.4);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.05, 0.17, 0.85, 0.96) * C.now()));
    m.before.push(C.set(1, keys(&c, &[(0.17, 0.0), (0.23, 1.0), (0.48, 1.0), (0.5, 0.04), (0.54, 1.0), (0.8, 1.0), (0.86, 0.0)]) * C.now()));
    let tail = Hang { links: 4, rest: 0.0, run: 34.0, fall: 3.0, swim: 6.0, low: 8.0, force: 60.0, brake: 8.0, quick: 12.0, wave: 0.9, aside: 1.2 };
    m.before.extend(C.hang(tail, [own(0) * 16.0, own(1) * sin(life() * 90.0) * 14.0]));
    loosely(&mut m, 0.12, [own(0) * 7.0, M::N(0.0), own(1) * sin(life() * 60.0) * 5.0], M::N(0.0));
    // Paño con pliegues que caen, claros en el lomo.
    let weave = |u: f32, v: f32, tone: f32| {
        let fold = (u * 1.9 + cloud(u * 0.35, v * 0.12, 43) * 5.0).sin();
        felt_at(SHROUD, tone + 0.05 + fold * 0.12 + if fold > 0.8 { 0.12 } else { 0.0 }, u * 1.15, v * 0.5, 41)
    };
    let cloth = move |tone: f32| {
        brush(move |s| {
            let [u, v] = skin(s);
            weave(u, v, tone + daylight(s.face) + if s.h > 3 && s.y == 0 { 0.15 } else { 0.0 })
        })
    };
    // Los bajos, deshilachados.
    let torn = |u: f32, seed: u32| (chance((u * 2.0).floor() as i32, 1, seed) * 1.5).max(chance((u * 0.8).floor() as i32, 2, seed) * 2.6 - 0.6);
    let b = of(&mut m, "lexCabeza");
    b.cube([-5.5, 32.9, -5.9], [11.0, 1.1, 11.5], &cloth(0.42)).cube([-4.1, 34.0, -5.5], [8.2, 0.9, 10.3], &cloth(0.46)).cube([-2.3, 34.9, -4.8], [4.6, 0.6, 8.4], &cloth(0.5));
    // El arco de delante, en dos capas: la de dentro, casi negra.
    for (z, wide, high, tone) in [(-6.05, 4.35, 32.0, 0.5), (-5.35, 4.05, 31.3, 0.1)] {
        cutout(b, [0.0, 24.0, z], [0.0; 3], [[-5.6, -1.5], [5.6, 11.75]], 0.0, 0.7, GRAIN, move |[x, y], _| {
            let (a, up) = (x.abs(), y + 24.0);
            let rim = 35.6 - a * 0.2 - (a / 5.6).powi(4) * 1.1;
            let hole = if up < 27.5 { wide } else { wide * (1.0 - ((up - 27.5) / (high - 27.5)).clamp(0.0, 1.0).powf(1.7)).sqrt() };
            if up > rim || a < hole || up < 23.0 + torn(x + 20.0, 7) * 0.8 || (tone < 0.2 && up > 33.6) {
                CLEAR
            } else if a - hole < 0.45 && tone > 0.2 {
                SHROUD.at(0.98)
            } else if (0.7..0.95).contains(&(a - hole)) && tone > 0.2 {
                rgb(0x2F7C98)
            } else {
                weave(x, y, tone + (up - 30.0) * 0.012)
            }
        });
    }
    // Los lados y la nuca, sueltos.
    for (k, side) in SIDES {
        let at = [k * 5.55, 33.2, 0.0];
        let b = m.bone(&format!("lexLado{side}"), "lexCabeza", at);
        b.rotates("", "", (sin(life() * 74.0 + k * 50.0) * 1.2 - 1.6 - min(pace(), 1.2) * 4.0 - clamp(var("f"), 0.0, 14.0) * air() * 0.9 + step(k * 90.0) * go() * 2.0 - own(1) * 4.0) * k);
        cutout(b, at, [0.0, 90.0, 0.0], [[-5.8, -10.6], [6.2, 0.0]], 0.0, 0.5, GRAIN, move |[x, y], _| {
            // x va hacia delante.
            let front = 6.1 - (y / 10.0).powi(2) * 2.0;
            if x > front || y < -10.4 + torn(x + 9.0, 11) { CLEAR } else if front - x < 0.4 { SHROUD.at(0.92) } else { weave(x + 40.0, y, 0.42 + y * 0.012) }
        });
    }
    let at = [0.0, 33.2, 5.35];
    let b = m.bone("lexNuca", "lexCabeza", at);
    b.rotates(2.0 + sin(life() * 66.0) * 1.2 + min(pace(), 1.2) * 9.0 + clamp(var("f"), 0.0, 14.0) * air() * 1.3, "", "");
    cutout(b, at, [0.0; 3], [[-5.8, -11.4], [5.8, 0.0]], 0.0, 0.5, GRAIN, move |[x, y], _| if y < -11.2 + torn(x + 30.0, 13) { CLEAR } else { weave(x, y, 0.4 + y * 0.01) });
    // La punta, caída hacia atrás.
    let mut parent = "lexCabeza".to_string();
    for (i, (wide, long, turn)) in [(6.4, 2.6, -78.0), (4.6, 2.5, -20.0), (3.1, 2.4, -24.0), (1.8, 2.6, -26.0)].into_iter().enumerate() {
        let p = if i == 0 { [0.0, 33.6, 3.6] } else { [0.0, 33.6 + [0.0, 2.6, 5.1, 7.5][i], 3.6] };
        let me = format!("lexPunta{i}");
        let [x, z] = C.link(i);
        let b = m.bone(&me, &parent, p).turn([turn, 0.0, 0.0]);
        b.rotates(x * 0.7, "", z * 0.8);
        b.cube([-wide / 2.0, p[1] - 0.3, p[2] - wide * 0.34], [wide, long + 0.5, wide * 0.68], &cloth(0.44 + i as f32 * 0.03));
        parent = me;
    }
    // La sombra cae como un telón, y dentro, los ojos.
    let b = m.bone("lexSombra", "lexCabeza", [0.0, 32.2, -4.8]);
    b.motion.scale = [String::new(), grown(own(0)).to_string(), String::new()];
    b.cube([-4.3, 23.8, -5.0], [8.6, 8.4, 0.25], &brush(|s| if s.y > s.h - 5 && chance(s.x / 2, s.y / 2, 9) > 0.5 { CLEAR } else { rgb(0x050507) }));
    for (k, side) in SIDES {
        let at = [k * 1.95, 27.7, -5.3];
        let b = m.bone(&format!("lexOjo{side}"), "lexCabeza", at);
        b.motion.scale = [grown(clamp(own(1) * 3.0, 0.0, 1.0)).to_string(), grown(own(1)).to_string(), String::new()];
        cutout(b, at, [0.0; 3], [[-1.25, -0.75], [1.25, 0.75]], 0.0, 0.2, GRAIN, move |[x, y], _| {
            let y = y + x * k * -0.3;
            let h = 0.62 * (1.0 - (x / 1.25).powi(2));
            if y.abs() > h { CLEAR } else if x.abs() < 0.5 { lit(0xFFFFFF) } else { lit(0x8FE9FF) }
        });
        sparks(&mut m, &format!("lexAlma{side}"), "lexCabeza", [k * 2.6, 28.0, -5.5], 2, 3.6, 0.42, [lit(0x8FE9FF), lit(0x3FA9D8)], own(1));
    }
    m
}

/// Yelmo negro: visera de pico, respiraderos y penacho de crin. Levanta la
/// visera, mira, y la deja caer de un golpe.
pub fn knight() -> Model {
    let mut m = base("head-knight", 4.8);
    let c = C.turn();
    m.before.push(C.set(0, keys(&c, &[(0.05, 0.0), (0.22, 1.1), (0.29, 1.0), (0.62, 1.0), (0.68, 1.06), (0.74, 0.0)]) * C.now()));
    m.before.push(C.set(1, arc(&c, 0.73, 0.75, 0.76, 0.96) * C.now()));
    let mane = Hang { links: 6, rest: 0.0, run: 34.0, fall: 3.4, swim: 6.0, low: 5.0, force: 60.0, brake: 7.0, quick: 13.0, wave: 1.0, aside: 1.5 };
    m.before.extend(C.hang(mane, [own(1) * -26.0, M::N(0.0)]));
    loosely(&mut m, 0.1, [own(1) * (buzz(2600.0, 0.0) * 3.0), M::N(0.0), own(1) * (buzz(2100.0, 70.0) * 2.0)], M::N(0.0));
    let (iron, trim) = (plate_metal(IRON, 0.36, 3), plate_metal(IRON, 0.66, 5));
    let b = of(&mut m, "lexCabeza");
    for k in [1.0, -1.0] {
        b.cube([if k > 0.0 { 5.08 } else { -5.68 }, 24.0, -4.4], [0.6, 9.2, 10.0], &iron);
        // Remaches.
        for (y, z) in [(25.0, 4.3), (27.6, 4.3), (30.2, 4.3), (32.3, 1.4), (32.3, -1.4)] {
            b.block([k * 5.75, y, z], [0.35, 0.6, 0.6], &trim);
        }
    }
    b.cube([-5.2, 23.8, 5.06], [10.4, 9.4, 0.6], &iron).cube([-0.45, 24.2, 5.5], [0.9, 9.4, 0.45], &trim);
    b.cube([-5.45, 33.05, -5.35], [10.9, 0.8, 10.8], &iron).cube([-4.4, 33.85, -4.5], [8.8, 0.75, 9.2], &iron);
    b.cube([-0.7, 34.2, -5.5], [1.4, 1.3, 11.2], &trim);
    b.cube([-5.45, 30.7, -5.75], [10.9, 2.6, 0.8], &iron).cube([-5.6, 30.5, -5.95], [11.2, 0.6, 0.5], &trim);
    // La barbera y el cuello, que se abre por abajo.
    // Por los lados sale lo justo para que quepan un casco o el pelo.
    for k in [1.0, -1.0] {
        for [p, q] in [[[k * 5.45, -3.9], [k * 5.35, -5.6]], [[k * 5.35, -5.6], [0.0, -7.3]]] {
            panel(b, [p, q], 23.6, 0.0, [0.0, 2.75], 0.5, GRAIN, |[u, y], _| {
                let shine = ((u * 0.9 + y).sin() * 0.5 + 0.5).powi(3) * 0.2;
                IRON.at(if y > 2.35 { 0.76 } else { 0.38 + shine })
            });
        }
    }
    for [p, q] in [[[-2.9, -5.6], [2.9, -5.6]], [[2.9, -5.6], [5.6, -2.9]], [[5.6, -2.9], [5.6, 2.9]], [[5.6, 2.9], [2.9, 5.6]], [[2.9, 5.6], [-2.9, 5.6]], [[-2.9, 5.6], [-5.6, 2.9]], [[-5.6, 2.9], [-5.6, -2.9]], [[-5.6, -2.9], [-2.9, -5.6]]] {
        panel(b, [p, q], 24.7, -26.0, [-1.5, 0.0], 0.45, GRAIN, |[_, y], _| IRON.at(if y < -1.1 { 0.8 } else { 0.42 }));
    }
    // La visera.
    let b = m.bone("lexVisera", "lexCabeza", [0.0, 30.2, -1.6]);
    b.rotates(own(0) * -58.0 + own(1) * (buzz(2900.0, 0.0) * 4.0) - kick(0) * 5.0 - thump(0) * 3.0, "", "");
    for k in [1.0, -1.0] {
        // La mejilla, y el pico que sale hacia delante.
        panel(b, [[k * 6.0, -2.2], [k * 5.8, -5.75]], 25.7, 0.0, [0.0, 5.5], 0.55, GRAIN, |[u, y], _| {
            let (low, top) = (1.35 - u * 0.12, 4.75);
            let shine = ((u * 0.7 - y * 0.6).sin() * 0.5 + 0.5).powi(4) * 0.28;
            if y < low || y > top { CLEAR } else { IRON.at(if top - y < 0.4 || y - low < 0.4 { 0.78 } else if (2.95..3.3).contains(&y) { 0.7 } else { 0.36 + shine }) }
        });
        panel(b, [[k * 5.8, -5.75], [0.0, -8.6]], 25.7, 0.0, [0.0, 5.5], 0.6, GRAIN, |[u, y], _| {
            // Lo que hay desde el borde de la mejilla: el dibujo va pegado al pico.
            let u = u + 1.85;
            let t = u / 8.3;
            let (low, top) = (1.1 - t * 1.1, 4.75 + t * 0.3);
            if y < low || y > top {
                return CLEAR;
            }
            // La rendija, con dos brasas donde irían los ojos.
            if (2.3..2.95).contains(&y) && (2.5..7.6).contains(&u) {
                return if (u - 5.1).abs() < 0.8 { lit(0xFF4A22) } else if (u - 5.1).abs() < 1.15 { lit(0x9E1A10) } else { rgb(0x050506) };
            }
            let hole = (0.95..1.95).contains(&y) && (3.0..7.4).contains(&u) && (u * 1.25).rem_euclid(1.0) < 0.42 && (y * 2.0).floor() as i32 % 2 == 0;
            if hole {
                return rgb(0x050506);
            }
            let shine = ((u * 0.7 - y * 0.6).sin() * 0.5 + 0.5).powi(4) * 0.28;
            IRON.at(if top - y < 0.4 || y - low < 0.4 { 0.78 } else if (2.95..3.3).contains(&y) { 0.7 } else { 0.4 + shine })
        });
        // El eje.
        b.block([k * 6.05, 30.0, -1.9], [0.7, 2.2, 2.2], &trim).block([k * 6.4, 30.0, -1.9], [0.4, 1.0, 1.0], &plate_metal(OLDGOLD, 0.6, 3));
    }
    beam(b, [0.0, 25.7, -8.7], [0.0, 30.9, -8.7], BACK, [0.75, 0.75], 0.0, &trim);
    burst(&mut m, "lexChispa", "lexCabeza", [0.0, 25.6, -8.2], 9, 5.0, 0.45, [lit(0xFFC46A), lit(0xFF7A2A)], clamp((&c - 0.735) * 5.0, 0.0, 1.0) * C.now());
    // El penacho: crin roja que cae por detrás.
    let hair = |i: usize| {
        brush(move |s| {
            let strand = chance(s.x + i as i32 * 5, s.face as i32, 23);
            // Puntas desiguales en el último trozo.
            if i == 5 && (s.face == Face::Up || s.face.side() && (s.y as f32) < s.h as f32 * (strand * 0.75)) {
                return CLEAR;
            }
            SILK.at(0.34 + strand * 0.36 + if s.face == Face::South { 0.1 } else { 0.0 } + (i as f32) * 0.02)
        })
    };
    let mut parent = "lexCabeza".to_string();
    for i in 0..6 {
        let p = [0.0, 34.9 + i as f32 * 2.1, 2.2];
        let me = format!("lexCrin{i}");
        let [x, z] = C.link(i);
        let b = m.bone(&me, &parent, p).turn([[-46.0, -34.0, -32.0, -30.0, -22.0, -12.0][i], 0.0, 0.0]);
        b.rotates(x * 0.8, "", z);
        let (w, d) = ([1.5, 1.9, 2.1, 2.0, 1.8, 1.4][i], [2.0, 2.6, 2.8, 2.6, 2.2, 1.6][i]);
        b.cube([-w / 2.0, p[1] - 0.35, p[2] - d / 2.0], [w, 2.55, d], &hair(i));
        parent = me;
    }
    socket(&mut m);
    m
}
/// Donde nace el penacho.
fn socket(m: &mut Model) {
    let gold = plate_metal(OLDGOLD, 0.55, 4);
    of(m, "lexCabeza").block([0.0, 35.3, 2.4], [1.9, 1.2, 1.9], &gold).spun([0.0, 35.3, 2.4], [-46.0, 0.0, 0.0]);
}

/// Casco espacial: casco blanco, marco negro y visera de oro, que baja, refleja
/// las estrellas y vuelve a subir.
pub fn astronaut() -> Model {
    let mut m = base("head-astronaut", 5.4);
    let c = C.turn();
    m.before.push(C.set(0, keys(&c, &[(0.03, 0.0), (0.17, 1.03), (0.21, 1.0), (0.82, 1.0), (0.95, 0.0)]) * C.now()));
    m.before.extend(C.hang(QUILL, [M::N(0.0), M::N(0.0)]));
    loosely(&mut m, 0.08, [M::N(0.0), M::N(0.0), M::N(0.0)], M::N(0.0));
    let hull = brush(|s| {
        let [u, v] = skin(s);
        // Placas con sus juntas y algún roce.
        let seam = s.w > 8 && s.h > 8 && ((u * 0.27 + 0.5).rem_euclid(1.0) < 0.07 || (v * 0.3).rem_euclid(1.0) < 0.075);
        let edge = if s.h > 2 && s.y == 0 { 0.12 } else if s.h > 2 && s.y == s.h - 1 { -0.2 } else { 0.0 };
        let worn = if chance((u * 1.3) as i32, (v * 3.0) as i32, 19) > 0.93 { -0.16 } else { 0.0 };
        HULL.at(0.72 + daylight(s.face) + edge + worn - if seam { 0.3 } else { 0.0 })
    });
    let black = plate_metal(INK, 0.42, 3);
    let b = of(&mut m, "lexCabeza");
    for k in [1.0, -1.0] {
        let x = |from: f32, wide: f32| if k > 0.0 { from } else { -from - wide };
        b.cube([x(5.1, 1.0), 24.6, -4.6], [1.0, 8.6, 10.4], &hull).cube([x(6.1, 0.6), 25.7, -3.4], [0.6, 6.4, 8.0], &hull);
        // El eje de la visera y su piloto.
        b.block([k * 6.95, 29.4, 0.4], [0.6, 2.6, 2.6], &black).block([k * 7.3, 29.4, 0.4], [0.3, 1.2, 1.2], &brush(|s| if s.time < 0.5 { lit(0x35B6FF) } else { lit(0x1569B0) }));
        // Focos.
        b.block([k * 5.1, 34.0, -4.0], [1.3, 1.2, 2.0], &black).block([k * 5.1, 34.0, -5.05], [0.9, 0.8, 0.2], &lamp(0xBFE6FF, 0xFFFFFF));
    }
    b.cube([-5.1, 24.6, 5.1], [10.2, 8.6, 1.0], &hull).cube([-4.0, 25.6, 6.1], [8.0, 6.6, 0.8], &hull);
    b.cube([-5.6, 33.1, -4.9], [11.2, 1.0, 10.8], &hull).cube([-4.3, 34.1, -3.6], [8.6, 0.8, 8.4], &hull);
    // El marco de delante: un aro blanco de esquinas cortadas, con su goma negra.
    cutout(b, [0.0, 28.9, -6.1], [0.0; 3], [[-6.1, -5.0], [6.1, 5.0]], 0.0, 1.4, GRAIN, |[x, y], _| {
        let (a, up) = (x.abs(), y.abs());
        let outer = (6.0 - a).min(4.95 - up).min((6.0 + 4.95 - 2.1 - a - up) * 0.75);
        let y = (y + 0.1).abs();
        let hole = (a - 4.4).max(y - 3.55).max((a + y - 4.4 - 3.55 + 1.5) * 0.75);
        if outer < 0.0 || hole < 0.0 { CLEAR } else if hole < 0.5 { INK.at(0.5) } else if outer < 0.3 { HULL.at(0.98) } else if hole < 0.75 { HULL.at(0.42) } else { HULL.at(0.76) }
    });
    b.cube([-4.2, 24.15, -6.95], [8.4, 0.95, 0.4], &black);
    b.cube([-5.8, 23.6, -5.8], [11.6, 0.9, 11.9], &black);
    // Mandos de colores en el cuello, que parpadean por turnos.
    for (i, (x, color)) in [(-3.6, 0xFF3B30u32), (-2.2, 0xFFB020), (2.0, 0x35E05A), (3.4, 0x35B6FF)].into_iter().enumerate() {
        let on = i as f32 / 4.0;
        b.block([x, 24.62, -7.0], [0.8, 0.5, 0.3], &brush(move |s| if (s.time - on).rem_euclid(1.0) < 0.6 { lit(color) } else { mix(rgb(color), rgb(0x101014), 0.65) }));
    }
    // Rejilla de aire atrás.
    b.cube([-2.4, 26.6, 6.75], [4.8, 3.0, 0.3], &brush(|s| if s.y % 3 == 1 { rgb(0x101014) } else { STEEL.at(0.5) }));
    // La visera.
    let b = m.bone("lexVisor", "lexCabeza", [0.0, 29.4, 0.4]);
    b.rotates((1.0 - own(0)) * -80.0 - kick(0) * 4.0 - thump(0) * 3.0, "", "");
    let glass = |u: f32, y: f32| -> Rgba {
        if !(0.0..=6.3).contains(&y) {
            return CLEAR;
        }
        // El horizonte de un planeta, dos franjas de luz y estrellas.
        let glare = (u + y * 0.7).rem_euclid(9.0);
        let sky = 0.34 + y * 0.075;
        let star = chance((u * 4.0).floor() as i32, (y * 4.0).floor() as i32, 91) > 0.975 && y > 2.6;
        let ground = y < 1.5 + (u * 0.5).sin() * 0.3;
        if y > 5.85 || y < 0.4 {
            INK.at(0.7)
        } else if (2.2..3.0).contains(&glare) || (3.5..3.8).contains(&glare) || star {
            GLASS.at(0.97)
        } else if ground {
            GLASS.at(0.2)
        } else {
            GLASS.at(sky)
        }
    };
    panel(b, [[-4.6, -7.1], [4.6, -7.1]], 25.1, 0.0, [0.0, 6.3], 0.4, GRAIN, move |[u, y], _| glass(u, y));
    for k in [1.0, -1.0] {
        panel(b, [[k * 4.6, -7.1], [k * 6.75, -2.2]], 25.1, 0.0, [0.0, 6.3], 0.4, GRAIN, move |[u, y], _| if u > 4.4 && !(1.4..4.9).contains(&y) { CLEAR } else { glass(10.0 + u * k, y) });
        beam(b, [k * 6.75, 29.2, -2.2], [k * 6.95, 29.4, 0.4], UP, [1.6, 0.4], 0.0, &black);
    }
    // El reflejo que cruza el cristal.
    let x = keys(&c, &[(0.24, 0.0), (0.42, 1.0)]) + keys(&c, &[(0.52, 0.0), (0.7, 1.0)]);
    let b = m.bone("lexReflejo", "lexVisor", [0.0, 28.2, -7.4]);
    b.moves((rest(x, 1.0) - 0.5) * 8.4, "", "");
    b.motion.scale = [grown(sin(rest(keys(&c, &[(0.24, 0.0), (0.42, 1.0)]) + keys(&c, &[(0.52, 0.0), (0.7, 1.0)]), 1.0) * 180.0) * own(0)).to_string(), String::new(), String::new()];
    b.cube([-0.6, 25.7, -7.42], [1.2, 5.1, 0.1], &plain(lit(0xFFFBE6)));
    // La antena, que se mece.
    let b = m.bone("lexAntena", "lexCabeza", [5.4, 34.0, 3.4]).turn([-8.0, 0.0, -9.0]);
    let [x, z] = C.link(0);
    b.rotates(-x, "", z * -1.2);
    b.block([5.4, 34.3, 3.4], [1.2, 0.8, 1.2], &black).cube([5.2, 34.6, 3.2], [0.4, 4.2, 0.4], &plate_metal(STEEL, 0.6, 2));
    b.block([5.4, 39.1, 3.4], [0.9, 0.9, 0.9], &brush(|s| if s.time < 0.35 { lit(0xFF4A3A) } else { rgb(0x7A1410) }));
    m
}
