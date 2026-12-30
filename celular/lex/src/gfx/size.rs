//! Con cuántos puntos dibuja el juego. Si su pantalla tiene menos que el cristal, Android la
//! estira hasta llenarlo: cuesta mucho menos dibujarla, y el celular se calienta menos. Los
//! dedos siguen llegando en puntos del cristal, así que hay que traducirlos.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use crate::sys;

/// Los puntos del cristal que ocupa el juego y los que tiene lo que dibuja.
static GLASS: AtomicU64 = AtomicU64::new(0);
static IMAGE: AtomicU64 = AtomicU64::new(0);
/// Qué parte de los del cristal se ha pedido.
static ASKED: AtomicU32 = AtomicU32::new(1.0f32.to_bits());

/// Menos altura que esto, o menos parte del cristal, ya se vería mal.
const LEAST: (i32, f32) = (540, 0.6);

fn pack([w, h]: [i32; 2]) -> u64 {
    u64::from(w.max(0) as u32) << 32 | u64::from(h.max(0) as u32)
}

fn unpack(v: u64) -> [i32; 2] {
    [(v >> 32) as i32, v as u32 as i32]
}

/// Lo que mide la imagen que el juego acaba de dibujar.
pub fn seen(image: [i32; 2]) {
    IMAGE.store(pack(image), Ordering::Relaxed);
}

/// El cristal entero, aunque el juego dibuje con menos puntos.
pub fn glass(image: [i32; 2]) -> [i32; 2] {
    let glass = unpack(GLASS.load(Ordering::Relaxed));
    if glass[1] > 0 { glass } else { image }
}

fn between(glass: [i32; 2], image: [i32; 2]) -> f32 {
    let by = image[1] as f32 / glass[1].max(1) as f32;
    if glass[1] > 0 && (0.2..0.99).contains(&by) { by } else { 1.0 }
}

/// Puntos de lo que dibuja el juego por cada punto del cristal.
pub fn ratio() -> f32 {
    between(unpack(GLASS.load(Ordering::Relaxed)), unpack(IMAGE.load(Ordering::Relaxed)))
}

/// Cuántos puntos de los que dibuja el juego tiene cada punto de Android.
pub fn density() -> Option<f32> {
    sys::density().map(|d| d * ratio())
}

/// La parte más pequeña del cristal con la que los menús del juego se quedan igual de grandes, o
/// casi. `scale`: cuántos puntos mide cada uno de los suyos en una pantalla, siempre enteros.
pub fn smaller(glass: [i32; 2], scale: impl Fn([i32; 2]) -> i32) -> f32 {
    let whole = scale(glass);
    let off = |by: f32| {
        let image = of(glass, by);
        let seen = |s: [i32; 2]| scale(s) as f32 / s[1].max(1) as f32;
        if by < LEAST.1 || image[1] < LEAST.0 { 1.0 } else { (seen(image) / seen(glass) - 1.0).abs() }
    };
    let same = (1..whole).map(|n| n as f32 / whole as f32).find(|by| off(*by) < 0.01);
    same.or_else(|| (60..=92).map(|n| n as f32 / 100.0).find(|by| off(*by) < 0.12)).unwrap_or(1.0)
}

/// Esa parte del cristal, en puntos. Pares: con los impares hay celulares que se lían.
fn of(glass: [i32; 2], by: f32) -> [i32; 2] {
    glass.map(|v| ((v as f32 * by / 2.0).round() as i32 * 2).max(2))
}

/// Pide que el juego dibuje con esa parte de los puntos del cristal. Se puede llamar siempre:
/// solo hace algo cuando cambia.
pub fn want(by: f32) {
    if f32::from_bits(ASKED.load(Ordering::Relaxed)) != by && sys::on_screen_thread(apply) {
        ASKED.store(by.to_bits(), Ordering::Relaxed);
    }
}

/// En el hilo de Android que lleva la pantalla.
fn apply() {
    let by = f32::from_bits(ASKED.load(Ordering::Relaxed));
    let Some(glass) = sys::resize_game(|glass| (by < 1.0).then(|| of(glass, by))) else { return crate::warning!("no se pudo cambiar con cuántos puntos dibuja el juego") };
    GLASS.store(pack(glass), Ordering::Relaxed);
    crate::info!("el juego dibuja {:?} de los {glass:?} del cristal", if by < 1.0 { of(glass, by) } else { glass });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lo que hace el juego: lo más grande que cabe, menos lo que lo hayas achicado.
    fn game(offset: i32) -> impl Fn([i32; 2]) -> i32 {
        move |s| {
            let most = (s[0] / 320).min(s[1] / 240).max(1);
            (most + offset).clamp(1, most)
        }
    }

    #[test]
    fn the_menus_of_the_game_look_just_as_big() {
        for (glass, offset, by) in [([2408, 1080], -1, 2.0 / 3.0), ([2408, 1080], 0, 0.75), ([3088, 1440], -1, 0.67), ([1600, 720], 0, 0.75), ([2408, 1080], -2, 0.89), ([1280, 540], 0, 1.0), ([2560, 1600], 0, 0.67)] {
            let got = smaller(glass, game(offset));
            assert!((got - by).abs() < 0.011, "{glass:?} {offset}: {got}");
            let image = if got < 1.0 { of(glass, got) } else { glass };
            let part = |s: [i32; 2]| game(offset)(s) as f32 / s[1] as f32;
            assert!((part(image) / part(glass) - 1.0).abs() < 0.13, "{image:?}");
        }
    }

    #[test]
    fn fingers_are_only_translated_when_they_have_to() {
        assert_eq!(unpack(pack([2408, 1080])), [2408, 1080]);
        assert_eq!([between([0, 0], [2408, 1080]), between([2408, 1080], [2408, 1080]), between([2408, 1080], [2400, 1076])], [1.0; 3]);
        assert!((between([2408, 1080], [1606, 720]) - 2.0 / 3.0).abs() < 1e-6);
    }
}
