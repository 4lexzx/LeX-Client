//! Lo mismo, número a número: lo que tiene que dar cada operación. Con ellas se
//! comprueban las de los procesadores.
#![allow(non_camel_case_types, unused_unsafe, clippy::missing_safety_doc)]

use core::mem::transmute as to;

#[derive(Clone, Copy, Debug)]
#[repr(C, align(16))]
pub struct __m128([f32; 4]);
#[derive(Clone, Copy, Debug)]
#[repr(C, align(16))]
pub struct __m128i([u8; 16]);

fn pair<T: Copy, R, const N: usize>(a: [T; N], b: [T; N], f: impl Fn(T, T) -> R) -> [R; N] {
    std::array::from_fn(|i| f(a[i], b[i]))
}

/// Las que hacen lo mismo con cada pareja.
macro_rules! each {
    ($($name:ident: $one:ty => $kind:ty, |$a:ident, $b:ident| $f:expr;)*) => {$(
        pub unsafe fn $name(a: $one, b: $one) -> $one {
            unsafe { to(pair(to::<_, $kind>(a), to::<_, $kind>(b), |$a, $b| $f)) }
        }
    )*};
}
const fn all(yes: bool) -> u32 {
    if yes { u32::MAX } else { 0 }
}

each! {
    _mm_add_ps: __m128 => [f32; 4], |a, b| a + b;
    _mm_mul_ps: __m128 => [f32; 4], |a, b| a * b;
    _mm_div_ps: __m128 => [f32; 4], |a, b| a / b;
    _mm_max_ps: __m128 => [f32; 4], |a, b| if a > b { a } else { b };
    _mm_min_ps: __m128 => [f32; 4], |a, b| if a < b { a } else { b };
    _mm_cmpgt_ps: __m128 => [f32; 4], |a, b| all(a > b);
    _mm_cmplt_ps: __m128 => [f32; 4], |a, b| all(a < b);
    _mm_and_ps: __m128 => [u32; 4], |a, b| a & b;
    _mm_or_ps: __m128 => [u32; 4], |a, b| a | b;
    _mm_andnot_ps: __m128 => [u32; 4], |a, b| !a & b;

    _mm_add_epi16: __m128i => [u16; 8], |a, b| a.wrapping_add(b);
    _mm_sub_epi16: __m128i => [u16; 8], |a, b| a.wrapping_sub(b);
    _mm_mullo_epi16: __m128i => [u16; 8], |a, b| a.wrapping_mul(b);
    _mm_max_epi16: __m128i => [i16; 8], |a, b| a.max(b);
    _mm_min_epi16: __m128i => [i16; 8], |a, b| a.min(b);
    _mm_cmpeq_epi8: __m128i => [u8; 16], |a, b| all(a == b) as u8;
    _mm_cmpgt_epi16: __m128i => [i16; 8], |a, b| all(a > b) as u16;
    _mm_cmpeq_epi32: __m128i => [u32; 4], |a, b| all(a == b);
    _mm_and_si128: __m128i => [u32; 4], |a, b| a & b;
    _mm_or_si128: __m128i => [u32; 4], |a, b| a | b;
    _mm_andnot_si128: __m128i => [u32; 4], |a, b| !a & b;
}

