//! Tus propias partículas, que con tus ojos te tapan la vista y parecen golpes: las de
//! tu estela y las de tus pociones. Los mods de Java que las quitan las dejan en F5.
//!
//! La estela la suelta el pack de LeX, que pregunta en cada fotograma cuál llevas: con
//! tus ojos se le dice que ninguna. Las de las pociones el juego las saca de un dato que manda el servidor de cada jugador: los efectos
//! que se le ven. En primera persona el tuyo se deja vacío, y en F5 o al apagar el
//! módulo vuelve a su sitio. Solo cambia lo que dibuja tu juego: las de los demás
//! se siguen viendo, y ellos ven las tuyas.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use super::memory::{read, write};
use super::{effects, tags};

/// El número del dato, que es el del propio protocolo del juego, y su tipo.
const SEEN: usize = 131;
const LONG: u8 = 7;

static ON: AtomicBool = AtomicBool::new(false);
static TRAIL: AtomicBool = AtomicBool::new(false);
/// Cuándo se te dibujó por última vez con tus ojos, en milésimas.
static FIRST: AtomicU32 = AtomicU32::new(u32::MAX / 2);
/// Dónde está el dato y lo que decía.
static KEPT: Mutex<(usize, u64)> = Mutex::new((0, 0));

/// Qué se quita con tus ojos: tu estela y lo de tus pociones.
pub fn configure(trail: bool, potions: bool) {
    TRAIL.store(trail, Ordering::Relaxed);
    ON.store(potions, Ordering::Relaxed);
}

/// Estás viendo con tus ojos, a esta milésima.
fn inside(now: u32) -> bool {
    now.wrapping_sub(FIRST.load(Ordering::Relaxed)) < 100
}
fn moment() -> u32 {
    (crate::now() * 1000.0) as u32
}
/// Ahora mismo tu estela no se tiene que ver.
pub fn no_trail() -> bool {
    TRAIL.load(Ordering::Relaxed) && inside(moment())
}

/// Con `actor` = tu jugador, y desde el hilo del juego que lo prepara. Con tus
/// ojos a veces te dibuja también desde fuera, para tu sombra.
pub fn see(actor: usize, first: bool) {
    let now = moment();
    if first {
        FIRST.store(now, Ordering::Relaxed);
    }
    let hide = ON.load(Ordering::Relaxed) && inside(now);
    let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    if !hide && kept.1 == 0 {
        return;
    }
    if let Some(at) = tags::item(actor, SEEN, LONG) {
        turn(at, hide, &mut kept, || effects::now().iter().map(|e| e.kind).collect());
    }
}

fn turn(at: usize, hide: bool, kept: &mut (usize, u64), on: impl FnOnce() -> Vec<u8>) {
    let Some(now) = read::<u64>(at) else { return };
    if kept.0 != at {
        *kept = (at, 0);
    }
    if hide {
        // El servidor lo vuelve a mandar cada vez que cambia.
        if now != 0 && write(at, 0u64) {
            kept.1 = now;
        }
    } else if kept.1 != 0 {
        if now == 0 {
            write(at, still(kept.1, &on()));
        }
        kept.1 = 0;
    }
}

/// De los que se veían, los que aún tienes. Cada uno son siete bits: su número y,
/// en el último, si es de los que se notan menos.
fn still(seen: u64, on: &[u8]) -> u64 {
    let each = (0..9).rev().map(|i| seen >> (i * 7) & 0x7F);
    each.filter(|one| on.contains(&((one >> 1) as u8))).fold(0, |all, one| all << 7 | one)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Velocidad y absorción, como las manda el juego.
    const BOTH: u64 = (1 << 1) << 7 | 22 << 1;

    /// Con tus ojos no hay estela, tampoco en las pasadas en que el juego te dibuja desde
    /// fuera para tu sombra; en F5 vuelve enseguida.
    #[test]
    fn your_trail_is_only_seen_from_outside() {
        assert!(!no_trail());
        configure(true, false);
        see(0, true);
        see(0, false);
        assert!(no_trail());
        assert!(inside(moment()) && !inside(moment() + 120));
        configure(false, false);
        assert!(!no_trail());
    }

    #[test]
    fn they_go_and_come_back() {
        let mut data = BOTH;
        let at = &raw mut data as usize;
        let mut kept = (0, 0);
        let mut step = |hide: bool, on: &[u8]| {
            turn(at, hide, &mut kept, || on.to_vec());
            read::<u64>(at).unwrap()
        };
        assert_eq!(BOTH, 300);
        assert_eq!(step(false, &[1, 22]), BOTH);
        assert_eq!((step(true, &[1, 22]), step(true, &[1, 22])), (0, 0));
        // Al volver, las que había; si alguna se acabó mientras, esa no.
        assert_eq!((step(false, &[1, 22]), step(false, &[1, 22])), (BOTH, BOTH));
        step(true, &[1, 22]);
        assert_eq!(step(false, &[22]), 22 << 1);
        // Si no había nada, no aparece nada.
        write(at, 0u64);
        assert_eq!((step(true, &[]), step(false, &[])), (0, 0));
        // Una que llega con ellas escondidas tampoco se ve, y luego sí.
        write(at, 2u64);
        assert_eq!((step(true, &[1]), step(false, &[1])), (0, 2));
    }
}
