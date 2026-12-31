//! De anime y de héroes: el aura dorada, la magia del caos, el anillo que dibuja
//! cosas en el aire, el brazo de obsidiana y las dos esferas.

use super::*;

const AURA: Ramp = Ramp([0x7A4A04, 0xC88208, 0xFFB81C, 0xFFDC50, 0xFFF29A, 0xFFFFF0]);
const SPARK: Ramp = Ramp([0x0A2A8A, 0x1450D8, 0x2B8BFF, 0x6CC4FF, 0xB8EBFF, 0xFFFFFF]);
const CHAOS: Ramp = Ramp([0x3A020C, 0x7E0620, 0xD0123A, 0xFF3558, 0xFF8E9E, 0xFFF2F2]);
const WILL: Ramp = Ramp([0x03381A, 0x076A30, 0x0CA84A, 0x26E872, 0x98FFBC, 0xF4FFF8]);
const OBSIDIAN: Ramp = Ramp([0x040308, 0x0B0A14, 0x151327, 0x242042, 0x3F3872, 0x9A90D8]);
const DREAD: Ramp = Ramp([0x2C0206, 0x6A040E, 0xB40A1C, 0xFF1E34, 0xFF6A70, 0xFFE6E4]);
const AZURE: Ramp = Ramp([0x03175E, 0x0834B4, 0x0F62FF, 0x3EA0FF, 0x9EDBFF, 0xFFFFFF]);
const VOID_LIGHT: Ramp = Ramp([0x2A0660, 0x5A12B4, 0x9A2EFF, 0xC878FF, 0xE8C0FF, 0xFFFFFF]);

