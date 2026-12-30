//! Hace de `libpreloader.so`, la biblioteca con la que LeviLauncher habla con los
//! mods. Las funciones `prueba_…` son las que usa el juego de mentira para mandar
//! los toques y decir en qué pantalla está.
#![allow(non_snake_case)]

use std::ffi::{c_char, c_int, c_void};
use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering};

type OnTouch = extern "C" fn(action: c_int, finger: c_int, x: f32, y: f32) -> bool;
type OnKey = extern "C" fn(code: c_int, letter: u32, down: bool) -> bool;
type OnMouse = extern "C" fn(button: c_int, down: bool) -> bool;
type OnText = extern "C" fn(text: *const c_char, len: usize) -> bool;
type Keyboard = extern "C" fn(show: bool);

#[repr(C)]
pub struct Input {
    on_touch: extern "C" fn(OnTouch),
    on_key: extern "C" fn(OnKey),
    show_keyboard: extern "C" fn(),
    hide_keyboard: extern "C" fn(),
    on_mouse: extern "C" fn(OnMouse),
    on_text: extern "C" fn(OnText),
}

static TOUCH: AtomicUsize = AtomicUsize::new(0);
static KEY: AtomicUsize = AtomicUsize::new(0);
static MOUSE: AtomicUsize = AtomicUsize::new(0);
static TEXT: AtomicUsize = AtomicUsize::new(0);
static KEYBOARD: AtomicUsize = AtomicUsize::new(0);
/// 0 otra pantalla, 1 en un mundo, 2 en pausa.
static SCREEN: AtomicU8 = AtomicU8::new(0);

extern "C" fn on_touch(f: OnTouch) {
    TOUCH.store(f as usize, Ordering::Release);
}
extern "C" fn on_key(f: OnKey) {
    KEY.store(f as usize, Ordering::Release);
}
extern "C" fn on_mouse(f: OnMouse) {
    MOUSE.store(f as usize, Ordering::Release);
}
extern "C" fn on_text(f: OnText) {
    TEXT.store(f as usize, Ordering::Release);
}

fn keyboard(show: bool) {
    let f = KEYBOARD.load(Ordering::Acquire);
    if f != 0 {
        unsafe { std::mem::transmute::<usize, Keyboard>(f)(show) }
    }
}
extern "C" fn show_keyboard() {
    keyboard(true);
}
extern "C" fn hide_keyboard() {
    keyboard(false);
}

static INPUT: Input = Input { on_touch, on_key, show_keyboard, hide_keyboard, on_mouse, on_text };

#[unsafe(no_mangle)]
extern "C" fn GetPreloaderInput() -> *const Input {
    &INPUT
}

/// Aquí no se desvían funciones por dentro: LeX tiene que apañarse con las llamadas
/// del juego.
#[unsafe(no_mangle)]
extern "C" fn pl_hook(_target: *mut c_void, _detour: *mut c_void, _original: *mut *mut c_void, _priority: c_int) -> c_int {
    1
}

#[unsafe(no_mangle)]
extern "C" fn Java_org_levimc_launcher_preloader_PreloaderInput_nativeIsHudScreenOpen(_env: *mut c_void, _class: *mut c_void) -> u8 {
    (SCREEN.load(Ordering::Relaxed) == 1).into()
}

#[unsafe(no_mangle)]
extern "C" fn Java_org_levimc_launcher_preloader_PreloaderInput_nativeIsPauseMenuOpen(_env: *mut c_void, _class: *mut c_void) -> u8 {
    (SCREEN.load(Ordering::Relaxed) == 2).into()
}

#[unsafe(no_mangle)]
extern "C" fn Java_org_levimc_launcher_preloader_PreloaderInput_nativeIsShowingMenu(_env: *mut c_void, _class: *mut c_void) -> u8 {
    0
}

#[unsafe(no_mangle)]
extern "C" fn prueba_pantalla(which: u8) {
    SCREEN.store(which, Ordering::Relaxed);
}

#[unsafe(no_mangle)]
extern "C" fn prueba_teclado(f: Keyboard) {
    KEYBOARD.store(f as usize, Ordering::Release);
}

/// `true` si algún mod se queda con el toque.
#[unsafe(no_mangle)]
extern "C" fn prueba_toque(action: c_int, finger: c_int, x: f32, y: f32) -> bool {
    let f = TOUCH.load(Ordering::Acquire);
    f != 0 && unsafe { std::mem::transmute::<usize, OnTouch>(f)(action, finger, x, y) }
}

#[unsafe(no_mangle)]
extern "C" fn prueba_tecla(code: c_int, letter: u32, down: bool) -> bool {
    let f = KEY.load(Ordering::Acquire);
    f != 0 && unsafe { std::mem::transmute::<usize, OnKey>(f)(code, letter, down) }
}
