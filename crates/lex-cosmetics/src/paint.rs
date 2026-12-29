//! Pinceles: cómo se pinta cada material, con pocos tonos y luz de dibujo.

use std::sync::Arc;

use crate::model::{Face, Paint, Rgba, Spot};

/// Un color con transparencia total o ninguna.
pub const fn rgb(v: u32) -> Rgba {
    [(v >> 16) as u8, (v >> 8) as u8, v as u8, 255]
}
/// El mismo color, con luz propia: en el juego, cuanto menos opaco es un píxel
/// de este material, menos le afecta la oscuridad.
pub const fn lit(v: u32) -> Rgba {
    [(v >> 16) as u8, (v >> 8) as u8, v as u8, 2]
}
pub const CLEAR: Rgba = [0; 4];

/// Tonos de un material, de oscuro a claro.
#[derive(Clone, Copy)]
pub struct Ramp(pub [u32; 6]);

impl Ramp {
    /// El tono que toca, sin mezclar: así parece dibujado a mano.
    pub fn at(self, t: f32) -> Rgba {
        rgb(self.0[(t.clamp(0.0, 0.999) * 6.0) as usize])
    }
    pub fn glow(self, t: f32) -> Rgba {
        lit(self.0[(t.clamp(0.0, 0.999) * 6.0) as usize])
    }
    /// Mezclando los dos tonos de al lado.
    pub fn smooth(self, t: f32) -> Rgba {
        let t = t.clamp(0.0, 1.0) * 5.0;
        let i = (t as usize).min(4);
        mix(rgb(self.0[i]), rgb(self.0[i + 1]), t - i as f32)
    }
}

pub fn mix(a: Rgba, b: Rgba, t: f32) -> Rgba {
    std::array::from_fn(|i| (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * t.clamp(0.0, 1.0)).round() as u8)
}
pub fn hsv(h: f32, s: f32, v: f32) -> Rgba {
    let c = |n: f32| {
        let k = (n + h.rem_euclid(1.0) * 6.0) % 6.0;
        ((v - v * s * k.min(4.0 - k).clamp(0.0, 1.0)) * 255.0).round() as u8
    };
    [c(5.0), c(3.0), c(1.0), 255]
}

pub const GOLD: Ramp = Ramp([0x6B3A10, 0xA8641B, 0xD9962B, 0xF5C447, 0xFFE27A, 0xFFF7C9]);
pub const SILVER: Ramp = Ramp([0x3B4252, 0x5D6678, 0x8A94A6, 0xB4BDCB, 0xDCE2EA, 0xFFFFFF]);
pub const STEEL: Ramp = Ramp([0x1E222B, 0x2F3541, 0x454D5C, 0x626C7E, 0x8791A4, 0xB9C2D0]);
pub const COAL: Ramp = Ramp([0x0B0C10, 0x14161D, 0x1F222B, 0x2C303B, 0x3D424F, 0x555B6B]);
pub const LEATHER: Ramp = Ramp([0x2E1A0F, 0x4A2A17, 0x6B3F22, 0x8C5630, 0xAD7143, 0xCD955F]);
pub const WOOD: Ramp = Ramp([0x3A2413, 0x57371E, 0x754C2B, 0x93643B, 0xB07F4F, 0xCDA06C]);
pub const RED: Ramp = Ramp([0x3E060C, 0x6B0D16, 0x9C1823, 0xCB2A33, 0xEE4A4B, 0xFF8178]);
pub const FIRE: Ramp = Ramp([0x5A0F06, 0xA8240A, 0xE84E10, 0xFF8A1F, 0xFFC247, 0xFFF3B0]);
pub const ICE: Ramp = Ramp([0x16407A, 0x2768B0, 0x4699DC, 0x7CC6F4, 0xB4E5FD, 0xF2FDFF]);
pub const VIOLET: Ramp = Ramp([0x1D0B3A, 0x371568, 0x57249B, 0x7D3ACB, 0xA765EE, 0xD7A6FF]);
pub const NIGHT: Ramp = Ramp([0x05060F, 0x0B0E22, 0x141A3A, 0x222C5C, 0x3A4A8A, 0x6B80C8]);
pub const GREEN: Ramp = Ramp([0x0B2A14, 0x14481F, 0x1F6D2D, 0x34963F, 0x5CBF58, 0xA0E487]);
pub const TOXIC: Ramp = Ramp([0x0D3318, 0x14692A, 0x1FA33C, 0x3EE05B, 0x8CFF8A, 0xE0FFD5]);
pub const PINK: Ramp = Ramp([0x6B1F48, 0x9E3468, 0xD15A8E, 0xF08DB3, 0xFFBDD3, 0xFFE9F1]);
pub const SKY: Ramp = Ramp([0x0B2A5E, 0x124A9C, 0x1E74D8, 0x45A3F5, 0x86CBFF, 0xD6F0FF]);
pub const WHITE: Ramp = Ramp([0x8D93A8, 0xB3B9CB, 0xD2D7E3, 0xE8EBF2, 0xF6F8FB, 0xFFFFFF]);
pub const CREAM: Ramp = Ramp([0x8A6A49, 0xB28E66, 0xD2B088, 0xE9CDA8, 0xF6E3C6, 0xFFF5E3]);
pub const ORANGE: Ramp = Ramp([0x5E2508, 0x93400F, 0xC8621A, 0xEE8A2C, 0xFFB257, 0xFFD9A0]);
pub const BONE: Ramp = Ramp([0x5B5140, 0x877A60, 0xB0A283, 0xD2C6A6, 0xEAE1C8, 0xFFFBEE]);
pub const COPPER: Ramp = Ramp([0x4A1F12, 0x7A3A21, 0xA85834, 0xD17B4D, 0xEFA477, 0xFFD2AE]);

