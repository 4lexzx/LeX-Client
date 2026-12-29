//! Máscaras y aparatos.

use super::hats::loosely;
use super::helms::glint;
use super::*;
use crate::craft::near;

const FOX: Ramp = Ramp([0x0A0A0D, 0x141419, 0x20202A, 0x30303C, 0x4C4C5E, 0x8A8AA0]);
const VERMIL: Ramp = Ramp([0x3A0608, 0x660C10, 0x9C161B, 0xCE2A28, 0xF05A46, 0xFFA48A]);
const SPIRIT: Ramp = Ramp([0x0E2A8A, 0x1A55D0, 0x2E8BFF, 0x5CC0FF, 0xA6E6FF, 0xF2FDFF]);
const OGRE: Ramp = Ramp([0x2C0507, 0x520A0E, 0x7F1417, 0xAF2422, 0xD74A38, 0xFB8E6A]);
const IVORY: Ramp = Ramp([0x5A4A34, 0x8A7552, 0xB9A277, 0xDCC89C, 0xF3E6C4, 0xFFFBEC]);
const GEARBLACK: Ramp = Ramp([0x0A0A0D, 0x15151A, 0x212129, 0x32323D, 0x4B4B5A, 0x7C7C92]);
const CYBER: Ramp = Ramp([0x04384A, 0x08708E, 0x0FB2D6, 0x35E4FF, 0x9AF6FF, 0xFFFFFF]);

/// La correa que sujeta una máscara o unas gafas.
fn strap(m: &mut Model, y: f32, tall: f32, r: Ramp) {
    let paint = brush(move |s| r.at(0.46 + daylight(s.face) + if s.y == 0 { 0.18 } else if s.y == s.h - 1 { -0.16 } else { 0.0 } + (chance(s.x, 2, 6) - 0.5) * 0.12));
    of(m, "lexCabeza").cube([-5.08, y, -5.08], [10.16, tall, 10.16], &paint);
}
/// Los ojos que se encienden: del borde al centro, cada vez más claros.
fn ember_eye(b: &mut Bone, at: V3, k: f32, size: [f32; 2], slant: f32, r: Ramp) {
    let [wide, tall] = size;
    cutout(b, at, [0.0; 3], [[-wide, -tall - slant.abs()], [wide, tall + slant.abs()]], 0.0, 0.22, GRAIN, move |[x, y], _| {
        let x1 = x / wide;
        let y = y - x1 * k * slant;
        let h = tall * (1.0 - x1 * x1);
        if y.abs() > h { CLEAR } else { r.glow(0.99 - x1.abs() * 0.55 - (y / tall).abs() * 0.12) }
    });
}

