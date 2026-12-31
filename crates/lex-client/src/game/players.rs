//! Quién hay en la partida: nombre, cara y si juega con LeX en tu red.
//!
//! El juego guarda la lista en un mapa cuyos nodos forman un anillo. Se llega a
//! él desde tu propio jugador siguiendo unos pocos punteros, así que está lista
//! nada más entrar. Qué punteros son se aprende una vez por versión del juego,
//! buscando el mapa por su forma en un hilo de poca prioridad, y se guarda.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::net::UdpSocket;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;

use lex_cosmetics::body;
use lex_cosmetics::model::Picture;
use lex_cosmetics::stage::Skin;
use lex_core::channel::value;
use serde::{Deserialize, Serialize};
use windows::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL};

use super::memory::{each_chunk, read, read_into, text, text_of};
use crate::info;

/// Cara de 8×8, en RGBA.
pub type Face = [[u8; 4]; 64];

#[derive(Clone, Debug, PartialEq)]
pub struct Online {
    pub name: String,
    id: String,
    print: u64,
    pub me: bool,
    /// Juega con LeX (tú, o alguien de tu red local).
    pub lex: bool,
    pub face: Option<Face>,
}

impl Online {
    /// Alguien de quien solo se sabe el nombre.
    pub fn named(name: String, me: bool) -> Online {
        let face = if me { own_skin().map(|s| face_of(&s.picture)) } else { None };
        Online { id: name.clone(), print: print_of(&name), me, lex: me, face, name }
    }
}

/// Nodo de la lista, en palabras de 8 bytes: siguiente, anterior, UUID, id de
/// entidad, UUID otra vez, nombre (7), XUID (11)… y la skin (24).
type Raw = [u64; 25];
/// En la skin: formato, ancho, alto, fondo, …, datos, bytes.
const IMAGE: usize = 0x80;
const MOST: usize = 400;
/// `std::string` «GamertagHint»; justo detrás va el nombre de la cuenta.
const HINT: [u64; 4] = [0x6761_7472_656d_6147, 0x746e_6948, 12, 15];
const ONE: u32 = 0x3f80_0000;

static LIST: Mutex<Vec<Online>> = Mutex::new(Vec::new());
static OWN: Mutex<String> = Mutex::new(String::new());
/// Última vez que hizo falta la lista (milisegundos de `crate::now`).
static WANTED: AtomicU64 = AtomicU64::new(0);
/// Alguien está mirando la lista: hay que tenerla al día ya.
static WATCHED: AtomicBool = AtomicBool::new(false);

pub fn list() -> Vec<Online> {
    LIST.lock().unwrap_or_else(|e| e.into_inner()).clone()
}
pub fn count() -> usize {
    LIST.lock().unwrap_or_else(|e| e.into_inner()).len()
}
/// Tu nombre, cuando ya se ha encontrado.
pub fn own_name() -> String {
    OWN.lock().unwrap_or_else(|e| e.into_inner()).clone()
}
/// La lista está en pantalla.
pub fn watch() {
    WATCHED.store(true, Ordering::Relaxed);
}
/// Sigues en un mundo: la lista se mantiene al día.
pub fn touch() {
    WANTED.store((crate::now() * 1000.0) as u64 + 1, Ordering::Relaxed);
}

/// Tu jugador, y a cuántos bytes de su principio está escrito su nombre. En los
/// demás está en el mismo sitio.
static NAME_AT: Mutex<(usize, Option<usize>)> = Mutex::new((0, None));
/// Lo mismo para la huella del nombre, que sale del propio programa del juego.
static PRINT_AT: AtomicUsize = AtomicUsize::new(0);

pub fn install(print_at: u32) {
    PRINT_AT.store(print_at as usize, Ordering::Relaxed);
}

/// Huella con la que el juego recuerda un nombre (FNV-1 de 64 bits).
fn print_of(name: &str) -> u64 {
    name.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| h.wrapping_mul(0x100_0000_01b3) ^ u64::from(b))
}

fn print_at(actor: usize) -> Option<u64> {
    let at = PRINT_AT.load(Ordering::Relaxed);
    if at == 0 || actor == 0 { None } else { read(actor + at) }
}

/// Aprende de tu jugador dónde está el nombre. Una vez por segundo basta.
pub fn learn(me: usize) {
    let mut at = NAME_AT.lock().unwrap_or_else(|e| e.into_inner());
    if at.0 != me {
        *at = (me, None);
    }
    if at.1.is_none() {
        at.1 = own_text(me, &own_name());
        if let Some(i) = at.1 {
            info!("nombres de jugadores en {i:#x}");
        }
    }
}

