//! La ventana del juego: con el menú abierto, el teclado y el ratón son de LeX.

use std::sync::Mutex;
use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};

use egui::{Event, Key, Modifiers, MouseWheelUnit, PointerButton, Pos2, Vec2};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use super::cursor::{self, WM_LEX_CURSOR, menu_open};
use crate::hook::Original;

static ORIGINAL: Original = Original::new();
static WINDOW: AtomicIsize = AtomicIsize::new(0);
static EVENTS: Mutex<Vec<Event>> = Mutex::new(Vec::new());
/// Clics de la partida (`true`: el derecho) con su hora. Cada pulsación es un
/// mensaje, aunque entre dos fotogramas haya varias: así no se pierde ninguna.
static CLICKS: Mutex<Vec<(bool, f64)>> = Mutex::new(Vec::new());
/// Tecla que se está asignando a un módulo: la próxima pulsación va aquí.
static LAST_KEY: AtomicU32 = AtomicU32::new(0);

/// Mensaje a la ventana del juego: avisar de las opciones cambiadas en su hilo,
/// que es el principal, y entre un fotograma y otro.
const WM_LEX_OPTIONS: u32 = WM_APP + 0x2C59;

pub fn call_announce() {
    let to = window();
    if !to.is_invalid() {
        _ = unsafe { PostMessageW(Some(to), WM_LEX_OPTIONS, WPARAM(0), LPARAM(0)) };
    }
}

pub fn window() -> HWND {
    HWND(WINDOW.load(Ordering::Acquire) as *mut _)
}

pub fn take_events() -> Vec<Event> {
    std::mem::take(&mut *EVENTS.lock().unwrap_or_else(|e| e.into_inner()))
}
pub fn push(e: Event) {
    let mut all = EVENTS.lock().unwrap_or_else(|e| e.into_inner());
    if all.len() < 4096 {
        all.push(e);
    }
}
/// Una tecla, o un botón de más del ratón, que ha recibido la ventana del juego.
#[derive(Clone, Copy)]
pub struct Typed {
    pub key: u8,
    /// La ha visto también el juego: no estaba el menú de LeX delante.
    pub game: bool,
}
/// Las pulsadas desde la última vez.
static TYPED: Mutex<Vec<Typed>> = Mutex::new(Vec::new());
pub fn take_typed() -> Vec<Typed> {
    std::mem::take(&mut *TYPED.lock().unwrap_or_else(|e| e.into_inner()))
}
pub fn typed(key: u32, game: bool) {
    let mut all = TYPED.lock().unwrap_or_else(|e| e.into_inner());
    if all.len() < 64 {
        all.push(Typed { key: key as u8, game });
    }
}
/// Mayús, Ctrl y Alt cuentan como la de su lado y como la de cualquiera.
fn typed_with_side(key: u32, l: LPARAM, game: bool) {
    let side = exact(key, l);
    typed(key, game);
    if side != key {
        typed(side, game);
    }
}
/// El código del botón lateral de un mensaje.
fn side_button(w: WPARAM) -> u32 {
    u32::from(VK_XBUTTON1.0) + ((w.0 >> 16 & 3) as u32).saturating_sub(1)
}
pub fn take_clicks() -> Vec<(bool, f64)> {
    std::mem::take(&mut *CLICKS.lock().unwrap_or_else(|e| e.into_inner()))
}
pub fn click(right: bool) {
    // La hora en que se pulsó, no en la que el juego atiende el mensaje.
    let late = unsafe { GetTickCount().wrapping_sub(GetMessageTime() as u32) };
    let mut all = CLICKS.lock().unwrap_or_else(|e| e.into_inner());
    if all.len() < 4096 {
        all.push((right, crate::now() - if late < 1000 { f64::from(late) / 1000.0 } else { 0.0 }));
    }
}
/// Código virtual de la última tecla pulsada en el menú (con izquierda y derecha).
pub fn take_key() -> u8 {
    LAST_KEY.swap(0, Ordering::Relaxed) as u8
}

