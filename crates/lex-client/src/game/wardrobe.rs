//! El armario: qué cosmético hay puesto en cada ranura. El pack lo pregunta en
//! cada fotograma, así que cambiarse es instantáneo.

use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

use lex_cosmetics::catalog::{self, Slot};
use serde_json::{Map, Value as Json};

use super::world::EQUIPPED;
use crate::warning;

static FILE: OnceLock<PathBuf> = OnceLock::new();
/// Cuándo se escribió lo último que se ha leído.
static SEEN: Mutex<Option<SystemTime>> = Mutex::new(None);

fn written() -> Option<SystemTime> {
    FILE.get().and_then(|f| std::fs::metadata(f).ok()?.modified().ok())
}
fn note() {
    *SEEN.lock().unwrap_or_else(|e| e.into_inner()) = written();
}

fn read() -> Map<String, Json> {
    FILE.get().and_then(|f| std::fs::read(f).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// Lee lo que se dejó puesto la última vez.
pub fn load(dir: &std::path::Path) {
    _ = FILE.set(dir.join("loadout.json"));
    put_on();
}

/// Si el launcher ha cambiado lo que llevas, se pone ya.
pub fn refresh() {
    let now = written();
    if now.is_some() && now != *SEEN.lock().unwrap_or_else(|e| e.into_inner()) {
        put_on();
    }
}

fn put_on() {
    note();
    let saved = read();
    for slot in Slot::ALL {
        let on = saved.get(slot.key()).and_then(Json::as_str).and_then(|id| catalog::find(slot, id));
        show(slot, on);
    }
}

fn show(slot: Slot, on: Option<usize>) {
    EQUIPPED[slot.index()].store(on.map_or(1, |i| i as u32 + 2), Ordering::Relaxed);
}

/// Lo que hay puesto en una ranura.
pub fn worn(slot: Slot) -> Option<usize> {
    (EQUIPPED[slot.index()].load(Ordering::Relaxed) as usize).checked_sub(2)
}

/// Se pone (o se quita) algo y se recuerda para la próxima vez.
pub fn wear(slot: Slot, on: Option<usize>) {
    show(slot, on);
    let mut saved = read();
    saved.insert(slot.key().into(), on.and_then(|i| catalog::of(slot).get(i)).map_or(Json::Null, |i| i.id.into()));
    if let Some(f) = FILE.get()
        && let Err(e) = std::fs::write(f, serde_json::to_vec_pretty(&saved).unwrap_or_default())
    {
        warning!("no se puede guardar lo que llevas puesto: {e}");
    }
    note();
}

/// Lo enseña sin guardarlo.
#[cfg(feature = "dev")]
pub fn try_on(slot: Slot, on: Option<usize>) {
    show(slot, on);
}
