//! Las operaciones del procesador en el que se prueba dan lo mismo que hacerlas
//! número a número: en un PC, las suyas; en un celular, las de `neon`.

use core::mem::transmute as to;

use crate::plain;
use std::arch::x86_64 as chip;

/// Números que no se acaban, siempre los mismos.
struct Dice(u64);
impl Dice {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        self.0 ^ self.0 >> 29
    }
    /// Con los casos de los que hay que fiarse: extremos, ceros y justo en medio.
    fn whole(&mut self) -> [u8; 16] {
        let kind = self.next() >> 40 & 3;
        std::array::from_fn(|_| match (kind, self.next() >> 24) {
            (0, v) => v as u8,
            (1, v) => [0, 1, 0x7F, 0x80, 0xFF][v as usize % 5],
            (2, v) => if v % 3 == 0 { v as u8 } else { 0 },
            (_, v) => if v & 1 == 0 { 0xFF } else { 0 },
        })
    }
    fn real(&mut self) -> [f32; 4] {
        std::array::from_fn(|_| match self.next() >> 30 & 15 {
            0 => 0.0,
            1 => -0.0,
            2 => f32::NAN,
            3 => f32::INFINITY,
            4 => f32::NEG_INFINITY,
            5 => 1.0,
            _ => ((self.next() >> 32) as i32 as f32) / 65_536.0,
        })
    }
}

/// Dos resultados son el mismo, bit a bit. Lo que no es un número, da igual cómo no
/// lo sea.
fn same(name: &str, a: [u32; 4], b: [u32; 4], real: bool) {
    for i in 0..4 {
        let nan = |v: u32| f32::from_bits(v).is_nan();
        assert!(a[i] == b[i] || real && nan(a[i]) && nan(b[i]), "{name}: {a:08X?} y no {b:08X?}");
    }
}

