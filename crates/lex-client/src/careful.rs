//! Un seguro para lo que entra de lleno en las funciones del juego.
//!
//! Antes de usarlo se apunta en el disco y, cuando el juego lleva un rato bien,
//! se borra la nota. Si al volver a abrirlo sigue ahí, es que el juego se cerró en
//! ese rato: eso se queda apagado hasta que cambie LeX o el juego, y todo lo demás
//! funciona como siempre.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::{Value as Json, json};

use crate::warning;

/// Segundos que tiene que aguantar el juego para darlo por bueno.
const LONG: f64 = 12.0;

static NOTES: Mutex<Option<Notes>> = Mutex::new(None);
/// Hay algo a prueba: evita pedir la llave en cada fotograma.
static BUSY: AtomicBool = AtomicBool::new(false);

struct Notes {
    file: PathBuf,
    /// El LeX y el juego para los que vale lo apuntado.
    with: String,
    off: BTreeSet<String>,
    /// Lo que está a prueba y hasta cuándo.
    trying: BTreeMap<String, f64>,
}

impl Notes {
    fn load(file: PathBuf, with: String) -> Notes {
        let raw: Json = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let list = |key: &str| raw[key].as_array().into_iter().flatten().filter_map(Json::as_str).map(str::to_string).collect::<BTreeSet<_>>();
        let mut off = BTreeSet::new();
        if raw["con"].as_str() == Some(&with) {
            off = list("apagado");
            for what in list("a prueba") {
                warning!("el juego se cerró al usar «{what}»: se queda apagado hasta la próxima versión");
                off.insert(what);
            }
        }
        let notes = Notes { file, with, off, trying: BTreeMap::new() };
        notes.save();
        notes
    }

    fn save(&self) {
        BUSY.store(!self.trying.is_empty(), Ordering::Release);
        let done = if self.off.is_empty() && self.trying.is_empty() {
            if self.file.exists() { std::fs::remove_file(&self.file) } else { Ok(()) }
        } else {
            let text = json!({ "con": self.with, "apagado": self.off, "a prueba": self.trying.keys().collect::<Vec<_>>() }).to_string();
            lex_core::config::write_atomic(&self.file, text.as_bytes())
        };
        if let Err(e) = done {
            warning!("seguro: {e}");
        }
    }

    fn begin(&mut self, what: impl IntoIterator<Item = String>, now: f64) {
        let before = self.trying.len();
        self.trying.extend(what.into_iter().map(|w| (w, now + LONG)));
        if self.trying.len() != before {
            self.save();
        }
    }

    fn tick(&mut self, now: f64) {
        let before = self.trying.len();
        self.trying.retain(|_, until| now < *until);
        if self.trying.len() != before {
            self.save();
        }
    }
}

fn with<R>(f: impl FnOnce(&mut Notes) -> R) -> Option<R> {
    NOTES.lock().unwrap_or_else(|e| e.into_inner()).as_mut().map(f)
}

/// Al cargar el cliente, antes de tocar nada.
pub fn open(file: PathBuf, version: String) {
    let notes = Notes::load(file, version);
    *NOTES.lock().unwrap_or_else(|e| e.into_inner()) = Some(notes);
}

/// `false` si la última vez se cerró el juego al usarlo.
pub fn allowed(what: &str) -> bool {
    with(|n| !n.off.contains(what)).unwrap_or(true)
}

/// Se va a usar ahora mismo.
pub fn begin(what: impl IntoIterator<Item = String>) {
    with(|n| n.begin(what, crate::now()));
}

/// Una vez por fotograma: si el juego sigue dibujando, es que sigue bien.
pub fn tick(now: f64) {
    if BUSY.load(Ordering::Acquire) {
        with(|n| n.tick(now));
    }
}

/// El juego se cierra porque así se ha querido.
pub fn leave() {
    // Al final del todo ya no quedan otros hilos: si uno tenía la llave, no la
    // va a soltar.
    if BUSY.load(Ordering::Acquire)
        && let Ok(mut notes) = NOTES.try_lock()
        && let Some(n) = notes.as_mut()
    {
        n.tick(f64::INFINITY);
    }
}

/// Lo que está apagado por haber cerrado el juego.
pub fn off() -> Vec<String> {
    with(|n| n.off.iter().cloned().collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_closed_the_game_stays_off_until_the_next_version() {
        let file = std::env::temp_dir().join(format!("lex-seguro-{}.json", std::process::id()));
        _ = std::fs::remove_file(&file);
        let open = |version: &str| Notes::load(file.clone(), version.into());
        let mut n = open("1");
        n.begin(["a".to_string(), "b".to_string()], 0.0);
        // Aguanta un rato: era bueno.
        n.tick(LONG - 1.0);
        assert_eq!((n.trying.len(), file.exists()), (2, true));
        n.tick(LONG + 1.0);
        assert_eq!((n.trying.len(), file.exists()), (0, false));
        // El juego se cierra de golpe con algo a prueba.
        n.begin(["b".to_string()], 50.0);
        drop(n);
        let mut n = open("1");
        assert_eq!(n.off.iter().map(String::as_str).collect::<Vec<_>>(), ["b"]);
        // Cerrarlo a propósito no cuenta.
        n.begin(["a".to_string()], 0.0);
        n.tick(f64::INFINITY);
        assert_eq!(open("1").off.len(), 1);
        // Otra versión se merece otra oportunidad.
        assert!(open("2").off.is_empty() && !file.exists());
    }
}
