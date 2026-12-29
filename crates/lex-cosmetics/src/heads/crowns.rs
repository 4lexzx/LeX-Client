//! Coronas y halos.

use super::hats::loosely;
use super::helms::glint;
use super::*;

const VELVET: Ramp = Ramp([0x24040A, 0x3C0710, 0x5A0D19, 0x7E1624, 0xA52834, 0xD45A58]);
const RIFT: Ramp = Ramp([0x2A0A55, 0x4E17A0, 0x7B2FE0, 0xA95CFF, 0xD49BFF, 0xFFF0FF]);
const LIGHT: Ramp = Ramp([0xC98A1E, 0xEFB53A, 0xFFD96A, 0xFFEFA8, 0xFFFBE0, 0xFFFFFF]);
const DOOM: Ramp = Ramp([0x5A0606, 0x9A0C0A, 0xD91E12, 0xFF4A22, 0xFF8A4A, 0xFFE0B0]);

/// Los cuatro lados de un cuadrado de medio lado `h`, seguidos.
fn square(h: f32) -> [[[f32; 2]; 2]; 4] {
    [[[-h, -h], [h, -h]], [[h, -h], [h, h]], [[h, h], [-h, h]], [[-h, h], [-h, -h]]]
}

/// Corona real: oro viejo, terciopelo oscuro y rubíes. Sube, da vueltas
/// soltando destellos y cae en su sitio.
pub fn royal() -> Model {
    let mut m = base("head-crown", 5.0);
    let c = C.turn();
    m.before.push(C.set(0, keys(&c, &[(0.04, 0.0), (0.22, 1.0), (0.64, 1.15), (0.74, -0.1), (0.8, 0.07), (0.86, 0.0)]) * C.now()));
    loosely(&mut m, 0.7, [sin(&c * 720.0) * own(0) * 5.0, keys(&c, &[(0.14, 0.0), (0.7, 720.0)]), M::N(0.0)], own(0) * 3.6);
    let b = of(&mut m, "lexCabeza");
    b.cube([-4.75, 31.5, -4.75], [9.5, 2.0, 9.5], &felt(VELVET, 0.5, 3)).cube([-3.7, 33.5, -3.7], [7.4, 0.9, 7.4], &felt(VELVET, 0.56, 5));
    // Los picos: uno alto en cada lado, los de las esquinas a medias entre dos.
    let peaks = [(0.0f32, 2.7f32, 1.2f32), (2.55, 1.5, 0.85), (5.1, 3.9, 1.45), (7.65, 1.5, 0.85), (10.2, 2.7, 1.2)];
    for side in square(5.1) {
        panel(b, side, 30.9, 3.0, [0.0, 5.75], 0.6, GRAIN, move |[u, y], _| {
            let top = 1.7 + peaks.iter().map(|(at, tall, wide)| tall * (1.0 - (u - at).abs() / wide).max(0.0).powf(0.85)).fold(0.0, f32::max);
            if y > top {
                CLEAR
            } else if y < 0.35 || (1.4..1.75).contains(&y) {
                OLDGOLD.at(0.84)
            } else if y < 1.4 {
                // Grabado de rombos en el aro.
                let d = ((u * 0.78).rem_euclid(1.0) - 0.5).abs() * 1.28 + (y - 0.87).abs();
                OLDGOLD.at(if d < 0.42 { 0.72 } else if d < 0.62 { 0.24 } else { 0.42 })
            } else {
                let left = peaks.iter().any(|p| (u - p.0).abs() < p.2 && u < p.0);
                OLDGOLD.at(0.46 + if left { 0.2 } else { 0.0 } + y * 0.03 + if top - y < 0.3 { 0.16 } else { 0.0 })
            }
        });
    }
    let gold = plate_metal(OLDGOLD, 0.66, 3);
    let ruby = Ramp([0x2A0508, 0x5A0A10, 0xA81522, 0xE8303A, 0xFF7A6C, 0xFFE2D8]);
    for i in 0..4 {
        let (s, co) = (i as f32 * std::f32::consts::FRAC_PI_2).sin_cos();
        let at = |far: f32, y: f32| [s * far, y, -co * far];
        let turn = [0.0, i as f32 * -90.0, 0.0];
        // Una bola en cada pico y el rubí del aro, en su engarce.
        b.block(at(5.35, 36.9), [1.0; 3], &gold).spun(at(5.35, 36.9), [45.0, 45.0, 0.0]);
        let q = [(co + s) * 5.25, 35.6, (s - co) * 5.25];
        b.block(q, [0.85; 3], &gold).spun(q, [45.0, 45.0, 0.0]);
        let p = at(5.55, 31.8);
        b.block(p, [2.0, 2.0, 0.5], &gold).spun(p, [0.0, turn[1], 45.0]);
        jewel(b, at(5.75, 31.8), 1.35, [0.0, turn[1], 45.0], ruby);
    }
    // Cada rubí da su destello, por turnos.
    for i in 0..4 {
        let f = i as f32 * 0.09;
        let side = format!("lexLado{i}");
        m.bone(&side, "lexCabeza", [0.0, 31.8, 0.0]).turn([0.0, i as f32 * -90.0, 0.0]);
        glint(&mut m, &format!("lexDestello{i}"), &side, [0.0, 31.8, -6.4], 4.2, 0xFFD9A0, arc(&c, 0.26 + f, 0.31 + f, 0.33 + f, 0.42 + f) * C.now());
    }
    burst(&mut m, "lexChispa", "head", [0.0, 32.6, 0.0], 12, 8.5, 0.55, [lit(0xFFD36B), lit(0xFFF6CF)], clamp((&c - 0.73) * 4.2, 0.0, 1.0) * C.now());
    m
}