/// Kitsune negra: máscara de zorro con marcas rojas y oro. Mueve las orejas y
/// se encienden fuegos azules a su alrededor.
pub fn kitsune() -> Model {
    let mut m = base("head-kitsune", 5.2);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.05, 0.18, 0.84, 0.96) * C.now()));
    // Un respingo de las orejas de vez en cuando, y dos seguidos al empezar.
    m.before.push(C.set(1, clamp(sin(life() * 67.0) * 14.0 - 13.0, 0.0, 1.0) * abs(buzz(1500.0, 0.0)) + arc(&c, 0.02, 0.05, 0.06, 0.1) + arc(&c, 0.12, 0.15, 0.16, 0.2)));
    let cord = Hang { links: 3, rest: 5.0, run: 52.0, fall: 4.0, swim: 6.0, low: 5.0, force: 75.0, brake: 7.0, quick: 14.0, wave: 0.7, aside: 1.8 };
    m.before.extend(C.hang(cord, [own(0) * (14.0 + sin(life() * 240.0) * 9.0), M::N(0.0)]));
    loosely(&mut m, 0.1, [M::N(0.0), M::N(0.0), own(0) * sin(life() * 75.0) * 3.0], M::N(0.0));
    strap(&mut m, 29.3, 0.8, VERMIL);
    // La cara, de frente ancha y barbilla afilada, en dos relieves.
    let face = |up: f32| -> f32 { if up > 29.5 { 4.75 - (up - 29.5).powi(2) * 0.16 } else { 4.75 - (29.5 - up).powf(1.35) * 0.42 } };
    let marks = move |x: f32, up: f32| -> Option<Rgba> {
        let a = x.abs();
        // Bigotes rojos en las mejillas, cejas y la llama de la frente.
        let cheek = [27.9f32, 27.05, 26.2].iter().enumerate().any(|(i, y)| (up - y - (a - 3.0) * 0.32).abs() < 0.2 && (2.35 + i as f32 * 0.1..4.5 - i as f32 * 0.55).contains(&a));
        let brow = near(&[[1.0, 29.75], [2.4, 30.35], [3.6, 30.1]], [a, up]).0 < 0.27;
        let flame = near(&[[0.0, 29.9], [0.0, 31.9]], [a, up]);
        let flame = flame.0 < 0.62 * (1.0 - flame.1) * (0.4 + flame.1 * 1.6) + 0.12 && up < 32.0;
        if flame { Some(OLDGOLD.at(0.8)) } else if cheek || brow { Some(VERMIL.at(0.62)) } else { None }
    };
    let b = of(&mut m, "lexCabeza");
    cutout(b, [0.0, 0.0, -5.5], [0.0; 3], [[-5.0, 24.6], [5.0, 32.6]], 0.0, 0.8, GRAIN, move |[x, up], _| {
        let (a, wide) = (x.abs(), face(up));
        // Los ojos, rasgados: el hueco se ve negro.
        let eye = { let (dx, dy) = ((a - 2.25) / 1.45, up - 28.45 - (a - 2.25) * 0.36); dy.abs() < 0.62 * (1.0 - dx * dx) };
        let liner = { let (dx, dy) = ((a - 2.35) / 1.95, up - 28.45 - (a - 2.25) * 0.36); dy.abs() < 0.95 * (1.0 - dx * dx) };
        if a > wide || up > 32.4 - a * 0.1 {
            CLEAR
        } else if eye {
            rgb(0x050507)
        } else if liner {
            VERMIL.at(0.7)
        } else if let Some(c) = marks(x, up) {
            c
        } else {
            FOX.at(0.46 + if wide - a < 0.4 { 0.32 } else { 0.0 } + (up - 28.0) * 0.02 + (chance((x * 4.0).floor() as i32, (up * 4.0).floor() as i32, 3) - 0.5) * 0.08)
        }
    });
    // Los lados, hasta la cara.
    for k in [1.0, -1.0] {
        b.block([k * 4.2, 29.4, -4.65], [0.8, 4.4, 1.2], &solid(FOX, 0.36, 4));
    }
    // El hocico, escalonado, con la nariz de oro.
    let fur = brush(|s| FOX.at(0.5 + daylight(s.face) * 1.4 + if s.y == 0 { 0.2 } else { 0.0 } + (chance(s.x, s.y, 5) - 0.5) * 0.08));
    b.cube([-1.9, 25.3, -7.0], [3.8, 2.7, 1.4], &fur).cube([-1.35, 25.55, -8.3], [2.7, 1.95, 1.5], &fur).cube([-0.45, 27.3, -8.0], [0.9, 1.6, 2.4], &fur);
    b.cube([-0.65, 27.1, -8.6], [1.3, 0.75, 0.7], &plate_metal(OLDGOLD, 0.7, 2)).cube([-1.36, 26.15, -8.36], [2.72, 0.25, 1.5], &plain(VERMIL.at(0.5)));
    for (k, side) in SIDES {
        // Orejas huecas: por fuera negras y por dentro rojas.
        let at = [k * 3.0, 31.6, -5.2];
        let b = m.bone(&format!("lexOreja{side}"), "lexCabeza", at).turn([-6.0, k * 12.0, k * 13.0]);
        b.rotates(own(1) * 16.0 + own(0) * 5.0 - pace() * 9.0 - kick(0) * 12.0, "", (own(1) * 15.0 - low() * 16.0 + sin(life() * 58.0) * 1.2) * k);
        cutout(b, at, [0.0; 3], [[-1.8, -0.4], [1.8, 5.0]], 0.0, 0.9, GRAIN, move |[x, y], _| {
            let half = 1.75 * (1.0 - (y / 4.95).max(0.0).powf(1.15));
            if x.abs() > half { CLEAR } else if half - x.abs() < 0.42 || y > 3.9 { FOX.at(0.72 + if y > 3.9 { 0.15 } else { 0.0 }) } else { FOX.at(0.4) }
        });
        cutout(b, plus(at, [0.0, 0.0, -0.52]), [0.0; 3], [[-1.3, 0.0], [1.3, 3.9]], 0.0, 0.2, GRAIN, |[x, y], _| if x.abs() > 1.05 * (1.0 - y / 3.6) { CLEAR } else { VERMIL.at(0.42 + y * 0.09) });
        // Mechones en las mejillas.
        let b = of(&mut m, "lexCabeza");
        for (y, l) in [(28.4, 1.7), (27.2, 1.9), (26.1, 1.4)] {
            let p = [k * (4.35 - (28.4 - y) * 0.45), y, -5.4];
            thorn(b, p, plus(p, [k * l, -l * 0.42, 0.35]), 0.95, 3, &fur);
        }
        // El ojo encendido.
        let at = [k * 2.25, 28.45, -5.85];
        let b = m.bone(&format!("lexOjo{side}"), "lexCabeza", at);
        b.scales(grown(own(0) * (0.92 + sin(life() * 380.0) * 0.08)));
        ember_eye(b, at, k, [1.45, 0.5], 0.5, SPIRIT);
        // Cordón rojo con cascabel y borla.
        let mut parent = "lexCabeza".to_string();
        for i in 0..3 {
            let p = [k * 5.45, 29.4 - i as f32 * 1.7, -3.6];
            let me = format!("lexCordon{side}{i}");
            let [x, z] = C.link(i);
            let b = m.bone(&me, &parent, p);
            b.rotates(if i == 0 { x + plumb() } else { x }, "", &z * 0.6 + if i == 0 { max(&z * k, 0.0) * (k * 0.4) + k * 3.0 } else { M::N(0.0) });
            b.cube([p[0] - 0.25, p[1] - 1.75, p[2] - 0.25], [0.5, 1.8, 0.5], &solid(VERMIL, 0.55, 3));
            if i == 1 {
                b.block([p[0], p[1] - 1.3, p[2]], [1.3, 1.3, 1.3], &plate_metal(OLDGOLD, 0.62, 3)).block([p[0], p[1] - 1.75, p[2]], [1.36, 0.3, 0.5], &plain(rgb(0x2A1608)));
            }
            if i == 2 {
                b.cube([p[0] - 0.5, p[1] - 3.6, p[2] - 0.5], [1.0, 2.0, 1.0], &brush(|s| VERMIL.at(0.46 + if s.x % 2 == 0 { 0.2 } else { -0.1 } + daylight(s.face))));
            }
            parent = me;
        }
    }
    // Los fuegos fatuos: tres, en corro, cada uno a su altura.
    for i in 0..3 {
        let f = i as f32;
        let at = [0.0, 30.0 + f * 1.6, -9.6];
        let turn = m.bone(&format!("lexCorro{i}"), "lexCabeza", [0.0, 30.0, 0.0]);
        turn.rotates("", life() * 74.0 + f * 120.0, "");
        let b = m.bone(&format!("lexFuego{i}"), &format!("lexCorro{i}"), at);
        b.moves("", sin(life() * 150.0 + f * 110.0) * 0.9, "");
        let on = clamp(own(0) * 1.6 - f * 0.2, 0.0, 1.0);
        b.scales(grown(on * (0.92 + sin(life() * 410.0 + f * 90.0) * 0.08)));
        flame(b, minus(at, [0.0, 1.4, 0.0]), 2.3, 3.8, SPIRIT, 5 + i);
    }
    m
}

