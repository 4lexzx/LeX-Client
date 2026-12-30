//! Los sonidos de combate, en el celular.
//!
//! Se usa igual que el de PC y ocupa su sitio en todo lo que se compila para Android.
//! Los sonidos y cómo se juntan se leen de allí; lo propio es por dónde salen.
#![cfg_attr(not(target_os = "android"), allow(dead_code))]

mod line;
#[path = "../../../crates/lex-sound/src/mixer.rs"]
mod mixer;
#[path = "../../../crates/lex-sound/src/synth.rs"]
mod synth;

use std::sync::{Arc, Condvar, Mutex, MutexGuard, Once};
use std::time::{Duration, Instant};

use line::Line;
use mixer::Mixer;

pub use synth::{RATE, exists, render};

/// Cuánto se deja abierta la línea cuando ya no suena nada. Abrirla otra vez tarda, y
/// tenerla abierta en silencio apenas gasta: el juego ya tiene la suya.
const LINGER: Duration = Duration::from_secs(12);
/// Cada cuánto se mira si ya se puede cerrar.
const LOOK: Duration = Duration::from_millis(500);

/// Lo que se ha pedido y aún no ha recogido el hilo.
struct Asked {
    name: String,
    volume: f32,
    at: Instant,
}

/// Lo que está sonando, y lo que falta por medir: cuándo se pidió lo último.
struct Sounding {
    mixer: Mixer,
    since: Option<Instant>,
    lag: Option<Duration>,
}

static ASKED: Mutex<Vec<Asked>> = Mutex::new(Vec::new());
static BELL: Condvar = Condvar::new();
static THREAD: Once = Once::new();
static SOUNDING: Mutex<Option<Sounding>> = Mutex::new(None);

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
/// Se tiene cogido lo justo: de aquí también lee quien llena la línea.
fn sounding<R>(f: impl FnOnce(&mut Sounding) -> R) -> R {
    f(lock(&SOUNDING).get_or_insert_with(|| Sounding { mixer: Mixer::default(), since: None, lag: None }))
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

/// Deja listo uno que va a hacer falta, con la línea abierta: así tampoco tarda el
/// primero.
pub fn prepare(name: &str) {
    play(name, 0.0);
}

/// Lo que tardó en salir el último (para medirlo).
pub fn lag() -> Option<Duration> {
    sounding(|s| s.lag)
}

/// Lo siguiente que tiene que salir. Lo pide Android cada pocas milésimas.
fn next(out: &mut [[f32; 2]]) {
    sounding(|s| {
        s.mixer.next(out);
        if let Some(at) = s.since.take() {
            s.lag = Some(at.elapsed());
        }
    });
}

/// Lo que se ha pedido. Con la línea abierta no espera para siempre: habrá que cerrarla.
fn wait(open: bool) -> Vec<Asked> {
    let all = lock(&ASKED);
    let mut all = if open {
        BELL.wait_timeout_while(all, LOOK, |a| a.is_empty()).unwrap_or_else(|e| e.into_inner()).0
    } else {
        BELL.wait_while(all, |a| a.is_empty()).unwrap_or_else(|e| e.into_inner())
    };
    std::mem::take(&mut *all)
}

fn run() {
    let (mut shelf, mut last) = (synth::Shelf::default(), Instant::now());
    let mut line: Option<Line> = None;
    loop {
        let asked = wait(line.is_some());
        // Han quitado los cascos: por esa línea ya no sale nada.
        line.take_if(|l| l.lost());
        if asked.is_empty() {
            if last.elapsed() > LINGER {
                line = None;
            }
            continue;
        }
        last = Instant::now();
        for a in asked {
            // Calcularlo tarda más que ponerlo: aparte, sin nada cogido.
            let sound: Option<Arc<[f32]>> = shelf.get(&a.name);
            if let Some(sound) = sound.filter(|_| a.volume > 0.0) {
                sounding(|s| {
                    s.mixer.add(sound, a.volume);
                    s.since = Some(a.at);
                });
            }
        }
        if line.is_none() {
            line = Line::open(RATE);
        }
        if line.is_none() {
            // Sin por dónde salir, no se guarda para luego.
            sounding(|s| s.mixer.clear());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_asked_comes_out_at_once_and_ends() {
        let sound: Arc<[f32]> = render("Pop").unwrap().into();
        sounding(|s| {
            s.mixer.add(sound.clone(), 1.0);
            s.since = Some(Instant::now());
        });
        let mut out = vec![[0.0; 2]; 192];
        next(&mut out);
        assert!(out.iter().any(|o| o[0].abs() > 0.05) && lag().is_some());
        for _ in 0..sound.len() / 192 + 1 {
            next(&mut out);
        }
        assert!(sounding(|s| s.mixer.is_empty()) && out.iter().all(|o| *o == [0.0; 2]));
    }

    #[test]
    fn a_name_that_does_not_exist_is_nothing() {
        play("Ninguno", 1.0);
        assert!(lock(&ASKED).is_empty());
    }
}