/// Corona del vacío: esquirlas negras alrededor de un aro violeta, sin tocar la
/// cabeza. El centro las traga y las escupe.
pub fn void() -> Model {
    let mut m = base("head-crownvoid", 5.4);
    let c = C.turn();
    // 0: cuánto las ha tragado. 1: la bola negra. 2: la explosión.
    m.before.push(C.set(0, keys(&c, &[(0.05, 0.0), (0.34, 1.0), (0.56, 1.0), (0.63, -0.42), (0.86, 0.0)]) * C.now()));
    m.before.push(C.set(1, keys(&c, &[(0.16, 0.0), (0.4, 1.0), (0.53, 1.25), (0.57, 0.0)]) * C.now()));
    m.before.push(C.set(2, clamp((&c - 0.56) * 3.6, 0.0, 1.0) * C.now()));
    loosely(&mut m, 0.9, [M::N(0.0), M::N(0.0), M::N(0.0)], sin(life() * 62.0) * 0.3);
    let b = m.bone("lexRueda", "lexCabeza", [0.0, 35.4, 0.0]);
    b.rotates("", life() * 16.0 + keys(&c, &[(0.05, 0.0), (0.56, 720.0)]) + trail(3) * 0.6, "");
    let stone = |seed: u32| {
        move |a: &Along| {
            if cracked(a, seed, 0.055) {
                RIFT.glow(0.7)
            } else {
                let s = &a.spot;
                let facet = match s.face {
                    Face::North => 0.5,
                    Face::East => 0.3,
                    Face::West => 0.42,
                    _ => 0.36,
                };
                INK.at(facet + if s.x == 0 { 0.36 } else if s.x == s.w - 1 { -0.15 } else { 0.0 })
            }
        }
    };
    for i in 0..8 {
        let f = i as f32;
        let (s, co) = (f * std::f32::consts::FRAC_PI_4).sin_cos();
        let (far, tall) = if i % 2 == 0 { (5.6, 3.6) } else { (5.4, 2.2) };
        let (x, z) = (s * far, -co * far);
        let at = [x, 34.6 + if i % 2 == 0 { 0.5 } else { 0.0 }, z];
        let b = m.bone(&format!("lexEsquirla{i}"), "lexRueda", at);
        let up = sin(life() * 95.0 + f * 77.0) * 0.38 * (1.0 - clamp(own(0), 0.0, 1.0));
        b.moves(own(0) * -x, own(0) * (37.6 - at[1]) + up, own(0) * -z);
        b.rotates(own(0) * (co * 110.0), "", own(0) * (s * 110.0));
        b.scales(grown(1.0 - max(own(0), 0.0) * 0.96));
        let tip = |y: f32, out: f32| [x * (1.0 + out), y, z * (1.0 + out)];
        let line = [tip(at[1] - 1.9, -0.05), tip(at[1] - 0.6, 0.0), tip(at[1] + tall * 0.55, 0.05), tip(at[1] + tall, 0.12)];
        let wide = if i % 2 == 0 { 1.7 } else { 1.3 };
        limb(b, &line, [x, 0.0, z], move |t| if t < 0.25 { [wide * 0.55; 2] } else if t < 0.75 { [wide, wide * 0.8] } else { [wide * 0.45; 2] }, stone(i + 60));
    }
    // El aro de la grieta y otro, más fino, al revés.
    let b = m.bone("lexGrieta", "lexCabeza", [0.0, 34.6, 0.0]);
    b.rotates(sin(life() * 47.0) * 4.0, life() * -30.0, cos(life() * 47.0) * 4.0);
    b.scales(grown(1.0 - own(0) * 0.7));
    hoop(b, [0.0, 34.6, 0.0], [4.7, 0.0, 0.0], [0.0, 0.0, 4.7], 16, [0.0, 1.0], [0.5, 0.45], |a| RIFT.glow(0.5 + (a.d * 0.9).sin() * 0.3));
    for i in 0..3 {
        let f = i as f32;
        let b = m.bone(&format!("lexMota{i}"), "lexCabeza", [0.0, 35.0, 0.0]);
        b.rotates(M::N(18.0 + f * 9.0), life() * (90.0 + f * 24.0) + f * 120.0, "");
        b.block([6.9 - f * 0.5, 35.2 + f * 0.7, 0.0], [0.5; 3], &plain([lit(0xD49BFF), lit(0x7B2FE0), lit(0xF4DDFF)][i as usize]));
    }
    // La bola que se las traga, con su disco.
    let at = [0.0, 37.6, 0.0];
    let b = m.bone("lexBola", "lexCabeza", at);
    b.scales(grown(own(1) * (1.0 + buzz(1500.0, 0.0) * 0.05)));
    let dark = brush(|s| if s.edge() && s.w > 3 { lit(0x8A3DF0) } else { rgb(0x040208) });
    b.block(at, [2.6, 3.6, 2.6], &dark).block(at, [3.6, 2.6, 2.6], &dark).block(at, [2.6, 2.6, 3.6], &dark);
    let b = m.bone("lexDisco", "lexBola", at);
    b.rotates(sin(life() * 80.0) * 10.0 + 14.0, life() * 420.0, "");
    hoop(b, at, [3.7, 0.0, 0.0], [0.0, 0.0, 3.7], 14, [0.0, 1.0], [0.3, 1.0], |a| RIFT.glow(0.96 - (a.v + 1.0) * 0.32));
    burst(&mut m, "lexTrozo", "lexCabeza", at, 14, 8.5, 0.6, [lit(0xC77DFF), rgb(0x16101F)], own(2));
    m
}

