//! Dónde cae en la imagen un cuadrilátero con su dibujo. Se recorre fila a fila y
//! de cuatro en cuatro puntos: así se le ve moverse sin quitarle tiempo al juego.

use std::arch::x86_64::*;

use super::Slate;
use crate::model::Picture;

/// Lo que se acepta que un punto quede fuera, en píxeles: sin esto habría
/// grietas entre las caras que se tocan.
const SLACK: f32 = 0.01;
/// Un borde que no quita nada.
const OPEN: f32 = 1e9;

/// Con la perspectiva, su sitio en el dibujo no cambia igual en todas partes, pero
/// multiplicado por lo cerca que está sí: es un plano. Cada uno es su valor en la
/// primera esquina, por columna y por fila.
pub(super) struct Plot {
    /// Lo cerca que está su esquina más cercana.
    pub(super) front: f32,
    /// De qué fila a qué fila.
    pub(super) rows: [u16; 2],
    /// La primera esquina.
    at: [f32; 2],
    /// Sus bordes: en qué columna están a la altura de esa esquina y cuánto se
    /// corren en cada fila.
    left: [[f32; 4]; 2],
    right: [[f32; 4]; 2],
    near: [f32; 3],
    u: [f32; 3],
    v: [f32; 3],
    /// Dónde empieza su dibujo en la textura y el último sitio del que se puede
    /// leer.
    start: usize,
    last: [f32; 2],
}

impl Plot {
    /// `c`: columna, fila y cercanía de cada esquina. `side`: 1 o -1 si solo se ve
    /// por delante, según cómo gire; 0, por los dos lados. No sale nada si no se
    /// va a ver.
    pub(super) fn new(c: &[[f32; 4]; 3], uv: [f32; 4], texture: &Picture, [w, h]: [usize; 2], side: f32) -> Option<Plot> {
        let [xs, ys, ns] = c;
        let [a, b] = [1, 3].map(|i| [xs[i] - xs[0], ys[i] - ys[0]]);
        let area = a[0] * b[1] - b[0] * a[1];
        // De canto, o de espaldas.
        if !(area.abs() > 1e-3) || area * side < 0.0 {
            return None;
        }
        let (wide, tall) = (ends(xs), ends(ys));
        let rows = [(tall[0] - 0.5 - SLACK).ceil().max(0.0), ((tall[1] - 0.5 + SLACK).floor() + 1.0).min(h as f32)];
        if !(rows[0] < rows[1]) || wide[1] < 0.0 || wide[0] > w as f32 {
            return None;
        }
        let [u0, v0, u1, v1] = uv.map(|v| v as usize);
        // Todo su dibujo está en la textura, y sus cuentas caben en 16 bits.
        if u1 <= u0 || v1 <= v0 || u1 > texture.w || v1 * texture.w > texture.px.len() || texture.w.max(v1) > i16::MAX as usize {
            return None;
        }
        let mut sides = [[[-OPEN; 4], [0.0; 4]], [[OPEN; 4], [0.0; 4]]];
        for i in 0..4 {
            let to = (i + 1) % 4;
            let down = ys[to] - ys[i];
            // Uno tumbado es la primera fila o la última.
            if down.abs() > 1e-4 {
                let slope = (xs[to] - xs[i]) / down;
                let right = usize::from((down > 0.0) == (area > 0.0));
                sides[right][0][i] = xs[i] - (ys[i] - ys[0]) * slope + if right == 1 { SLACK } else { -SLACK };
                sides[right][1][i] = slope;
            }
        }
        // Cuánto se ha avanzado hacia la segunda esquina y hacia la cuarta.
        let one = 1.0 / area;
        let (s, t) = ([b[1] * one, -b[0] * one], [-a[1] * one, a[0] * one]);
        let size = [u1 - u0, v1 - v0].map(|v| v as f32);
        let [left, right] = sides;
        let (first, second, fourth) = (ns[0], ns[1], ns[3]);
        Some(Plot {
            front: first.max(second).max(ns[2]).max(fourth),
            rows: rows.map(|v| v as u16),
            at: [xs[0], ys[0]],
            left,
            right,
            near: [first, s[0] * (second - first) + t[0] * (fourth - first), s[1] * (second - first) + t[1] * (fourth - first)],
            u: [0.0, s[0] * size[0] * second, s[1] * size[0] * second],
            v: [0.0, t[0] * size[1] * fourth, t[1] * size[1] * fourth],
            start: v0 * texture.w + u0,
            last: size.map(|v| v - 0.01),
        })
    }