/// Oni: cara roja, colmillos y cuernos. Abre la boca, ruge y echa fuego.
pub fn oni() -> Model {
    let mut m = base("head-oni", 4.6);
    let c = C.turn();
    // La boca y el temblor del rugido.
    m.before.push(C.set(0, keys(&c, &[(0.05, 0.0), (0.16, -0.12), (0.24, 1.0), (0.74, 0.86), (0.84, 0.0)]) * C.now()));
    m.before.push(C.set(1, arc(&c, 0.2, 0.26, 0.7, 0.8) * C.now()));
    let shake = |speed: f32, from: f32| own(1) * buzz(speed, from);
    loosely(&mut m, 0.1, [own(0) * -7.0 + shake(2500.0, 0.0) * 1.2, M::N(0.0), shake(2100.0, 60.0) * 1.6], M::N(0.0));
    strap(&mut m, 29.4, 0.8, FOX);
    let skin_at = |x: f32, up: f32, tone: f32| OGRE.at(tone + (cloud(x * 0.9, up * 0.9, 7) - 0.5) * 0.26 + (chance((x * 4.0).floor() as i32, (up * 4.0).floor() as i32, 9) - 0.5) * 0.08);
    let b = of(&mut m, "lexCabeza");
    cutout(b, [0.0, 0.0, -5.5], [0.0; 3], [[-5.0, 26.0], [5.0, 32.8]], 0.0, 0.8, GRAIN, move |[x, up], _| {
        let a = x.abs();
        let wide = 4.85 - ((up - 29.3).abs() / 3.6).powi(4) * 1.5;
        let eye = { let dx = (a - 2.2) / 1.35; let dy = up - 28.35 - (a - 2.2) * 0.3; dy.abs() < 0.72 * (1.0 - dx * dx) };
        if a > wide || up > 32.4 { CLEAR } else if eye { rgb(0x080404) } else { skin_at(x, up, 0.5 + if wide - a < 0.4 { 0.18 } else { 0.0 } + if up > 31.0 && (up * 2.0).rem_euclid(1.0) < 0.3 { -0.2 } else { 0.0 }) }
    });
    let flesh = |tone: f32| brush(move |s| skin_at(skin(s)[0], s.at[1], tone + daylight(s.face) * 1.3 + if s.h > 2 && s.y == 0 { 0.18 } else { 0.0 }));
    // Los lados, hasta la cara.
    for k in [1.0, -1.0] {
        b.block([k * 4.2, 29.2, -4.65], [0.8, 5.2, 1.2], &flesh(0.3));
    }
    // Nariz ancha, pómulos y el labio de arriba con sus dientes.
    b.cube([-0.75, 27.5, -7.0], [1.5, 2.3, 1.4], &flesh(0.52)).cube([-1.35, 26.9, -7.4], [2.7, 1.2, 1.8], &flesh(0.56));
    b.cube([-3.5, 25.9, -6.5], [7.0, 1.0, 1.4], &flesh(0.44));
    let teeth = |up: bool| brush(move |s| if s.face == Face::North && s.x % 3 == 2 { rgb(0x2A1A10) } else { IVORY.at(if up { 0.62 } else { 0.72 } + daylight(s.face)) });
    b.cube([-2.5, 25.45, -6.35], [5.0, 0.6, 0.7], &teeth(true));
    let brow = brush(|s| FOX.at(0.3 + chance(s.x, 0, 4) * 0.4 + if s.y == 0 { 0.15 } else { 0.0 }));
    for (k, side) in SIDES {
        let b = of(&mut m, "lexCabeza");
        b.block([k * 3.35, 27.0, -6.1], [2.2, 1.5, 1.3], &flesh(0.56)).spun([k * 3.35, 27.0, -6.1], [0.0, 0.0, k * -16.0]);
        // Colmillos de arriba, por fuera.
        thorn(b, [k * 1.7, 25.7, -6.6], [k * 1.75, 24.2, -6.95], 0.7, 3, &solid(IVORY, 0.7, 3));
        // Cejas pobladas, muy juntas: enfadado. Se fruncen al rugir.
        let at = [k * 0.7, 29.2, -6.3];
        let b = m.bone(&format!("lexCeja{side}"), "lexCabeza", at);
        b.rotates("", "", (own(1) * 9.0 + clamp(sin(life() * 53.0) * 8.0 - 7.2, 0.0, 1.0) * 9.0) * k);
        beam(b, at, [k * 4.4, 30.9, -6.0], BACK, [1.3, 1.0], 0.15, &flesh(0.6));
        for i in 0..5 {
            let p = plus(at, [k * (0.5 + i as f32 * 0.82), 0.6 + i as f32 * 0.38, -0.35]);
            thorn(b, p, plus(p, [k * 0.7, 1.35 + (i % 2) as f32 * 0.5, -0.1]), 0.75, 2, &brow);
        }
        // Ojos de oro con pupila; al rugir, brasas.
        let at = [k * 2.2, 28.35, -5.85];
        cutout(of(&mut m, "lexCabeza"), at, [0.0; 3], [[-1.4, -1.0], [1.4, 1.0]], 0.0, 0.24, GRAIN, move |[x, y], _| {
            // Rasgados y con el párpado de arriba caído hacia la nariz.
            let (x, y) = (x * k, y - x * k * 0.3);
            if y.abs() > 0.7 * (1.0 - (x / 1.35).powi(2)) || y > 0.3 { CLEAR } else if (x + 0.1).abs() < 0.26 { rgb(0x140A06) } else { OLDGOLD.at(if y < -0.2 { 0.72 } else { 0.95 }) }
        });
        let b = m.bone(&format!("lexOjo{side}"), "lexCabeza", at);
        b.scales(grown(own(1) * (1.0 + buzz(700.0, 0.0) * 0.08)));
        ember_eye(b, [at[0], at[1], -6.05], k, [1.4, 0.62], 0.4, EMBER);
        // Cuernos.
        let line = curve(&flips(&[[2.5, 31.4, -5.2], [3.3, 33.2, -6.3], [4.0, 35.4, -6.6], [3.8, 37.6, -5.9]], k), 7);
        let horn = Keratin { body: Ramp([0x2A1D14, 0x4A3524, 0x735539, 0x9C7A55, 0xC4A279, 0xE8CDA4]), tip: IVORY, turn: 0.4, rings: 0.9, deep: 1.0, seed: 6 };
        let b = m.bone(&format!("lexCuerno{side}"), "lexCabeza", line[0]);
        b.rotates(thump(0) * buzz(2300.0, k * 50.0) * 1.6, "", own(1) * (k * 4.0));
        limb(b, &line, BACK, |t| [2.0 * (1.0 - t * 0.84); 2], move |a| horn.at(a));
        // Mechones negros detrás.
        for i in 0..3 {
            let p = [k * (1.4 + i as f32 * 1.35), 32.2 - i as f32 * 0.25, -4.7];
            thorn(of(&mut m, "lexCabeza"), p, plus(p, [k * 0.7, 2.0 - i as f32 * 0.3, 1.6]), 1.2, 3, &brow);
        }
    }
    // La mandíbula.
    let b = m.bone("lexMandibula", "lexCabeza", [0.0, 26.6, -3.4]);
    b.rotates(own(0) * -26.0 + sin(life() * 88.0) * 0.8 - kick(0) * 5.0 - 1.0, "", "").moves("", own(0) * -1.0, own(0) * -0.35);
    cutout(b, [0.0, 0.0, -5.45], [0.0; 3], [[-4.0, 23.0], [4.0, 25.75]], 0.0, 1.0, GRAIN, move |[x, up], _| {
        let wide = 3.9 - ((25.7 - up) / 2.7).max(0.0).powi(2) * 1.7;
        if x.abs() > wide { CLEAR } else { skin_at(x, up, 0.42 + if up > 25.2 { 0.2 } else { 0.0 }) }
    });
    b.cube([-3.3, 24.2, -6.6], [6.6, 1.2, 1.3], &flesh(0.48)).cube([-2.4, 25.2, -6.45], [4.8, 0.6, 0.7], &teeth(false));
    for k in [1.0, -1.0] {
        thorn(b, [k * 2.6, 24.9, -6.9], [k * 3.35, 28.1, -7.4], 1.05, 4, &solid(IVORY, 0.74, 5));
    }
    // Barba de chivo.
    thorn(b, [0.0, 23.9, -6.0], [0.0, 21.4, -6.6], 1.3, 3, &brow);
    // La garganta encendida y lo que sale de ella.
    let b = m.bone("lexGarganta", "lexCabeza", [0.0, 25.2, -5.3]);
    b.scales(grown(own(1)));
    b.block([0.0, 24.6, -5.35], [4.4, 1.9, 0.3], &brush(|s| EMBER.glow(0.95 - (s.uv()[0] - 0.5).abs() * 0.9)));
    for i in 0..9 {
        let f = i as f32;
        let x = rest(life() * 1.15 + f / 9.0, 1.0);
        let at = [0.0, 25.0, -6.6];
        let b = m.bone(&format!("lexAliento{i}"), "lexCabeza", at);
        b.moves(&x * (((f * 2.3).sin()) * 3.4), &x * &x * 2.6 + &x * ((f * 1.7).cos() * 1.6 - 0.8), &x * -9.0);
        b.rotates(&x * 240.0, "", &x * 200.0);
        b.scales(grown(own(1) * (1.0 - &x) * (0.45 + &x * 1.5)));
        b.block(at, [1.5; 3], &plain([lit(0xFF7A2A), lit(0xFFC46A), rgb(0x2A2220)][i % 3]));
    }
    m
}

