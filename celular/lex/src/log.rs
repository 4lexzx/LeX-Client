//! Registro en `cliente.log`, uno por sesión, y además en el de Android. El archivo lo
//! escribe otro hilo: en el celular puede tardar, y casi todo se apunta dibujando.

use std::fmt::Arguments;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::sync::Mutex;
use std::sync::mpsc::{Sender, channel};

static OUT: Mutex<Option<Sender<String>>> = Mutex::new(None);

pub fn open(dir: &Path) {
    let (out, lines) = channel::<String>();
    *OUT.lock().unwrap_or_else(|e| e.into_inner()) = Some(out);
    let (path, old) = (dir.join("cliente.log"), dir.join("cliente.anterior.log"));
    std::thread::spawn(move || {
        let _ = std::fs::rename(&path, old);
        let Ok(mut file) = File::create(path) else { return };
        while let Ok(mut text) = lines.recv() {
            text.extend(lines.try_iter());
            let _ = file.write_all(text.as_bytes());
        }
    });
}

pub fn write(level: &str, text: Arguments) {
    let ([h, m, s], ms) = crate::sys::clock();
    if let Some(out) = OUT.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        let _ = out.send(format!("[{h:02}:{m:02}:{s:02}.{ms:03}] {level} {text}\n"));
    }
    crate::sys::say(level == "AVISO", text);
}

#[macro_export]
macro_rules! info { ($($t:tt)*) => { $crate::log::write("INFO ", format_args!($($t)*)) } }
#[macro_export]
macro_rules! warning { ($($t:tt)*) => { $crate::log::write("AVISO", format_args!($($t)*)) } }

/// Ejecuta código propio dentro del juego: si falla, se anota y el juego sigue.
pub fn guard<R>(place: &str, f: impl FnOnce() -> R) -> Option<R> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(v) => Some(v),
        Err(e) => {
            let text = e.downcast_ref::<String>().map(String::as_str).or_else(|| e.downcast_ref::<&str>().copied()).unwrap_or("?");
            warning!("fallo en {place}: {text}");
            None
        }
    }
}
