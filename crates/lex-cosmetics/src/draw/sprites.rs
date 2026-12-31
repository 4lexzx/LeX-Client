//! Carteles con transparencia y brillo: con ellos se ven las partículas y la luz.

use std::arch::x86_64::*;

use super::plot::{Ink, Plot};
use super::{FAR, Lens, Slate, View};
use crate::model::{Picture, V3};

/// Cómo se junta con lo que tiene detrás.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mix {
    /// O se ve o no se ve.
    Cut,
    /// Con transparencia.
    Soft,
    /// Suma luz.
    Glow,
}

/// Uno, ya colocado.
#[derive(Clone, Debug)]
pub struct Sprite {
    /// Arriba a la izquierda, arriba a la derecha, abajo a la derecha y abajo a
    /// la izquierda, como los cuadriláteros.
    pub corners: [V3; 4],
    /// En cuál de las hojas está su dibujo, y de dónde a dónde, en píxeles.
    pub art: usize,
    pub uv: [f32; 4],
    pub tint: [f32; 4],
    pub mix: Mix,
}

impl View {
    /// Hacia la derecha y hacia arriba de la pantalla, y hacia el fondo.
    pub fn axes(self) -> [V3; 3] {
        let ([sy, sp], [cy, cp]) = ([self.yaw, self.pitch].map(|a| a.to_radians().sin()), [self.yaw, self.pitch].map(|a| a.to_radians().cos()));
        [[-cy, 0.0, -sy], [sy * sp, cp, -cy * sp], [-sy * cp, sp, cy * cp]]
    }
}

/// Uno, listo para pintar.
pub(super) struct Ready {
    pub(super) plot: Plot,
    /// De 0 a 256.
    tint: [i16; 4],
    mix: Mix,
    art: usize,
}

/// Los que se ven, del más lejano al más cercano.
pub(super) fn ready(all: &[Sprite], sheets: &[&Picture], lens: &Lens, size: [usize; 2]) -> Vec<Ready> {
    let mut order: Vec<(f32, Ready)> = all
        .iter()
        .filter(|s| s.tint[3] > 0.004)
        .filter_map(|s| {
            let (c, far) = lens.four(&std::array::from_fn(|k| std::array::from_fn(|i| s.corners[i][k])));
            // Pegado a la cámara, o detrás de ella: no se ve.
            if far.iter().any(|z| *z < FAR * -0.97) {
                return None;
            }
            let plot = Plot::new(&c, s.uv, sheets.get(s.art)?, size, 0.0)?;
            Some((far.iter().sum(), Ready { plot, tint: s.tint.map(|v| (v.clamp(0.0, 1.0) * 256.0) as i16), mix: s.mix, art: s.art }))
        })
        .collect();
    order.sort_by(|a, b| b.0.total_cmp(&a.0));
    order.into_iter().map(|o| o.1).collect()
}

impl Ready {
    /// La parte que cae en unas filas.
    pub(super) fn paint(&self, sheets: &[&Picture], slate: &mut Slate) {
        let sheet = sheets[self.art];
        match self.mix {
            Mix::Cut => self.plot.each(sheet, slate, Veil::<0>(self.tint)),
            Mix::Soft => self.plot.each(sheet, slate, Veil::<1>(self.tint)),
            Mix::Glow => self.plot.each(sheet, slate, Veil::<2>(self.tint)),
        }
    }
}

/// Cómo se pinta uno, con su tinte: 0 recortado, 1 con transparencia y 2 sumando
/// luz.
#[derive(Clone, Copy)]
struct Veil<const MIX: u8>([i16; 4]);

/// Por algo de 0 a 255, y entre 255.
///
/// # Safety
/// Hace falta SSE2.
#[inline(always)]
unsafe fn part(v: __m128i, by: __m128i) -> __m128i {
    unsafe {
        let t = _mm_add_epi16(_mm_mullo_epi16(v, by), _mm_set1_epi16(128));
        _mm_srli_epi16::<8>(_mm_add_epi16(t, _mm_srli_epi16::<8>(t)))
    }
}

impl<const MIX: u8> Veil<MIX> {
    /// Dos píxeles sobre otros dos.
    ///
    /// # Safety
    /// Hace falta SSE2.
    #[inline(always)]
    unsafe fn two(self, art: __m128i, old: __m128i) -> __m128i {
        unsafe {
            let [r, g, b, a] = self.0;
            let (tint, all) = (_mm_setr_epi16(r, g, b, a, r, g, b, a), _mm_set1_epi16(255));
            // El sitio de la opacidad en cada color.
            let own = _mm_setr_epi16(0, 0, 0, 255, 0, 0, 0, 255);
            let c = _mm_srli_epi16::<8>(_mm_add_epi16(_mm_mullo_epi16(art, tint), _mm_set1_epi16(128)));
            let mut a = _mm_shufflehi_epi16::<0xFF>(_mm_shufflelo_epi16::<0xFF>(c));
            if MIX == 0 {
                a = _mm_and_si128(_mm_cmpgt_epi16(a, _mm_set1_epi16(127)), all);
            }
            let new = part(_mm_or_si128(c, own), a);
            if MIX < 2 {
                return _mm_add_epi16(new, part(old, _mm_sub_epi16(all, a)));
            }
            // La luz que se suma también tiene que verse donde no hay nada: tapa lo
            // que su color más fuerte.
            let next = _mm_shufflehi_epi16::<0b11_00_10_01>(_mm_shufflelo_epi16::<0b11_00_10_01>(new));
            let last = _mm_shufflehi_epi16::<0b11_01_00_10>(_mm_shufflelo_epi16::<0b11_01_00_10>(new));
            let most = _mm_max_epi16(new, _mm_max_epi16(next, last));
            let cover = _mm_shufflehi_epi16::<0>(_mm_shufflelo_epi16::<0>(most));
            let under = _mm_add_epi16(cover, part(old, _mm_sub_epi16(all, cover)));
            let lit = _mm_add_epi16(old, new);
            _mm_or_si128(_mm_and_si128(own, under), _mm_andnot_si128(own, _mm_min_epi16(lit, all)))
        }
    }
}

