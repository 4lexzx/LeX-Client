//! LeX por encima de los paquetes de cualquier servidor.
//!
//! El juego junta los paquetes en una sola lista: primero los del servidor y
//! después los tuyos. Si el servidor obliga los suyos, los tuyos ni siquiera
//! entran. Aquí se deja que el juego haga su lista y luego se coloca LeX el
//! primero, usando las mismas funciones del juego para insertar y borrar. Los
//! paquetes del servidor siguen cargados, justo debajo.

use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicUsize, Ordering};

use super::memory::{read, read_into, text};
use super::offsets::Packs;
use crate::hook::{Original, inline, vtable};
use lex_pack::source::Chosen;
use crate::{info, warning};

type Uuid = [u64; 2];
type Compose = unsafe extern "C" fn(*mut u8, *mut Stack, *const Stack, *const Stack) -> usize;
type Insert = unsafe extern "C" fn(*mut List, *mut u8, *const u8, usize) -> usize;
type Erase = unsafe extern "C" fn(*mut List, *mut *mut u8, *mut u8) -> usize;

#[repr(C)]
struct List {
    begin: *mut u8,
    end: *mut u8,
    capacity: *mut u8,
}
#[repr(C)]
struct Stack {
    table: usize,
    list: List,
}

/// Tamaño de cada elemento y dónde guarda el paquete.
const ITEM: usize = 0x120;
const PACK: usize = 0xF8;
/// Cuántos campos se miran de quien lleva los paquetes; tiene más.
const FIELDS: usize = 0x130 / 8;
/// Camino desde un elemento hasta el identificador de su paquete.
const KNOWN_PATH: [usize; 5] = [PACK, 0, 8, 0, 0x150];
/// Qué variante del paquete se eligió, y lo que mide la ficha de cada una.
const VARIANT: usize = 0x118;
const VARIANT_SIZE: usize = 72;

/// Qué hacer con tus otros paquetes cuando el servidor obliga los suyos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Others {
    /// Solo entran los que LeX necesita, debajo de los del servidor.
    Needed = 0,
    /// Entran todos, debajo de los del servidor.
    Below = 1,
    /// Entran todos, encima de los del servidor.
    Above = 2,
}

static ORIGINAL: Original = Original::new();
static INSERT: AtomicUsize = AtomicUsize::new(0);
static ERASE: AtomicUsize = AtomicUsize::new(0);
static ENABLED: AtomicBool = AtomicBool::new(true);
static OTHERS: AtomicU8 = AtomicU8::new(0);
static NEEDED: Mutex<Vec<Uuid>> = Mutex::new(Vec::new());
static PATH: Mutex<Option<Vec<usize>>> = Mutex::new(None);
/// No hace falta buscar más el camino: o ya llevó a LeX, o se buscó y no estaba.
static SETTLED: AtomicBool = AtomicBool::new(false);
/// Quien lleva los paquetes de tu juego. En un mundo tuyo hay además otro, el del
/// propio mundo, que no dibuja nada.
static MINE: AtomicUsize = AtomicUsize::new(0);
/// Tus paquetes la última vez que se miró: el de LeX está hecho sobre ellos.
static BELOW: Mutex<Option<Vec<Chosen>>> = Mutex::new(None);
static ALLOW: AtomicU32 = AtomicU32::new(0);
/// Para pruebas: hacer como si el servidor obligara sus paquetes.
pub static PRETEND_FORCED: AtomicBool = AtomicBool::new(false);
static LAST: Mutex<Status> = Mutex::new(Status { server: 0, forced: false, placed: false, seen: false });
/// Paquete del juego que enseña el cuadro de la otra mano junto a la barra.
const OFFHAND: Uuid = [0xcd36_4181_7663_4be7, 0x8977_20a2_bf2c_7964];
static OFFHAND_SLOT: AtomicBool = AtomicBool::new(false);
/// Cuántas veces ha rehecho el juego su lista.
static VERSION: AtomicUsize = AtomicUsize::new(0);

// --- que no se lo lleven mientras lo leen ---

