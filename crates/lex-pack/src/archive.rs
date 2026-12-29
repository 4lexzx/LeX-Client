//! `.brarchive`: donde el juego junta sus archivos pequeños.
//!
//! Una cabecera de 16 bytes (marca, cuántos hay y versión), una ficha de 256
//! bytes por archivo y, detrás, los contenidos seguidos.

use std::collections::BTreeMap;
use std::ops::Range;
use std::path::Path;

const MARK: u64 = 0x267052a0b125277d;
const ENTRY: usize = 256;

pub struct Archive {
    data: Vec<u8>,
    /// En orden: lo que se construye con ellos tiene que salir siempre igual.
    index: BTreeMap<String, Range<usize>>,
}

impl Archive {
    pub fn open(path: &Path) -> Option<Archive> {
        Archive::parse(std::fs::read(path).ok()?)
    }

    pub fn parse(data: Vec<u8>) -> Option<Archive> {
        let word = |at: usize| Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?) as usize);
        if u64::from_le_bytes(data.get(..8)?.try_into().ok()?) != MARK {
            return None;
        }
        let count = word(8)?;
        let base = 16usize.checked_add(count.checked_mul(ENTRY)?)?;
        if base > data.len() {
            return None;
        }
        let mut index = BTreeMap::new();
        for e in (16..base).step_by(ENTRY) {
            let name = data.get(e + 1..e + 1 + usize::from(data[e]))?;
            let (from, size) = (base.checked_add(word(e + 248)?)?, word(e + 252)?);
            let range = from..from.checked_add(size)?;
            if range.end <= data.len() {
                index.insert(String::from_utf8_lossy(name).into_owned(), range);
            }
        }
        Some(Archive { data, index })
    }

    pub fn get(&self, name: &str) -> Option<&[u8]> {
        self.data.get(self.index.get(name)?.clone())
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.index.keys().map(String::as_str)
    }
}

/// Hace un archivo de estos (para las pruebas).
#[cfg(test)]
pub fn build(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = MARK.to_le_bytes().to_vec();
    out.extend((files.len() as u32).to_le_bytes());
    out.extend(1u32.to_le_bytes());
    let mut at = 0u32;
    for (name, content) in files {
        let mut e = [0u8; ENTRY];
        e[0] = name.len() as u8;
        e[1..1 + name.len()].copy_from_slice(name.as_bytes());
        e[248..252].copy_from_slice(&at.to_le_bytes());
        e[252..].copy_from_slice(&(content.len() as u32).to_le_bytes());
        out.extend(e);
        at += content.len() as u32;
    }
    for (_, content) in files {
        out.extend(*content);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_every_file_and_refuses_garbage() {
        let raw = build(&[("a.json", b"{}"), ("b/c.png", b"imagen")]);
        let a = Archive::parse(raw.clone()).unwrap();
        assert_eq!((a.get("a.json"), a.get("b/c.png"), a.get("x")), (Some(&b"{}"[..]), Some(&b"imagen"[..]), None));
        assert_eq!(a.names().count(), 2);
        // Cortado a la mitad: lo que falta no aparece, y nunca falla.
        for n in 0..raw.len() {
            if let Some(a) = Archive::parse(raw[..n].to_vec()) {
                assert!(a.get("b/c.png").is_none());
            }
        }
        assert!(Archive::parse(b"otra cosa que no es un archivo".to_vec()).is_none());
    }
}
