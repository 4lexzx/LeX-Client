//! Las operaciones del dibujo, con las del procesador de un celular. Se llaman como
//! en un PC porque así las pide el dibujo; aquí solo están las que usa.
#![allow(non_camel_case_types, unused_unsafe, clippy::missing_safety_doc, clippy::missing_transmute_annotations)]

use core::arch::aarch64::*;
use core::mem::transmute as to;

pub type __m128 = float32x4_t;
pub type __m128i = uint8x16_t;

/// Las que son una sola del procesador, con los tipos en los que la da.
macro_rules! same {
    ($($name:ident($($a:ident: $t:ty),*) -> $out:ty = $f:ident;)*) => {$(
        #[inline(always)]
        pub unsafe fn $name($($a: $t),*) -> $out {
            unsafe { to($f($(to($a)),*)) }
        }
    )*};
}

same! {
    _mm_set1_ps(a: f32) -> __m128 = vdupq_n_f32;
    _mm_add_ps(a: __m128, b: __m128) -> __m128 = vaddq_f32;
    _mm_mul_ps(a: __m128, b: __m128) -> __m128 = vmulq_f32;
    _mm_div_ps(a: __m128, b: __m128) -> __m128 = vdivq_f32;
    _mm_cmpgt_ps(a: __m128, b: __m128) -> __m128 = vcgtq_f32;
    _mm_cmplt_ps(a: __m128, b: __m128) -> __m128 = vcltq_f32;
    _mm_and_ps(a: __m128, b: __m128) -> __m128 = vandq_u32;
    _mm_or_ps(a: __m128, b: __m128) -> __m128 = vorrq_u32;

    _mm_set1_epi8(a: i8) -> __m128i = vdupq_n_s8;
    _mm_set1_epi16(a: i16) -> __m128i = vdupq_n_s16;
    _mm_set1_epi32(a: i32) -> __m128i = vdupq_n_s32;
    _mm_add_epi16(a: __m128i, b: __m128i) -> __m128i = vaddq_u16;
    _mm_sub_epi16(a: __m128i, b: __m128i) -> __m128i = vsubq_u16;
    _mm_mullo_epi16(a: __m128i, b: __m128i) -> __m128i = vmulq_u16;
    _mm_max_epi16(a: __m128i, b: __m128i) -> __m128i = vmaxq_s16;
    _mm_min_epi16(a: __m128i, b: __m128i) -> __m128i = vminq_s16;
    _mm_cmpeq_epi8(a: __m128i, b: __m128i) -> __m128i = vceqq_u8;
    _mm_cmpgt_epi16(a: __m128i, b: __m128i) -> __m128i = vcgtq_s16;
    _mm_cmpeq_epi32(a: __m128i, b: __m128i) -> __m128i = vceqq_u32;
    _mm_and_si128(a: __m128i, b: __m128i) -> __m128i = vandq_u8;
    _mm_or_si128(a: __m128i, b: __m128i) -> __m128i = vorrq_u8;
    _mm_unpacklo_epi8(a: __m128i, b: __m128i) -> __m128i = vzip1q_u8;
    _mm_unpackhi_epi8(a: __m128i, b: __m128i) -> __m128i = vzip2q_u8;
    _mm_unpacklo_epi32(a: __m128i, b: __m128i) -> __m128i = vzip1q_u32;
    _mm_unpacklo_epi64(a: __m128i, b: __m128i) -> __m128i = vzip1q_u64;
    _mm_unpackhi_epi64(a: __m128i, b: __m128i) -> __m128i = vzip2q_u64;
    _mm_cvttps_epi32(a: __m128) -> __m128i = vcvtq_s32_f32;
}

#[inline(always)]
pub unsafe fn _mm_setzero_ps() -> __m128 {
    unsafe { vdupq_n_f32(0.0) }
}
#[inline(always)]
pub unsafe fn _mm_setzero_si128() -> __m128i {
    unsafe { vdupq_n_u8(0) }
}
#[inline(always)]
pub unsafe fn _mm_setr_ps(a: f32, b: f32, c: f32, d: f32) -> __m128 {
    unsafe { to([a, b, c, d]) }
}
#[inline(always)]
#[allow(clippy::too_many_arguments)]
pub unsafe fn _mm_setr_epi16(a: i16, b: i16, c: i16, d: i16, e: i16, f: i16, g: i16, h: i16) -> __m128i {
    unsafe { to([a, b, c, d, e, f, g, h]) }
}
#[inline(always)]
pub unsafe fn _mm_castps_si128(a: __m128) -> __m128i {
    unsafe { to(a) }
}
#[inline(always)]
pub unsafe fn _mm_castsi128_ps(a: __m128i) -> __m128 {
    unsafe { to(a) }
}

#[inline(always)]
pub unsafe fn _mm_loadu_ps(from: *const f32) -> __m128 {
    unsafe { vld1q_f32(from) }
}
#[inline(always)]
pub unsafe fn _mm_storeu_ps(at: *mut f32, a: __m128) {
    unsafe { vst1q_f32(at, a) }
}
#[inline(always)]
pub unsafe fn _mm_loadu_si128(from: *const __m128i) -> __m128i {
    unsafe { vld1q_u8(from.cast()) }
}
#[inline(always)]
pub unsafe fn _mm_storeu_si128(at: *mut __m128i, a: __m128i) {
    unsafe { vst1q_u8(at.cast(), a) }
}

