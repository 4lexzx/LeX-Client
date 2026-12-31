//! Ropa de cuento y de aventura: el samurái, la túnica del yin y el yang, el abrigo del lobo,
//! el pirata, el mago, el astronauta, el táctico, el caballero, el científico loco y el
//! abrigo de nubes. Tan fina como la de calle.

use super::cut::*;
use super::emblems as art;
use super::*;
use crate::craft::{self, P2, inside};

const LINEN: Ramp = Ramp([0x858B9E, 0xACB2C3, 0xCED3DF, 0xE6E9F0, 0xF6F7FB, 0xFFFFFF]);
const JET: Ramp = Ramp([0x050507, 0x0C0C11, 0x16161D, 0x23232D, 0x3A3A49, 0x76768E]);
const INDIGO: Ramp = Ramp([0x05070F, 0x0B1020, 0x131A33, 0x1F294C, 0x33406C, 0x6C7DB0]);
const SLATE: Ramp = Ramp([0x090B10, 0x131720, 0x202632, 0x323A49, 0x4F596D, 0x8C98AE]);
const PELT: Ramp = Ramp([0x23262E, 0x3E434F, 0x5F6675, 0x858D9E, 0xB1B9C7, 0xE8ECF3]);
const WINE: Ramp = Ramp([0x14030A, 0x2E0812, 0x4F0E1E, 0x741A2D, 0x9B2E42, 0xD0727F]);
const MIDNIGHT: Ramp = Ramp([0x080620, 0x120D3A, 0x1F1759, 0x31257F, 0x4E3FAA, 0x9284E2]);
const STARS: Ramp = Ramp([0x5A4310, 0xA27A1E, 0xE8BC42, 0xFFE58A, 0xFFF6CC, 0xFFFFFF]);
const GREY: Ramp = Ramp([0x15181E, 0x2A2F39, 0x454C5A, 0x666F80, 0x919BAD, 0xCCD3DF]);
const ROYAL: Ramp = Ramp([0x050B22, 0x0B1842, 0x13296C, 0x1F3F9A, 0x3A64CC, 0x8CADF0]);
const ACID: Ramp = Ramp([0x1E3A00, 0x3E7400, 0x6CB800, 0xB8FF2A, 0xDCFF86, 0xF8FFE0]);
const CLOAK: Ramp = Ramp([0x050409, 0x0C0A12, 0x15111D, 0x211B2D, 0x362D48, 0x6A5C8A]);
const KHAKI: Ramp = Ramp([0x0C0E0A, 0x191D14, 0x2B3122, 0x424A33, 0x626B4B, 0x9BA57C]);

/// Cordoncillo de oro.
fn braid(u: f32, y: f32, t: f32) -> Rgba {
    OLDGOLD.at(t + if ((u + y) * 3.0).rem_euclid(1.0) < 0.4 { 0.14 } else { -0.1 })
}
/// Pelo que cae desde arriba hasta `low`, en mechones. `None` donde ya no llega.
fn pelt(u: f32, y: f32, low: f32, seed: i32) -> Option<Rgba> {
    let (n, t) = ((u / 0.84).floor() as i32, (u / 0.84).rem_euclid(1.0));
    let edge = low + (t - 0.3 - chance(n, seed, 4) * 0.4).abs() * 1.5 + chance(n, seed, 3) * 0.8;
    let strand = chance((u * 6.0).floor() as i32, ((y + chance((u * 6.0).floor() as i32, seed, 5) * 3.0) * 0.8).floor() as i32, 7) - 0.5;
    (y > edge).then(|| PELT.at(0.46 + strand * 0.34 + (1.0 - (y - edge) / 0.9).clamp(0.0, 1.0) * 0.3))
}

// --- samurái ---

/// Láminas cosidas con cordones, de arriba abajo: el color de los cordones se va
/// oscureciendo.
fn laced(u: f32, y: f32, top: f32) -> Rgba {
    let (row, t) = (((top - y) / 1.15).floor(), ((top - y) / 1.15).rem_euclid(1.0));
    let cord = (u * 2.0 + 0.25).rem_euclid(1.0) < 0.66;
    if t > 0.84 {
        LACQUER.at(0.7)
    } else if t > 0.68 {
        LACQUER.at(0.24)
    } else if cord {
        SILK.at(0.72 - row * 0.045 - if (y * 6.0).rem_euclid(2.0) < 1.0 { 0.12 } else { 0.0 })
    } else {
        LACQUER.at(0.12)
    }
}
/// Un blasón redondo de oro.
fn crest([x, y]: P2, r: f32) -> Option<Rgba> {
    let far = x.hypot(y) / r;
    if far > 1.0 { None } else if far > 0.8 { Some(OLDGOLD.at(0.8 + (y - x) / r * 0.14)) } else if tomoe(x / r * 1.5, y / r * 1.5) { Some(OLDGOLD.at(0.9)) } else { Some(SILK.at(0.26)) }
}
/// Armadura de samurái: láminas lacadas y cordones rojos, ceñida al cuerpo, con su blasón a
/// la espalda, mangas de malla y faldones hasta la rodilla.
pub fn samurai() -> Model {
    let c = Cut { half: [4.56, 2.6], waist: 12.4, hem: 5.0, split: 0.1, cuff: 12.6, sleeve: 4.86, ..LONG };
    let mut m = sew(c, |d| {
        let ([u, y], a) = (d.p(), d.u.abs());
        let gold = |t: f32| OLDGOLD.at(t + (chance(d.s.x, 3, 5) - 0.5) * 0.08);
        match d.on {
            On::Sleeve(_) => {
                // Guarda de la mano, tablillas sobre tela y malla en el codo.
                if y < 14.5 {
                    return if y > 14.28 || y < 12.78 { gold(0.7) } else if d.outer() { crest([u, y - 13.5], 0.62).unwrap_or(LACQUER.at(0.4)) } else { LACQUER.at(0.36 + if a > 2.1 { 0.24 } else { 0.0 }) };
                }
                if (14.9..18.6).contains(&y) {
                    let x = (u * 0.92 + 0.5).rem_euclid(1.0);
                    if (0.2..0.8).contains(&x) {
                        return if !(15.1..18.4).contains(&y) { gold(0.76) } else { LACQUER.at(if x < 0.36 { 0.84 } else { 0.42 }) };
                    }
                }
                if (18.9..20.4).contains(&y) {
                    let row = (y * 3.0).floor();
                    return STEEL.at(if (u * 3.0 + row * 0.5).rem_euclid(1.0) < 0.5 { 0.62 } else { 0.24 });
                }
                d.cloth(INDIGO, 0.5)
            }
            _ if y > 21.9 => {
                // El borde de cuero del peto, con su ribete.
                if y > 23.6 || y < 22.1 { gold(0.74) } else if (u * 0.8).rem_euclid(1.0) < 0.16 && (22.5..23.2).contains(&y) { gold(0.6) } else { LACQUER.at(d.tone(0.4)) }
            }
            On::Back => crest([u, y - 17.9], 2.35).unwrap_or_else(|| laced(u, y, 21.9)),
            _ if y < 5.3 => gold(0.72),
            On::Front if y > 13.0 => crest([u, y - 19.0], 1.45).unwrap_or_else(|| laced(u, y, 21.9)),
            _ => laced(u, y, 21.9),
        }
    });
    let z = c.half[1];
    // El cordón de la cintura con su lazada.
    let rope = brush(|s| SILK.at(0.5 + daylight(s.face) + if (s.x + s.y).rem_euclid(4) < 2 { 0.2 } else { -0.1 }));
    let b = of(&mut m, "lexPrenda");
    sash(b, c, 13.0, 0.9, &rope);
    raised(b, z + 0.2, [1.5, 13.0], [0.9, 1.0], 0.2, &rope);
    for h in [1.0f32, -1.0] {
        b.block([1.5 + h * 1.05, 12.95, -z - 0.32], [1.4, 0.55, 0.2], &rope).spun([1.5, 13.0, -z - 0.3], [0.0, 0.0, h * 24.0]);
        b.block([1.5 + h * 0.45, 11.5, -z - 0.32], [0.42, 2.4, 0.18], &rope).spun([1.5, 13.0, -z - 0.3], [0.0, 0.0, h * -9.0]);
    }
    // Las hombreras: una lámina fina, pegada al brazo.
    for (k, side) in SIDES {
        let b = of(&mut m, &format!("lexManga{side}"));
        b.block(at(k, 8.58, 21.2, 0.0), [0.3, 5.7, 5.3], &brush(move |s| {
            let y = s.at[1];
            if s.x == 0 || s.x == s.w - 1 || y < 18.6 || y > 23.75 { OLDGOLD.at(0.7 + daylight(s.face)) } else { laced(s.at[2], y, 23.8) }
        }));
        b.block(at(k, 6.3, 24.12, 0.0), [4.7, 0.2, 4.4], &brush(|s| if s.edge() { OLDGOLD.at(0.7) } else { LACQUER.at(0.44) }));
    }
    collar(&mut m, 1.1, 0.3, |a| if a.v.abs() > 0.7 { OLDGOLD.at(0.72) } else { LACQUER.at(0.42) });
    m
}