/// Corona de hielo: púas de cristal sobre un aro de escarcha. Crecen en ola, una
/// detrás de otra.
pub fn ice() -> Model {
    let mut m = base("head-crownice", 4.8);
    let c = C.turn();
    // Por dónde va la ola: tres vueltas.
    m.before.push(C.set(0, rest(&c * 3.0, 1.0)));
    m.before.push(C.set(1, C.now()));
    loosely(&mut m, 0.6, [M::N(0.0), M::N(0.0), M::N(0.0)], M::N(0.0));
    let frost = brush(|s| {
        let [u, v] = skin(s);
        let drip = chance((u * 1.6) as i32, 4, 8);
        if s.face == Face::Up || (s.face.side() && (s.y as f32) < 1.0 + drip * 3.2) { rgb([0xF6FEFF, 0xDDF4FF][usize::from(drip > 0.6)]) } else { ICE.at(0.46 + (chance((u * 2.0) as i32, (v * 2.0) as i32, 3) - 0.5) * 0.35 + daylight(s.face)) }
    });
    let b = of(&mut m, "lexCabeza");
    b.cube([-5.1, 30.9, -5.1], [10.2, 1.5, 10.2], &frost).cube([-4.7, 32.4, -4.7], [9.4, 0.5, 9.4], &frost);
    let glass = |seed: u32| {
        move |a: &Along| {
            let s = &a.spot;
            let facet = match s.face {
                Face::North => 0.62,
                Face::East => 0.34,
                Face::West => 0.5,
                Face::South => 0.44,
                _ => 0.8,
            };
            let edge = if s.x == 0 { 0.32 } else if s.x == s.w - 1 { -0.12 } else { 0.0 };
            let tone = facet + edge + (a.t - 0.4) * 0.5 + (chance((a.d * 1.4) as i32, s.face as i32, seed) - 0.5) * 0.24;
            if tone > 0.95 { lit(0xF2FDFF) } else { ICE.at(tone) }
        }
    };
    for i in 0..16 {
        // Dos por cuarto de lado: esquinas, medios y centros.
        let (side, part) = (i / 4, i % 4);
        let [a, q] = square(4.75)[side];
        let t = part as f32 / 4.0;
        let (x, z) = (a[0] + (q[0] - a[0]) * t, a[1] + (q[1] - a[1]) * t);
        let tall = match part {
            0 => 4.4,
            2 => [7.0, 5.6, 5.2, 5.6][side],
            _ => 3.3,
        };
        let from = [x, 31.6, z];
        let out = unit([x * 0.03, 1.0, z * 0.03]);
        let b = m.bone(&format!("lexPua{i}"), "lexCabeza", from);
        let bump = clamp(1.0 - abs(own(0) - i as f32 / 16.0) * 6.0, 0.0, 1.0) * own(1);
        b.motion.scale = [(1.0 + &bump * 0.25).to_string(), (1.0 + &bump * 0.85 + kick(i % 4) * 0.12).to_string(), (1.0 + &bump * 0.25).to_string()];
        let line: Vec<V3> = [0.0, 0.55, 0.82, 1.0].iter().map(|t| plus(from, times(out, tall * t))).collect();
        let wide = if part == 2 { 2.0 } else { 1.6 };
        limb(b, &line, BACK, move |t| [wide * if t < 0.55 { 1.0 } else if t < 0.82 { 0.7 } else { 0.38 }; 2], glass(i as u32));
    }
    // Carámbanos, menos delante de los ojos.
    let b = of(&mut m, "lexCabeza");
    for i in 0..14 {
        let f = i as f32 / 14.0 * 4.0;
        let [a, q] = square(5.0)[f as usize];
        let t = f.fract();
        let (x, z) = (a[0] + (q[0] - a[0]) * t, a[1] + (q[1] - a[1]) * t);
        if z < -4.0 && x.abs() < 3.4 {
            continue;
        }
        let l = 1.1 + chance(i, 3, 5) * 1.3;
        thorn(b, [x, 31.0, z], [x, 31.0 - l, z], 0.75, 2, &brush(|s| ICE.at(0.72 + daylight(s.face) + if s.x == 0 { 0.2 } else { 0.0 })));
    }
    for i in 0..7 {
        let f = i as f32;
        let x = rest(life() * 0.25 + f / 7.0, 1.0);
        let (s, co) = (f * 2.1).sin_cos();
        let at = [co * 6.4, 36.0, s * 6.4];
        let b = m.bone(&format!("lexCopo{i}"), "lexCabeza", at);
        b.moves(sin(&x * 420.0 + f * 70.0) * 1.0, &x * -10.0, "");
        b.scales(grown(min(&x * 5.0, 1.0) * min((1.0 - &x) * 5.0, 1.0)));
        b.block(at, [0.42; 3], &plain(lit(0xE8FAFF)));
    }
    m
}