fn own_text(me: usize, own: &str) -> Option<usize> {
    let mut body = vec![0u8; 0x2000];
    while !own.is_empty() && !read_into(me, &mut body) {
        body.truncate(body.len() / 2);
        if body.len() < 0x400 {
            return None;
        }
    }
    let word = |i: usize| u64::from_le_bytes(body[i..i + 8].try_into().unwrap_or_default());
    (0..body.len() - 32).step_by(8).find(|i| !own.is_empty() && (own.len() as u64..256).contains(&word(i + 16)) && (15..4096).contains(&word(i + 24)) && text(me + i, 256).is_some_and(|t| clean(&t) == own))
}

/// Cómo se llama en la lista un jugador que se está viendo.
pub fn called(other: usize) -> Option<String> {
    let list = LIST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(print) = print_at(other)
        && let Some(o) = list.iter().find(|o| !o.me && o.print == print)
    {
        return Some(o.name.clone());
    }
    let at = NAME_AT.lock().unwrap_or_else(|e| e.into_inner()).1?;
    let seen = text(other + at, 256).map(|t| clean(&t)).filter(|t| !t.is_empty())?;
    let others = || list.iter().filter(|o| !o.me);
    others().find(|o| o.name == seen).or_else(|| others().find(|o| same(&o.name, &seen))).map(|o| o.name.clone()).or(Some(seen))
}

/// Uno de los dos nombres puede llevar además el rango o el equipo.
fn same(a: &str, b: &str) -> bool {
    let (long, short) = if a.len() > b.len() { (a, b) } else { (b, a) };
    let part = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    short.chars().count() >= 3 && long.match_indices(short).any(|(i, _)| !part(long[..i].chars().next_back()) && !part(long[i + short.len()..].chars().next()))
}

/// Sin códigos de color ni saltos de línea.
pub fn clean(raw: &str) -> String {
    let mut out = String::new();
    let mut chars = raw.chars();
    while let Some(c) = chars.next() {
        match c {
            '§' => _ = chars.next(),
            '\n' => break,
            c if c < ' ' => {}
            c => out.push(c),
        }
    }
    out.trim().to_string()
}

struct Node {
    next: usize,
    back: usize,
    name: String,
    id: String,
    skin: usize,
}

fn node(at: usize) -> Option<Node> {
    let w: Raw = read(at)?;
    (w[2] != 0 && w[3] != 0 && w[2] == w[5] && w[3] == w[6]).then_some(())?;
    let part = |i: usize| [w[i], w[i + 1], w[i + 2], w[i + 3]];
    Some(Node { next: w[0] as usize, back: w[1] as usize, name: text_of(part(7), 96)?, id: text_of(part(11), 96).unwrap_or_default(), skin: w[24] as usize })
}

/// Dónde están los píxeles de una skin y cuánto mide de ancho.
fn picture(skin: usize) -> Option<(usize, u32)> {
    let [_, w, h, _] = read::<[u32; 4]>(skin + IMAGE).filter(|_| skin != 0)?;
    let [data, bytes] = read::<[u64; 2]>(skin + IMAGE + 0x20)?;
    ((64..=1024).contains(&w) && w % 64 == 0 && (h == w || h * 2 == w) && bytes == u64::from(w) * u64::from(h) * 4).then_some((data as usize, w))
}

/// Tu skin, para verte con los cosméticos puestos. Se guarda para tenerla también
/// antes de entrar a un mundo.
static SKIN: Mutex<Option<Arc<Skin>>> = Mutex::new(None);
pub fn own_skin() -> Option<Arc<Skin>> {
    SKIN.lock().unwrap_or_else(|e| e.into_inner()).clone()
}
/// `slim`: si los brazos son finos, cuando se sabe seguro.
fn set_own_skin(p: Picture, slim: Option<bool>) {
    let mut skin = Skin::new(p);
    skin.slim = slim.unwrap_or(skin.slim);
    super::world::set_value(value::ARMS, Some([f32::from(u8::from(skin.slim)), value::EYES_ZERO + skin.eyes, 0.0, 0.0]));
    *SKIN.lock().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(skin));
}
/// Los brazos que tiene una skin en el juego: lo dice el nombre de su figura.
fn slim(skin: usize) -> Option<bool> {
    (0..0x60).filter_map(|i| text(skin + i * 8, 400)).find(|t| t.contains("geometry.")).map(|t| t.contains("Slim"))
}

