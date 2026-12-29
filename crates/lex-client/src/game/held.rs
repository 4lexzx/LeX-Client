//! Lo que llevas en la mano y el juego coloca por su cuenta: espadas, bloques,
//! comida…, vistos con tus ojos.
//!
//! El arco, el escudo o el tridente siguen los huesos del jugador, y a esos los cambia
//! el pack. A los demás les da el sitio el propio juego, con los mismos números que
//! Java: justo antes de dibujarlos se cambian aquí su tamaño y su sitio.

use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

use super::memory;
use super::offsets::Held;
use crate::hook::inline;
use crate::{info, warning};

type Matrix = [f32; 16];
/// Quien dibuja, con qué, y lo demás tal como venga: en todas las versiones sobran
/// los últimos, y se pasan sin mirarlos.
type Draw = unsafe extern "system" fn(usize, usize, usize, usize, usize, usize, usize, usize) -> usize;

/// Dónde descansa la mano derecha, en bloques desde tus ojos. La izquierda, igual al
/// otro lado.
const REST: [f32; 3] = [0.56, -0.52, -0.72];

static REAL: [AtomicUsize; 2] = [const { AtomicUsize::new(0) }; 2];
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
    unsafe {
        let real: Draw = std::mem::transmute(REAL[HAND].load(Ordering::Relaxed));
        real(this, context, c, d, e, f, g, h)
    }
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
    let done = held.calls.iter().zip(ours).enumerate().all(|(hand, (call, ours))| {
        let call = base + *call as usize;
        (|| {
            let old: [u8; 5] = memory::read(call)?;
            if old[0] != 0xE8 {
                return None;
            }
            let real = (call as i64 + 5 + i64::from(i32::from_le_bytes(old[1..].try_into().ok()?))) as usize;
            // Hasta lo nuestro no llega una llamada corta: pasa por un salto cercano.
            let near = inline::near_block(call)?;
            let mut code = vec![0xFF, 0x25, 0, 0, 0, 0];
            code.extend((ours as u64).to_le_bytes());
            unsafe { std::ptr::copy_nonoverlapping(code.as_ptr(), near, code.len()) };
            REAL[hand].store(real, Ordering::Release);
            let far = i32::try_from(near as i64 - (call as i64 + 5)).ok()?;
            unsafe { inline::patch((call + 1) as *mut u8, &far.to_le_bytes()).ok() }
        })()
        .is_some()
    });
    match done {
        true => info!("objeto en la mano: listo"),
        false => warning!("objeto en la mano: no se pudo poner"),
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
    }
}
