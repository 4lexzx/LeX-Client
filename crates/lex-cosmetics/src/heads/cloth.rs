//! Bandanas: una cinta alrededor de la cabeza, el nudo atrás y dos puntas de tela
//! con peso propio.

use std::sync::Arc;

use super::hats::loosely;
use super::*;
use crate::model::Paint;

/// Píxeles por unidad de las que llevan el logo.
const FINE: f32 = 12.0;
/// Media cinta: justo por fuera de un casco.
const HALF: f32 = 5.08;
const LOW: f32 = 28.7;
const TALL: f32 = 2.4;
/// Lo largo de cada trozo de las puntas.
const PART: f32 = 2.35;

const INKCLOTH: Ramp = Ramp([0x09090C, 0x121217, 0x1D1D25, 0x2B2B36, 0x42424F, 0x6E6E82]);
const BLOOD: Ramp = Ramp([0x33060A, 0x5C0B13, 0x8E1420, 0xBE2230, 0xE24A48, 0xFF9385]);
const LYNX: Ramp = Ramp([0x06204A, 0x0B3B86, 0x1259C4, 0x2B82EE, 0x68B2FF, 0xBFE2FF]);
const PLATE: Ramp = Ramp([0x39404E, 0x5B6476, 0x838DA1, 0xAEB7C8, 0xD5DBE6, 0xFFFFFF]);
const LINEN: Ramp = Ramp([0x7C808C, 0xA2A6B2, 0xC4C8D2, 0xDFE2E9, 0xF2F4F7, 0xFFFFFF]);

/// Un punto de la tela.
#[derive(Clone, Copy)]
struct Weave {
    /// Lo recorrido a lo largo, en unidades: por la cinta, desde el lado derecho
    /// de la cara; por las puntas, desde el nudo.
    u: f32,
    /// A lo ancho, de −1 (abajo) a 1 (arriba).
    v: f32,
    /// Es una punta, y no la cinta.
    tail: bool,
    time: f32,
}
type Cloth = Arc<dyn Fn(Weave) -> Rgba + Send + Sync>;

/// Lo largo que va un punto de la cinta: da la vuelta a la cabeza sin saltos.
fn around(s: &crate::model::Spot) -> f32 {
    let [x, _, z] = s.at;
    match s.face {
        Face::East => HALF * 3.0 + z,
        Face::South => HALF * 5.0 - x,
        Face::West => HALF * 7.0 - z,
        _ => HALF + x,
    }
}

/// La tela de siempre: hilos, pliegues a lo largo y el borde claro.
fn woven(w: Weave, seed: u32) -> f32 {
    let fold = (w.v * 4.2 + cloud(w.u * 0.22, 0.0, seed) * 5.0).sin() * 0.1;
    let grain = (chance((w.u * 4.0).floor() as i32, (w.v * 5.0).floor() as i32, seed) - 0.5) * 0.1;
    0.48 + fold + grain + if w.v > 0.8 { 0.2 } else if w.v < -0.8 { -0.16 } else { 0.0 }
}

