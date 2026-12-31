//! Capas. Las de siempre conservan su dibujo original en alta resolución; lo
//! nuevo es cómo se mueven: ocho tiras que cuelgan unas de otras y ondean.

use std::collections::HashMap;
use std::f32::consts::TAU;
use std::sync::LazyLock;

mod beasts;
mod places;
mod relief;

use crate::body::{decode, shrink};
use crate::forge::Thing;
use crate::model::{Face, Model, Paint, Picture, Rgba, Sheet};
use crate::paint::{chance, hsv, mix, smoke};
use crate::spread;

/// Píxeles por unidad del modelo, como los dibujos originales.
pub const DENSITY: f32 = 12.0;
/// El dibujo por fuera.
const W: usize = 120;
const H: usize = 192;
/// Canto y forro, a los lados del dibujo en la misma textura.
const EDGE: usize = 6;
const LINING: usize = 12;
const STRIPS: usize = 8;

pub enum Art {
    /// Dibujo original: canto, exterior, canto y forro, y un momento debajo de otro.
    Saved(&'static [u8]),
    /// El mismo con otros colores.
    Tinted(&'static [u8], fn(Rgba) -> Rgba),
    /// Hecho con fórmulas: posición en píxeles y momento de la animación.
    Painted(fn(f32, f32, f32) -> Rgba),
    /// Con muchas piezas: para cada momento las coloca una vez y luego pinta.
    Scene(fn(f32) -> Shot),
}

/// Un momento de la animación listo para pintarse, punto a punto.
type Shot = Box<dyn Fn(f32, f32) -> Rgba + Sync>;

pub struct Cape {
    pub id: &'static str,
    pub name: &'static str,
    pub art: Art,
    pub frames: usize,
    pub fps: f32,
}

impl Cape {
    /// La textura de cada momento: canto, exterior, canto y forro estrecho.
    pub fn pictures(&self) -> Vec<Picture> {
        self.some(usize::MAX)
    }
    /// Los primeros `most` momentos.
    fn some(&self, most: usize) -> Vec<Picture> {
        let full = EDGE + W + EDGE + LINING;
        match &self.art {
            Art::Saved(png) | Art::Tinted(png, _) => {
                let Some(all) = decode(png) else { return vec![Picture::new(full, H)] };
                let tint = if let Art::Tinted(_, f) = &self.art { Some(f) } else { None };
                (0..(all.h / H).max(1).min(most))
                    .map(|f| {
                        let mut p = Picture::new(full, H);
                        for y in 0..H {
                            for x in 0..full {
                                let from = if x < EDGE + W + EDGE { x } else { 2 * EDGE + W + (x - 2 * EDGE - W) * W / LINING + 5 };
                                let c = all.at(from, f * H + y);
                                p.px[y * full + x] = tint.map_or(c, |t| t(c));
                            }
                        }
                        p
                    })
                    .collect()
            }
            Art::Painted(_) | Art::Scene(_) => {
                let shot = |t: f32| -> Shot {
                    match self.art {
                        Art::Scene(f) => f(t),
                        Art::Painted(f) => Box::new(move |x, y| f(x, y, t)),
                        _ => Box::new(|_, _| [0; 4]),
                    }
                };
                let start = shot(0.0);
                spread(self.frames.min(most), |i| {
                    let f = shot(i as f32 / self.frames as f32);
                    let mut p = Picture::new(full, H);
                    for y in 0..H {
                        for x in 0..EDGE + W + EDGE {
                            // Cuatro muestras por píxel: bordes suaves.
                            let mut sum = [0u32; 3];
                            for (dx, dy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                                let c = f((x as f32 - EDGE as f32 + dx).clamp(0.0, W as f32 - 0.01), y as f32 + dy);
                                for (s, c) in sum.iter_mut().zip(c) {
                                    *s += u32::from(c);
                                }
                            }
                            let dim = if x < EDGE || x >= EDGE + W { 3 } else { 4 };
                            p.px[y * full + x] = [(sum[0] * dim / 16) as u8, (sum[1] * dim / 16) as u8, (sum[2] * dim / 16) as u8, 255];
                        }
                        // Forro: el tono medio de la fila, muy oscuro.
                        let row = start(W as f32 / 2.0, y as f32);
                        for x in 0..LINING {
                            let k = 0.2 + (x as f32 * 1.1).sin() * 0.03;
                            p.px[y * full + EDGE + W + EDGE + x] = [0, 1, 2].map(|i| (f32::from(row[i]) * k + 9.0) as u8).into_iter().chain([255]).collect::<Vec<_>>().try_into().unwrap_or_default();
                        }
                    }
                    p
                })
            }
        }
    }

    /// El modelo con su textura: todas comparten la misma forma.
    pub fn sheet(&self) -> Sheet {
        self.sheet_of(self.pictures())
    }
    /// Con un solo momento.
    pub fn still(&self) -> Sheet {
        self.sheet_of(self.some(1))
    }
    fn sheet_of(&self, frames: Vec<Picture>) -> Sheet {
        let mut places = HashMap::new();
        for i in 0..STRIPS {
            let (y, h) = (i * H / STRIPS, H / STRIPS);
            places.insert((i, 0, Face::South), [EDGE, y, W, h]);
            places.insert((i, 0, Face::North), [2 * EDGE + W, y, LINING, h]);
            places.insert((i, 0, Face::East), [0, y, EDGE, h]);
            places.insert((i, 0, Face::West), [EDGE + W, y, EDGE, h]);
        }
        Sheet { size: [frames[0].w, frames[0].h], places, frames, density: DENSITY }
    }
}

/// Ocho tiras. Cada una gira por su cara de fuera: así el dibujo nunca se abre.
pub fn model() -> Model {
    let nothing: Paint = std::sync::Arc::new(|_| [0; 4]);
    let mut m = chain();
    for (i, b) in m.bones.iter_mut().enumerate() {
        b.cube([-5.0, 22.0 - 2.0 * i as f32, 2.25], [10.0, 2.0, 0.5], &nothing);
    }
    m
}
/// Los huesos de las tiras, sin nada puesto.
fn chain() -> Model {
    let mut m = Model::new();
    for i in 0..STRIPS {
        let top = 24.0 - 2.0 * i as f32;
        let parent = if i == 0 { "body".into() } else { format!("lexCapa{}", i - 1) };
        let b = m.bone(&format!("lexCapa{i}"), &parent, [0.0, top, 2.75]);
        // Cada tira gira lo que se separa de la de arriba.
        let bend = |axis: char| if i == 0 { format!("variable.lex_{axis}0") } else { format!("variable.lex_{axis}{i} - variable.lex_{axis}{}", i - 1) };
        b.rotates(bend('c'), "", bend('d'));
    }
    m
}

/// Lo que valen al principio. `lex_tela` dice si es de tela; con 0 es de una
/// pieza, como la del juego; `lex_pesa`, cuántas tiras aprieta lo que lleves encima.
pub fn start() -> Vec<String> {
    std::iter::once("variable.lex_tela = 1; variable.lex_cx = 5; variable.lex_pesa = 0;".to_string()).chain((0..STRIPS).map(|i| format!("variable.lex_c{i} = 5; variable.lex_d{i} = 0;"))).collect()
}
/// Lo que mueve las capas, en cada fotograma: cada tira persigue a la de arriba
/// con retraso, y el aire las ondula. Si no es de tela, van todas con la primera.
pub fn physics() -> Vec<String> {
    let mut out = vec![
        // Cuánto la levanta el movimiento: correr, caer, agacharse, nadar. De pie
        // la mueve el aire, y con alas, también cada aleteo.
        "variable.lex_cx = math.clamp(5.5 + variable.lex_tela * (math.sin(query.life_time * 41) * 1.6 + math.max(variable.lex_e * math.sin(variable.lex_b - 40), 0) * ((variable.lex_i1 ?? 0) > 0 ? 6 : 1.5)) + (variable.lex_v * 48 + variable.lex_f * 0.9) * (1 - variable.lex_n) + variable.lex_s * 14 + variable.lex_l * 10, 2, 112);".to_string(),
    ];
    for i in 0..STRIPS {
        // Debajo de algo que pesa casi no se levanta; la primera que asoma, sí.
        let from = if i == 0 { "(variable.lex_pesa > 0 ? math.min(variable.lex_cx, 8.5) : variable.lex_cx)".into() } else { format!("(variable.lex_pesa == {i} ? math.min(variable.lex_cx, 50) : variable.lex_c{})", i - 1) };
        let speed = 13.0 - i as f32 * 0.7;
        let whole = |axis: char| if i == 0 { String::new() } else { format!("!variable.lex_tela ? variable.lex_{axis}0 : ") };
        let wave = format!("variable.lex_tela * math.sin(variable.lex_p - {}) * ({:.1} + variable.lex_v * {:.1})", i * 46, 0.9 + i as f32 * 0.6, 1.3 + i as f32 * 0.8);
        out.push(format!("variable.lex_c{i} = {}variable.lex_c{i} + ({from} * {:.2} + {wave} - variable.lex_c{i}) * math.min(query.delta_time * {speed:.1}, 1);", whole('c'), if i == 0 { 1.0 } else { 0.97 }));
        let from = if i == 0 { "(variable.lex_y + variable.lex_tela * math.sin(query.life_time * 53) * 1.4)".into() } else { format!("variable.lex_d{}", i - 1) };
        out.push(format!("variable.lex_d{i} = {}variable.lex_d{i} + ({from} - variable.lex_d{i}) * math.min(query.delta_time * {:.1}, 1);", whole('d'), speed * 0.8));
    }
    // Lo vuelve a decir en cada fotograma quien pese.
    out.push("variable.lex_pesa = 0;".into());
    out
}

// --- dibujos nuevos, a la misma resolución que los originales ---

fn c(v: u32) -> Rgba {
    [(v >> 16) as u8, (v >> 8) as u8, v as u8, 255]
}
/// Mezcla suave entre varios colores repartidos de 0 a 1.
fn blend(stops: &[(f32, u32)], t: f32) -> Rgba {
    let i = stops.iter().rposition(|s| s.0 <= t).unwrap_or(0);
    match (stops.get(i), stops.get(i + 1)) {
        (Some(a), Some(b)) => mix(c(a.1), c(b.1), (t - a.0) / (b.0 - a.0).max(1e-4)),
        (Some(a), None) => c(a.1),
        _ => [0; 4],
    }
}
fn over(base: Rgba, light: u32, a: f32) -> Rgba {
    mix(base, c(light), a)
}

/// El logo de LeX, a un ancho dado.
static LOGO: LazyLock<Picture> = LazyLock::new(|| decode(include_bytes!("../assets/logo.png")).map(|p| shrink(&p, 92, 92)).unwrap_or_default());

/// Pone el logo sobre un fondo, tal cual o con otros colores.
fn emblem(back: Rgba, x: f32, y: f32, top: f32, tint: impl Fn(Rgba) -> Rgba) -> Rgba {
    let (i, j) = (x - 14.0, y - top);
    if !(0.0..92.0).contains(&i) || !(0.0..92.0).contains(&j) {
        return back;
    }
    let p = LOGO.at(i as usize, j as usize);
    let mut front = tint(p);
    front[3] = 255;
    mix(back, front, f32::from(p[3]) / 255.0)
}

/// Marco fino de color, como el de las capas con el lince.
fn framed(x: f32, y: f32, a: u32, b: u32, inside: Rgba) -> Rgba {
    let d = x.min(W as f32 - x).min(H as f32 - y);
    if d < 4.0 { mix(c(a), c(b), y / H as f32) } else if d < 5.5 { over(inside, 0x000000, 0.45) } else { inside }
}

/// Cambia el tono de un color sin tocar su luz.
fn hue(p: Rgba, by: f32, sat: f32) -> Rgba {
    let v = p.map(|v| f32::from(v) / 255.0);
    let (high, low) = (v[0].max(v[1]).max(v[2]), v[0].min(v[1]).min(v[2]));
    let d = high - low;
    if d < 1e-4 {
        return p;
    }
    let h = if high == v[0] { ((v[1] - v[2]) / d).rem_euclid(6.0) } else if high == v[1] { (v[2] - v[0]) / d + 2.0 } else { (v[0] - v[1]) / d + 4.0 };
    let q = hsv(h / 6.0 + by, (d / high * sat).min(1.0), high);
    [q[0], q[1], q[2], p[3]]
}

fn blue_fire(p: Rgba) -> Rgba {
    // El fuego de siempre, en azul: lo más caliente sigue siendo blanco.
    let l = (f32::from(p[0]) * 0.55 + f32::from(p[1]) * 0.35 + f32::from(p[2]) * 0.1) / 255.0;
    blend(&[(0.0, 0x02040C), (0.18, 0x06143A), (0.38, 0x0B3E9E), (0.58, 0x1F86F0), (0.78, 0x6FD3FF), (1.0, 0xF4FDFF)], l * 1.12)
}
fn emerald(p: Rgba) -> Rgba {
    hue(p, -0.33, 0.95)
}
fn violet_storm(p: Rgba) -> Rgba {
    hue(p, 0.12, 1.5)
}
fn blue_moon(p: Rgba) -> Rgba {
    hue(p, 0.58, 0.8)
}

fn black_hole(x: f32, y: f32, t: f32) -> Rgba {
    let (dx, dy) = (x - 60.0, (y - 92.0) * 0.9);
    let (r, a) = ((dx * dx + dy * dy).sqrt(), dy.atan2(dx));
    let spin = a * 2.0 - r * 0.075 + t * TAU;
    let gas = smoke(r * 0.09 + 7.0, (spin / TAU).rem_euclid(1.0) * 0.0 + spin.sin() * 1.6 + 9.0, 5);
    let arm = ((spin.sin() * 0.5 + 0.5).powf(2.2) * 0.85 + gas * 0.5) * (1.25 - r / 105.0).clamp(0.0, 1.0);
    let mut p = blend(&[(0.0, 0x05030E), (0.22, 0x1C0B45), (0.45, 0x5A1FA8), (0.65, 0xB43BD8), (0.82, 0xFF8AD0), (1.0, 0xFFF0E4)], (arm - 0.16).max(0.0) * 1.15);
    let star = chance(x as i32, y as i32, 91);
    if star > 0.9965 && arm < 0.45 {
        p = over(p, 0xFFFFFF, 0.5 + 0.5 * ((star * 4000.0 + t) * TAU).sin().abs());
    }
    // Anillo de luz y centro negro.
    let ring = (1.0 - ((r - 17.0) / 3.2).abs()).max(0.0);
    p = over(p, 0xFFE9C8, ring);
    p = over(p, 0xFF9AD8, (1.0 - ((r - 21.5) / 6.0).abs()).max(0.0) * 0.55);
    if r < 15.6 { over(c(0x000000), 0xFFE9C8, ((r - 14.4) / 1.2).clamp(0.0, 1.0) * 0.8) } else { p }
}

fn circuit(t: f32) -> Shot {
    // Pistas que nacen del lince y doblan a 45°, con pulsos que las recorren.
    let tracks: [[f32; 6]; 14] = std::array::from_fn(|i| {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let (n, k) = (i as i32, (i / 2) as f32);
        let (x0, y0) = (60.0 + side * (10.0 + k * 6.2), if i % 4 < 2 { 118.0 - k * 5.0 } else { 118.0 });
        let (bend, end) = (128.0 + chance(n, 1, 9) * 26.0, 166.0 + chance(n, 3, 9) * 18.0);
        let out = side * (6.0 + chance(n, 2, 9) * 16.0);
        let head = y0 + ((t * 2.0 + chance(n, 4, 9)).fract()) * (end - y0 + 40.0);
        [x0, y0, bend, out, end, head]
    });
    let glow = 0.82 + (t * TAU).sin() * 0.18;
    Box::new(move |x, y| {
        let mut p = mix(c(0x04121C), c(0x072434), 1.0 - ((x - 60.0).abs() / 90.0));
        if (x as i32) % 12 == 0 || (y as i32) % 12 == 0 {
            p = over(p, 0x0D3A50, 0.4);
        }
        for [x0, y0, bend, out, end, head] in tracks {
            if y <= y0 {
                continue;
            }
            let d = (x - x0 - out * ((y - bend) / 18.0).clamp(0.0, 1.0)).abs();
            if y < end && d < 4.0 {
                let hot = if head > y { (1.0 - (head - y) / 26.0).clamp(0.0, 1.0) } else { 0.0 };
                p = over(p, 0x1C93B4, (1.5 - d).clamp(0.0, 1.0) * 0.8);
                p = over(p, 0xD6FBFF, (1.6 - d).clamp(0.0, 1.0) * hot);
                p = over(p, 0x2BE0FF, (4.0 - d) / 4.0 * hot * 0.6);
            }
            if (y - end).abs() < 3.6 {
                let d = ((x - x0 - out).powi(2) + (y - end).powi(2)).sqrt();
                p = over(p, 0x37D8F5, (1.0 - (d - 2.6).abs()).max(0.0));
            }
        }
        p = emblem(p, x, y, 26.0, |q| mix(q, c(0x34DFFF), 0.28 * glow));
        framed(x, y, 0x2FD6F2, 0x0E7E9E, p)
    })
}

fn waves(x: f32, y: f32, _: f32) -> Rgba {
    // Seigaiha: abanicos de anillos en filas que se tapan.
    let r = 15.0;
    let mut p = c(0x0D2C66);
    for row in 0..30 {
        let cy = row as f32 * r * 0.5 + 4.0;
        let shift = if row % 2 == 0 { 0.0 } else { r };
        let cx = ((x + shift) / (2.0 * r)).floor() * 2.0 * r + r - shift;
        let d = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt();
        if y <= cy + 0.5 && d < r {
            let k = d / r;
            p = blend(&[(0.0, 0x163F8F), (0.20, 0x163F8F), (0.23, 0xE8F1FF), (0.30, 0xE8F1FF), (0.33, 0x1C55B5), (0.50, 0x1C55B5), (0.53, 0xE8F1FF), (0.60, 0xE8F1FF), (0.63, 0x2468CF), (0.84, 0x2468CF), (0.87, 0xF6FAFF), (0.96, 0xF6FAFF), (1.0, 0x0A2350)], k);
        }
    }
    // Sol rojo con el lince.
    let d = ((x - 60.0).powi(2) + (y - 74.0).powi(2)).sqrt();
    p = over(p, 0x0A2350, (54.0 - d).clamp(0.0, 1.0));
    p = mix(p, blend(&[(0.0, 0xF0483E), (1.0, 0xB81E2A)], (y - 24.0) / 100.0), (51.0 - d).clamp(0.0, 1.0));
    if d < 51.0 {
        p = emblem(p, x, y, 28.0, |q| {
            let l = f32::from(q[0]) * 0.3 + f32::from(q[1]) * 0.5 + f32::from(q[2]) * 0.2;
            blend(&[(0.0, 0x3A0A10), (0.35, 0x7A1420), (0.6, 0xFFE9C9), (1.0, 0xFFFFFF)], l / 210.0)
        });
    }
    framed(x, y, 0xF4D27A, 0xB07A22, p)
}

fn snowfall(t: f32) -> Shot {
    let pines: [[f32; 3]; 9] = std::array::from_fn(|i| {
        let n = i as i32;
        [i as f32 * 14.5 + chance(n, 0, 6) * 7.0, 168.0 + chance(n, 1, 6) * 12.0, 0.75 + chance(n, 2, 6) * 0.6]
    });
    let flakes: Vec<[f32; 3]> = (0..70)
        .map(|i| {
            let (a, b, s) = (chance(i, 3, 6), chance(i, 4, 6), 0.7 + chance(i, 5, 6) * 1.5);
            let fall = (b + t * (1.0 + (i % 2) as f32)).fract() * 200.0 - 4.0;
            [a * 120.0 + ((b + t) * TAU).sin() * 4.0, fall, s + 0.6]
        })
        .collect();
    Box::new(move |x, y| {
        let mut p = blend(&[(0.0, 0x071233), (0.5, 0x14306B), (0.78, 0x3E69A8), (1.0, 0x86B2DC)], y / 150.0);
        let d = ((x - 88.0).powi(2) + (y - 34.0).powi(2)).sqrt();
        p = over(p, 0xDCEBFF, (1.0 - d / 46.0).max(0.0).powi(2) * 0.7);
        p = over(p, 0xFFFDF0, (13.0 - d).clamp(0.0, 1.0));
        // Montañas y pinos nevados.
        let ridge = 112.0 + (x * 0.05).sin() * 10.0 + (x * 0.13 + 1.0).sin() * 5.0;
        if y > ridge {
            p = blend(&[(0.0, 0xDCE9FA), (0.35, 0x7FA3D0), (1.0, 0x2F568F)], (y - ridge) / 40.0);
        }
        for [tx, base, k] in pines {
            let up = (base - y) / k;
            if (0.0..58.0).contains(&up) {
                let tier = (up / 15.0).fract();
                let half = (58.0 - up) * 0.26 * (1.12 - tier * 0.45) * k;
                let dx = (x - tx).abs();
                if dx < half {
                    let snow = tier > 0.72 || dx > half - 2.0;
                    p = if snow { c(0xF2F8FF) } else { mix(c(0x0D2B3A), c(0x1B4A52), 1.0 - dx / half.max(0.1)) };
                }
            }
        }
        let ground = 172.0 + (x * 0.07 + 2.0).sin() * 4.0;
        if y > ground {
            p = blend(&[(0.0, 0xFFFFFF), (1.0, 0xBFD6F0)], (y - ground) / 20.0);
        }
        for [fx, fy, r] in &flakes {
            if (y - fy).abs() < *r && (x - fx).abs() < *r {
                let d = ((x - fx).powi(2) + (y - fy).powi(2)).sqrt();
                p = over(p, 0xFFFFFF, (r - d).clamp(0.0, 1.0));
            }
        }
        p
    })
}

fn hearts(t: f32) -> Shot {
    // Corazones que suben, latiendo.
    let all: [[f32; 3]; 26] = std::array::from_fn(|i| {
        let n = i as i32;
        let (a, b, s) = (chance(n, 0, 8), chance(n, 1, 8), 5.0 + chance(n, 2, 8) * 11.0);
        [a * 120.0 + ((t + b) * TAU).sin() * 4.0, H as f32 + 20.0 - ((b + t).fract()) * 232.0, s * (1.0 + ((t * 2.0 + b) * TAU).sin() * 0.07)]
    });
    Box::new(move |x, y| {
        let mut p = blend(&[(0.0, 0xFF8FC2), (0.55, 0xF0508F), (1.0, 0x9C1F63)], y / H as f32);
        for (i, [cx, cy, s]) in all.into_iter().enumerate() {
            let (u, v) = ((x - cx) / s, (cy - y) / s + 0.1);
            if u.abs() >= 1.2 || v.abs() >= 1.2 {
                continue;
            }
            if (u * u + v * v - 0.42).powi(3) - u * u * v * v * v * 0.55 < 0.0 {
                let shine = ((u + 0.32).powi(2) + (v - 0.36).powi(2)).sqrt() < 0.17;
                let tone = [0xFFD9E8, 0xFF5C95, 0xFFFFFF, 0xD92A6E][i % 4];
                p = mix(p, if shine { c(0xFFFFFF) } else { mix(c(tone), c(0x7A1048), (0.35 - v).max(0.0) * 0.35) }, 0.94);
            }
        }
        p
    })
}

fn pirate(x: f32, y: f32, _: f32) -> Rgba {
    let fold = (x * 0.12 + (y * 0.03).sin() * 2.0).sin() * 0.5 + 0.5;
    let mut p = mix(c(0x0B0B10), c(0x23232C), fold * 0.75);
    let bone = |p: Rgba, a: f32, shade: f32| mix(p, blend(&[(0.0, 0xFFFDF2), (1.0, 0xB9AE92)], shade), a.clamp(0.0, 1.0));
    // Dos huesos cruzados.
    for s in [1.0f32, -1.0] {
        let (u, v) = ((x - 60.0) * s, y - 128.0);
        let (along, off) = ((u + v * 0.62) / 1.176, (v - u * 0.62) / 1.176);
        if along.abs() < 40.0 {
            p = bone(p, 4.2 - off.abs(), (off + 4.0) / 8.0);
        }
        for end in [40.0f32, -40.0] {
            for k in [4.6f32, -4.6] {
                let d = ((along - end).powi(2) + (off - k).powi(2)).sqrt();
                p = bone(p, 6.2 - d, (off - k + 6.0) / 12.0);
            }
        }
    }
    // Calavera: cráneo, mandíbula y huecos.
    let skull = (((x - 60.0) / 33.0).powi(2) + ((y - 74.0) / 30.0).powi(2)).sqrt();
    p = bone(p, (1.0 - skull) * 30.0, (y - 44.0) / 62.0);
    if (92.0..116.0).contains(&y) {
        let half = 19.0 - (y - 92.0) * 0.12;
        p = bone(p, half - (x - 60.0).abs(), (y - 60.0) / 62.0);
        if y > 101.0 && ((x - 60.0).abs() % 7.6 - 3.8).abs() < 0.9 && (x - 60.0).abs() < 17.0 {
            p = c(0x16161C);
        }
    }
    for s in [-1.0f32, 1.0] {
        let d = (((x - 60.0 - s * 14.0) / 9.6).powi(2) + ((y - 78.0 + s * (x - 60.0 - s * 14.0) * 0.22) / 8.6).powi(2)).sqrt();
        p = mix(p, c(0x0D0D12), ((1.0 - d) * 12.0).clamp(0.0, 1.0));
    }
    let (nx, ny) = ((x - 60.0).abs(), y - 88.0);
    if (0.0..8.0).contains(&ny) && nx < ny * 0.62 + 0.6 && nx > (ny - 5.0).max(0.0) * 0.7 {
        p = c(0x0D0D12);
    }
    // Bajo roto.
    let tear = 184.0 - chance((x / 7.0) as i32, 0, 4) * 12.0 - ((x / 7.0).fract() - 0.5).abs() * 9.0;
    if y > tear { mix(p, c(0x000000), 0.7) } else { p }
}

fn christmas(x: f32, y: f32, _: f32) -> Rgba {
    // Jersey de punto: cada puntada es una «v».
    let (cx, cy) = ((x / 4.0).floor(), (y / 4.0).floor());
    let (i, j) = (cx as i32, cy as i32);
    let knit = ((x / 4.0).fract() - 0.5).abs() * 2.0 - (y / 4.0).fract();
    let mut k = 0xC0202B;
    if (3..=5).contains(&(j % 48)) || (42..=44).contains(&(j % 48)) {
        k = if (i + j) % 4 < 2 { 0xFFFFFF } else { 0x1E7A3C };
    }
    // Copos y árboles en bandas.
    let flake = |i: i32, j: i32| {
        let (a, b) = ((i % 10) - 5, j);
        (a == 0 && b.abs() <= 4) || (b == 0 && a.abs() <= 4) || (a.abs() == b.abs() && a.abs() <= 3)
    };
    if flake(i, j - 13) || flake(i + 5, j - 34) {
        k = 0xFFFFFF;
    }
    let (a, b) = (((i % 10) - 5).abs(), j - 19);
    if (0..9).contains(&b) && a <= [0, 1, 1, 2, 2, 3, 3, 4, 0][b as usize] {
        k = if b == 0 { 0xFFD84A } else if b == 8 { 0x7A4A22 } else if (a + b) % 4 == 0 { 0xFFD84A } else { 0x1E8A44 };
    }
    let p = mix(c(k), c(0x000000), (knit.max(0.0) * 0.34).min(0.4));
    // Borde de pelo blanco abajo y a los lados.
    let d = x.min(120.0 - x).min(192.0 - y) + smoke(x * 0.25, y * 0.25, 3) * 5.0;
    if d < 9.5 { mix(c(0xFFFFFF), c(0xC9D6E6), smoke(x * 0.4, y * 0.4, 6) * 0.9) } else { p }
}

fn neon(x: f32, y: f32, t: f32) -> Rgba {
    // Solo los contornos del lince, encendidos, sobre ladrillo oscuro.
    let row = (y / 12.0).floor();
    let (bx, by) = ((x + if row as i32 % 2 == 0 { 0.0 } else { 14.0 }).rem_euclid(28.0), y.rem_euclid(12.0));
    let brick = chance(((x + if row as i32 % 2 == 0 { 0.0 } else { 14.0 }) / 28.0) as i32, row as i32, 5);
    let mut p = if bx < 1.4 || by < 1.4 { c(0x0B0A12) } else { mix(c(0x17131F), c(0x251C30), brick) };
    let at = |dx: f32, dy: f32| f32::from(LOGO.at((x - 14.0 + dx).clamp(0.0, 91.0) as usize, (y - 42.0 + dy).clamp(0.0, 91.0) as usize)[3]) / 255.0;
    let on = if (0.62..0.66).contains(&t) || (0.70..0.72).contains(&t) { 0.35 } else { 1.0 };
    let inside = (13.0..107.0).contains(&x) && (41.0..135.0).contains(&y);
    let mut near = 0.0f32;
    if inside {
        let here = at(0.0, 0.0);
        for k in 0..12 {
            let a = k as f32 / 12.0 * TAU;
            near = near.max((at(a.cos() * 2.0, a.sin() * 2.0) - here).abs());
        }
    }
    let far = (((x - 60.0) / 62.0).powi(2) + ((y - 88.0) / 66.0).powi(2)).sqrt();
    p = over(p, 0x2A7BFF, (1.0 - far).max(0.0) * 0.38 * on);
    let tube = mix(c(0x35C8FF), c(0xD04BFF), ((y - 42.0) / 92.0).clamp(0.0, 1.0));
    p = mix(p, tube, near * on);
    over(p, 0xFFFFFF, (near - 0.72).max(0.0) * 2.4 * on)
}

macro_rules! saved {
    ($file:literal) => {
        include_bytes!(concat!("../assets/capas/", $file, ".png"))
    };
}

pub static ALL: [Cape; 32] = [
    Cape { id: "cape-lynx", name: "Lince", art: Art::Saved(saved!("lynx")), frames: 1, fps: 0.0 },
    Cape { id: "cape-noir", name: "Lince negro", art: Art::Saved(saved!("noir")), frames: 1, fps: 0.0 },
    Cape { id: "cape-gold", name: "Lince dorado", art: Art::Saved(saved!("gold")), frames: 1, fps: 0.0 },
    Cape { id: "cape-neon", name: "Lince de neón", art: Art::Painted(neon), frames: 16, fps: 12.0 },
    Cape { id: "cape-circuit", name: "Circuito", art: Art::Scene(circuit), frames: 16, fps: 12.0 },
    Cape { id: "cape-hex", name: "Energía", art: Art::Saved(saved!("hex")), frames: 24, fps: 12.0 },
    Cape { id: "cape-rgb", name: "RGB", art: Art::Saved(saved!("rgb")), frames: 24, fps: 12.0 },
    Cape { id: "cape-carbon", name: "Carbono", art: Art::Saved(saved!("carbon")), frames: 1, fps: 0.0 },
    Cape { id: "cape-royal", name: "Real", art: Art::Saved(saved!("royal")), frames: 1, fps: 0.0 },
    Cape { id: "cape-waves", name: "Olas de Japón", art: Art::Painted(waves), frames: 1, fps: 0.0 },
    Cape { id: "cape-inferno", name: "Infierno", art: Art::Saved(saved!("inferno")), frames: 24, fps: 14.0 },
    Cape { id: "cape-bluefire", name: "Fuego azul", art: Art::Tinted(saved!("inferno"), blue_fire), frames: 24, fps: 14.0 },
    Cape { id: "cape-galaxy", name: "Galaxia", art: Art::Saved(saved!("galaxy")), frames: 24, fps: 12.0 },
    Cape { id: "cape-nebula", name: "Nebulosa esmeralda", art: Art::Tinted(saved!("galaxy"), emerald), frames: 24, fps: 12.0 },
    Cape { id: "cape-blackhole", name: "Agujero negro", art: Art::Painted(black_hole), frames: 24, fps: 12.0 },
    Cape { id: "cape-aurora", name: "Aurora", art: Art::Saved(saved!("aurora")), frames: 24, fps: 12.0 },
    Cape { id: "cape-storm", name: "Tormenta", art: Art::Saved(saved!("storm")), frames: 24, fps: 14.0 },
    Cape { id: "cape-violetstorm", name: "Tormenta violeta", art: Art::Tinted(saved!("storm"), violet_storm), frames: 24, fps: 14.0 },
    Cape { id: "cape-ocean", name: "Océano", art: Art::Saved(saved!("ocean")), frames: 24, fps: 12.0 },
    Cape { id: "cape-ice", name: "Cristal de hielo", art: Art::Saved(saved!("ice")), frames: 24, fps: 8.0 },
    Cape { id: "cape-snow", name: "Nevada", art: Art::Scene(snowfall), frames: 24, fps: 10.0 },
    Cape { id: "cape-christmas", name: "Navidad", art: Art::Painted(christmas), frames: 1, fps: 0.0 },
    Cape { id: "cape-cherry", name: "Cerezo", art: Art::Saved(saved!("cherry")), frames: 24, fps: 8.0 },
    Cape { id: "cape-hearts", name: "Corazones", art: Art::Scene(hearts), frames: 24, fps: 10.0 },
    Cape { id: "cape-sunset", name: "Atardecer", art: Art::Saved(saved!("sunset")), frames: 1, fps: 0.0 },
    Cape { id: "cape-moon", name: "Luna de sangre", art: Art::Saved(saved!("moon")), frames: 1, fps: 0.0 },
    Cape { id: "cape-bluemoon", name: "Luna azul", art: Art::Tinted(saved!("moon"), blue_moon), frames: 1, fps: 0.0 },
    Cape { id: "cape-synth", name: "Neón", art: Art::Saved(saved!("synth")), frames: 24, fps: 14.0 },
    Cape { id: "cape-matrix", name: "Código", art: Art::Saved(saved!("matrix")), frames: 24, fps: 14.0 },
    Cape { id: "cape-glass", name: "Vidriera", art: Art::Saved(saved!("glass")), frames: 1, fps: 0.0 },
    Cape { id: "cape-endcape", name: "Vacío del End", art: Art::Saved(saved!("endcape")), frames: 24, fps: 8.0 },
    Cape { id: "cape-pirate", name: "Pirata", art: Art::Painted(pirate), frames: 1, fps: 0.0 },
];

macro_rules! relief {
    ($id:literal, $name:literal, $frames:literal, $fps:literal, $make:path) => {
        Thing { id: $id, name: $name, model: $make, frames: $frames, fps: $fps, density: relief::GRAIN }
    };
}
/// Las que llevan relieve: cada una con su forma.
pub static RELIEF: [Thing; 10] = [
    relief!("cape-moondragon", "Dragón de la luna", 6, 4.0, beasts::moondragon),
    relief!("cape-ghostship", "Barco fantasma", 4, 3.0, beasts::ghostship),
    relief!("cape-phoenix", "Fénix", 8, 8.0, beasts::phoenix),
    relief!("cape-oni", "Rostro del oni", 4, 4.0, beasts::oni),
    relief!("cape-volcano", "Volcán", 8, 8.0, places::volcano),
    relief!("cape-pagoda", "Pagoda de otoño", 1, 0.0, places::pagoda),
    relief!("cape-city", "Ciudad de noche", 8, 6.0, places::city),
    relief!("cape-icefort", "Fortaleza de hielo", 8, 6.0, places::icefort),
    relief!("cape-graves", "Noche de tumbas", 8, 4.0, places::graves),
    relief!("cape-rings", "Gigante de los anillos", 6, 4.0, places::rings),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stage::{Doing, Stage};

    /// Con la física, cada tira va por su lado; sin ella es de una pieza, como la
    /// del juego: quieta no se mueve y al correr se levanta entera.
    #[test]
    fn without_physics_it_is_one_piece() {
        let mut stage = Stage::new(&Default::default());
        let mut run = |cloth: f32, speed: f32| {
            stage.set("variable.lex_tela", cloth);
            let (mut bend, mut least, mut most) = (0f32, 99f32, 0f32);
            for i in 0..240 {
                stage.step(1.0 / 60.0, Doing { speed, ..Default::default() }, 0.0);
                if i < 120 {
                    continue;
                }
                let angles: Vec<f32> = (0..STRIPS).map(|i| stage.get(&format!("variable.lex_c{i}"))).collect();
                bend = bend.max(angles.iter().map(|a| (a - angles[0]).abs()).fold(0.0, f32::max));
                (least, most) = (least.min(angles[0]), most.max(angles[0]));
            }
            (bend, most - least, most)
        };
        let (bend, moved, _) = run(1.0, 0.0);
        assert!(bend > 0.8 && moved > 0.5, "{bend} {moved}");
        let (bend, moved, still) = run(0.0, 0.0);
        assert!(bend == 0.0 && moved < 0.2 && (4.0..8.0).contains(&still), "{bend} {moved} {still}");
        let (bend, _, high) = run(0.0, 5.6);
        assert!(bend == 0.0 && high > 40.0, "{bend} {high}");
        assert!(run(1.0, 5.6).0 > 0.8);
    }
}
