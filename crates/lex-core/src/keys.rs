//! Las teclas que ya usa Minecraft, tal como las tenga puestas el jugador.
//!
//! Si un módulo pide una que ya hace algo en el juego, manda el juego: se avisa
//! en el menú, como hacen los controles de Java, y LeX no la pisa.

use std::collections::HashMap;

use crate::module::Module;
use crate::value::{Key, Kind, Value};
use crate::Config;

/// Lo que hace el juego con cada una, según su nombre en `options.txt`.
const USES: [(&str, &str); 25] = [
    (VIEW, "cambiar la vista"),
    ("inventory", "abrir el inventario"),
    ("drop", "soltar lo que llevas en la mano"),
    ("swapOffhand", "cambiar de mano"),
    ("jump", "saltar"),
    ("sneak", "agacharte"),
    ("sprint", "correr"),
    ("forward", "andar"),
    ("back", "andar hacia atrás"),
    ("left", "andar a la izquierda"),
    ("right", "andar a la derecha"),
    ("attack", "atacar"),
    ("use", "usar lo que llevas"),
    ("pickItem", "coger el bloque que miras"),
    ("chat", "abrir el chat"),
    ("command", "escribir un comando"),
    ("hotbar.1", "elegir el hueco 1"),
    ("hotbar.2", "elegir el hueco 2"),
    ("hotbar.3", "elegir el hueco 3"),
    ("hotbar.4", "elegir el hueco 4"),
    ("hotbar.5", "elegir el hueco 5"),
    ("hotbar.6", "elegir el hueco 6"),
    ("hotbar.7", "elegir el hueco 7"),
    ("hotbar.8", "elegir el hueco 8"),
    ("hotbar.9", "elegir el hueco 9"),
];
const VIEW: &str = "togglePerspective";

/// Mirar alrededor: el módulo que cambia la vista mientras mantienes su tecla.
const LOOK: (&str, &str) = ("Perspectiva libre", "Tecla");
/// Las que se prueban si la suya está cogida, de la más a mano a la menos.
const SPARE: [u16; 10] = [82, 72, 74, 75, 89, 85, 79, 80, 73, 77];

#[derive(Clone, PartialEq, Debug)]
pub struct GameKeys {
    /// Adelante, izquierda, atrás, derecha y saltar.
    pub moves: [u8; 5],
    pub chat: Vec<u8>,
    /// Con qué se cambia de vista (F5 en Java).
    view: Vec<u8>,
    uses: Vec<(u8, &'static str)>,
}

impl Default for GameKeys {
    /// Las de fábrica, sin saber aún qué hace cada una.
    fn default() -> Self {
        GameKeys { moves: [0x57, 0x41, 0x53, 0x44, 0x20], chat: vec![0x54, 0x0D, 0xBF], view: vec![0x74], uses: Vec::new() }
    }
}

/// Windows tiene un código para cada Mayús, Ctrl y Alt, y otro que vale para
/// los dos lados, que es el que apunta el juego.
fn same(a: u16, b: u16) -> bool {
    let both = |k: u16| match k {
        160 | 161 => 16,
        162 | 163 => 17,
        164 | 165 => 18,
        k => k,
    };
    a == b || (both(a) == both(b) && (a == both(a) || b == both(b)))
}

impl GameKeys {
    /// Lee las teclas de lo que hay escrito en `options.txt`.
    pub fn read(options: &HashMap<String, String>) -> GameKeys {
        // Hay dos juegos de teclas: con ratón y solo con teclado.
        let kind = u8::from(options.get("ctrl_fullkeyboardgameplay").is_some_and(|v| v == "1"));
        let list = |name: &str| -> Vec<u8> {
            let text = options.get(&format!("keyboard_type_{kind}_key.{name}")).map_or("", |v| v.as_str());
            text.split(',').filter_map(|n| n.trim().parse::<i32>().ok()).filter_map(|n| match n {
                -99 => Some(1),
                -98 => Some(2),
                -97 => Some(4),
                1..=255 => Some(n as u8),
                _ => None,
            }).collect()
        };
        let mut out = GameKeys::default();
        for (slot, name) in out.moves.iter_mut().zip(["forward", "left", "back", "right", "jump"]) {
            if let Some(k) = list(name).first() {
                *slot = *k;
            }
        }
        let chat: Vec<u8> = list("chat").into_iter().chain(list("command")).collect();
        if !chat.is_empty() {
            out.chat = chat;
        }
        out.view = list(VIEW);
        out.uses = USES.iter().flat_map(|(name, what)| list(name).into_iter().map(move |k| (k, *what))).collect();
        out
    }

    /// Para qué usa el juego esa tecla, si la usa. Con un modificador delante
    /// ya no se confunde con ella.
    pub fn uses(&self, key: Key) -> Option<&'static str> {
        (key.is_set() && !key.control && !key.alt && !key.shift).then_some(())?;
        self.uses.iter().find(|(k, _)| same(u16::from(*k), key.code)).map(|(_, what)| *what)
    }

    /// Es la que cambia de vista en el juego.
    pub fn turns_view(&self, key: Key) -> bool {
        key.is_set() && self.view.iter().any(|k| same(u16::from(*k), key.code))
    }