/// Calavera: tapa la cara entera. Castañetea, y le arden los ojos.
pub fn bone_mask() -> Model {
    let mut m = base("head-skull", 4.8);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.04, 0.16, 0.84, 0.96) * C.now()));
    m.before.push(C.set(1, max(sin((&c - 0.2) * 3000.0), 0.0) * arc(&c, 0.18, 0.24, 0.72, 0.8) * C.now()));
    loosely(&mut m, 0.12, [own(1) * -7.0, M::N(0.0), own(0) * sin(life() * 70.0) * 4.0], M::N(0.0));
    strap(&mut m, 29.6, 0.8, LEATHER);
    let old = |x: f32, up: f32, tone: f32| -> Rgba {
        // Grietas y manchas de años.
        let crack = (cloud(x * 0.8 + 3.0, up * 0.8, 31) - cloud(x * 0.8 + 11.0, up * 0.8 + 4.0, 37)).abs() < 0.028;
        if crack { BONE.at(0.12) } else { BONE.at(tone + (cloud(x * 0.7, up * 0.7, 5) - 0.5) * 0.24 + (chance((x * 4.0).floor() as i32, (up * 4.0).floor() as i32, 3) - 0.5) * 0.08) }
    };
    let bone = |tone: f32| brush(move |s| old(skin(s)[0], s.at[1], tone + daylight(s.face) * 1.3 + if s.h > 2 && s.y == 0 { 0.14 } else if s.h > 3 && s.y == s.h - 1 { -0.16 } else { 0.0 }));
    let b = of(&mut m, "lexCabeza");
    // Fondo negro: las cuencas.
    b.cube([-4.5, 24.2, -5.45], [9.0, 6.2, 0.3], &plain(rgb(0x060505)));
    // Frente, cejas, puente, pómulos y sienes, cada uno con su relieve.
    b.cube([-4.95, 30.0, -6.2], [9.9, 2.7, 1.9], &bone(0.66)).cube([-4.2, 32.7, -5.8], [8.4, 0.9, 2.6], &bone(0.72));
    for k in [1.0, -1.0] {
        let x = |from: f32, wide: f32| if k > 0.0 { from } else { -from - wide };
        b.cube([x(0.55, 3.9), 29.5, -6.75], [3.9, 0.95, 1.2], &bone(0.74)).spun([k * 0.55, 29.7, -6.5], [0.0, 0.0, k * -7.0]);
        b.cube([x(4.0, 1.25), 26.3, -6.1], [1.25, 4.0, 2.6], &bone(0.6));
        b.cube([x(2.0, 2.9), 25.6, -6.7], [2.9, 1.35, 1.6], &bone(0.7)).spun([k * 3.4, 26.2, -6.2], [0.0, 0.0, k * 9.0]);
        b.cube([x(5.0, 0.5), 25.2, -5.0], [0.5, 3.6, 2.4], &bone(0.5));
    }
    b.cube([-0.65, 27.6, -6.6], [1.3, 2.4, 1.2], &bone(0.7));
    // El hueco de la nariz y la mandíbula de arriba.
    cutout(b, [0.0, 0.0, -6.45], [0.0; 3], [[-2.6, 24.6], [2.6, 27.75]], 0.0, 0.9, GRAIN, move |[x, up], _| {
        let a = x.abs();
        let nose = up > 26.1 && a < 0.95 - (up - 26.1) * 0.5 && a > 0.13;
        let gap = up < 25.6 && (x * 1.05 + 0.5).rem_euclid(1.0) < 0.22;
        if a > 2.55 || (up > 26.7 && a > 1.6) { CLEAR } else if nose || gap { rgb(0x0A0807) } else { old(x, up, if up < 25.6 { 0.86 } else { 0.64 }) }
    });
    let b = m.bone("lexMandibula", "lexCabeza", [0.0, 26.8, -2.8]);
    b.rotates(own(1) * -17.0 + sin(life() * 80.0) * 0.8 - 1.0 - kick(0) * 6.0 - hit() * 5.0, "", "").moves("", own(1) * -0.7, "");
    cutout(b, [0.0, 0.0, -6.2], [0.0; 3], [[-3.3, 22.7], [3.3, 24.75]], 0.0, 1.2, GRAIN, move |[x, up], _| {
        let a = x.abs();
        let gap = up > 23.95 && a < 2.4 && (x * 1.05 + 0.5).rem_euclid(1.0) < 0.22;
        if a > 3.2 - (24.0 - up).max(0.0) * 0.9 || (a > 2.6 && up > 24.4) { CLEAR } else if gap { rgb(0x0A0807) } else { old(x + 9.0, up, if up > 23.95 && a < 2.4 { 0.84 } else { 0.58 }) }
    });
    for k in [1.0, -1.0] {
        b.cube([if k > 0.0 { 2.9 } else { -4.7 }, 23.3, -5.7], [1.8, 1.4, 2.2], &bone(0.52)).cube([if k > 0.0 { 4.3 } else { -5.15 }, 23.7, -5.0], [0.85, 2.7, 2.2], &bone(0.48));
    }
    for (k, side) in SIDES {
        // Dos brasas siempre; con la risa, llamas que se salen de las cuencas.
        let at = [k * 2.35, 28.0, -5.7];
        let b = m.bone(&format!("lexBrasa{side}"), "lexCabeza", at);
        b.scales(0.55 + own(0) * 0.55 + sin(life() * 130.0 + k * 40.0) * 0.06);
        b.block(at, [1.3, 1.3, 0.35], &brush(|s| if s.edge() { lit(0xE0421A) } else { lit(0xFFE08A) }));
        let b = m.bone(&format!("lexFuego{side}"), "lexCabeza", [at[0], 27.6, -6.3]);
        b.rotates(pace() * -20.0, "", M::N(k * -9.0));
        b.scales(grown(own(0) * (0.9 + sin(life() * 500.0 + k * 70.0) * 0.1)));
        flame(b, [at[0], 27.1, -6.4], 2.2, 4.4, EMBER, if k > 0.0 { 3 } else { 9 });
    }
    m
}

