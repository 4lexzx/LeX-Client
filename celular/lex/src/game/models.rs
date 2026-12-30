//! Medir los modelos una sola vez.
//!
//! El juego arma los modelos de los paquetes pieza a pieza y, con cada una que añade,
//! vuelve a medir todas las anteriores. En uno con muchas piezas son segundos, y los
//! servidores traen cientos: de ahí la espera en «cargando recursos» y los tirones cuando
//! aparece alguien. Aquí se recuerda lo ya medido y solo se mide la pieza nueva. El
//! resultado es el mismo.

use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::offsets::Measure;
use crate::hook::{Original, vtable};
use crate::{info, warning};

/// De la esquina más baja a la más alta.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Bounds([f32; 6]);

/// Así empieza el juego, antes de la primera pieza.
const NOTHING: Bounds = Bounds([f32::MAX, f32::MAX, f32::MAX, f32::MIN, f32::MIN, f32::MIN]);

static ORIGINAL: Original = Original::new();
/// Quien mide una pieza, y dónde guarda un modelo la lista de las suyas.
static PIECE: AtomicUsize = AtomicUsize::new(0);
static PIECES: AtomicUsize = AtomicUsize::new(0);

/// El modelo que se está armando.
#[derive(Clone, Copy)]
struct Building {
    model: usize,
    count: usize,
    /// La última pieza: aún puede cambiar, así que no está en `done`.
    last: usize,
    /// Lo que miden todas las demás.
    done: Bounds,
}

thread_local! {
    static NOW: Cell<Building> = const { Cell::new(Building { model: 0, count: 0, last: 0, done: NOTHING }) };
}

/// Lo que mide un modelo, sabiendo lo que medía antes de su última pieza.
fn grown(before: Building, model: usize, pieces: &[usize], mut add: impl FnMut(usize, &mut Bounds)) -> (Building, Bounds) {
    let Some((last, rest)) = pieces.split_last() else { return (Building { model, count: 0, last: 0, done: NOTHING }, NOTHING) };
    let mut done = NOTHING;
    // Solo si es el mismo de antes con una pieza más. Si no, todas, como hace el juego.
    if before.model == model && before.count == rest.len() && rest.last() == Some(&before.last) {
        done = before.done;
        add(before.last, &mut done);
    } else {
        rest.iter().for_each(|p| add(*p, &mut done));
    }
    let mut all = done;
    add(*last, &mut all);
    (Building { model, count: pieces.len(), last: *last, done }, all)
}

unsafe extern "C" fn measure(model: *const u8) -> Bounds {
    let piece = PIECE.load(Ordering::Relaxed);
    let pieces = unsafe {
        let [from, to] = model.add(PIECES.load(Ordering::Relaxed)).cast::<[*const usize; 2]>().read();
        if from.is_null() { &[][..] } else { std::slice::from_raw_parts(from, to.offset_from(from).max(0) as usize) }
    };
    let add = |p: usize, b: &mut Bounds| unsafe { std::mem::transmute::<usize, unsafe extern "C" fn(usize, *mut Bounds)>(piece)(p, b) };
    #[cfg(feature = "dev")]
    watch::seen(model, pieces.len());
    let (now, all) = grown(NOW.get(), model as usize, pieces, add);
    NOW.set(now);
    all
}

pub fn install(base: usize, at: &Measure) -> bool {
    PIECE.store(base + at.piece as usize, Ordering::Relaxed);
    PIECES.store(at.pieces as usize, Ordering::Relaxed);
    let ok = unsafe { vtable::replace((base + at.slot as usize) as *mut *const (), 0, measure as *const (), &ORIGINAL) };
    if ok { info!("medir los modelos una vez: listo") } else { warning!("medir los modelos una vez: no se pudo") }
    ok
}

/// Qué modelos arma el juego y cuánto le cuestan.
#[cfg(feature = "dev")]
mod watch {
    use std::collections::HashMap;
    use std::sync::Mutex;
    use std::time::Instant;

    use crate::info;

    struct Model {
        name: String,
        count: usize,
        from: Instant,
        to: Instant,
    }

    static LAST: Mutex<Option<Model>> = Mutex::new(None);
    static ALL: Mutex<Option<(Instant, HashMap<String, (u32, usize, f32)>)>> = Mutex::new(None);
    /// Dónde guarda un modelo su nombre.
    const NAME: usize = 0x118;