    /// «Perspectiva libre» también cambia la vista: si en tu juego su tecla de
    /// fábrica ya hace eso, se muda a la primera libre. Una elegida por ti no
    /// se toca. Devuelve si ha cambiado algo.
    pub fn make_room(&self, config: &mut Config) -> bool {
        let Some(now) = config.modules.iter().find(|m| m.id == LOOK.0).and_then(|m| m.setting(LOOK.1)) else { return false };
        let Value::Key(key) = now.value else { return false };
        if !now.is_default() || !self.turns_view(key) {
            return false;
        }
        let taken: Vec<Key> = std::iter::once(config.theme.menu_key).chain(config.modules.iter().flat_map(keys_of)).collect();
        let free = |code: &u16| self.uses(Key::new(*code)).is_none() && !taken.iter().any(|k| same(k.code, *code));
        let Some(code) = SPARE.into_iter().find(free) else { return false };
        config.module_mut(LOOK.0).set(LOOK.1, Value::Key(Key::new(code)));
        true
    }
}

fn keys_of(m: &Module) -> Vec<Key> {
    let own = m.settings.iter().filter(|s| s.kind == Kind::Key).filter_map(|s| if let Value::Key(k) = s.value { Some(k) } else { None });
    own.chain([m.keybind]).filter(|k| k.is_set()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(lines: &[(&str, &str)]) -> GameKeys {
        GameKeys::read(&lines.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect())
    }

    #[test]
    fn the_view_key_is_only_for_the_view() {
        // Un juego con la vista en Alt, como quien viene de Java con sus teclas.
        let mine = game(&[("keyboard_type_0_key.togglePerspective", "18"), ("keyboard_type_1_key.togglePerspective", "116"), ("keyboard_type_0_key.swapOffhand", "70")]);
        for side in [18, 164, 165] {
            assert!(mine.turns_view(Key::new(side)), "{side}");
        }
        assert!(!mine.turns_view(Key::new(116)) && !mine.turns_view(Key::NONE));
        let mut config = Config::default();
        assert!(mine.make_room(&mut config));
        // La R es del zoom; si el zoom está en otra, se queda libre.
        assert_eq!(config.module("Perspectiva libre").key("Tecla"), Key::new(72));
        config = Config::default();
        config.module_mut("Zoom").set("Tecla de zoom", Value::Key(Key::new(71)));
        assert!(mine.make_room(&mut config));
        assert_eq!(config.module("Perspectiva libre").key("Tecla"), Key::new(82));
        // Ya está en su sitio: no se vuelve a mover.
        assert!(!mine.make_room(&mut config));
        // Si la has puesto tú ahí, se respeta.
        config.module_mut("Perspectiva libre").set("Tecla", Value::Key(Key::new(18)));
        assert!(!mine.make_room(&mut config));

        let usual = game(&[("keyboard_type_0_key.togglePerspective", "116")]);
        let mut config = Config::default();
        assert!(!usual.make_room(&mut config));
        assert_eq!(config.module("Perspectiva libre").key("Tecla"), Key::new(164));
    }

    #[test]
    fn a_taken_key_says_what_for() {
        let k = game(&[("keyboard_type_0_key.togglePerspective", "18"), ("keyboard_type_0_key.chat", "84,13"), ("keyboard_type_0_key.pickItem", "-97"), ("keyboard_type_0_key.hotbar.7", "67"), ("keyboard_type_0_key.emote", "0")]);
        assert_eq!(k.uses(Key::new(164)), Some("cambiar la vista"));
        assert_eq!(k.uses(Key::new(13)), Some("abrir el chat"));
        assert_eq!(k.uses(Key::new(4)), Some("coger el bloque que miras"));
        assert_eq!(k.uses(Key::new(67)), Some("elegir el hueco 7"));
        assert_eq!(k.uses(Key { control: true, ..Key::new(67) }), None);
        assert_eq!((k.uses(Key::new(71)), k.uses(Key::NONE)), (None, None));
        // Solo con teclado, el juego tiene otras.
        let k = game(&[("ctrl_fullkeyboardgameplay", "1"), ("keyboard_type_0_key.togglePerspective", "18"), ("keyboard_type_1_key.togglePerspective", "116")]);
        assert!(k.turns_view(Key::new(116)) && !k.turns_view(Key::new(18)));
    }

    #[test]
    fn a_side_is_not_the_other() {
        assert!(same(164, 18) && same(17, 163) && same(65, 65));
        assert!(!same(164, 165) && !same(160, 17) && !same(65, 66));
    }

    #[test]
    fn the_users_keys_are_read() {
        let k = game(&[("keyboard_type_0_key.forward", "38"), ("keyboard_type_0_key.chat", "89"), ("keyboard_type_0_key.command", "55")]);
        assert_eq!((k.moves, k.chat), ([38, 0x41, 0x53, 0x44, 0x20], vec![89, 55]));
        let none = game(&[]);
        assert_eq!((none.moves, none.chat), (GameKeys::default().moves, GameKeys::default().chat));
    }
}
