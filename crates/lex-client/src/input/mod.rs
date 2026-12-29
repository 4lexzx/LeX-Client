//! Teclado, ratón y cursor.

pub mod cursor;
pub mod gameinput;
pub mod window;

use std::collections::VecDeque;

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

pub const LBUTTON: u8 = 0x01;
pub const RBUTTON: u8 = 0x02;
pub const RETURN: u8 = 0x0D;
pub const ESCAPE: u8 = 0x1B;

/// Estado de las teclas que interesan, mirado una vez por fotograma. No usa
/// ganchos globales de ratón: esos retrasan cada movimiento en todo Windows.
pub struct Input {
    down: [bool; 256],
    pressed: [bool; 256],
    pub focused: bool,
    /// Se está jugando: el juego tiene el cursor escondido.
    pub gameplay: bool,
    left: VecDeque<f64>,
    right: VecDeque<f64>,
    /// Teclas que ha recibido la ventana en este fotograma.
    typed: Vec<u8>,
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
        self.focused = cursor::background() || unsafe { GetForegroundWindow() } == window;
        self.gameplay = self.focused && cursor::game_hides_it();
        self.pressed = [false; 256];
        let (was, focused) = (self.down, self.focused);
        self.down = [false; 256];
        for key in watch.chain([LBUTTON, RBUTTON, RETURN, ESCAPE]) {
            let k = key as usize;
            if k == 0 || self.down[k] || self.pressed[k] {
                continue;
            }
            let mut state = if cursor::background() { 0 } else { unsafe { GetAsyncKeyState(key.into()) as u16 } };
            if cfg!(feature = "dev") {
                state |= gameinput::simulated(key);
            }
            // El bit bajo cuenta las pulsaciones más cortas que un fotograma.
            self.down[k] = focused && state & 0x8000 != 0;
            self.pressed[k] = focused && ((self.down[k] && !was[k]) || (state & 1 != 0 && !was[k]));
        }
        self.typed = window::take_typed();
        let sent = window::take_clicks();
        let playing = self.gameplay && !cursor::menu_open();
        self.count(if playing { sent } else { Vec::new() }, playing, now);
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
    /// La ha recibido el juego: vale para saber qué ha abierto.
    pub fn typed(&self, key: u8) -> bool {
        self.typed.contains(&key)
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