/// La cinta entera. `grain`: cuántos píxeles de la textura hacen uno del dibujo.
/// `lift`: grados de más de las puntas, hacia atrás y a un lado; y `twist`, lo
/// que se separan entre ellas.
fn bandana(m: &mut Model, cloth: &Cloth, grain: i32, hang: Hang, lift: [M; 2], twist: M) {
    m.before.extend(C.hang(hang, lift));
    loosely(m, 0.12, [M::N(0.0), M::N(0.0), M::N(0.0)], M::N(0.0));
    let f = cloth.clone();
    let ring = coarse(
        brush(move |s| {
            if !s.face.side() {
                let [r, g, b, a] = f(Weave { u: s.at[0], v: 0.5, tail: false, time: s.time });
                return mix([r, g, b, a], [0, 0, 0, a], 0.45);
            }
            f(Weave { u: around(s), v: (s.at[1] - LOW) / TALL * 2.0 - 1.0, tail: false, time: s.time })
        }),
        grain,
    );
    let b = of(m, "lexCabeza");
    // Dos vueltas de tela, una montada sobre la otra.
    b.cube([-HALF, LOW, -HALF], [HALF * 2.0, 1.4, HALF * 2.0], &ring).cube([-HALF - 0.14, LOW + 1.25, -HALF - 0.14], [HALF * 2.0 + 0.28, TALL - 1.25, HALF * 2.0 + 0.28], &ring);
    let y = LOW + TALL / 2.0;
    let f = cloth.clone();
    let knot = coarse(brush(move |s| f(Weave { u: 100.0 + s.at[0] + s.at[2], v: (s.at[1] - y) / 1.1, tail: true, time: s.time })), grain);
    b.cube([-0.95, y - 0.95, HALF - 0.1], [1.9, 1.9, 1.35], &knot);
    b.block([0.0, y, HALF + 1.1], [1.0, 2.2, 0.75], &knot);
    for k in [1.0, -1.0] {
        // Las orejas del nudo.
        b.block([k * 1.35, y + 0.35, HALF + 0.55], [1.5, 1.15, 0.65], &knot).spun([k * 0.6, y, HALF + 0.5], [0.0, k * -16.0, k * -24.0]);
    }
    for (k, side) in SIDES {
        let mut parent = "lexCabeza".to_string();
        for i in 0..hang.links {
            let p = [k * 0.62, y - 0.3 - i as f32 * PART, HALF + 0.75 + if k > 0.0 { 0.0 } else { 0.22 }];
            let me = format!("lexCinta{side}{i}");
            let [x, z] = C.link(i);
            let b = m.bone(&me, &parent, p);
            // Una va un poco por detrás de la otra, para que no sean dos copias.
            let late = if k > 0.0 { M::N(0.0) } else { sin(var("p") * 0.8 + i as f32 * 63.0) * (1.4 + i as f32 * 0.7) };
            if i == 0 {
                b.rotates(clamp(x + plumb(), -3.0, 158.0) + late, "", z + (7.0 + &twist) * k);
            } else {
                b.rotates(x + late, &twist * (k * 0.3), z + &twist * (k * -0.22));
            }
            let f = cloth.clone();
            let last = i + 1 == hang.links;
            let from = i as f32 * PART;
            let paint = move |[x, y]: [f32; 2], time: f32| -> Rgba {
                let down = -y;
                // La última acaba en pico, cortada al bies.
                if last && down > PART - 0.2 + (x * k + 1.0) * 0.55 - 0.6 {
                    return CLEAR;
                }
                f(Weave { u: from + down, v: x / 1.0 * k, tail: true, time })
            };
            if last {
                let g = grain;
                let step = g as f32 / if g > 1 { FINE } else { GRAIN };
                let square = move |[x, y]: [f32; 2], t: f32| paint([((x / step).floor() + 0.5) * step, ((y / step).floor() + 0.5) * step], t);
                cutout(b, p, [0.0; 3], [[-1.0, -PART - 0.5], [1.0, 0.0]], 0.0, 0.28, if g > 1 { FINE } else { GRAIN }, square);
            } else {
                let paint: Paint = brush(move |s| paint([s.at[0] - p[0], s.at[1] - p[1]], s.time));
                b.cube([p[0] - 1.0, p[1] - PART - 0.12, p[2] - 0.14], [2.0, PART + 0.24, 0.28], &coarse(paint, grain));
            }
            parent = me;
        }
    }
}

/// La chapa de la frente, con sus remaches y el logo en medio, tal cual es.
fn badge(b: &mut Bone, plate: Ramp, base: f32, rim: Ramp) {
    const SIDE: usize = 38;
    let art = logo(SIDE);
    cutout(b, [0.0, LOW + TALL / 2.0 + 0.1, -HALF - 0.36], [0.0; 3], [[-4.25, -2.0], [4.25, 2.0]], 0.0, 0.56, FINE, move |[x, y], _| {
        let half = SIDE as f32 / FINE / 2.0;
        if x.abs() < half && y.abs() < half {
            let c = art.at((((x + half) * FINE) as usize).min(SIDE - 1), (((half - y) * FINE) as usize).min(SIDE - 1));
            if c[3] > 100 {
                return [c[0], c[1], c[2], 255];
            }
        }
        // El metal, con los píxeles grandes de lo demás.
        let [x, y] = [x, y].map(|v| ((v * GRAIN).floor() + 0.5) / GRAIN);
        let a = x.abs();
        let tall = if a < 2.0 { 2.0 } else { (2.0 - (a - 2.0)).max(1.25) };
        let inside = (tall - y.abs()).min(4.25 - a).min(5.0 - a - y.abs() * 0.6);
        if inside < 0.0 {
            CLEAR
        } else if inside < 0.25 {
            rim.at(if y > 0.0 { 0.9 } else { 0.6 })
        } else if (a - 3.38).abs() < 0.26 && y.abs() < 0.26 {
            rim.at(if y > 0.0 { 0.98 } else { 0.72 })
        } else {
            // Cepillado, con un brillo en diagonal.
            let shine = if (a + y).rem_euclid(3.1) < 0.4 { 0.12 } else { 0.0 };
            plate.at(base + shine + (chance((y * GRAIN) as i32, 0, 8) - 0.5) * 0.08 - if inside < 0.5 { 0.1 } else { 0.0 })
        }
    });
}

