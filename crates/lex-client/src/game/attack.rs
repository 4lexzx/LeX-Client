//! Cada ataque tuyo, en el momento en que el juego lo hace.
//!
//! Saber si un golpe ha hecho daño tarda lo que tarde el servidor en responder, y si
//! el rival aún no podía recibir otro no responde nada. Los clientes de Java lo
//! enseñan al atacar; aquí también, y en el punto exacto en que le das.

use crate::hook::{Original, inline};
use crate::{info, warning};

/// El modo de juego de quien ataca, a quién, si suena y dónde le da.
type Attack = unsafe extern "system" fn(usize, usize, usize, *const [f32; 3]) -> usize;
/// En el modo de juego, de quién es.
const OWNER: usize = 8;

static REAL: Original = Original::new();

unsafe extern "system" fn attack(mode: usize, target: usize, sound: usize, at: *const [f32; 3]) -> usize {
    unsafe {
        if crate::active() {
            crate::log::guard("ataque", || {
                let (by, at) = (*((mode + OWNER) as *const usize), at.as_ref().copied());
                super::world::with(|w| w.attacked(crate::now(), by, target, at));
            });
        }
        REAL.get::<Attack>()(mode, target, sound, at)
    }
}

pub fn install(base: usize, at: u32) {
    match unsafe { inline::install((base + at as usize) as *const u8, attack as *const (), &REAL) } {
        Ok(()) => info!("golpes al instante: listos"),
        Err(e) => warning!("golpes al instante: {e:?}"),
    }
}
