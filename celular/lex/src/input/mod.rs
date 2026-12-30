//! Lo que entra por la pantalla, y por un teclado o un ratón si los hay.

pub mod focus;
pub mod gameinput;
pub mod keys;
pub mod motion;
pub mod touch;
pub mod window;

use std::collections::VecDeque;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

pub use crate::sys::{clipboard, set_clipboard};
pub use touch::{Phase, Press, Zone};

pub const LBUTTON: u8 = 0x01;
pub const RBUTTON: u8 = 0x02;
pub const BACKSPACE: u8 = 0x08;
pub const RETURN: u8 = 0x0D;
pub const ESCAPE: u8 = 0x1B;

/// Las formas de jugar, con los números del juego.
pub const MOUSE: u32 = 1;
pub const TOUCH: u32 = 2;
pub const PAD: u32 = 3;
static MODE: AtomicU32 = AtomicU32::new(TOUCH);
static KEYBOARD: AtomicBool = AtomicBool::new(false);

/// Con qué se está jugando: con el dedo, con teclado y ratón o con un mando. Es lo último
/// que se ha usado.
pub fn mode() -> u32 {
    MODE.load(Ordering::Relaxed)
}
pub fn using(mode: u32) {
    MODE.store(mode, Ordering::Relaxed);
    if mode == MOUSE {
        KEYBOARD.store(true, Ordering::Relaxed);
    }
}
/// Tienes un teclado, o algo que ya has usado como si lo fuera: sus ajustes tienen sentido.
pub fn keyboard() -> bool {
    KEYBOARD.load(Ordering::Relaxed) || plugged().keyboard
}

/// Lo que hay conectado al celular, según Android.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Plugged {
    keyboard: bool,
    mouse: bool,
    /// Ya se ha escrito con él: es un teclado de verdad.
    typed: bool,
    /// Los dedos que se han puesto a jugar sin haber tocado antes ninguna tecla.
    fingers: u32,
}

/// Muchos ratones dicen que también son un teclado. Con tantos toques y ni una tecla, lo
/// que hay es uno de esos.
const MANY: u32 = 4;

impl Plugged {
    const NOTHING: Plugged = Plugged { keyboard: false, mouse: false, typed: false, fingers: 0 };

    fn by_keys(&self) -> bool {
        self.keyboard && self.mouse && (self.typed || self.fingers < MANY)
    }
}

static PLUGGED: Mutex<Plugged> = Mutex::new(Plugged::NOTHING);
fn plugged() -> std::sync::MutexGuard<'static, Plugged> {
    PLUGGED.lock().unwrap_or_else(|e| e.into_inner())
}

/// Hay un teclado y un ratón conectados: todo va con sus teclas, y los botones de LeX sobran.
pub fn by_keys() -> bool {
    plugged().by_keys()
}

/// Lo que dice Android que hay conectado ahora: un teclado y un ratón.
pub fn connected([keyboard, mouse]: [bool; 2]) {
    let mut now = plugged();
    if (now.keyboard, now.mouse) == (keyboard, mouse) {
        return;
    }
    let less = now.keyboard && !keyboard || now.mouse && !mouse;
    *now = Plugged { keyboard, mouse, ..Plugged::NOTHING };
    drop(now);
    crate::info!("conectado: {}", ["nada", "un teclado", "un ratón", "teclado y ratón"][usize::from(keyboard) | usize::from(mouse) << 1]);
    if less {
        // Queda la pantalla: los botones vuelven sin esperar al primer toque.
        KEYBOARD.store(false, Ordering::Relaxed);
        if mode() == MOUSE {
            using(TOUCH);
        }
    }
}

/// Una tecla de un teclado de verdad. Las de borrar, aceptar y volver también las manda el de
/// la pantalla, y las flechas, un mando.
fn real(key: u8) -> bool {
    !matches!(key, BACKSPACE | RETURN | ESCAPE | 0x25..=0x28)
}

/// Lo que interesa de la entrada, mirado una vez por fotograma.
pub struct Input {
    down: [bool; 256],
    pressed: [bool; 256],
    pub focused: bool,
    /// Se está jugando: el juego no tiene ninguna pantalla encima.
    pub gameplay: bool,
    left: VecDeque<f64>,
    right: VecDeque<f64>,
    pub clicks: u64,
    pub last_left: f64,
    /// Lo que se ha hecho con los botones de LeX en este fotograma.
    pub presses: Vec<Press>,
}