/// Desde un paquete hasta quien lee sus archivos.
const READER: [usize; 3] = [0, 8, 8];
/// Lo que mide, contando solo lo que se mira.
const READER_SIZE: usize = 0xF0;
type Farewell = unsafe extern "C" fn(*mut u8, u32) -> *mut u8;
static FAREWELL: Original = Original::new();

/// Al arrancar, el juego borra los paquetes que ya había abierto y los abre otra vez, y a veces
/// otro hilo todavía está leyendo el de LeX: se cierra de golpe. Quien lee los archivos de LeX ya
/// no se borra nunca; son unos cientos de bytes.
unsafe fn keep(pack: usize) {
    unsafe {
        if FAREWELL.is_set() {
            return;
        }
        let Some(reader) = READER.iter().try_fold(pack, |at, step| read::<usize>(at + step)) else { return };
        if !ours(reader) {
            return;
        }
        let Some(table) = read::<usize>(reader) else { return };
        if vtable::replace(table as *mut *const (), 0, farewell as *const (), &FAREWELL) {
            info!("paquete de LeX protegido al cargar");
        }
    }
}

/// Si lee de la carpeta de LeX.
fn ours(reader: usize) -> bool {
    (8..READER_SIZE).step_by(8).any(|k| text(reader + k, 1024).is_some_and(|t| t.contains(lex_pack::build::FOLDER)))
}

unsafe extern "C" fn farewell(reader: *mut u8, flags: u32) -> *mut u8 {
    unsafe {
        if ours(reader as usize) {
            #[cfg(feature = "dev")]
            crate::log::guard("despedida", || info!("el juego suelta el paquete de LeX desde {}", crate::dev::callers()));
            return reader;
        }
        let original: Farewell = FAREWELL.get();
        original(reader, flags)
    }
}

/// Lo último que se hizo, para enseñarlo en el menú.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Status {
    /// Paquetes que trajo el servidor o el mundo.
    pub server: usize,
    pub forced: bool,
    /// LeX quedó el primero.
    pub placed: bool,
    /// El juego ya ha montado su lista alguna vez.
    pub seen: bool,
}

pub fn version() -> usize {
    VERSION.load(Ordering::Relaxed)
}

/// El juego enseña el cuadro de la otra mano.
pub fn offhand_slot() -> bool {
    OFFHAND_SLOT.load(Ordering::Relaxed)
}

pub fn status() -> Status {
    *LAST.lock().unwrap_or_else(|e| e.into_inner())
}

