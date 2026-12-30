//! Quién hay en la partida: nombre, cara y si juega con LeX en tu red.
//!
//! El juego guarda la lista en un mapa cuyos nodos forman una cadena. Se llega a
//! él desde tu propio jugador siguiendo unos pocos punteros, así que está lista
//! nada más entrar. Qué punteros son se aprende una vez por versión del juego,
//! buscando el mapa por su forma en un hilo de poca prioridad, y se guarda.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::net::UdpSocket;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use lex_cosmetics::body;
use lex_cosmetics::model::Picture;
use lex_cosmetics::stage::Skin;

use super::memory::{each_chunk, pointer, reach, read, read_into, text, text_of};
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

/// Nodo de la lista, en palabras de 8 bytes: siguiente, huella, UUID, id de
/// entidad, UUID otra vez, nombre (7), XUID (10)… y, más adelante, la skin.
type Raw = [u64; 32];
const NAME: usize = 7;
const XUID: usize = 10;
const MOST: usize = 400;
/// «GamertagHint»; justo detrás va el nombre de la cuenta.
const HINT: [u64; 3] = {
    let t = b"\x18GamertagHint\0\0\0";
    let mut w = [0u64; 3];
    let mut i = 0;
    while i < 16 {
        w[i / 8] |= (t[i] as u64) << (i % 8 * 8);
        i += 1;
    }
    w
};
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
/// Lo mismo para la huella del nombre. Si no se sabe de antemano, se aprende la
/// primera vez que tu jugador lleva la de alguien de la lista.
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

/// Busca en tu jugador la huella de uno de esos nombres.
fn learn_print(me: usize, names: &[&str]) {
    if PRINT_AT.load(Ordering::Relaxed) != 0 || me == 0 {
        return;
    }
    let prints: HashSet<u64> = names.iter().map(|n| print_of(n)).collect();
    let mut hits = words(me, 0x2000).into_iter().enumerate().filter(|(_, w)| prints.contains(w)).map(|(i, _)| i * 8);
    if let Some(at) = hits.next() {
        info!("huella de los nombres en {at:#x}");
        PRINT_AT.store(at, Ordering::Relaxed);
    }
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
    if own.is_empty() {
        return None;
    }
    let body = words(me, 0x2000);
    body.windows(3).position(|w| text_of([w[0], w[1], w[2]], 256).is_some_and(|t| clean(&t) == own)).map(|i| i * 8)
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
    name: String,
    id: String,
    skin: usize,
}

/// Lo que tienen en común todos los nodos de una lista de jugadores. Se pregunta por cada
/// sitio de la memoria: aquí solo va lo que se sabe sin seguir ningún puntero.
fn looks_like_a_node(w: &[u64]) -> bool {
    // El nombre: corto, con lo que mide delante, o largo, con lo que mide detrás.
    let named = if w[NAME] & 1 == 0 { (2..=44).contains(&(w[NAME] & 0xFF)) } else { (1..=96).contains(&w[NAME + 1]) && pointer(w[NAME + 2]).is_some() };
    w[2] != 0 && w[3] != 0 && w[2] == w[5] && w[3] == w[6] && w[2] != w[3] && w[1] != 0 && named && (w[0] == 0 || pointer(w[0]).is_some())
}

fn node(at: usize) -> Option<Node> {
    // Al final de la memoria puede no caber entero.
    let w: Raw = read(at).or_else(|| read::<[u64; 24]>(at).map(|w| std::array::from_fn(|i| w.get(i).copied().unwrap_or(0))))?;
    looks_like_a_node(&w).then_some(())?;
    let part = |i: usize| [w[i], w[i + 1], w[i + 2]];
    let name = text_of(part(NAME), 96)?;
    let id = text_of(part(XUID), 96).unwrap_or_default();
    // El puntero a la skin es el primero que lleva a una imagen de skin.
    let skin = w[XUID + 3..].iter().filter_map(|v| pointer(*v)).find(|p| picture(*p).is_some()).unwrap_or(0);
    Some(Node { next: if w[0] == 0 { 0 } else { pointer(w[0])? }, name, id, skin })
}