/// Halo de luz: dos aros sobre la cabeza. Se ponen a girar cada uno por su lado,
/// como un giróscopo.
pub fn halo() -> Model {
    let mut m = base("head-halo", 5.2);
    let c = C.turn();
    let spin = |turns: f32| keys(&c, &[(0.05, 0.0), (0.95, turns * 360.0)]);
    m.before.push(C.set(0, arc(&c, 0.1, 0.24, 0.76, 0.9) * C.now()));
    let at = [0.0, 37.0, 0.0];
    let b = m.bone("lexAro", "lexCabeza", at);
    let float = sin(life() * 86.0) * 0.35 + clamp(var("f"), -4.0, 14.0) * air() * 0.1 + kick(1) * 0.8 - thump(1) * 1.1;
    b.moves(trail(2) * -0.06, float + own(0) * 1.4, pace() * 0.9);
    b.rotates(pace() * 11.0 - 6.0 + sin(life() * 63.0) * 2.0, "", trail(2) * 0.5 + sin(life() * 51.0) * 2.0);
    // Los de dentro giran cada uno sobre un eje.
    let b = m.bone("lexAroDentro", "lexAro", at);
    b.rotates(spin(2.0), life() * 22.0, "");
    hoop(b, at, [4.0, 0.0, 0.0], [0.0, 0.0, 4.0], 16, [0.0, 1.0], [0.75, 1.0], |a| LIGHT.glow(if a.v.abs() > 0.6 { 0.35 } else { 0.72 + (a.d * 1.0).sin() * 0.12 }));
    let b = m.bone("lexAroFuera", "lexAro", at);
    b.rotates("", life() * -31.0, spin(-2.0));
    hoop(b, at, [5.5, 0.0, 0.0], [0.0, 0.0, 5.5], 16, [0.0, 1.0], [0.4, 0.45], |a| LIGHT.glow(0.44 + (a.d * 0.7).sin() * 0.16));
    let ray = brush(|s| LIGHT.glow(0.62 + s.uv()[1] * -0.2));
    for i in 0..8 {
        let (s, co) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
        let p = |far: f32| [co * far, 37.0, s * far];
        let l = if i % 2 == 0 { 2.1 } else { 1.1 };
        thorn(b, p(5.6), p(5.6 + l), 0.7, 3, &ray);
    }
    glint(&mut m, "lexDestello", "lexAro", at, 5.4, 0xFFE9A8, own(0) * (0.72 + buzz(500.0, 0.0) * 0.16));
    sparks(&mut m, "lexPolvo", "lexAro", [0.0, 36.0, 0.0], 5, 5.0, 0.42, [lit(0xFFF3C0), lit(0xFFD96A)], own(0) * 1.1);
    for i in 0..3 {
        let f = i as f32;
        let b = m.bone(&format!("lexLuz{i}"), "lexAro", at);
        b.rotates("", life() * (48.0 + f * 13.0) + f * 120.0, "");
        b.block([4.9, 37.0 - f * 0.4, 0.0], [0.45; 3], &plain(lit(0xFFFBE0)));
    }
    m
}

