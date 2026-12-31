//! Máscaras y aparatos.

use super::hats::loosely;
use super::helms::glint;
use super::*;

const GEARBLACK: Ramp = Ramp([0x0A0A0D, 0x15151A, 0x212129, 0x32323D, 0x4B4B5A, 0x7C7C92]);
const CYBER: Ramp = Ramp([0x04384A, 0x08708E, 0x0FB2D6, 0x35E4FF, 0x9AF6FF, 0xFFFFFF]);

/// Los ojos que se encienden: del borde al centro, cada vez más claros.
pub(super) fn ember_eye(b: &mut Bone, at: V3, k: f32, size: [f32; 2], slant: f32, r: Ramp) {
    let [wide, tall] = size;
    cutout(b, at, [0.0; 3], [[-wide, -tall - slant.abs()], [wide, tall + slant.abs()]], 0.0, 0.22, GRAIN, move |[x, y], _| {
        let x1 = x / wide;
        let y = y - x1 * k * slant;
        let h = tall * (1.0 - x1 * x1);
        if y.abs() > h { CLEAR } else { r.glow(0.99 - x1.abs() * 0.55 - (y / tall).abs() * 0.12) }
    });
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
    let arch = curve(&[[-5.45, 29.4, 0.0], [-5.42, 31.4, 0.0], [-4.9, 32.9, 0.0], [-2.8, 33.5, 0.0], [0.0, 33.62, 0.0], [2.8, 33.5, 0.0], [4.9, 32.9, 0.0], [5.42, 31.4, 0.0], [5.45, 29.4, 0.0]], 14);
    limb(b, &arch, BACK, |_| [0.55, 1.9], |a| if a.v.abs() > 0.72 { GEARBLACK.at(0.78) } else { GEARBLACK.at(0.42 + daylight(a.spot.face)) });
    b.block([0.0, 33.15, 0.0], [5.4, 0.4, 1.6], &solid(GEARBLACK, 0.26, 7));
    let octagon = |x: f32, y: f32| x.abs().max(y.abs()).max((x.abs() + y.abs()) * 0.72);
    for (k, side) in SIDES {
        let at = [k * 5.5, 27.9, 0.0];
        let me = format!("lexCasco{side}");
        let b = m.bone(&me, "lexCabeza", at);
        b.scales(1.0 + own(1) * (0.018 + own(0) * 0.11));
        // Almohadilla, carcasa y tapa.
        for (x, r, thick, tone) in [(5.2, 2.4, 0.5, 0.24), (5.66, 2.75, 0.6, 0.46), (6.06, 2.0, 0.3, 0.3)] {
            cutout(b, [k * x, 27.9, 0.0], [0.0, 90.0, 0.0], [[-3.0, -3.0], [3.0, 3.0]], 0.0, thick, GRAIN, move |[x, y], _| {
                let d = octagon(x, y);
                if d > r { CLEAR } else if r - d < 0.4 { GEARBLACK.at(tone + 0.3) } else { GEARBLACK.at(tone + (chance((x * 4.0).floor() as i32, (y * 4.0).floor() as i32, 5) - 0.5) * 0.08) }
            });
        }
        b.block([k * 5.62, 31.1, 0.0], [0.62, 1.5, 1.4], &black);
        // El aro de colores: da una vuelta entera por ciclo de la textura.
        hoop(b, [k * 6.02, 27.9, 0.0], [0.0, 0.0, 2.36], [0.0, 2.36, 0.0], 14, [0.0, 1.0], [0.3, 0.36], move |a| {
            let [r, g, b, _] = hsv((a.t * 24.0).floor() / 24.0 - a.spot.time, 0.85, 1.0);
            [r, g, b, 2]
        });
        // Barras del ecualizador en la tapa.
        for i in 0..4 {
            let f = i as f32;
            let p = [k * 6.24, 26.9, (f - 1.5) * 0.72];
            let b = m.bone(&format!("lexBarra{side}{i}"), &me, p);
            let tall = 0.35 + abs(sin(life() * (330.0 + f * 71.0) + f * 50.0)) * (0.45 + own(0) * 0.75);
            b.motion.scale = [String::new(), tall.to_string(), String::new()];
            b.cube([p[0] - 0.12, p[1], p[2] - 0.25], [0.24, 1.9, 0.5], &brush(|s| { let [r, g, b, _] = hsv(0.5 + s.uv()[1] * 0.35 - s.time, 0.7, 1.0); [r, g, b, 2] }));
        }
        // Las ondas que suelta.
        for i in 0..3 {
            let x = rest(life() * 1.05 + i as f32 / 3.0, 1.0);
            let p = [k * 6.4, 27.9, 0.0];
            let b = m.bone(&format!("lexOnda{side}{i}"), "lexCabeza", p);
            b.moves(&x * (k * 5.6), "", "");
            b.scales(grown(own(0) * (0.35 + &x * 1.05) * min((1.0 - &x) * 4.0, 1.0)));
            hoop(b, p, [0.0, 0.0, 3.3], [0.0, 3.3, 0.0], 14, [0.0, 1.0], [0.2, 0.24], move |a| { let [r, g, b, _] = hsv(a.t + i as f32 * 0.33 - a.spot.time, 0.7, 1.0); [r, g, b, 2] });
        }
    }
    // El micrófono, a un lado de la boca.
    let b = of(&mut m, "lexCabeza");
    limb(b, &curve(&[[5.7, 26.3, -1.6], [5.6, 25.0, -4.0], [4.6, 24.6, -5.5], [3.1, 24.9, -5.8]], 6), UP, |_| [0.32; 2], |a| GEARBLACK.at(0.6 + daylight(a.spot.face)));
    b.block([2.7, 25.0, -5.8], [1.1, 0.75, 0.75], &solid(GEARBLACK, 0.3, 9)).block([3.4, 25.0, -6.22], [0.26, 0.26, 0.14], &plain(lit(0xFF3B30)));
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
    b.moves("", own(0) * (super::fit::sight() - 2.75) + kick(0) * 0.4 - thump(0) * 0.35, "");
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
        let at = [k * 2.45, 30.45, -5.3];
        let b = of(&mut m, "lexGafas");
        cutout(b, at, [0.0; 3], [[-2.25, -2.25], [2.25, 2.25]], 0.0, 0.8, GRAIN, move |[x, y], _| {
            let d = octagon(x, y);
            let rivet = d > 1.75 && ((x.atan2(y) * 1.273 + 0.5).rem_euclid(1.0) < 0.24);
            if d > 2.2 || d < 1.2 { CLEAR } else if rivet { OLDGOLD.at(0.85) } else { COPPER.at(0.36 + if y > 0.0 { 0.18 } else { 0.0 } + if d > 1.95 { 0.12 } else { 0.0 }) }
        });
        // El tubo de la lente, que sale y gira.
        let b = m.bone(&format!("lexLente{side}"), "lexGafas", at);
        b.moves("", "", own(1) * -1.2);
        b.rotates("", "", own(1) * (k * 135.0));
        cutout(b, at, [0.0; 3], [[-1.75, -1.75], [1.75, 1.75]], -0.3, 0.9, GRAIN, move |[x, y], _| {
            let d = octagon(x, y);
            if d > 1.6 { CLEAR } else if d > 1.2 { OLDGOLD.at(0.6 + if x * k > 0.0 { 0.2 } else { -0.12 }) } else {
                // Cristal ámbar con su reflejo en diagonal.
                let glare = (x - y).rem_euclid(3.4);
                if (0.3..0.8).contains(&glare) { rgb(0xFFE9B0) } else { FIRE.at(0.36 + (y + 1.2) * 0.14) }
            }
        });
        let b = m.bone(&format!("lexLuz{side}"), &format!("lexLente{side}"), at);
        b.scales(grown(own(2) * (0.94 + buzz(600.0, k * 40.0) * 0.06)));
        cutout(b, at, [0.0; 3], [[-1.25, -1.25], [1.25, 1.25]], -0.84, 0.16, GRAIN, move |[x, y], _| {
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
    of(&mut m, "lexAjuste").moves("", super::fit::sight(), "");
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
    panel(b, [[-3.9, -5.45], [3.9, -5.45]], 26.7, 4.0, [0.0, 2.25], 0.4, GRAIN, move |[u, y], t| screen(u + 2.6, y, t));
    for k in [1.0, -1.0] {
        panel(b, [[k * 3.9, -5.45], [k * 5.2, -3.6]], 26.7, 4.0, [0.0, 2.25], 0.4, GRAIN, move |[u, y], t| screen(if k > 0.0 { 10.4 + u } else { 2.6 - u }, y, t));
        // Patillas y módulos.
        b.cube([if k > 0.0 { 5.02 } else { -5.42 }, 27.3, -3.8], [0.4, 1.1, 6.4], &shell);
        b.cube([if k > 0.0 { 5.1 } else { -5.8 }, 26.7, -2.2], [0.7, 2.4, 3.2], &shell);
        b.cube([if k > 0.0 { 5.8 } else { -5.92 }, 27.3, -1.7], [0.12, 0.4, 2.2], &brush(|s| if (s.time * 8.0) as i32 == s.x { lit(0xFFFFFF) } else { lit(0x0FB2D6) }));
    }
    b.cube([-5.12, 27.6, 1.0], [10.24, 0.8, 4.2], &shell);
    // La aleta de un lado, que se despliega.
    let b = m.bone("lexAleta", "lexCabeza", [5.5, 29.0, 0.6]);
    b.rotates(own(0) * 26.0 + kick(1) * 6.0, "", "");
    cutout(b, [5.5, 28.8, 0.6], [0.0, 90.0, 0.0], [[-3.2, 0.0], [1.2, 3.2]], 0.0, 0.3, GRAIN, |[x, y], _| {
        // Se afila hacia arriba y hacia atrás.
        let (front, back) = (1.1 - y * 1.0, -0.6 - y * 0.75);
        if x > front || x < back { CLEAR } else if front - x < 0.4 { CYBER.glow(0.62) } else { GEARBLACK.at(0.5 + y * 0.05) }
    });
    b.block([5.5, 29.2, 0.9], [0.6, 0.7, 1.4], &shell);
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