/// Una skin entera, tal como la tiene el juego.
fn whole(skin: usize, (data, w): (usize, u32)) -> Option<Picture> {
    let h = read::<u32>(skin + IMAGE + 8)?;
    let mut raw = vec![0u8; (w * h * 4) as usize];
    read_into(data, &mut raw).then_some(())?;
    let mut p = Picture::new(w as usize, h as usize);
    p.px.as_flattened_mut().copy_from_slice(&raw);
    // Una skin de verdad tiene cara; una a medio cargar, no.
    (0..8).all(|i| p.at((8 + i) * w as usize / 64, 12 * w as usize / 64)[3] > 0).then_some(p)
}

/// La cara de quien no trae skin: el juego lo dibuja como Steve.
static PLAIN: OnceLock<Face> = OnceLock::new();
pub fn plain_face() -> Face {
    // Mientras no se haya leído, una cara lisa.
    PLAIN.get().copied().unwrap_or([[0xB4, 0x86, 0x6B, 0xFF]; 64])
}

/// Recorta la cara de una skin guardada en un archivo.
fn face_in(png: &[u8]) -> Option<Face> {
    let skin = lex_pack::Image::decode(png).filter(|i| i.w % 64 == 0 && i.w > 0)?;
    let k = skin.w / 64;
    let at = |x: usize, y: usize| skin.px.get((y * k + k / 2) * skin.w + x * k + k / 2).copied();
    let mut out = [[0; 4]; 64];
    for (i, c) in out.iter_mut().enumerate() {
        let (x, y) = (i % 8, 8 + i / 8);
        let [r, g, b, _] = at(40 + x, y).filter(|c| c[3] > 127).or_else(|| at(8 + x, y))?;
        *c = [r, g, b, 255];
    }
    Some(out)
}

/// La cara de una skin ya leída.
fn face_of(p: &Picture) -> Face {
    let k = (p.w / 64).max(1);
    std::array::from_fn(|i| {
        let at = |x: usize| p.at((x + i % 8) * k + k / 2, (8 + i / 8) * k + k / 2);
        let [r, g, b, _] = Some(at(40)).filter(|c| c[3] > 127).unwrap_or_else(|| at(8));
        [r, g, b, 255]
    })
}

fn face((data, w): (usize, u32)) -> Option<Face> {
    let k = w / 64;
    let row = |u: u32, v: u32| -> Option<Vec<u8>> {
        let mut line = vec![0u8; (8 * k * 4) as usize];
        read_into(data + ((v * k + k / 2) * w + u * k) as usize * 4, &mut line).then_some(line)
    };
    let mut out = [[0; 4]; 64];
    for y in 0..8 {
        let (base, hat) = (row(8, 8 + y)?, row(40, 8 + y)?);
        for x in 0..8 {
            let at = ((x * k + k / 2) * 4) as usize;
            let pick = if hat[at + 3] > 127 { &hat } else { &base };
            out[(y * 8 + x) as usize] = [pick[at], pick[at + 1], pick[at + 2], 255];
        }
    }
    Some(out)
}

/// Resumen del identificador: en la red nunca viaja el nombre.
fn digest(id: &str) -> u64 {
    "lex-client:".bytes().chain(id.bytes()).fold(1_469_598_103_934_665_603, |h, b| (h ^ u64::from(b)).wrapping_mul(1_099_511_628_211))
}

/// Mapas dueños de una lista de jugadores, y los nombres de tu cuenta. Recorrer
/// toda la memoria lleva cerca de un minuto: se deja en cuanto ya no hace falta.
fn locate(needed: impl Fn() -> bool) -> (Vec<usize>, HashSet<String>) {
    let (mut nodes, mut names) = (Vec::new(), HashSet::new());
    let pause = || std::thread::sleep(Duration::from_millis(1));
    each_chunk(|base, q| {
        pause();
        for (i, w) in q.windows(12).enumerate() {
            if w[2] == w[5] && w[3] == w[6] && w[2] != 0 && w[3] != 0 && w[0] > 0x1_0000 && w[1] > 0x1_0000 && w[0] % 8 == 0 && w[9] <= 96 && (15..4096).contains(&w[10]) {
                nodes.push(base + i * 8);
            }
            if w[..4] == HINT
                && let Some(name) = text(base + (i + 4) * 8, 96).filter(|n| !n.is_empty())
            {
                names.insert(name);
            }
        }
        crate::active() && needed()
    });
    // Cada lista es un anillo: sus miembros y cuántos son.
    let mut members: HashMap<usize, u64> = HashMap::new();
    for first in nodes {
        if members.contains_key(&first) || node(first).is_none() {
            continue;
        }
        let (mut ring, mut at) = (Vec::new(), first);
        let closed = loop {
            let next = read::<usize>(at).unwrap_or(0);
            if ring.len() > MOST || read::<usize>(next.wrapping_add(8)) != Some(at) {
                break false;
            }
            ring.push(at);
            at = next;
            if at == first {
                break true;
            }
        };
        if closed && ring.len() >= 2 {
            let n = ring.len() as u64 - 1;
            members.extend(ring.into_iter().map(|r| (r, n)));
        }
    }
    let mut maps = Vec::new();
    if !members.is_empty() {
        // El mapa dueño: {1.0, centinela, cuántos}.
        each_chunk(|base, q| {
            pause();
            for (i, w) in q.windows(3).enumerate() {
                if w[0] as u32 == ONE && members.get(&(w[1] as usize)) == Some(&w[2]) {
                    maps.push(base + (i + 1) * 8);
                }
            }
            crate::active() && needed()
        });
    }
    (maps, names)
}

