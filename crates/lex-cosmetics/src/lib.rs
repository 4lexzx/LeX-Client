//! Los cosméticos de LeX: qué hay, cómo son, cómo se mueven y cómo se ven.

pub mod auras;
pub mod body;
pub mod capes;
pub mod catalog;
pub mod craft;
pub mod dance;
pub mod draw;
pub mod forge;
pub mod formula;
pub mod gear;
pub mod heads;
pub mod model;
pub mod molang;
pub mod motion;
pub mod paint;
pub mod pets;
pub mod rite;
pub mod sparks;
pub mod stage;
pub mod wings;

/// Reparte un trabajo entre varios hilos y lo devuelve en orden. Si ya se está
/// dentro de otro reparto, se hace seguido: no se llena el ordenador de hilos.
pub fn spread<T: Send>(n: usize, work: impl Fn(usize) -> T + Sync) -> Vec<T> {
    use std::cell::Cell;
    use std::sync::atomic::{AtomicUsize, Ordering};
    thread_local!(static INSIDE: Cell<bool> = const { Cell::new(false) });

    let lanes = std::thread::available_parallelism().map_or(4, |n| (n.get() / 2).clamp(1, 6)).min(n);
    if lanes < 2 || INSIDE.get() {
        return (0..n).map(work).collect();
    }
    let next = AtomicUsize::new(0);
    let lane = || {
        INSIDE.set(true);
        let mut out = Vec::new();
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            if i >= n {
                return out;
            }
            out.push((i, work(i)));
        }
    };
    let mut all: Vec<(usize, T)> = std::thread::scope(|s| {
        let hands: Vec<_> = (0..lanes).map(|_| s.spawn(lane)).collect();
        hands.into_iter().flat_map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    });
    all.sort_by_key(|a| a.0);
    all.into_iter().map(|a| a.1).collect()
}