/// Halo oscuro: un aro partido con púas, detrás de la cabeza. Los trozos se
/// separan, giran como una sierra y se vuelven a cerrar.
pub fn eclipse() -> Model {
    let mut m = base("head-halodark", 5.4);
    let c = C.turn();
    m.before.push(C.set(0, keys(&c, &[(0.05, 0.0), (0.2, 1.0), (0.74, 1.0), (0.8, -0.16), (0.88, 0.0)]) * C.now()));
    m.before.push(C.set(1, arc(&c, 0.16, 0.34, 0.68, 0.8) * C.now()));
    let at = [0.0, 31.4, 6.6];
    let b = m.bone("lexEclipse", "lexCabeza", at);
    // Se queda un poco atrás de la cabeza, y tiembla al cerrarse.
    b.moves(trail(2) * -0.05, sin(life() * 72.0) * 0.3 + kick(1) * 0.7 - thump(1) * 0.8, pace() * 0.7 + own(0) * 0.6);
    b.rotates(pace() * 5.0 + sin(life() * 58.0) * 1.6, trail(2) * 0.3, "");
    let b = m.bone("lexSierra", "lexEclipse", at);
    b.rotates("", "", life() * 9.0 + keys(&c, &[(0.12, 0.0), (0.78, 1080.0)]));
    let metal = |a: &Along| {
        // Por dentro, una brasa; por fuera, hierro con el filo claro.
        match a.spot.face {
            Face::North if a.v.abs() < 0.3 => DOOM.glow(0.45 + (a.d * 1.6).sin() * 0.2),
            Face::South => INK.at(0.3),
            _ => INK.at(0.46 + daylight(a.spot.face) + if a.v > 0.5 { 0.3 } else { 0.0 } + (chance((a.d * 2.0) as i32, 1, 7) - 0.5) * 0.16),
        }
    };
    for i in 0..8 {
        let mid = i as f32 * 45.0;
        let (s, co) = mid.to_radians().sin_cos();
        let me = format!("lexTramo{i}");
        let b = m.bone(&me, "lexSierra", plus(at, [co * 6.0, s * 6.0, 0.0]));
        b.moves(own(0) * (co * 1.5), own(0) * (s * 1.5), "");
        let part = |a: f32| (mid + a) / 360.0;
        // Un aro con el canto mirando hacia ti: alto = hacia atrás.
        for (r, thick, deep) in [(6.0, 1.3, 0.8), (6.85, 0.5, 1.1)] {
            hoop(b, at, [r, 0.0, 0.0], [0.0, r, 0.0], 3, [part(-19.0), part(19.0)], [deep, thick], metal);
        }
        let l = if i % 2 == 0 { 3.6 } else { 2.0 };
        let p = |far: f32| plus(at, [co * far, s * far, 0.0]);
        let spike = brush(|s| INK.at(0.5 + daylight(s.face) + if s.x == 0 { 0.36 } else { 0.0 }));
        thorn(b, p(7.0), p(7.0 + l), 1.35, 4, &spike);
        if i % 2 == 0 {
            b.block(p(7.0), [1.0, 1.0, 1.35], &plain(lit(0xFF4A22))).spun(p(7.0), [0.0, 0.0, -mid + 45.0]);
        }
    }
    // El aro de dentro, encendido, y la corona de fuego del eclipse.
    let b = m.bone("lexAnillo", "lexEclipse", at);
    b.rotates("", "", life() * -24.0);
    b.scales(1.0 + own(1) * 0.06 + sin(life() * 120.0) * 0.012);
    hoop(b, at, [4.9, 0.0, 0.0], [0.0, 4.9, 0.0], 18, [0.0, 1.0], [0.35, 0.4], |a| DOOM.glow(0.5 + (a.d * 0.8).sin() * 0.26));
    let b = m.bone("lexCorona", "lexEclipse", at);
    b.rotates("", "", life() * 40.0);
    b.scales(grown(own(1) * (1.0 + buzz(1300.0, 0.0) * 0.05)));
    for i in 0..12 {
        let (s, co) = (i as f32 * 30.0).to_radians().sin_cos();
        let p = |far: f32| plus(at, [co * far, s * far, 0.7]);
        thorn(b, p(5.6), p([12.5, 9.8, 11.2][i % 3]), 1.1, 4, &brush(|s| DOOM.glow(0.74 - s.uv()[1] * 0.2)));
    }
    sparks(&mut m, "lexAscua", "lexEclipse", plus(at, [0.0, -2.0, 0.5]), 4, 9.0, 0.45, [lit(0xFF4A22), lit(0xFF8A4A)], 0.5 + own(1));
    m
}