/// Los jugadores de un mapa, si de verdad lo es.
fn walk(map: usize) -> Option<Vec<Node>> {
    let [one, head, n] = read::<[u64; 3]>(map.checked_sub(8)?)?;
    (one as u32 == ONE && (1..=MOST as u64).contains(&n)).then_some(())?;
    let (mut before, mut at, mut nodes) = (head as usize, read::<usize>(head as usize)?, Vec::new());
    for _ in 0..n {
        let it = node(at)?;
        (it.back == before).then_some(())?;
        (before, at) = (at, it.next);
        nodes.push(it);
    }
    (at == head as usize).then_some(nodes)
}

/// La lista más larga que siga siendo válida.
fn longest(maps: impl Iterator<Item = usize>) -> Vec<Node> {
    maps.filter_map(walk).max_by_key(Vec::len).unwrap_or_default()
}

/// Los caminos desde tu jugador hasta su lista en esta versión del juego: se
/// siguen como punteros y el último número es lo que hay que sumar.
#[derive(Default, Serialize, Deserialize)]
struct Paths {
    stamp: u64,
    paths: Vec<Vec<usize>>,
}

/// Los de las versiones ya conocidas. Si no valen, se buscan otros.
/// 1.26: jugador → mundo → lista.
const KNOWN: [&[usize]; 1] = [&[0x200, 0x4E0, 8]];

fn follow(actor: usize, path: &[usize]) -> Option<usize> {
    let (last, steps) = path.split_last()?;
    let mut at = actor;
    for s in steps {
        at = read::<usize>(at + s).filter(|p| p % 8 == 0)?;
    }
    Some(at + last)
}

/// Lo que se puede leer de un objeto, hasta `most` bytes, en palabras.
fn words(at: usize, most: usize) -> Vec<u64> {
    let mut size = most;
    while size >= 0x100 {
        let mut raw = vec![0u8; size];
        if read_into(at, &mut raw) {
            return raw.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap_or_default())).collect();
        }
        size /= 2;
    }
    Vec::new()
}

/// Cómo llegar de tu jugador a un mapa: uno de sus punteros lleva al mundo y
/// uno de los del mundo, al principio del mapa (8 bytes antes de su anillo). Si
/// no se llega así, pasando por un objeto más.
fn trace(actor: usize, map: usize) -> Vec<Vec<usize>> {
    let goal = (map - 8) as u64;
    let pointers = |at: usize, most: usize| words(at, most).into_iter().enumerate().filter(|(_, v)| v % 8 == 0 && (0x1_0000..0x7FFF_FFFF_0000).contains(v)).map(|(i, v)| (i * 8, v));
    let mut seen = HashSet::from([actor as u64]);
    let mut layer = vec![(Vec::new(), actor as u64)];
    for size in [0x2000, 0x4000, 0x1000] {
        let mut next = Vec::new();
        let mut found = Vec::new();
        for (path, at) in layer {
            for (step, to) in pointers(at as usize, size) {
                let path: Vec<usize> = path.iter().copied().chain([step]).collect();
                if to == goal {
                    found.push([path, vec![8]].concat());
                } else if next.len() < 60_000 && seen.insert(to) {
                    next.push((path, to));
                }
            }
        }
        if !found.is_empty() {
            return found;
        }
        layer = next;
    }
    Vec::new()
}

/// Los LeX de una misma red se reconocen sin ningún servidor de por medio.
#[derive(Default)]
struct Lan {
    socket: Option<UdpSocket>,
    tried: bool,
    seen: HashMap<u64, f64>,
    told: f64,
}

const PORT: u16 = 19190;
const HERE: &[u8; 8] = b"LEXHERE1";

