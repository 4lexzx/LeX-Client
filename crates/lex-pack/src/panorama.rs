//! El paisaje del menú principal del juego: seis caras de un cubo.

use crate::image::Image;
use crate::source::Vanilla;

/// Delante, derecha, detrás, izquierda, arriba y abajo.
pub fn faces(vanilla: &Vanilla) -> Option<[Image; 6]> {
    let one = |i: usize| {
        vanilla
            .read(&format!("textures/ui/panoramahdr_{i}.hdr"))
            .and_then(|b| radiance(&b))
            .or_else(|| ["textures/ui/panorama_", "textures/gui/title/background/panorama_"].iter().find_map(|p| vanilla.read(&format!("{p}{i}.png")).and_then(|b| Image::decode(&b))))
    };
    let all: Vec<Option<Image>> = std::thread::scope(|s| {
        let hands: Vec<_> = (0..6).map(|i| s.spawn(move || one(i))).collect();
        hands.into_iter().map(|h| h.join().ok().flatten()).collect()
    });
    all.into_iter().collect::<Option<Vec<_>>>()?.try_into().ok()
}

/// Una imagen con más luz de la que cabe en una pantalla (formato Radiance),
/// pasada a una normal: lo muy claro se comprime en vez de cortarse.
fn radiance(b: &[u8]) -> Option<Image> {
    let start = b.windows(2).position(|w| w == b"\n\n")? + 2;
    let end = start + b[start..].iter().position(|c| *c == b'\n')?;
    let words: Vec<&str> = std::str::from_utf8(&b[start..end]).ok()?.split_whitespace().collect();
    let ["-Y", h, "+X", w] = words[..] else { return None };
    let (w, h): (usize, usize) = (w.parse().ok()?, h.parse().ok()?);
    if !(8..=4096).contains(&w) || !(1..=4096).contains(&h) {
        return None;
    }
    let mut data = b[end + 1..].iter().copied();
    let mut out = Image::new(w, h);
    let mut line = vec![[0u8; 4]; w];
    for y in 0..h {
        let head = [data.next()?, data.next()?, data.next()?, data.next()?];
        if head[..2] != [2, 2] || usize::from(head[2]) << 8 | usize::from(head[3]) != w {
            return None;
        }
        for part in 0..4 {
            let mut x = 0;
            while x < w {
                let n = data.next()?;
                let (count, same) = if n > 128 { (usize::from(n) - 128, Some(data.next()?)) } else { (usize::from(n), None) };
                if count == 0 || x + count > w {
                    return None;
                }
                for p in &mut line[x..x + count] {
                    p[part] = match same {
                        Some(v) => v,
                        None => data.next()?,
                    };
                }
                x += count;
            }
        }
        for (x, [r, g, b, e]) in line.iter().copied().enumerate() {
            let scale = if e == 0 { 0.0 } else { 2f32.powi(i32::from(e) - 136) };
            let tone = |v: u8| {
                let v = f32::from(v) * scale * 1.5;
                ((v / (1.0 + v * 0.72)).min(1.0).powf(1.0 / 2.3) * 255.0).round() as u8
            };
            out.set(x, y, [tone(r), tone(g), tone(b), 255]);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_the_format_says() {
        // Ocho píxeles: los rojos iguales, los verdes sueltos y los demás a cero.
        let mut b = b"#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y 1 +X 8\n".to_vec();
        b.extend([2, 2, 0, 8, 128 + 8, 128, 8, 0, 1, 2, 3, 4, 5, 6, 7, 128 + 8, 0, 128 + 8, 129]);
        let i = radiance(&b).unwrap();
        assert_eq!((i.w, i.h), (8, 1));
        assert!(i.px.iter().all(|p| p[0] == i.px[0][0] && p[0] > 200 && p[2] == 0 && p[3] == 255), "{:?}", i.px);
        assert!(i.px[7][1] > i.px[1][1]);
        // Cortada a la mitad no se inventa nada.
        assert!(radiance(&b[..b.len() - 3]).is_none());
        assert!(radiance(b"otra cosa").is_none());
    }
}