// --- yin y yang ---

/// Dónde se parten las dos mitades.
fn divide(y: f32) -> f32 {
    ((y - 5.4) * 0.36).sin() * 1.15
}
/// El yin y el yang en un círculo de radio 1: verdadero, la parte clara.
fn taiji([x, y]: P2) -> bool {
    let (up, low) = (x.hypot(y - 0.5), x.hypot(y + 0.5));
    if up < 0.15 { false } else if low < 0.15 { true } else if up < 0.5 { true } else if low < 0.5 { false } else { x > 0.0 }
}
/// Olas en arcos, para el bajo.
fn waves(u: f32, y: f32, r: f32) -> Option<f32> {
    (0..5).find_map(|row| {
        let high = row as f32 * r * 0.52;
        let x = (u + if row % 2 == 0 { r } else { 2.0 * r }).rem_euclid(2.0 * r) - r;
        let far = x.hypot(y - high);
        (y >= high && far < r).then_some(far / r)
    })
}
/// Túnica del yin y el yang: mitad blanca y mitad negra, partida en ese, con el círculo y
/// los ocho trigramas a la espalda.
pub fn taichi() -> Model {
    let c = Cut { half: [4.62, 2.68], hem: 2.4, cuff: 12.7, sleeve: 5.0, ..LONG };
    let mut m = sew(c, |d| {
        let [u, y] = d.p();
        let cloth = |white: bool| if white { d.cloth(LINEN, 0.76) } else { d.cloth(JET, 0.46) };
        let gold = |t: f32| OLDGOLD.at(t);
        // El bajo: olas del color contrario.
        let hem = |white: bool| {
            if y < 2.75 {
                return Some(gold(0.7));
            }
            waves(u, y - 2.75, 0.92).filter(|_| y < 5.4).map(|t| if t > 0.86 { gold(0.78) } else if (t * 3.0).fract() < 0.4 { cloth(white) } else { cloth(!white) })
        };
        match d.on {
            On::Front => {
                let x = divide(y);
                let white = u > x;
                // Botones de cordón, a los dos lados del corte.
                for row in [21.6f32, 19.6, 17.6, 15.6, 13.6] {
                    let q = [u - divide(row), y - row];
                    if q[0].hypot(q[1]) < 0.3 {
                        return gold(0.86);
                    }
                    if q[1].abs() < 0.1 && q[0].abs() < 1.15 || (q[0].abs() - 1.15).hypot(q[1]) < 0.24 && (q[0].abs() - 1.15).hypot(q[1]) > 0.1 {
                        return gold(0.66);
                    }
                }
                if (u - x).abs() < 0.12 { gold(0.74) } else { hem(white).unwrap_or_else(|| cloth(white)) }
            }
            On::Back => {
                // Al revés que por delante: así cada costado es de un solo color.
                let (q, r) = ([u, y - 17.4], u.hypot(y - 17.4));
                let white = u < divide(y + 2.0);
                if r < 2.85 {
                    return if taiji([q[0] / 2.85, q[1] / 2.85]) { LINEN.at(0.86) } else { JET.at(0.2) };
                }
                if r < 3.08 {
                    return gold(0.78);
                }
                if r < 4.3 {
                    // Los trigramas: tres rayas, enteras o partidas.
                    let t = (q[0].atan2(q[1]) / TAU * 8.0 + 0.5).rem_euclid(8.0);
                    let (n, across) = (t.floor() as usize, (t.fract() - 0.5) * r * TAU / 8.0);
                    let line = ((r - 3.3) / 0.33).floor();
                    if (0.0..3.0).contains(&line) && ((r - 3.3) / 0.33).fract() < 0.6 && across.abs() < 0.8 {
                        const SIGNS: [u8; 8] = [0b111, 0b110, 0b010, 0b100, 0b000, 0b001, 0b101, 0b011];
                        let whole = SIGNS[n % 8] >> line as u8 & 1 == 1;
                        if whole || across.abs() > 0.17 {
                            return gold(0.74);
                        }
                    }
                }
                if r > 4.3 && (u - divide(y + 2.0)).abs() < 0.12 { gold(0.74) } else { hem(white).unwrap_or_else(|| cloth(white)) }
            }
            On::Side(k) => hem(k > 0.0).unwrap_or_else(|| cloth(k > 0.0)),
            On::Sleeve(k) | On::Leg(k) => {
                let white = k > 0.0;
                if y < 14.9 {
                    return if y > 14.7 || y < 12.9 { gold(0.74) } else { waves(u, y - 12.9, 0.8).filter(|t| (t * 3.0).fract() < 0.4).map_or_else(|| cloth(!white), |_| cloth(white)) };
                }
                if d.outer() && (u.hypot(y - 20.4)) < 1.25 {
                    let r = u.hypot(y - 20.4);
                    return if r > 1.08 { gold(0.76) } else if taiji([u / 1.08 * k, (y - 20.4) / 1.08]) { LINEN.at(0.86) } else { JET.at(0.2) };
                }
                cloth(white)
            }
        }
    });
    collar(&mut m, 1.3, 0.3, |a| if a.v.abs() > 0.76 { OLDGOLD.at(0.74) } else if a.t < 0.5 { LINEN.at(0.8) } else { JET.at(0.4) });
    m
}

// --- lobo ---

