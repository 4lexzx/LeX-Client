//! El cursor mientras el menú está abierto.
//!
//! El juego esconde el cursor para jugar y LeX necesita enseñarlo en el menú.
//! Para que ninguno estropee lo del otro, mientras el menú está abierto las
//! órdenes del juego sobre el cursor se apuntan sin ejecutarse, y al cerrarlo
//! se deja exactamente como el juego lo quería.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicIsize, AtomicU8, Ordering};

use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
use windows::Win32::UI::Input::{HRAWINPUT, RAW_INPUT_DATA_COMMAND_FLAGS, RAWINPUT, RAWINPUTHEADER, RID_INPUT, RIM_TYPEKEYBOARD, RIM_TYPEMOUSE};
use windows::Win32::UI::WindowsAndMessaging::{CURSOR_SHOWING, CURSORINFO, GUITHREADINFO, GetClipCursor, GetCursor, GetCursorInfo, GetGUIThreadInfo, HCURSOR, IDC_ARROW, LoadCursorW, PostMessageW, WM_APP};
use windows::core::{BOOL, PCSTR, s, w};

use crate::hook::{Original, inline};
use crate::warning;

/// Mensaje a la ventana del juego: aplicar el cambio de cursor en su hilo, que
/// es el único que puede enseñarlo o esconderlo.
pub const WM_LEX_CURSOR: u32 = WM_APP + 0x2C58;

static MENU: AtomicBool = AtomicBool::new(false);
/// Ya se aplicó en el hilo de la ventana.
static SHOWN: AtomicBool = AtomicBool::new(false);
static CURSOR: AtomicIsize = AtomicIsize::new(0);
/// Diferencia de llamadas a ShowCursor que el juego hizo con el menú abierto.
static ASKED: AtomicI32 = AtomicI32::new(0);
static ADDED: AtomicI32 = AtomicI32::new(0);
static COUNT: AtomicI32 = AtomicI32::new(0);
static CLIP: Mutex<Option<RECT>> = Mutex::new(None);
static FROZEN: Mutex<POINT> = Mutex::new(POINT { x: 0, y: 0 });
/// Lo último que pidió el juego sobre el cursor: 0 aún nada, 1 verlo, 2 esconderlo.
static WANTED: AtomicU8 = AtomicU8::new(0);

/// Pruebas en segundo plano: el juego cree que tiene el foco, pero el cursor de
/// verdad sigue siendo de quien esté usando el equipo.
pub static BACKGROUND: AtomicBool = AtomicBool::new(false);
/// Posición del cursor que ve el juego en segundo plano (pantalla).
pub static BACKGROUND_AT: Mutex<POINT> = Mutex::new(POINT { x: 0, y: 0 });

pub fn background() -> bool {
    // Si se ha cargado otro LeX más nuevo, manda el suyo.
    BACKGROUND.load(Ordering::Relaxed) && crate::active() && !in_front()
}

/// La ventana del juego está delante de verdad, diga lo que diga el modo de pruebas.
fn in_front() -> bool {
    let mut info = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
    unsafe { GetGUIThreadInfo(0, &mut info) }.is_ok() && info.hwndActive == super::window::window()
}

static SHOW_CURSOR: Original = Original::new();
static SET_CURSOR: Original = Original::new();
static CLIP_CURSOR: Original = Original::new();
static SET_POS: Original = Original::new();
static GET_POS: Original = Original::new();
static RAW: Original = Original::new();

type Show = unsafe extern "system" fn(BOOL) -> i32;
type Set = unsafe extern "system" fn(HCURSOR) -> HCURSOR;
type Clip = unsafe extern "system" fn(*const RECT) -> BOOL;
type SetPos = unsafe extern "system" fn(i32, i32) -> BOOL;
type GetPos = unsafe extern "system" fn(*mut POINT) -> BOOL;
type GetRaw = unsafe extern "system" fn(HRAWINPUT, RAW_INPUT_DATA_COMMAND_FLAGS, *mut core::ffi::c_void, *mut u32, u32) -> u32;

