//! Los sonidos de combate, dentro del juego y en el launcher.
//!
//! Se calculan aquí, sin archivos, la primera vez que se piden. Salen por una línea
//! propia de Windows que ya está abierta: entre pedir uno y que empiece a salir pasan
//! unos milisegundos. Pedirlo no espera a nada: lo hace un hilo aparte.

mod line;
mod mixer;
mod synth;

use std::sync::{Condvar, Mutex, MutexGuard, Once};
use std::time::{Duration, Instant};

use line::{Desk, Line};
use mixer::Mixer;

pub use synth::{RATE, exists, render};

/// Cuánto se deja abierta la línea cuando ya no suena nada: los golpes vienen seguidos.
const LINGER: Duration = Duration::from_secs(3);

/// Lo que se ha pedido y aún no ha recogido el hilo.
struct Asked {
    name: String,
    volume: f32,
    at: Instant,
}

static ASKED: Mutex<Vec<Asked>> = Mutex::new(Vec::new());
static BELL: Condvar = Condvar::new();
static THREAD: Once = Once::new();
/// Lo que tardó en salir el último, desde que se pidió.
static LAG: Mutex<Option<Duration>> = Mutex::new(None);

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Hace sonar uno, por su nombre. No espera; si ese nombre no existe, no hace nada.
pub fn play(name: &str, volume: f32) {
    if !synth::exists(name) {
        return;
    }
    THREAD.call_once(|| {
        _ = std::thread::Builder::new().name("lex-sonido".into()).spawn(run);
    });
    lock(&ASKED).push(Asked { name: name.into(), volume: volume.clamp(0.0, 1.0), at: Instant::now() });
    BELL.notify_one();
}

/// Deja listo uno que va a hacer falta: así el primero tampoco tarda.
pub fn prepare(name: &str) {
    play(name, 0.0);
}

/// Lo que tardó en salir el último (para medirlo).
pub fn lag() -> Option<Duration> {
    *lock(&LAG)
}

fn run() {
    line::join();
    let (mut mixer, mut shelf) = (Mixer::default(), synth::Shelf::default());
    let mut desk: Option<Desk> = None;
    let mut line: Option<Line> = None;
    let (mut on, mut again, mut last) = (false, false, Instant::now());
    loop {
        let asked = {
            let mut all = lock(&ASKED);
            // Sin nada que sonar, duerme.
            while all.is_empty() && !on && !again {
                all = BELL.wait(all).unwrap_or_else(|e| e.into_inner());
            }
            std::mem::take(&mut *all)
        };
        let since = asked.iter().map(|a| a.at).min();
        for a in asked {
            if let Some(sound) = shelf.get(&a.name) {
                mixer.add(sound, a.volume);
            }
        }
        if line.is_none() {
            desk = desk.or_else(Desk::new);
            line = desk.as_ref().and_then(|d| Line::open(d, RATE));
        }
        // Sin altavoces no hay nada que hacer: se vuelve a intentar con el siguiente.
        let Some(l) = &line else {
            (on, again) = (false, false);
            mixer.clear();
            continue;
        };
        let fine = if on { l.wait(100) && l.fill(&mut mixer) } else { l.rewind() && l.fill(&mut mixer) && l.start() };
        if !fine {
            // Han quitado los cascos, o la línea ha cambiado: se abre otra, una vez.
            (line, on) = (None, false);
            again = !again;
            if !again {
                mixer.clear();
            }
            continue;
        }
        (on, again) = (true, false);
        if let Some(at) = since {
            *lock(&LAG) = Some(at.elapsed());
        }
        if !mixer.is_empty() {
            last = Instant::now();
        } else if last.elapsed() > LINGER {
            l.stop();
            on = false;
            // Mientras sonaba pueden haber elegido otros altavoces.
            if desk.as_ref().is_none_or(|d| !l.is_default(d)) {
                line = None;
            }
        }
    }
}