/// Luces que corren por la cinta, una detrás de otra. `x`: cuántas vueltas lleva.
fn chase(m: &mut Model, x: &M, on: &M, color: Rgba) {
    const N: usize = 16;
    for i in 0..N {
        let (side, part) = (i / 4, (i % 4) as f32);
        let l = HALF * 2.0 + 0.3;
        let b = m.bone(&format!("lexLuz{i}"), "lexCabeza", [0.0, LOW, 0.0]).turn([0.0, side as f32 * -90.0, 0.0]);
        let gone = rest(x - i as f32 / N as f32 + 1.0, 1.0);
        b.scales(shown(both(below(gone, 0.26), below(0.05, on))));
        b.cube([-l / 2.0 + part * l / 4.0, LOW + 0.95, -HALF - 0.26], [l / 4.0, 0.5, 0.3], &plain(color));
    }
}

/// Roja: una ráfaga le levanta las puntas y las sacude.
pub fn red() -> Model {
    let mut m = base("head-band", 4.0);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.04, 0.2, 0.7, 0.96) * C.now()));
    let cloth: Cloth = Arc::new(|w: Weave| {
        // Pañuelo: puntos y rombos negros en el centro.
        let (a, b) = ((w.u * 0.62).rem_euclid(1.0) - 0.5, w.v);
        let spot = a.abs() * 1.6 + (b * 0.62).abs();
        if spot < 0.24 { rgb(0x16080A) } else if (0.42..0.56).contains(&spot) { BLOOD.at(0.95) } else { BLOOD.at(woven(w, 5)) }
    });
    let whip = own(0) * (sin(life() * 640.0) * 13.0);
    bandana(&mut m, &cloth, 1, RIBBON, [own(0) * 82.0 + whip, own(0) * sin(life() * 410.0) * 16.0], own(0) * 9.0);
    // El viento, en rayas.
    for i in 0..5 {
        let f = i as f32;
        let x = rest(life() * (1.7 + f * 0.21) + f * 0.37, 1.0);
        let at = [f * 2.4 - 4.8, 27.0 + (f * 2.7) % 6.0, -5.0];
        let b = m.bone(&format!("lexRafaga{i}"), "lexCabeza", at);
        b.moves("", sin(&x * 360.0) * 0.5, &x * 19.0);
        b.scales(grown(own(0) * sin(&x * 180.0)));
        b.block([at[0] * 1.5, at[1], at[2]], [0.2, 0.2, 3.4], &plain(lit(0xFFD9D2)));
    }
    m
}

/// Negra LeX: una luz azul da vueltas por la cinta y baja por las puntas.
pub fn lex() -> Model {
    let mut m = base("head-bandlex", 4.4);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.03, 0.1, 0.9, 0.98) * C.now()));
    m.before.push(C.set(1, keys(&c, &[(0.03, 0.0), (0.92, 3.0)])));
    let cloth: Cloth = Arc::new(|w: Weave| if (0.28..0.62).contains(&w.v.abs()) && w.tail || !w.tail && (w.v + 0.1).abs() < 0.14 { SKY.at(0.5) } else { INKCLOTH.at(woven(w, 9)) });
    bandana(&mut m, &cloth, 3, RIBBON, [own(0) * (22.0 + sin(life() * 260.0) * 12.0), M::N(0.0)], M::N(0.0));
    badge(of(&mut m, "lexCabeza"), PLATE, 0.62, PLATE);
    chase(&mut m, &own(1), &own(0), lit(0x6CC4FF));
    for (_, side) in SIDES {
        for i in 0..RIBBON.links {
            let p = of(&mut m, &format!("lexCinta{side}{i}")).pivot;
            let b = m.bone(&format!("lexBrillo{side}{i}"), &format!("lexCinta{side}{i}"), p);
            let gone = rest(own(1) * 1.7 - i as f32 * 0.16 + 1.0, 1.0);
            b.scales(shown(both(below(gone, 0.24), below(0.05, own(0)))));
            b.cube([p[0] - 0.34, p[1] - PART, p[2] - 0.24], [0.68, PART, 0.48], &plain(lit(0x9BD8FF)));
        }
    }
    let at = [0.0, 30.7, -5.9];
    super::helms::glint(&mut m, "lexDestello", "lexCabeza", at, 4.6, 0x9BD8FF, arc(&c, 0.86, 0.9, 0.91, 0.99) * C.now());
    m
}

