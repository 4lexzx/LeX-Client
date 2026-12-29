//! Dibuja lo que produce egui en una imagen, sin tarjeta gráfica. Sirve para
//! revisar la interfaz y para las pruebas.

use std::collections::HashMap;

use egui::epaint::{ImageData, Primitive};
use egui::{Color32, ColorImage, Context, Event, Pos2, RawInput, Rect, TextureFilter, TextureId, TextureOptions, Ui, Vec2, pos2};

#[derive(Default)]
pub struct Raster {
    textures: HashMap<TextureId, (ColorImage, TextureOptions)>,
    /// Lo que se ve en [`crate::kit::LIVE`].
    pub live: Option<ColorImage>,
    time: f64,
}

impl Raster {
    /// Con esta imagen como si fuera el juego en marcha.
    pub fn over(live: ColorImage) -> Raster {
        Raster { live: Some(live), ..Default::default() }
    }

    /// Un fotograma completo: entrada, interfaz y dibujo sobre `back`.
    pub fn frame(&mut self, ctx: &Context, size: [usize; 2], events: Vec<Event>, back: Option<&mut ColorImage>, scale: f32, mut run: impl FnMut(&mut Ui)) -> egui::PlatformOutput {
        self.time += 1.0 / 60.0;
        ctx.set_pixels_per_point(scale);
        let raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(size[0] as f32, size[1] as f32) / scale)),
            time: Some(self.time),
            max_texture_side: Some(8192),
            focused: true,
            events,
            ..Default::default()
        };
        let mut out = ctx.run_ui(raw, &mut run);
        let set = std::mem::take(&mut out.textures_delta.set);
        for (id, delta) in set.into_iter().flat_map(|(id, all)| all.into_iter().map(move |d| (id, d))) {
            let ImageData::Color(image) = &delta.image;
            match delta.pos {
                None => _ = self.textures.insert(id, ((**image).clone(), delta.options)),
                Some([x, y]) => {
                    let Some((old, _)) = self.textures.get_mut(&id) else { continue };
                    for row in 0..image.height() {
                        for column in 0..image.width() {
                            old[(x + column, y + row)] = image[(column, row)];
                        }
                    }
                }
            }
        }
        let free = std::mem::take(&mut out.textures_delta.free);
        if let Some(target) = back {
            for clipped in ctx.tessellate(out.shapes, scale) {
                let Primitive::Mesh(mesh) = &clipped.primitive else { continue };
                let live = self.live.as_ref().filter(|_| mesh.texture_id == crate::kit::LIVE).map(|i| (i, TextureOptions::LINEAR));
                let invert = mesh.texture_id == crate::kit::INVERT;
                let id = if invert { TextureId::default() } else { mesh.texture_id };
                let Some((texture, options)) = live.or_else(|| self.textures.get(&id).map(|(i, o)| (i, *o))) else { continue };
                let clip = clipped.clip_rect * scale;
                for t in mesh.indices.chunks_exact(3) {
                    triangle(target, clip, texture, options.magnification == TextureFilter::Nearest, [0, 1, 2].map(|i| mesh.vertices[t[i] as usize]), scale, invert);
                }
            }
        }
        for id in free {
            self.textures.remove(&id);
        }
        out.platform_output
    }
}

fn sample(t: &ColorImage, u: f32, v: f32, nearest: bool) -> [f32; 4] {
    let (w, h) = (t.width() as f32, t.height() as f32);
    let get = |x: f32, y: f32| t[(x.clamp(0.0, w - 1.0) as usize, y.clamp(0.0, h - 1.0) as usize)].to_array().map(|c| c as f32 / 255.0);
    if nearest {
        return get((u * w).floor(), (v * h).floor());
    }
    let (x, y) = (u * w - 0.5, v * h - 0.5);
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let (a, b, c, d) = (get(x0, y0), get(x0 + 1.0, y0), get(x0, y0 + 1.0), get(x0 + 1.0, y0 + 1.0));
    std::array::from_fn(|i| (a[i] * (1.0 - fx) + b[i] * fx) * (1.0 - fy) + (c[i] * (1.0 - fx) + d[i] * fx) * fy)
}

