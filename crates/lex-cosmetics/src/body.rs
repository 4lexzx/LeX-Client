//! El jugador de las vistas previas, con su skin.

use std::collections::HashMap;
use std::sync::Arc;

use crate::model::{Face, Model, Paint, Picture, Sheet, V3};

/// Dónde está en la skin lo que cubre un cubo: esquina de su recuadro.
type Box = (&'static str, V3, V3, [usize; 2], f32);

/// El cuerpo y la segunda capa de la skin. `slim`: brazos de tres píxeles.
pub fn player(skin: &Picture, slim: bool) -> (Model, Sheet) {
    let w = if slim { 3.0 } else { 4.0 };
    let parts: [Box; 12] = [
        ("head", [-4.0, 24.0, -4.0], [8.0, 8.0, 8.0], [0, 0], 0.0),
        ("body", [-4.0, 12.0, -2.0], [8.0, 12.0, 4.0], [16, 16], 0.0),
        ("rightArm", [-4.0 - w, 12.0, -2.0], [w, 12.0, 4.0], [40, 16], 0.0),
        ("leftArm", [4.0, 12.0, -2.0], [w, 12.0, 4.0], [32, 48], 0.0),
        ("rightLeg", [-4.0, 0.0, -2.0], [4.0, 12.0, 4.0], [0, 16], 0.0),
        ("leftLeg", [0.0, 0.0, -2.0], [4.0, 12.0, 4.0], [16, 48], 0.0),
        ("head", [-4.0, 24.0, -4.0], [8.0, 8.0, 8.0], [32, 0], 0.5),
        ("body", [-4.0, 12.0, -2.0], [8.0, 12.0, 4.0], [16, 32], 0.25),
        ("rightArm", [-4.0 - w, 12.0, -2.0], [w, 12.0, 4.0], [40, 32], 0.25),
        ("leftArm", [4.0, 12.0, -2.0], [w, 12.0, 4.0], [48, 48], 0.25),
        ("rightLeg", [-4.0, 0.0, -2.0], [4.0, 12.0, 4.0], [0, 32], 0.25),
        ("leftLeg", [0.0, 0.0, -2.0], [4.0, 12.0, 4.0], [0, 48], 0.25),
    ];
    let nothing: Paint = Arc::new(|_| [0; 4]);
    let k = (skin.w / 64).max(1);
    let mut model = Model::new();
    let mut places = HashMap::new();
    for (i, (bone, origin, size, [u, v], more)) in parts.into_iter().enumerate() {
        model.bone(&format!("skin{i}"), bone, [0.0; 3]).cube(origin, size, &nothing).inflated(more);
        let [w, h, d] = size.map(|s| s as usize);
        for (face, at) in [
            (Face::Up, [u + d, v, w, d]),
            (Face::Down, [u + d + w, v, w, d]),
            (Face::West, [u, v + d, d, h]),
            (Face::North, [u + d, v + d, w, h]),
            (Face::East, [u + d + w, v + d, d, h]),
            (Face::South, [u + 2 * d + w, v + d, w, h]),
        ] {
            places.insert((i, 0, face), at.map(|n| n * k));
        }
    }
    (model, Sheet { size: [skin.w, skin.h], places, frames: vec![skin.clone()], density: k as f32 })
}

/// Lee un PNG de 8 bits por canal.
pub fn decode(bytes: &[u8]) -> Option<Picture> {
    let mut d = png::Decoder::new(std::io::Cursor::new(bytes));
    d.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut r = d.read_info().ok()?;
    let mut buffer = vec![0; r.output_buffer_size()?];
    let info = r.next_frame(&mut buffer).ok()?;
    let used = &buffer[..info.buffer_size()];
    let px = match info.color_type {
        png::ColorType::Rgba => used.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect(),
        png::ColorType::GrayscaleAlpha => used.chunks_exact(2).map(|c| [c[0], c[0], c[0], c[1]]).collect(),
        _ => return None,
    };
    Some(Picture { w: info.width as usize, h: info.height as usize, px })
}

/// Guarda una imagen como PNG.
pub fn encode(p: &Picture) -> Vec<u8> {
    let mut out = Vec::new();
    let mut e = png::Encoder::new(&mut out, p.w as u32, p.h as u32);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    if let Ok(mut w) = e.write_header() {
        _ = w.write_image_data(p.px.as_flattened());
    }
    out
}

/// Reduce una imagen a `w`×`h` haciendo la media.
pub fn shrink(p: &Picture, w: usize, h: usize) -> Picture {
    let mut out = Picture::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let (x0, x1) = (x * p.w / w, ((x + 1) * p.w).div_ceil(w));
            let (y0, y1) = (y * p.h / h, ((y + 1) * p.h).div_ceil(h));
            let mut sum = [0u32; 4];
            for v in y0..y1 {
                for u in x0..x1 {
                    let c = p.at(u, v).map(u32::from);
                    for i in 0..3 {
                        sum[i] += c[i] * c[3];
                    }
                    sum[3] += c[3];
                }
            }
            let n = ((x1 - x0) * (y1 - y0)) as u32;
            if sum[3] > 0 {
                out.px[y * w + x] = [(sum[0] / sum[3]) as u8, (sum[1] / sum[3]) as u8, (sum[2] / sum[3]) as u8, (sum[3] / n) as u8];
            }
        }
    }
    out
}