/// Una lengua de aura: un pico que se tuerce, con el borde dorado y vetas claras que
/// suben deprisa y dejan huecos.
fn spire(b: &mut Bone, at: V3, wide: f32, tall: f32, r: Ramp, seed: u32) {
    let draw = move |side: f32, up: f32, time: f32| {
        let lean = (up * 3.4 - time * TAU + seed as f32).sin() * up * 0.2;
        let edge = (0.4 + up * 2.8).min(1.0) * (1.0 - up).max(0.0).powf(0.85);
        let x = side - lean;
        if x.abs() > edge { return CLEAR; }
        let rim = 1.0 - x.abs() / edge.max(0.02);
        let strand = ((x + 1.0) * 5.0).floor() as i32;
        let gap = (up * 1.7 - time * 2.0 + chance(strand, 2, seed)).rem_euclid(1.0);
        if rim > 0.36 && gap < 0.46 { CLEAR } else { r.glow(if rim < 0.36 { 0.46 + (1.0 - up) * 0.18 } else { 1.0 - up * 0.3 }) }
    };
    let front = brush(move |s| draw((s.at[0] - at[0]) / (wide / 2.0), (s.at[1] - at[1]) / tall, s.time));
    let flank = brush(move |s| draw((s.at[2] - at[2]) / (wide / 2.0), (s.at[1] - at[1]) / tall, s.time));
    b.cube([at[0] - wide / 2.0, at[1], at[2] - 0.02], [wide, tall, 0.04], &front).only(&[Face::North, Face::South]);
    b.cube([at[0] - 0.02, at[1], at[2] - wide / 2.0], [0.04, tall, wide], &flank).only(&[Face::East, Face::West]);
}
/// Aura de guerrero: picos dorados que te suben por los brazos, calambres y piedras
/// que se levantan del suelo. A ratos la sueltas toda de golpe.
pub fn aura() -> Model {
    let mut m = base("hand-aura", 5.4);
    let c = C.turn();
    m.before.push(C.set(0, keys(&c, &[(0.04, 0.0), (0.18, -0.35), (0.25, 0.62), (0.76, 0.5), (0.95, 0.0)]) * C.now()));
    m.before.push(C.set(1, clamp((&c - 0.2) * 2.6, 0.0, 1.0) * C.now()));
    for (k, side) in SIDES {
        let seed = if k > 0.0 { 5 } else { 13 };
        let flat = calm(&mut m, k, side);
        // Un corro de picos abiertos hacia fuera, unos más bajos que otros.
        for i in 0..9 {
            let f = i as f32;
            let (s, q) = ((f / 9.0 + chance(i, 1, seed) * 0.05) * TAU).sin_cos();
            // Del lado del cuerpo no hay sitio.
            if q < -0.8 { continue; }
            let at = spot(k, q * 2.5, 11.0 + (i * 5 % 9) as f32 * 0.62, s * 2.6);
            let tall = 6.4 + chance(i, 2, seed) * 4.4;
            let b = m.bone(&format!("lexPico{side}{i}"), &flat, at);
            b.rotates(s * -13.0 + min(pace(), 1.2) * -34.0 + sin(life() * (190.0 + f * 13.0) + f * 80.0) * 4.0, "", (q * 13.0 + sin(life() * (170.0 + f * 17.0) + f * 110.0) * 4.0) * k);
            // Tiembla deprisa a lo alto.
            let beat = 0.9 + sin(life() * (820.0 + f * 61.0) + f * 70.0) * 0.1;
            let wide = 0.92 + own(0) * 0.4 + hit() * 0.2;
            b.motion.scale = [(&wide * 1.0).into(), max(beat + own(0) * 0.8 + hit() * 0.4 - sea() * 0.35, 0.05).into(), wide.into()];
            spire(b, at, 2.7 + chance(i, 3, seed) * 0.9, tall, AURA, seed + i as u32 * 3);
        }
        let p = spot(k, 0.3, 14.0, 0.0);
        let b = m.bone(&format!("lexRayos{side}"), &flat, p);
        b.scales(0.86 + own(0) * 0.5 + hit() * 0.3).rotates("", floor(life() * 3.1) * 53.0, "");
        arcs(b, p, 10.0, 0, seed, 3, SPARK);
        arcs(b, p, 10.0, 2, seed + 3, 3, SPARK);
        // Las piedras que se levantan.
        for i in 0..4 {
            let f = i as f32;
            let from = spot(k, 1.0, 5.0, 0.0);
            let x = rest(life() * (0.2 + f * 0.03) + f * 0.27 + k * 0.1, 1.0);
            let b = m.bone(&format!("lexPiedra{side}{i}"), &flat, from);
            b.moves(cos(f * 95.0 + 20.0) * (4.0 * k), &x * 13.0, sin(f * 95.0 + 20.0) * 4.6).rotates(&x * 330.0, &x * (240.0 + f * 60.0), "");
            b.scales(grown(sin(&x * 180.0) * (0.8 + own(0) * 0.5)));
            b.block(from, [0.9, 0.7, 0.8], &solid(STEEL, 0.5, 3 + i as u32));
        }
        wave_ring(&mut m, &format!("lexOnda{side}"), &flat, spot(k, 0.0, 12.4, 0.0), [[8.0, 0.0, 0.0], [0.0, 0.0, 8.0]], 0.55, AURA, own(1));
        sparks(&mut m, &format!("lexMota{side}"), &flat, spot(k, 0.6, 12.0, 0.0), 4, 13.0, 0.42, [AURA.glow(0.98), AURA.glow(0.6)], M::N(1.0));
    }
    m
}