impl Lan {
    fn tick(&mut self, own: Option<u64>, now: f64) {
        if !std::mem::replace(&mut self.tried, true) {
            self.socket = shared_socket().ok();
        }
        let Some(s) = &self.socket else { return };
        let mut packet = [0u8; 16];
        for _ in 0..64 {
            match s.recv(&mut packet) {
                Ok(16) if packet[..8] == *HERE && self.seen.len() < 256 => _ = self.seen.insert(u64::from_le_bytes(packet[8..].try_into().unwrap_or_default()), now),
                Ok(_) => {}
                Err(_) => break,
            }
        }
        self.seen.retain(|_, at| now - *at < 15.0);
        if let Some(own) = own.filter(|_| now - self.told >= 3.0) {
            self.told = now;
            let mut packet = [0u8; 16];
            packet[..8].copy_from_slice(HERE);
            packet[8..].copy_from_slice(&own.to_le_bytes());
            _ = s.send_to(&packet, ("255.255.255.255", PORT));
        }
    }
}

/// Socket que comparte el puerto con otros LeX abiertos en el mismo equipo.
fn shared_socket() -> std::io::Result<UdpSocket> {
    use std::os::windows::io::FromRawSocket;
    use windows::Win32::Networking::WinSock::*;
    // La biblioteca estándar arranca WinSock al crear su primer socket.
    drop(UdpSocket::bind("127.0.0.1:0")?);
    let s = unsafe {
        let s = socket(AF_INET.0.into(), SOCK_DGRAM, IPPROTO_UDP.0).map_err(std::io::Error::other)?;
        let yes = 1i32.to_ne_bytes();
        setsockopt(s, SOL_SOCKET, SO_REUSEADDR, Some(&yes));
        let at = SOCKADDR_IN { sin_family: AF_INET, sin_port: PORT.to_be(), ..Default::default() };
        if bind(s, (&raw const at).cast(), size_of::<SOCKADDR_IN>() as i32) != 0 {
            closesocket(s);
            return Err(std::io::Error::last_os_error());
        }
        UdpSocket::from_raw_socket(s.0 as u64)
    };
    s.set_broadcast(true)?;
    s.set_nonblocking(true)?;
    Ok(s)
}

/// Quién apunta a cada mapa, y desde qué objeto de tu jugador se llega a él.
#[cfg(feature = "dev")]
pub fn around_the_map(actor: usize) -> String {
    let (maps, _) = locate(|| true);
    let pointer = |v: &u64| v % 8 == 0 && (0x1_0000..0x7FFF_FFFF_0000).contains(v);
    let mut out = String::new();
    for map in maps {
        let mut owners: Vec<(usize, usize)> = Vec::new();
        each_chunk(|base, q| {
            owners.extend(q.iter().enumerate().filter(|(_, v)| (map as u64 - 0x40..=map as u64).contains(v)).map(|(i, v)| (base + i * 8, map - *v as usize)));
            true
        });
        out += &format!("mapa {map:x}, {:?} jugadores, le apuntan {:x?}\n", walk(map).map(|n| n.len()), owners);
        let first: Vec<(usize, u64)> = words(actor, 0x2000).into_iter().enumerate().filter(|(_, v)| pointer(v)).collect();
        let near = |p: usize| owners.iter().filter(move |(a, _)| (p..p + 0x8000).contains(a)).map(move |(a, w)| (a - p, *w));
        for (i, p) in &first {
            let table = read::<u64>(*p as usize).unwrap_or(0);
            for (at, more) in near(*p as usize) {
                out += &format!("  [{:x}, {at:x}, {more:x}] tabla {table:x}\n", i * 8);
            }
        }
        let mut seen = HashSet::new();
        for (i, p) in &first {
            for (j, q) in words(*p as usize, 0x3000).into_iter().enumerate().filter(|(_, v)| pointer(v)) {
                if seen.insert(q) {
                    let table = read::<u64>(q as usize).unwrap_or(0);
                    for (at, more) in near(q as usize).filter(|n| n.0 < 0x3000 && table >> 40 == 0x7F) {
                        out += &format!("  [{:x}, {:x}, {at:x}, {more:x}] tabla {table:x}\n", i * 8, j * 8);
                    }
                }
            }
        }
    }
    out
}

/// Lo que guarda el juego de la skin de cada uno.
#[cfg(feature = "dev")]
pub fn skins(actor: usize) -> String {
    let mut out = String::new();
    for path in KNOWN {
        let Some(map) = follow(actor, path) else { continue };
        let mut at = read::<[usize; 2]>(map - 8).map_or(0, |m| m[1]);
        at = read(at).unwrap_or(0);
        for n in walk(map).unwrap_or_default() {
            let raw = words(at, 0x200);
            out += &format!("{} {at:x} skin {:x}\n  nodo {:x?}\n", n.name, n.skin, &raw[15.min(raw.len())..40.min(raw.len())]);
            for (i, w) in words(n.skin, 0x400).iter().enumerate().take(0x60) {
                let said = text(n.skin + i * 8, 200).filter(|t| t.len() > 2);
                if let Some(t) = said {
                    out += &format!("  +{:x} «{}»\n", i * 8, t.chars().take(90).collect::<String>());
                } else if (i * 8 >= 0x70 && i * 8 < 0xD0) || i < 4 {
                    out += &format!("  +{:x} {w:x}\n", i * 8);
                }
            }
            at = n.next;
        }
        break;
    }
    out
}