fn locked<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn menu_open() -> bool {
    MENU.load(Ordering::Acquire)
}

unsafe extern "system" fn show_cursor(on: BOOL) -> i32 {
    unsafe {
        if menu_open() {
            let asked = ASKED.fetch_add(if on.as_bool() { 1 } else { -1 }, Ordering::AcqRel) + if on.as_bool() { 1 } else { -1 };
            return COUNT.load(Ordering::Relaxed) + asked;
        }
        let count = SHOW_CURSOR.get::<Show>()(on);
        WANTED.store(if count < 0 { 2 } else { 1 }, Ordering::Relaxed);
        count
    }
}

unsafe extern "system" fn set_cursor(cursor: HCURSOR) -> HCURSOR {
    unsafe {
        if menu_open() {
            return HCURSOR(CURSOR.swap(cursor.0 as isize, Ordering::AcqRel) as *mut _);
        }
        WANTED.store(if cursor.is_invalid() { 2 } else { 1 }, Ordering::Relaxed);
        SET_CURSOR.get::<Set>()(cursor)
    }
}

unsafe extern "system" fn clip_cursor(rect: *const RECT) -> BOOL {
    unsafe {
        if menu_open() {
            *locked(&CLIP) = rect.as_ref().copied();
            return true.into();
        }
        if background() {
            return true.into();
        }
        CLIP_CURSOR.get::<Clip>()(rect)
    }
}

unsafe extern "system" fn set_pos(x: i32, y: i32) -> BOOL {
    if background() {
        *locked(&BACKGROUND_AT) = POINT { x, y };
        return true.into();
    }
    if menu_open() { true.into() } else { unsafe { SET_POS.get::<SetPos>()(x, y) } }
}

/// Con el menú abierto el juego cree que el cursor no se mueve.
unsafe extern "system" fn get_pos(point: *mut POINT) -> BOOL {
    unsafe {
        if menu_open() && !point.is_null() {
            *point = *locked(&FROZEN);
            return true.into();
        }
        if background() && !point.is_null() {
            *point = *locked(&BACKGROUND_AT);
            return true.into();
        }
        GET_POS.get::<GetPos>()(point)
    }
}

unsafe extern "system" fn raw_input(input: HRAWINPUT, command: RAW_INPUT_DATA_COMMAND_FLAGS, data: *mut core::ffi::c_void, size: *mut u32, header: u32) -> u32 {
    unsafe {
        let result = RAW.get::<GetRaw>()(input, command, data, size, header);
        if menu_open() && !data.is_null() && command == RID_INPUT && result != u32::MAX && result as usize >= size_of::<RAWINPUTHEADER>() {
            // Cabecera intacta, movimiento y teclas a cero.
            let raw = &mut *data.cast::<RAWINPUT>();
            if raw.header.dwType == RIM_TYPEMOUSE.0 {
                raw.data.mouse = Default::default();
            } else if raw.header.dwType == RIM_TYPEKEYBOARD.0 {
                raw.data.keyboard = Default::default();
            }
        }
        result
    }
}

pub fn install() -> bool {
    let hook = |name: PCSTR, detour: *const (), original: &Original| unsafe {
        let Some(f) = GetModuleHandleW(w!("user32.dll")).ok().and_then(|m| GetProcAddress(m, name)) else { return false };
        let done = inline::install(f as *const u8, detour, original);
        if let Err(e) = &done {
            warning!("cursor: {} {e:?}", name.to_string().unwrap_or_default());
        }
        done.is_ok()
    };
    [
        hook(s!("ShowCursor"), show_cursor as *const (), &SHOW_CURSOR),
        hook(s!("SetCursor"), set_cursor as *const (), &SET_CURSOR),
        hook(s!("ClipCursor"), clip_cursor as *const (), &CLIP_CURSOR),
        hook(s!("SetCursorPos"), set_pos as *const (), &SET_POS),
        hook(s!("GetCursorPos"), get_pos as *const (), &GET_POS),
        hook(s!("GetRawInputData"), raw_input as *const (), &RAW),
    ]
    .iter()
    .all(|ok| *ok)
}