/// Azul LeX: salta la electricidad por la cinta.
pub fn blue() -> Model {
    let mut m = base("head-bandblue", 3.8);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.04, 0.12, 0.84, 0.96) * C.now()));
    let cloth: Cloth = Arc::new(|w: Weave| {
        // Un rayo claro a lo largo de la tela.
        let zig = ((w.u * 0.42).rem_euclid(1.0) - 0.5).abs() * 2.0 - 0.5;
        if (w.v * 0.62 - zig * 0.7).abs() < 0.13 { LYNX.at(0.92) } else { LYNX.at(woven(w, 13) - 0.08) }
    });
    bandana(&mut m, &cloth, 3, RIBBON, [own(0) * (34.0 + buzz(1900.0, 0.0) * 9.0), own(0) * buzz(1500.0, 80.0) * 9.0], own(0) * 14.0);
    badge(of(&mut m, "lexCabeza"), INKCLOTH, 0.26, LINEN);
    // Rayos: cada uno sale un instante, y nunca los mismos seguidos.
    for i in 0..7 {
        let f = i as f32;
        let (s, co) = (f * 0.9 + 0.5).sin_cos();
        let at = [s * 6.4, 30.0, -co * 6.4];
        let b = m.bone(&format!("lexRayo{i}"), "lexCabeza", at);
        let flick = sin(life() * (870.0 + f * 131.0) + f * 77.0) * sin(life() * (533.0 + f * 89.0) + f * 41.0);
        b.scales(shown(both(below(0.42, flick), below(0.3, own(0)))));
        b.rotates("", "", floor(life() * 9.0) * 70.0);
        let line = [plus(at, [-0.8, -3.0, 0.4]), plus(at, [0.7, -1.2, 0.0]), plus(at, [-0.5, -0.3, 0.2]), plus(at, [0.8, 1.6, -0.2]), plus(at, [0.1, 3.2, 0.3])];
        limb(b, &line, BACK, |t| [0.42 * (1.0 - (t - 0.5).abs()); 2], |a| if a.v.abs() < 0.5 { lit(0xFFFFFF) } else { lit(0x8FD0FF) });
    }
    sparks(&mut m, "lexChispa", "lexCabeza", [0.0, 30.5, -5.8], 3, 3.0, 0.4, [lit(0xBFE2FF), lit(0x68B2FF)], own(0));
    m
}

/// Blanca LeX: las puntas giran como una hélice.
pub fn white() -> Model {
    let mut m = base("head-bandwhite", 4.4);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.05, 0.22, 0.72, 0.95) * C.now()));
    let cloth: Cloth = Arc::new(|w: Weave| {
        // Pinceladas azules en los bordes.
        let brushed = cloud(w.u * 0.9, 3.0, 4) * 0.3;
        if w.v < -0.52 + brushed && w.v > -0.86 { LYNX.at(0.55) } else { LINEN.at(woven(w, 17) + 0.12) }
    });
    let turn = life() * 560.0;
    bandana(&mut m, &cloth, 3, RIBBON, [own(0) * (74.0 + sin(&turn) * 34.0), own(0) * cos(&turn) * 38.0], own(0) * 12.0);
    badge(of(&mut m, "lexCabeza"), LINEN, 0.72, LYNX);
    for i in 0..6 {
        let f = i as f32;
        let b = m.bone(&format!("lexGota{i}"), "lexCabeza", [0.0, 29.6, 10.0]);
        b.rotates("", "", &turn * 0.6 + f * 60.0);
        b.scales(grown(own(0) * (0.75 + sin(life() * 300.0 + f * 70.0) * 0.25)));
        b.block([4.0 + (i % 2) as f32 * 1.4, 29.6, 10.0 + f * 0.8], [0.5; 3], &plain(if i % 2 == 0 { lit(0x68B2FF) } else { lit(0xFFFFFF) }));
    }
    m
}