/// Magia del caos: volutas rojas que salen de los dedos y se retuercen en el aire. A
/// ratos se enroscan, forman una bola entre las dos capas y la sueltan.
pub fn chaos() -> Model {
    let mut m = base("hand-chaos", 5.8);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.06, 0.3, 0.7, 0.82) * C.now()));
    m.before.push(C.set(1, clamp((&c - 0.72) * 3.8, 0.0, 1.0) * C.now()));
    for (k, side) in SIDES {
        let flat = calm(&mut m, k, side);
        let palm = spot(k, 0.2, 11.6, 0.0);
        // Las volutas: cintas de luz que se afinan y se rizan.
        for (j, (d, long, wide)) in [([0.7, -0.9, 0.7], 6.4, 1.3), ([0.9, -0.5, -0.8], 6.0, 1.2), ([-0.1, -1.0, -0.9], 5.4, 1.1), ([1.0, 0.3, 0.2], 6.8, 1.25), ([0.2, -0.7, 1.0], 5.6, 1.1)].into_iter().enumerate() {
            let (g, d) = (j as f32, unit([d[0] * k, d[1], d[2]]));
            let (mut parent, mut p) = (flat.clone(), plus(palm, times(d, 0.9)));
            for i in 0..5 {
                let f = i as f32;
                let me = format!("lexVoluta{side}{j}{i}");
                let q = plus(p, times(d, long / 5.0));
                let b = m.bone(&me, &parent, p);
                let wild = 13.0 + f * 5.0;
                // Con la bola, todas se enroscan hacia dentro.
                b.rotates(sin(life() * (104.0 + g * 11.0) - f * 52.0 + g * 77.0) * wild + own(0) * 26.0, sin(life() * (67.0 + g * 5.0) - f * 40.0 + g * 50.0 + k * 30.0) * wild, sin(life() * (91.0 + g * 8.0) - f * 47.0 + g * 120.0) * wild + own(0) * (24.0 * k));
                if i == 0 {
                    b.scales(max(0.94 + sin(life() * 71.0 + g * 80.0) * 0.12 + hit() * 0.5 - own(0) * 0.12 + min(pace(), 1.2) * 0.1, 0.05));
                }
                let w = wide * (1.0 - f / 5.0 * 0.84);
                limb(b, &[p, q], if j % 2 == 0 { BACK } else { UP }, move |_| [w, 0.14], move |a| {
                    let far = a.v.abs();
                    if far > 0.98 - (f + a.t) * 0.04 { CLEAR } else { CHAOS.glow(1.02 - far * 0.5 - (f + a.t) * 0.09) }
                });
                (parent, p) = (me, q);
            }
        }
        // Tres cintas finas que ondulan alrededor del brazo.
        let b = m.bone(&format!("lexNiebla{side}"), &format!("lexAire{side}"), spot(k, 0.0, 14.0, 0.0));
        b.rotates("", life() * (92.0 * k), "").scales(1.0 + own(0) * 0.14);
        for (n, from) in [0.0f32, 0.36, 0.7].into_iter().enumerate() {
            let g = n as f32;
            let mut line = helix(k, move |t| 3.0 + (t * 8.0 + g * 2.0).sin() * 0.34, [11.8 + g * 0.6, 17.4 + g * 1.4], from, 0.84, 13);
            for (i, p) in line.iter_mut().enumerate() {
                p[1] += (i as f32 * 0.86 + g * 2.0).sin() * 0.42;
            }
            wound(b, k, &line, |t| [(t * (1.0 - t) * 4.0).sqrt() * 1.05 + 0.1, 0.08], |a| {
                let wave = (a.d * 1.5 - a.spot.time * TAU).sin();
                CHAOS.glow(1.0 - a.v.abs() * 0.5 + wave * 0.16 - (a.t - 0.5).abs() * 0.3)
            });
        }
        // La bola.
        let at = spot(k, 1.0, 9.4, 0.0);
        let ball_ = format!("lexBola{side}");
        let b = m.bone(&ball_, &flat, at);
        b.scales(grown(own(0) * (1.0 + sin(life() * 390.0) * 0.06) * (1.0 - own(1)))).rotates(life() * 130.0, life() * 170.0, "");
        plasma(b, at, 2.2, CHAOS, 9);
        sparks(&mut m, &format!("lexMota{side}"), &flat, palm, 4, 8.0, 0.42, [CHAOS.glow(0.95), CHAOS.glow(0.55)], M::N(1.0) + own(0));
        burst(&mut m, &format!("lexEstalla{side}"), &flat, at, 12, 10.0, 0.66, [CHAOS.glow(0.95), CHAOS.glow(0.5)], own(1));
        wave_ring(&mut m, &format!("lexOnda{side}"), &flat, at, [[8.0, 0.0, 0.0], [0.0, 0.0, 8.0]], 0.5, CHAOS, own(1));
    }
    m
}