/// Abrigo del lobo: cuero oscuro con pelo en el cuello, los puños y el bajo, y un lobo
/// delante de la luna a la espalda.
pub fn wolf() -> Model {
    let c = Cut { half: [4.64, 2.7], hem: 2.8, split: 0.8, cuff: 12.6, sleeve: 5.0, ..LONG };
    let mut m = sew(c, |d| {
        let ([u, y], a) = (d.p(), d.u.abs());
        let hide = |t: f32| d.hide(SLATE, t);
        let silver = |t: f32| STEEL.at(t);
        // El pelo de abajo crece hacia arriba.
        if let Some(c) = pelt(u + 7.0, -y, -4.3, 5).filter(|_| y < 5.0) {
            return c;
        }
        match d.on {
            On::Sleeve(k) => {
                if let Some(c) = pelt(u + 3.0 * k, y, 21.7, 9) {
                    return c;
                }
                if let Some(c) = pelt(u + 11.0 * k, -y, -14.6, 6) {
                    return c;
                }
                for row in [17.0f32, 18.7] {
                    if (y - row).abs() < 0.3 {
                        return if d.outer() && a < 0.42 { silver(if a > 0.24 || (y - row).abs() > 0.17 { 0.92 } else { 0.2 }) } else { SLATE.at(if (y - row).abs() > 0.17 { 0.12 } else { 0.62 }) };
                    }
                }
                hide(0.42)
            }
            On::Front => {
                if a < 0.95 && y > 12.4 {
                    // Por dentro, ropa negra y un colmillo colgado.
                    let fang = a < 0.3 * (1.0 - (19.7 - y) / 1.5) && (18.3..19.8).contains(&y);
                    return if fang { PALE.at(0.9) } else if (y - 19.9).abs() < 0.17 && a < 0.35 { silver(0.86) } else if (a - (y - 19.9) * 0.22).abs() < 0.1 && y > 19.9 { silver(0.7) } else { JET.at(d.tone(0.4) - if a > 0.7 { 0.14 } else { 0.0 }) };
                }
                if let Some(c) = pelt(a + 1.0, y, 20.9 + (a - 1.0) * 0.12, 4) {
                    return c;
                }
                // Los broches.
                for row in [18.6f32, 16.6, 14.6] {
                    if (y - row).abs() < 0.24 && (0.95..2.7).contains(&a) {
                        return if a > 2.2 { silver(if (y - row).abs() > 0.1 { 0.94 } else { 0.4 }) } else { SLATE.at(if (y - row).abs() > 0.14 { 0.1 } else { 0.66 }) };
                    }
                }
                if a < 1.14 { SLATE.at(0.72) } else { hide(0.42) }
            }
            On::Back => {
                if let Some(c) = d.art(art::WOLF, [0.0, 16.9], 0.94) {
                    return c;
                }
                // La luna, detrás.
                let r = (u - 0.5).hypot(y - 17.7);
                if r < 3.25 {
                    let sea = cloud(u * 0.8 + 3.0, y * 0.8, 12) > 0.62;
                    return if r > 3.05 { rgb(0xBFD6F2) } else if sea { rgb(0x5E7BA6) } else { rgb(0x7E9CC8) };
                }
                pelt(u, y, 21.3, 8).unwrap_or_else(|| if y < 10.6 && a < 0.1 { SLATE.at(0.05) } else { hide(0.42) })
            }
            _ => pelt(u, y, 21.2, 7).unwrap_or_else(|| hide(0.38)),
        }
    });
    let z = c.half[1];
    let b = of(&mut m, "lexPrenda");
    let strap = brush(|s| SLATE.at(if s.face.side() && (s.y == 0 || s.y == s.h - 1) { 0.12 } else { 0.56 + daylight(s.face) }));
    sash(b, c, 12.9, 1.0, &strap);
    raised(b, z + 0.2, [0.0, 12.9], [1.7, 1.5], 0.18, &brush(|s| STEEL.at(if s.edge() { 0.9 } else if (s.x + s.y) % 3 == 0 { 0.3 } else { 0.62 })));
    collar(&mut m, 1.9, 0.75, |a| if a.spot.face.side() { let c = tufts(PELT, a.d + 2.0, a.v, 6, 0.5); if c[3] == 0 { tufts(PELT, a.d + 2.0, -a.v, 9, 0.4) } else { c } } else { PELT.at(0.6) });
    m
}

// --- pirata ---

/// Casaca de capitán pirata: granate y oro, con chorrera, cinturón ancho y un ancla a la
/// espalda.
pub fn pirate() -> Model {
    let c = Cut { hem: 3.4, split: 1.6, cuff: 12.4, ..LONG };
    let mut m = sew(c, |d| {
        let ([u, y], a) = (d.p(), d.u.abs());
        let wool = |t: f32| d.cloth(WINE, t);
        match d.on {
            On::Front => {
                if y > 12.4 && a < 1.5 {
                    // Chorrera de encaje sobre el chaleco.
                    let t = (y * 0.85).rem_euclid(1.0);
                    if y > 16.8 && a < 0.5 + (1.0 - t) * 0.55 {
                        return LINEN.at(0.52 + t * 0.44 - if a < 0.1 { 0.16 } else { 0.0 });
                    }
                    if let Some(t) = [15.9f32, 14.6].iter().find_map(|row| d.button([0.0, *row], 0.22)) {
                        return OLDGOLD.at(t + 0.12);
                    }
                    return JET.at(d.tone(0.46) - if a > 1.2 { 0.2 } else { 0.0 });
                }
                if a < 1.9 || y < 3.9 {
                    return braid(u, y, 0.68);
                }
                // Alamares: un botón y su trencilla.
                let row = (y - 14.8).rem_euclid(1.75);
                if y > 14.4 && y < 22.9 {
                    let near = row.min(1.75 - row);
                    if (a - 2.35).hypot(near) < 0.28 {
                        return OLDGOLD.at(0.88 - near * 0.6);
                    }
                    if near < 0.1 && a < 3.8 || (a - 3.85).hypot(near) < 0.26 {
                        return OLDGOLD.at(0.6);
                    }
                }
                // La tapa del bolsillo.
                if (8.3..10.0).contains(&y) && a > 2.4 {
                    let low = 8.5 + (a - 3.4).abs() * 0.3;
                    return if y < low { wool(0.3) } else if y < low + 0.2 || a < 2.6 { OLDGOLD.at(0.7) } else { wool(0.62) };
                }
                wool(0.5)
            }
            On::Back => {
                if let Some(c) = d.art(art::ANCHOR, [0.0, 18.2], 0.92) {
                    return c;
                }
                if y < 3.9 || (a - 2.3).abs() < 0.12 && y < 12.6 {
                    return braid(u, y, 0.66);
                }
                if let Some(t) = [2.3, -2.3].iter().find_map(|x| d.button([*x, 13.4], 0.34)) {
                    return OLDGOLD.at(t + 0.12);
                }
                if a < 0.1 && y < 11.6 { WINE.at(0.08) } else { wool(0.5) }
            }
            On::Sleeve(_) => {
                if y < 13.3 {
                    // Encaje en la muñeca.
                    return if y < 12.6 + ((u * 1.6).rem_euclid(1.0) - 0.5).abs() * 0.7 { CLEAR } else { LINEN.at(0.82 - if (u * 1.6).rem_euclid(1.0) < 0.2 { 0.24 } else { 0.0 }) };
                }
                // Las charreteras.
                if y > 22.9 { braid(u, y, 0.72) } else if y > 21.6 { OLDGOLD.at(if (u * 3.0).rem_euclid(1.0) < 0.36 { 0.3 } else { 0.78 - (22.9 - y) * 0.16 }) } else { wool(0.5) }
            }
            _ => if y < 3.9 { braid(u, y, 0.66) } else { wool(0.46) },
        }
    });
    let z = c.half[1];
    // La vuelta de la manga, ancha.
    for (k, side) in SIDES {
        let b = of(&mut m, &format!("lexManga{side}"));
        b.block(at(k, 6.0, 14.9, 0.0), [5.4, 2.8, 5.4], &brush(move |s| {
            let u = if matches!(s.face, Face::East | Face::West) { s.at[2] } else { s.at[0] - k * 6.0 };
            let y = s.at[1];
            let out = s.face == if k > 0.0 { Face::East } else { Face::West };
            if s.face.side() && !(13.8..15.98).contains(&y) { braid(u, y, 0.68) } else if out && (u.rem_euclid(1.3) - 0.65).hypot(y - 14.9) < 0.3 { OLDGOLD.at(0.84) } else { WINE.at(0.3 + daylight(s.face) + (chance(s.x, s.y, 5) - 0.5) * 0.05) }
        }));
    }
    let b = of(&mut m, "lexPrenda");
    let hide = brush(|s| LEATHER.at(if s.face.side() && (s.y == 0 || s.y == s.h - 1) { 0.62 } else { 0.3 + daylight(s.face) + (chance(s.x, s.y, 3) - 0.5) * 0.08 }));
    sash(b, c, 13.4, 1.4, &hide);
    raised(b, z + 0.2, [0.0, 13.4], [2.3, 2.1], 0.2, &brush(|s| if s.x < 2 || s.y < 2 || s.x > s.w - 3 || s.y > s.h - 3 { OLDGOLD.at(0.76 + daylight(s.face)) } else if s.y == s.h / 2 { OLDGOLD.at(0.92) } else { LEATHER.at(0.2) }));
    // El tahalí, del hombro derecho a la cadera izquierda.
    let strap = brush(|s| LEATHER.at(if s.x == 0 || s.x == s.w - 1 { 0.62 } else { 0.34 }));
    beam(b, [-3.3, 24.0, -z - 0.1], [4.1, 14.2, -z - 0.1], BACK, [1.15, 0.2], 0.0, &strap);
    b.block([-0.9, 20.8, -z - 0.24], [1.6, 0.95, 0.14], &solid(OLDGOLD, 0.7, 3)).spun([-0.9, 20.8, -z - 0.24], [0.0, 0.0, -37.0]);
    collar(&mut m, 1.7, 0.35, |a| if a.v.abs() > 0.74 { braid(a.d, a.v, 0.68) } else { WINE.at(0.46 + daylight(a.spot.face)) });
    m
}

