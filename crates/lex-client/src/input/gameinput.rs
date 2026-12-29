//! GameInput: por aquí lee el juego el teclado y el ratón.
//!
//! Con el menú abierto el juego recibe lecturas quietas. Los contadores del
//! ratón son acumulados: lo que se mueve en el menú se descuenta para siempre,
//! así la cámara no salta al cerrarlo.

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicPtr, AtomicU32, AtomicU64, Ordering};
use std::time::Duration;

use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::core::{GUID, HRESULT, s, w};

use super::cursor::{background, menu_open};
use crate::hook::{Original, vtable};
use crate::{info, warning};

const GAME_INPUT_V2: GUID = GUID::from_u128(0xBBAA66D2_837A_40F7_A303_917D500955F4);
const KEYBOARD: u32 = 0x10;
const MOUSE: u32 = 0x20;
// Posiciones en las tablas de IGameInput e IGameInputReading.
const NOW: usize = 3;
const CURRENT: usize = 4;
const KIND: usize = 3;
const TIME: usize = 4;
const DEVICE: usize = 5;
const KEY_COUNT: usize = 12;
const KEY_STATE: usize = 13;
const MOUSE_STATE: usize = 14;

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
struct Mouse {
    buttons: u32,
    positions: u32,
    x: i64,
    y: i64,
    absolute_x: i64,
    absolute_y: i64,
    wheel_x: i64,
    wheel_y: i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Key {
    scan: u32,
    point: u32,
    code: u8,
    dead: bool,
}

type MouseFn = unsafe extern "system" fn(*mut c_void, *mut Mouse) -> bool;
type CountFn = unsafe extern "system" fn(*mut c_void) -> u32;
type KeysFn = unsafe extern "system" fn(*mut c_void, u32, *mut Key) -> u32;
type TimeFn = unsafe extern "system" fn(*mut c_void) -> u64;
type CurrentFn = unsafe extern "system" fn(*mut c_void, u32, *mut c_void, *mut *mut c_void) -> HRESULT;
type ReleaseFn = unsafe extern "system" fn(*mut c_void) -> u32;

/// Lo descontado a cada ratón.
#[derive(Default)]
struct Freeze {
    held: Option<Mouse>,
    /// Cómo estaba al pasar a segundo plano.
    away: Option<Mouse>,
    x: i64,
    y: i64,
    wheel_x: i64,
    wheel_y: i64,
    look: Option<(i64, i64)>,
    last: Option<(i64, i64, i64)>,
    rest: (f64, f64),
}

static DEVICES: Mutex<Option<HashMap<usize, Freeze>>> = Mutex::new(None);
static INPUT: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
static CLOSED_AT: AtomicU64 = AtomicU64::new(0);
static WAS_OPEN: AtomicBool = AtomicBool::new(false);

static FREELOOK: AtomicBool = AtomicBool::new(false);
static WHEEL_CAPTURE: AtomicBool = AtomicBool::new(false);
static WHEEL_TAKEN: AtomicI64 = AtomicI64::new(0);
static MENU_WHEEL: AtomicI64 = AtomicI64::new(0);
static LOOKED: (AtomicI64, AtomicI64) = (AtomicI64::new(0), AtomicI64::new(0));
/// Sensibilidad en milésimas.
static SCALE: AtomicU32 = AtomicU32::new(1000);

static MOUSE_REAL: Original = Original::new();
/// Teclado: [0] la clase del ratón, [1] la de las lecturas de teclado si es otra.
static COUNT_REAL: [Original; 2] = [Original::new(), Original::new()];
static KEYS_REAL: [Original; 2] = [Original::new(), Original::new()];

/// Teclas que LeX mantiene pulsadas por ti (código virtual y de barrido).
static HELD: Mutex<Vec<(u8, u32)>> = Mutex::new(Vec::new());
static HELD_ANY: AtomicBool = AtomicBool::new(false);
/// Tecla con la que se cerró el menú: el juego no la ve hasta que se suelta.
static MUTED: AtomicU32 = AtomicU32::new(0);
/// Cuántas veces mira el juego el ratón, las teclas y pide lecturas (pruebas).
pub static READS: [AtomicU32; 3] = [const { AtomicU32::new(0) }; 3];
/// Ratón simulado para pruebas.
pub static FAKE_BUTTONS: AtomicU32 = AtomicU32::new(0);
pub static FAKE_MOVE: (AtomicI64, AtomicI64, AtomicI64) = (AtomicI64::new(0), AtomicI64::new(0), AtomicI64::new(0));

pub fn ready() -> bool {
    MOUSE_REAL.is_set()
}
pub fn set_freelook(on: bool) {
    if on && !FREELOOK.load(Ordering::Relaxed) {
        LOOKED.0.store(0, Ordering::Relaxed);
        LOOKED.1.store(0, Ordering::Relaxed);
    }
    FREELOOK.store(on, Ordering::Relaxed);
}
pub fn set_sensitivity(scale: f32) {
    SCALE.store((scale.clamp(0.01, 1.0) * 1000.0) as u32, Ordering::Relaxed);
}
pub fn capture_wheel(on: bool) {
    if on && !WHEEL_CAPTURE.load(Ordering::Relaxed) {
        WHEEL_TAKEN.store(0, Ordering::Relaxed);
    }
    WHEEL_CAPTURE.store(on, Ordering::Relaxed);
}
pub fn take_wheel() -> i64 {
    WHEEL_TAKEN.swap(0, Ordering::Relaxed)
}
/// Rueda girada con el menú abierto.
pub fn take_menu_wheel() -> i64 {
    MENU_WHEEL.swap(0, Ordering::Relaxed)
}
pub fn mute(code: u8, on: bool) {
    MUTED.store(if on { code.into() } else { 0 }, Ordering::Release);
}
pub fn is_muted(code: u32) -> bool {
    code != 0 && MUTED.load(Ordering::Acquire) == code
}
/// Mantiene o suelta una tecla para el juego.
pub fn hold(code: u8, on: bool) {
    let scan = unsafe { windows::Win32::UI::Input::KeyboardAndMouse::MapVirtualKeyW(code.into(), windows::Win32::UI::Input::KeyboardAndMouse::MAPVK_VK_TO_VSC) };
    let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
    held.retain(|k| k.0 != code);
    if on {
        held.push((code, scan));
        // De verdad llegaría también a la ventana.
        super::window::typed(code.into(), !menu_open());
    }
    HELD_ANY.store(!held.is_empty(), Ordering::Release);
}

/// Tecla o botón mantenido por las órdenes de prueba, como lo diría Windows.
pub fn simulated(key: u8) -> u16 {
    let buttons = FAKE_BUTTONS.load(Ordering::Relaxed);
    let down = match key {
        0x01 => buttons & 1 != 0,
        0x02 => buttons & 2 != 0,
        k => HELD_ANY.load(Ordering::Acquire) && HELD.lock().is_ok_and(|h| h.iter().any(|x| x.0 == k)),
    };
    if down { 0x8000 } else { 0 }
}

unsafe fn method<F: Copy>(object: *mut c_void, index: usize) -> F {
    unsafe { std::mem::transmute_copy(&*vtable::of(object).add(index)) }
}
unsafe fn release(object: *mut c_void) {
    unsafe { method::<ReleaseFn>(object, 2)(object) };
}

/// Lectura que el juego no debe ver: con el menú abierto o tomada antes de
/// cerrarlo. Así Esc no cierra también el menú del juego.
unsafe fn blocked(reading: *mut c_void) -> bool {
    unsafe {
        let open = menu_open();
        if WAS_OPEN.swap(open, Ordering::AcqRel) && !open {
            let input = INPUT.load(Ordering::Acquire);
            if !input.is_null() {
                CLOSED_AT.store(method::<TimeFn>(input, NOW)(input), Ordering::Release);
            }
        }
        open || method::<TimeFn>(reading, TIME)(reading) <= CLOSED_AT.load(Ordering::Acquire)
    }
}

unsafe extern "system" fn mouse_state(this: *mut c_void, out: *mut Mouse) -> bool {
    unsafe {
        let ok = MOUSE_REAL.get::<MouseFn>()(this, out);
        READS[0].fetch_add(1, Ordering::Relaxed);
        if !ok || out.is_null() {
            return ok;
        }
        let mut device: *mut c_void = std::ptr::null_mut();
        method::<unsafe extern "system" fn(*mut c_void, *mut *mut c_void)>(this, DEVICE)(this, &mut device);
        if !device.is_null() {
            release(device);
        }
        let stale = blocked(this);
        crate::log::guard("ratón", || {
            filter(&mut *out, device as usize, stale);
            // Antes de que el juego se ponga a dibujar.
            crate::game::world::glance();
        });
        ok
    }
}

fn filter(state: &mut Mouse, device: usize, stale: bool) {
    let mut real = *state;
    let mut devices = DEVICES.lock().unwrap_or_else(|e| e.into_inner());
    let f = devices.get_or_insert_default().entry(device).or_default();
    if background() {
        // Lo que se mueve o se pulsa en otra ventana no es para el juego.
        real = Mouse { buttons: 0, ..*f.away.get_or_insert(real) };
    } else if let Some(a) = f.away.take() {
        (f.x, f.y) = (f.x + real.x - a.x, f.y + real.y - a.y);
        (f.wheel_x, f.wheel_y) = (f.wheel_x + real.wheel_x - a.wheel_x, f.wheel_y + real.wheel_y - a.wheel_y);
        f.last = None;
    }
    real.x += FAKE_MOVE.0.load(Ordering::Relaxed);
    real.y += FAKE_MOVE.1.load(Ordering::Relaxed);
    real.wheel_y += FAKE_MOVE.2.load(Ordering::Relaxed);
    let (lx, ly, lw) = f.last.unwrap_or((real.x, real.y, real.wheel_y));
    let (dx, dy, dw) = (real.x - lx, real.y - ly, real.wheel_y - lw);
    f.last = Some((real.x, real.y, real.wheel_y));

    if menu_open() {
        MENU_WHEEL.fetch_add(dw, Ordering::Relaxed);
        let at = *f.held.get_or_insert(Mouse { x: real.x - f.x, y: real.y - f.y, wheel_x: real.wheel_x - f.wheel_x, wheel_y: real.wheel_y - f.wheel_y, ..real });
        (f.x, f.y) = (real.x - at.x, real.y - at.y);
        (f.wheel_x, f.wheel_y) = (real.wheel_x - at.wheel_x, real.wheel_y - at.wheel_y);
        *state = Mouse { buttons: 0, ..at };
        return;
    }
    f.held = None;
    if FREELOOK.load(Ordering::Relaxed) {
        if f.look.is_none() {
            f.look = Some((real.x, real.y));
        }
        LOOKED.0.fetch_add(dx, Ordering::Relaxed);
        LOOKED.1.fetch_add(dy, Ordering::Relaxed);
    } else if let Some((x, y)) = f.look.take() {
        // Lo girado se resta de una vez: vuelves a apuntar donde estabas.
        f.x += real.x - x;
        f.y += real.y - y;
    }
    let scale = f64::from(SCALE.load(Ordering::Relaxed)) / 1000.0;
    if scale < 0.999 && f.look.is_none() {
        // Los restos se guardan para no perder precisión al ir despacio.
        let cut = (dx as f64 * (1.0 - scale) + f.rest.0, dy as f64 * (1.0 - scale) + f.rest.1);
        let whole = (cut.0.trunc(), cut.1.trunc());
        f.rest = (cut.0 - whole.0, cut.1 - whole.1);
        f.x += whole.0 as i64;
        f.y += whole.1 as i64;
    }
    if WHEEL_CAPTURE.load(Ordering::Relaxed) && dw != 0 {
        f.wheel_y += dw;
        WHEEL_TAKEN.fetch_add(dw, Ordering::Relaxed);
    }
    state.buttons = if stale { 0 } else { real.buttons | FAKE_BUTTONS.load(Ordering::Relaxed) };
    state.x = real.x - f.x;
    state.y = real.y - f.y;
    state.wheel_x = real.wheel_x - f.wheel_x;
    state.wheel_y = real.wheel_y - f.wheel_y;
}

unsafe fn is_keyboard(reading: *mut c_void) -> bool {
    unsafe { method::<CountFn>(reading, KIND)(reading) & KEYBOARD != 0 }
}

unsafe fn count<const N: usize>(this: *mut c_void) -> u32 {
    unsafe {
        READS[1].fetch_add(1, Ordering::Relaxed);
        if blocked(this) {
            return 0;
        }
        if MUTED.load(Ordering::Acquire) != 0 && is_keyboard(this) {
            let mut all = [Key { scan: 0, point: 0, code: 0, dead: false }; 64];
            return keys::<N>(this, 64, all.as_mut_ptr());
        }
        let extra = if HELD_ANY.load(Ordering::Acquire) && is_keyboard(this) { HELD.lock().map_or(0, |h| h.len() as u32) } else { 0 };
        if background() && is_keyboard(this) { extra } else { COUNT_REAL[N].get::<CountFn>()(this) + extra }
    }
}

unsafe fn keys<const N: usize>(this: *mut c_void, room: u32, out: *mut Key) -> u32 {
    unsafe {
        if blocked(this) {
            return 0;
        }
        let mut n = if background() && is_keyboard(this) { 0 } else { KEYS_REAL[N].get::<KeysFn>()(this, room, out) };
        let muted = MUTED.load(Ordering::Acquire) as u8;
        if muted != 0 && !out.is_null() && is_keyboard(this) {
            let all = std::slice::from_raw_parts_mut(out, n.min(room) as usize);
            let mut kept = 0;
            for i in 0..all.len() {
                if all[i].code != muted {
                    all[kept] = all[i];
                    kept += 1;
                }
            }
            n = kept as u32;
        }
        if HELD_ANY.load(Ordering::Acquire)
            && !out.is_null()
            && is_keyboard(this)
            && let Ok(held) = HELD.lock()
        {
            for (code, scan) in held.iter() {
                let already = (0..n as usize).any(|i| (*out.add(i)).code == *code);
                if n < room && !already {
                    *out.add(n as usize) = Key { scan: *scan, point: 0, code: *code, dead: false };
                    n += 1;
                }
            }
        }
        n
    }
}

unsafe extern "system" fn count0(this: *mut c_void) -> u32 {
    unsafe { count::<0>(this) }
}
unsafe extern "system" fn count1(this: *mut c_void) -> u32 {
    unsafe { count::<1>(this) }
}
unsafe extern "system" fn keys0(this: *mut c_void, room: u32, out: *mut Key) -> u32 {
    unsafe { keys::<0>(this, room, out) }
}
unsafe extern "system" fn keys1(this: *mut c_void, room: u32, out: *mut Key) -> u32 {
    unsafe { keys::<1>(this, room, out) }
}

#[cfg(feature = "dev")]
pub fn describe() -> String {
    let devices = DEVICES.lock().unwrap_or_else(|e| e.into_inner());
    let each: Vec<String> = devices.iter().flatten().map(|(d, f)| format!("{d:x}: quitado {} {} mirando {:?} último {:?}", f.x, f.y, f.look, f.last)).collect();
    format!("libre {FREELOOK:?} rueda {WHEEL_CAPTURE:?} mantenidas {:?} fingido {FAKE_MOVE:?}; {each:?}", HELD.lock().map(|h| h.clone()))
}
#[cfg(feature = "dev")]
static CURRENT_REAL: Original = Original::new();
#[cfg(feature = "dev")]
pub static RESULTS: Mutex<[(u32, i32, u64); 2]> = Mutex::new([(0, 0, 0); 2]);
#[cfg(feature = "dev")]
unsafe extern "system" fn watched(this: *mut c_void, kind: u32, device: *mut c_void, out: *mut *mut c_void) -> HRESULT {
    unsafe {
        let r = CURRENT_REAL.get::<CurrentFn>()(this, kind, device, out);
        READS[2].fetch_add(1, Ordering::Relaxed);
        let time = if r.is_ok() && !(*out).is_null() { method::<TimeFn>(*out, TIME)(*out) } else { 0 };
        RESULTS.lock().unwrap_or_else(|e| e.into_inner())[usize::from(kind & KEYBOARD != 0)] = (kind, r.0, time);
        r
    }
}

unsafe fn current(input: *mut c_void, kind: u32) -> Option<*mut c_void> {
    unsafe {
        let mut reading = std::ptr::null_mut();
        let ok = method::<CurrentFn>(input, CURRENT)(input, kind, std::ptr::null_mut(), &mut reading);
        (ok.is_ok() && !reading.is_null()).then_some(reading)
    }
}

/// Espera a que el juego cargue GameInput y a que haya lecturas que enganchar.
pub fn start() {
    std::thread::spawn(|| {
        let mut input: *mut c_void = std::ptr::null_mut();
        let mut mouse_table: *mut *const () = std::ptr::null_mut();
        for _ in 0..4000 {
            std::thread::sleep(Duration::from_millis(250));
            unsafe {
                if input.is_null() {
                    let Some(init) = GetModuleHandleW(w!("GameInputRedist.dll")).ok().and_then(|m| GetProcAddress(m, s!("GameInputInitialize"))) else { continue };
                    let init: unsafe extern "system" fn(*const GUID, *mut *mut c_void) -> HRESULT = std::mem::transmute(init);
                    if init(&GAME_INPUT_V2, &mut input).is_err() || input.is_null() {
                        input = std::ptr::null_mut();
                        continue;
                    }
                    INPUT.store(input, Ordering::Release);
                    #[cfg(feature = "dev")]
                    vtable::replace(vtable::of(input), CURRENT, watched as *const (), &CURRENT_REAL);
                }
                if mouse_table.is_null()
                    && let Some(reading) = current(input, MOUSE)
                {
                    let table = vtable::of(reading);
                    let mut probe = Mouse::default();
                    if method::<MouseFn>(reading, MOUSE_STATE)(reading, &mut probe) {
                        vtable::replace(table, KEY_COUNT, count0 as *const (), &COUNT_REAL[0]);
                        vtable::replace(table, KEY_STATE, keys0 as *const (), &KEYS_REAL[0]);
                        vtable::replace(table, MOUSE_STATE, mouse_state as *const (), &MOUSE_REAL);
                        mouse_table = table;
                        info!("GameInput: ratón listo");
                    }
                    release(reading);
                }
                if !mouse_table.is_null()
                    && let Some(reading) = current(input, KEYBOARD)
                {
                    let table = vtable::of(reading);
                    if table != mouse_table {
                        vtable::replace(table, KEY_COUNT, count1 as *const (), &COUNT_REAL[1]);
                        vtable::replace(table, KEY_STATE, keys1 as *const (), &KEYS_REAL[1]);
                    }
                    info!("GameInput: teclado listo{}", if table == mouse_table { "" } else { " (clase propia)" });
                    release(reading);
                    return;
                }
            }
        }
        warning!("GameInput no disponible");
    });
}
