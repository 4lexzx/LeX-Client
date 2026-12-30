//! Lo que LeviLauncher ofrece a los mods que carga: desviar funciones, los toques
//! y el teclado del celular, y en qué pantalla está el juego.

use std::ffi::{CStr, c_char, c_int, c_void};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::hook::Original;

pub type OnTouch = extern "C" fn(action: c_int, finger: c_int, x: f32, y: f32) -> bool;
pub type OnKey = extern "C" fn(code: c_int, letter: u32, down: bool) -> bool;
pub type OnMouse = extern "C" fn(button: c_int, down: bool) -> bool;
pub type OnText = extern "C" fn(text: *const c_char, len: usize) -> bool;

/// Las funciones de entrada del lanzador, en su orden.
#[repr(C)]
struct Input {
    on_touch: Option<extern "C" fn(OnTouch)>,
    on_key: Option<extern "C" fn(OnKey)>,
    show_keyboard: Option<extern "C" fn()>,
    hide_keyboard: Option<extern "C" fn()>,
    on_mouse: Option<extern "C" fn(OnMouse)>,
    on_text: Option<extern "C" fn(OnText)>,
}

type Hook = unsafe extern "C" fn(*mut c_void, *mut c_void, *mut *mut c_void, c_int) -> c_int;
/// Las de pantalla no usan lo que reciben: son las que llama el propio lanzador.
type State = unsafe extern "C" fn(*mut c_void, *mut c_void) -> u8;

struct Loader {
    hook: Option<Hook>,
    input: Option<&'static Input>,
    /// El juego enseña su HUD, está en pausa, tiene otra pantalla encima.
    states: Option<[State; 3]>,
}

static LOADER: OnceLock<Loader> = OnceLock::new();
/// Orden entre los mods que desvían la misma función: uno cualquiera.
const NORMAL: c_int = 200;

/// Dirección de una función de una biblioteca que ya está cargada.
pub fn symbol(library: &CStr, name: &CStr) -> usize {
    #[cfg(target_os = "android")]
    unsafe {
        let handle = libc::dlopen(library.as_ptr(), libc::RTLD_NOW | libc::RTLD_NOLOAD);
        if handle.is_null() { 0 } else { libc::dlsym(handle, name.as_ptr()) as usize }
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = (library, name);
        0
    }
}

/// Busca al lanzador. Sin sus toques no se podría abrir el menú.
pub fn attach() -> bool {
    let find = |name: &CStr| Some(symbol(c"libpreloader.so", name)).filter(|a| *a != 0);
    let loader = LOADER.get_or_init(|| unsafe {
        let state = |name: &CStr| find(name).map(|a| std::mem::transmute::<usize, State>(a));
        let states = || {
            Some([
                state(c"Java_org_levimc_launcher_preloader_PreloaderInput_nativeIsHudScreenOpen")?,
                state(c"Java_org_levimc_launcher_preloader_PreloaderInput_nativeIsPauseMenuOpen")?,
                state(c"Java_org_levimc_launcher_preloader_PreloaderInput_nativeIsShowingMenu")?,
            ])
        };
        Loader {
            hook: find(c"pl_hook").map(|a| std::mem::transmute::<usize, Hook>(a)),
            input: find(c"GetPreloaderInput").and_then(|a| std::mem::transmute::<usize, extern "C" fn() -> *const Input>(a)().as_ref()),
            states: states(),
        }
    });
    loader.input.is_some()
}

/// # Safety
/// `target` y `detour` tienen que ser funciones con los mismos argumentos.
pub unsafe fn hook(target: usize, detour: *const (), original: &Original) -> bool {
    let Some(hook) = LOADER.get().and_then(|l| l.hook) else { return false };
    unsafe { hook(target as *mut c_void, detour.cast_mut().cast(), original.place().cast(), NORMAL) == 0 && original.is_set() }
}

pub fn listen(touch: OnTouch, key: OnKey, mouse: OnMouse, text: OnText) -> bool {
    let Some(input) = LOADER.get().and_then(|l| l.input) else { return false };
    let Some(on_touch) = input.on_touch else { return false };
    on_touch(touch);
    if let Some(on_key) = input.on_key {
        on_key(key);
    }
    if let Some(on_mouse) = input.on_mouse {
        on_mouse(mouse);
    }
    if let Some(on_text) = input.on_text {
        on_text(text);
    }
    true
}

/// Saca o guarda el teclado del celular.
pub fn keyboard(show: bool) {
    if let Some(input) = LOADER.get().and_then(|l| l.input)
        && let Some(f) = if show { input.show_keyboard } else { input.hide_keyboard }
    {
        f();
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    /// Jugando, sin nada encima.
    World,
    Paused,
    /// El inicio, el inventario, el chat…
    Other,
}

/// En qué está el juego. `None` si el lanzador no lo sabe con esta versión: hasta
/// que lo dice una vez no se le puede creer que no.
pub fn screen() -> Option<Screen> {
    static WORKS: AtomicBool = AtomicBool::new(false);
    let states = LOADER.get()?.states?;
    let [hud, paused, menu] = states.map(|f| unsafe { f(std::ptr::null_mut(), std::ptr::null_mut()) } != 0);
    if hud || paused {
        WORKS.store(true, Ordering::Relaxed);
    }
    WORKS.load(Ordering::Relaxed).then_some(which(hud, paused, menu))
}

fn which(hud: bool, paused: bool, menu: bool) -> Screen {
    match (hud, paused, menu) {
        (_, true, _) => Screen::Paused,
        (true, false, false) => Screen::World,
        _ => Screen::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_screen_on_top_is_not_playing() {
        assert_eq!(which(true, false, false), Screen::World);
        assert_eq!((which(true, true, true), which(false, true, false)), (Screen::Paused, Screen::Paused));
        assert_eq!((which(true, false, true), which(false, false, false)), (Screen::Other, Screen::Other));
    }
}
