//! Lo que llevas en las manos y lo gastado que está.
//!
//! Se lee con las mismas funciones que usa el juego para sus animaciones, y solo
//! desde su mismo hilo, mientras prepara a tu jugador.

use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

use super::memory::{read, text};
use super::offsets::Hands;
use crate::info;

/// Un objeto en la mano.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Held {
    /// Nombre sin el «minecraft:» delante.
    pub name: String,
    pub damage: u16,
    pub count: u8,
    /// Es un bloque de los que se ponen.
    pub block: bool,
}

static WHERE: Mutex<Option<(std::ops::Range<usize>, Hands)>> = Mutex::new(None);
/// Desfase del nombre completo dentro de la ficha de un objeto.
static NAME: AtomicUsize = AtomicUsize::new(0);
static HELD: Mutex<[Option<Held>; 2]> = Mutex::new([None, None]);
static LAST: AtomicU32 = AtomicU32::new(0);

type Get = unsafe extern "C" fn(*mut c_void) -> *const u8;
type Slot = unsafe extern "C" fn(*mut c_void, i32) -> *const u8;
type Damage = unsafe extern "C" fn(*const u8) -> i16;

pub fn install(module: std::ops::Range<usize>, hands: &Hands) {
    *WHERE.lock().unwrap_or_else(|e| e.into_inner()) = Some((module, hands.clone()));
}

/// La función que hay en un sitio de la tabla de un objeto, si de verdad es del
/// juego: si algo no cuadra, no se llama a nada.
fn method(object: usize, at: u32, module: &std::ops::Range<usize>) -> Option<usize> {
    let table = read::<usize>(object).filter(|t| module.contains(t))?;
    read::<usize>(table + at as usize).filter(|f| module.contains(f))
}

pub fn held() -> [Option<Held>; 2] {
    HELD.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// El nombre está en la ficha como «minecraft:diamond_sword»; dónde, se aprende
/// una vez.
fn name_of(item: usize) -> Option<String> {
    let known = NAME.load(Ordering::Relaxed);
    let full = |at: usize| text(item + at, 80).filter(|t| t.split_once(':').is_some_and(|(space, name)| !space.is_empty() && !name.is_empty() && t.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b':' | b'.' | b'-'))));
    let found = if known != 0 { full(known) } else { None };
    let found = found.or_else(|| {
        let at = (0x10..0x400).step_by(8).find(|at| full(*at).is_some())?;
        NAME.store(at, Ordering::Relaxed);
        info!("nombres de objetos en {at:#x}");
        full(at)
    })?;
    Some(found.split_once(':').map_or(found.clone(), |(space, name)| if space == "minecraft" { name.into() } else { found.clone() }))
}

/// Se lee con cuidado: si el juego cambia la forma, no se enseña y ya está.
unsafe fn look(stack: *const u8, damage: Damage) -> Option<Held> {
    let [_, item, _, block, info] = read::<[usize; 5]>(stack as usize)?;
    let count = (info >> 16) as u8;
    let item = read::<usize>(item).filter(|i| *i != 0 && count > 0)?;
    let name = name_of(item).filter(|n| n != "air")?;
    let damage = unsafe { damage(stack) }.max(0) as u16;
    Some(Held { name, damage, count, block: block != 0 })
}

/// Mira las dos manos de tu jugador, como mucho veinte veces por segundo.
///
/// # Safety
/// Solo desde el hilo del juego y con `actor` = tu jugador en ese momento.
pub unsafe fn see(actor: usize) {
    let now = (crate::now() * 1000.0) as u32;
    if now.wrapping_sub(LAST.load(Ordering::Relaxed)) < 50 {
        return;
    }
    LAST.store(now, Ordering::Relaxed);
    let Ok(place) = WHERE.try_lock() else { return };
    let Some((module, h)) = place.as_ref() else { return };
    unsafe {
        let Some(carried) = method(actor, h.carried, module) else { return };
        let main = std::mem::transmute::<usize, Get>(carried)(actor as *mut c_void);
        let both = std::mem::transmute::<usize, unsafe extern "C" fn(usize) -> usize>(module.start + h.both as usize)(actor + 8);
        let other = method(both, h.slot, module).map_or(std::ptr::null(), |f| std::mem::transmute::<usize, Slot>(f)(both as *mut c_void, 1));
        let damage = std::mem::transmute::<usize, Damage>(module.start + h.damage as usize);
        let fresh = [main, other].map(|s| if s.is_null() { None } else { look(s, damage) });
        if let Ok(mut held) = HELD.try_lock() {
            *held = fresh;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_item_is_read_like_android_keeps_it() {
        unsafe extern "C" fn worn(_: *const u8) -> i16 {
            12
        }
        let name = b"minecraft:iron_sword";
        let mut card = [0u8; 0x120];
        card[0x100] = (name.len() as u8) << 1;
        card[0x101..=0x100 + name.len()].copy_from_slice(name);
        // Alineada a ocho, como lo que pide el juego.
        let card: [u64; 0x120 / 8] = std::array::from_fn(|i| u64::from_le_bytes(card[i * 8..][..8].try_into().unwrap()));
        let weak = [card.as_ptr() as usize, 0];
        let stack = |count: usize, block: usize| [0usize, weak.as_ptr() as usize, 0, block, 7 | count << 16];
        let see = |s: [usize; 5]| unsafe { look(s.as_ptr().cast(), worn) };
        assert_eq!(see(stack(3, 0)), Some(Held { name: "iron_sword".into(), damage: 12, count: 3, block: false }));
        assert!(see(stack(64, 0x10)).is_some_and(|h| h.block && h.count == 64));
        assert_eq!((see(stack(0, 0)), see([0; 5])), (None, None));
    }
}