/// Lo que hace falta recordar entre una vuelta y otra.
struct Finder {
    file: PathBuf,
    known: Paths,
    /// Mapas encontrados buscando por toda la memoria.
    maps: Vec<usize>,
    /// Nombres de tu cuenta.
    names: HashSet<String>,
    own_id: String,
    /// Cara de cada uno y de qué skin salió.
    faces: HashMap<String, (usize, (usize, u32), Face)>,
    /// De dónde salió tu skin, y dónde se guarda.
    skin: (usize, (usize, u32)),
    skin_file: PathBuf,
    next: f64,
    wait: f64,
}

/// Quién eres ahora mismo en la partida, o 0 si aún no se sabe.
fn you() -> usize {
    NAME_AT.lock().unwrap_or_else(|e| e.into_inner()).0
}

/// En esta lista estás tú.
fn right(actor: usize, nodes: &[Node]) -> bool {
    print_at(actor).is_none_or(|m| nodes.iter().any(|n| print_of(&n.name) == m))
}

/// La lista a la que se llega desde tu jugador.
fn reached(actor: usize, learnt: &[Vec<usize>]) -> Option<Vec<Node>> {
    let all = KNOWN.iter().copied().chain(learnt.iter().map(Vec::as_slice));
    (actor != 0).then(|| all.filter_map(|p| walk(follow(actor, p)?)).find(|n| right(actor, n)))?
}

/// Lo que se espera a los caminos directos antes de buscar por toda la memoria.
const PATIENCE: f64 = 6.0;

impl Finder {
    /// La lista de ahora mismo, o vacía si no se sabe dónde está.
    fn look(&mut self, now: f64) -> Vec<Node> {
        let actor = you();
        if let Some(nodes) = reached(actor, &self.known.paths) {
            return nodes;
        }
        let nodes = longest(self.maps.iter().copied());
        if !nodes.is_empty() {
            return nodes;
        }
        if now < self.next {
            return Vec::new();
        }
        let paths = &self.known.paths;
        let (maps, names) = crate::log::guard("lista de jugadores", || locate(|| reached(you(), paths).is_none())).unwrap_or_default();
        self.names.extend(names);
        self.next = crate::now() + self.wait;
        self.wait = f64::min(self.wait * 2.0, 60.0);
        let actor = you();
        if let Some(nodes) = reached(actor, &self.known.paths) {
            return nodes;
        }
        if actor != 0 {
            for map in maps.iter().filter(|m| walk(**m).is_some_and(|n| right(actor, &n))) {
                let new = trace(actor, *map);
                info!("lista de jugadores: {} caminos {:x?}", new.len(), &new[..new.len().min(6)]);
                self.known.paths.extend(new);
            }
            self.known.paths.sort_by_key(Vec::len);
            self.known.paths.dedup();
            self.known.paths.truncate(48);
            if !self.known.paths.is_empty()
                && let Ok(json) = serde_json::to_vec(&self.known)
            {
                _ = lex_core::config::write_atomic(&self.file, &json);
            }
        }
        self.maps = maps;
        longest(self.maps.iter().copied())
    }

