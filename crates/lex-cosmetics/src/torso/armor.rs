//! Lo que va pegado al pecho y a la cintura: el reactor, el esqueleto con su corazón y el
//! cinturón que transforma.

use super::cut::*;
use super::*;
use crate::craft::{P2, inside, near};

const PLATE: Ramp = Ramp([0x0D0F14, 0x1A1D26, 0x2B303D, 0x434B5E, 0x6B768E, 0xAEBBD2]);
const ION: Ramp = Ramp([0x053A5E, 0x0878B0, 0x12B4F0, 0x52DCFF, 0xB0F4FF, 0xFFFFFF]);
const GORE: Ramp = Ramp([0x2A0206, 0x5A0610, 0x92101A, 0xCC2026, 0xF24A42, 0xFFA898]);
const CORE: Ramp = Ramp([0x0A4A14, 0x12902A, 0x26D84A, 0x7CFF7A, 0xD2FFB8, 0xFFFFFF]);

// --- reactor ---

/// Reactor: el corazón de luz en el pecho y nada más. Fino y quieto: lo único que hace es
/// alumbrar, un poco más y un poco menos, como si respirara.
pub fn reactor() -> Model {
    let mut m = still();
    let o = [0.0, 19.8, -2.3];
    let b = m.bone("lexReactor", "lexTorso", o);
    b.moves("", "", armored() * -0.95);
    // El aro de metal, con sus muescas.
    hoop(b, o, [1.82, 0.0, 0.0], [0.0, 1.82, 0.0], 24, [0.0, 1.0], [0.62, 0.34], |a| {
        let notch = (a.t * 12.0 + 0.5).fract();
        if a.spot.face == Face::North { return STEEL.at(0.3); }
        STEEL.at(0.62 + daylight(a.spot.face) + if notch < 0.12 { -0.4 } else { (a.t * TAU * 2.0).sin() * 0.14 })
    });
    sheet(b, plus(o, [0.0, 0.0, -0.2]), [0.0; 3], [1.76, 1.76], 0.1, |[x, y], time| {
        let (r, turn) = (x.hypot(y), (y.atan2(x) / TAU).rem_euclid(1.0));
        let breath = (time * TAU).sin() * 0.07;
        let part = (turn * 10.0 + 0.5).rem_euclid(1.0);
        if r > 1.74 {
            CLEAR
        } else if r > 1.56 {
            PLATE.at(0.3)
        } else if r > 0.98 {
            // Diez bobinas: la luz entre vueltas de cobre.
            if (part - 0.5).abs() > 0.38 {
                COPPER.at(if (r * 9.0).rem_euclid(1.0) < 0.4 { 0.3 } else { 0.66 })
            } else if r > 1.48 || r < 1.06 || (part - 0.5).abs() > 0.33 {
                ION.glow(0.34)
            } else {
                ION.glow(0.76 + breath + (1.0 - (r - 1.27).abs() * 5.0) * 0.14)
            }
        } else if r > 0.8 {
            PLATE.at(if (turn * 20.0).rem_euclid(1.0) < 0.4 { 0.62 } else { 0.24 })
        } else {
            // El centro, con tres puntales finos.
            let arm = (turn * 3.0 + 0.25).rem_euclid(1.0) - 0.5;
            if r > 0.34 && (arm * r * TAU / 3.0).abs() < 0.07 { ION.glow(0.4) } else { ION.glow(1.0 + breath - r * 0.24) }
        }
    });
    m
}

// --- esqueleto ---

