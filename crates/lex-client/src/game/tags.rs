//! Lo que el servidor escribe sobre cada jugador: su nombre, a veces con varias
//! líneas, y el marcador que pone debajo.
//!
//! De ahí sale cuánto ocupa el letrero, para poner los corazones justo encima, y
//! la vida de verdad en los servidores que la escriben en lugar de mandarla.

use std::sync::atomic::{AtomicU32, Ordering};

use super::memory::{read, text};
use super::parts::{Who, unique};

/// Dónde tiene cada jugador los datos que manda el servidor.
static AT: AtomicU32 = AtomicU32::new(0);
/// Los números de los dos textos, que son los del propio protocolo del juego, y a
/// qué distancia está lo que dice dentro de cada dato.
const NAME: usize = 4;
pub const BELOW: usize = 84;
const TEXT: usize = 0x10;
/// El de quién ha tirado algo, y la clase de dato que es: un número largo.
const OWNER: usize = 5;
const LONG: u8 = 7;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tag {
    /// Líneas de su nombre.
    pub lines: u8,
    /// Las del marcador que va debajo, que el juego solo enseña de cerca.
    pub below: u8,
    /// La vida que pone en él.
    pub health: Option<f32>,
}

pub fn install(at: u32) {
    AT.store(at, Ordering::Relaxed);
}

/// Dónde está uno de los datos que no son texto, si es lo que se espera.
pub fn item(actor: usize, which: usize, kind: u8) -> Option<usize> {
    let at = AT.load(Ordering::Relaxed) as usize;
    if at == 0 {
        return None;
    }
    let [first, end] = read::<[usize; 2]>(read::<usize>(actor + at)?)?;
    (end.checked_sub(first)? / 8 > which).then_some(())?;
    let one: usize = read(first + which * 8)?;
    let [head] = read::<[u32; 1]>(one + 8)?;
    (head as u8 == kind && (head >> 16) as usize == which).then_some(one + TEXT)
}

/// Si una flecha es de ese jugador, cuando el servidor lo dice.
pub fn owned(arrow: usize, by: usize) -> Option<bool> {
    let owner: i64 = read(item(arrow, OWNER, LONG)?)?;
    let me = unique(Who::of(by)?)?;
    (!matches!(owner, 0 | -1)).then_some(owner == me)
}

pub fn of(actor: usize) -> Option<Tag> {
    let at = AT.load(Ordering::Relaxed) as usize;
    if at == 0 {
        return None;
    }
    let all: usize = read(read::<usize>(actor + at)?)?;
    let part = |i: usize| read::<usize>(all + i * 8).and_then(|p| text(p + TEXT, 512));
    Some(tag(&part(NAME)?, &part(BELOW).unwrap_or_default()))
}

fn tag(name: &str, below: &str) -> Tag {
    let count = |t: &str| t.matches('\n').count() + 1;
    let under = if below.is_empty() { 0 } else { count(below) };
    Tag { lines: count(name).min(6) as u8, below: under.min(3) as u8, health: below.lines().chain(name.lines()).find_map(health) }
}

/// La vida, si la línea entera trata de eso: «20 ❤», «❤ 18/20», «15 HP», «80%
/// ❤» o una fila de corazones de colores. Un nombre nunca se confunde con ella.
fn health(line: &str) -> Option<f32> {
    let (mut hearts, mut empty, mut word, mut percent) = (0u32, 0u32, String::new(), false);
    let mut numbers: Vec<String> = Vec::new();
    let (mut color, mut open) = ('f', false);
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        let digit = c.is_ascii_digit() || (open && matches!(c, '.' | ',') && chars.peek().is_some_and(char::is_ascii_digit));
        if digit {
            if !open {
                numbers.push(String::new());
            }
            numbers.last_mut()?.push(if c == ',' { '.' } else { c });
        }
        open = digit;
        match c {
            '§' => color = chars.next()?,
            // El corazón del propio juego también es una letra suya.
            '❤' | '♥' | '❥' | '\u{E10C}' if matches!(color, '0' | '7' | '8') => empty += 1,
            '❤' | '♥' | '❥' | '\u{E10C}' => hearts += 1,
            '♡' => empty += 1,
            '%' => percent = true,
            '\u{FE0F}' | '/' | ':' | '|' | '-' | '[' | ']' | '(' | ')' => {}
            c if digit || c.is_whitespace() => {}
            c if c.is_alphabetic() => word.extend(c.to_lowercase()),
            _ => return None,
        }
    }
    if !matches!(word.as_str(), "" | "hp" | "health" | "vida" | "salud" | "pv") {
        return None;
    }
    match numbers.first() {
        Some(n) if hearts + empty > 0 || !word.is_empty() => {
            let v: f32 = n.parse().ok()?;
            let v = if percent { v / 5.0 } else { v };
            (v <= 40.0).then_some(v)
        }
        None if hearts + empty >= 5 => Some(hearts as f32 * 20.0 / (hearts + empty) as f32),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_health_is_read_only_when_the_line_is_about_it() {
        for (line, wanted) in [
            ("20 §c\u{E10C}", 20.0),
            ("§c❤ §f18", 18.0),
            ("15.5 HP", 15.5),
            ("§a13/20 §c♥", 13.0),
            ("80% ❤", 16.0),
            ("§c❤❤❤❤❤❤❤§7❤❤❤", 14.0),
            ("❤❤❤♡♡", 12.0),
            ("0❤️", 0.0),
        ] {
            assert_eq!(health(line), Some(wanted), "{line}");
        }
        for line in ["Steve286646", "xX_Dragon_Xx", "[VIP]", "35", "12 Kills", "❤ Ana", "Ana❤2008", "❤", "", "2008 ❤", "§aVIP", "Lv 20"] {
            assert_eq!(health(line), None, "{line}");
        }
    }

    #[test]
    fn every_line_counts() {
        assert_eq!(tag("Ana", ""), Tag { lines: 1, below: 0, health: None });
        assert_eq!(tag("§b[VIP]\nAna", ""), Tag { lines: 2, below: 0, health: None });
        assert_eq!(tag("Ana", "7 ❤"), Tag { lines: 1, below: 1, health: Some(7.0) });
        assert_eq!(tag("Ana\n§c❤❤❤❤❤", "Rojo"), Tag { lines: 2, below: 1, health: Some(20.0) });
    }
}