// --- mago ---

/// Una estrella de cuatro puntas.
fn spark([x, y]: P2, r: f32) -> bool {
    x.abs().sqrt() + y.abs().sqrt() < r.sqrt()
}
/// Estrellas repartidas por la tela.
fn starry(u: f32, y: f32, seed: u32) -> Option<Rgba> {
    let cell = 1.7;
    let (i, j) = ((u / cell).floor(), (y / cell).floor());
    let n = |k: u32| chance(i as i32, j as i32, seed + k);
    if n(0) < 0.42 {
        return None;
    }
    let q = [u - (i + 0.3 + n(1) * 0.4) * cell, y - (j + 0.3 + n(2) * 0.4) * cell];
    let big = n(3);
    if big > 0.6 { spark(q, 0.72).then(|| STARS.glow(0.74)) } else { (q[0].abs().max(q[1].abs()) < 0.09).then(|| STARS.at(0.9)) }
}
/// Túnica de mago: azul de noche, con estrellas que brillan, la luna a la espalda y runas de
/// oro.
pub fn wizard() -> Model {
    let c = Cut { half: [4.66, 2.72], hem: 0.9, cuff: 14.4, sleeve: 5.0, ..LONG };
    fn cloth(d: &Dot) -> Rgba {
        let ([u, y], a) = (d.p(), d.u.abs());
        // Más violeta cuanto más abajo.
        let night = |t: f32| mix(d.cloth(INDIGO, t), d.cloth(MIDNIGHT, t), ((24.0 - y) / 20.0).clamp(0.0, 1.0));
        // Una fila de runas entre dos ribetes.
        let runes = |x: f32, h: f32| {
            let (n, t) = ((x / 1.0).floor() as i32, [(x / 1.0).rem_euclid(1.0), h]);
            let (i, j) = (((t[0] - 0.5).abs() * 6.0).floor() as i32, (t[1] * 5.0).floor() as i32);
            i < 2 && (0..5).contains(&j) && chance(i + n * 7, j, 19) > 0.42
        };
        if y < 2.7 && !matches!(d.on, On::Sleeve(_)) {
            return if !(1.1..2.5).contains(&y) { OLDGOLD.at(0.82) } else if runes(u, (y - 1.3) / 1.0) { STARS.glow(0.66) } else { MIDNIGHT.at(0.16) };
        }
        match d.on {
            On::Sleeve(_) => starry(u + 20.0, y, 5).unwrap_or_else(|| night(0.5)),
            On::Front => {
                if (0.95..1.15).contains(&a) {
                    return OLDGOLD.at(0.76);
                }
                if a < 0.95 {
                    let t = (y / 1.9).rem_euclid(1.0);
                    return if a < 0.52 && runes(0.5 + u * 0.72, t * 1.5) && t < 0.66 { OLDGOLD.at(0.84) } else { d.cloth(MIDNIGHT, 0.66) };
                }
                starry(u, y, 5).unwrap_or_else(|| night(0.5))
            }
            On::Back => {
                let q = [u, y - 18.2];
                let r = q[0].hypot(q[1]);
                if r < 2.6 && (q[0] - 1.05).hypot(q[1] - 0.55) > 2.05 {
                    return STARS.glow(if r > 2.4 { 0.66 } else { 0.8 - cloud(u * 1.6, y * 1.6, 4) * 0.16 });
                }
                if spark([q[0] - 1.05, q[1] - 0.5], 1.5) {
                    return STARS.glow(0.92);
                }
                // Un corro de puntos y rayas.
                let t = (q[0].atan2(q[1]) / TAU * 24.0).rem_euclid(1.0);
                if (3.15..3.35).contains(&r) && t < 0.55 {
                    return OLDGOLD.at(0.8);
                }
                if r < 3.4 {
                    return night(0.4);
                }
                // La constelación de debajo.
                const LINE: [P2; 6] = [[-3.2, 11.0], [-1.6, 12.6], [0.1, 10.8], [1.5, 11.9], [2.4, 9.2], [3.6, 7.6]];
                if LINE.iter().any(|p| spark([u - p[0], y - p[1]], 0.8)) {
                    return STARS.glow(0.8);
                }
                if d.far(&LINE) < 0.07 { MIDNIGHT.at(0.92) } else { starry(u, y, 5).filter(|_| y < 7.0 || y > 14.5).unwrap_or_else(|| night(0.5)) }
            }
            _ => starry(u + 40.0, y, 5).unwrap_or_else(|| night(0.46)),
        }
    }
    let mut m = sew(c, cloth);
    // Las mangas se abren en campana.
    for (k, side) in SIDES {
        let b = of(&mut m, &format!("lexManga{side}"));
        for (y, tall, wide) in [(15.7f32, 1.9f32, 5.35f32), (13.6, 2.4, 5.8)] {
            b.block(at(k, 6.0, y, 0.15), [wide, tall, wide + 0.2], &brush(move |s| {
                let u = if matches!(s.face, Face::East | Face::West) { s.at[2] } else { s.at[0] - k * 6.0 };
                if s.face == Face::Down {
                    MIDNIGHT.at(0.05)
                } else if s.at[1] < 12.95 {
                    OLDGOLD.at(0.78 + daylight(s.face))
                } else {
                    cloth(&Dot { on: On::Sleeve(k), u, y: s.at[1], s })
                }
            }));
        }
    }
    let z = c.half[1];
    let rope = brush(|s| OLDGOLD.at(0.58 + daylight(s.face) + if (s.x + s.y).rem_euclid(4) < 2 { 0.24 } else { -0.1 }));
    let b = of(&mut m, "lexPrenda");
    sash(b, c, 13.0, 0.6, &rope);
    b.block([1.9, 11.4, -z - 0.28], [0.34, 3.0, 0.24], &rope).block([1.9, 9.7, -z - 0.28], [0.6, 0.9, 0.3], &rope).block([2.5, 11.8, -z - 0.28], [0.34, 2.3, 0.24], &rope);
    // Un frasco al cinto.
    b.block([-3.3, 11.7, -z - 0.36], [1.1, 1.3, 0.6], &brush(|s| if s.y < 2 { lit(0xBFF6FF) } else { lit(if (s.x + s.y) % 5 == 0 { 0xE0FFFF } else { 0x3CD8F0 }) })).block([-3.3, 12.6, -z - 0.36], [0.5, 0.6, 0.4], &solid(WOOD, 0.5, 3));
    collar(&mut m, 1.9, 0.35, |a| if a.v.abs() > 0.76 { OLDGOLD.at(0.78) } else { MIDNIGHT.at(0.4 + daylight(a.spot.face)) });
    m
}

