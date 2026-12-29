//! Los efectos de poción que llevas y lo que les queda.
//!
//! El juego guarda lo de cada criatura en tablas, una por clase de dato, y llega
//! a cada una por la huella del nombre de esa clase, que es la misma en todas las
//! versiones. Aquí solo se lee, y con cuidado: si algo no cuadra, no se enseña.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use lex_ui::hud::Effect;

use super::memory::{read, read_into};
use crate::info;

/// FNV-1a, que es la que usa el juego.
const fn print_of(name: &str) -> u32 {
    let (bytes, mut hash, mut i) = (name.as_bytes(), 0x811C_9DC5u32, 0);
    while i < bytes.len() {
        hash = (hash ^ bytes[i] as u32).wrapping_mul(0x0100_0193);
        i += 1;
    }
    hash
}
const EFFECTS: u32 = print_of("MobEffectsComponent");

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

/// Dónde está el dato de esa clase que tiene una criatura, si lo tiene.
/// `owner`: la tabla de tablas y el número con el que está apuntada en ellas.
fn part_of([owner, who]: [usize; 2], kind: u32, size: usize) -> Option<usize> {
    let who = who as u32;
    // La tabla de tablas: por la huella se llega a un hueco y, de ahí, de una en
    // otra hasta dar con ella.
    let [first, end] = read::<[usize; 2]>(owner + 0x48)?;
    let holes = end.checked_sub(first)? / 8;
    let [nodes, end] = read::<[usize; 2]>(owner + 0x68)?;
    let all = end.checked_sub(nodes)? / 32;
    (holes.is_power_of_two() && holes <= 1 << 20 && all <= 1 << 20).then_some(())?;
    let mut next = read::<usize>(first + (kind as usize & (holes - 1)) * 8)?;
    let table = (0..256).find_map(|_| {
        let [after, key, table, _] = read::<[usize; 4]>(nodes + (next < all).then_some(next)? * 32)?;
        next = after;
        (key as u32 == kind).then_some(table)
    })?;
    // En la suya, qué puesto le toca a esta criatura. Los números se reparten otra
    // vez cuando una desaparece: la parte de arriba dice si es la misma.
    let (place, turn) = (who & 0x3_FFFF, who & !0x3_FFFF);
    let [pages, end] = read::<[usize; 2]>(table + 8)?;
    let page = (place >> 11) as usize;
    (page < end.checked_sub(pages)? / 8).then_some(())?;
    let found = read::<u32>(read::<usize>(pages + page * 8)? + (place & 0x7FF) as usize * 4)?;
    let at = (found ^ turn) as usize;
    (at < 0x3_FFFF).then_some(())?;
    let page = read::<usize>(read::<usize>(table + 0x50)? + (at >> 7) * 8)?;
    Some(page + (at & 0x7F) * size)
}

/// Los que hay puestos: número, nivel y segundos.
fn look(actor: usize) -> Option<Vec<(u8, u8, Option<f32>)>> {
    let owner = read::<[usize; 2]>(actor + 0x10)?;
    let [first, end] = read::<[usize; 2]>(part_of(owner, EFFECTS, 24)?)?;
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
    let found = look(actor);
    if found.is_some() && !SAID.swap(true, Ordering::Relaxed) {
        info!("efectos de poción: listos");
    }
    if let Ok(mut held) = NOW.try_lock() {
        *held = ordered(found.unwrap_or_default(), &held);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un juego de mentira, con las tablas como las tiene el de verdad.
    #[test]
    fn it_reads_the_effects_of_a_creature() {
        assert_eq!(EFFECTS, 0xE6A1_B550);
        let mut list = vec![0u8; ONE * 39];
        let mut put = |kind: usize, ticks: i32, level: i32| {
            for (at, v) in [(0, kind as i32), (4, ticks), (0x20, level)] {
                list[kind * ONE + at..][..4].copy_from_slice(&v.to_le_bytes());
            }
        };
        put(1, 1840, 1);
        put(16, -1, 0);
        put(5, 160, 0);
        let held = [list.as_ptr() as usize, list.as_ptr() as usize + list.len(), 0];
        // Está en la segunda página, en el puesto 130: 1 · 128 + 2.
        let mut data = vec![0usize; 128 * 3];
        data[2 * 3..][..3].copy_from_slice(&held);
        let data = [0usize, data.as_ptr() as usize];
        // Su número: el 2053, y es la tercera que lo usa.
        let who = 3u32 << 18 | 2053;
        let mut sparse = vec![u32::MAX; 2048];
        sparse[5] = 3 << 18 | 130;
        let sparse = [0usize, sparse.as_ptr() as usize];
        let mut table = [0usize; 12];
        (table[1], table[2], table[10]) = (sparse.as_ptr() as usize, sparse.as_ptr() as usize + 16, data.as_ptr() as usize);
        // En el mismo hueco hay otra clase delante.
        let hole = EFFECTS as usize & 3;
        let mut holes = [usize::MAX; 4];
        holes[hole] = 0;
        let nodes = [[1usize, 77, 0, 0], [usize::MAX, 0xFFFF_0000_0000_0000 | EFFECTS as usize, table.as_ptr() as usize, 0]];
        let mut owner = [0usize; 15];
        (owner[9], owner[10]) = (holes.as_ptr() as usize, holes.as_ptr() as usize + 32);
        (owner[13], owner[14]) = (nodes.as_ptr() as usize, nodes.as_ptr() as usize + 64);
        let actor = |who: u32| [0usize, 0, owner.as_ptr() as usize, who as usize];
        let me = actor(who);
        assert_eq!(look(me.as_ptr() as usize), Some(vec![(1, 1, Some(92.0)), (5, 0, Some(8.0)), (16, 0, None)]));
        // Otra que no tiene, o que ya no es la misma.
        assert_eq!(look(actor(3 << 18 | 7).as_ptr() as usize), None);
        assert_eq!(look(actor(4 << 18 | 2053).as_ptr() as usize), None);
        assert_eq!(look([0usize; 4].as_ptr() as usize), None);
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
