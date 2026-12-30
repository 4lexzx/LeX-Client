//! Lee y escribe archivos .zip: los .apk del juego y el de los cosméticos. Solo lo
//! que hace falta: sin claves y de menos de 4 GB.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::Mutex;

pub struct Zip {
    file: Mutex<File>,
    pub entries: Vec<Entry>,
}

pub struct Entry {
    pub name: String,
    pub size: u32,
    packed: u32,
    /// Dónde empieza su ficha en el archivo.
    at: u32,
    squeezed: bool,
}

fn bad(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what)
}
fn half(b: &[u8], at: usize) -> Option<usize> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?) as usize)
}
fn word(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

/// La lista de lo que hay dentro, del final del archivo.
fn list(index: &[u8]) -> Vec<Entry> {
    let mut out = Vec::new();
    let mut at = 0;
    while word(index, at) == Some(0x0201_4b50) {
        let read = || {
            let (name, extra, note) = (half(index, at + 28)?, half(index, at + 30)?, half(index, at + 32)?);
            let entry = Entry {
                name: String::from_utf8_lossy(index.get(at + 46..at + 46 + name)?).into_owned(),
                size: word(index, at + 24)?,
                packed: word(index, at + 20)?,
                at: word(index, at + 42)?,
                squeezed: half(index, at + 10)? != 0,
            };
            Some((entry, 46 + name + extra + note))
        };
        let Some((entry, step)) = read() else { break };
        out.push(entry);
        at += step;
    }
    out
}

impl Zip {
    pub fn open(path: &Path) -> io::Result<Zip> {
        let mut file = File::open(path)?;
        let len = file.metadata()?.len();
        // La última ficha va al final, delante de una nota que casi nadie escribe.
        let tail = len.min(22 + 0xffff);
        file.seek(SeekFrom::Start(len - tail))?;
        let mut end = vec![0; tail as usize];
        file.read_exact(&mut end)?;
        let at = (0..end.len().saturating_sub(21)).rev().find(|i| end[*i..].starts_with(b"PK\x05\x06")).ok_or_else(|| bad("no es un zip"))?;
        let (size, from) = (word(&end, at + 12).unwrap_or(0), word(&end, at + 16).unwrap_or(u32::MAX));
        if u64::from(from) + u64::from(size) > len {
            return Err(bad("el zip está cortado"));
        }
        file.seek(SeekFrom::Start(from.into()))?;
        let mut index = vec![0; size as usize];
        file.read_exact(&mut index)?;
        Ok(Zip { file: Mutex::new(file), entries: list(&index) })
    }

    pub fn read(&self, e: &Entry) -> io::Result<Vec<u8>> {
        let mut file = self.file.lock().unwrap_or_else(|e| e.into_inner());
        let mut head = [0; 30];
        file.seek(SeekFrom::Start(e.at.into()))?;
        file.read_exact(&mut head)?;
        let skip = half(&head, 26).zip(half(&head, 28)).filter(|_| head.starts_with(b"PK\x03\x04")).ok_or_else(|| bad("el zip está roto"))?;
        file.seek(SeekFrom::Current((skip.0 + skip.1) as i64))?;
        let mut raw = Vec::new();
        (&mut *file).take(e.packed.into()).read_to_end(&mut raw)?;
        drop(file);
        let out = if e.squeezed { miniz_oxide::inflate::decompress_to_vec_with_limit(&raw, e.size as usize).map_err(|_| bad("un archivo del zip está roto"))? } else { raw };
        if out.len() == e.size as usize { Ok(out) } else { Err(bad("un archivo del zip está cortado")) }
    }
}

fn crc(data: &[u8]) -> u32 {
    !data.iter().fold(!0u32, |c, b| (0..8).fold(c ^ u32::from(*b), |c, _| if c & 1 == 1 { c >> 1 ^ 0xedb8_8320 } else { c >> 1 }))
}

/// Hace un zip con esos archivos.
pub fn pack<'a>(files: impl IntoIterator<Item = (&'a str, &'a [u8])>) -> Vec<u8> {
    let (mut out, mut index, mut count) = (Vec::new(), Vec::new(), 0u16);
    for (name, data) in files {
        let squeezed = miniz_oxide::deflate::compress_to_vec(data, 9);
        // Las imágenes ya vienen apretadas.
        let (how, body) = if squeezed.len() < data.len() { (8u16, squeezed.as_slice()) } else { (0, data) };
        let at = out.len() as u32;
        let mut same = Vec::new();
        for half in [20, 0x800, how, 0, 0x21] {
            same.extend(u16::to_le_bytes(half));
        }
        for word in [crc(data), body.len() as u32, data.len() as u32, name.len() as u32] {
            same.extend(word.to_le_bytes());
        }
        out.extend(b"PK\x03\x04");
        out.extend(&same);
        out.extend(name.as_bytes());
        out.extend(body);
        index.extend(b"PK\x01\x02\x14\x00");
        index.extend(&same);
        index.extend([0; 10]);
        index.extend(at.to_le_bytes());
        index.extend(name.as_bytes());
        count += 1;
    }
    let (from, size) = (out.len() as u32, index.len() as u32);
    out.extend(index);
    out.extend(b"PK\x05\x06\0\0\0\0");
    out.extend([count.to_le_bytes(), count.to_le_bytes()].concat());
    out.extend([size.to_le_bytes(), from.to_le_bytes()].concat());
    out.extend([0, 0]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_goes_in_comes_out() {
        let at = std::env::temp_dir().join(format!("lex-zip-{}.zip", std::process::id()));
        let long = b"una frase que se repite ".repeat(300);
        let noise: Vec<u8> = (0..900u32).map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8).collect();
        std::fs::write(&at, pack([("a/largo.txt", long.as_slice()), ("ruido", &noise), ("nada", &[])])).unwrap();
        let z = Zip::open(&at).unwrap();
        let all: Vec<(&str, Vec<u8>)> = z.entries.iter().map(|e| (e.name.as_str(), z.read(e).unwrap())).collect();
        assert_eq!(all, [("a/largo.txt", long), ("ruido", noise), ("nada", Vec::new())]);
        assert!(std::fs::metadata(&at).unwrap().len() < 2000);
        assert_eq!(crc(b"123456789"), 0xcbf4_3926);
        // Cortado por cualquier sitio falla sin cerrar nada.
        let whole = std::fs::read(&at).unwrap();
        for n in [0, 10, whole.len() / 2, whole.len() - 1] {
            std::fs::write(&at, &whole[..n]).unwrap();
            assert!(Zip::open(&at).map_or(true, |z| z.entries.iter().all(|e| z.read(e).is_err() || e.size > 0)));
        }
        std::fs::remove_file(&at).unwrap();
    }
}