// --- astronauta ---

/// Traje espacial: blanco y naranja, con las juntas acanaladas, el panel del pecho encendido
/// y la mochila de oxígeno.
pub fn astronaut() -> Model {
    let c = Cut { half: [4.5, 2.5], cuff: 11.92, sleeve: 4.86, legs: Some(-0.05), ..SLIM };
    let mut m = sew(c, |d| {
        let ([u, y], a) = (d.p(), d.u.abs());
        let white = |t: f32| d.cloth(LINEN, t);
        let joint = || GREY.at(if (y * 2.0).rem_euclid(1.0) < 0.36 { 0.24 } else { 0.56 } + daylight(d.s.face));
        let orange = |t: f32| ORANGE.at(d.tone(t));
        match d.on {
            On::Sleeve(k) => {
                if y < 13.7 { GREY.at(d.tone(0.52)) } else if y < 14.2 { orange(0.58) } else if (17.0..18.9).contains(&y) || y > 23.0 { joint() } else if (19.3..19.9).contains(&y) { orange(0.58) } else {
                    // Un planeta con su anillo en el parche del hombro.
                    let q = [u, y - 21.5];
                    let r = q[0].hypot(q[1]);
                    if d.outer() && r < 1.2 {
                        let tilt = q[1] + q[0] * 0.4 * k;
                        return if r > 1.03 { orange(0.6) } else if tilt.abs() < 0.12 { SATURN.at(0.8) } else if r < 0.62 { SKY.at(0.5 + q[1] * 0.3) } else { INDIGO.at(0.24) };
                    }
                    white(0.8)
                }
            }
            On::Leg(_) => {
                if y < 0.55 { GREY.at(0.14) } else if y < 3.0 { GREY.at(d.tone(0.56)) } else if y < 3.5 { orange(0.58) } else if (5.3..7.2).contains(&y) { joint() } else if d.outer() && (8.0..10.6).contains(&y) && a < 1.4 {
                    LINEN.at(if a > 1.24 || !(8.17..10.43).contains(&y) || (y - 9.8).abs() < 0.09 { 0.2 } else { 0.86 })
                } else { white(0.8) }
            }
            On::Side(_) => if (y * 0.5).rem_euclid(1.0) < 0.1 { GREY.at(0.5) } else { orange(0.54) },
            On::Front | On::Back => {
                if (2.55..3.25).contains(&a) {
                    return GREY.at(if a < 2.72 || a > 3.08 { 0.26 } else if (y * 1.0).rem_euclid(1.0) < 0.17 { 0.76 } else { 0.46 });
                }
                if d.on == On::Front {
                    if d.text("LEX", [0.0, 21.9], 0.24) {
                        return ROYAL.at(0.62);
                    }
                    if a < 0.09 && y < 16.8 {
                        return GREY.at(if (y * 3.0).rem_euclid(1.0) < 0.5 { 0.7 } else { 0.36 });
                    }
                    if (y - 14.6).abs() < 0.3 { orange(0.58) } else { white(0.8) }
                } else if (y - 13.6).abs() < 0.3 { orange(0.58) } else { white(0.8) }
            }
        }
    });
    let z = c.half[1];
    let b = of(&mut m, "lexPrenda");
    // El panel del pecho.
    raised(b, z, [0.0, 18.7], [4.3, 2.9], 0.42, &brush(|s| {
        if s.face != Face::North {
            return GREY.at(0.4 + daylight(s.face));
        }
        let (x, y) = (s.at[0], s.at[1] - 18.7);
        let r = (x - 1.15).hypot(y - 0.45);
        if s.edge() { GREY.at(0.72) } else if r < 0.72 { if r > 0.56 { GREY.at(0.9) } else if (x - 1.15 - (y - 0.45)).abs() < 0.12 && x > 1.1 { lit(0xFF5A3A) } else { GREY.at(0.1) } } else if (y - 0.6).abs() < 0.2 && x < 0.1 { [lit(0xFF4A3A), lit(0x46E86A), lit(0x3CC8FF)][((x + 1.8) / 0.64).clamp(0.0, 2.0) as usize] } else if (y + 0.75).abs() < 0.24 { if (x * 1.6).rem_euclid(1.0) < 0.5 { GREY.at(0.8) } else { GREY.at(0.16) } } else { GREY.at(0.34) }
    }));
    for (k, r) in [(1.0f32, SKY), (-1.0, RED)] {
        limb(b, &curve(&[at(k, 1.4, 17.5, -z - 0.2), at(k, 2.1, 16.2, -z - 0.5), at(k, 3.5, 15.6, -z - 0.24), at(k, 4.4, 15.8, -z + 0.5)], 6), BACK, |_| [0.46; 2], move |a| r.at(if (a.d * 2.4).rem_euclid(1.0) < 0.34 { 0.3 } else { 0.64 } + daylight(a.spot.face)));
    }
    sash(b, c, 12.6, 0.8, &brush(|s| GREY.at(if s.face == Face::North && (s.x - s.w / 2).abs() < 4 { 0.86 } else { 0.4 + daylight(s.face) })));
    // La mochila, plana.
    let b = m.bone("lexMochila", "lexPrenda", [0.0, 18.6, z]);
    b.scales(caped(0.001, 1.0));
    b.block([0.0, 18.6, z + 0.42], [6.2, 7.6, 0.9], &brush(|s| {
        if s.face != Face::South {
            return LINEN.at(0.5 + daylight(s.face));
        }
        let (x, y) = (-s.at[0], s.at[1] - 18.6);
        let a = x.abs();
        if s.edge() { LINEN.at(0.24) } else if (y - 2.4).abs() < 0.75 && a < 2.4 { if lettered("LEX", [0.0; 2], 0.17, [x, y - 2.4]) { ROYAL.at(0.62) } else if (y - 2.4).abs() > 0.6 || a > 2.23 { GREY.at(0.4) } else { LINEN.at(0.94) } } else if (0.5..2.5).contains(&a) && (-2.8..0.9).contains(&y) { if !(0.67..2.33).contains(&a) || !(-2.6..0.73).contains(&y) { GREY.at(0.3) } else { ORANGE.at(if (a - 1.0).abs() < 0.17 { 0.86 } else { 0.56 }) } } else if a < 0.24 && (y + 1.0).rem_euclid(0.9) < 0.4 { [lit(0x46E86A), lit(0x3CC8FF)][usize::from(y > -1.0)] } else { LINEN.at(0.76) }
    }));
    // El aro del cuello, por donde encaja la escafandra.
    hoop(of(&mut m, "lexCuello"), [0.0, 23.95, 0.0], [4.95, 0.0, 0.0], [0.0, 0.0, 4.95], 16, [0.0, 1.0], [0.8, 0.5], |a| GREY.at(if a.v.abs() > 0.7 { 0.5 } else if (a.t * 16.0).fract() < 0.12 { 0.3 } else { 0.86 } + daylight(a.spot.face)));
    m
}
const SATURN: Ramp = Ramp([0x5A3A08, 0x966414, 0xD49A2A, 0xF8C854, 0xFFE596, 0xFFF8DC]);

