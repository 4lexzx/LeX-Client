//! Versiones y cosméticos nuevos: mira si hay, los descarga y los deja puestos para la
//! próxima vez que se abra el juego.
//!
//! Lo que hay lo cuenta un archivo corto que acompaña a lo publicado: el número de la
//! versión, qué trae, y el tamaño y la huella de cada archivo. Cada uno se guarda al lado
//! del que hay y se comprueba, y solo cuando están todos cambian de sitio: si algo se
//! corta, LeX se queda como estaba.

use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Mutex, OnceLock};

use lex_cosmetics::catalog;
use serde_json::{Value as Json, json};

use crate::{info, sys, warning};

/// Dónde se publica: siempre en el mismo sitio, con lo último.
const WHERE: &str = "https://github.com/4lexzx/LeX-Client/releases/download/celular/";
const LIST: &str = "novedades.json";
/// Lo que puede traer, con lo más que puede pesar cada cosa, y en el orden en que cambia
/// de sitio: LeX, lo último.
const FILES: [(&str, u64); 4] = [("cosmeticos.zip", 256 << 20), ("icon.png", 8 << 20), ("manifest.json", 64 << 10), ("liblex.so", 256 << 20)];
/// Cómo se llama cada cosa mientras se descarga.
const COMING: &str = "nuevo";

/// Qué se hace cuando sale algo nuevo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum How {
    /// Se descarga solo. Con datos del celular, antes avisa.
    Alone,
    Tell,
    Never,
}

impl How {
    pub const ALL: [How; 3] = [How::Alone, How::Tell, How::Never];
    pub const NAMES: [&str; 3] = ["Solas", "Solo avisar", "No buscar"];
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct New {
    pub version: String,
    /// Lo que trae, en frases cortas.
    pub news: Vec<String>,
    /// Lo que hay que descargar.
    pub bytes: u64,
    pieces: Vec<Piece>,
}

impl New {
    /// Una de muestra, para ver cómo queda en el menú.
    pub fn sample(version: &str, news: &[&str], bytes: u64) -> New {
        New { version: version.into(), news: news.iter().map(|s| s.to_string()).collect(), bytes, ..New::default() }
    }