/// Tus otros paquetes, con su variante, la última vez que el juego hizo su lista.
#[cfg(feature = "dev")]
pub fn below() -> Option<Vec<Chosen>> {
    BELOW.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

pub fn configure(on: bool, others: Others) {
    ENABLED.store(on, Ordering::Relaxed);
    OTHERS.store(others as u8, Ordering::Relaxed);
}

/// Paquetes sobre los que se construyó el de LeX (los anota el launcher).
pub fn set_needed(ids: Vec<Uuid>) {
    *NEEDED.lock().unwrap_or_else(|e| e.into_inner()) = ids;
}

/// `5d1f0b7e-6c1a-4f0e-9a55-1e0c11e47a01` a como lo guarda el juego.
pub fn parse_uuid(text: &str) -> Option<Uuid> {
    let hex: String = text.chars().filter(|c| *c != '-').collect();
    if hex.len() != 32 {
        return None;
    }
    Some([u64::from_str_radix(&hex[..16], 16).ok()?, u64::from_str_radix(&hex[16..], 16).ok()?])
}

pub fn install(base: usize, at: &Packs) -> bool {
    INSERT.store(base + at.insert as usize, Ordering::Relaxed);
    ERASE.store(base + at.erase as usize, Ordering::Relaxed);
    ALLOW.store(at.allow_global, Ordering::Relaxed);
    match unsafe { inline::install((base + at.compose as usize) as *const u8, compose as *const (), &ORIGINAL) } {
        Ok(()) => {
            info!("prioridad de paquetes lista");
            true
        }
        Err(e) => {
            warning!("prioridad de paquetes: {e:?}");
            false
        }
    }
}

unsafe extern "C" fn compose(manager: *mut u8, full: *mut Stack, global: *const Stack, level: *const Stack) -> usize {
    unsafe {
        let original: Compose = ORIGINAL.get();
        let allow = manager.add(ALLOW.load(Ordering::Relaxed) as usize);
        if PRETEND_FORCED.load(Ordering::Relaxed) && items(level) > 0 {
            *allow = 0;
        }
        let forced = *allow == 0;
        let result = original(manager, full, global, level);
        if ENABLED.load(Ordering::Relaxed) {
            let own = holds(manager, full).then_some(manager as usize);
            crate::log::guard("lista de paquetes", || arrange(full, global, items(level), forced, own));
        }
        result
    }
}

/// Si la lista es la que se usa de verdad: la guarda quien lleva los paquetes. El
/// juego hace otras de paso, por ejemplo mientras eliges en sus ajustes.
unsafe fn holds(manager: *const u8, full: *const Stack) -> bool {
    unsafe { (0..FIELDS).any(|i| *manager.cast::<usize>().add(i) == full as usize) }
}

unsafe fn items(stack: *const Stack) -> usize {
    unsafe { ((*stack).list.end as usize - (*stack).list.begin as usize) / ITEM }
}
unsafe fn item(stack: *const Stack, i: usize) -> *mut u8 {
    unsafe { (*stack).list.begin.add(i * ITEM) }
}
unsafe fn pack_of(item: *const u8) -> usize {
    unsafe { *item.add(PACK).cast::<usize>() }
}

fn follow(item: usize, path: &[usize]) -> Option<Uuid> {
    let (last, steps) = path.split_last()?;
    let mut at = item;
    for step in steps {
        at = read(at + step)?;
    }
    read(at + last)
}

/// El nombre de la variante elegida, si el paquete trae varias.
fn variant(item: usize) -> Option<String> {
    let index = usize::try_from(read::<i32>(item + VARIANT)?).ok()?;
    let pack: usize = read(read::<usize>(item + PACK)?)?;
    let [begin, end] = read::<[usize; 2]>(read::<usize>(pack + 8)? + 0x10)?;
    let at = begin.checked_add(index.checked_mul(VARIANT_SIZE)?)?;
    (at + VARIANT_SIZE <= end).then(|| text(at, 128)).flatten().filter(|t| !t.is_empty())
}

/// Al revés que [`parse_uuid`].
fn spell_uuid(id: &Uuid) -> String {
    let t = format!("{:016x}{:016x}", id[0], id[1]);
    format!("{}-{}-{}-{}-{}", &t[..8], &t[8..12], &t[12..16], &t[16..20], &t[20..])
}

/// Si has cambiado de paquetes, el de LeX se rehace sobre los de ahora. El juego
/// va a leerlos justo después, así que se hace aquí mismo y tiene que ser breve.
fn follow_yours(chosen: Vec<Chosen>) {
    let mut below = BELOW.lock().unwrap_or_else(|e| e.into_inner());
    if below.as_ref() == Some(&chosen) {
        return;
    }
    let Some(game) = crate::app::icons::content().map(lex_pack::Game::at) else { return };
    let begin = std::time::Instant::now();
    match lex_pack::install::follow(&game, &chosen) {
        Ok(Some(needed)) => {
            info!("LeX adaptado a tus paquetes en {:.0?}: {chosen:?}", begin.elapsed());
            set_needed(needed.iter().filter_map(|t| parse_uuid(t)).collect());
        }
        Ok(None) => {}
        Err(e) => warning!("LeX no se pudo adaptar a tus paquetes: {e}"),
    }
    *below = Some(chosen);
}

fn valid(id: &Uuid) -> bool {
    id[0] != 0 && id[1] != 0
}

/// Identificador de cada elemento de tu lista, si LeX está en ella. El camino
/// conocido se comprueba primero; si una versión nueva lo cambió, se busca otro que
/// lleve a LeX.
unsafe fn identify(global: *const Stack, lex: &Uuid, search: bool) -> Option<Vec<Uuid>> {
    unsafe {
        let count = items(global);
        let all = |path: &[usize]| -> Option<Vec<Uuid>> {
            let ids: Vec<Uuid> = (0..count).map(|i| follow(item(global, i) as usize, path)).collect::<Option<_>>()?;
            let unique: HashSet<&Uuid> = ids.iter().collect();
            (ids.contains(lex) && ids.iter().all(valid) && unique.len() == ids.len()).then_some(ids)
        };
        let mut saved = PATH.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(ids) = saved.as_deref().and_then(&all).or_else(|| all(&KNOWN_PATH)) {
            SETTLED.store(true, Ordering::Relaxed);
            return Some(ids);
        }
        // Buscar es lento y el juego espera: una sola vez, y en la lista de verdad.
        // Quien no tenga LeX en la suya no puede pagarlo cada vez.
        if count == 0 || !search || SETTLED.swap(true, Ordering::Relaxed) {
            return None;
        }
        for i in 0..count {
            for path in discover(item(global, i) as usize, lex) {
                if let Some(ids) = all(&path) {
                    info!("camino nuevo al identificador de paquete: {path:X?}");
                    *saved = Some(path);
                    return Some(ids);
                }
            }
        }
        None
    }
}

/// Los números que se puedan leer seguidos desde ahí.
fn words(at: usize, count: usize) -> Vec<u64> {
    let mut raw = vec![0u8; count * 8];
    if !read_into(at, &mut raw) {
        return (0..count).map_while(|i| read(at + i * 8)).collect();
    }
    raw.chunks_exact(8).map(|b| u64::from_le_bytes(b.try_into().unwrap_or_default())).collect()
}

/// Caminos de punteros (hasta 4 saltos) desde `start` hasta `needle`.
fn discover(start: usize, needle: &Uuid) -> Vec<Vec<usize>> {
    let mut found = Vec::new();
    let mut seen = HashSet::from([start]);
    let mut level = vec![(start, Vec::new())];
    for depth in 0..5 {
        let mut next = Vec::new();
        for (at, path) in level {
            let size = if depth == 0 { ITEM / 8 } else { 64 };
            let words = words(at, size);
            for (i, w) in words.iter().enumerate() {
                let mut here = path.clone();
                here.push(i * 8);
                if words.get(i + 1).is_some_and(|b| [*w, *b] == *needle) {
                    found.push(here);
                } else if depth < 4 && next.len() < 20_000 && *w % 8 == 0 && (0x1_0000..0x7FFF_FFFF_0000).contains(w) && seen.insert(*w as usize) {
                    next.push((*w as usize, here));
                }
            }
        }
        level = next;
    }
    found
}

/// `own` es quien lleva los paquetes, si la lista es la que va a usar.
unsafe fn arrange(full: *mut Stack, global: *const Stack, server: usize, forced: bool, own: Option<usize>) {
    unsafe {
        let mut status = Status { server, forced, placed: false, seen: true };
        let count = items(global);
        let ids = identify(global, &lex_core::PACK_ID, own.is_some());
        let mine = own.is_some_and(|manager| {
            if ids.is_some() {
                MINE.store(manager, Ordering::Relaxed);
            }
            [0, manager].contains(&MINE.load(Ordering::Relaxed))
        });
        if mine {
            VERSION.fetch_add(1, Ordering::Relaxed);
        }
        if let Some(ids) = ids {
            if let Some(i) = ids.iter().position(|id| *id == lex_core::PACK_ID) {
                keep(pack_of(item(global, i)));
            }
            if mine {
                follow_yours((0..count).filter(|i| ids[*i] != lex_core::PACK_ID).map(|i| (spell_uuid(&ids[i]), variant(item(global, i) as usize))).collect());
            }
            let insert: Insert = std::mem::transmute(INSERT.load(Ordering::Relaxed));
            let erase: Erase = std::mem::transmute(ERASE.load(Ordering::Relaxed));
            let list = &raw mut (*full).list;
            let others = OTHERS.load(Ordering::Relaxed);
            let needed = NEEDED.lock().unwrap_or_else(|e| e.into_inner()).clone();
            let lex = ids.iter().position(|id| *id == lex_core::PACK_ID).unwrap_or(0);

            // Los de encima, del último al primero, siempre al principio.
            let above: Vec<usize> = std::iter::once(lex).chain((0..count).filter(|i| *i != lex && others == Others::Above as u8)).collect();
            for i in above.iter().rev() {
                let source = item(global, *i);
                let pack = pack_of(source);
                let mut at = 0;
                while at < items(full) {
                    if pack_of(item(full, at)) == pack {
                        let mut out = std::ptr::null_mut();
                        erase(list, &mut out, item(full, at));
                    } else {
                        at += 1;
                    }
                }
                insert(list, (*list).begin, source, 1);
            }
            // Los de debajo solo hacen falta si el juego los dejó fuera. Van
            // justo después de los del servidor, donde estarían normalmente.
            if forced {
                let mut at = above.len() + server;
                for i in (0..count).filter(|i| !above.contains(i)) {
                    let source = item(global, i);
                    let present = (0..items(full)).any(|k| pack_of(item(full, k)) == pack_of(source));
                    if !present && (others == Others::Below as u8 || needed.contains(&ids[i])) {
                        at = at.min(items(full));
                        insert(list, item(full, at), source, 1);
                        at += 1;
                    }
                }
            }
            if mine {
                let path = PATH.lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_else(|| KNOWN_PATH.to_vec());
                OFFHAND_SLOT.store((0..items(full)).any(|i| follow(item(full, i) as usize, &path) == Some(OFFHAND)), Ordering::Relaxed);
            }
            status.placed = items(full) > 0 && pack_of(item(full, 0)) == pack_of(item(global, lex));
        }
        if !mine {
            return;
        }
        let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
        if *last != status {
            info!(
                "paquetes: {} del servidor{}, {} tuyos, {} en total; LeX {}",
                server,
                if forced { " (obligados)" } else { "" },
                count,
                items(full),
                if status.placed { "el primero" } else { "no está en tu lista" }
            );
            *last = status;
        }
    }
}

/// Lee los identificadores que dejó el launcher junto a la configuración.
pub fn load_needed(dir: &std::path::Path) {
    let ids = std::fs::read_to_string(dir.join("paquetes-base.json")).ok().and_then(|t| serde_json::from_str::<Vec<String>>(&t).ok()).unwrap_or_default();
    set_needed(ids.iter().filter_map(|t| parse_uuid(t)).collect());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identificador_como_en_memoria() {
        assert_eq!(parse_uuid("5d1f0b7e-6c1a-4f0e-9a55-1e0c11e47a01"), Some(lex_core::PACK_ID));
        assert_eq!(parse_uuid("corto"), None);
        assert_eq!(spell_uuid(&lex_core::PACK_ID), "5d1f0b7e-6c1a-4f0e-9a55-1e0c11e47a01");
    }

    #[test]
    fn sigue_y_descubre_caminos() {
        let id = lex_core::PACK_ID;
        let content = Box::new([[0u64; 2], id]);
        let middle = Box::new([0usize, &raw const *content as usize]);
        let mut start = [0usize; ITEM / 8];
        start[5] = &raw const *middle as usize;
        let at = start.as_ptr() as usize;
        assert_eq!(follow(at, &[40, 8, 16]), Some(id));
        assert!(discover(at, &id).contains(&vec![40, 8, 16]));
    }

    /// La lista que se usa es la que guarda quien lleva los paquetes; las de paso, no.
    #[test]
    fn solo_cuenta_la_lista_de_verdad() {
        let empty = || Stack { table: 0, list: List { begin: std::ptr::null_mut(), end: std::ptr::null_mut(), capacity: std::ptr::null_mut() } };
        let (kept, other) = (Box::new(empty()), empty());
        let mut manager = [0usize; FIELDS + 8];
        manager[0x58 / 8] = &raw const *kept as usize;
        unsafe {
            assert!(holds(manager.as_ptr().cast(), &*kept));
            assert!(!holds(manager.as_ptr().cast(), &other));
        }
    }
}
