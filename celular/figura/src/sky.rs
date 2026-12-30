//! Lo que se mueve en el fondo: las estrellas, que titilan, y unas motas de luz que suben.

/// Un número entre 0 y 1 que siempre es el mismo para esa casilla: el de `Fondo.java`, que ha
/// pintado ya las estrellas.
fn at(x: i32, y: i32) -> f32 {
    let n = (x.wrapping_mul(374_761_393)).wrapping_add(y.wrapping_mul(668_265_263)) as u32;
    let n = ((n ^ (n >> 13)) as i32).wrapping_mul(1_274_126_177) as u32;
    ((n ^ (n >> 16)) & 0xFFFF) as f32 / 65535.0
}

/// Un cuadradito de luz: su centro y su medio lado, en píxeles, y cuánto brilla.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dot {
    pub at: [f32; 2],
    pub half: f32,
    pub light: f32,
}

const STARS: i32 = 46;
/// Las motas, y cuántas de ellas pasan por delante del personaje.
const MOTES: i32 = 22;
const FRONT: i32 = 7;

pub fn stars([w, h]: [f32; 2], time: f32) -> impl Iterator<Item = Dot> {
    let side = h / 26.0;
    (0..STARS).map(move |i| {
        let blink = (time * (0.5 + 1.3 * at(i, 5)) + at(i, 6) * 6.28).sin().max(0.0);
        Dot { at: [at(i, 1) * w, at(i, 2) * h * 0.62], half: side * (0.05 + 0.05 * at(i, 3)), light: blink * blink * (0.15 + 0.45 * at(i, 4)) }
    })
}

/// Alrededor de donde está el personaje, `x`. `front`: las que le pasan por delante.
pub fn motes([_, h]: [f32; 2], x: f32, time: f32, front: bool) -> impl Iterator<Item = Dot> {
    let side = h / 26.0;
    (0..MOTES).filter(move |i| (*i < FRONT) == front).map(move |i| {
        let turn = time * (0.05 + 0.05 * at(i, 11)) + at(i, 12);
        let (lap, up) = (turn.floor() as i32, turn.fract());
        // En cada vuelta sale por otro sitio.
        let from = (at(i, 20 + lap.rem_euclid(97)) - 0.5) * h * 1.15;
        let sway = (time * 0.7 + at(i, 13) * 6.28).sin() * side * 0.6;
        let light = (up * std::f32::consts::PI).sin().powf(1.4) * (0.25 + 0.4 * at(i, 14));
        Dot { at: [x + from + sway, h * (0.9 - 0.8 * up)], half: side * (0.05 + 0.06 * at(i, 15)), light }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_jumps_from_one_moment_to_the_next() {
        let size = [2408.0, 1080.0];
        assert_eq!(stars(size, 0.0).count(), STARS as usize);
        assert_eq!([true, false].map(|f| motes(size, 1700.0, 3.0, f).count()), [FRONT as usize, (MOTES - FRONT) as usize]);
        for n in 0..4000 {
            let t = n as f32 / 60.0;
            let all = |t: f32| -> Vec<Dot> { stars(size, t).chain(motes(size, 1700.0, t, true)).chain(motes(size, 1700.0, t, false)).collect() };
            for (a, b) in all(t).iter().zip(all(t + 1.0 / 60.0)) {
                assert!((0.0..=0.7).contains(&a.light) && (a.light - b.light).abs() < 0.05, "a los {t}: {a:?} {b:?}");
                // Una mota solo cambia de sitio cuando no se ve.
                assert!((0..2).all(|i| (a.at[i] - b.at[i]).abs() < 4.0) || a.light < 0.02, "a los {t}: {a:?} {b:?}");
            }
        }
    }

    /// Los mismos números que en Java, calculados con él.
    #[test]
    fn the_stars_are_where_the_background_paints_them() {
        for ((x, y), v) in JAVA {
            assert!((at(x, y) - v).abs() < 1e-5, "{x} {y}: {} {v}", at(x, y));
        }
    }
    const JAVA: [((i32, i32), f32); 6] = [((0, 1), 0.641_199_35), ((1, 1), 0.150_514_99), ((7, 2), 0.853_070_86), ((45, 4), 0.003_677_424), ((13, 3), 0.918_348_97), ((31, 1), 0.407_125_95)];
}
