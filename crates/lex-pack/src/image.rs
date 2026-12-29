//! Imágenes PNG y TGA en RGBA.

use std::io::Cursor;

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Image {
    pub w: usize,
    pub h: usize,
    pub px: Vec<[u8; 4]>,
}

impl Image {
    pub fn new(w: usize, h: usize) -> Image {
        Image { w, h, px: vec![[0; 4]; w * h] }
    }

    pub fn get(&self, x: usize, y: usize) -> [u8; 4] {
        self.px[y * self.w + x]
    }

    pub fn set(&mut self, x: usize, y: usize, c: [u8; 4]) {
        self.px[y * self.w + x] = c;
    }

    /// PNG o TGA, según cómo empiece.
    pub fn decode(bytes: &[u8]) -> Option<Image> {
        if bytes.starts_with(b"\x89PNG") { Image::from_png(bytes) } else { Image::from_tga(bytes) }
    }

    fn from_png(bytes: &[u8]) -> Option<Image> {
        let mut decoder = png::Decoder::new(Cursor::new(bytes));
        decoder.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
        let mut reader = decoder.read_info().ok()?;
        let mut buf = vec![0; reader.output_buffer_size()?];
        let info = reader.next_frame(&mut buf).ok()?;
        let buf = &buf[..info.buffer_size()];
        let px = match info.color_type {
            png::ColorType::Rgba => buf.as_chunks::<4>().0.to_vec(),
            png::ColorType::GrayscaleAlpha => buf.as_chunks::<2>().0.iter().map(|p| [p[0], p[0], p[0], p[1]]).collect(),
            _ => return None,
        };
        Some(Image { w: info.width as usize, h: info.height as usize, px })
    }

    fn from_tga(b: &[u8]) -> Option<Image> {
        let word = |i: usize| Some(usize::from(u16::from_le_bytes([*b.get(i)?, *b.get(i + 1)?])));
        let (w, h) = (word(12)?, word(14)?);
        let (kind, step) = (b[2], usize::from(*b.get(16)?) / 8);
        let up = b.get(17)? & 0x20 == 0;
        // Color (2) o grises (3), sin comprimir o por tramos (+8).
        let gray = matches!(kind, 3 | 11);
        if !matches!(kind, 2 | 3 | 10 | 11) || (gray && step != 1) || (!gray && step != 3 && step != 4) || w * h == 0 || w * h > 1 << 26 {
            return None;
        }
        let mut data = b.get(18 + usize::from(b[0])..)?;
        let pixel = |p: &[u8]| if gray { [p[0], p[0], p[0], 255] } else { [p[2], p[1], p[0], if step == 4 { p[3] } else { 255 }] };
        let mut px = Vec::with_capacity(w * h);
        while px.len() < w * h {
            let (repeat, copy) = if kind < 8 {
                (1, w * h)
            } else {
                let (head, rest) = data.split_first()?;
                data = rest;
                let n = usize::from(head & 127) + 1;
                if head & 128 != 0 { (n, 1) } else { (1, n) }
            };
            let raw = data.get(..copy * step)?;
            data = &data[copy * step..];
            for p in raw.chunks_exact(step) {
                px.extend(std::iter::repeat_n(pixel(p), repeat));
            }
        }
        px.truncate(w * h);
        if up {
            px = px.chunks(w).rev().flatten().copied().collect();
        }
        Some(Image { w, h, px })
    }

    pub fn png(&self) -> Vec<u8> {
        let mut out = Vec::new();
        let mut e = png::Encoder::new(&mut out, self.w as u32, self.h as u32);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        e.write_header().and_then(|mut w| w.write_image_data(self.px.as_flattened())).expect("escribir en memoria no falla");
        out
    }

    /// Copia otra imagen encima, tapando lo que había.
    pub fn paste(&mut self, other: &Image, x: usize, y: usize) {
        for (j, row) in other.px.chunks(other.w).enumerate().take(self.h.saturating_sub(y)) {
            for (i, c) in row.iter().enumerate().take(self.w.saturating_sub(x)) {
                self.set(x + i, y + j, *c);
            }
        }
    }

    /// La misma imagen a otro tamaño, sin mezclar colores.
    pub fn resize(&self, w: usize, h: usize) -> Image {
        let mut out = Image::new(w, h);
        for y in 0..h {
            for x in 0..w {
                out.set(x, y, self.get(((2 * x + 1) * self.w / (2 * w)).min(self.w - 1), ((2 * y + 1) * self.h / (2 * h)).min(self.h - 1)));
            }
        }
        out
    }

    /// Reduce a la mitad, contando cada color según lo opaco que es.
    pub fn half(&self) -> Image {
        let mut out = Image::new((self.w / 2).max(1), (self.h / 2).max(1));
        for y in 0..out.h {
            for x in 0..out.w {
                let mut sum = [0u32; 4];
                for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let c = self.get((x * 2 + i).min(self.w - 1), (y * 2 + j).min(self.h - 1)).map(u32::from);
                    for k in 0..3 {
                        sum[k] += c[k] * c[3];
                    }
                    sum[3] += c[3];
                }
                let a = sum[3].max(1);
                out.set(x, y, [(sum[0] / a) as u8, (sum[1] / a) as u8, (sum[2] / a) as u8, (sum[3] / 4) as u8]);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn png_round_trip() {
        let mut a = Image::new(5, 3);
        for (i, p) in a.px.iter_mut().enumerate() {
            *p = [i as u8 * 9, 200 - i as u8, 7, 255 - i as u8 * 3];
        }
        assert_eq!(Image::decode(&a.png()), Some(a));
    }

    #[test]
    fn tga_plain_and_packed_give_the_same() {
        // 2×2, de abajo arriba: abajo rojo y verde, arriba azul y azul.
        let head = |kind: u8, depth: u8| [0, 0, kind, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 2, 0, depth, 0];
        let plain = [&head(2, 32)[..], &[0, 0, 255, 255, 0, 255, 0, 128, 255, 0, 0, 255, 255, 0, 0, 255]].concat();
        let packed = [&head(10, 32)[..], &[1, 0, 0, 255, 255, 0, 255, 0, 128, 0x81, 255, 0, 0, 255]].concat();
        let wanted = Image { w: 2, h: 2, px: vec![[0, 0, 255, 255], [0, 0, 255, 255], [255, 0, 0, 255], [0, 255, 0, 128]] };
        assert_eq!(Image::decode(&plain), Some(wanted.clone()));
        assert_eq!(Image::decode(&packed), Some(wanted));
        assert_eq!(Image::decode(&packed[..25]), None);
        assert_eq!(Image::decode(b"cualquier cosa que no sea una imagen"), None);
    }

    #[test]
    fn half_keeps_color_next_to_transparent() {
        let a = Image { w: 2, h: 2, px: vec![[200, 100, 50, 255], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]] };
        assert_eq!(a.half().px, [[200, 100, 50, 63]]);
    }
}