#[test]
fn every_operation_gives_the_same() {
    let mut dice = Dice(7);
    for _ in 0..20_000 {
        let (a, b) = (dice.whole(), dice.whole());
        macro_rules! whole {
            ($($name:ident $(::<$n:literal>)? ($($v:ident),+);)*) => {$(
                same(stringify!($name), unsafe { to(chip::$name $(::<$n>)? ($(to($v)),+)) }, unsafe { to(plain::$name $(::<$n>)? ($(to($v)),+)) }, false);
            )*};
        }
        whole! {
            _mm_add_epi16(a, b); _mm_sub_epi16(a, b); _mm_mullo_epi16(a, b); _mm_madd_epi16(a, b);
            _mm_max_epi16(a, b); _mm_min_epi16(a, b);
            _mm_cmpeq_epi8(a, b); _mm_cmpgt_epi16(a, b); _mm_cmpeq_epi32(a, b); _mm_cmpeq_epi32(a, a);
            _mm_and_si128(a, b); _mm_or_si128(a, b); _mm_andnot_si128(a, b);
            _mm_unpacklo_epi8(a, b); _mm_unpackhi_epi8(a, b); _mm_unpacklo_epi32(a, b); _mm_unpacklo_epi64(a, b); _mm_unpackhi_epi64(a, b);
            _mm_packus_epi16(a, b);
            _mm_srli_epi16::<2>(a); _mm_srli_epi16::<7>(a); _mm_srli_epi16::<8>(a); _mm_srli_epi32::<24>(a); _mm_slli_epi32::<16>(a);
            _mm_shufflelo_epi16::<0xFF>(a); _mm_shufflehi_epi16::<0xFF>(a); _mm_shufflelo_epi16::<0>(a); _mm_shufflehi_epi16::<0>(a);
            _mm_shufflelo_epi16::<0b11_00_10_01>(a); _mm_shufflehi_epi16::<0b11_00_10_01>(a);
            _mm_shufflelo_epi16::<0b11_01_00_10>(a); _mm_shufflehi_epi16::<0b11_01_00_10>(a);
        }
        let (x, y) = (dice.real(), dice.real());
        macro_rules! real {
            ($($name:ident $(::<$n:literal>)? ($($v:ident),+);)*) => {$(
                same(stringify!($name), unsafe { to(chip::$name $(::<$n>)? ($(to($v)),+)) }, unsafe { to(plain::$name $(::<$n>)? ($(to($v)),+)) }, true);
            )*};
        }
        real! {
            _mm_add_ps(x, y); _mm_mul_ps(x, y); _mm_div_ps(x, y); _mm_max_ps(x, y); _mm_min_ps(x, y);
            _mm_max_ss(x, y); _mm_min_ss(x, y); _mm_movehl_ps(x, y); _mm_shuffle_ps::<1>(x, y);
        }
        whole! {
            _mm_cmpgt_ps(x, y); _mm_cmplt_ps(x, y); _mm_and_ps(x, y); _mm_or_ps(x, y); _mm_andnot_ps(x, y);
        }
        // El dibujo solo convierte lo que cabe en su textura.
        let z = x.map(|v| if v.abs() < 32_768.0 { v } else { 0.0 });
        whole! { _mm_cvttps_epi32(z); }

        let (n, w) = (dice.next() as i32, dice.next() as i16);
        whole! { _mm_set1_epi32(n); _mm_cvtsi32_si128(n); _mm_set1_epi16(w); }
        same("_mm_set1_epi8", unsafe { to(chip::_mm_set1_epi8(n as i8)) }, unsafe { to(plain::_mm_set1_epi8(n as i8)) }, false);
        let [c, d, e, f] = [0, 16, 32, 48].map(|k| (dice.0 >> k) as i16);
        same("_mm_setr_epi16", unsafe { to(chip::_mm_setr_epi16(c, d, e, f, w, d, c, e)) }, unsafe { to(plain::_mm_setr_epi16(c, d, e, f, w, d, c, e)) }, false);
        same("_mm_setr_ps", unsafe { to(chip::_mm_setr_ps(x[0], x[1], x[2], x[3])) }, x.map(f32::to_bits), true);
        same("_mm_set1_ps", unsafe { to(chip::_mm_set1_ps(x[1])) }, [x[1].to_bits(); 4], true);
        same("los de cero", unsafe { to(chip::_mm_or_si128(chip::_mm_setzero_si128(), chip::_mm_castps_si128(chip::_mm_setzero_ps()))) }, [0; 4], false);
        same("_mm_castsi128_ps", unsafe { to(chip::_mm_castsi128_ps(to(a))) }, unsafe { to(a) }, false);
        unsafe {
            assert_eq!(chip::_mm_movemask_epi8(to(a)), plain::_mm_movemask_epi8(to(a)), "{a:?}");
            assert_eq!(chip::_mm_movemask_ps(to(a)), plain::_mm_movemask_ps(to(a)), "{a:?}");
            assert_eq!(chip::_mm_cvtsi128_si64(to(a)), plain::_mm_cvtsi128_si64(to(a)));
            assert_eq!(chip::_mm_cvtss_f32(to(a)).to_bits(), plain::_mm_cvtss_f32(to(a)).to_bits());
        }
        // Leer y escribir donde toque, aunque no esté alineado.
        let mut long: [u8; 40] = std::array::from_fn(|i| i as u8);
        unsafe {
            let at = long.as_mut_ptr().add(3);
            chip::_mm_storeu_si128(at.cast(), to(a));
            assert_eq!(to::<_, [u8; 16]>(chip::_mm_loadu_si128(at.cast())), a);
            chip::_mm_storeu_ps(at.add(17).cast(), to(b));
            assert_eq!(to::<_, [u8; 16]>(chip::_mm_loadu_ps(at.add(17).cast())), b);
        }
        assert_eq!((long[2], long[19], long[36]), (2, 19, 36));
    }
}
