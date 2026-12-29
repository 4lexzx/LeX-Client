//! Las caras de los modelos.

use std::arch::x86_64::*;

use super::plot::{Ink, Plot};
use super::{Quad, Slate, shade};
use crate::model::Picture;

/// Cómo es de opaca una cara.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Look {
    /// Del todo.
    Full,
    /// Con agujeros.
    Cut,
    /// Con píxeles a medias, que brillan más cuanto menos opacos son.
    Lit,
    /// No se ve nada.
    Empty,
}

/// Una, ya en la imagen.
pub(super) struct Placed<'a> {
    pub(super) plot: Plot,
    texture: &'a Picture,
    /// Hasta 256.
    light: i16,
    look: Look,
}

impl<'a> Placed<'a> {
    /// `c`: columna, fila y cercanía de cada esquina. `more`: luz de más.
    pub(super) fn new(q: &Quad, c: &[[f32; 4]; 3], texture: &'a Picture, size: [usize; 2], more: f32) -> Option<Placed<'a>> {
        let plot = Plot::new(c, q.uv, texture, size, f32::from(q.closed))?;
        let light = if q.glow { 1.0 } else { shade(q) };
        let light = light + (1.0 - light) * more;
        Some(Placed { plot, texture, light: (light * 256.0).round().clamp(0.0, 256.0) as i16, look: q.look })
    }

    /// La parte que cae en unas filas.
    pub(super) fn paint(&self, slate: &mut Slate) {
        let (plot, art, light) = (&self.plot, self.texture, self.light);
        match self.look {
            Look::Full => plot.each(art, slate, Coat::<0>(light)),
            Look::Cut => plot.each(art, slate, Coat::<1>(light)),
            Look::Lit => plot.each(art, slate, Coat::<2>(light)),
            Look::Empty => {}
        }
    }
}

/// Cómo se pinta una cara, con su luz: 0 opaca, 1 con agujeros y 2 con luz propia.
#[derive(Clone, Copy)]
struct Coat<const LOOK: u8>(i16);

impl<const LOOK: u8> Coat<LOOK> {
    /// Dos píxeles con su luz.
    ///
    /// # Safety
    /// Hace falta SSE2.
    #[inline(always)]
    unsafe fn lit(self, two: __m128i) -> __m128i {
        unsafe {
            let light = if LOOK == 2 {
                // Como en el juego: cuanto menos opaco, más luz propia tiene.
                let a = _mm_shufflehi_epi16::<0xFF>(_mm_shufflelo_epi16::<0xFF>(two));
                let a = _mm_add_epi16(a, _mm_srli_epi16::<7>(a));
                _mm_sub_epi16(_mm_set1_epi16(256), _mm_srli_epi16::<8>(_mm_mullo_epi16(_mm_set1_epi16(256 - self.0), a)))
            } else {
                _mm_set1_epi16(self.0)
            };
            _mm_srli_epi16::<8>(_mm_mullo_epi16(two, light))
        }
    }
}

impl<const LOOK: u8> Ink for Coat<LOOK> {
    const SOLID: bool = true;
    const HOLES: bool = LOOK > 0;

    #[inline(always)]
    unsafe fn over(self, art: __m128i, _: __m128i) -> (__m128i, __m128i) {
        unsafe {
            let zero = _mm_setzero_si128();
            let new = _mm_packus_epi16(self.lit(_mm_unpacklo_epi8(art, zero)), self.lit(_mm_unpackhi_epi8(art, zero)));
            let holes = if LOOK == 0 { zero } else { _mm_cmpeq_epi32(_mm_srli_epi32::<24>(art), zero) };
            (_mm_or_si128(new, _mm_set1_epi32(0xFF00_0000_u32 as i32)), _mm_cmpeq_epi32(holes, zero))
        }
    }
}
