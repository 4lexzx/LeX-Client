//! Si el juego sigue delante. Android le manda avisos, y entre ellos también que hay teclas o
//! toques nuevos: para saber cuál es cada uno, LeX se pone donde el juego los recibe.

use std::ffi::{c_int, c_void};

use crate::hook::Original;

/// Lo que da Android con cada aviso: de quién es.
#[repr(C)]
struct Source {
    id: i32,
    app: *mut App,
}

/// El principio de lo que un juego guarda para hablar con Android (`android_app`).
#[repr(C)]
struct App {
    own: usize,
    on_command: *const (),
    activity: usize,
    config: usize,
    saved: [usize; 2],
    looper: *mut c_void,
}

type Command = unsafe extern "C" fn(*mut App, i32);
static ORIGINAL: Original = Original::new();

/// Ha dejado de estar delante, se para y se cierra.
const GONE: [i32; 4] = [7, 13, 14, 15];

unsafe extern "C" fn command(app: *mut App, what: i32) {
    if crate::active() && GONE.contains(&what) {
        crate::log::guard("salir del juego", || {
            // Si ahora lo cierras, no es que haya fallado; y lo que se suelte fuera no se va a
            // saber.
            crate::careful::leave();
            super::window::forget();
        });
    }
    unsafe { ORIGINAL.get::<Command>()(app, what) }
}

/// Ha llegado un aviso: `from` es lo que Android ha dado con él, y `looper` el de este hilo.
///
/// # Safety
/// `from` tiene que ser lo que acaba de dar `ALooper_pollOnce`.
pub unsafe fn seen(id: c_int, from: *mut c_void, looper: impl Fn() -> *mut c_void) {
    if ORIGINAL.is_set() {
        return;
    }
    unsafe {
        let Some(source) = from.cast::<Source>().as_ref().filter(|s| s.id == id) else { return };
        // El suyo es el de este hilo: es lo que se espera que sea.
        let Some(app) = source.app.as_mut().filter(|a| !a.looper.is_null() && a.looper == looper() && !a.on_command.is_null()) else { return };
        ORIGINAL.set(app.on_command);
        app.on_command = command as *const ();
    }
    crate::info!("avisos de Android: listos");
}

#[cfg(test)]
mod tests {
    use super::*;

    unsafe extern "C" fn nothing(_: *mut App, _: i32) {}

    #[test]
    fn only_the_game_of_this_thread_is_followed() {
        let mut here = 0u8;
        let looper: *mut c_void = (&raw mut here).cast();
        let mut app = App { own: 0, on_command: nothing as *const (), activity: 0, config: 0, saved: [0; 2], looper };
        let mut source = Source { id: 1, app: &raw mut app };
        let from: *mut c_void = (&raw mut source).cast();
        unsafe {
            seen(1, std::ptr::null_mut(), || looper);
            seen(2, from, || looper);
            seen(1, from, std::ptr::null_mut);
            assert!(!ORIGINAL.is_set());
            seen(1, from, || looper);
            assert!(ORIGINAL.is_set() && (*source.app).on_command == command as *const ());
            // Y sigue llegando al juego.
            command(source.app, 6);
        }
    }
}
