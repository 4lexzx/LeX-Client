//! Teclado, ratón y cursor.

pub mod cursor;
pub mod gameinput;
pub mod window;

use std::collections::VecDeque;

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

use window::Typed;

pub const LBUTTON: u8 = 0x01;
pub const RBUTTON: u8 = 0x02;
pub const RETURN: u8 = 0x0D;
pub const ESCAPE: u8 = 0x1B;

/// Estado de las teclas que interesan, mirado una vez por fotograma. No usa
/// ganchos globales de ratón: esos retrasan cada movimiento en todo Windows.
///
/// Una tecla se cuenta como pulsada solo cuando le llega a la ventana del juego.
/// Lo que se escribe en otra no es para LeX, aunque Windows lo tenga apuntado.
pub struct Input {
    down: [bool; 256],
    pressed: [bool; 256],
    pub focused: bool,
    /// Se está jugando: el juego tiene el cursor escondido.
    pub gameplay: bool,
    left: VecDeque<f64>,
    right: VecDeque<f64>,
    /// Teclas que ha recibido la ventana en este fotograma.
    typed: Vec<Typed>,
    /// Los clics llegan uno a uno como mensajes: no hace falta mirar el botón.
    exact: bool,
    pub clicks: u64,
    pub last_left: f64,
}

impl Default for Input {
    fn default() -> Self {
        Self { down: [false; 256], pressed: [false; 256], focused: false, gameplay: false, left: VecDeque::new(), right: VecDeque::new(), typed: Vec::new(), exact: false, clicks: 0, last_left: -99.0 }
    }
}

impl Input {
    pub fn sample(&mut self, window: HWND, now: f64, watch: impl Iterator<Item = u8>) {
        let focused = cursor::background() || unsafe { GetForegroundWindow() } == window;
        let held = |key: u8| {
            // En las pruebas de fondo, el teclado de verdad es de quien use el equipo.
            let real = !cursor::background() && unsafe { GetAsyncKeyState(key.into()) } < 0;
            real || (cfg!(feature = "dev") && gameinput::simulated(key) != 0)
        };
        let sent = window::take_clicks();
        self.look(focused, watch, held, window::take_typed(), &sent);
        self.gameplay = focused && cursor::game_hides_it();
        let playing = self.gameplay && !cursor::menu_open();
        self.count(if playing { sent } else { Vec::new() }, playing, now);
    }

    /// `held`: si una tecla está pulsada ahora mismo, sea para quien sea.
    fn look(&mut self, focused: bool, watch: impl Iterator<Item = u8>, held: impl Fn(u8) -> bool, typed: Vec<Typed>, sent: &[(bool, f64)]) {
        // Al volver al juego, lo que ya estuviera pulsado no se acaba de pulsar.
        let before = std::mem::replace(&mut self.focused, focused);
        let steady = focused && before;
        let was = std::mem::replace(&mut self.down, [false; 256]);
        for key in watch.chain([LBUTTON, RBUTTON]) {
            self.down[key as usize] = focused && held(key);
        }
        self.pressed = [false; 256];
        self.typed = if focused { typed } else { Vec::new() };
        for t in &self.typed {
            self.pressed[t.key as usize] = true;
        }
        for (key, right) in [(LBUTTON, false), (RBUTTON, true)] {
            let k = key as usize;
            let seen = !self.exact && steady && self.down[k] && !was[k];
            self.pressed[k] = focused && (seen || sent.iter().any(|s| s.0 == right));
        }
    }