/// Pulsa y suelta una tecla para el juego, y solo para él.
pub fn press(code: u8) {
    let scan = unsafe { MapVirtualKeyW(code.into(), MAPVK_VK_TO_VSC) } as isize;
    for (message, more) in [(WM_KEYDOWN, 1), (WM_KEYUP, 1 | 0xC000_0000u32 as isize)] {
        _ = unsafe { PostMessageW(Some(window()), message, WPARAM(code.into()), LPARAM(scan << 16 | more)) };
    }
}

pub fn attach(window: HWND) {
    if WINDOW.load(Ordering::Acquire) == window.0 as isize {
        return;
    }
    unsafe {
        let old = SetWindowLongPtrW(window, GWLP_WNDPROC, proc as *const () as isize);
        if old != 0 {
            ORIGINAL.set(old as *const ());
            WINDOW.store(window.0 as isize, Ordering::Release);
        }
    }
}

fn modifiers() -> Modifiers {
    let down = |k: VIRTUAL_KEY| unsafe { GetKeyState(k.0.into()) } < 0;
    let ctrl = down(VK_CONTROL);
    Modifiers { alt: down(VK_MENU), ctrl, shift: down(VK_SHIFT), mac_cmd: false, command: ctrl }
}

/// Distingue izquierda y derecha, que Windows junta en un solo código.
fn exact(key: u32, l: LPARAM) -> u32 {
    let scan = (l.0 >> 16) & 0xFF;
    let extended = l.0 & (1 << 24) != 0;
    match VIRTUAL_KEY(key as u16) {
        VK_SHIFT => if scan == 0x36 { VK_RSHIFT.0 } else { VK_LSHIFT.0 }.into(),
        VK_CONTROL => if extended { VK_RCONTROL.0 } else { VK_LCONTROL.0 }.into(),
        VK_MENU => if extended { VK_RMENU.0 } else { VK_LMENU.0 }.into(),
        _ => key,
    }
}

fn translate(key: u32) -> Option<Key> {
    Some(match VIRTUAL_KEY(key as u16) {
        VK_LEFT => Key::ArrowLeft,
        VK_RIGHT => Key::ArrowRight,
        VK_UP => Key::ArrowUp,
        VK_DOWN => Key::ArrowDown,
        VK_ESCAPE => Key::Escape,
        VK_TAB => Key::Tab,
        VK_BACK => Key::Backspace,
        VK_RETURN => Key::Enter,
        VK_SPACE => Key::Space,
        VK_INSERT => Key::Insert,
        VK_DELETE => Key::Delete,
        VK_HOME => Key::Home,
        VK_END => Key::End,
        VK_PRIOR => Key::PageUp,
        VK_NEXT => Key::PageDown,
        VIRTUAL_KEY(k @ 0x41..=0x5A) => Key::from_name(&char::from(k as u8).to_string())?,
        VIRTUAL_KEY(k @ 0x30..=0x39) => Key::from_name(&char::from(k as u8).to_string())?,
        _ => return None,
    })
}

fn point(l: LPARAM) -> Pos2 {
    Pos2::new(f32::from(l.0 as i16), f32::from((l.0 >> 16) as i16))
}