// --- táctico ---

/// Uniforme táctico: chaleco con portacargadores, camuflaje oscuro y rodilleras.
pub fn tactical() -> Model {
    let c = Cut { half: [4.5, 2.5], cuff: 12.4, legs: Some(-0.05), ..SLIM };
    let mut m = sew(c, |d| {
        let ([u, y], a) = (d.p(), d.u.abs());
        let pad = |t: f32| GRAPH.at(d.tone(t) + 0.08);
        // Manchas de camuflaje, a cuadros gordos.
        let camo = |t: f32| {
            let (x, h) = ((u * 2.0).floor() * 0.5, (y * 2.0).floor() * 0.5);
            let n = cloud(x * 0.62 + 5.0, h * 0.5, 41) * 0.7 + chance((x * 2.0) as i32, (h * 2.0) as i32, 6) * 0.3;
            KHAKI.at(d.tone(t) + 0.08 + if n > 0.62 { 0.2 } else if n < 0.36 { -0.2 } else { 0.0 })
        };
        // Las cintas para colgar cosas.
        let webbing = || {
            let t = (y - 13.0).rem_euclid(1.05);
            if t < 0.55 { GRAPH.at(if (u + 0.55).rem_euclid(1.1) < 0.14 { 0.2 } else if t > 0.4 { 0.74 } else { 0.6 }) } else { pad(0.36) }
        };
        match d.on {
            On::Sleeve(k) => {
                if y < 14.3 {
                    return if y > 14.1 { GRAPH.at(0.7) } else { pad(0.3) };
                }
                if d.s.face == Face::South && (17.0..19.6).contains(&y) && a < 1.7 {
                    return GRAPH.at(if (y * 1.6).rem_euclid(1.0) < 0.24 { 0.12 } else { 0.42 });
                }
                if d.outer() && (20.0..22.3).contains(&y) && a < 1.5 {
                    return if d.text("L", [0.0, 21.15], 0.22) { LINEN.at(0.86) } else if a > 1.33 || !(20.17..22.13).contains(&y) { GRAPH.at(0.66) } else if k > 0.0 { SILK.at(0.44) } else { GRAPH.at(0.24) };
                }
                camo(0.52)
            }
            On::Leg(_) => {
                if y < 3.4 {
                    return if y < 0.5 { GRAPH.at(0.1) } else if d.s.face == Face::North && a < 0.8 && (y * 2.0).rem_euclid(1.0) < 0.4 { KHAKI.at(0.72) } else { pad(0.32) };
                }
                if d.s.face == Face::North && (5.0..7.8).contains(&y) && a < 1.75 {
                    return GRAPH.at(if a > 1.58 || !(5.17..7.63).contains(&y) { 0.7 } else if (y * 1.4).rem_euclid(1.0) < 0.2 { 0.12 } else { 0.42 });
                }
                if (6.2..6.6).contains(&y) {
                    return GRAPH.at(0.3);
                }
                if d.outer() && (7.7..10.8).contains(&y) && a < 1.7 && (a > 1.53 || !(7.87..10.63).contains(&y) || (y - 9.8).abs() < 0.09) { KHAKI.at(0.12) } else { camo(0.5) }
            }
            On::Side(_) => if (13.2..21.0).contains(&y) { GRAPH.at(if (y * 0.7).rem_euclid(1.0) < 0.3 { 0.62 } else { 0.24 }) } else { camo(0.46) },
            _ => {
                let front = d.on == On::Front;
                if y > 22.0 {
                    // Los tirantes; en medio, la camiseta.
                    return if (1.8..3.5).contains(&a) { GRAPH.at(if a < 1.97 || a > 3.33 { 0.22 } else { 0.56 }) } else if a < 1.8 { GRAPH.at(d.tone(0.2)) } else { camo(0.5) };
                }
                if front && (20.0..21.8).contains(&y) && a < 2.2 {
                    return if d.text("LEX", [0.0, 20.9], 0.2) { LINEN.at(0.9) } else if a > 2.03 || !(20.17..21.63).contains(&y) { GRAPH.at(0.7) } else { GRAPH.at(0.16) };
                }
                if !front && (17.9..21.4).contains(&y) {
                    return if d.text("LEX", [0.0, 19.6], 0.4) { LINEN.at(0.88) } else { pad(0.32) };
                }
                if a > 4.1 { pad(0.2) } else { webbing() }
            }
        }
    });
    let z = c.half[1];
    let b = of(&mut m, "lexPrenda");
    // Portacargadores.
    let pouch = brush(|s| {
        let flap = s.y < s.h * 2 / 5;
        let strap = (s.x - s.w / 2).abs() < 2;
        if s.face != Face::North { KHAKI.at(0.34 + daylight(s.face)) } else if s.edge() || s.y == s.h * 2 / 5 { KHAKI.at(0.16) } else if strap && s.y > 1 { GRAPH.at(if s.y == s.h * 2 / 5 + 2 { 0.86 } else { 0.4 }) } else { KHAKI.at(if flap { 0.66 } else { 0.54 }) }
    });
    for x in [-2.75f32, 0.0, 2.75] {
        raised(b, z, [x, 15.0], [2.2, 3.0], 0.46, &pouch);
    }
    // La radio y su antena.
    raised(b, z, [3.15, 19.0], [1.2, 2.3], 0.46, &brush(|s| if s.face == Face::North && s.y == 2 && s.x == s.w - 3 { lit(0x46FF6A) } else if s.face == Face::North && s.y > s.h / 2 && s.y % 2 == 0 && s.x > 1 && s.x < s.w - 2 { GRAPH.at(0.08) } else { GRAPH.at(if s.edge() { 0.62 } else { 0.4 }) }));
    b.block([3.55, 21.6, -z - 0.22], [0.2, 3.2, 0.2], &solid(GRAPH, 0.3, 3));
    sash(b, c, 12.5, 0.95, &brush(|s| GRAPH.at(if s.face == Face::North && (s.x - s.w / 2).abs() < 5 { if s.edge() { 0.9 } else { 0.62 } } else if s.y == 0 { 0.6 } else { 0.34 + daylight(s.face) })));
    m
}
const GRAPH: Ramp = Ramp([0x070809, 0x111316, 0x1E2126, 0x2F333A, 0x4A505A, 0x858D9B]);