    fn people(&mut self, nodes: Vec<Node>, lan: &Lan) -> Vec<Online> {
        let own_print = print_at(you());
        let (mut fresh, mut seen) = (Vec::with_capacity(nodes.len()), BTreeSet::new());
        for n in nodes {
            let name = clean(&n.name);
            let id = if n.id.is_empty() { n.name.clone() } else { n.id };
            if name.is_empty() || !seen.insert(id.clone()) {
                continue;
            }
            let print = print_of(&n.name);
            // Tu propia huella dice cuál eres aunque no se sepa tu cuenta.
            let me = self.names.contains(&n.name) || own_print == Some(print) || (!self.own_id.is_empty() && id == self.own_id);
            if me && self.own_id != id {
                self.own_id = id.clone();
                *OWN.lock().unwrap_or_else(|e| e.into_inner()) = name.clone();
                // El launcher lo enseña sobre tu personaje. En algunos
                // servidores va con adornos: esos no se guardan.
                if name.chars().all(|c| c.is_alphanumeric() || c == ' ' || c == '_' || c == '#') {
                    let text = serde_json::json!({ "nombre": name }).to_string();
                    let at = self.skin_file.with_file_name("jugador.json");
                    if std::fs::read(&at).ok().as_deref() != Some(text.as_bytes()) {
                        _ = lex_core::config::write_atomic(&at, text.as_bytes());
                    }
                }
            }
            if me
                && let Some(at) = picture(n.skin).filter(|at| self.skin != (n.skin, *at))
                && let Some(p) = whole(n.skin, at)
            {
                self.skin = (n.skin, at);
                let png = body::encode(&p);
                if std::fs::read(&self.skin_file).ok().as_ref() != Some(&png) {
                    _ = lex_core::config::write_atomic(&self.skin_file, &png);
                }
                set_own_skin(p, slim(n.skin));
            }
            let face = match (self.faces.get(&id), picture(n.skin)) {
                (Some((skin, at, f)), Some(now)) if *skin == n.skin && *at == now => Some(*f),
                (_, Some(now)) => face(now).inspect(|f| _ = self.faces.insert(id.clone(), (n.skin, now, *f))),
                (old, None) => old.map(|o| o.2),
            };
            let lex = me || lan.seen.contains_key(&digest(&id));
            fresh.push(Online { name, id, print, me, lex, face });
        }
        if self.faces.len() > 2000 {
            self.faces.clear();
        }
        fresh.sort_by_key(|p| (!p.lex, p.name.to_lowercase()));
        fresh
    }
}

