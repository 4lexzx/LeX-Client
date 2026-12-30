//! De las teclas de Android a las de Windows, que son las que guarda LeX: así la
//! configuración vale para los dos.

use egui::Key;

pub const BACK: i32 = 4;
pub const DELETE: i32 = 67;

/// El código de Windows de una tecla de Android, o 0.
pub fn windows(code: i32) -> u8 {
    match code {
        // 0–9 y A–Z.
        7..=16 => (code - 7) as u8 + 0x30,
        29..=54 => (code - 29) as u8 + 0x41,
        // F1–F12.
        131..=142 => (code - 131) as u8 + 0x70,
        BACK | 111 => 0x1B,
        66 | 160 => 0x0D,
        DELETE => 0x08,
        61 => 0x09,
        62 => 0x20,
        19 => 0x26,
        20 => 0x28,
        21 => 0x25,
        22 => 0x27,
        55 => 0xBC,
        56 => 0xBE,
        68 => 0xC0,
        69 => 0xBD,
        70 => 0xBB,
        71 => 0xDB,
        72 => 0xDD,
        73 => 0xDC,
        74 => 0xBA,
        75 => 0xDE,
        76 => 0xBF,
        // El teclado de números.
        144..=153 => (code - 144) as u8 + 0x60,
        154 => 0x6F,
        155 => 0x6A,
        156 => 0x6D,
        157 => 0x6B,
        158 => 0x6E,
        124 => 0x2D,
        59 | 60 => 0x10,
        57 | 58 => 0x12,
        113 | 114 => 0x11,
        115 => 0x14,
        112 => 0x2E,
        122 => 0x24,
        123 => 0x23,
        92 => 0x21,
        93 => 0x22,
        _ => 0,
    }
}

/// Las que sirven para moverse por un texto.
pub fn writing(code: i32) -> Option<Key> {
    Some(match code {
        BACK | 111 => Key::Escape,
        66 | 160 => Key::Enter,
        DELETE => Key::Backspace,
        112 => Key::Delete,
        61 => Key::Tab,
        19 => Key::ArrowUp,
        20 => Key::ArrowDown,
        21 => Key::ArrowLeft,
        22 => Key::ArrowRight,
        122 => Key::Home,
        123 => Key::End,
        _ => return None,
    })
}

/// Los botones de un mando.
pub fn of_a_pad(code: i32) -> bool {
    matches!(code, 96..=110 | 188..=203)
}

/// Las del propio celular (volumen, encendido, inicio…) no son para LeX.
pub fn of_the_phone(code: i32) -> bool {
    matches!(code, 3 | 24..=27 | 79 | 85..=91 | 126..=130 | 164 | 187 | 219..=224 | 276 | 280..=283)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_and_numbers_match() {
        assert_eq!([29, 54, 7, 16, 131, 142].map(windows), [b'A', b'Z', b'0', b'9', 0x70, 0x7B]);
        assert_eq!((windows(BACK), windows(9999)), (0x1B, 0));
        assert_eq!([144, 153, 76, 124].map(windows), [0x60, 0x69, 0xBF, 0x2D]);
        assert!(of_the_phone(24) && !of_the_phone(BACK));
        assert!(of_a_pad(96) && !of_a_pad(29) && windows(96) == 0);
    }
}