/// Auriculares: aros RGB que dan la vuelta. Suben el volumen y sueltan ondas.
pub fn phones() -> Model {
    let mut m = base("head-phones", 5.0);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.04, 0.14, 0.86, 0.96) * C.now()));
    // El golpe del bombo: dos por segundo, seco y con caída.
    m.before.push(C.set(1, exp(rest(life() * 2.1, 1.0) * -5.0)));
    loosely(&mut m, 0.25, [M::N(0.0), M::N(0.0), own(0) * sin(life() * 378.0) * 2.4], own(0) * own(1) * 0.3);
    let black = plate_metal(GEARBLACK, 0.4, 3);
    let b = of(&mut m, "lexCabeza");
    // La diadema, por fuera de un casco.
    let arch = curve(&[[-5.9, 29.4, 0.0], [-5.88, 31.4, 0.0], [-5.2, 33.0, 0.0], [-2.8, 33.75, 0.0], [0.0, 33.9, 0.0], [2.8, 33.75, 0.0], [5.2, 33.0, 0.0], [5.88, 31.4, 0.0], [5.9, 29.4, 0.0]], 14);
    limb(b, &arch, BACK, |_| [0.8, 2.3], |a| if a.v.abs() > 0.72 { GEARBLACK.at(0.78) } else { GEARBLACK.at(0.42 + daylight(a.spot.face)) });
    b.block([0.0, 33.3, 0.0], [5.6, 0.5, 1.9], &solid(GEARBLACK, 0.26, 7));
    let octagon = |x: f32, y: f32| x.abs().max(y.abs()).max((x.abs() + y.abs()) * 0.72);
    for (k, side) in SIDES {
        let at = [k * 5.95, 27.9, 0.0];
        let me = format!("lexCasco{side}");
        let b = m.bone(&me, "lexCabeza", at);
        b.scales(1.0 + own(1) * (0.018 + own(0) * 0.11));
        // Almohadilla, carcasa y tapa.
        for (x, r, thick, tone) in [(5.3, 2.5, 0.9, 0.24), (6.25, 2.9, 1.1, 0.46), (6.95, 2.1, 0.5, 0.3)] {
            cutout(b, [k * x, 27.9, 0.0], [0.0, 90.0, 0.0], [[-3.0, -3.0], [3.0, 3.0]], 0.0, thick, GRAIN, move |[x, y], _| {
                let d = octagon(x, y);
                if d > r { CLEAR } else if r - d < 0.4 { GEARBLACK.at(tone + 0.3) } else { GEARBLACK.at(tone + (chance((x * 4.0).floor() as i32, (y * 4.0).floor() as i32, 5) - 0.5) * 0.08) }
            });
        }
        b.block([k * 6.3, 31.2, 0.0], [1.1, 1.6, 1.5], &black);
        // El aro de colores: da una vuelta entera por ciclo de la textura.
        hoop(b, [k * 7.1, 27.9, 0.0], [0.0, 0.0, 2.45], [0.0, 2.45, 0.0], 12, [0.0, 1.0], [0.45, 0.5], move |a| {
            let [r, g, b, _] = hsv((a.t * 24.0).floor() / 24.0 - a.spot.time, 0.85, 1.0);
            [r, g, b, 2]
        });
        // Barras del ecualizador en la tapa.
        for i in 0..4 {
            let f = i as f32;
            let p = [k * 7.3, 26.9, (f - 1.5) * 0.72];
            let b = m.bone(&format!("lexBarra{side}{i}"), &me, p);
            let tall = 0.35 + abs(sin(life() * (330.0 + f * 71.0) + f * 50.0)) * (0.45 + own(0) * 0.75);
            b.motion.scale = [String::new(), tall.to_string(), String::new()];
            b.cube([p[0] - 0.12, p[1], p[2] - 0.25], [0.24, 1.9, 0.5], &brush(|s| { let [r, g, b, _] = hsv(0.5 + s.uv()[1] * 0.35 - s.time, 0.7, 1.0); [r, g, b, 2] }));
        }
        // Las ondas que suelta.
        for i in 0..3 {
            let x = rest(life() * 1.05 + i as f32 / 3.0, 1.0);
            let p = [k * 7.4, 27.9, 0.0];
            let b = m.bone(&format!("lexOnda{side}{i}"), "lexCabeza", p);
            b.moves(&x * (k * 5.6), "", "");
            b.scales(grown(own(0) * (0.35 + &x * 1.05) * min((1.0 - &x) * 4.0, 1.0)));
            hoop(b, p, [0.0, 0.0, 3.6], [0.0, 3.6, 0.0], 12, [0.0, 1.0], [0.3, 0.34], move |a| { let [r, g, b, _] = hsv(a.t + i as f32 * 0.33 - a.spot.time, 0.7, 1.0); [r, g, b, 2] });
        }
    }
    // El micrófono, a un lado de la boca.
    let b = of(&mut m, "lexCabeza");
    limb(b, &curve(&[[6.3, 26.3, -1.6], [6.2, 25.0, -4.0], [5.0, 24.6, -5.9], [3.3, 24.9, -6.4]], 6), UP, |_| [0.42; 2], |a| GEARBLACK.at(0.6 + daylight(a.spot.face)));
    b.block([2.9, 25.0, -6.4], [1.3, 0.95, 0.95], &solid(GEARBLACK, 0.3, 9)).block([3.7, 25.0, -6.95], [0.3, 0.3, 0.2], &plain(lit(0xFF3B30)));
    m
}

