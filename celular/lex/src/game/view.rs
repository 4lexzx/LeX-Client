//! Cuánto abarca la vista. El juego se lo pregunta en cada fotograma a una función de una
//! tabla, y ella ya cuenta con lo que se abre al correr y lo que se cierra con el arco. LeX
//! está en medio: así sabe el ángulo exacto y, con el zoom, contesta uno más estrecho sin
//! tocar tu campo de visión.

use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use crate::hook::{Original, vtable};
use crate::{info, warning};

static ORIGINAL: Original = Original::new();
/// El último ángulo, en grados y ya con el zoom, y cuándo se preguntó.
static SEEN: AtomicU32 = AtomicU32::new(0);
static WHEN: AtomicU64 = AtomicU64::new(0);
/// Cuántas veces más grande se ve todo.
static ZOOM: AtomicU32 = AtomicU32::new(0x3F80_0000);

/// La respuesta: el ángulo en radianes y, encima, si lo hay.
type Angle = unsafe extern "C" fn(*mut c_void) -> u64;
const SOME: u64 = 1 << 32;

/// El ángulo, en grados, con el que todo se ve `by` veces más grande.
pub fn narrowed(degrees: f32, by: f32) -> f32 {
    2.0 * ((degrees.to_radians() / 2.0).tan() / by).atan().to_degrees()
}

unsafe extern "C" fn angle(view: *mut c_void) -> u64 {
    let own = unsafe { ORIGINAL.get::<Angle>()(view) };
    if own & SOME == 0 || !crate::active() {
        return own;
    }
    let degrees = f32::from_bits(own as u32).to_degrees();
    let zoom = f32::from_bits(ZOOM.load(Ordering::Relaxed));
    let seen = if zoom > 1.0 { narrowed(degrees, zoom) } else { degrees };
    SEEN.store(seen.to_bits(), Ordering::Relaxed);
    WHEN.store(crate::now().to_bits(), Ordering::Relaxed);
    if zoom > 1.0 { own & !u64::from(u32::MAX) | u64::from(seen.to_radians().to_bits()) } else { own }
}

pub fn install(base: usize, slot: u32) {
    if unsafe { vtable::replace((base + slot as usize) as _, 0, angle as *const (), &ORIGINAL) } {
        info!("ángulo de la vista: listo");
    } else {
        warning!("ángulo de la vista: no se pudo cambiar la función");
    }
}

/// El juego está preguntando: el zoom puede ir por aquí.
pub fn alive(now: f64) -> bool {
    SEEN.load(Ordering::Relaxed) != 0 && now - f64::from_bits(WHEN.load(Ordering::Relaxed)) < 0.5
}

/// `1` es sin zoom.
pub fn zoom(by: f32) {
    ZOOM.store(by.max(1.0).to_bits(), Ordering::Relaxed);
}

/// El campo de visión de verdad, en grados y de arriba abajo.
pub fn fov(now: f64) -> Option<f32> {
    alive(now).then(|| f32::from_bits(SEEN.load(Ordering::Relaxed)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_zoom_answers_a_narrower_view() {
        unsafe extern "C" fn seventy(_: *mut c_void) -> u64 {
            SOME | u64::from(70f32.to_radians().to_bits())
        }
        unsafe extern "C" fn none(_: *mut c_void) -> u64 {
            0
        }
        let _turn = crate::alone();
        ORIGINAL.set(seventy as *const ());
        let ask = || unsafe { angle(std::ptr::null_mut()) };
        // Con LeX apagado, lo del juego tal cual y sin apuntar nada.
        assert_eq!((ask(), fov(crate::now())), (SOME | u64::from(70f32.to_radians().to_bits()), None));
        crate::ACTIVE.store(true, Ordering::Relaxed);
        let own = ask();
        assert!((fov(crate::now()).unwrap() - 70.0).abs() < 0.001 && own & SOME != 0);
        zoom(4.0);
        let near = ask();
        assert!(near & SOME != 0 && (f32::from_bits(near as u32).to_degrees() - narrowed(70.0, 4.0)).abs() < 0.001);
        assert!((fov(crate::now()).unwrap() - narrowed(70.0, 4.0)).abs() < 0.001);
        // Al soltar, exactamente lo del juego. Y si no hay vista, no se inventa.
        zoom(1.0);
        assert_eq!(ask(), own);
        ORIGINAL.set(none as *const ());
        assert_eq!(ask(), 0);
        assert!(!alive(crate::now() + 1.0));
    }
}