pub unsafe fn _mm_set1_ps(a: f32) -> __m128 {
    __m128([a; 4])
}
pub unsafe fn _mm_setr_ps(a: f32, b: f32, c: f32, d: f32) -> __m128 {
    __m128([a, b, c, d])
}
pub unsafe fn _mm_setzero_ps() -> __m128 {
    __m128([0.0; 4])
}
pub unsafe fn _mm_set1_epi8(a: i8) -> __m128i {
    __m128i([a as u8; 16])
}
pub unsafe fn _mm_set1_epi16(a: i16) -> __m128i {
    unsafe { to([a; 8]) }
}
pub unsafe fn _mm_set1_epi32(a: i32) -> __m128i {
    unsafe { to([a; 4]) }
}
#[allow(clippy::too_many_arguments)]
pub unsafe fn _mm_setr_epi16(a: i16, b: i16, c: i16, d: i16, e: i16, f: i16, g: i16, h: i16) -> __m128i {
    unsafe { to([a, b, c, d, e, f, g, h]) }
}
pub unsafe fn _mm_setzero_si128() -> __m128i {
    __m128i([0; 16])
}
pub unsafe fn _mm_castps_si128(a: __m128) -> __m128i {
    unsafe { to(a) }
}
pub unsafe fn _mm_castsi128_ps(a: __m128i) -> __m128 {
    unsafe { to(a) }
}
pub unsafe fn _mm_loadu_ps(from: *const f32) -> __m128 {
    __m128(unsafe { from.cast::<[f32; 4]>().read_unaligned() })
}
pub unsafe fn _mm_storeu_ps(at: *mut f32, a: __m128) {
    unsafe { at.cast::<[f32; 4]>().write_unaligned(a.0) }
}
pub unsafe fn _mm_loadu_si128(from: *const __m128i) -> __m128i {
    __m128i(unsafe { from.cast::<[u8; 16]>().read_unaligned() })
}
pub unsafe fn _mm_storeu_si128(at: *mut __m128i, a: __m128i) {
    unsafe { at.cast::<[u8; 16]>().write_unaligned(a.0) }
}
pub unsafe fn _mm_max_ss(a: __m128, b: __m128) -> __m128 {
    __m128([if a.0[0] > b.0[0] { a.0[0] } else { b.0[0] }, a.0[1], a.0[2], a.0[3]])
}
pub unsafe fn _mm_min_ss(a: __m128, b: __m128) -> __m128 {
    __m128([if a.0[0] < b.0[0] { a.0[0] } else { b.0[0] }, a.0[1], a.0[2], a.0[3]])
}
pub unsafe fn _mm_srli_epi16<const N: i32>(a: __m128i) -> __m128i {
    unsafe { to(to::<_, [u16; 8]>(a).map(|v| v >> N)) }
}
pub unsafe fn _mm_srli_epi32<const N: i32>(a: __m128i) -> __m128i {
    unsafe { to(to::<_, [u32; 4]>(a).map(|v| v >> N)) }
}
pub unsafe fn _mm_slli_epi32<const N: i32>(a: __m128i) -> __m128i {
    unsafe { to(to::<_, [u32; 4]>(a).map(|v| v << N)) }
}
pub unsafe fn _mm_cvttps_epi32(a: __m128) -> __m128i {
    unsafe { to(a.0.map(|v| v as i32)) }
}
pub unsafe fn _mm_packus_epi16(a: __m128i, b: __m128i) -> __m128i {
    let (a, b): ([i16; 8], [i16; 8]) = unsafe { (to(a), to(b)) };
    __m128i(std::array::from_fn(|i| if i < 8 { a[i] } else { b[i - 8] }.clamp(0, 255) as u8))
}
pub unsafe fn _mm_madd_epi16(a: __m128i, b: __m128i) -> __m128i {
    let (a, b): ([i16; 8], [i16; 8]) = unsafe { (to(a), to(b)) };
    let one = |i: usize| i32::from(a[i]) * i32::from(b[i]);
    unsafe { to(std::array::from_fn::<i32, 4, _>(|i| one(i * 2).wrapping_add(one(i * 2 + 1)))) }
}
/// Lo de los dos, uno de cada en orden, desde `from`.
fn mixed<const N: usize>(a: __m128i, b: __m128i, wide: usize, from: usize) -> [u8; N] {
    std::array::from_fn(|i| if i / wide % 2 == 0 { &a } else { &b }.0[from + i / (wide * 2) * wide + i % wide])
}
pub unsafe fn _mm_unpacklo_epi8(a: __m128i, b: __m128i) -> __m128i {
    __m128i(mixed(a, b, 1, 0))
}
pub unsafe fn _mm_unpackhi_epi8(a: __m128i, b: __m128i) -> __m128i {
    __m128i(mixed(a, b, 1, 8))
}
pub unsafe fn _mm_unpacklo_epi32(a: __m128i, b: __m128i) -> __m128i {
    __m128i(mixed(a, b, 4, 0))
}
pub unsafe fn _mm_unpacklo_epi64(a: __m128i, b: __m128i) -> __m128i {
    __m128i(mixed(a, b, 8, 0))
}
pub unsafe fn _mm_unpackhi_epi64(a: __m128i, b: __m128i) -> __m128i {
    __m128i(mixed(a, b, 8, 8))
}
/// Cuáles pide una mezcla fija.
fn picks(n: i32) -> [usize; 4] {
    std::array::from_fn(|i| (n >> (i * 2) & 3) as usize)
}
pub unsafe fn _mm_shufflelo_epi16<const N: i32>(a: __m128i) -> __m128i {
    let v: [u16; 8] = unsafe { to(a) };
    unsafe { to(std::array::from_fn::<u16, 8, _>(|i| if i < 4 { v[picks(N)[i]] } else { v[i] })) }
}
pub unsafe fn _mm_shufflehi_epi16<const N: i32>(a: __m128i) -> __m128i {
    let v: [u16; 8] = unsafe { to(a) };
    unsafe { to(std::array::from_fn::<u16, 8, _>(|i| if i < 4 { v[i] } else { v[4 + picks(N)[i - 4]] })) }
}
pub unsafe fn _mm_shuffle_ps<const N: i32>(a: __m128, b: __m128) -> __m128 {
    let p = picks(N);
    __m128([a.0[p[0]], a.0[p[1]], b.0[p[2]], b.0[p[3]]])
}
pub unsafe fn _mm_movehl_ps(a: __m128, b: __m128) -> __m128 {
    __m128([b.0[2], b.0[3], a.0[2], a.0[3]])
}
pub unsafe fn _mm_cvtss_f32(a: __m128) -> f32 {
    a.0[0]
}
pub unsafe fn _mm_cvtsi128_si64(a: __m128i) -> i64 {
    unsafe { to::<_, [i64; 2]>(a)[0] }
}
pub unsafe fn _mm_cvtsi32_si128(a: i32) -> __m128i {
    unsafe { to([a, 0, 0, 0]) }
}
pub unsafe fn _mm_movemask_epi8(a: __m128i) -> i32 {
    (0..16).map(|i| i32::from(a.0[i] >> 7) << i).sum()
}
pub unsafe fn _mm_movemask_ps(a: __m128) -> i32 {
    (0..4).map(|i| ((a.0[i].to_bits() >> 31) as i32) << i).sum()
}