    /// Apunta los clics de este fotograma: los que han llegado como mensajes o,
    /// si el juego no los recibe así, el que se vea al mirar el botón.
    fn count(&mut self, sent: Vec<(bool, f64)>, playing: bool, now: f64) {
        self.exact |= !sent.is_empty();
        let seen = [(LBUTTON, false), (RBUTTON, true)].map(|(key, right)| (playing && !self.exact && self.pressed[key as usize]).then_some((right, now)));
        for (right, at) in sent.into_iter().chain(seen.into_iter().flatten()) {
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
    /// Hay algo pulsado, o acaba de estarlo.
    pub fn busy(&self) -> bool {
        self.down(LBUTTON) || self.down(RBUTTON) || !self.typed.is_empty()
    }
    /// La ha recibido el juego: vale para saber qué ha abierto.
    pub fn typed(&self, key: u8) -> bool {
        self.typed.iter().any(|t| t.key == key && t.game)
    }
    pub fn cps(&self) -> [u32; 2] {
        [self.left.len() as u32, self.right.len() as u32]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_click_counts_even_with_few_fps() {
        let mut input = Input::default();
        // 64 clics por segundo con el juego a 20 fotogramas.
        let clicks: Vec<f64> = (0..256).map(|i| i as f64 / 64.0).collect();
        for frame in 1..=80 {
            let now = frame as f64 / 20.0;
            let sent = clicks.iter().filter(|t| (now - 0.05..now).contains(*t)).map(|t| (false, *t)).collect();
            input.pressed[LBUTTON as usize] = true;
            input.count(sent, true, now);
        }
        assert!((63..=64).contains(&input.cps()[0]), "{:?}", input.cps());
        assert_eq!((input.clicks, input.cps()[1]), (256, 0));
        // Al parar, el contador baja a cero.
        input.pressed[LBUTTON as usize] = false;
        input.count(Vec::new(), true, 5.1);
        assert_eq!(input.cps(), [0, 0]);
    }

    #[test]
    fn what_is_typed_in_another_window_is_not_for_lex() {
        const L: u8 = 0x4C;
        let key = |game| vec![Typed { key: L, game }];
        let mut input = Input::default();
        let mut look = |focused, held: bool, typed: Vec<Typed>| {
            input.look(focused, [L].into_iter(), |k| held && k == L, typed, &[]);
            assert_eq!(input.focused, focused);
            (input.pressed(L), input.down(L), input.typed(L))
        };
        // En el juego, una pulsación más corta que un fotograma también cuenta, y
        // mantenerla no la repite.
        assert_eq!(look(true, false, key(true)), (true, false, true));
        assert_eq!(look(true, true, Vec::new()), (false, true, false));
        // Fuera, nada; y al volver con ella pulsada, tampoco.
        assert_eq!(look(false, true, Vec::new()), (false, false, false));
        assert_eq!(look(true, true, Vec::new()), (false, true, false));
        // Llegó justo antes de cambiar de ventana.
        assert_eq!(look(false, false, key(true)), (false, false, false));
        // Con el menú de LeX abierto, el juego no la ve pero LeX sí.
        assert_eq!(look(true, true, key(false)), (true, true, false));
    }

    #[test]
    fn a_click_that_comes_as_a_message_counts_once() {
        let mut input = Input::default();
        let mut look = |focused, held, sent: &[(bool, f64)]| {
            input.look(focused, [].into_iter(), |_| held, Vec::new(), sent);
            input.exact |= !sent.is_empty();
            input.pressed(LBUTTON)
        };
        // Si no llegan mensajes, vale el botón, menos el clic con que se vuelve.
        assert_eq!([look(true, true, &[]), look(true, false, &[]), look(true, true, &[])], [false, false, true]);
        assert_eq!([look(true, false, &[(false, 1.0)]), look(true, true, &[])], [true, false]);
    }

    #[test]
    fn without_messages_the_button_is_watched() {
        let mut input = Input::default();
        input.pressed[RBUTTON as usize] = true;
        input.count(Vec::new(), true, 1.0);
        input.count(Vec::new(), false, 1.1);
        assert_eq!((input.cps(), input.clicks), ([0, 1], 0));
    }
}

/// Texto del portapapeles, para pegar en el buscador.
pub fn clipboard() -> String {
    use windows::Win32::Foundation::HGLOBAL;
    use windows::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard};
    use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};
    use windows::Win32::System::Ole::CF_UNICODETEXT;
    unsafe {
        if OpenClipboard(None).is_err() {
            return String::new();
        }
        let mut out = String::new();
        if let Ok(h) = GetClipboardData(CF_UNICODETEXT.0.into()) {
            let memory = HGLOBAL(h.0);
            let text = GlobalLock(memory).cast::<u16>();
            if !text.is_null() {
                let len = (0..4096).take_while(|i| *text.add(*i) != 0).count();
                out = String::from_utf16_lossy(std::slice::from_raw_parts(text, len));
                let _ = GlobalUnlock(memory);
            }
        }
        let _ = CloseClipboard();
        out
    }
}

pub fn set_clipboard(text: &str) {
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
    use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
    use windows::Win32::System::Ole::CF_UNICODETEXT;
    let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
    unsafe {
        if OpenClipboard(None).is_err() {
            return;
        }
        let _ = EmptyClipboard();
        if let Ok(memory) = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2) {
            let to = GlobalLock(memory).cast::<u16>();
            if !to.is_null() {
                std::ptr::copy_nonoverlapping(wide.as_ptr(), to, wide.len());
                let _ = GlobalUnlock(memory);
                let _ = SetClipboardData(CF_UNICODETEXT.0.into(), Some(HANDLE(memory.0)));
            }
        }
        let _ = CloseClipboard();
    }
}