impl<const MIX: u8> Ink for Veil<MIX> {
    const SOLID: bool = false;
    const HOLES: bool = true;

    #[inline(always)]
    unsafe fn over(self, art: __m128i, old: __m128i) -> (__m128i, __m128i) {
        unsafe {
            let zero = _mm_setzero_si128();
            let low = self.two(_mm_unpacklo_epi8(art, zero), _mm_unpacklo_epi8(old, zero));
            let high = self.two(_mm_unpackhi_epi8(art, zero), _mm_unpackhi_epi8(old, zero));
            (_mm_packus_epi16(low, high), _mm_set1_epi32(-1))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Canvas, Look, Quad, Scene};
    use super::*;

    fn one(mix: Mix, alpha: f32, back: bool) -> [u8; 4] {
        let mut sheet = Picture::new(4, 4);
        sheet.px.fill([200, 100, 0, 255]);
        let view = View { yaw: 0.0, pitch: 0.0, center: [0.0; 3], zoom: 1.0 };
        let [r, u, f] = view.axes();
        let at = |x: f32, y: f32, z: f32| std::array::from_fn(|i| r[i] * x + u[i] * y + f[i] * z);
        let s = Sprite { corners: [at(-8.0, 8.0, 0.0), at(8.0, 8.0, 0.0), at(8.0, -8.0, 0.0), at(-8.0, -8.0, 0.0)], art: 0, uv: [0.0, 0.0, 4.0, 4.0], tint: [1.0, 1.0, 1.0, alpha], mix };
        let mut far = s.clone();
        far.corners = far.corners.map(|c| std::array::from_fn(|i| c[i] + f[i] * 3.0));
        far.tint = [0.0, 0.0, 1.0, 1.0];
        far.mix = Mix::Cut;
        let all = if back { vec![s, far] } else { vec![s] };
        Canvas::default().render(&Scene { quads: &[], textures: &[], sprites: &all, sheets: &[&sheet], view, size: [9, 9], soft: 2 }).at(4, 4)
    }

    /// Da igual en qué orden lleguen, y sobre la nada no se oscurecen.
    #[test]
    fn they_blend_with_what_is_behind() {
        let near = |a: [u8; 4], b: [u8; 4]| a.iter().zip(b).all(|(a, b)| a.abs_diff(b) < 4);
        assert!(near(one(Mix::Soft, 0.5, false), [200, 100, 0, 128]), "{:?}", one(Mix::Soft, 0.5, false));
        assert!(near(one(Mix::Cut, 0.4, false), [0; 4]));
        assert!(near(one(Mix::Cut, 1.0, true), [200, 100, 0, 255]));
        assert!(near(one(Mix::Glow, 1.0, false), [255, 127, 0, 200]), "{:?}", one(Mix::Glow, 1.0, false));
        // Azul detrás: se ve a través.
        let [r, g, _, a] = one(Mix::Soft, 0.5, true);
        assert!(near([r, g, 0, a], [100, 50, 0, 255]));
    }

    /// Un cuerpo las tapa si está delante, y no si está detrás.
    #[test]
    fn a_body_hides_what_is_behind_it() {
        let full = |c: [u8; 4]| {
            let mut p = Picture::new(4, 4);
            p.px.fill(c);
            p
        };
        let (sheet, blue) = (full([200, 100, 0, 255]), full([0, 0, 250, 255]));
        let view = View { yaw: 30.0, pitch: 12.0, center: [0.0; 3], zoom: 8.0 };
        let [r, u, f] = view.axes();
        let square = |z: f32| [[-8.0, 8.0], [8.0, 8.0], [8.0, -8.0], [-8.0, -8.0]].map(|[x, y]: [f32; 2]| -> V3 { std::array::from_fn(|i| r[i] * x + u[i] * y + f[i] * z) });
        for (z, seen) in [(3.0, [0, 0, 250, 255]), (-3.0, [200, 100, 0, 255])] {
            let body = Quad { at: Quad::sides(square(0.0)), uv: [0.0, 0.0, 4.0, 4.0], texture: 0, glow: true, look: Look::Full, closed: 0 };
            let s = Sprite { corners: square(z), art: 0, uv: [0.0, 0.0, 4.0, 4.0], tint: [1.0; 4], mix: Mix::Cut };
            let p = Canvas::default().render(&Scene { quads: &[body], textures: &[&blue], sprites: &[s], sheets: &[&sheet], view, size: [9, 120], soft: 2 });
            assert_eq!([5, 60, 115].map(|y| p.at(4, y)), [seen; 3], "a {z}");
        }
    }
}
