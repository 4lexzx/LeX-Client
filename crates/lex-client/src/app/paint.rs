//! Lo que se pinta en las texturas en vivo: el brillo de encantamiento con tu
//! color y la mira.

use std::hash::{DefaultHasher, Hash, Hasher};

use lex_core::{Config, Module};
use lex_pack::Image;

use crate::gfx::live::{self, Live, SIZES};

pub struct Paint {
    /// El brillo y la mira tal como vienen en el paquete.
    pub plain: [Option<Image>; 3],
    done: [u64; 3],
}

fn mark(parts: impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    parts.hash(&mut h);
    h.finish() | 1
}

/// El brillo original más o menos fuerte y, si se pide, con otro color.
fn glint(plain: &Image, m: &Module) -> Image {
    let force = m.float("Fuerza");
    let own = m.on("Color propio").then(|| m.color("Color").0);
    let mut out = plain.clone();
    for p in &mut out.px {
        let most = p[0].max(p[1]).max(p[2]);
        for i in 0..3 {
            let v = own.map_or(f32::from(p[i]), |c| f32::from(most) * f32::from(c[i]) / 255.0);
            p[i] = (v * force).min(255.0) as u8;
        }
    }
    out
}

impl Paint {
    pub fn new() -> Paint {
        Paint { plain: [None, None, None], done: [0; 3] }
    }

    fn put(&mut self, which: Live, mark: u64, image: impl FnOnce(&mut Paint) -> Option<Image>) {
        let i = which as usize;
        if self.done[i] == mark {
            return;
        }
        self.done[i] = mark;
        if let Some(image) = image(self).filter(|m| (m.w as u32, m.h as u32) == SIZES[i]) {
            live::set(which, image);
        }
    }

    pub fn tick(&mut self, config: &Config) {
        let blank = |k: Live| Image::new(SIZES[k as usize].0 as usize, SIZES[k as usize].1 as usize);
        let aim = config.module("Crosshair").enabled;
        self.put(Live::Crosshair, mark((aim, self.plain[0].is_some())), |s| if aim { Some(blank(Live::Crosshair)) } else { s.plain[0].clone() });

        let m = config.module("Brillo de encantamiento");
        let look = (m.enabled, m.float("Fuerza").to_bits(), m.on("Color propio"), m.color("Color").0);
        for (i, which) in [(1, Live::GlintItem), (2, Live::GlintActor)] {
            self.put(which, mark((look, self.plain[i].is_some())), |s| s.plain[i].as_ref().map(|p| if m.enabled { glint(p, m) } else { p.clone() }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lex_core::{Color, Value};

    #[test]
    fn the_glint_takes_your_color_and_keeps_its_shape() {
        let mut c = Config::default();
        let plain = Image { w: 2, h: 1, px: vec![[100, 40, 160, 255], [0, 0, 0, 255]] };
        // De fábrica se nota que está encendido.
        assert_ne!(glint(&plain, c.module("Brillo de encantamiento")), plain);
        let m = c.module_mut("Brillo de encantamiento");
        m.set("Color propio", Value::Bool(false));
        assert_eq!(glint(&plain, m), plain);
        m.set("Color propio", Value::Bool(true));
        m.set("Color", Value::Color(Color::rgb(255, 0, 0)));
        assert_eq!(glint(&plain, m).px, [[160, 0, 0, 255], [0, 0, 0, 255]]);
        m.set("Fuerza", Value::Float(0.5));
        assert_eq!(glint(&plain, m).px[0], [80, 0, 0, 255]);
    }
}