// --- caballero ---

/// Cota de malla: anillas al tresbolillo.
fn mail(u: f32, y: f32) -> f32 {
    let row = (y * 3.0).floor();
    let x = (u * 3.0 + if row.rem_euclid(2.0) < 0.5 { 0.0 } else { 0.5 }).rem_euclid(1.0);
    if x < 0.5 { 0.66 } else { 0.2 + (y * 3.0).fract() * 0.2 }
}
/// Tabardo de caballero: azul y oro sobre la cota de malla, con una espada alada en el pecho
/// y en la espalda.
pub fn knight() -> Model {
    let c = Cut { half: [4.6, 2.66], hem: 3.8, split: 0.1, cuff: 12.4, sleeve: 4.86, ..LONG };
    let mut m = sew(c, |d| {
        let ([u, y], a) = (d.p(), d.u.abs());
        let gold = |t: f32| OLDGOLD.at(t);
        match d.on {
            On::Sleeve(_) => {
                if y > 20.3 {
                    // La hombrera: tres láminas con sus remaches.
                    let t = (y - 20.3).rem_euclid(1.25);
                    let bolt = (u.abs() - 1.7).hypot(t - 0.65) < 0.2;
                    return if t < 0.17 { gold(0.66) } else if bolt { gold(0.9) } else { STEEL.at(0.5 + t * 0.28 + daylight(d.s.face) + (cloud(u, y, 4) - 0.5) * 0.2) };
                }
                if y < 15.4 {
                    let t = (y - 12.4).rem_euclid(0.75);
                    return if y > 15.15 { gold(0.74) } else if t < 0.17 { STEEL.at(0.18) } else { STEEL.at(0.56 + t * 0.3 + daylight(d.s.face)) };
                }
                STEEL.at(mail(u, y) + daylight(d.s.face))
            }
            On::Side(_) => STEEL.at(mail(u, y) - 0.06),
            _ => {
                // El bajo termina en almenas.
                let step = (u * 0.68 + 0.5).rem_euclid(1.0) < 0.5;
                if y < 4.7 && step && a < 3.7 {
                    return CLEAR;
                }
                if a > 3.72 {
                    return STEEL.at(mail(u, y));
                }
                let (center, k) = if d.on == On::Front { (18.5, 0.84) } else { (18.2, 0.92) };
                if let Some(c) = d.art(art::SWORD, [0.0, center], k) {
                    return c;
                }
                let rim = if step { 4.7 } else { 3.8 };
                if a > 3.5 || (y < 5.3 && y < rim + 0.25) {
                    return gold(0.72);
                }
                // Brocado del mismo color.
                let q = [(u / 1.3 + 0.5).rem_euclid(1.0) - 0.5, (y / 1.9).rem_euclid(1.0) - 0.5];
                let leaf = q[0].abs() * 1.3 + q[1].abs();
                d.cloth(ROYAL, if leaf < 0.16 { 0.7 } else if (0.4..0.5).contains(&leaf) { 0.58 } else { 0.48 })
            }
        }
    });
    let z = c.half[1];
    let b = of(&mut m, "lexPrenda");
    let hide = brush(|s| LEATHER.at(if s.face.side() && (s.y == 0 || s.y == s.h - 1) { 0.62 } else { 0.32 + daylight(s.face) }));
    sash(b, c, 12.9, 1.1, &hide);
    raised(b, z + 0.2, [-1.0, 12.9], [1.7, 1.6], 0.18, &brush(|s| if s.x < 2 || s.y < 2 || s.x > s.w - 3 || s.y > s.h - 3 { OLDGOLD.at(0.78 + daylight(s.face)) } else { LEATHER.at(0.2) }));
    b.block([0.6, 11.3, -z - 0.32], [0.9, 3.0, 0.16], &brush(|s| if s.y > s.h - 4 { OLDGOLD.at(0.76) } else { LEATHER.at(if s.x == 0 || s.x == s.w - 1 { 0.62 } else { 0.32 }) })).spun([0.6, 12.8, -z - 0.3], [0.0, 0.0, 6.0]);
    collar(&mut m, 1.4, 0.4, |a| STEEL.at(mail(a.d, a.v * 0.7 + 3.0) + daylight(a.spot.face)));
    m
}

// --- científico ---