/// Gafas de aviador: en la frente; se las baja, enfoca y se las vuelve a subir.
pub fn goggles() -> Model {
    let mut m = base("head-goggles", 5.4);
    let c = C.turn();
    m.before.push(C.set(0, keys(&c, &[(0.04, 0.0), (0.15, 1.08), (0.19, 1.0), (0.82, 1.0), (0.93, 0.0)]) * C.now()));
    // El enfoque: adentro y afuera, a golpes.
    m.before.push(C.set(1, keys(&c, &[(0.24, 0.0), (0.31, 1.0), (0.42, 1.0), (0.47, 0.35), (0.55, 0.35), (0.61, 1.15), (0.74, 1.15), (0.8, 0.0)]) * C.now()));
    m.before.push(C.set(2, arc(&c, 0.18, 0.24, 0.78, 0.84) * C.now()));
    let brass = plate_metal(COPPER, 0.5, 3);
    let gold = plate_metal(OLDGOLD, 0.6, 5);
    loosely(&mut m, 0.15, [M::N(0.0), M::N(0.0), M::N(0.0)], M::N(0.0));
    let b = m.bone("lexGafas", "lexCabeza", [0.0, 30.4, 0.0]);
    b.moves("", own(0) * -2.75 + kick(0) * 0.4 - thump(0) * 0.35, "");
    let hide = brush(|s| {
        let stitch = s.face.side() && (s.y == 1 || s.y == s.h - 2) && s.x % 3 != 0;
        LEATHER.at(0.34 + daylight(s.face) + if stitch { 0.35 } else if s.y == 0 { 0.14 } else { 0.0 } + (chance(s.x / 2, s.y, 5) - 0.5) * 0.12)
    });
    b.cube([-5.08, 29.5, -5.08], [10.16, 1.9, 10.16], &hide);
    b.cube([-1.0, 30.0, -6.1], [2.0, 0.7, 0.7], &brass).cube([-0.4, 30.75, -6.0], [0.8, 0.5, 0.5], &gold);
    // La hebilla de atrás.
    b.cube([-1.0, 29.35, 4.95], [2.0, 2.2, 0.5], &gold).cube([-0.5, 29.9, 5.2], [1.0, 1.1, 0.4], &hide);
    let octagon = |x: f32, y: f32| x.abs().max(y.abs()).max((x.abs() + y.abs()) * 0.72);
    for (k, side) in SIDES {
        let at = [k * 2.45, 30.45, -5.5];
        let b = of(&mut m, "lexGafas");
        cutout(b, at, [0.0; 3], [[-2.25, -2.25], [2.25, 2.25]], 0.0, 1.3, GRAIN, move |[x, y], _| {
            let d = octagon(x, y);
            let rivet = d > 1.75 && ((x.atan2(y) * 1.273 + 0.5).rem_euclid(1.0) < 0.24);
            if d > 2.2 || d < 1.2 { CLEAR } else if rivet { OLDGOLD.at(0.85) } else { COPPER.at(0.36 + if y > 0.0 { 0.18 } else { 0.0 } + if d > 1.95 { 0.12 } else { 0.0 }) }
        });
        // El tubo de la lente, que sale y gira.
        let b = m.bone(&format!("lexLente{side}"), "lexGafas", at);
        b.moves("", "", own(1) * -1.5);
        b.rotates("", "", own(1) * (k * 135.0));
        cutout(b, at, [0.0; 3], [[-1.75, -1.75], [1.75, 1.75]], -0.35, 1.5, GRAIN, move |[x, y], _| {
            let d = octagon(x, y);
            if d > 1.6 { CLEAR } else if d > 1.2 { OLDGOLD.at(0.6 + if x * k > 0.0 { 0.2 } else { -0.12 }) } else {
                // Cristal ámbar con su reflejo en diagonal.
                let glare = (x - y).rem_euclid(3.4);
                if (0.3..0.8).contains(&glare) { rgb(0xFFE9B0) } else { FIRE.at(0.36 + (y + 1.2) * 0.14) }
            }
        });
        let b = m.bone(&format!("lexLuz{side}"), &format!("lexLente{side}"), at);
        b.scales(grown(own(2) * (0.94 + buzz(600.0, k * 40.0) * 0.06)));
        cutout(b, at, [0.0; 3], [[-1.25, -1.25], [1.25, 1.25]], -1.2, 0.16, GRAIN, move |[x, y], _| {
            let d = octagon(x, y);
            // Una mira en el cristal.
            if d > 1.2 { CLEAR } else if x.abs() < 0.13 || y.abs() < 0.13 { lit(0xFFFFFF) } else { FIRE.glow(0.9 - d * 0.34) }
        });
        // Engranaje a un lado, que gira con el enfoque.
        let p = [k * 5.45, 30.45, -2.6];
        let b = m.bone(&format!("lexRueda{side}"), "lexGafas", p);
        b.rotates(life() * 24.0 + own(1) * 260.0, "", "");
        cutout(b, p, [0.0, 90.0, 0.0], [[-1.5, -1.5], [1.5, 1.5]], 0.0, 0.5, GRAIN, |[x, y], _| {
            let d = x.hypot(y);
            let tooth = (y.atan2(x) * 1.273).rem_euclid(1.0) < 0.5;
            if d > if tooth { 1.45 } else { 1.05 } || d < 0.3 { CLEAR } else { OLDGOLD.at(0.5 + if d > 1.0 { 0.2 } else { 0.0 }) }
        });
    }
    m
}