/// Dónde está la imagen dentro de una skin: se aprende con la primera.
static IMAGE: AtomicUsize = AtomicUsize::new(0);

/// Dónde están los píxeles de una skin y cuánto mide de ancho.
fn picture(skin: usize) -> Option<(usize, u32)> {
    let known = IMAGE.load(Ordering::Relaxed);
    if known != 0 {
        return picture_at(skin + known);
    }
    let found = (0x40..0xC0).step_by(8).find_map(|i| Some((i, picture_at(skin + i)?)))?;
    IMAGE.store(found.0, Ordering::Relaxed);
    Some(found.1)
}

/// Formato, ancho, alto, fondo, …, los datos, quién los borra y lo que ocupan.
fn picture_at(at: usize) -> Option<(usize, u32)> {
    let [_, w, h, _] = read::<[u32; 4]>(at)?;
    if !((64..=1024).contains(&w) && w % 64 == 0 && (h == w || h * 2 == w)) {
        return None;
    }
    let rest = read::<[u64; 4]>(at + 0x10)?;
    let size = rest.iter().position(|v| *v == u64::from(w) * u64::from(h) * 4)?;
    Some((rest[..size].iter().find_map(|v| pointer(*v))?, w))
}

/// Tu skin, para verte con los cosméticos puestos. Se guarda para tenerla también
/// antes de entrar a un mundo.
static SKIN: Mutex<Option<Arc<Skin>>> = Mutex::new(None);
pub fn own_skin() -> Option<Arc<Skin>> {
    SKIN.lock().unwrap_or_else(|e| e.into_inner()).clone()
}
fn set_own_skin(p: Picture, known: bool) {
    YOURS.store(known, Ordering::Release);
    *SKIN.lock().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(Skin::new(p)));
}

/// Es la tuya de verdad, y no la de Steve a falta de otra.
static YOURS: AtomicBool = AtomicBool::new(false);
pub fn known_skin() -> Option<Arc<Skin>> {
    own_skin().filter(|_| YOURS.load(Ordering::Acquire))
}

