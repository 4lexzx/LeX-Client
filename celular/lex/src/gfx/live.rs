//! Texturas del paquete de LeX que el cliente mira o repinta en vivo.
//!
//! El paquete trae algunas imágenes con tamaños que no usa nadie más. Cuando el
//! juego sube una, pasa por aquí y se apunta cuál es: así se sabe que la mira
//! está en pantalla y se puede cambiar el brillo de encantamiento sin volver a
//! cargar nada.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

use lex_pack::Image;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Live {
    /// La mira del juego: transparente cuando la dibuja LeX.
    Crosshair,
    GlintItem,
    GlintActor,
}
const KINDS: usize = 3;
/// Tamaño de cada una en el paquete.
pub const SIZES: [(u32, u32); KINDS] = [(67, 67), (139, 139), (141, 141)];

struct Slot {
    /// El número que le ha dado el juego, y cuántos niveles de detalle tiene.
    name: AtomicU32,
    levels: AtomicU32,
    /// Milisegundos de la última vez que se usó.
    seen: AtomicU64,
    /// Lo que se quiere ver en ella.
    image: Mutex<Option<Image>>,
    dirty: AtomicBool,
}

static SLOTS: [Slot; KINDS] = [const { Slot { name: AtomicU32::new(0), levels: AtomicU32::new(0), seen: AtomicU64::new(0), image: Mutex::new(None), dirty: AtomicBool::new(false) } }; KINDS];

fn millis() -> u64 {
    (crate::now() * 1000.0) as u64 + 1
}

/// Pone una imagen en una de ellas, del tamaño exacto.
pub fn set(which: Live, image: Image) {
    let slot = &SLOTS[which as usize];
    debug_assert_eq!((image.w as u32, image.h as u32), SIZES[which as usize]);
    let mut held = slot.image.lock().unwrap_or_else(|e| e.into_inner());
    if held.as_ref() != Some(&image) {
        *held = Some(image);
        slot.dirty.store(true, Ordering::Release);
    }
}

/// La mira del juego está en pantalla.
pub fn crosshair_seen() -> bool {
    let at = SLOTS[Live::Crosshair as usize].seen.load(Ordering::Relaxed);
    at != 0 && millis().saturating_sub(at) < 150
}

/// Hay alguna que repintar y se sabe dónde está.
pub fn waiting() -> bool {
    SLOTS.iter().any(|s| s.dirty.load(Ordering::Acquire) && s.name.load(Ordering::Acquire) != 0)
}

/// Tras cambiar de contexto los números son otros: hay que volver a verlas.
pub fn forget() {
    for slot in &SLOTS {
        slot.name.store(0, Ordering::Release);
        slot.dirty.store(true, Ordering::Release);
    }
}

/// El juego le da tamaño a una textura.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
fn sized(name: impl FnOnce() -> u32, level: u32, levels: u32, w: i32, h: i32) {
    let Some(slot) = SIZES.iter().position(|s| (s.0 as i32 >> level, s.1 as i32 >> level) == (w, h)).map(|i| &SLOTS[i]) else { return };
    let name = name();
    if name == 0 {
        return;
    }
    if level == 0 {
        slot.name.store(name, Ordering::Release);
        slot.levels.store(levels.max(1), Ordering::Release);
        slot.dirty.store(true, Ordering::Release);
    } else if slot.name.load(Ordering::Acquire) == name {
        slot.levels.fetch_max(level + 1, Ordering::AcqRel);
    }
}

/// El juego va a usar una textura.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
#[inline]
fn used(name: u32) {
    if name != 0 && name == SLOTS[Live::Crosshair as usize].name.load(Ordering::Relaxed) {
        SLOTS[Live::Crosshair as usize].seen.store(millis(), Ordering::Relaxed);
    }
}

#[cfg_attr(not(target_os = "android"), allow(dead_code))]
fn gone(names: &[u32]) {
    for slot in &SLOTS {
        let held = slot.name.load(Ordering::Acquire);
        if held != 0 && names.contains(&held) {
            slot.name.store(0, Ordering::Release);
        }
    }
}

#[cfg(target_os = "android")]
pub use hooks::{install, repaint};

#[cfg(target_os = "android")]
mod hooks {
    use std::ffi::{CStr, c_char, c_void};
    use std::sync::atomic::Ordering;

    use super::{SLOTS, gone, sized, used};
    use crate::gfx::gl::*;
    use crate::hook::{self, Original};
    use crate::warning;

    static IMAGE: Original = Original::new();
    static STORAGE: Original = Original::new();
    static ADDRESS: Original = Original::new();
    static BIND: Original = Original::new();
    static DELETE: Original = Original::new();

    fn bound() -> u32 {
        integer(TEXTURE_BINDING_2D) as u32
    }