/// Visor táctico: una línea de luz que va y viene, y una mira en el aire.
pub fn visor() -> Model {
    let mut m = base("head-visor", 5.4);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.05, 0.13, 0.86, 0.95) * C.now()));
    // La mira busca y se queda fija.
    m.before.push(C.set(1, keys(&c, &[(0.14, 0.0), (0.24, 1.0), (0.34, -0.8), (0.46, 0.5), (0.54, 0.0)])));
    m.before.push(C.set(2, keys(&c, &[(0.14, 0.0), (0.28, 0.6), (0.4, -0.5), (0.54, 0.0)])));
    m.before.push(C.set(3, arc(&c, 0.54, 0.58, 0.6, 0.66)));
    loosely(&mut m, 0.08, [M::N(0.0), M::N(0.0), M::N(0.0)], M::N(0.0));
    let shell = plate_metal(GEARBLACK, 0.42, 3);
    // El cristal: negro, con la línea encendida y un punto que la recorre.
    let screen = |u: f32, y: f32, time: f32| -> Rgba {
        let run = (u / 13.0 - time).rem_euclid(1.0);
        if !(0.0..=2.2).contains(&y) {
            CLEAR
        } else if !(0.3..=1.95).contains(&y) {
            GEARBLACK.at(0.76)
        } else if (y - 1.1).abs() < 0.26 {
            CYBER.glow(if run < 0.16 { 0.99 } else { 0.6 })
        } else if (y - 1.1).abs() < 0.52 && run < 0.16 {
            CYBER.glow(0.5)
        } else {
            // Rejilla casi apagada.
            if (u * 2.0).floor() as i32 % 3 == 0 { rgb(0x0A2A36) } else { rgb(0x07131A) }
        }
    };
    let b = of(&mut m, "lexCabeza");
    panel(b, [[-3.9, -5.9], [3.9, -5.9]], 26.7, 4.0, [0.0, 2.25], 0.6, GRAIN, move |[u, y], t| screen(u + 2.6, y, t));
    for k in [1.0, -1.0] {
        panel(b, [[k * 3.9, -5.9], [k * 5.4, -3.6]], 26.7, 4.0, [0.0, 2.25], 0.6, GRAIN, move |[u, y], t| screen(if k > 0.0 { 10.4 + u } else { 2.6 - u }, y, t));
        // Patillas y módulos.
        b.cube([if k > 0.0 { 5.05 } else { -5.65 }, 27.3, -3.8], [0.6, 1.2, 6.4], &shell);
        b.cube([if k > 0.0 { 5.2 } else { -6.5 }, 26.5, -2.4], [1.3, 2.9, 3.6], &shell);
        b.cube([if k > 0.0 { 6.5 } else { -6.65 }, 27.2, -1.7], [0.15, 0.4, 2.2], &brush(|s| if (s.time * 8.0) as i32 == s.x { lit(0xFFFFFF) } else { lit(0x0FB2D6) }));
    }
    b.cube([-5.12, 27.6, 1.0], [10.24, 0.8, 4.2], &shell);
    // La aleta de un lado, que se despliega.
    let b = m.bone("lexAleta", "lexCabeza", [6.0, 29.2, 0.6]);
    b.rotates(own(0) * 26.0 + kick(1) * 6.0, "", "");
    cutout(b, [6.0, 29.0, 0.6], [0.0, 90.0, 0.0], [[-3.4, 0.0], [1.2, 3.6]], 0.0, 0.5, GRAIN, |[x, y], _| {
        // Se afila hacia arriba y hacia atrás.
        let (front, back) = (1.1 - y * 1.0, -0.6 - y * 0.75);
        if x > front || x < back { CLEAR } else if front - x < 0.4 { CYBER.glow(0.62) } else { GEARBLACK.at(0.5 + y * 0.05) }
    });
    b.block([6.0, 29.4, 0.9], [0.9, 0.8, 1.6], &shell);
    // La mira en el aire.
    let at = [2.2, 28.0, -9.4];
    let b = m.bone("lexMira", "lexCabeza", at);
    b.moves(own(1) * 2.6, own(2) * 1.8, "");
    b.scales(grown(own(0) * (1.0 - own(3) * 0.28)));
    let line = plain(lit(0x35E4FF));
    for (x, y, w, h) in [(1.5, 0.0, 1.3, 0.22), (-1.5, 0.0, 1.3, 0.22), (0.0, 1.5, 0.22, 1.3), (0.0, -1.5, 0.22, 1.3), (0.0, 0.0, 0.4, 0.4)] {
        b.block(plus(at, [x, y, 0.0]), [w, h, 0.12], &if w == h { plain(lit(0xFF4A3A)) } else { line.clone() });
    }
    let b = m.bone("lexGiro", "lexMira", at);
    b.rotates("", "", life() * 70.0 + own(3) * 90.0);
    for i in 0..3 {
        let f = i as f32 / 3.0;
        hoop(b, at, [2.9, 0.0, 0.0], [0.0, 2.9, 0.0], 5, [f, f + 0.24], [0.14, 0.26], |_| lit(0x35E4FF));
    }
    let b = m.bone("lexGiroDos", "lexMira", at);
    b.rotates("", "", life() * -48.0);
    for i in 0..4 {
        let f = i as f32 / 4.0;
        hoop(b, at, [3.7, 0.0, 0.0], [0.0, 3.7, 0.0], 3, [f, f + 0.09], [0.14, 0.4], |_| lit(0x9AF6FF));
    }
    // Datos que van saliendo a un lado.
    for i in 0..4 {
        let f = i as f32;
        let p = [-4.0, 29.4 - f * 0.75, -8.0];
        let b = m.bone(&format!("lexDato{i}"), "lexCabeza", p);
        b.motion.scale = [grown(own(0) * (0.55 + abs(sin(life() * (90.0 + f * 37.0) + f * 60.0)) * 0.45)).to_string(), grown(own(0)).to_string(), String::new()];
        b.cube([p[0] - 2.4, p[1], p[2]], [2.4, 0.32, 0.12], &plain(lit([0x35E4FF, 0x9AF6FF][i % 2])));
    }
    glint(&mut m, "lexDestello", "lexMira", plus(at, [0.0, 0.0, -0.3]), 3.2, 0x9AF6FF, own(3) * C.now());
    m
}