/// Bata de científico loco: blanca, chamuscada por el bajo, con manchas verdes que brillan y
/// un tubo de ensayo en el bolsillo.
pub fn scientist() -> Model {
    let c = Cut { hem: 2.6, split: 1.15, cuff: 12.6, ..LONG };
    let mut m = sew(c, |d| {
        let ([u, y], a) = (d.p(), d.u.abs());
        let white = |t: f32| d.cloth(LINEN, t);
        // Salpicaduras: el charco, gotas alrededor y un goterón.
        let splat = |p: P2, r: f32, seed: i32| {
            let q = [u - p[0], y - p[1]];
            let (far, turn) = (q[0].hypot(q[1]), q[0].atan2(q[1]) * 2.2);
            let edge = r * (0.74 + (turn + seed as f32).sin() * 0.2 + (turn * 2.3).cos() * 0.16);
            let drip = q[0].abs() < 0.2 && q[1] < 0.0 && q[1] > -r * 1.9;
            let dot = (0..4).any(|i| (q[0] - (i as f32 * 1.9 + seed as f32).sin() * r * 1.45).hypot(q[1] - (i as f32 * 1.9 + seed as f32).cos() * r * 1.45) < 0.17);
            if far < edge - 0.2 || dot { Some(ACID.glow(if q[1] - q[0] > r * 0.5 { 0.84 } else { 0.62 })) } else if far < edge || drip { Some(ACID.glow(0.46)) } else { None }
        };
        // El bajo, quemado.
        let burnt = 3.0 + cloud(u * 1.1 + 30.0, 2.0, 17) * 1.9 + chance((u * 3.0).floor() as i32, 1, 8) * 0.5;
        if y < burnt && !matches!(d.on, On::Sleeve(_)) {
            return if y < burnt - 0.9 { CLEAR } else if y < burnt - 0.5 { rgb(0x1A120C) } else { rgb(0x5E4630) };
        }
        match d.on {
            On::Front => {
                if a < 1.25 && y > 12.4 {
                    // Camisa y corbata floja.
                    let knot = (y - 20.9).abs() < 0.45;
                    let tie = if knot { 0.45 } else if y < 20.5 && y > 14.0 { 0.3 + (20.5 - y) * 0.05 } else { 0.0 };
                    return if (u - 0.1).abs() < tie { VIOLET.at(d.tone(if knot { 0.62 } else { 0.52 })) } else { SKY.at(0.86 - if a > 0.95 { 0.2 } else { 0.0 } + if (u * 2.0).rem_euclid(1.0) < 0.2 { -0.1 } else { 0.0 }) };
                }
                if let Some(c) = splat([-3.0, 6.6], 1.15, 2).or_else(|| splat([2.6, 16.2], 0.8, 5)) {
                    return c;
                }
                // La solapa, los botones y los bolsillos.
                const LAPEL: [P2; 5] = [[1.25, 24.2], [3.3, 24.2], [3.5, 21.6], [2.9, 21.0], [1.25, 17.4]];
                if inside(&LAPEL, [a, y]) {
                    return if craft::near(&LAPEL[1..], [a, y]).0 < 0.14 { LINEN.at(0.2) } else { white(0.9) };
                }
                if let Some(t) = [16.4f32, 14.4, 10.6, 8.6].iter().find_map(|row| d.button([1.75, *row], 0.24)) {
                    return GREY.at(t);
                }
                let boxed = |x: P2, h: P2| (x[0]..x[1]).contains(&a) && (h[0]..h[1]).contains(&y) && !((x[0] + 0.15..x[1] - 0.15).contains(&a) && (h[0] + 0.15..h[1] - 0.15).contains(&y));
                if boxed([2.3, 4.2], [7.4, 10.6]) || (u > 0.0 && boxed([2.2, 4.1], [17.9, 19.9])) { LINEN.at(0.16) } else { white(0.78) }
            }
            On::Back => {
                if let Some(c) = splat([2.7, 8.2], 1.2, 7) {
                    return c;
                }
                // El aviso de peligro.
                let q = [u, y - 18.0];
                let (r, t) = (q[0].hypot(q[1]), (q[0].atan2(q[1]) / TAU * 3.0).rem_euclid(1.0));
                if r < 0.5 || ((0.8..2.45).contains(&r) && (t - 0.5).abs() > 0.25) || (2.75..3.05).contains(&r) {
                    return GRAPH.at(0.3 + (chance(d.s.x, d.s.y, 4) - 0.5) * 0.14);
                }
                if y < 11.8 && a < 0.1 { LINEN.at(0.06) } else { white(0.78) }
            }
            On::Sleeve(k) => {
                if k > 0.0 && d.outer() {
                    if let Some(c) = splat([0.3, 16.6], 0.95, 4) {
                        return c;
                    }
                }
                if (y - 14.2).abs() < 0.09 { LINEN.at(0.14) } else { white(0.78) }
            }
            _ => white(0.7),
        }
    });
    let z = c.half[1];
    let b = of(&mut m, "lexPrenda");
    for (i, r) in [SKY, RED, INK].into_iter().enumerate() {
        raised(b, z, [2.65 + i as f32 * 0.5, 20.1 + (i % 2) as f32 * 0.2], [0.28, 1.0], 0.18, &solid(r, 0.56, 3));
    }
    // El carné y el tubo de ensayo.
    raised(b, z, [-2.9, 18.6], [1.5, 1.9], 0.1, &brush(|s| if s.edge() { GREY.at(0.6) } else if s.y < 3 { SILK.at(0.56) } else if s.x < s.w / 2 && s.y < s.h - 2 { LEATHER.at(0.8) } else if s.y % 2 == 0 { GREY.at(0.4) } else { LINEN.at(0.94) }));
    raised(b, z, [-3.2, 11.0], [0.62, 2.4], 0.36, &brush(|s| if s.y < 3 { rgb(0xDCEFF6) } else { ACID.glow(if (s.x + s.y * 3) % 7 == 0 { 0.94 } else { 0.62 }) }));
    raised(b, z, [-3.2, 12.35], [0.72, 0.4], 0.42, &solid(WOOD, 0.6, 3));
    // La trabilla de la espalda.
    b.block([0.0, 13.2, z + 0.06], [5.0, 1.0, 0.14], &brush(|s| if s.edge() { LINEN.at(0.2) } else if (s.x - 3).abs() < 2 || (s.x - s.w + 4).abs() < 2 { GREY.at(0.5) } else { LINEN.at(0.84) }));
    collar(&mut m, 1.2, 0.3, |a| LINEN.at(if a.v.abs() > 0.8 { 0.24 } else { 0.8 + daylight(a.spot.face) }));
    m
}

// --- nubes ---

/// Una nube de tinta: lo lejos que queda el punto de su borde (con menos de 0, dentro).
fn puff([x, y]: P2) -> f32 {
    const BALLS: [[f32; 3]; 6] = [[0.0, 0.05, 0.95], [1.05, -0.1, 0.72], [-1.05, -0.05, 0.78], [0.45, 0.72, 0.66], [-0.45, 0.6, 0.6], [-2.0, -0.42, 0.42]];
    let round = BALLS.iter().map(|b| (x - b[0]).hypot(y - b[1]) - b[2]).fold(f32::MAX, f32::min);
    // Plana por debajo, con la cola hacia un lado.
    let tail = craft::near(&[[-1.6, -0.62], [1.2, -0.66], [2.5, -0.5]], [x, y]).0 - 0.2;
    round.max(-0.72 - y).min(tail)
}
/// Abrigo de nubes: negro, largo y de cuello alto, con nubes carmesí de contorno claro.
pub fn clouds() -> Model {
    let c = Cut { half: [4.66, 2.72], hem: 1.6, cuff: 12.5, sleeve: 5.1, ..LONG };
    let mut m = sew(c, |d| {
        let ([u, y], a) = (d.p(), d.u.abs());
        let puffs: &[[f32; 4]] = match d.on {
            On::Front => &[[-2.5, 18.7, 0.86, 1.0], [2.6, 14.9, 0.8, -1.0], [-2.7, 8.6, 0.94, -1.0], [2.8, 5.2, 0.8, 1.0]],
            On::Back => &[[0.1, 17.9, 1.5, 1.0], [-2.8, 10.6, 0.86, -1.0], [2.5, 7.0, 1.0, 1.0], [-2.6, 4.0, 0.7, 1.0]],
            On::Sleeve(k) if d.outer() && k > 0.0 => &[[0.0, 20.0, 0.72, 1.0], [0.1, 15.2, 0.66, -1.0]],
            On::Sleeve(_) if d.outer() => &[[0.0, 18.4, 0.74, -1.0]],
            _ => &[],
        };
        for [x, h, k, way] in puffs {
            let q = [(u - x) / k * way, (y - h) / k];
            let far = puff(q) * k;
            if far < 0.0 {
                // Dos volutas por dentro.
                let curl = |c: P2, r: f32| ((q[0] - c[0]).hypot(q[1] - c[1]) - r).abs() < 0.1 / k && (q[1] - c[1] > -0.1 || q[0] - c[0] < 0.0);
                return if curl([0.15, 0.1], 0.46) || curl([-1.0, -0.05], 0.36) { SILK.at(0.22) } else { SILK.at(0.6 + q[1] * 0.16) };
            }
            if far < 0.19 {
                return LINEN.at(0.8);
            }
        }
        match d.on {
            On::Front if a < 0.1 => CLOAK.at(0.05),
            On::Front if a < 0.24 => CLOAK.at(0.72),
            On::Sleeve(_) if y < 12.9 => SILK.at(0.46),
            _ if y < 2.0 => SILK.at(0.46),
            _ => d.cloth(CLOAK, 0.5),
        }
    });
    // El cuello, alto y abierto por delante: tapa la boca.
    hoop(of(&mut m, "lexCuello"), [0.0, 24.6, 0.1], [5.0, 0.0, 0.0], [0.0, 0.0, 5.0], 18, [-0.205, 0.705], [3.6, 0.35], |a| {
        let rim = a.v.abs() > 0.88;
        if a.spot.face == Face::North { SILK.at(0.44) } else if rim || a.t < 0.02 || a.t > 0.98 { SILK.at(0.56) } else { CLOAK.at(0.5 + daylight(a.spot.face) + (a.d * 1.1).sin() * 0.05) }
    });
    m
}
