//! Las teclas y los botones que llegan al juego, y lo que se escribe en LeX.

use std::ffi::{c_char, c_int};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use egui::{Event, Modifiers, MouseWheelUnit, PointerButton, Vec2, pos2};
use lex_core::Key;

use super::{LBUTTON, RBUTTON, keys, motion, touch};

const SHIFT: usize = 0x10;
const CONTROL: usize = 0x11;
const ALT: usize = 0x12;

struct Keys {
    held: [bool; 256],
    typed: Vec<u8>,
    /// La última, por si se está eligiendo una para un módulo.
    last: u8,
    /// De quién es cada tecla pulsada: de LeX o, si no, del juego.
    owners: Vec<(i32, bool)>,
    /// Las que ahora mismo hacen algo en LeX: no hacen además lo suyo en el juego.
    ours: Vec<Key>,
    /// Clics de un ratón: si es el derecho, y cuándo.
    clicks: Vec<(bool, f64)>,
    events: Vec<Event>,
}

impl Keys {
    const fn new() -> Keys {
        Keys { held: [false; 256], typed: Vec::new(), last: 0, owners: Vec::new(), ours: Vec::new(), clicks: Vec::new(), events: Vec::new() }
    }

    /// Jugando, esta tecla es una de las de LeX.
    fn is_ours(&self, windows: u8) -> bool {
        let with = |needed: bool, k: usize| !needed || self.held[k];
        windows != 0 && self.ours.iter().any(|k| k.code == u16::from(windows) && with(k.control, CONTROL) && with(k.alt, ALT) && with(k.shift, SHIFT))
    }

    fn modifiers(&self) -> Modifiers {
        let [shift, ctrl, alt] = [SHIFT, CONTROL, ALT].map(|k| self.held[k]);
        Modifiers { alt, ctrl, shift, mac_cmd: false, command: ctrl }
    }

    /// Devuelve si la tecla es de LeX. `letter`: lo que escribe; `copied`: lo que hay en el
    /// portapapeles, si se está pegando.
    fn key(&mut self, code: i32, letter: u32, down: bool, open: bool, copied: Option<String>) -> bool {
        let windows = keys::windows(code);
        let before = std::mem::replace(&mut self.held[windows as usize], down && windows != 0);
        if down && !before && windows != 0 && self.typed.len() < 64 {
            self.typed.push(windows);
            if code != keys::BACK {
                self.last = windows;
            }
        }
        // Una tecla es de quien la vio pulsar hasta que se suelta: si no, al abrir el menú
        // andando, el juego seguiría andando solo.
        let known = self.owners.iter().position(|o| o.0 == code);
        let mine = known.map_or_else(|| open || self.is_ours(windows), |i| self.owners[i].1);
        match known {
            None if down => self.owners.push((code, mine)),
            Some(i) if !down => _ = self.owners.swap_remove(i),
            _ => {}
        }
        if !mine || !open {
            return mine;
        }
        let modifiers = self.modifiers();
        let press = |key: egui::Key| Event::Key { key, physical_key: None, pressed: down, repeat: down && before, modifiers };
        let event = match (keys::writing(code), windows) {
            (Some(key), _) => Some(press(key)),
            _ if !down => None,
            (_, b'A') if modifiers.ctrl => Some(press(egui::Key::A)),
            (_, b'C') if modifiers.ctrl => Some(Event::Copy),
            (_, b'X') if modifiers.ctrl => Some(Event::Cut),
            (_, b'V') if modifiers.ctrl => copied.map(Event::Paste),
            _ if modifiers.ctrl => None,
            _ => char::from_u32(letter).filter(|c| !c.is_control()).map(|c| Event::Text(c.into())),
        };
        self.events.extend(event);
        true
    }
}

static KEYS: Mutex<Keys> = Mutex::new(Keys::new());
/// El menú o el editor de LeX están abiertos: todo es para ellos.
static OPEN: AtomicBool = AtomicBool::new(false);
static KEYBOARD: AtomicBool = AtomicBool::new(false);

fn keys() -> std::sync::MutexGuard<'static, Keys> {
    KEYS.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn open() -> bool {
    OPEN.load(Ordering::Acquire)
}

pub fn set_open(on: bool) {
    if OPEN.swap(on, Ordering::AcqRel) != on {
        touch::turned(on);
        keys().events.clear();
        if !on {
            writing(false);
        }
    }
}

/// Se está escribiendo en LeX: sale el teclado del celular.
pub fn writing(on: bool) {
    if KEYBOARD.swap(on, Ordering::AcqRel) != on {
        crate::loader::keyboard(on);
    }
}
pub fn is_writing() -> bool {
    KEYBOARD.load(Ordering::Acquire)
}

/// Las teclas que ahora hacen algo en LeX.
pub fn set_ours(all: &[Key]) {
    let mut k = keys();
    if k.ours != all {
        k.ours = all.to_vec();
    }
}

pub fn held() -> [bool; 256] {
    keys().held
}
pub fn take_typed() -> Vec<u8> {
    std::mem::take(&mut keys().typed)
}
/// La última tecla pulsada, o 0.
pub fn take_key() -> u8 {
    std::mem::take(&mut keys().last)
}
pub fn take_clicks() -> Vec<(bool, f64)> {
    std::mem::take(&mut keys().clicks)
}
/// El botón del ratón que está pulsado: el toque que llega es suyo y no de un dedo.
pub fn mouse_held() -> Option<PointerButton> {
    let k = keys();
    let on = |button: u8| k.held[button as usize];
    if on(LBUTTON) { Some(PointerButton::Primary) } else { on(RBUTTON).then_some(PointerButton::Secondary) }
}