    /// Cuántos puntos ocupa, más o menos.
    pub(super) fn area(&self) -> f32 {
        let k = (self.u[1] * self.v[2] - self.u[2] * self.v[1]).abs() / (self.near[0] * self.near[0]).max(1e-6);
        self.last[0] * self.last[1] / k.max(1e-9)
    }

    /// Pasa por los puntos de esas filas que nadie tapa y los pinta.
    #[inline(always)]
    pub(super) fn each<I: Ink>(&self, texture: &Picture, slate: &mut Slate, ink: I) {
        let first = slate.top.max(usize::from(self.rows[0]));
        let end = (slate.top + slate.rows).min(usize::from(self.rows[1]));
        // De cuatro en cuatro se llega como mucho a tres puntos más allá del último.
        let (w, stride) = (slate.w, slate.stride);
        let all = stride * slate.rows;
        assert!(w + 3 <= stride && slate.color.len() >= all && slate.near.len() >= all && slate.spans.len() >= slate.rows);
        // SAFETY: SSE2 lo tiene todo x86-64. Las filas van de la primera a la última de
        // las que hay y las columnas, de cero al ancho: con tres puntos más, siguen
        // dentro de su fila.
        unsafe {
            let [left, lean] = [_mm_loadu_ps(self.left[0].as_ptr()), _mm_loadu_ps(self.left[1].as_ptr())];
            let [right, tilt] = [_mm_loadu_ps(self.right[0].as_ptr()), _mm_loadu_ps(self.right[1].as_ptr())];
            let (nx, ux, vx) = (_mm_set1_ps(self.near[1]), _mm_set1_ps(self.u[1]), _mm_set1_ps(self.v[1]));
            let (wide, tall) = (_mm_set1_ps(self.last[0]), _mm_set1_ps(self.last[1]));
            let (none, one, four, next) = (_mm_setzero_ps(), _mm_set1_ps(1.0), _mm_set1_ps(4.0), _mm_setr_ps(0.5, 1.5, 2.5, 3.5));
            let step = _mm_set1_epi32((texture.w as i32) << 16 | 1);
            let art = texture.px.as_ptr().add(self.start).cast::<i32>();
            for y in first..end {
                let dy = y as f32 + 0.5 - self.at[1];
                let down = _mm_set1_ps(dy);
                let from = most(_mm_add_ps(left, _mm_mul_ps(lean, down)));
                let to = least(_mm_add_ps(right, _mm_mul_ps(tilt, down)));
                let a = (from - 0.5).ceil().max(0.0) as usize;
                let b = ((to - 0.5).floor() + 1.0).clamp(0.0, w as f32) as usize;
                if a >= b {
                    continue;
                }
                let line = y - slate.top;
                let span = slate.spans.get_unchecked_mut(line);
                *span = [span[0].min(a as u32), span[1].max(b as u32)];
                let colors = slate.color.as_mut_ptr().add(line * stride);
                let nears = slate.near.as_mut_ptr().add(line * stride);
                let n = _mm_set1_ps(self.near[0] + self.near[2] * dy);
                let (u, v) = (_mm_set1_ps(self.u[2] * dy), _mm_set1_ps(self.v[2] * dy));
                let mut xs = _mm_add_ps(_mm_set1_ps(a as f32 - self.at[0]), next);
                let stop = _mm_set1_ps(b as f32 - self.at[0]);
                let mut x = a;
                while x < b {
                    let near = nears.add(x);
                    let before = _mm_loadu_ps(near);
                    let here = _mm_add_ps(n, _mm_mul_ps(nx, xs));
                    let seen = _mm_and_ps(_mm_cmpgt_ps(here, before), _mm_cmplt_ps(xs, stop));
                    if _mm_movemask_ps(seen) != 0 {
                        let k = _mm_div_ps(one, here);
                        // Donde no hay nada que ver puede salir cualquier cosa: `max` se
                        // queda entonces con el cero, y siempre se lee dentro.
                        let i = _mm_min_ps(_mm_max_ps(_mm_mul_ps(_mm_add_ps(u, _mm_mul_ps(ux, xs)), k), none), wide);
                        let j = _mm_min_ps(_mm_max_ps(_mm_mul_ps(_mm_add_ps(v, _mm_mul_ps(vx, xs)), k), none), tall);
                        let place = _mm_madd_epi16(_mm_or_si128(_mm_cvttps_epi32(i), _mm_slli_epi32::<16>(_mm_cvttps_epi32(j))), step);
                        // Es fila por ancho más columna, las dos dentro del dibujo, que está
                        // entero en la textura: `new` lo ha comprobado.
                        let art = pixels(art, place);
                        if !I::HOLES || _mm_movemask_epi8(_mm_cmpeq_epi32(_mm_srli_epi32::<24>(art), _mm_setzero_si128())) != 0xFFFF {
                            let color = colors.add(x).cast::<__m128i>();
                            let old = _mm_loadu_si128(color);
                            let (new, stays) = ink.over(art, old);
                            let seen = _mm_and_si128(_mm_castps_si128(seen), stays);
                            _mm_storeu_si128(color, _mm_or_si128(_mm_and_si128(seen, new), _mm_andnot_si128(seen, old)));
                            if I::SOLID {
                                let seen = _mm_castsi128_ps(seen);
                                _mm_storeu_ps(near, _mm_or_ps(_mm_and_ps(seen, here), _mm_andnot_ps(seen, before)));
                            }
                        }
                    }
                    xs = _mm_add_ps(xs, four);
                    x += 4;
                }
            }
        }
    }
}