/// Una skin entera, tal como la tiene el juego.
fn whole(skin: usize, (data, w): (usize, u32)) -> Option<Picture> {
    let h = read::<u32>(skin + IMAGE.load(Ordering::Relaxed) + 8)?;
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

/// Mapas dueños de una lista de jugadores, y los nombres de tu cuenta. Recorre toda la
/// memoria: se deja en cuanto ya no hace falta.
fn locate(needed: impl Fn() -> bool) -> (Vec<usize>, HashSet<String>) {
    let (mut nodes, mut names) = (Vec::new(), HashSet::new());
    each_chunk(|base, q| {
        for (i, w) in q.windows(XUID).enumerate() {
            if looks_like_a_node(w) {
                nodes.push(base + i * 8);
            }
            if w[..2] == HINT[..2]
                && let Some(name) = text(base + (i + 3) * 8, 96).filter(|n| !n.is_empty())
            {
                names.insert(name);
            }
        }
        crate::active() && needed()
    });
    let heads = chains(&nodes);
    info!("buscando la lista de jugadores: {} fichas, {} cadenas, {} cuentas", nodes.len(), heads.len(), names.len());
    let mut maps = Vec::new();
    if !heads.is_empty() {
        // El mapa dueño: {el primero, cuántos, 1.0}.
        each_chunk(|base, q| {
            for (i, w) in q.windows(3).enumerate() {
                if w[2] as u32 == ONE && pointer(w[0]).is_some_and(|p| heads.get(&p) == Some(&w[1])) {
                    maps.push(base + i * 8);
                }
            }
            crate::active() && needed()
        });
    }
    (maps, names)
}

/// El primero de cada cadena de nodos y cuántos tiene.
fn chains(nodes: &[usize]) -> HashMap<usize, u64> {
    let real: HashMap<usize, usize> = nodes.iter().filter_map(|at| Some((*at, node(*at)?.next))).collect();
    let inside: HashSet<usize> = real.values().copied().collect();
    let mut out = HashMap::new();
    for first in real.keys().filter(|at| !inside.contains(at)) {
        let (mut at, mut n) = (*first, 0);
        while at != 0 && n <= MOST {
            let Some(next) = real.get(&at) else { break };
            (at, n) = (*next, n + 1);
        }
        if at == 0 {
            out.insert(*first, n as u64);
        }
    }
    out
}

/// Los jugadores de un mapa, si de verdad lo es.
fn walk(map: usize) -> Option<Vec<Node>> {
    let [first, n, one] = read::<[u64; 3]>(map)?;
    (one as u32 == ONE && (1..=MOST as u64).contains(&n)).then_some(())?;
    let (mut at, mut nodes) = (pointer(first)?, Vec::new());
    for _ in 0..n {
        // Un servidor puede meter alguno raro, sin nombre: se salta, y los demás siguen ahí.
        let it = node(at);
        at = match &it {
            Some(it) => it.next,
            None => match read::<u64>(at)? {
                0 => 0,
                next => pointer(next)?,
            },
        };
        nodes.extend(it);
    }
    (at == 0 && !nodes.is_empty() && nodes.len() * 2 >= n as usize).then_some(nodes)
}

/// La lista más larga que siga siendo válida.
fn longest(maps: impl Iterator<Item = usize>) -> Vec<Node> {
    maps.filter_map(walk).max_by_key(Vec::len).unwrap_or_default()
}

/// Los caminos desde tu jugador hasta su lista en esta versión del juego: se
/// siguen como punteros y el último número es lo que hay que sumar.
#[derive(Default)]
struct Paths {
    stamp: u64,
    paths: Vec<Vec<usize>>,
}

impl Paths {
    fn load(file: &Path, stamp: u64) -> Paths {
        let read = || {
            let j: serde_json::Value = serde_json::from_slice(&std::fs::read(file).ok()?).ok()?;
            let path = |p: &serde_json::Value| p.as_array()?.iter().map(|s| Some(s.as_u64()? as usize)).collect();
            (j["stamp"].as_u64()? == stamp).then(|| j["paths"].as_array().map(|all| all.iter().filter_map(path).collect()))?
        };
        Paths { stamp, paths: read().unwrap_or_default() }
    }

    fn save(&self, file: &Path) {
        if !self.paths.is_empty() {
            let text = serde_json::json!({ "stamp": self.stamp, "paths": self.paths }).to_string();
            _ = lex_core::config::write_atomic(file, text.as_bytes());
        }
    }
}

/// Los de las versiones ya conocidas. Si no valen, se buscan otros.
/// 1.26: jugador → mundo → lista.
const KNOWN: [&[usize]; 1] = [&[0x1F0, 0x4A0, 0x10]];

fn follow(actor: usize, path: &[usize]) -> Option<usize> {
    let (last, steps) = path.split_last()?;
    let mut at = actor;
    for s in steps {
        at = pointer(read(at + s)?)?;
    }
    Some(at + last)
}

/// Lo que se puede leer de un objeto, hasta `most` bytes, en palabras.
fn words(at: usize, most: usize) -> Vec<u64> {
    let mut size = reach(at, most) & !7;
    while size >= 0x100 {
        let mut raw = vec![0u8; size];
        if read_into(at, &mut raw) {
            return raw.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap_or_default())).collect();
        }
        size /= 2;
    }
    Vec::new()
}

/// Lo más lejos del principio de su dueño que puede estar el mapa.
const INSIDE: usize = 0x80;