/// Se ha salido del juego: lo que se suelte fuera no se va a saber.
pub fn forget() {
    let mut k = keys();
    k.held = [false; 256];
    k.owners.clear();
}

/// Lo que ha pasado en LeX desde el último dibujo, con los toques en píxeles.
pub fn take_events() -> Vec<Event> {
    let mut all = std::mem::take(&mut keys().events);
    all.extend(touch::take_events());
    all
}

pub extern "C" fn on_key(code: c_int, letter: u32, down: bool) -> bool {
    crate::log::guard("tecla", || {
        if !crate::active() || keys::of_the_phone(code) {
            return false;
        }
        if keys::of_a_pad(code) {
            super::using(super::PAD);
        }
        let open = open();
        let copied = (open && down && keys::windows(code) == b'V' && keys().held[CONTROL]).then(super::clipboard);
        keys().key(code, letter, down, open, copied)
    })
    .unwrap_or(false)
}

/// Un botón del ratón. `count`: si es un clic que haya que apuntar.
pub fn press(button: i32, down: bool, count: bool) {
    let which = match button {
        1 => LBUTTON,
        2 => RBUTTON,
        _ => return,
    };
    super::using(super::MOUSE);
    let mut k = keys();
    k.held[which as usize] = down;
    if down && count && k.clicks.len() < 256 {
        k.clicks.push((which == RBUTTON, crate::now()));
    }
}

/// El lanzador solo ve el ratón cuando tiene cursor, y ese mismo clic llega después como un
/// toque: aquí nunca se le quita al juego.
pub extern "C" fn on_mouse(button: c_int, down: bool) -> bool {
    crate::log::guard("ratón", || {
        if crate::active() {
            press(button, down, !motion::works());
        }
    });
    false
}

/// El ratón pasa por ahí con el menú de LeX abierto, en píxeles.
pub fn hover(x: f32, y: f32) {
    let mut k = keys();
    match k.events.last_mut() {
        // De varios seguidos solo interesa el último.
        Some(Event::PointerMoved(at)) => *at = pos2(x, y),
        _ => k.events.push(Event::PointerMoved(pos2(x, y))),
    }
}

/// La rueda, en muescas: hacia delante es subir.
pub fn wheel(by: f32) {
    let mut k = keys();
    let modifiers = k.modifiers();
    k.events.push(Event::MouseWheel { unit: MouseWheelUnit::Line, delta: Vec2::new(0.0, by), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers });
}

/// Lo escrito con el teclado del celular llega ya compuesto.
pub extern "C" fn on_text(text: *const c_char, len: usize) -> bool {
    crate::log::guard("texto", || {
        if !crate::active() || !open() || text.is_null() {
            return false;
        }
        let text = String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(text.cast(), len) }).replace(['\n', '\r'], "");
        if !text.is_empty() {
            keys().events.push(Event::Text(text));
        }
        true
    })
    .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: i32 = 51;
    const L: i32 = 40;
    const LEFT_CONTROL: i32 = 113;

    #[test]
    fn a_key_belongs_to_whoever_saw_it_go_down() {
        let mut k = Keys::new();
        // Andando se abre el menú: el juego tiene que ver que sueltas la W.
        assert!(!k.key(W, 'w' as u32, true, false, None));
        assert!(!k.key(W, 'w' as u32, true, true, None) && k.events.is_empty());
        assert!(!k.key(W, 0, false, true, None) && !k.held[b'W' as usize]);
        // Lo que se pulsa con él abierto no llega al juego, ni al soltarlo ya cerrado.
        assert!(k.key(L, 'l' as u32, true, true, None) && k.key(L, 0, false, false, None));
        assert_eq!(k.events, [Event::Text("l".into())]);
        assert_eq!((std::mem::take(&mut k.typed), k.last), (vec![b'W', b'L'], b'L'));
        assert!(k.owners.is_empty());
    }

    #[test]
    fn a_key_of_ours_does_nothing_else_in_the_game() {
        let mut k = Keys::new();
        k.ours = vec![Key::new(b'L'.into()), Key { control: true, ..Key::new(b'W'.into()) }];
        assert!(k.key(L, 'l' as u32, true, false, None) && k.held[b'L' as usize]);
        // Aunque al soltarla ya no lo sea, el juego no la vio pulsar.
        k.ours.clear();
        assert!(k.key(L, 0, false, false, None) && !k.held[b'L' as usize] && k.events.is_empty());
        // Con Ctrl delante solo es de LeX si lo está.
        k.ours = vec![Key { control: true, ..Key::new(b'W'.into()) }];
        assert!(!k.key(W, 'w' as u32, true, false, None) && !k.key(W, 0, false, false, None));
        k.key(LEFT_CONTROL, 0, true, false, None);
        assert!(k.key(W, 'w' as u32, true, false, None));
    }

    #[test]
    fn control_is_for_copying_and_not_for_writing() {
        let mut k = Keys::new();
        k.key(LEFT_CONTROL, 0, true, true, None);
        for (code, copied) in [(50, Some("abc".to_string())), (31, None), (W, None)] {
            k.key(code, 'x' as u32, true, true, copied);
        }
        assert_eq!(k.events, [Event::Paste("abc".into()), Event::Copy]);
        // Volver atrás en el celular no es una tecla que se pueda elegir.
        k.last = 0;
        k.key(keys::BACK, 0, true, true, None);
        assert_eq!(k.last, 0);
    }
}