    pub fn seen(model: *const u8, count: usize) {
        let now = Instant::now();
        let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(m) = last.as_mut().filter(|m| count == m.count + 1) {
            (m.count, m.to) = (count, now);
            return;
        }
        let name = crate::game::memory::text(model as usize + NAME, 200).unwrap_or_default();
        let done = last.replace(Model { name, count, from: now, to: now });
        drop(last);
        let mut all = ALL.lock().unwrap_or_else(|e| e.into_inner());
        let (since, all) = all.get_or_insert_with(|| (now, HashMap::new()));
        if let Some(m) = done {
            let e = all.entry(m.name).or_default();
            *e = (e.0 + 1, e.1.max(m.count), e.2 + (m.to - m.from).as_secs_f32() * 1000.0);
        }
        if since.elapsed().as_secs_f32() < 5.0 {
            return;
        }
        let mut most: Vec<_> = all.drain().collect();
        let (times, pieces, ms) = most.iter().fold((0, 0, 0.0), |s, (_, m)| (s.0 + m.0, s.1 + m.1 * m.0 as usize, s.2 + m.2));
        let own: u32 = most.iter().filter(|m| m.0.contains("lex")).map(|m| m.1.0).sum();
        most.sort_by(|a, b| b.1.2.total_cmp(&a.1.2));
        let text: Vec<String> = most.iter().take(6).map(|(n, m)| format!("{n} ×{} ({} piezas, {:.0} ms)", m.0, m.1, m.2)).collect();
        info!("modelos en {:.1} s: {times} ({own} de LeX, {} distintos), {pieces} piezas, {ms:.0} ms; {}", since.elapsed().as_secs_f32(), most.len(), text.join(" · "));
        *since = now;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Una pieza es, aquí, el sitio de una lista con sus medidas.
    fn add(all: &[Bounds], asked: &mut usize) -> impl FnMut(usize, &mut Bounds) {
        move |p, b| {
            *asked += 1;
            for i in 0..3 {
                b.0[i] = b.0[i].min(all[p].0[i]);
                b.0[i + 3] = b.0[i + 3].max(all[p].0[i + 3]);
            }
        }
    }

    #[test]
    fn a_model_grows_piece_by_piece_and_measures_the_same() {
        let piece = |i: usize| {
            let v = |k: usize| ((i * 7 + k * 13) % 29) as f32 - 14.0;
            Bounds([v(0), v(1), v(2), v(0) + 2.0, v(1) + 1.0, v(2) + 3.0])
        };
        let mut all = vec![NOTHING; 200];
        let (mut now, mut asked) = (Building { model: 0, count: 0, last: 0, done: NOTHING }, 0);
        for n in 1..=200 {
            // Como el juego: la pieza se añade vacía y se llena después.
            let pieces: Vec<usize> = (0..n).collect();
            let (next, got) = grown(now, 1, &pieces, add(&all, &mut asked));
            let (_, want) = grown(Building { model: 0, count: 0, last: 0, done: NOTHING }, 1, &pieces, add(&all, &mut 0));
            assert_eq!(got, want, "con {n} piezas");
            now = next;
            all[n - 1] = piece(n - 1);
        }
        assert!(asked < 600, "{asked}");
    }

    #[test]
    fn another_model_in_the_same_place_starts_again() {
        let all = [Bounds([0.0, 0.0, 0.0, 1.0, 1.0, 1.0]), Bounds([5.0; 6]), Bounds([-3.0; 6])];
        let start = Building { model: 0, count: 0, last: 0, done: NOTHING };
        let (one, _) = grown(start, 9, &[0], add(&all, &mut 0));
        let (two, _) = grown(one, 9, &[0, 1], add(&all, &mut 0));
        // Otro con más piezas de golpe, y otro que no empieza igual.
        assert_eq!(grown(two, 9, &[2, 0, 1, 0], add(&all, &mut 0)).1, Bounds([-3.0, -3.0, -3.0, 5.0, 5.0, 5.0]));
        assert_eq!(grown(two, 9, &[1, 2, 2], add(&all, &mut 0)).1, Bounds([-3.0, -3.0, -3.0, 5.0, 5.0, 5.0]));
        assert_eq!(grown(two, 9, &[2], add(&all, &mut 0)).1, all[2]);
        assert_eq!(grown(two, 9, &[], add(&all, &mut 0)).1, NOTHING);
    }
}