impl Default for Input {
    fn default() -> Self {
        Self { down: [false; 256], pressed: [false; 256], focused: false, gameplay: false, left: VecDeque::new(), right: VecDeque::new(), clicks: 0, last_left: -99.0, presses: Vec::new() }
    }
}

impl Input {
    /// `gameplay`: si se está jugando de verdad, sin menús.
    pub fn sample(&mut self, gameplay: bool, now: f64) {
        self.focused = true;
        self.gameplay = gameplay;
        self.down = window::held();
        self.pressed = [false; 256];
        let typed = window::take_typed();
        // Escribiendo en el chat o en LeX, puede ser el teclado de la pantalla.
        if (gameplay || window::open() && !window::is_writing()) && typed.iter().any(|k| real(*k)) {
            using(MOUSE);
            plugged().typed = true;
        }
        let fingers = touch::take_fingers();
        if gameplay && !window::open() {
            let mut p = plugged();
            p.fingers = p.fingers.saturating_add(fingers);
        }
        for key in typed {
            self.pressed[key as usize] = true;
        }
        self.presses = touch::take_presses();
        let clicks = window::take_clicks().into_iter().chain(touch::take_taps().into_iter().map(|at| (false, at)));
        self.count(clicks, gameplay && !window::open(), now);
    }

    /// Apunta los clics de este fotograma, que en la pantalla son los toques.
    fn count(&mut self, sent: impl Iterator<Item = (bool, f64)>, playing: bool, now: f64) {
        for (right, at) in sent.filter(|_| playing) {
            self.pressed[if right { RBUTTON } else { LBUTTON } as usize] = true;
            if right {
                self.right.push_back(at);
            } else {
                self.left.push_back(at);
                self.last_left = at;
                self.clicks += 1;
            }
        }
        for list in [&mut self.left, &mut self.right] {
            while list.front().is_some_and(|t| now - t >= 1.0) {
                list.pop_front();
            }
        }
    }

    pub fn down(&self, key: u8) -> bool {
        key != 0 && self.down[key as usize]
    }
    pub fn pressed(&self, key: u8) -> bool {
        key != 0 && self.pressed[key as usize]
    }
    pub fn cps(&self) -> [u32; 2] {
        [self.left.len() as u32, self.right.len() as u32]
    }
}

/// Se pone a escuchar los toques y las teclas que recibe el juego.
#[cfg(target_os = "android")]
pub fn install() {
    use crate::loader;
    if loader::listen(touch::on_touch, window::on_key, window::on_mouse, window::on_text) {
        crate::sys::give_keys_back();
        crate::info!("toques y teclado listos");
    } else {
        crate::warning!("el lanzador no deja ver los toques");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_a_keyboard_and_a_mouse_there_are_no_buttons() {
        let both = Plugged { keyboard: true, mouse: true, ..Plugged::NOTHING };
        assert!(both.by_keys() && !Plugged::NOTHING.by_keys());
        assert!(!Plugged { mouse: false, ..both }.by_keys() && !Plugged { keyboard: false, ..both }.by_keys());
        // Un ratón que dice que también es un teclado, y se sigue jugando con los dedos.
        assert!(!Plugged { fingers: MANY, ..both }.by_keys());
        // Con uno de verdad, tocar la pantalla no los trae.
        assert!(Plugged { fingers: 99, typed: true, ..both }.by_keys());
    }

    #[test]
    fn taps_are_clicks_only_while_playing() {
        let mut input = Input::default();
        input.count([(false, 1.0), (false, 1.1), (true, 1.1)].into_iter(), true, 1.2);
        assert_eq!((input.cps(), input.clicks, input.pressed(LBUTTON)), ([2, 1], 2, true));
        input.count([(false, 1.3)].into_iter(), false, 1.4);
        assert_eq!((input.cps(), input.clicks), ([2, 1], 2));
        // Un segundo después el contador ha bajado a cero.
        input.count([].into_iter(), true, 2.2);
        assert_eq!(input.cps(), [0, 0]);
    }
}