    #[allow(clippy::too_many_arguments)]
    unsafe extern "C" fn image(target: u32, level: i32, inner: i32, w: i32, h: i32, border: i32, format: u32, kind: u32, data: *const c_void) {
        let f: unsafe extern "C" fn(u32, i32, i32, i32, i32, i32, u32, u32, *const c_void) = unsafe { IMAGE.get() };
        unsafe { f(target, level, inner, w, h, border, format, kind, data) };
        if target == TEXTURE_2D && (0..12).contains(&level) {
            sized(bound, level as u32, 1, w, h);
        }
    }

    unsafe extern "C" fn storage(target: u32, levels: i32, format: u32, w: i32, h: i32) {
        let f: unsafe extern "C" fn(u32, i32, u32, i32, i32) = unsafe { STORAGE.get() };
        unsafe { f(target, levels, format, w, h) };
        if target == TEXTURE_2D {
            sized(bound, 0, levels.max(1) as u32, w, h);
        }
    }

    /// Las funciones más nuevas de OpenGL el juego las pide por su nombre.
    unsafe extern "C" fn address(name: *const c_char) -> *const () {
        let f: unsafe extern "C" fn(*const c_char) -> *const () = unsafe { ADDRESS.get() };
        let real = unsafe { f(name) };
        if real.is_null() || name.is_null() || ![c"glTexStorage2D", c"glTexStorage2DEXT"].contains(&unsafe { CStr::from_ptr(name) }) {
            return real;
        }
        STORAGE.set(real);
        storage as *const ()
    }

    unsafe extern "C" fn bind(target: u32, name: u32) {
        used(name);
        let f: unsafe extern "C" fn(u32, u32) = unsafe { BIND.get() };
        unsafe { f(target, name) }
    }

    unsafe extern "C" fn delete(count: i32, names: *const u32) {
        if count > 0 && !names.is_null() {
            gone(unsafe { std::slice::from_raw_parts(names, count as usize) });
        }
        let f: unsafe extern "C" fn(i32, *const u32) = unsafe { DELETE.get() };
        unsafe { f(count, names) }
    }

    pub fn install() {
        let all: [(&CStr, *const (), &Original); 4] =
            [(c"glTexImage2D", image as *const (), &IMAGE), (c"eglGetProcAddress", address as *const (), &ADDRESS), (c"glBindTexture", bind as *const (), &BIND), (c"glDeleteTextures", delete as *const (), &DELETE)];
        for (name, detour, original) in all {
            if !unsafe { hook::import(hook::GAME, name, detour, original) } {
                warning!("texturas en vivo: el juego no llama a {}", name.to_string_lossy());
            }
        }
    }

    /// Vuelve a pintar las que hayan cambiado, en todos sus niveles de detalle: si
    /// no, de lejos se vería la de antes. Con las imágenes en la unidad 0.
    pub fn repaint() {
        for slot in &SLOTS {
            let name = slot.name.load(Ordering::Acquire);
            if name == 0 || !slot.dirty.load(Ordering::Acquire) {
                continue;
            }
            let Some(mut image) = slot.image.lock().unwrap_or_else(|e| e.into_inner()).clone() else { continue };
            slot.dirty.store(false, Ordering::Release);
            unsafe {
                glBindTexture(TEXTURE_2D, name);
                for level in 0..slot.levels.load(Ordering::Acquire) as i32 {
                    glTexSubImage2D(TEXTURE_2D, level, 0, 0, image.w as i32, image.h as i32, RGBA, UNSIGNED_BYTE, image.px.as_ptr().cast());
                    image = image.half();
                }
                let wrong = glGetError();
                if wrong != NONE {
                    static ONCE: std::sync::Once = std::sync::Once::new();
                    ONCE.call_once(|| warning!("texturas en vivo: OpenGL no deja repintar ({wrong:#x})"));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_textures_are_known_by_their_size() {
        sized(|| 9, 0, 1, 64, 64);
        assert!(SLOTS.iter().all(|s| s.name.load(Ordering::Relaxed) == 0));
        // La mira, subida nivel a nivel.
        for (level, size) in [(0, 67), (1, 33), (2, 16)] {
            sized(|| 7, level, 1, size, size);
        }
        let slot = &SLOTS[Live::Crosshair as usize];
        assert_eq!((slot.name.load(Ordering::Relaxed), slot.levels.load(Ordering::Relaxed)), (7, 3));
        assert!(!crosshair_seen() && waiting());
        used(8);
        assert!(!crosshair_seen());
        used(7);
        assert!(crosshair_seen());
        // Un brillo, con todos sus niveles de una vez.
        sized(|| 12, 0, 8, 139, 139);
        assert_eq!(SLOTS[Live::GlintItem as usize].levels.load(Ordering::Relaxed), 8);
        gone(&[7, 12]);
        assert!(!waiting());
    }
}