/// El dibujo cuenta con que, si el primero no es un número, sale el segundo: así
/// nunca lee fuera de la textura. Las del celular no lo hacen así.
#[inline(always)]
pub unsafe fn _mm_max_ps(a: __m128, b: __m128) -> __m128 {
    unsafe { vbslq_f32(vcgtq_f32(a, b), a, b) }
}
#[inline(always)]
pub unsafe fn _mm_min_ps(a: __m128, b: __m128) -> __m128 {
    unsafe { vbslq_f32(vcltq_f32(a, b), a, b) }
}
#[inline(always)]
pub unsafe fn _mm_max_ss(a: __m128, b: __m128) -> __m128 {
    unsafe { vsetq_lane_f32::<0>(vgetq_lane_f32::<0>(_mm_max_ps(a, b)), a) }
}
#[inline(always)]
pub unsafe fn _mm_min_ss(a: __m128, b: __m128) -> __m128 {
    unsafe { vsetq_lane_f32::<0>(vgetq_lane_f32::<0>(_mm_min_ps(a, b)), a) }
}

#[inline(always)]
pub unsafe fn _mm_andnot_ps(a: __m128, b: __m128) -> __m128 {
    unsafe { to(vbicq_u32(to(b), to(a))) }
}
#[inline(always)]
pub unsafe fn _mm_andnot_si128(a: __m128i, b: __m128i) -> __m128i {
    unsafe { vbicq_u8(b, a) }
}

#[inline(always)]
pub unsafe fn _mm_srli_epi16<const N: i32>(a: __m128i) -> __m128i {
    unsafe { to(vshrq_n_u16::<N>(to(a))) }
}
#[inline(always)]
pub unsafe fn _mm_srli_epi32<const N: i32>(a: __m128i) -> __m128i {
    unsafe { to(vshrq_n_u32::<N>(to(a))) }
}
#[inline(always)]
pub unsafe fn _mm_slli_epi32<const N: i32>(a: __m128i) -> __m128i {
    unsafe { to(vshlq_n_u32::<N>(to(a))) }
}

#[inline(always)]
pub unsafe fn _mm_packus_epi16(a: __m128i, b: __m128i) -> __m128i {
    unsafe { vqmovun_high_s16(vqmovun_s16(to(a)), to(b)) }
}
#[inline(always)]
pub unsafe fn _mm_madd_epi16(a: __m128i, b: __m128i) -> __m128i {
    unsafe {
        let (a, b) = (to::<_, int16x8_t>(a), to::<_, int16x8_t>(b));
        to(vpaddq_s32(vmull_s16(vget_low_s16(a), vget_low_s16(b)), vmull_high_s16(a, b)))
    }
}

/// El sitio de un color en cada píxel: las mezclas fijas acaban siendo una sola
/// operación.
#[inline(always)]
pub unsafe fn _mm_shufflelo_epi16<const N: i32>(a: __m128i) -> __m128i {
    unsafe {
        let v: [u16; 8] = to(a);
        to([v[N as usize & 3], v[N as usize >> 2 & 3], v[N as usize >> 4 & 3], v[N as usize >> 6 & 3], v[4], v[5], v[6], v[7]])
    }
}
#[inline(always)]
pub unsafe fn _mm_shufflehi_epi16<const N: i32>(a: __m128i) -> __m128i {
    unsafe {
        let v: [u16; 8] = to(a);
        to([v[0], v[1], v[2], v[3], v[4 + (N as usize & 3)], v[4 + (N as usize >> 2 & 3)], v[4 + (N as usize >> 4 & 3)], v[4 + (N as usize >> 6 & 3)]])
    }
}
#[inline(always)]
pub unsafe fn _mm_shuffle_ps<const N: i32>(a: __m128, b: __m128) -> __m128 {
    unsafe {
        let (a, b): ([f32; 4], [f32; 4]) = (to(a), to(b));
        to([a[N as usize & 3], a[N as usize >> 2 & 3], b[N as usize >> 4 & 3], b[N as usize >> 6 & 3]])
    }
}
#[inline(always)]
pub unsafe fn _mm_movehl_ps(a: __m128, b: __m128) -> __m128 {
    unsafe { to(vzip2q_u64(to(b), to(a))) }
}

#[inline(always)]
pub unsafe fn _mm_cvtss_f32(a: __m128) -> f32 {
    unsafe { vgetq_lane_f32::<0>(a) }
}
#[inline(always)]
pub unsafe fn _mm_cvtsi128_si64(a: __m128i) -> i64 {
    unsafe { vgetq_lane_s64::<0>(to(a)) }
}
#[inline(always)]
pub unsafe fn _mm_cvtsi32_si128(a: i32) -> __m128i {
    unsafe { to(vsetq_lane_s32::<0>(a, vdupq_n_s32(0))) }
}

/// El primer bit de cada uno, todos juntos.
#[inline(always)]
pub unsafe fn _mm_movemask_epi8(a: __m128i) -> i32 {
    unsafe {
        let each: uint8x16_t = to([1u8, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128]);
        let v = vandq_u8(to(vshrq_n_s8::<7>(to(a))), each);
        let v = vpaddq_u8(v, v);
        let v = vpaddq_u8(v, v);
        i32::from(vgetq_lane_u16::<0>(to(vpaddq_u8(v, v))))
    }
}
#[inline(always)]
pub unsafe fn _mm_movemask_ps(a: __m128) -> i32 {
    unsafe {
        let each: int32x4_t = to([0i32, 1, 2, 3]);
        vaddvq_u32(vshlq_u32(vshrq_n_u32::<31>(to(a)), each)) as i32
    }
}