/// Número al azar, siempre el mismo para el mismo sitio.
pub fn chance(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = seed ^ (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    (h ^ (h >> 15)) as f32 / u32::MAX as f32
}
/// Manchas suaves.
pub fn cloud(x: f32, y: f32, seed: u32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (ease(x - i), ease(y - j));
    let c = |a: i32, b: i32| chance(i as i32 + a, j as i32 + b, seed);
    let low = c(0, 0) + (c(1, 0) - c(0, 0)) * u;
    let high = c(0, 1) + (c(1, 1) - c(0, 1)) * u;
    low + (high - low) * v
}
/// Manchas con detalle.
pub fn smoke(x: f32, y: f32, seed: u32) -> f32 {
    (cloud(x, y, seed) * 0.55 + cloud(x * 2.1, y * 2.1, seed ^ 7) * 0.3 + cloud(x * 4.3, y * 4.3, seed ^ 13) * 0.15).clamp(0.0, 1.0)
}

/// Coordenadas continuas sobre la superficie: el dibujo sigue de una cara a otra.
pub fn skin(s: &Spot) -> [f32; 2] {
    match s.face {
        Face::North | Face::South => [s.at[0], s.at[1]],
        Face::East | Face::West => [s.at[2] + 31.0, s.at[1]],
        Face::Up | Face::Down => [s.at[0], s.at[2] + 57.0],
    }
}

/// Luz de dibujo: borde claro arriba y a la izquierda, oscuro abajo y a la derecha.
pub fn bevel(s: &Spot, by: f32) -> f32 {
    if s.w < 3 && s.h < 3 {
        return 0.0;
    }
    let (left, right) = (s.x == 0 && s.w > 2, s.x == s.w - 1 && s.w > 2);
    let (top, bottom) = (s.y == 0 && s.h > 2, s.y == s.h - 1 && s.h > 2);
    if top || (left && !bottom) { by } else if bottom || right { -by } else { 0.0 }
}

fn paint(f: impl Fn(&Spot) -> Rgba + Send + Sync + 'static) -> Paint {
    Arc::new(f)
}
/// Cualquier pincel hecho a mano.
pub fn brush(f: impl Fn(&Spot) -> Rgba + Send + Sync + 'static) -> Paint {
    paint(f)
}

pub fn flat(r: Ramp) -> Paint {
    paint(move |s| {
        let [u, v] = skin(s);
        r.at(0.5 + bevel(s, 0.17) + (chance((u * 2.0) as i32, (v * 2.0) as i32, 3) - 0.5) * 0.14)
    })
}
/// Metal pulido: franjas de brillo en diagonal.
pub fn metal(r: Ramp) -> Paint {
    paint(move |s| {
        let [u, v] = skin(s);
        let shine = ((u * 0.9 + v * 0.7).sin() * 0.5 + 0.5).powi(3) * 0.34;
        r.at(0.4 + shine + bevel(s, 0.22) + if s.face == Face::Up { 0.16 } else { 0.0 })
    })
}
/// Tela: hilos cruzados y pliegues verticales.
pub fn cloth(r: Ramp) -> Paint {
    paint(move |s| {
        let [u, v] = skin(s);
        let weave = if (s.x + s.y) % 2 == 0 { 0.05 } else { -0.05 };
        r.at(0.47 + weave + (u * 1.3 + cloud(u * 0.4, v * 0.3, 5) * 4.0).sin() * 0.14 + bevel(s, 0.1))
    })
}
/// Pelo: mechones hacia abajo.
pub fn fur(r: Ramp) -> Paint {
    paint(move |s| {
        let [u, v] = skin(s);
        let lock = chance((u * 2.0) as i32, ((v + chance((u * 2.0) as i32, 0, 9) * 3.0) * 0.7) as i32, 11);
        r.at(0.3 + lock * 0.42 + bevel(s, 0.12) + if s.face == Face::Up { 0.1 } else { 0.0 })
    })
}
/// Escamas en filas, con la punta oscura.
pub fn scales(r: Ramp) -> Paint {
    paint(move |s| {
        let row = s.y.div_euclid(3);
        let (x, y) = ((s.x + (row % 2) * 2).rem_euclid(4), s.y.rem_euclid(3));
        let tone = match (x, y) {
            (0, _) => 0.18,
            (1 | 2, 0) => 0.74,
            (_, 2) => 0.3,
            _ => 0.52,
        };
        r.at(tone + (chance(s.x / 4, row, 17) - 0.5) * 0.2 + bevel(s, 0.06))
    })
}
/// Madera con vetas a lo largo.
pub fn wood(r: Ramp) -> Paint {
    paint(move |s| {
        let [u, v] = skin(s);
        r.at(0.45 + ((u * 3.1 + cloud(u, v * 0.25, 21) * 5.0).sin()) * 0.16 + bevel(s, 0.14))
    })
}
/// Cristal tallado: caras en diagonal y un destello.
pub fn gem(r: Ramp) -> Paint {
    paint(move |s| {
        let [u, v] = s.uv();
        let facet = if u + v < 0.7 { 0.8 } else if u > v { 0.55 } else { 0.32 };
        let spark = s.x == s.w / 4 && s.y == s.h / 4;
        if spark { lit(r.0[5]) } else { r.at(facet + bevel(s, 0.12)) }
    })
}
/// Luz: del centro a los bordes, y late con el tiempo si hay animación.
pub fn glow(r: Ramp) -> Paint {
    paint(move |s| {
        let [u, v] = s.uv();
        let far = ((u - 0.5).abs().max((v - 0.5).abs())) * 2.0;
        r.glow(0.96 - far * 0.5 + (s.time * std::f32::consts::TAU).sin() * 0.08)
    })
}
/// Lava, magma o energía: grietas de luz sobre algo oscuro.
pub fn cracks(dark: Ramp, light: Ramp) -> Paint {
    paint(move |s| {
        let [u, v] = skin(s);
        let line = (cloud(u * 0.7, v * 0.7, 31) - cloud(u * 0.7 + 9.0, v * 0.7, 37)).abs();
        let beat = (s.time * std::f32::consts::TAU + v * 0.3).sin() * 0.03;
        if line < 0.075 + beat { light.glow(0.95 - line * 6.0) } else { dark.at(0.42 + smoke(u, v, 5) * 0.3 + bevel(s, 0.14)) }
    })
}

/// Un dibujo hecho con letras: cada una es un color de la lista; el espacio y el
/// punto no pintan nada.
pub fn stamp(rows: &'static [&'static str], colors: &'static [(char, Rgba)], back: Paint) -> Paint {
    paint(move |s| {
        let (w, h) = (rows.iter().map(|r| r.chars().count()).max().unwrap_or(0) as i32, rows.len() as i32);
        let (x, y) = (s.x - (s.w - w) / 2, s.y - (s.h - h) / 2);
        let c = usize::try_from(y).ok().and_then(|y| rows.get(y)).and_then(|r| r.chars().nth(usize::try_from(x).ok()?));
        c.and_then(|c| colors.iter().find(|k| k.0 == c)).map_or_else(|| back(s), |k| k.1)
    })
}