/// Luz sólida: los bordes encendidos y una rejilla por dentro.
fn solid_light(seed: u32) -> Paint {
    brush(move |s| {
        let [u, v] = skin(s);
        let scan = ((v * 0.35 + s.time).rem_euclid(1.0) - 0.5).abs() < 0.05;
        let grid = (u * 1.0).rem_euclid(1.0) < 0.17 || (v * 1.0).rem_euclid(1.0) < 0.17;
        if s.edge() { WILL.glow(0.97) } else if scan { WILL.glow(0.86) } else if grid { WILL.glow(0.5) } else if chance(s.x / 2, s.y / 2, seed) > 0.9 { WILL.glow(0.34) } else { CLEAR }
    })
}
/// Anillo de voluntad: uno solo, en la derecha, con su emblema flotando encima. Por
/// turnos dibuja en el aire un martillo enorme, que golpea, o un escudo.
pub fn ring() -> Model {
    let mut m = base("hand-ring", 6.2);
    let c = C.turn();
    m.before.extend(C.by_turns());
    let (a, b) = ((1.0 - C.other()) * C.now(), C.other() * C.now());
    // 0 y 1: hasta dónde está hecho cada uno; 2: el mazazo; 3: el golpe en el suelo.
    m.before.push(C.set(0, keys(&c, &[(0.05, 0.0), (0.34, 1.0), (0.84, 1.0), (0.96, 0.0)]) * &a));
    m.before.push(C.set(1, keys(&c, &[(0.05, 0.0), (0.4, 1.0), (0.84, 1.0), (0.96, 0.0)]) * &b));
    m.before.push(C.set(2, keys(&c, &[(0.4, 0.0), (0.52, -34.0), (0.585, 62.0), (0.68, 54.0), (0.8, 0.0)]) * &a));
    m.before.push(C.set(3, clamp((&c - 0.575) * 4.0, 0.0, 1.0) * &a));
    let (k, side) = SIDES[1];
    let hand = format!("lexMano{side}");
    let flat = calm(&mut m, k, side);
    // El anillo, en el dedo de fuera: aro y sello.
    let at = spot(k, 1.95, 12.5, -0.7);
    hoop(of(&mut m, &hand), at, [0.78, 0.0, 0.0], [0.0, 0.0, 0.78], 8, [0.0, 1.0], [0.52, 0.3], |a| WILL.at(0.62 + (a.d * 2.0).sin() * 0.2));
    let gem_ = plus(at, [k * 0.95, 0.0, 0.0]);
    let b = m.bone("lexSello", &hand, gem_);
    b.scales(1.0 + sin(life() * 130.0) * 0.1 + own(0) * 0.4 + own(1) * 0.4 + hit() * 0.5);
    b.block(gem_, [0.4, 1.2, 1.2], &lamp(0x26E872, 0xF4FFF8)).block(gem_, [0.46, 0.44, 1.75], &lamp(0x26E872, 0xF4FFF8));
    glint(&mut m, "lexDestello", &hand, plus(gem_, [k * 0.4, 0.0, 0.0]), 5.0, 0x98FFBC, 0.45 + sin(life() * 130.0) * 0.12 + own(0) * 0.4 + own(1) * 0.4);
    // Un velo verde pegado al brazo.
    licking(of(&mut m, &format!("lexAire{side}")), k, 11.7, 6.0, 4.8, WILL, 12);
    // El emblema: un rombo entre dos barras, que gira despacio.
    let p = spot(k, 3.4, 16.6, 0.0);
    let b = m.bone("lexEmblema", &flat, p);
    b.rotates("", life() * 58.0, "").moves("", sin(life() * 80.0) * 0.4, "").scales(grown((1.0 - own(0)) * (1.0 - own(1))));
    sheet(b, p, [0.0; 3], [2.3; 2], 0.16, |[x, y], _| {
        let far = x.abs() * 0.9 + y.abs() * 0.8;
        let bar = (1.55..2.0).contains(&y.abs()) && x.abs() < 1.75 - (y.abs() - 1.55) * 0.9;
        let ring = (x.hypot(y) - 2.12).abs() < 0.1 && x.abs() > 0.9;
        if far < 0.55 || bar { WILL.glow(0.98) } else if (0.86..1.2).contains(&far) || ring { WILL.glow(0.72) } else { CLEAR }
    });
    // El rayo del anillo a lo que dibuja.
    let from = plus(gem_, [k * 0.2, 0.0, 0.0]);
    let to = spot(k, 4.6, 14.6, -1.0);
    let b = m.bone("lexRayo", &hand, from);
    b.scales(shown(below(0.02, own(0) + own(1))));
    beam(b, from, to, BACK, [0.3, 0.3], 0.0, &plain(WILL.glow(0.98)));
    // El martillo: el mango y la cabeza, que se hacen tramo a tramo.
    let grip = spot(k, 4.8, 13.4, -0.8);
    m.bone("lexMartillo", &flat, grip).rotates(own(2), "", -14.0 * k).moves("", sin(life() * 86.0) * 0.25, "");
    let paint = solid_light(5);
    for j in 0..8 {
        let g = j as f32;
        let b = m.bone(&format!("lexMazo{j}"), "lexMartillo", plus(grip, [0.0, g * 1.5, 0.0]));
        b.scales(grown(clamp(own(0) * 9.0 - g, 0.0, 1.0)));
        match j {
            0 => { b.block(plus(grip, [0.0, -1.9, 0.0]), [1.5, 1.0, 1.5], &paint).block(plus(grip, [0.0, 0.1, 0.0]), [0.95, 3.0, 0.95], &paint); }
            1..=3 => { b.block(plus(grip, [0.0, 1.0 + g * 1.7, 0.0]), [0.95, 1.7, 0.95], &paint); }
            4 => { b.block(plus(grip, [0.0, 8.4, 0.0]), [2.4, 1.0, 2.4], &paint); }
            5 => { b.block(plus(grip, [0.0, 10.7, 0.0]), [3.8, 3.6, 4.4], &paint); }
            6 => { for z in [-3.1, 3.1] { b.block(plus(grip, [0.0, 10.7, z]), [4.5, 4.3, 1.8], &paint); } }
            _ => { for z in [-4.4, 4.4] { b.block(plus(grip, [0.0, 10.7, z]), [3.6, 3.4, 0.8], &paint); } }
        }
    }
    // El escudo: siete piezas que encajan delante de la mano.
    let center = spot(k, 1.4, 14.0, -4.4);
    m.bone("lexEscudo", &flat, center).rotates(sin(life() * 61.0) * 3.0, (16.0 + sin(life() * 47.0) * 4.0) * -k, "").moves("", sin(life() * 77.0) * 0.3, own(1) * -0.6);
    for i in 0..7 {
        let f = i as f32;
        let (s, q) = ((f - 1.0) / 6.0 * TAU).sin_cos();
        let p = if i == 0 { center } else { plus(center, [q * 4.0, s * 4.0, 0.25]) };
        let b = m.bone(&format!("lexPieza{i}"), "lexEscudo", p);
        let done = clamp(own(1) * 7.6 - f, 0.0, 1.0);
        let fly = 1.0 - &done;
        b.moves(&fly * (q * 5.0), &fly * (s * 5.0), &fly * -3.0).rotates("", "", &fly * 120.0).scales(grown(done));
        // Hexágonos.
        cutout(b, p, [0.0; 3], [[-2.3, -2.1], [2.3, 2.1]], 0.0, 0.4, GRAIN, move |[x, y], time| {
            let (a, u) = (x.abs(), y.abs());
            let far = u.max(a * 0.866 + u * 0.5);
            let scan = ((y * 0.24 + x * 0.1 + time).rem_euclid(1.0) - 0.5).abs() < 0.05;
            if far > 2.0 { CLEAR } else if far > 1.7 { WILL.glow(0.97) } else if far < 0.5 && i == 0 { WILL.glow(1.0) } else if scan { WILL.glow(0.8) } else if (1.0..1.18).contains(&far) { WILL.glow(0.55) } else { WILL.glow(0.24) }
        });
    }
    let ground = spot(k, 5.0, 2.6, -8.0);
    wave_ring(&mut m, "lexOnda", &flat, ground, [[7.5, 0.0, 0.0], [0.0, 0.0, 7.5]], 0.5, WILL, own(3));
    burst(&mut m, "lexChispa", &flat, ground, 10, 7.0, 0.6, [WILL.glow(0.97), WILL.glow(0.6)], own(3));
    sparks(&mut m, "lexMota", &flat, spot(k, 1.4, 12.4, 0.0), 3, 8.0, 0.38, [WILL.glow(0.97), WILL.glow(0.6)], M::N(0.9));
    m
}