/// Devuelve `true` si el mensaje era para el menú y el juego no debe verlo.
fn menu_message(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> bool {
    let button = |button, pressed| push(Event::PointerButton { pos: point(l), button, pressed, modifiers: modifiers() });
    match message {
        WM_MOUSEMOVE => push(Event::PointerMoved(point(l))),
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
            // Con la captura, arrastrar fuera de la ventana no se queda a medias.
            unsafe { SetCapture(window) };
            button(PointerButton::Primary, true);
        }
        WM_LBUTTONUP => {
            let _ = unsafe { ReleaseCapture() };
            button(PointerButton::Primary, false);
        }
        WM_RBUTTONDOWN | WM_RBUTTONDBLCLK => button(PointerButton::Secondary, true),
        WM_RBUTTONUP => button(PointerButton::Secondary, false),
        WM_MBUTTONDOWN => {
            LAST_KEY.store(VK_MBUTTON.0.into(), Ordering::Relaxed);
            typed(VK_MBUTTON.0.into(), false);
            button(PointerButton::Middle, true);
        }
        WM_MBUTTONUP => button(PointerButton::Middle, false),
        // Los botones laterales también sirven de atajo.
        WM_XBUTTONDOWN => {
            LAST_KEY.store(side_button(w), Ordering::Relaxed);
            typed(side_button(w), false);
        }
        WM_XBUTTONUP => {}
        WM_MOUSEWHEEL => push(Event::MouseWheel { unit: MouseWheelUnit::Line, delta: Vec2::new(0.0, f32::from((w.0 >> 16) as i16) / 120.0), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers: modifiers() }),
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            let key = w.0 as u32;
            // Alt+F4 sigue cerrando el juego.
            if message == WM_SYSKEYDOWN && key == u32::from(VK_F4.0) {
                return false;
            }
            if l.0 & (1 << 30) == 0 {
                LAST_KEY.store(exact(key, l), Ordering::Relaxed);
                typed_with_side(key, l, false);
            }
            let m = modifiers();
            if m.ctrl && !m.alt {
                match key {
                    0x43 => push(Event::Copy),
                    0x58 => push(Event::Cut),
                    0x56 => push(Event::Paste(super::clipboard())),
                    _ => {}
                }
            }
            if let Some(key) = translate(key) {
                push(Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: m });
            }
        }
        WM_CHAR => {
            if let Some(c) = char::from_u32(w.0 as u32).filter(|c| !c.is_control()) {
                push(Event::Text(c.to_string()));
            }
        }
        WM_SYSCHAR | WM_INPUT => {}
        _ => return false,
    }
    true
}

unsafe extern "system" fn proc(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if message == WM_LEX_CURSOR {
            crate::log::guard("cursor", || cursor::apply(w.0 != 0));
            return LRESULT(0);
        }
        if message == WM_LEX_OPTIONS {
            crate::log::guard("opciones", crate::game::options::announce);
            return LRESULT(0);
        }
        // En las pruebas de fondo el juego no se entera de que pierde el foco.
        #[cfg(feature = "dev")]
        if cursor::BACKGROUND.load(Ordering::Relaxed) && crate::active() && (message == WM_KILLFOCUS || (matches!(message, WM_ACTIVATE | WM_ACTIVATEAPP) && w.0 & 0xFFFF == 0)) {
            return LRESULT(0);
        }
        if menu_open() && crate::active() {
            if message == WM_SETCURSOR && l.0 as u16 == HTCLIENT as u16 {
                cursor::arrow();
                return LRESULT(1);
            }
            if message == WM_KEYUP || message == WM_SYSKEYUP {
                // El juego también lo recibe: una tecla no se le queda pulsada.
                if let Some(key) = translate(w.0 as u32) {
                    push(Event::Key { key, physical_key: None, pressed: false, repeat: false, modifiers: modifiers() });
                }
            } else if message == WM_KILLFOCUS {
                push(Event::PointerGone);
            } else if crate::log::guard("ventana", || menu_message(window, message, w, l)).unwrap_or(false) {
                return DefWindowProcW(window, if message == WM_INPUT { WM_INPUT } else { WM_NULL }, w, l);
            }
        }
        match message {
            WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => click(false),
            WM_RBUTTONDOWN | WM_RBUTTONDBLCLK => click(true),
            // Sin contar las repeticiones de mantenerla.
            WM_KEYDOWN | WM_SYSKEYDOWN if l.0 & (1 << 30) == 0 => typed_with_side(w.0 as u32, l, true),
            WM_CLOSE | WM_DESTROY | WM_ENDSESSION => crate::careful::leave(),
            WM_MBUTTONDOWN | WM_MBUTTONDBLCLK => typed(VK_MBUTTON.0.into(), true),
            WM_XBUTTONDOWN | WM_XBUTTONDBLCLK => typed(side_button(w), true),
            _ => {}
        }
        if message == WM_KEYDOWN && super::gameinput::is_muted(w.0 as u32) {
            return LRESULT(0);
        }
        CallWindowProcW(Some(ORIGINAL.get::<unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT>()), window, message, w, l)
    }
}