/// RGB: los colores corren por la tela sin parar. A ratos estalla en píxeles.
pub fn rgb_band() -> Model {
    let mut m = base("head-bandrgb", 4.0);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.04, 0.16, 0.78, 0.96) * C.now()));
    let cloth: Cloth = Arc::new(|w: Weave| {
        // 40 unidades de vuelta: tres arcoíris enteros, y sigue igual al repetir.
        let h = w.u * 3.0 / (HALF * 8.0) - w.time;
        let shade = if w.v.abs() > 0.8 { 0.34 } else { 1.0 };
        let [r, g, b, _] = hsv((h * 18.0).floor() / 18.0, 0.82, shade);
        if w.v.abs() > 0.8 { [r / 2, g / 2, b / 2, 255] } else { [r, g, b, 2] }
    });
    bandana(&mut m, &cloth, 1, RIBBON, [own(0) * (46.0 + sin(life() * 330.0) * 26.0), own(0) * sin(life() * 250.0) * 12.0], own(0) * 10.0);
    for i in 0..18 {
        let f = i as f32;
        let x = rest(&c * 3.0 + f / 18.0, 1.0);
        let (s, co) = (f * 2.4).sin_cos();
        let at = [s * 5.6, 30.0, co * 5.6];
        let b = m.bone(&format!("lexPixel{i}"), "lexCabeza", at);
        b.moves(&x * (s * 5.0), &x * (6.5 + (f * 1.7) % 4.0) - &x * &x * 6.0, &x * (co * 5.0));
        b.rotates(&x * 300.0, &x * 260.0, "");
        b.scales(grown(own(0) * (1.0 - &x) * min(&x * 9.0, 1.0)));
        let [r, g, bl, _] = hsv(f / 18.0, 0.85, 1.0);
        b.block(at, [0.75; 3], &plain([r, g, bl, 2]));
    }
    m
}

/// Glitch: la tela se corta en tiras que saltan de sitio, en cian y magenta.
pub fn glitch() -> Model {
    let mut m = base("head-bandglitch", 3.6);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.02, 0.06, 0.9, 0.97) * C.now()));
    // Salta a otro sitio unas doce veces por segundo, y descansa a ratos.
    let hop = |k: f32| {
        let n = floor(life() * 12.0);
        sin(&n * (k * 57.3 + 91.0)) * pick(below(sin(&n * 47.0), 0.35), 1.0, 0.0)
    };
    for i in 0..3 {
        m.before.push(C.set(1 + i, own(0) * hop(i as f32 + 1.0)));
    }
    let cloth: Cloth = Arc::new(|w: Weave| {
        // Bloques sueltos que cambian con cada dibujo.
        let n = (w.time * 8.0) as i32;
        let (x, y) = ((w.u * 0.8).floor() as i32, ((w.v + 1.0) * 2.5) as i32);
        let r = chance(x + n * 31, y, 7);
        if r > 0.94 { lit(0x18F0FF) } else if r > 0.89 { lit(0xFF2BD6) } else if r > 0.875 { lit(0xFFFFFF) } else if y % 2 == 0 && chance(y, n, 3) > 0.8 { INKCLOTH.at(0.8) } else { INKCLOTH.at(woven(w, 19) - 0.04) }
    });
    bandana(&mut m, &cloth, 1, RIBBON, [own(1) * 42.0, own(2) * 26.0], own(3) * 16.0);
    // Las copias descolocadas.
    for (i, (color, high, off)) in [(0x18F0FF, LOW + 1.55, 1.0), (0xFF2BD6, LOW + 0.75, -1.0), (0x18F0FF, LOW + 0.1, 0.7)].into_iter().enumerate() {
        let b = m.bone(&format!("lexTira{i}"), "lexCabeza", [0.0, high, 0.0]);
        b.moves(own(i + 1) * 2.6 + own(0) * (off * 0.35), "", own((i + 1) % 3 + 1) * 1.8);
        b.scales(shown(below(0.1, own(0))));
        let l = HALF * 2.0 + 0.5;
        b.cube([-l / 2.0, high, -l / 2.0], [l, 0.62, l], &brush(move |s| if chance(s.x / 5 + i as i32 * 9, s.face as i32, 3) > 0.45 { lit(color) } else { CLEAR })).only(&[Face::North, Face::South, Face::East, Face::West]);
    }
    for i in 0..6 {
        let f = i as f32;
        let (s, co) = (f * 1.15 + 0.4).sin_cos();
        let at = [s * 6.8, 29.0 + (f * 1.9) % 4.0, -co * 6.8];
        let b = m.bone(&format!("lexRuido{i}"), "lexCabeza", at);
        b.moves(own(i % 3 + 1) * 3.0, own((i + 1) % 3 + 1) * 2.0, "");
        b.scales(shown(both(below(0.1, own(0)), below(0.0, own((i + 2) % 3 + 1)))));
        b.block(at, [1.7 - (i % 3) as f32 * 0.4, 0.5, 0.5], &plain(lit([0x18F0FF, 0xFF2BD6, 0xFFFFFF][i % 3])));
    }
    m
}