/// Solo las caras que se digan; el resto, con el otro pincel.
pub fn on(face: Face, a: Paint, b: Paint) -> Paint {
    paint(move |s| if s.face == face { a(s) } else { b(s) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tones_go_from_dark_to_light() {
        let light = |c: Rgba| c[..3].iter().map(|v| u32::from(*v)).sum::<u32>();
        for r in [GOLD, SILVER, STEEL, COAL, LEATHER, WOOD, RED, FIRE, ICE, VIOLET, NIGHT, GREEN, TOXIC, PINK, SKY, WHITE, CREAM, ORANGE, BONE, COPPER] {
            assert!((0..5).all(|i| light(rgb(r.0[i])) < light(rgb(r.0[i + 1]))));
            assert_eq!((r.at(-1.0), r.at(2.0)), (rgb(r.0[0]), rgb(r.0[5])));
        }
        assert_eq!(hsv(0.0, 1.0, 1.0), rgb(0xFF0000));
        assert_eq!(hsv(1.0 / 3.0, 1.0, 1.0), rgb(0x00FF00));
    }
}

// --- dibujo en alta definición: formas con el borde suave, medidas en unidades ---

/// Reparte colores de 0 a 1 y los mezcla.
pub fn blend(stops: &[(f32, u32)], t: f32) -> Rgba {
    let i = stops.iter().rposition(|s| s.0 <= t).unwrap_or(0);
    match (stops.get(i), stops.get(i + 1)) {
        (Some(a), Some(b)) => mix(rgb(a.1), rgb(b.1), (t - a.0) / (b.0 - a.0).max(1e-4)),
        (Some(a), None) => rgb(a.1),
        _ => CLEAR,
    }
}
/// Pinta por posición en el modelo, con cuatro muestras por píxel. `f` recibe el
/// punto y el momento; un color con opacidad 0 es un hueco.
pub fn fine(density: f32, f: impl Fn([f32; 3], &Spot) -> Rgba + Send + Sync + 'static) -> Paint {
    paint(move |s| {
        let d = 0.25 / density;
        let mut sum = [0f32; 4];
        for (i, j) in [(-d, -d), (d, -d), (-d, d), (d, d)] {
            let at = match s.face {
                Face::North | Face::South => [s.at[0] + i, s.at[1] + j, s.at[2]],
                Face::East | Face::West => [s.at[0], s.at[1] + j, s.at[2] + i],
                Face::Up | Face::Down => [s.at[0] + i, s.at[1], s.at[2] + j],
            };
            let c = f(at, s);
            if c[3] > 0 {
                for (k, v) in c.iter().enumerate().take(3) {
                    sum[k] += f32::from(*v);
                }
                sum[3] += 1.0;
                // La luz propia se decide con la primera muestra que pinta.
                if sum[3] == 1.0 {
                    sum[3] += f32::from(c[3]) * 10.0;
                }
            }
        }
        let n = sum[3] % 10.0;
        if n < 1.5 {
            return CLEAR;
        }
        [(sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8, (sum[3] / 10.0) as u8]
    })
}
/// Distancia a un segmento, y por dónde cae (0–1).
pub fn segment(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> (f32, f32) {
    let (d, q) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]);
    let t = ((q[0] * d[0] + q[1] * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-6)).clamp(0.0, 1.0);
    (((q[0] - d[0] * t).powi(2) + (q[1] - d[1] * t).powi(2)).sqrt(), t)
}
