//! Lo que llevas en las manos y lo gastado que está.
//!
//! Se lee con las mismas funciones que usa el juego para sus animaciones, y solo
//! desde su mismo hilo, mientras prepara a tu jugador.

use std::cell::RefCell;
use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

use lex_cosmetics::arms::Tool;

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
type Tag = unsafe extern "C" fn(*const c_void, *const Word) -> *const u8;

/// Un texto como lo pide el juego: dónde y cuánto.
#[repr(C)]
struct Word {
    at: *const u8,
    len: usize,
}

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

/// La herramienta que llevas en la mano, si es de las que pueden cambiar de aspecto.
pub fn tool() -> Option<Tool> {
    HELD.lock().unwrap_or_else(|e| e.into_inner())[0].as_ref().and_then(|h| tool_of(&h.name))
}
fn tool_of(name: &str) -> Option<Tool> {
    // Las de un complemento llevan delante de quién son: esas se quedan como están.
    let kind = name.rsplit('_').next().filter(|_| !name.contains(':'))?;
    Tool::ALL.into_iter().find(|t| t.key() == kind)
}

thread_local! {
    /// Los últimos objetos por los que se ha preguntado: su ficha, la huella de su nombre y
    /// qué son.
    static KNOWN: RefCell<Vec<(usize, u64, Option<Tool>)>> = const { RefCell::new(Vec::new()) };
}

/// Qué herramienta es un objeto del juego, por su ficha. Se pregunta con cada mano que se
/// dibuja: el nombre se lee una vez.
pub fn tool_at(item: usize) -> Option<Tool> {
    // Delante del nombre va su huella: si en ese sitio hay ahora otro objeto, no coincide.
    let print = NAME.load(Ordering::Relaxed).checked_sub(8).and_then(|at| read::<u64>(item + at)).unwrap_or(0);
    let known = |all: &RefCell<Vec<(usize, u64, Option<Tool>)>>| all.borrow().iter().find(|k| (k.0, k.1) == (item, print)).map(|k| k.2);
    if print != 0 && let Some(tool) = KNOWN.with(known) {
        return tool;
    }
    let tool = name_of(item).and_then(|n| tool_of(&n));
    if print != 0 {
        KNOWN.with_borrow_mut(|all| {
            if all.len() >= 32 {
                all.clear();
            }
            all.push((item, print, tool));
        });
    }
    tool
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

unsafe fn look(stack: *const u8, base: usize, h: &Hands) -> Option<Held> {
    unsafe {
        // Se lee con cuidado: si el juego cambia la forma, no se enseña y ya está.
        let [_, item, tags, block, info] = read::<[usize; 5]>(stack as usize)?;
        let count = (info >> 16) as u8;
        let item = read::<usize>(item).filter(|i| *i != 0 && count > 0)?;
        let name = name_of(item).filter(|n| n != "air")?;
        let tags = tags as *const c_void;
        // La primera palabra de una etiqueta es su tabla.
        let tags = if read::<usize>(tags as usize).is_some() { tags } else { std::ptr::null() };
        let mut damage = 0;
        if !tags.is_null() {
            const DAMAGE: &[u8] = b"Damage";
            let word = Word { at: DAMAGE.as_ptr(), len: DAMAGE.len() };
            let call = |at: u32| std::mem::transmute::<usize, Tag>(base + at as usize)(tags, &word);
            if !call(h.has).is_null() {
                let n = call(h.number);
                if !n.is_null() {
                    damage = n.add(8).cast::<i16>().read_unaligned().max(0) as u16;
                }
            }
        }
        Some(Held { name, damage, count, block: block != 0 })
    }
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
        let fresh = [main, other].map(|s| if s.is_null() { None } else { look(s, module.start, h) });
        if let Ok(mut held) = HELD.try_lock() {
            *held = fresh;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_knows_a_tool_by_its_name() {
        for (name, tool) in [("diamond_sword", Tool::Sword), ("wooden_pickaxe", Tool::Pickaxe), ("netherite_axe", Tool::Axe), ("stone_shovel", Tool::Shovel), ("golden_hoe", Tool::Hoe), ("bow", Tool::Bow)] {
            assert_eq!(tool_of(name), Some(tool), "{name}");
        }
        for name in ["crossbow", "stick", "swordfish", "wool", "otro:iron_sword", ""] {
            assert_eq!(tool_of(name), None, "{name}");
        }
    }
}
