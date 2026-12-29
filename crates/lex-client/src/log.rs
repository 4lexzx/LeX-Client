//! Registro en `%APPDATA%\lex-client\cliente.log`. Uno por sesión.

use std::fmt::Arguments;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::sync::Mutex;

static FILE: Mutex<Option<File>> = Mutex::new(None);

pub fn open(dir: &Path) {
    let path = dir.join("cliente.log");
    let _ = std::fs::rename(&path, dir.join("cliente.anterior.log"));
    *FILE.lock().unwrap_or_else(|e| e.into_inner()) = File::create(path).ok();
}

pub fn write(level: &str, text: Arguments) {
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    if let Some(f) = FILE.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        let _ = writeln!(f, "[{:02}:{:02}:{:02}.{:03}] {level} {text}", t.wHour, t.wMinute, t.wSecond, t.wMilliseconds);
    }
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