/// `dir`: dónde se guarda lo aprendido. `stamp`: qué versión del juego es.
pub fn start(dir: &Path, stamp: u64) {
    let file = dir.join("lista.json");
    let known = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice::<Paths>(&b).ok()).filter(|p| p.stamp == stamp).unwrap_or(Paths { stamp, paths: Vec::new() });
    std::thread::spawn(move || {
        _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL) };
        let steve = crate::app::content().and_then(|c| std::fs::read(c.join("data/skin_packs/vanilla/steve.png")).ok());
        if let Some(face) = steve.as_ref().and_then(|b| face_in(b)) {
            _ = PLAIN.set(face);
        }
        let skin_file = file.with_file_name("skin.png");
        if let Some(p) = std::fs::read(&skin_file).ok().and_then(|b| body::decode(&b)).or_else(|| steve.and_then(|b| body::decode(&b))) {
            set_own_skin(p, None);
        }
        // Cómo te llamabas la última vez, hasta que se lea la lista.
        if let Some(name) = std::fs::read(skin_file.with_file_name("jugador.json")).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()?["nombre"].as_str().map(clean)) {
            *OWN.lock().unwrap_or_else(|e| e.into_inner()) = name;
        }
        let mut f = Finder { file, known, maps: Vec::new(), names: HashSet::new(), own_id: String::new(), faces: HashMap::new(), skin: (0, (0, 0)), skin_file, next: 0.0, wait: 3.0 };
        let (mut lan, mut due) = (Lan::default(), 0.0);
        while crate::active() {
            std::thread::sleep(Duration::from_millis(30));
            let now = crate::now();
            let wanted = WANTED.load(Ordering::Relaxed);
            let idle = now - wanted as f64 / 1000.0;
            if wanted == 0 || idle > 12.0 {
                // Fuera del mundo: la próxima partida tendrá otra lista.
                (f.next, f.wait) = (now + PATIENCE, 3.0);
                f.maps.clear();
                LIST.lock().unwrap_or_else(|e| e.into_inner()).clear();
                continue;
            }
            let empty = LIST.lock().unwrap_or_else(|e| e.into_inner()).is_empty();
            if idle > 1.5 || (now < due && !empty && !WATCHED.swap(false, Ordering::Relaxed)) {
                continue;
            }
            due = now + 0.4;
            let nodes = f.look(now);
            if !nodes.is_empty() {
                let fresh = f.people(nodes, &lan);
                *LIST.lock().unwrap_or_else(|e| e.into_inner()) = fresh;
            }
            lan.tick((!f.own_id.is_empty()).then(|| digest(&f.own_id)), now);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_lose_their_colours() {
        assert_eq!(clean("§c[VIP]§r Steve\nVida 20"), "[VIP] Steve");
        assert_eq!(clean("Alex"), "Alex");
    }

    #[test]
    fn the_digest_does_not_contain_the_name() {
        assert_ne!(digest("Steve"), digest("Alex"));
        assert_eq!(digest("Steve"), digest("Steve"));
    }

    #[test]
    fn your_face_is_cut_from_your_skin() {
        let mut p = Picture::new(128, 128);
        for (i, c) in p.px.iter_mut().enumerate() {
            let (x, y) = (i % 128 / 2, i / 128 / 2);
            // La cara, y encima solo media visera.
            *c = if (40..44).contains(&x) && (8..16).contains(&y) { [9, 9, 9, 255] } else if x < 32 { [x as u8, y as u8, 0, 255] } else { [0; 4] };
        }
        let face = face_of(&p);
        assert_eq!((face[0], face[3], face[4], face[63]), ([9, 9, 9, 255], [9, 9, 9, 255], [12, 8, 0, 255], [15, 15, 0, 255]));
    }

    #[test]
    fn the_print_is_the_one_of_the_game() {
        // Leída en el juego junto a ese jugador.
        assert_eq!(print_of("Koji"), 0xc219_717e_2ca7_0b10);
    }

    #[test]
    fn the_list_is_reached_from_your_player() {
        let words = |s: &str| {
            let mut b = [0u8; 16];
            b[..s.len()].copy_from_slice(s.as_bytes());
            [u64::from_le_bytes(b[..8].try_into().unwrap()), u64::from_le_bytes(b[8..].try_into().unwrap()), s.len() as u64, 15]
        };
        let names = ["Yo mismo", "§aAna", "Beto"];
        // El anillo: un centinela y un nodo por jugador.
        let ring: &mut [Raw] = Box::leak(vec![[0; 25]; 4].into_boxed_slice());
        let at: Vec<u64> = (0..4).map(|i| (&raw const ring[i]) as u64).collect();
        for i in 0..4 {
            (ring[i][0], ring[i][1]) = (at[(i + 1) % 4], at[(i + 3) % 4]);
            if i > 0 {
                for k in [2, 3, 5, 6] {
                    ring[i][k] = (i * 10 + (k + 1) % 3) as u64 + 1;
                }
                (ring[i][5], ring[i][6]) = (ring[i][2], ring[i][3]);
                ring[i][7..11].copy_from_slice(&words(names[i - 1]));
                ring[i][11..15].copy_from_slice(&words(&format!("{i}")));
            }
        }
        // Tu jugador apunta al mundo y el mundo, al mapa.
        let holder: &mut [u64] = Box::leak(vec![u64::from(ONE), at[0], 3, 0].into_boxed_slice());
        let level: &mut [u64] = Box::leak(vec![0u64; 0x800].into_boxed_slice());
        level[0x9C] = holder.as_ptr() as u64;
        let actor: &mut [u64] = Box::leak(vec![0u64; 0x400].into_boxed_slice());
        actor[0x40] = level.as_ptr() as u64;
        let (me, map) = (actor.as_ptr() as usize, holder.as_ptr() as usize + 8);
        assert_eq!(walk(map).unwrap().iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), names);
        assert!(trace(me, map).contains(&KNOWN[0].to_vec()));
        assert_eq!(follow(me, KNOWN[0]), Some(map));
        // Con un objeto en medio también se encuentra.
        let middle: &mut [u64] = Box::leak(vec![0u64; 0x400].into_boxed_slice());
        middle[5] = level.as_ptr() as u64;
        actor[0x40] = middle.as_ptr() as u64;
        // (Los objetos de la prueba están seguidos: por uno se llega también al otro.)
        assert!(trace(me, map).contains(&vec![0x200, 0x28, 0x4E0, 8]));
        // Un mapa roto o de otra cosa no se confunde con la lista.
        holder[2] = 2;
        assert!(walk(map).is_none());
        assert!(walk(me).is_none());
    }

    #[test]
    fn a_rank_does_not_hide_the_name() {
        assert!(same("[VIP] Steve", "Steve") && same("Steve", "ROJO Steve ♥") && same("Juan Perez", "[A] Juan Perez"));
        assert!(!same("Steve_2008", "Steve") && !same("Stevens", "Steve") && !same("Al", "[A] Al"));
    }

    #[test]
    fn a_name_is_read_from_the_same_place_in_everyone() {
        let actor = |name: &str| {
            let mut body = vec![0u64; 0x500].into_boxed_slice();
            let mut b = [0u8; 16];
            b[..name.len()].copy_from_slice(name.as_bytes());
            body[0x180] = u64::from_le_bytes(b[..8].try_into().unwrap());
            body[0x181] = u64::from_le_bytes(b[8..].try_into().unwrap());
            (body[0x182], body[0x183]) = (name.len() as u64, 15);
            Box::leak(body).as_ptr() as usize
        };
        let me = actor("Yo mismo");
        assert_eq!(own_text(me, "Yo mismo"), Some(0xC00));
        assert_eq!(own_text(me, "Otro"), None);
        assert_eq!(own_text(me, ""), None);
        *OWN.lock().unwrap() = "Yo mismo".into();
        learn(me);
        assert_eq!(called(actor("§aRival")).as_deref(), Some("Rival"));
    }
}