    pub fn size(&self) -> String {
        format!("{:.0} MB", (self.bytes as f64 / 1e6).max(1.0))
    }
}

#[derive(Clone, PartialEq, Debug)]
struct Piece {
    name: &'static str,
    bytes: u64,
    print: Print,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub enum State {
    /// Todavía no se ha mirado.
    #[default]
    Quiet,
    Looking,
    /// Lo que tienes es lo último.
    Latest,
    There(New),
    /// Descargándose: cuánto lleva, de 0 a 1.
    Coming(New, f32),
    /// Ya está: sale al abrir otra vez el juego.
    Ready(New),
    Failed(String),
}

static STATE: Mutex<State> = Mutex::new(State::Quiet);
static HOW: AtomicU8 = AtomicU8::new(0);
/// La carpeta del mod: de ahí lo coge el lanzador cada vez que se abre el juego.
static HOME: OnceLock<PathBuf> = OnceLock::new();

pub fn state() -> State {
    STATE.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

fn set(s: State) {
    *STATE.lock().unwrap_or_else(|e| e.into_inner()) = s;
}

pub fn how() -> How {
    How::ALL[HOW.load(Ordering::Relaxed) as usize % 3]
}

/// Dónde se recuerda lo que se ha elegido y lo que traía la última que se puso.
fn memory() -> PathBuf {
    crate::own().join("novedades.json")
}

fn remember(change: impl FnOnce(&mut Json)) {
    let mut j = std::fs::read(memory()).ok().and_then(|b| serde_json::from_slice(&b).ok()).filter(Json::is_object).unwrap_or_else(|| json!({}));
    change(&mut j);
    _ = std::fs::write(memory(), j.to_string());
}

pub fn choose(how: How) {
    if HOW.swap(how as u8, Ordering::Relaxed) != how as u8 {
        remember(|j| j["como"] = json!(how as u8));
    }
}

/// Al cargarse LeX: de dónde es, y lo que se eligió.
pub fn begin(home: &Path) {
    _ = HOME.set(home.to_path_buf());
    let j: Json = std::fs::read(memory()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    HOW.store(j["como"].as_u64().unwrap_or(0).min(2) as u8, Ordering::Relaxed);
}

/// Si LeX se acaba de actualizar, a qué versión y qué trae. Solo lo dice una vez.
pub fn just() -> Option<New> {
    let j: Json = std::fs::read(memory()).ok().and_then(|b| serde_json::from_slice(&b).ok())?;
    let version = j["puesta"].as_str()?.to_string();
    let done = !newer(&version, env!("CARGO_PKG_VERSION"));
    let news = words(&j["trae"]);
    remember(|j| {
        if let Some(j) = j.as_object_mut() {
            j.remove("puesta");
            j.remove("trae");
        }
    });
    done.then_some(New { version, news, ..New::default() })
}

fn words(j: &Json) -> Vec<String> {
    j.as_array().into_iter().flatten().filter_map(Json::as_str).map(|s| s.chars().take(120).collect()).take(8).collect()
}

fn numbers(version: &str) -> [u32; 3] {
    let mut n = version.trim().trim_start_matches('v').split('.').map(|p| p.parse().unwrap_or(0));
    std::array::from_fn(|_| n.next().unwrap_or(0))
}

/// Si `one` es posterior a `other`.
fn newer(one: &str, other: &str) -> bool {
    numbers(one) > numbers(other)
}

/// Lo que cuenta lo publicado, si es posterior a lo que hay. `have`: la huella de cada
/// archivo que ya se tiene.
fn read(list: &Json, version: &str, stamp: u64, have: impl Fn(&str) -> Option<Print>) -> Result<Option<New>, String> {
    let theirs = list["version"].as_str().ok_or("no dice qué versión es")?;
    let cosmetics = list["sello"].as_u64().is_some_and(|s| s != stamp);
    if !newer(theirs, version) && !(cosmetics && numbers(theirs) == numbers(version)) {
        return Ok(None);
    }
    let mut new = New { version: theirs.chars().take(16).collect(), news: words(&list["novedades"]), ..New::default() };
    for (name, most) in FILES {
        let one = &list["archivos"][name];
        if one.is_null() {
            continue;
        }
        let bytes = one["bytes"].as_u64().filter(|b| (1..=most).contains(b)).ok_or_else(|| format!("{name} no puede pesar eso"))?;
        let print = one["sha256"].as_str().and_then(from_hex).ok_or_else(|| format!("falta la huella de {name}"))?;
        if have(name) != Some(print) {
            new.bytes += bytes;
            new.pieces.push(Piece { name, bytes, print });
        }
    }
    // Sin LeX no hay versión nueva que poner.
    if !list["archivos"]["liblex.so"].is_object() {
        return Err("falta LeX".into());
    }
    Ok(Some(new).filter(|n| !n.pieces.is_empty()))
}

/// Mira si hay algo nuevo, sin esperar. `asked`: lo has pedido tú.
pub fn look(asked: bool) {
    if !asked && how() == How::Never || matches!(state(), State::Looking | State::Coming(..) | State::Ready(_)) {
        return;
    }
    set(State::Looking);
    away(move || match latest() {
        Ok(Some(new)) => {
            info!("hay una versión nueva, {} ({}): {:?}", new.version, new.size(), new.news);
            if how() == How::Alone && !paid() { fetch(new) } else { set(State::There(new)) }
        }
        Ok(None) => {
            info!("LeX {} es lo último que hay", env!("CARGO_PKG_VERSION"));
            set(State::Latest);
        }
        // Sin conexión no hay nada que contar, si no lo has pedido.
        Err(e) => {
            info!("no se sabe si hay versión nueva: {e}");
            set(if asked { State::Failed(e) } else { State::Quiet });
        }
    });
}

/// Descarga la que hay.
pub fn take() {
    if let State::There(new) = state() {
        set(State::Coming(new.clone(), 0.0));
        away(move || fetch(new));
    }
}

/// Algo que se hace sin que nadie lo espere.
pub fn away(f: impl FnOnce() + Send + 'static) {
    let f = move || _ = crate::log::guard("novedades", f);
    if std::thread::Builder::new().name("lex-novedades".into()).spawn(f).is_err() {
        set(State::Quiet);
    }
}

/// La dirección de lo publicado. En las pruebas se puede poner otra.
fn address(name: &str) -> String {
    #[cfg(feature = "dev")]
    if let Ok(other) = std::fs::read_to_string(crate::dir().join("novedades-de.txt")) {
        return format!("{}/{name}", other.trim().trim_end_matches('/'));
    }
    format!("{WHERE}{name}")
}

/// Si descargar cuesta dinero. En las pruebas, lo publicado puede estar en el propio celular.
fn paid() -> bool {
    !address("").starts_with("file:") && sys::metered()
}

fn latest() -> Result<Option<New>, String> {
    let home = HOME.get().ok_or("no se sabe dónde está LeX")?;
    let mut text = Vec::new();
    let done = sys::download(&address(LIST), &mut |b| {
        text.extend_from_slice(b);
        text.len() < 1 << 16
    });
    match done {
        // Si aún no se ha publicado nada, lo que hay es lo último.
        Err(e) if e == sys::NOTHING => return Ok(None),
        done => done?,
    }
    let list = serde_json::from_slice(&text).map_err(|e| format!("no se entiende: {e}"))?;
    read(&list, env!("CARGO_PKG_VERSION"), u64::from(catalog::stamp()), |name| print_of(&home.join(name)))
}

fn fetch(new: New) {
    let Some(home) = HOME.get() else { return };
    let mut shown = 0;
    let done = bring(home, &new, &mut |name, to| sys::download(&address(name), to), &mut |done| {
        // De uno en uno por ciento: la pantalla no necesita más.
        let now = done * 100 / new.bytes.max(1);
        if now != std::mem::replace(&mut shown, now) || done == 0 {
            set(State::Coming(new.clone(), done as f32 / new.bytes.max(1) as f32));
        }
    });
    match done {
        Ok(()) => {
            info!("versión {} puesta: sale al abrir otra vez el juego", new.version);
            remember(|j| (j["puesta"], j["trae"]) = (json!(new.version), json!(new.news)));
            set(State::Ready(new));
        }
        Err(e) => {
            warning!("no se pudo poner la versión {}: {e}", new.version);
            set(State::Failed(e));
        }
    }
}

/// Lo que da los trozos de una descarga, mientras se le diga que siga.
type Source<'a> = dyn FnMut(&str, &mut dyn FnMut(&[u8]) -> bool) -> Result<(), String> + 'a;

/// Trae cada archivo a su lado, lo comprueba y, con todos bien, los cambia.
fn bring(home: &Path, new: &New, from: &mut Source, tell: &mut dyn FnMut(u64)) -> Result<(), String> {
    let beside = |name: &str| home.join(format!("{name}.{COMING}"));
    let mut done = 0;
    tell(0);
    for piece in &new.pieces {
        let to = beside(piece.name);
        // De una vez anterior que se cortó al final.
        if print_of(&to) != Some(piece.print) {
            let written = (|| {
                let mut file = File::create(&to).map_err(|e| e.to_string())?;
                let (mut sum, mut size, mut failed) = (Sum::default(), 0, None);
                from(piece.name, &mut |b| {
                    size += b.len() as u64;
                    sum.add(b);
                    failed = file.write_all(b).err();
                    tell(done + size.min(piece.bytes));
                    failed.is_none() && size <= piece.bytes
                })?;
                if let Some(e) = failed {
                    return Err(format!("no se puede guardar {}: {e}", piece.name));
                }
                file.sync_all().map_err(|e| e.to_string())?;
                if size != piece.bytes || sum.end() != piece.print { Err(format!("{} ha llegado mal", piece.name)) } else { Ok(()) }
            })();
            if let Err(e) = written {
                _ = std::fs::remove_file(&to);
                return Err(e);
            }
        }
        done += piece.bytes;
        tell(done);
    }
    for piece in &new.pieces {
        std::fs::rename(beside(piece.name), home.join(piece.name)).map_err(|e| format!("no se puede cambiar {}: {e}", piece.name))?;
    }
    Ok(())
}

// ----------------------------------------------------------------- huellas

/// La huella de un archivo: SHA-256.
type Print = [u8; 32];

fn from_hex(s: &str) -> Option<Print> {
    let s = s.trim();
    if s.len() != 64 || !s.is_ascii() {
        return None;
    }
    let mut out = [0; 32];
    for (i, b) in out.iter_mut().enumerate() {
        *b = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}

pub fn to_hex(p: &Print) -> String {
    p.iter().map(|b| format!("{b:02x}")).collect()
}

/// La de un archivo que ya está aquí.
pub fn print_of(path: &Path) -> Option<Print> {
    let mut file = File::open(path).ok()?;
    let (mut sum, mut page) = (Sum::default(), vec![0; 1 << 17]);
    loop {
        match file.read(&mut page).ok()? {
            0 => return Some(sum.end()),
            n => sum.add(&page[..n]),
        }
    }
}

struct Sum {
    now: [u32; 8],
    /// Lo que aún no llena un bloque.
    rest: Vec<u8>,
    len: u64,
}

impl Default for Sum {
    fn default() -> Sum {
        Sum { now: [0x6a09_e667, 0xbb67_ae85, 0x3c6e_f372, 0xa54f_f53a, 0x510e_527f, 0x9b05_688c, 0x1f83_d9ab, 0x5be0_cd19], rest: Vec::with_capacity(64), len: 0 }
    }
}

#[rustfmt::skip]
const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

impl Sum {
    fn add(&mut self, mut b: &[u8]) {
        self.len += b.len() as u64;
        if !self.rest.is_empty() {
            let n = (64 - self.rest.len()).min(b.len());
            self.rest.extend_from_slice(&b[..n]);
            b = &b[n..];
            if self.rest.len() < 64 {
                return;
            }
            let block = std::mem::take(&mut self.rest);
            self.block(&block);
        }
        let mut blocks = b.chunks_exact(64);
        blocks.by_ref().for_each(|c| self.block(c));
        self.rest.extend_from_slice(blocks.remainder());
    }

    fn block(&mut self, b: &[u8]) {
        let mut w = [0u32; 64];
        for (w, c) in w.iter_mut().zip(b.chunks_exact(4)) {
            *w = u32::from_be_bytes([c[0], c[1], c[2], c[3]]);
        }
        for i in 16..64 {
            let (a, e) = (w[i - 15], w[i - 2]);
            let s0 = a.rotate_right(7) ^ a.rotate_right(18) ^ (a >> 3);
            let s1 = e.rotate_right(17) ^ e.rotate_right(19) ^ (e >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.now;
        for (k, w) in K.iter().zip(w) {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let one = h.wrapping_add(s1).wrapping_add((e & f) ^ (!e & g)).wrapping_add(*k).wrapping_add(w);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let two = s0.wrapping_add((a & b) ^ (a & c) ^ (b & c));
            (h, g, f, e, d, c, b, a) = (g, f, e, d.wrapping_add(one), c, b, a, one.wrapping_add(two));
        }
        for (n, v) in self.now.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *n = n.wrapping_add(v);
        }
    }

    fn end(mut self) -> Print {
        let bits = self.len * 8;
        let fill = 1 + (119 - self.len as usize % 64) % 64;
        let mut tail = vec![0; fill];
        tail[0] = 0x80;
        tail.extend(bits.to_be_bytes());
        self.add(&tail);
        let mut out = [0; 32];
        for (o, v) in out.chunks_exact_mut(4).zip(self.now) {
            o.copy_from_slice(&v.to_be_bytes());
        }
        out
    }
}

/// Lo que se publica con esos archivos. Se usa al preparar LeX, no en el celular.
pub fn list(folder: &Path, version: &str, news: &[String]) -> Result<Json, String> {
    let mut files = serde_json::Map::new();
    for (name, most) in FILES {
        let path = folder.join(name);
        let Some(print) = print_of(&path) else { continue };
        let bytes = std::fs::metadata(&path).map_err(|e| e.to_string())?.len();
        if bytes > most {
            return Err(format!("{name} pesa demasiado"));
        }
        files.insert(name.into(), json!({ "bytes": bytes, "sha256": to_hex(&print) }));
    }
    let all = json!({ "version": version, "sello": catalog::stamp(), "novedades": news, "archivos": files });
    // Lo que no entendería un celular con la versión de antes no se publica.
    read(&all, "0.0.0", 0, |_| None).map(|_| all)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sum(b: &[u8]) -> Print {
        let mut s = Sum::default();
        s.add(b);
        s.end()
    }

    #[test]
    fn prints_are_the_usual_ones() {
        assert_eq!(to_hex(&sum(b"")), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(to_hex(&sum(b"abc")), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(to_hex(&sum(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq")), "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1");
        let long = vec![b'a'; 1_000_000];
        assert_eq!(to_hex(&sum(&long)), "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0");
        // A trozos de cualquier tamaño sale la misma.
        for step in [1, 63, 64, 65, 1000] {
            let mut s = Sum::default();
            long[..5000].chunks(step).for_each(|c| s.add(c));
            assert_eq!(s.end(), sum(&long[..5000]), "{step}");
        }
        assert_eq!(from_hex(&to_hex(&sum(b"abc"))), Some(sum(b"abc")));
        assert!(from_hex("no").is_none() && from_hex(&"ñ".repeat(32)).is_none());
    }

    #[test]
    fn only_what_is_newer_counts() {
        assert!(newer("0.8.10", "0.8.9") && newer("v1.0.0", "0.9.9") && !newer("0.8.1", "0.8.1") && !newer("0.8", "0.8.1"));
        let hash = to_hex(&sum(b"abc"));
        let list = |version: &str, stamp: u64| json!({ "version": version, "sello": stamp, "novedades": ["12 capas nuevas", 7], "archivos": {
            "liblex.so": { "bytes": 3, "sha256": hash }, "cosmeticos.zip": { "bytes": 9, "sha256": to_hex(&sum(b"otro")) }, "../malo": { "bytes": 1, "sha256": hash } } });
        let nothing = |_: &str| None;
        let new = read(&list("0.9.0", 5), "0.8.1", 5, nothing).unwrap().unwrap();
        assert_eq!((new.version.as_str(), new.news.clone(), new.bytes), ("0.9.0", vec!["12 capas nuevas".to_string()], 12));
        // Lo que no es de LeX no se mira, y LeX va lo último.
        assert_eq!(new.pieces.iter().map(|p| p.name).collect::<Vec<_>>(), ["cosmeticos.zip", "liblex.so"]);
        // Lo que ya se tiene no se vuelve a descargar.
        let some = read(&list("0.9.0", 5), "0.8.1", 5, |n| (n == "cosmeticos.zip").then(|| sum(b"otro"))).unwrap().unwrap();
        assert_eq!((some.bytes, some.pieces.len()), (3, 1));
        assert_eq!(read(&list("0.8.1", 5), "0.8.1", 5, nothing), Ok(None));
        assert!(read(&list("0.8.1", 6), "0.8.1", 5, nothing).unwrap().is_some());
        assert_eq!(read(&list("0.8.0", 6), "0.8.1", 5, nothing), Ok(None));
        // Lo que está a medias o no cuadra no se toca.
        for (at, v) in [("/archivos/liblex.so/sha256", json!("abc")), ("/archivos/liblex.so/bytes", json!(0)), ("/archivos/liblex.so", Json::Null), ("/version", Json::Null)] {
            let mut bad = list("0.9.0", 5);
            *bad.pointer_mut(at).unwrap() = v;
            assert!(read(&bad, "0.8.1", 5, nothing).is_err(), "{at}");
        }
    }

    #[test]
    fn it_changes_everything_or_nothing() {
        let home = std::env::temp_dir().join(format!("lex-novedades-{}", std::process::id()));
        _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(&home).unwrap();
        let old = |name: &str| std::fs::read(home.join(name)).unwrap();
        for name in ["cosmeticos.zip", "liblex.so"] {
            std::fs::write(home.join(name), "viejo").unwrap();
        }
        let (zip, lib) = (vec![1u8; 70_000], vec![2u8; 90_001]);
        let piece = |name: &'static str, b: &[u8]| Piece { name, bytes: b.len() as u64, print: sum(b) };
        let new = New { bytes: 160_001, pieces: vec![piece("cosmeticos.zip", &zip), piece("liblex.so", &lib)], ..New::default() };
        let mut asked = Vec::new();
        let mut give = |bad: &'static str| {
            let (zip, lib) = (zip.clone(), lib.clone());
            let (mut seen, mut told) = (Vec::new(), Vec::new());
            let done = bring(
                &home,
                &new,
                &mut |name, to| {
                    seen.push(name.to_string());
                    let mut b = if name == "liblex.so" { lib.clone() } else { zip.clone() };
                    if name == bad {
                        b[500] ^= 1;
                    }
                    b.chunks(4096).all(&mut *to).then_some(()).ok_or_else(|| "cortado".into())
                },
                &mut |d| told.push(d),
            );
            assert!(told.is_sorted() && told[0] == 0);
            asked.push(seen);
            (done, told[told.len() - 1])
        };
        // LeX llega mal: nada cambia, y lo que llegó bien se aprovecha la próxima vez.
        assert!(give("liblex.so").0.is_err());
        assert_eq!((old("cosmeticos.zip"), old("liblex.so")), (b"viejo".to_vec(), b"viejo".to_vec()));
        assert_eq!(give(""), (Ok(()), 160_001));
        assert_eq!((old("cosmeticos.zip"), old("liblex.so")), (vec![1u8; 70_000], vec![2u8; 90_001]));
        assert_eq!(asked, [vec!["cosmeticos.zip", "liblex.so"], vec!["liblex.so"]]);
        assert_eq!(std::fs::read_dir(&home).unwrap().count(), 2, "sobra algo");
        // Lo que se publica es lo que un celular entiende.
        let all = list(&home, "0.9.0", &["Algo".into()]).unwrap();
        let back = read(&all, "0.8.1", 0, |n| print_of(&home.join(n))).unwrap();
        assert_eq!(back, None, "ya se tiene todo");
        assert_eq!(read(&all, "0.8.1", 0, |_| None).unwrap().unwrap().pieces, new.pieces);
        std::fs::remove_dir_all(&home).unwrap();
    }
}
