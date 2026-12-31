//! Lo que llevas en la mano y el juego coloca por su cuenta: espadas, bloques,
//! comida…, vistos con tus ojos.
//!
//! El arco, el escudo o el tridente siguen los huesos del jugador, y a esos los cambia
//! el pack. A los demás les da el sitio el propio juego, con los mismos números que
//! Java: justo antes de dibujarlos se cambian aquí su tamaño y su sitio.
//!
//! Y si es un arma con diseño, no se dibujan: ya está el modelo en su sitio, y el juego
//! pondría los dos.

use std::sync::atomic::{AtomicU32, Ordering};

use super::offsets::Held;
use super::{hands, memory, weapons};
use crate::hook::{Original, inline};
use crate::{info, warning};

type Matrix = [f32; 16];
/// Quien dibuja, con qué, y lo demás tal como venga: en todas las versiones sobran
/// los últimos, y se pasan sin mirarlos.
type Draw = unsafe extern "system" fn(usize, usize, usize, usize, usize, usize, usize, usize) -> usize;

/// Dónde descansa la mano derecha, en bloques desde tus ojos. La izquierda, igual al
/// otro lado.
const REST: [f32; 3] = [0.56, -0.52, -0.72];

static REAL: [Original; 2] = [const { Original::new() }; 2];
static FLAT: Original = Original::new();
/// De cada mano: tamaño (cero, como venga), a la derecha, arriba y adelante.
static HOW: [[AtomicU32; 4]; 2] = [const { [const { AtomicU32::new(0) }; 4] }; 2];

/// El sitio nuevo de lo que hay en una mano. `eyes`: desde dónde se mira.
fn placed(eyes: &Matrix, from: &Matrix, side: f32, [size, right, up, ahead]: [f32; 4]) -> Matrix {
    let mut m = *from;
    let at = |i: usize, [x, y, z]: [f32; 3]| eyes[i] * x + eyes[4 + i] * y + eyes[8 + i] * z;
    for i in 0..3 {
        // Encoge hacia donde está la mano, no hacia el centro de la pantalla.
        let hand = eyes[12 + i] + at(i, [REST[0] * side, REST[1], REST[2]]);
        m[12 + i] = hand + (m[12 + i] - hand) * size + at(i, [right, up, -ahead]);
        for axis in 0..3 {
            m[axis * 4 + i] *= size;
        }
    }
    m
}

/// Las dos últimas posturas apuntadas por el juego: la de tus ojos y la del objeto.
fn stack(context: usize) -> Option<[usize; 2]> {
    let screen = memory::read::<usize>(context + 0x28)?;
    let poses = memory::read::<usize>(screen + 0x18)?;
    // Una lista que da la vuelta: la tabla, cuántos caben, dónde empieza y cuántos hay.
    let [table, room, first, len] = memory::read::<[u64; 4]>(poses + 0x48)?.map(|v| v as usize);
    if !room.is_power_of_two() || room > 0x1000 || !(2..=room).contains(&len) {
        return None;
    }
    let at = |i: usize| memory::read::<usize>(table + (first.wrapping_add(i) & (room - 1)) * 8);
    Some([at(len - 2)?, at(len - 1)?])
}

fn change(hand: usize, context: usize) -> Option<()> {
    let how: [f32; 4] = std::array::from_fn(|i| f32::from_bits(HOW[hand][i].load(Ordering::Relaxed)));
    if how[0] <= 0.0 || !crate::active() {
        return None;
    }
    let [eyes, item] = stack(context)?;
    let (from, now) = (memory::read::<Matrix>(eyes)?, memory::read::<Matrix>(item)?);
    let new = placed(&from, &now, if hand == 0 { 1.0 } else { -1.0 }, how);
    new.iter().all(|v| v.is_finite()).then(|| memory::write(item, new)).map(|_| ())
}

unsafe extern "system" fn draw<const HAND: usize>(this: usize, context: usize, c: usize, d: usize, e: usize, f: usize, g: usize, h: usize) -> usize {
    crate::log::guard("objeto en la mano", || change(HAND, context));
    unsafe { REAL[HAND].get::<Draw>()(this, context, c, d, e, f, g, h) }
}