/// Posición real, también con el menú abierto.
pub fn position() -> POINT {
    let mut p = POINT::default();
    unsafe {
        if GET_POS.is_set() {
            let _ = GET_POS.get::<GetPos>()(&mut p);
        } else {
            let _ = windows::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut p);
        }
    }
    p
}

/// El juego quiere el cursor escondido, o sea, se está jugando.
pub fn game_hides_it() -> bool {
    match WANTED.load(Ordering::Relaxed) {
        _ if menu_open() || SHOWN.load(Ordering::Acquire) => {}
        0 => {}
        w if background() => return w == 2,
        _ => {}
    }
    if menu_open() || SHOWN.load(Ordering::Acquire) {
        return CURSOR.load(Ordering::Relaxed) == 0 || COUNT.load(Ordering::Relaxed) + ASKED.load(Ordering::Relaxed) < 0;
    }
    let mut info = CURSORINFO { cbSize: size_of::<CURSORINFO>() as u32, ..Default::default() };
    unsafe { GetCursorInfo(&mut info) }.is_ok() && (info.flags.0 & CURSOR_SHOWING.0 == 0 || info.hCursor.is_invalid())
}

/// Abre o cierra el menú para el juego. El cursor cambia en el hilo de la ventana.
pub fn set_menu(window: HWND, open: bool) {
    if menu_open() == open {
        return;
    }
    if open {
        *locked(&FROZEN) = position();
        let mut clip = RECT::default();
        *locked(&CLIP) = unsafe { GetClipCursor(&mut clip) }.is_ok().then_some(clip);
    }
    MENU.store(open, Ordering::Release);
    unsafe { _ = PostMessageW(Some(window), WM_LEX_CURSOR, WPARAM(open.into()), LPARAM(0)) };
}

/// En el hilo de la ventana: enseña la flecha o deja el cursor como estaba.
pub fn apply(open: bool) {
    unsafe {
        if !SHOW_CURSOR.is_set() || !SET_CURSOR.is_set() || !CLIP_CURSOR.is_set() {
            return;
        }
        let (show, set, clip): (Show, Set, Clip) = (SHOW_CURSOR.get(), SET_CURSOR.get(), CLIP_CURSOR.get());
        if open && !SHOWN.swap(true, Ordering::AcqRel) {
            ASKED.store(0, Ordering::Relaxed);
            CURSOR.store(GetCursor().0 as isize, Ordering::Relaxed);
            // Se sube el contador hasta que se vea, apuntando cuánto.
            let mut count = show(true.into());
            let mut added = 1;
            COUNT.store(count - 1, Ordering::Relaxed);
            while count < 0 && added < 64 {
                count = show(true.into());
                added += 1;
            }
            ADDED.store(added, Ordering::Relaxed);
            let _ = ReleaseCapture();
            let _ = clip(std::ptr::null());
            arrow();
        } else if !open && SHOWN.swap(false, Ordering::AcqRel) {
            let asked = ASKED.swap(0, Ordering::AcqRel);
            let hidden = CURSOR.load(Ordering::Relaxed) == 0 || COUNT.load(Ordering::Relaxed) + asked < 0;
            WANTED.store(if hidden { 2 } else { 1 }, Ordering::Relaxed);
            let mut change = asked - ADDED.swap(0, Ordering::AcqRel);
            while change != 0 {
                show((change > 0).into());
                change -= change.signum();
            }
            let p = *locked(&FROZEN);
            let _ = SET_POS.get::<SetPos>()(p.x, p.y);
            set(HCURSOR(CURSOR.load(Ordering::Relaxed) as *mut _));
            let rect = *locked(&CLIP);
            let _ = clip(rect.as_ref().map_or(std::ptr::null(), |r| r));
        }
    }
}

/// Flecha normal de Windows: la mueve la tarjeta gráfica, sin retraso.
pub fn arrow() {
    unsafe {
        if let Ok(c) = LoadCursorW(None, IDC_ARROW)
            && SET_CURSOR.is_set()
        {
            SET_CURSOR.get::<Set>()(c);
        }
    }
}