/// Brazo de obsidiana: la piel del derecho se vuelve negra y dura, con relámpagos
/// rojos. A ratos la dureza sube del puño al hombro y todo cruje.
pub fn obsidian() -> Model {
    let mut m = base("hand-obsidian", 5.2);
    let c = C.turn();
    // Hasta dónde llega: por lo normal, al codo.
    m.before.push(C.set(0, 0.58 + sin(life() * 40.0) * 0.03 + keys(&c, &[(0.05, 0.0), (0.16, -0.5), (0.36, 0.44), (0.82, 0.44), (0.96, 0.0)]) * C.now()));
    m.before.push(C.set(1, clamp((&c - 0.34) * 2.8, 0.0, 1.0) * C.now()));
    m.before.push(C.set(2, arc(&c, 0.3, 0.38, 0.76, 0.88) * C.now()));
    let (k, side) = SIDES[1];
    let hand = format!("lexMano{side}");
    let hard = brush(move |s| {
        if s.face == Face::Up { return CLEAR; }
        let (u, y) = (if s.face.side() { round(s, k, 4.6) } else { s.at[0] + s.at[2] + 2.0 }, s.at[1]);
        // Esquirlas: cada cara con su tono, el canto claro y algún reflejo largo.
        let [who, edge] = shards(u * 0.6 + y * 0.2, y * 0.44 - u * 0.17, 5);
        let gloss = if who > 0.72 && ((u * 1.3 + y * 0.9) * 0.9).rem_euclid(1.0) < 0.34 { 0.5 } else { 0.0 };
        // Los dedos, marcados en el puño.
        let finger = s.face.side() && y < 13.7 && (u / 4.6 * 4.0).rem_euclid(1.0) < 0.14;
        OBSIDIAN.at(if finger { 0.02 } else if edge < 0.045 { 0.9 } else if edge < 0.1 { 0.62 } else { 0.1 + who * 0.36 + gloss + daylight(s.face) })
    });
    // En doce rodajas: aparecen y se van una a una, con el borde encendido.
    for i in 0..12 {
        let f = i as f32;
        let y = 12.4 + f;
        let at = spot(k, 0.0, y, 0.0);
        let b = m.bone(&format!("lexDuro{i}"), &hand, at);
        b.scales(shown(below(f / 12.0, own(0))));
        b.block(at, [4.6, 1.0, 4.6], &hard);
        let b = m.bone(&format!("lexBorde{i}"), &hand, at);
        b.scales(shown(both(below(f / 12.0, own(0)), below(own(0), (f + 1.0) / 12.0))));
        // Trepa en puntas, cada vez distintas, con el filo rojo.
        b.block(plus(at, [0.0, 1.5, 0.0]), [4.72, 3.8, 4.72], &brush(move |s| {
            let u = round(s, k, 4.72);
            let tooth = ((u * 0.76 + i as f32 * 0.37).rem_euclid(1.0) - 0.5).abs() * 2.0;
            let top = y + 0.4 + (1.0 - tooth) * (0.8 + chance((u * 0.76 + i as f32 * 0.37).floor() as i32, i, 3) * 2.2);
            if !s.face.side() || s.at[1] > top { CLEAR } else if s.at[1] > top - 0.42 { DREAD.glow(0.74) } else if s.at[1] < y - 0.2 { CLEAR } else { OBSIDIAN.at(0.2 + chance(s.x, s.y, 4) * 0.2) }
        })).only(&WALLS);
    }
    let air = format!("lexAire{side}");
    crawl(of(&mut m, &air), k, 11.6, 9.6, 4.92, DREAD, 8, 6);
    let flat = calm(&mut m, k, side);
    let at = spot(k, 0.4, 13.4, 0.0);
    let b = m.bone("lexRayos", &flat, at);
    b.scales(0.9 + own(2) * 0.55 + hit() * 0.5).rotates("", floor(life() * 3.7) * 47.0, "");
    // Rayos negros con el borde rojo.
    let black = Ramp([0x2C0206, 0x6A040E, 0xC20A20, 0xFF2A3E, 0x1A0206, 0x0A0004]);
    arcs(b, at, 10.6, 0, 4, 4, black);
    arcs(b, at, 10.6, 2, 15, 4, black);
    wave_ring(&mut m, "lexOnda", &flat, spot(k, 0.0, 13.0, 0.0), [[8.4, 0.0, 0.0], [0.0, 0.0, 8.4]], 0.55, DREAD, own(1));
    burst(&mut m, "lexChispa", &flat, spot(k, 0.0, 14.0, 0.0), 12, 9.5, 0.56, [DREAD.glow(0.8), OBSIDIAN.at(0.4)], own(1));
    glint(&mut m, "lexDestello", &hand, spot(k, 2.6, 15.0, -1.2), 5.0, 0xD8D0FF, clamp(sin(life() * 77.0) * 12.0 - 11.0, 0.0, 1.0) + arc(&c, 0.34, 0.38, 0.42, 0.52) * C.now());
    m
}