/// Calaveras: a las de la tela se les encienden los ojos de una en una, y la de
/// la frente se ríe.
pub fn bones() -> Model {
    let mut m = base("head-bandskull", 4.4);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.05, 0.12, 0.88, 0.96) * C.now()));
    m.before.push(C.set(1, max(sin((&c - 0.42) * 3300.0), 0.0) * arc(&c, 0.4, 0.44, 0.8, 0.86) * C.now()));
    const ART: &[&str] = &[".####.", "######", "#..#..", "##.###", ".####.", ".#.#.#"];
    const INK_ON: &[(char, Rgba)] = &[('#', rgb(0xE9E2CF))];
    let print = letters(ART, INK_ON, [0.0, 0.0], 0.25);
    let cloth: Cloth = Arc::new(move |w: Weave| {
        // Una calavera cada tres unidades, menos donde va la de verdad.
        let near_front = !w.tail && (w.u - HALF).abs() < 1.9;
        let u = (w.u + 0.35).rem_euclid(2.54) - 1.27;
        let p = if w.tail { print([w.v * 1.0, -u]) } else { print([u, w.v * 1.05]) };
        if p[3] > 0 && !near_front { p } else { INKCLOTH.at(woven(w, 23) - 0.02) }
    });
    bandana(&mut m, &cloth, 1, RIBBON, [own(1) * 34.0 + own(0) * 12.0, M::N(0.0)], own(1) * 8.0);
    skull(&mut m, "lexCalavera", "lexCabeza", [0.0, 30.2, -5.7], 0.72, 0.55, BONE, [0xFF3A1A, 0xFFD27A]);
    of(&mut m, "lexCalaveraBoca").rotates(own(1) * -26.0, "", "").moves("", own(1) * -0.35, "");
    of(&mut m, "lexCalaveraOjos").scales(grown(own(0) * clamp((&c - 0.3) * 9.0, 0.0, 1.0)));
    of(&mut m, "lexCalavera").rotates(own(1) * 8.0, "", own(1) * sin(life() * 500.0) * 6.0);
    // Los ojos de las de los lados, por turnos.
    for side in 1..4usize {
        for j in 0..4 {
            let u = side as f32 * HALF * 2.0 / 2.54;
            let first = (u.ceil() + j as f32) * 2.54 + 1.27 - 0.35 - side as f32 * HALF * 2.0;
            if !(0.8..HALF * 2.0 - 0.8).contains(&first) || (side == 2 && (first - HALF).abs() < 2.2) {
                continue;
            }
            let i = (side - 1) * 4 + j;
            let b = m.bone(&format!("lexBrasa{i}"), "lexCabeza", [0.0, 30.0, 0.0]).turn([0.0, side as f32 * -90.0, 0.0]);
            let x = first - HALF;
            let on = i as f32 / 12.0 * 0.4;
            b.scales(grown(arc(&c, 0.08 + on, 0.1 + on, 0.86, 0.92) * C.now()));
            for o in [-0.32, 0.38] {
                b.block([x + o, LOW + TALL / 2.0 + 0.16, -HALF - 0.12], [0.36, 0.36, 0.2], &plain(lit(0xFF4A22)));
            }
        }
    }
    m
}