/// Con qué se pinta.
pub(super) trait Ink: Copy {
    /// Tapa lo que venga después por detrás.
    const SOLID: bool;
    /// Puede haber sitios donde no se vea nada.
    const HOLES: bool;
    /// Le llegan cuatro píxeles del dibujo y lo que hay debajo: cómo quedan, y en
    /// cuáles se queda.
    ///
    /// # Safety
    /// Hace falta SSE2.
    unsafe fn over(self, art: __m128i, old: __m128i) -> (__m128i, __m128i);
}

/// Cuatro píxeles, contados desde uno.
///
/// # Safety
/// Los cuatro tienen que estar en la textura.
#[inline(always)]
unsafe fn pixels(art: *const i32, place: __m128i) -> __m128i {
    unsafe {
        let (low, high) = (_mm_cvtsi128_si64(place) as u64, _mm_cvtsi128_si64(_mm_unpackhi_epi64(place, place)) as u64);
        let [a, b] = [art.add(low as u32 as usize), art.add((low >> 32) as usize)];
        let [c, d] = [art.add(high as u32 as usize), art.add((high >> 32) as usize)];
        let one = _mm_unpacklo_epi32(_mm_cvtsi32_si128(a.read_unaligned()), _mm_cvtsi32_si128(b.read_unaligned()));
        let two = _mm_unpacklo_epi32(_mm_cvtsi32_si128(c.read_unaligned()), _mm_cvtsi32_si128(d.read_unaligned()));
        _mm_unpacklo_epi64(one, two)
    }
}

/// El menor y el mayor.
fn ends(v: &[f32; 4]) -> [f32; 2] {
    [v[0].min(v[1]).min(v[2].min(v[3])), v[0].max(v[1]).max(v[2].max(v[3]))]
}

/// El mayor de cuatro.
///
/// # Safety
/// Hace falta SSE2.
#[inline(always)]
unsafe fn most(v: __m128) -> f32 {
    unsafe {
        let v = _mm_max_ps(v, _mm_movehl_ps(v, v));
        _mm_cvtss_f32(_mm_max_ss(v, _mm_shuffle_ps::<1>(v, v)))
    }
}

/// El menor de cuatro.
///
/// # Safety
/// Hace falta SSE2.
#[inline(always)]
unsafe fn least(v: __m128) -> f32 {
    unsafe {
        let v = _mm_min_ps(v, _mm_movehl_ps(v, v));
        _mm_cvtss_f32(_mm_min_ss(v, _mm_shuffle_ps::<1>(v, v)))
    }
}
