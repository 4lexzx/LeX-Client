//! Con qué se reconoce a un jugador en cualquier edición.
//!
//! Un mismo jugador sale de varias formas en las listas de los demás. En Bedrock, con su
//! número de cuenta (XUID) y su nombre. En un servidor de Java con jugadores de Bedrock, los
//! de Java llevan su UUID y a los de Bedrock el servidor les pone uno que es su XUID, y al
//! nombre un punto delante. Cada uno dice todas las suyas y basta con que coincida una.
//!
//! Por la red solo viaja el resumen de cada una.

use crate::hash::sha256;

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum Kind {
    /// Su cuenta de Xbox.
    Account,
    /// Su cuenta de Java.
    Java,
    /// Otro UUID, de los que se inventa un servidor.
    Listed,
    Name,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub struct Key {
    pub kind: Kind,
    pub hash: u64,
}

const LETTERS: [(Kind, char); 4] = [(Kind::Account, 'x'), (Kind::Java, 'u'), (Kind::Listed, 'l'), (Kind::Name, 'n')];

impl Key {
    fn new(kind: Kind, text: &str) -> Key {
        let hash = sha256(format!("lex:{kind:?}:{text}").as_bytes());
        Key { kind, hash: u64::from_be_bytes(hash[..8].try_into().unwrap_or_default()) }
    }

    pub fn xuid(xuid: u64) -> Option<Key> {
        (xuid != 0).then(|| Key::new(Kind::Account, &xuid.to_string()))
    }

    /// Un UUID, como el número que es. Con la mitad de arriba vacía es la cuenta de alguien
    /// de Bedrock en un servidor de Java; los de versión 4 son los de las cuentas de Java.
    pub fn uuid(uuid: u128) -> Option<Key> {
        let (high, low) = ((uuid >> 64) as u64, uuid as u64);
        match (high, high >> 12 & 0xF) {
            (0, _) => Key::xuid(low),
            (_, 4) => Some(Key::new(Kind::Java, &format!("{uuid:032x}"))),
            _ => Some(Key::new(Kind::Listed, &format!("{uuid:032x}"))),
        }
    }

    /// Un nombre: sin colores, y da igual si lleva mayúsculas, espacios o guiones bajos, o
    /// el punto que ponen los servidores de Java a los de Bedrock.
    pub fn name(name: &str) -> Option<Key> {
        let mut plain = String::new();
        let mut letters = name.chars();
        while let Some(c) = letters.next() {
            match c {
                '§' => _ = letters.next(),
                '\n' => break,
                c if c.is_whitespace() || c.is_control() || c == '_' => {}
                c => plain.extend(c.to_lowercase()),
            }
        }
        let plain = plain.strip_prefix('.').unwrap_or(&plain);
        (plain.chars().count() >= 3).then(|| Key::new(Kind::Name, plain))
    }

    /// Solo puede ser una persona. Un nombre no: en otro servidor puede haber otra igual, y
    /// hace falta que los dos se tengan delante.
    pub fn sure(self) -> bool {
        matches!(self.kind, Kind::Account | Kind::Java)
    }

    pub fn parse(text: &str) -> Option<Key> {
        let (letter, hash) = (text.chars().next()?, text.get(1..)?);
        let kind = LETTERS.iter().find(|l| l.1 == letter)?.0;
        (hash.len() == 16 && hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))).then_some(())?;
        Some(Key { kind, hash: u64::from_str_radix(hash, 16).ok()? })
    }
}

impl std::fmt::Display for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let letter = LETTERS.iter().find(|l| l.0 == self.kind).map_or('?', |l| l.1);
        write!(f, "{letter}{:016x}", self.hash)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Alguien de Bedrock es el mismo en la lista de un servidor de Java.
    #[test]
    fn a_bedrock_player_is_the_same_on_a_java_server() {
        let xuid = 2_535_400_000_000_123;
        assert_eq!(Key::uuid(u128::from(xuid)), Key::xuid(xuid));
        assert_eq!(Key::name(".Juan_Perez"), Key::name("Juan Perez"));
        assert_eq!(Key::name("§b[VIP]§r Ana\nVida 20"), Key::name("[vip] ANA"));
        assert_ne!(Key::name("Juan"), Key::name("Juana"));
    }

    #[test]
    fn only_accounts_are_sure() {
        let java = Key::uuid(0x069a79f4_44e9_4726_a5be_fca90e38aaf5).unwrap();
        // Los de un servidor sin cuentas salen del nombre.
        let offline = Key::uuid(0x5627dd98_e6be_3c21_b8a8_e92344183641).unwrap();
        assert_eq!((java.kind, java.sure()), (Kind::Java, true));
        assert_eq!((offline.kind, offline.sure()), (Kind::Listed, false));
        assert!(Key::xuid(5).unwrap().sure() && !Key::name("Steve").unwrap().sure());
        assert_eq!((Key::uuid(0), Key::xuid(0), Key::name("§a "), Key::name("ab")), (None, None, None, None));
    }

    #[test]
    fn it_travels_as_text() {
        for key in [Key::xuid(77).unwrap(), Key::name("Steve").unwrap(), Key::uuid(0x1111_2222_3333_4444_5555_6666_7777_8888).unwrap()] {
            assert_eq!(Key::parse(&key.to_string()), Some(key));
            assert_eq!(key.to_string().len(), 17);
        }
        for bad in ["", "x", "z0123456789abcdef", "x0123456789ABCDEF", "x0123456789abcde", "n0123456789abcdef0", "ñ0123456789abcdef", "x+123456789abcdef"] {
            assert_eq!(Key::parse(bad), None, "{bad}");
        }
        // Dos cosas distintas con el mismo texto no son la misma.
        assert_ne!(Key::new(Kind::Name, "77").hash, Key::new(Kind::Account, "77").hash);
    }
}
