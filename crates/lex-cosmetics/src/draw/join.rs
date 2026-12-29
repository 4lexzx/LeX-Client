//! De los puntos de más, a los píxeles de la imagen.

use std::arch::x86_64::*;

use super::{EMPTY, Slate};
use crate::model::Rgba;

impl Slate {
    /// Junta los puntos en píxeles: `S` por `S` en cada uno. El color de un punto ya
    /// va multiplicado por lo que tapa; `over`: se deja así.
    pub(super) fn join<const S: usize, T: Copy>(&self, out: &mut [T], over: bool, make: &impl Fn(Rgba) -> T) {
        let (w, none) = (self.w / S, make([0; 4]));
        for (i, line) in out.chunks_mut(w).enumerate() {
            let top = i * S;
            let spans = &self.spans[top..top + S];
            let [from, to] = spans.iter().fold(EMPTY, |a, s| [a[0].min(s[0]), a[1].max(s[1])]).map(|x| x as usize);
            if from >= to {
                line.fill(none);
                continue;
            }
            let (from, to) = (from / S, to.div_ceil(S).min(w));
            line[..from].fill(none);
            line[to..].fill(none);
            let points = &self.color[top * self.stride..(top + S) * self.stride];
            let mut next = from;
            if S == 2 {
                // De cuatro en cuatro, donde todo está tapado o ya vale como está.
                let (up, down) = points.split_at(self.stride);
                while next + 4 <= to {
                    let (px, whole) = four(&up[next * 2..next * 2 + 8], &down[next * 2..next * 2 + 8]);
                    if over || whole {
                        for (to, px) in line[next..next + 4].iter_mut().zip(px) {
                            *to = make(px);
                        }
                    } else {
                        for x in next..next + 4 {
                            line[x] = make(one::<S>(points, self.stride, x, over));
                        }
                    }
                    next += 4;
                }
            }
            for x in next..to {
                line[x] = make(one::<S>(points, self.stride, x, over));
            }
        }
    }
}

/// Un píxel con los suyos.
#[inline]
fn one<const S: usize>(points: &[Rgba], stride: usize, x: usize, over: bool) -> Rgba {
    let all = (S * S) as u32;
    // Dos colores en cada número: se suman de dos en dos.
    let (mut rb, mut ga) = (0u32, 0u32);
    for row in points.chunks_exact(stride) {
        for c in &row[x * S..x * S + S] {
            let c = u32::from_le_bytes(*c);
            rb += c & 0x00FF_00FF;
            ga += c >> 8 & 0x00FF_00FF;
        }
    }
    let (sum, a) = ([rb & 0xFFFF, ga & 0xFFFF, rb >> 16], ga >> 16);
    let part = |v: u32| ((v + all / 2) / all) as u8;
    let [r, g, b] = if over || a == 255 * all { sum.map(part) } else { sum.map(|v| ((v * 255 + a / 2) / a.max(1)).min(255) as u8) };
    [r, g, b, part(a)]
}

/// Cuatro píxeles con sus dos filas de ocho puntos, y si están tapados del todo.
#[inline(always)]
fn four(up: &[Rgba], down: &[Rgba]) -> ([Rgba; 4], bool) {
    assert!(up.len() == 8 && down.len() == 8);
    let mut out = [[0; 4]; 4];
    // SAFETY: SSE2 lo tiene todo x86-64. Hay ocho puntos de cuatro bytes en cada
    // fila, y se leen cuatro desde el primero y cuatro desde el quinto; y se
    // escriben los dieciséis bytes de cuatro píxeles.
    let whole = unsafe {
        let [a, b] = [_mm_loadu_si128(up.as_ptr().cast()), _mm_loadu_si128(up.as_ptr().add(4).cast())];
        let [c, d] = [_mm_loadu_si128(down.as_ptr().cast()), _mm_loadu_si128(down.as_ptr().add(4).cast())];
        let px = _mm_packus_epi16(half(a, c), half(b, d));
        _mm_storeu_si128(out.as_mut_ptr().cast(), px);
        _mm_movemask_epi8(_mm_cmpeq_epi8(px, _mm_set1_epi8(-1))) & 0x8888 == 0x8888
    };
    (out, whole)
}

/// Dos píxeles, de cuatro puntos de una fila y los cuatro de debajo.
///
/// # Safety
/// Hace falta SSE2.
#[inline(always)]
unsafe fn half(up: __m128i, down: __m128i) -> __m128i {
    unsafe {
        let zero = _mm_setzero_si128();
        let first = _mm_add_epi16(_mm_unpacklo_epi8(up, zero), _mm_unpacklo_epi8(down, zero));
        let second = _mm_add_epi16(_mm_unpackhi_epi8(up, zero), _mm_unpackhi_epi8(down, zero));
        // Cada uno con el que tiene al lado.
        let all = _mm_add_epi16(_mm_unpacklo_epi64(first, second), _mm_unpackhi_epi64(first, second));
        _mm_srli_epi16::<2>(_mm_add_epi16(all, _mm_set1_epi16(2)))
    }
}