/// Lo que hay en esa mano ya se ve con uno de nuestros modelos. `stack`: el objeto con lo que
/// lleva encima; su ficha está un salto más allá.
fn replaced(actor: usize, stack: usize) -> bool {
    let item = || memory::read::<usize>(memory::read::<usize>(stack + 8)?).filter(|i| *i != 0);
    crate::active() && item().and_then(hands::tool_at).is_some_and(|t| weapons::designed(actor, t))
}

/// Todo lo plano que alguien lleva en la mano pasa por aquí, con tus ojos o desde fuera.
unsafe extern "system" fn flat(this: usize, context: usize, actor: usize, stack: usize, e: usize, f: usize, g: usize, h: usize) -> usize {
    if crate::log::guard("arma del juego", || replaced(actor, stack)).unwrap_or(false) {
        return 0;
    }
    unsafe { FLAT.get::<Draw>()(this, context, actor, stack, e, f, g, h) }
}

/// Lo que se elige en el módulo, en bloques, para la derecha y la izquierda.
pub fn configure(hands: [Option<[f32; 4]>; 2]) {
    for (to, how) in HOW.iter().zip(hands) {
        for (to, v) in to.iter().zip(how.unwrap_or_default()) {
            to.store(v.to_bits(), Ordering::Relaxed);
        }
    }
}

pub fn install(base: usize, held: &Held) {
    let ours = [draw::<0> as *const () as usize, draw::<1> as *const () as usize];
    let done = held.calls.iter().zip(ours).zip(&REAL).all(|((call, ours), real)| unsafe { inline::divert(base + *call as usize, ours, real) }.is_some());
    match done {
        true => info!("objeto en la mano: listo"),
        false => warning!("objeto en la mano: no se pudo poner"),
    }
    if let Err(e) = unsafe { inline::install((base + held.flat as usize) as *const u8, flat as *const (), &FLAT) } {
        warning!("el arma del juego se verá detrás de la tuya: {e:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mirando de lado y desde otro sitio, para que no salga bien por casualidad.
    const EYES: Matrix = [0.0, 0.0, -1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 5.0, 6.0, 7.0, 1.0];

    fn at(m: &Matrix, [x, y, z]: [f32; 3]) -> [f32; 3] {
        std::array::from_fn(|i| m[i] * x + m[4 + i] * y + m[8 + i] * z + m[12 + i])
    }

    fn close(a: [f32; 3], b: [f32; 3]) -> bool {
        a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-5)
    }

    #[test]
    fn it_shrinks_into_the_hand_and_moves_with_your_eyes() {
        let hand = at(&EYES, REST);
        let mut item = EYES;
        item[12..15].copy_from_slice(&hand);
        // Como venga, no cambia nada.
        assert_eq!(placed(&EYES, &item, 1.0, [1.0, 0.0, 0.0, 0.0]), item);
        // A la mitad: el mango no se mueve y la punta queda a medio camino.
        let half = placed(&EYES, &item, 1.0, [0.5, 0.0, 0.0, 0.0]);
        assert!(close(at(&half, [0.0; 3]), hand));
        assert!(close(at(&half, [0.0, 1.0, 0.0]), [hand[0], hand[1] + 0.5, hand[2]]));
        // A la derecha, arriba y adelante de quien mira.
        let far = placed(&EYES, &item, 1.0, [1.0, 0.25, 0.5, 2.0]);
        assert!(close(at(&far, [0.0; 3]), at(&EYES, [REST[0] + 0.25, REST[1] + 0.5, REST[2] - 2.0])));
        // La izquierda encoge hacia su lado.
        let left = at(&EYES, [-REST[0], REST[1], REST[2]]);
        let mut item = EYES;
        item[12..15].copy_from_slice(&left);
        assert!(close(at(&placed(&EYES, &item, -1.0, [0.3, 0.0, 0.0, 0.0]), [0.0; 3]), left));
    }

    #[test]
    fn nothing_changes_until_it_is_asked() {
        configure([Some([0.5, 0.1, 0.2, 0.3]), None]);
        assert_eq!(HOW[0].each_ref().map(|v| f32::from_bits(v.load(Ordering::Relaxed))), [0.5, 0.1, 0.2, 0.3]);
        assert_eq!(HOW[1].each_ref().map(|v| f32::from_bits(v.load(Ordering::Relaxed))), [0.0; 4]);
        configure([None, None]);
        assert!(change(0, 0).is_none() && stack(0).is_none());
        assert!(!replaced(0, 0));
    }
}