#[allow(clippy::too_many_arguments)]
fn triangle(target: &mut ColorImage, clip: Rect, texture: &ColorImage, nearest: bool, v: [egui::epaint::Vertex; 3], scale: f32, invert: bool) {
    let p = v.map(|v| pos2(v.pos.x * scale, v.pos.y * scale));
    let area = (p[1] - p[0]).x * (p[2] - p[0]).y - (p[1] - p[0]).y * (p[2] - p[0]).x;
    if area.abs() < 1e-6 {
        return;
    }
    let edge = |a: Pos2, b: Pos2, at: Pos2| (b.x - a.x) * (at.y - a.y) - (b.y - a.y) * (at.x - a.x);
    // Regla de arriba e izquierda: dos triángulos pegados no pintan dos veces.
    let owns = |a: Pos2, b: Pos2| {
        let d = (b - a) * area.signum();
        (d.y == 0.0 && d.x > 0.0) || d.y < 0.0
    };
    let bias = [owns(p[1], p[2]), owns(p[2], p[0]), owns(p[0], p[1])];
    let min_x = p[0].x.min(p[1].x).min(p[2].x).max(clip.min.x.round()).max(0.0).floor() as usize;
    let max_x = p[0].x.max(p[1].x).max(p[2].x).min(clip.max.x.round()).min(target.width() as f32).ceil() as usize;
    let min_y = p[0].y.min(p[1].y).min(p[2].y).max(clip.min.y.round()).max(0.0).floor() as usize;
    let max_y = p[0].y.max(p[1].y).max(p[2].y).min(clip.max.y.round()).min(target.height() as f32).ceil() as usize;
    let colors = v.map(|v| v.color.to_array().map(|c| c as f32 / 255.0));
    for y in min_y..max_y {
        for x in min_x..max_x {
            let at = pos2(x as f32 + 0.5, y as f32 + 0.5);
            if at.x < clip.min.x.round() || at.x >= clip.max.x.round() || at.y < clip.min.y.round() || at.y >= clip.max.y.round() {
                continue;
            }
            let w = [edge(p[1], p[2], at) / area, edge(p[2], p[0], at) / area, edge(p[0], p[1], at) / area];
            if (0..3).any(|i| w[i] < 0.0 || (w[i] == 0.0 && !bias[i])) {
                continue;
            }
            let u = w[0] * v[0].uv.x + w[1] * v[1].uv.x + w[2] * v[2].uv.x;
            let tv = w[0] * v[0].uv.y + w[1] * v[1].uv.y + w[2] * v[2].uv.y;
            let tex = sample(texture, u, tv, nearest);
            let c: [f32; 4] = std::array::from_fn(|i| tex[i] * (w[0] * colors[0][i] + w[1] * colors[1][i] + w[2] * colors[2][i]));
            let old = target[(x, y)].to_array().map(|c| c as f32 / 255.0);
            let blend = |i: usize| if invert && i < 3 { c[i] * (1.0 - old[i]) + old[i] * (1.0 - c[i]) } else { c[i] + old[i] * (1.0 - c[3]) };
            let new: [u8; 4] = std::array::from_fn(|i| (blend(i).clamp(0.0, 1.0) * 255.0).round() as u8);
            target[(x, y)] = Color32::from_rgba_premultiplied(new[0], new[1], new[2], new[3]);
        }
    }
}

/// Guarda una imagen en PNG.
pub fn save(path: &std::path::Path, image: &ColorImage) -> std::io::Result<()> {
    let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path)?), image.width() as u32, image.height() as u32);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    let bytes: Vec<u8> = image.pixels().iter().flat_map(|c| c.to_srgba_unmultiplied()).collect();
    e.write_header()?.write_image_data(&bytes)?;
    Ok(())
}