/// Un hueso pintado: claro en medio y oscuro en el borde.
fn bony(far: f32, half: f32) -> Option<Rgba> {
    let t = far / half;
    (t < 1.0).then(|| PALE.at(if t > 0.72 { 0.36 } else { 0.92 - t * 0.3 }))
}
/// Las costillas de delante, con el esternón y las clavículas. `None`: se ve lo de dentro.
fn cage(u: f32, y: f32) -> Option<Rgba> {
    let a = u.abs();
    // El esternón acaba en punta.
    if a < 0.46 - (17.3 - y).max(0.0) * 0.4 && (16.4..22.9).contains(&y) {
        return Some(PALE.at(if a > 0.32 { 0.5 } else { 0.9 - if (y * 1.45).rem_euclid(1.0) < 0.2 { 0.34 } else { 0.0 } }));
    }
    if let Some(c) = bony(near(&[[0.5, 22.9], [2.4, 23.0], [4.5, 23.7]], [a, y]).0, 0.34) {
        return Some(c);
    }
    (0..6).find_map(|i| {
        let h = 21.9 - i as f32 * 1.3;
        // Las dos últimas no llegan al esternón.
        let from = if i > 3 { 1.2 + (i - 4) as f32 * 0.8 } else { 0.4 };
        bony(near(&[[from, h - 0.12], [2.3, h + 0.16], [3.7, h - 0.34], [4.6, h - 1.0]], [a, y]).0, 0.27)
    })
}
/// Un hueso largo, con sus cabezas: `mid`, por dónde va; `half`, su medio ancho.
fn shaft(u: f32, y: f32, [low, high]: P2, half: f32) -> Option<Rgba> {
    let end = (y - low).min(high - y);
    if end < 0.0 {
        return None;
    }
    let wide = half + (1.0 - end / 0.9).max(0.0) * half * 0.8;
    bony(u.abs(), wide)
}
/// Esqueleto y corazón: un traje negro con los huesos por fuera; detrás de las costillas,
/// el corazón late.
pub fn ribs() -> Model {
    let c = Cut { cuff: 11.92, legs: Some(-0.05), ..SLIM };
    let mut m = sew(c, |d| {
        let ([u, y], a) = (d.p(), d.u.abs());
        let suit = || d.cloth(INK, 0.3);
        let bone = match d.on {
            On::Front => {
                // El hueco del pecho, más oscuro y rojizo hacia el corazón.
                if y > 14.4 && y < 22.6 && a < 4.0 - (18.4 - y).max(0.0) * 0.5 {
                    let near_ = (u - 0.6).hypot(y - 19.2);
                    return if near_ < 3.0 && chance(d.s.x, d.s.y, 5) > near_ / 3.2 { GORE.glow(0.16) } else { INK.at(0.04) };
                }
                const HIP: [P2; 8] = [[0.4, 12.0], [0.7, 12.9], [2.0, 13.9], [3.7, 13.7], [3.7, 12.9], [2.5, 12.6], [1.7, 11.8], [0.4, 11.8]];
                if inside(&HIP, [a, y]) { Some(PALE.at(if near(&HIP, [a, y]).0 < 0.16 { 0.4 } else { 0.82 })) } else if y < 16.4 && y > 12.6 { bony(a, if (y * 1.2).rem_euclid(1.0) < 0.26 { 0.2 } else { 0.42 }) } else { None }
            }
            On::Back => {
                const BLADE: [P2; 9] = [[1.4, 21.3], [1.8, 22.4], [3.0, 22.9], [4.2, 22.95], [4.3, 22.3], [3.6, 21.5], [3.2, 20.0], [2.5, 18.8], [1.8, 19.7]];
                // El espinazo del omóplato, que sale en diagonal hacia el hombro.
                const RIDGE: [P2; 2] = [[1.6, 21.5], [4.2, 22.6]];
                const HIP: [P2; 7] = [[0.0, 11.8], [0.0, 13.0], [1.4, 13.2], [2.6, 14.0], [3.7, 13.6], [3.2, 12.4], [1.6, 11.8]];
                let spine = bony(a, if (y * 1.05).rem_euclid(1.0) < 0.26 { 0.18 } else if (y * 1.05).rem_euclid(1.0) < 0.56 { 0.86 } else { 0.42 });
                if spine.is_some() {
                    spine
                } else if inside(&BLADE, [a, y]) || inside(&HIP, [a, y]) {
                    let ridge = near(&RIDGE, [a, y]).0;
                    Some(PALE.at(if near(&BLADE, [a, y]).0.min(near(&HIP, [a, y]).0) < 0.16 { 0.4 } else if ridge < 0.18 { 0.95 } else if ridge < 0.4 && y < 23.0 && y > 18.0 { 0.5 } else { 0.76 }))
                } else {
                    (0..7).find_map(|i| {
                        let h = 22.7 - i as f32 * 1.3;
                        bony(near(&[[0.5, h], [2.6, h - 0.1], [4.6, h - 0.7]], [a, y]).0, 0.3)
                    })
                }
            }
            On::Side(_) => (0..6).find_map(|i| {
                // De la espalda al pecho, bajando.
                let h = 21.9 - i as f32 * 1.3;
                let back = if d.on == On::Side(1.0) { u } else { -u };
                bony((y - (h - 0.55 + back * 0.19)).abs(), 0.33)
            }),
            On::Sleeve(_) => {
                if y < 13.5 {
                    // La mano: cuatro dedos.
                    let x = (u * 1.05 + 2.0).rem_euclid(1.0) - 0.5;
                    if a < 1.9 && !(12.75..12.9).contains(&y) { bony(x.abs(), 0.3) } else { None }
                } else {
                    shaft(u, y, [18.5, 23.6], 0.46).or_else(|| shaft(a - 0.58, y, [13.7, 18.2], 0.27))
                }
            }
            On::Leg(_) => {
                if y < 1.1 {
                    let x = (u * 1.05 + 2.0).rem_euclid(1.0) - 0.5;
                    if a < 1.8 { bony(x.abs(), 0.32) } else { None }
                } else if (u.hypot(y - 6.4)) < 0.86 {
                    bony(u.hypot(y - 6.4), 0.86)
                } else {
                    shaft(u, y, [7.0, 11.9], 0.48).or_else(|| shaft(u - 0.25, y, [1.3, 5.7], 0.36)).or_else(|| shaft(u + 0.95, y, [1.5, 5.2], 0.2))
                }
            }
        };
        bone.unwrap_or_else(suit)
    });
    // El corazón, y por delante las costillas.
    let o = [1.0, 19.2, -c.half[1] - 0.1];
    let b = m.bone("lexCorazon", "lexPrenda", o);
    let wave = |from: f32| max(sin(life() * 390.0 + from), 0.0);
    let beat = wave(0.0) * wave(0.0) * wave(50.0);
    b.motion.scale = [(0.9 + &beat * 0.24).to_string(), (0.9 + &beat * 0.24).to_string(), "1".into()];
    sheet(b, o, [0.0, 0.0, -10.0], [2.0, 2.6], 0.04, |[x, y], _| {
        let (x, y) = (x / 1.4, y / 1.4);
        const BODY: [P2; 11] = [[-1.05, 0.45], [-0.8, 0.95], [-0.2, 0.85], [0.1, 0.98], [0.75, 0.9], [1.1, 0.35], [0.98, -0.35], [0.5, -1.05], [0.05, -1.45], [-0.5, -0.95], [-0.98, -0.25]];
        let p = [x, y];
        let tube = near(&[[-0.25, 0.8], [-0.25, 1.5], [0.2, 1.72], [0.62, 1.3], [0.62, 0.8]], p).0;
        let vein = near(&[[0.1, 0.9], [0.0, 0.1], [0.35, -0.5]], p).0.min(near(&[[0.0, 0.1], [-0.5, -0.3]], p).0).min(near(&[[0.1, 0.3], [0.65, 0.1]], p).0);
        if inside(&BODY, p) {
            let rim = near(&BODY, p).0;
            GORE.glow(if vein < 0.09 { 1.0 } else if rim < 0.14 { 0.5 } else { 0.72 + (y - x) * 0.1 })
        } else if tube < 0.24 {
            GORE.glow(if tube < 0.12 { 0.7 } else { 0.4 })
        } else {
            CLEAR
        }
    });
    let z = -c.half[1] - 0.24;
    let b = m.bone("lexCostillas", "lexPrenda", [0.0, 19.0, z]);
    sheet(b, [0.0, 18.8, z], [0.0; 3], [4.42, 5.2], 0.04, |[x, y], _| cage(x, y + 18.8).unwrap_or(CLEAR));
    m
}

