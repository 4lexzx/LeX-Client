//! Cada ataque tuyo, en el momento en que el juego lo hace.
//!
//! Saber si un golpe ha hecho daño tarda lo que tarde el servidor en responder, y si
//! el rival aún no podía recibir otro no responde nada. Los clientes de Java lo
//! enseñan al atacar; aquí también, y en el punto exacto en que le das.
//!
//! Se cambia la entrada en las tablas de los modos de juego: el código no se toca.

use crate::hook::{Original, vtable};
use crate::{info, warning};

/// El modo de juego de quien ataca, a quién y dónde le da.
type Attack = unsafe extern "C" fn(usize, usize, *const [f32; 3]) -> usize;
/// En el modo de juego, de quién es.
const OWNER: usize = 8;

/// Una por tabla: la de cualquier modo de juego y la de supervivencia.
static REAL: [Original; 4] = [const { Original::new() }; 4];
const OURS: [Attack; REAL.len()] = [attack::<0>, attack::<1>, attack::<2>, attack::<3>];

unsafe extern "C" fn attack<const TABLE: usize>(mode: usize, target: usize, at: *const [f32; 3]) -> usize {
    unsafe {
        if crate::active() {
            crate::log::guard("ataque", || {
                let (by, at) = (*((mode + OWNER) as *const usize), at.as_ref().copied());
                super::world::with(|w| w.attacked(crate::now(), by, target, at));
            });
        }
        REAL[TABLE].get::<Attack>()(mode, target, at)
    }
}

pub fn install(base: usize, slots: &[u32]) {
    let done = slots.iter().zip(OURS).zip(&REAL).filter(|((slot, ours), real)| unsafe { vtable::replace((base + **slot as usize) as *mut *const (), 0, *ours as *const (), real) }).count();
    if done == slots.len() {
        info!("golpes al instante: listos");
    } else {
        warning!("golpes al instante: {done} de {} tablas", slots.len());
    }
}