/// Azul y rojo: la izquierda lleva una esfera azul que lo atrae todo; la derecha, una
/// roja que lo repele. A ratos las dos se vuelven moradas, crecen y borran lo que
/// tienen alrededor.
pub fn duality() -> Model {
    let mut m = base("hand-duality", 6.0);
    let c = C.turn();
    m.before.push(C.set(0, keys(&c, &[(0.05, 0.0), (0.3, 0.2), (0.42, 0.42), (0.76, 0.5), (0.8, -0.7), (0.85, -0.7), (0.97, 0.0)]) * C.now()));
    m.before.push(C.set(1, arc(&c, 0.32, 0.42, 0.77, 0.8) * C.now()));
    m.before.push(C.set(2, clamp((&c - 0.78) * 4.8, 0.0, 1.0) * C.now()));
    for (k, side) in SIDES {
        let blue = k > 0.0;
        let r = if blue { AZURE } else { DREAD };
        let flat = calm(&mut m, k, side);
        let at = spot(k, 0.6, 9.0, 0.0);
        let all = format!("lexOrbe{side}");
        m.bone(&all, &flat, at).moves(own(1) * (1.4 * k), sin(life() * 78.0 + k * 50.0) * 0.35, "").scales(1.0 + own(0) + sin(life() * 310.0) * 0.03 + hit() * 0.3);
        // El núcleo, blanco, y una cáscara de color con manchas que giran.
        let b = m.bone(&format!("lexNucleo{side}"), &all, at);
        b.rotates(life() * 60.0, life() * (if blue { 190.0 } else { -190.0 }), "");
        ball(b, at, 1.5, move |[x, y, z], time| {
            let n = boil(time, |t| cloud(x * 2.0 + t * 2.0 + 4.0, y * 2.0 + z * 1.6, 5));
            r.glow(if n > 0.56 { 1.0 } else if n > 0.38 { 0.76 } else { 0.54 })
        });
        let b = m.bone(&format!("lexCorona{side}"), &all, at);
        b.rotates("", "", life() * (if blue { -170.0 } else { 170.0 }));
        // Lo atraído se riza hacia dentro; lo repelido sale en puntas.
        for turn in [[0.0, 0.0, 0.0], [0.0, 90.0, 0.0]] {
            sheet(b, at, turn, [4.0; 2], 0.1, move |[x, y], time| {
                let (d, a) = (x.hypot(y), y.atan2(x) / TAU);
                if blue {
                    let arm = (a * 4.0 + d * 0.62 + time).rem_euclid(1.0);
                    if !(1.4..3.9).contains(&d) || arm > 0.3 * (4.1 - d) / 2.4 { CLEAR } else { r.glow(0.98 - (d - 1.4) * 0.24) }
                } else {
                    let n = (a * 12.0).rem_euclid(1.0) - 0.5;
                    let own = chance((a * 12.0).floor() as i32, 3, 4);
                    let far = 2.2 + own * 1.4 + (time * TAU + own * 8.0).sin() * 0.3;
                    if d < 1.4 || d > far || n.abs() > 0.34 * (1.0 - (d - 1.4) / (far - 1.4)) { CLEAR } else { r.glow(0.96 - (d - 1.4) * 0.26) }
                }
            });
        }
        // Las motas: a la azul entran, de la roja salen.
        for i in 0..7 {
            let f = i as f32;
            let up = 1.0 - (f + 0.5) / 7.0 * 2.0;
            let (s, q) = (f * 2.4).sin_cos();
            let wide = (1.0f32 - up * up).sqrt();
            let x = rest(life() * 0.86 + f * 0.37, 1.0);
            let out = if blue { 1.0 - &x * &x } else { 1.0 - (1.0 - &x) * (1.0 - &x) } * 5.4;
            let b = m.bone(&format!("lexMota{side}{i}"), &all, at);
            b.moves(&out * (q * wide), &out * up, &out * (s * wide)).rotates(&x * 200.0, &x * 260.0, "");
            b.scales(grown(sin(&x * 180.0) * 1.0));
            b.block(at, [0.56; 3], &plain(r.glow(if i % 2 == 0 { 0.95 } else { 0.62 })));
        }
        // Un anillo que se cierra o se abre sin parar.
        for i in 0..2 {
            let x = rest(life() * 0.62 + i as f32 * 0.5, 1.0);
            let x = if blue { 1.0 - &x } else { x };
            let b = m.bone(&format!("lexAnillo{side}{i}"), &all, at);
            b.scales(grown(0.3 + &x * 0.7) * shown(both(below(0.03, &x), below(&x, 0.97)))).rotates(18.0, "", 12.0 * k);
            hoop(b, at, [4.6, 0.0, 0.0], [0.0, 0.0, 4.6], 14, [0.0, 1.0], [0.2, 0.3], move |a| if (a.d * 0.7).rem_euclid(1.0) < 0.62 { r.glow(0.7) } else { CLEAR });
        }
        // El morado: tapa la esfera y la envuelve en calambres.
        let b = m.bone(&format!("lexMorado{side}"), &all, at);
        b.scales(grown(own(1) * (1.0 + sin(life() * 470.0) * 0.05))).rotates(life() * 150.0, life() * 210.0, "");
        plasma(b, at, 2.2, VOID_LIGHT, 11);
        let b = m.bone(&format!("lexCalambre{side}"), &all, at);
        b.scales(grown(own(1))).rotates("", floor(life() * 8.0) * 61.0, "");
        arcs(b, at, 11.0, 0, 6, 4, VOID_LIGHT);
        arcs(b, at, 11.0, 2, 17, 4, VOID_LIGHT);
        burst(&mut m, &format!("lexEstalla{side}"), &flat, at, 12, 11.0, 0.72, [VOID_LIGHT.glow(0.95), VOID_LIGHT.glow(0.5)], own(2));
        wave_ring(&mut m, &format!("lexOnda{side}"), &flat, at, [[9.4, 0.0, 0.0], [0.0, 0.0, 9.4]], 0.55, VOID_LIGHT, own(2));
        // El color te tiñe el brazo.
        licking(of(&mut m, &format!("lexAire{side}")), k, 11.6, 6.6, 4.76, r, if blue { 7 } else { 18 });
    }
    m
}