// --- cinturón ---

/// Cinturón de transformación: una turbina en la hebilla, cápsulas y su tarjetero, todo
/// plano. A ratos la turbina coge velocidad y dos aros de luz te recorren hacia arriba y
/// hacia abajo.
pub fn belt() -> Model {
    let mut m = base("torso-belt", 6.8);
    let c = C.turn();
    // 0: a toda marcha; 1: lo girado; 2: los aros; 3: se abre.
    m.before.push(C.set(0, arc(&c, 0.08, 0.3, 0.66, 0.88) * C.now()));
    m.before.push(C.set(1, rise(&c, 0.06, 0.94) * 4320.0 + life() * 80.0));
    m.before.push(C.set(2, clamp((&c - 0.32) * 3.6, 0.0, 1.0) * C.now()));
    m.before.push(C.set(3, arc(&c, 0.04, 0.12, 0.86, 0.96) * C.now()));
    let steel = plate_metal(STEEL, 0.6, 3);
    let dark = plate_metal(PLATE, 0.46, 5);
    let b = m.bone("lexCinto", "lexTorso", [0.0, 12.9, 0.0]);
    b.motion.scale = [over(4.5, 5.2), "1".into(), over(2.5, 3.3)];
    b.cube([-4.45, 12.15, -2.45], [8.9, 1.5, 4.9], &brush(|s| {
        let rib = s.face.side() && (s.x / 2) % 4 == 0;
        PLATE.at(if s.y == 0 || s.y == s.h - 1 { 0.62 } else if rib { 0.16 } else { 0.4 } + daylight(s.face))
    }));
    // La hebilla: carcasa, aro de colores y la turbina detrás del cristal.
    let o = [0.0, 12.9, -2.62];
    b.block(o, [4.7, 2.3, 0.5], &dark).block(plus(o, [0.0, 0.0, -0.02]), [3.3, 3.8, 0.5], &steel);
    hoop(b, plus(o, [0.0, 0.0, -0.34]), [1.62, 0.0, 0.0], [0.0, 1.62, 0.0], 16, [0.0, 1.0], [0.42, 0.3], |a| STEEL.at(0.7 + daylight(a.spot.face) + if (a.t * 8.0).fract() < 0.14 { -0.4 } else { 0.0 }));
    sheet(b, plus(o, [0.0, 0.0, -0.3]), [0.0; 3], [1.6, 1.6], 0.06, |[x, y], _| {
        let r = x.hypot(y);
        if r > 1.56 { CLEAR } else if r > 1.26 { [GORE, CORE, ION][((y.atan2(x) / TAU + 0.5) * 6.0) as usize % 3].glow(0.66) } else { PLATE.at(0.06) }
    });
    let hub = plus(o, [0.0, 0.0, -0.42]);
    let b = m.bone("lexTurbina", "lexCinto", hub);
    b.rotates("", "", own(1));
    sheet(b, hub, [0.0; 3], [1.2, 1.2], 0.04, |[x, y], _| {
        // Seis aspas curvas.
        let r = x.hypot(y);
        let t = ((y.atan2(x) / TAU - r * 0.09) * 6.0).rem_euclid(1.0);
        if r > 1.18 || (r > 0.32 && t > 0.62) { CLEAR } else if r < 0.32 { rgb(0xFFF0E0) } else { STEEL.at(if t < 0.16 { 0.98 } else { 0.72 - t * 0.4 }) }
    });
    // Las tapas de la hebilla, que se corren a los lados, y una cápsula a cada uno.
    for (k, side) in SIDES {
        let p = plus(o, [k * 2.0, 0.0, -0.2]);
        let b = m.bone(&format!("lexTapa{side}"), "lexCinto", p);
        b.moves(own(3) * (0.5 * k), "", "");
        b.block(p, [0.7, 1.9, 0.36], &steel).block(plus(p, [0.0, 0.0, -0.2]), [0.26, 1.2, 0.06], &lamp(0xB01018, 0xFF6A58));
        let b = of(&mut m, "lexCinto");
        b.block(at(k, 3.3, 12.9, -2.6), [0.72, 1.8, 0.44], &steel).block(at(k, 3.3, 12.9, -2.84), [0.36, 1.0, 0.06], &lamp(if k > 0.0 { 0x178A30 } else { 0x0878B0 }, 0xE8FFF0));
    }
    let b = of(&mut m, "lexCinto");
    b.block([4.66, 12.6, 0.2], [0.5, 2.8, 2.4], &dark).block([4.94, 12.8, 0.2], [0.08, 1.8, 1.3], &lamp(0x8A0A10, 0xFF4438));
    glint(&mut m, "lexBrillo", "lexCinto", plus(o, [0.0, 0.0, -0.7]), 5.6, 0xD2FFB8, own(0) * (0.75 + buzz(900.0, 0.0) * 0.06));
    // Los aros que te recorren.
    for (n, (from, far)) in [(12.9f32, 20.6f32), (12.9, -12.0)].into_iter().enumerate() {
        let p = [0.0, from, 0.0];
        let b = m.bone(&format!("lexAro{n}x"), "lexTorso", p);
        let x = own(2);
        b.moves("", &x * far, "").rotates("", life() * 210.0, "").scales(grown(min(&x * 9.0, 1.0) * min((1.0 - &x) * 7.0, 1.0)));
        hoop(b, p, [8.6, 0.0, 0.0], [0.0, 0.0, 8.6], 20, [0.0, 1.0], [0.6, 0.12], |a| {
            let cell = (a.t * 42.0).fract();
            if a.v.abs() > 0.6 { CORE.glow(0.98) } else if cell < 0.5 { CORE.glow(0.6) } else { CLEAR }
        });
    }
    m
}