/// Cómo llegar de tu jugador a un mapa: uno de sus punteros lleva al mundo y
/// uno de los del mundo, a quien tiene el mapa. Si no se llega así, pasando por un
/// objeto más.
fn trace(actor: usize, map: usize) -> Vec<Vec<usize>> {
    let pointers = |at: usize, most: usize| words(at, most).into_iter().enumerate().filter_map(|(i, v)| Some((i * 8, pointer(v)?)));
    let mut seen = HashSet::from([actor]);
    let mut layer = vec![(Vec::new(), actor)];
    for size in [0x2000, 0x4000, 0x1000] {
        let (mut next, mut found) = (Vec::new(), Vec::new());
        for (path, at) in layer {
            for (step, to) in pointers(at, size) {
                let path: Vec<usize> = path.iter().copied().chain([step]).collect();
                if to <= map && map - to < INSIDE {
                    found.push([path, vec![map - to]].concat());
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
            self.socket = crate::sys::shared_socket(PORT).ok();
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

/// La lista a la que se llega desde tu jugador. En los servidores tu cartel puede no
/// llamarse como tú en la lista: por los caminos ya conocidos no hace falta que cuadre.
fn reached(actor: usize, learnt: &[Vec<usize>]) -> Option<Vec<Node>> {
    let known = || KNOWN.iter().find_map(|p| walk(follow(actor, p)?));
    let learnt = || learnt.iter().filter_map(|p| walk(follow(actor, p)?)).find(|n| right(actor, n));
    (actor != 0).then(|| known().or_else(learnt))?
}

/// Lo que se espera a los caminos directos antes de buscar por toda la memoria.
const PATIENCE: f64 = 6.0;

impl Finder {
    /// La lista de ahora mismo, o vacía si no se sabe dónde está.
    fn look(&mut self, now: f64) -> Vec<Node> {
        if let Some(nodes) = reached(you(), &self.known.paths) {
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
        // Recorrer toda la memoria le quita tiempo al juego: cada vez menos a menudo.
        self.wait = f64::min(self.wait * 5.0, 600.0);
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
            self.known.save(&self.file);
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
            let me = self.names.contains(&n.name) || self.names.contains(&name) || own_print == Some(print) || (!self.own_id.is_empty() && id == self.own_id);
            if me && self.own_id != id {
                self.own_id = id.clone();
                *OWN.lock().unwrap_or_else(|e| e.into_inner()) = name.clone();
                // En algunos servidores va con adornos: esos no se guardan.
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
                set_own_skin(p, true);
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
    let known = Paths::load(&file, stamp);
    std::thread::spawn(move || {
        crate::sys::in_background();
        let steve = crate::pack::content().and_then(|c| std::fs::read(c.join("data/skin_packs/vanilla/steve.png")).ok());
        if let Some(face) = steve.as_ref().and_then(|b| face_in(b)) {
            _ = PLAIN.set(face);
        }
        let skin_file = file.with_file_name("skin.png");
        if let Some(p) = std::fs::read(&skin_file).ok().and_then(|b| body::decode(&b)) {
            set_own_skin(p, true);
        } else if let Some(p) = steve.and_then(|b| body::decode(&b)) {
            set_own_skin(p, false);
        }
        // Cómo te llamabas la última vez, hasta que se lea la lista.
        if let Some(name) = std::fs::read(skin_file.with_file_name("jugador.json")).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()?["nombre"].as_str().map(clean)) {
            *OWN.lock().unwrap_or_else(|e| e.into_inner()) = name;
        }
        let names = HashSet::from_iter(Some(own_name()).filter(|n| !n.is_empty()));
        let mut f = Finder { file, known, maps: Vec::new(), names, own_id: String::new(), faces: HashMap::new(), skin: (0, (0, 0)), skin_file, next: 0.0, wait: 3.0 };
        let (mut lan, mut due) = (Lan::default(), 0.0);
        while crate::active() {
            let now = crate::now();
            let wanted = WANTED.load(Ordering::Relaxed);
            let idle = now - wanted as f64 / 1000.0;
            // Fuera de un mundo no hay prisa, y la batería lo agradece.
            std::thread::sleep(Duration::from_millis(if wanted == 0 || idle > 1.5 { 200 } else { 30 }));
            if wanted == 0 || idle > 12.0 {
                // La próxima partida tendrá otra lista.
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
                let names: Vec<&str> = nodes.iter().map(|n| n.name.as_str()).collect();
                learn_print(you(), &names);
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
    fn a_rank_does_not_hide_the_name() {
        assert!(same("[VIP] Steve", "Steve") && same("Steve", "ROJO Steve ♥") && same("Juan Perez", "[A] Juan Perez"));
        assert!(!same("Steve_2008", "Steve") && !same("Stevens", "Steve") && !same("Al", "[A] Al"));
    }

    /// Un texto corto, como lo guarda el juego en el celular.
    fn short(s: &str) -> [u64; 3] {
        let mut b = [0u8; 24];
        b[0] = (s.len() as u8) << 1;
        b[1..=s.len()].copy_from_slice(s.as_bytes());
        std::array::from_fn(|i| u64::from_le_bytes(b[i * 8..][..8].try_into().unwrap()))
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
    fn the_hint_is_written_like_the_game_does() {
        assert_eq!(HINT, short("GamertagHint"));
    }

    #[test]
    fn the_list_is_reached_from_your_player() {
        let names = ["Yo mismo", "§aAna", "Beto"];
        // Una skin de 64×64 con la cara de un color.
        let pixels: &mut [u32] = Box::leak(vec![0xFF30_2010u32; 64 * 64].into_boxed_slice());
        let skin: &mut [u64] = Box::leak(vec![0u64; 40].into_boxed_slice());
        skin[0x60 / 8] = 64 << 32 | 4;
        skin[0x68 / 8] = 1 << 32 | 64;
        // Entre la imagen y lo que ocupa va quién la borra, que es del programa.
        (skin[0x78 / 8], skin[0x80 / 8], skin[0x88 / 8]) = (pixels.as_ptr() as u64, 0x70_B6D1_2E98, 64 * 64 * 4);
        // La cadena: un nodo por jugador.
        let chain: &mut [Raw] = Box::leak(vec![[0; 32]; 3].into_boxed_slice());
        let at: Vec<u64> = (0..3).map(|i| (&raw const chain[i]) as u64).collect();
        for i in 0..3 {
            let n = i as u64 * 10;
            chain[i][..NAME].copy_from_slice(&[at.get(i + 1).copied().unwrap_or(0), n + 9, n + 1, n + 2, n + 3, n + 1, n + 2]);
            chain[i][NAME..NAME + 3].copy_from_slice(&short(names[i]));
            chain[i][XUID..XUID + 3].copy_from_slice(&short(&format!("{i}")));
            chain[i][21] = skin.as_ptr() as u64;
        }
        // Tu jugador apunta al mundo y el mundo, a quien tiene el mapa.
        let holder: &mut [u64] = Box::leak(vec![0, 16, at[0], 3, u64::from(ONE), 0].into_boxed_slice());
        let level: &mut [u64] = Box::leak(vec![0u64; 0x800].into_boxed_slice());
        level[0x9C] = holder.as_ptr() as u64;
        let actor: &mut [u64] = Box::leak(vec![0u64; 0x400].into_boxed_slice());
        actor[0x40] = level.as_ptr() as u64;
        actor[0x70] = print_of(names[0]);
        actor[0x90..0x93].copy_from_slice(&short(names[0]));
        let (me, map) = (actor.as_ptr() as usize, (&raw const holder[2]) as usize);

        let found = walk(map).unwrap();
        assert_eq!(found.iter().map(|n| (n.name.as_str(), n.id.as_str())).collect::<Vec<_>>(), [("Yo mismo", "0"), ("§aAna", "1"), ("Beto", "2")]);
        assert_eq!(picture(found[1].skin), Some((pixels.as_ptr() as usize, 64)));
        assert_eq!(face(picture(found[1].skin).unwrap()).unwrap()[0], [0x10, 0x20, 0x30, 0xFF]);
        assert!(whole(found[0].skin, picture(found[0].skin).unwrap()).is_some());
        let nodes: Vec<usize> = at.iter().map(|a| *a as usize).collect();
        assert_eq!(chains(&nodes), HashMap::from([(nodes[0], 3)]));

        assert!(trace(me, map).contains(&vec![0x200, 0x4E0, 0x10]));
        assert_eq!(follow(me, &[0x200, 0x4E0, 0x10]), Some(map));
        // Dónde lleva cada jugador su nombre también se aprende.
        assert_eq!(own_text(me, "Yo mismo"), Some(0x90 * 8));
        learn_print(me, &names);
        assert_eq!((PRINT_AT.load(Ordering::Relaxed), print_at(me)), (0x70 * 8, Some(print_of("Yo mismo"))));
        // Un mapa roto o de otra cosa no se confunde con la lista.
        holder[3] = 2;
        assert!(walk(map).is_none());
        assert!(walk(me).is_none());
    }
}
