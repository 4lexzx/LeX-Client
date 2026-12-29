//! Los efectos de poción que llevas y lo que les queda.
//!
//! Salen de lo que el juego guarda de tu jugador ([`super::parts`]): si algo no
//! cuadra, no se enseñan.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use lex_ui::hud::Effect;

use super::memory::{read, read_into};
use super::parts::{Kind, Who};
use crate::info;

static EFFECTS: Kind = Kind::new("MobEffectsComponent", 24);

/// Lo que ocupa cada efecto. Van en una lista, cada uno en el sitio de su número.
const ONE: usize = 0xA8;
const MOST: usize = 128;
/// Pasos del juego en un segundo.
const TICKS: f32 = 20.0;

static NOW: Mutex<Vec<Effect>> = Mutex::new(Vec::new());
static LAST: AtomicU32 = AtomicU32::new(0);
static SAID: AtomicBool = AtomicBool::new(false);

pub fn now() -> Vec<Effect> {
    NOW.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Los que hay puestos: número, nivel y segundos.
fn look(kind: &Kind, actor: usize) -> Option<Vec<(u8, u8, Option<f32>)>> {
    let [first, end] = read::<[usize; 2]>(kind.of(Who::of(actor)?)?)?;
    let bytes = end.checked_sub(first)?;
    if bytes == 0 {
        return Some(Vec::new());
    }
    (bytes % ONE == 0 && bytes / ONE <= MOST).then_some(())?;
    let mut raw = vec![0u8; bytes];
    read_into(first, &mut raw).then_some(())?;
    let word = |one: &[u8], at: usize| i32::from_le_bytes(one[at..at + 4].try_into().unwrap());
    // El sitio de uno que no está lleva un 0 en lugar de su número.
    let on = raw.chunks_exact(ONE).enumerate().skip(1).filter(|(i, one)| word(one, 0) == *i as i32 && word(one, 4) != 0);
    Some(on.map(|(i, one)| (i as u8, word(one, 0x20).clamp(0, 255) as u8, Some(word(one, 4)).filter(|t| *t > 0).map(|t| t as f32 / TICKS))).collect())
}

/// Lo que se enseña: primero lo que antes se acaba y, al final, lo que no se
/// acaba. Para saber cuánto duraba cada uno, se recuerda lo más que ha tenido.
fn ordered(found: Vec<(u8, u8, Option<f32>)>, before: &[Effect]) -> Vec<Effect> {
    let mut all: Vec<Effect> = found
        .into_iter()
        .map(|(kind, level, left)| {
            let old = before.iter().find(|e| e.kind == kind && e.level == level && e.left.zip(left).is_some_and(|(was, now)| now <= was + 0.3));
            Effect { kind, level, left, whole: old.map_or(left.unwrap_or(0.0), |e| e.whole) }
        })
        .collect();
    all.sort_by(|a, b| a.left.unwrap_or(f32::INFINITY).total_cmp(&b.left.unwrap_or(f32::INFINITY)));
    all
}

/// Mira los de tu jugador, diez veces por segundo. Con `actor` = tu jugador, y
/// desde el hilo del juego que lo prepara.
pub fn see(actor: usize) {
    let now = (crate::now() * 1000.0) as u32;
    if now.wrapping_sub(LAST.load(Ordering::Relaxed)) < 100 {
        return;
    }
    LAST.store(now, Ordering::Relaxed);
    let found = look(&EFFECTS, actor);
    if found.is_some() && !SAID.swap(true, Ordering::Relaxed) {
        info!("efectos de poción: listos");
    }
    if let Ok(mut held) = NOW.try_lock() {
        *held = ordered(found.unwrap_or_default(), &held);
    }
}

#[cfg(test)]
mod tests {
    use super::super::parts::tests::Fake;
    use super::*;

    #[test]
    fn it_reads_the_effects_of_a_creature() {
        let mut list = vec![0u8; ONE * 39];
        let mut put = |kind: usize, ticks: i32, level: i32| {
            for (at, v) in [(0, kind as i32), (4, ticks), (0x20, level)] {
                list[kind * ONE + at..][..4].copy_from_slice(&v.to_le_bytes());
            }
        };
        put(1, 1840, 1);
        put(16, -1, 0);
        put(5, 160, 0);
        let kind = Kind::new("MobEffectsComponent", 24);
        let first = list.as_ptr() as usize;
        let game = Fake::new(&kind, &[first, first + list.len(), 0]);
        assert_eq!(look(&kind, game.actor()), Some(vec![(1, 1, Some(92.0)), (5, 0, Some(8.0)), (16, 0, None)]));
        // Sin ninguno, y sin nada que mirar.
        let none = Kind::new("MobEffectsComponent", 24);
        assert_eq!(look(&none, Fake::new(&none, &[first, first, 0]).actor()), Some(vec![]));
        assert_eq!(look(&none, 0), None);
        drop(list);
    }

    #[test]
    fn the_first_to_end_goes_first() {
        let kinds = |all: &[Effect]| all.iter().map(|e| e.kind).collect::<Vec<_>>();
        let first = ordered(vec![(1, 1, Some(92.0)), (5, 0, Some(8.0)), (16, 0, None)], &[]);
        assert_eq!(kinds(&first), [5, 1, 16]);
        // Con el tiempo no se olvida cuánto duraba.
        let later = ordered(vec![(1, 1, Some(40.0)), (5, 0, Some(3.0))], &first);
        assert_eq!((later[0].whole, later[1].whole), (8.0, 92.0));
        // Beber otra lo pone a cero otra vez, y otro nivel es otra cosa.
        let again = ordered(vec![(1, 1, Some(180.0)), (5, 1, Some(2.0))], &later);
        assert_eq!((again[0].whole, again[1].whole), (2.0, 180.0));
    }
}
