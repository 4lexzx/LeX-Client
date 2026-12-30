//! LeX por encima de los paquetes de cualquier servidor.
//!
//! El juego junta los paquetes en una sola lista: primero los del servidor y
//! después los tuyos. Si el servidor obliga los suyos, los tuyos ni siquiera
//! entran. Aquí es el propio juego quien los mete todos, los que hagan falta, y
//! después LeX pasa a ser el primero. Los del servidor siguen cargados, justo debajo.

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};

use lex_pack::source::Chosen;

use super::memory::{pointer, read, read_into, text};
use super::offsets::Packs;
use crate::hook::{self, Original};
use crate::{info, warning};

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

type Uuid = [u64; 2];
type Compose = unsafe extern "C" fn(*mut u8, *mut Stack, *const Stack, *const Stack) -> usize;

/// Una lista de paquetes del juego.
#[repr(C)]
#[derive(Clone, Copy)]
struct Stack {
    table: usize,
    begin: *mut Item,
    end: *mut Item,
    capacity: *mut Item,
}

/// Tamaño de cada elemento y dónde guarda el paquete.
const ITEM: usize = 0x108;
const PACK: usize = 0xE0;
/// Un elemento, tal cual. No lleva dentro ninguna dirección suya, así que se puede
/// cambiar de sitio.
type Item = [u64; ITEM / 8];
/// Cuántos campos se miran de quien lleva los paquetes; tiene más.
const FIELDS: usize = 0x130 / 8;
/// Camino desde un elemento hasta el identificador de su paquete.
const KNOWN_PATH: [usize; 5] = [PACK, 0, 8, 0, 0x128];
/// Qué variante del paquete se eligió, y lo que mide la ficha de cada una.
const VARIANT: usize = 0x100;
const VARIANT_SIZE: usize = 0x38;
/// Paquete del juego que enseña el cuadro de la otra mano junto a la barra.
const OFFHAND: Uuid = [0xcd36_4181_7663_4be7, 0x8977_20a2_bf2c_7964];

static ORIGINAL: Original = Original::new();
static ALLOW: AtomicU32 = AtomicU32::new(0);
static PATH: Mutex<Option<Vec<usize>>> = Mutex::new(None);
/// No hace falta buscar más el camino: o ya llevó a LeX, o se buscó y no estaba.
static SETTLED: AtomicBool = AtomicBool::new(false);
/// Quien lleva los paquetes de tu juego. En un mundo tuyo hay además otro, el del
/// propio mundo, que no dibuja nada.
static MINE: AtomicUsize = AtomicUsize::new(0);
/// El hilo del servidor que el juego lleva dentro cuando el mundo es tuyo.
static HOST: AtomicU32 = AtomicU32::new(0);
/// Tus paquetes la última vez que se miró: el de LeX está hecho sobre ellos.
static BELOW: Mutex<Option<Vec<Chosen>>> = Mutex::new(None);
static ENABLED: AtomicBool = AtomicBool::new(true);
static OTHERS: AtomicU8 = AtomicU8::new(0);
static NEEDED: Mutex<Vec<Uuid>> = Mutex::new(Vec::new());
static LAST: Mutex<Status> = Mutex::new(Status { server: 0, forced: false, placed: false, seen: false });
static OFFHAND_SLOT: AtomicBool = AtomicBool::new(false);
/// Cuántas veces ha rehecho el juego su lista.
static VERSION: AtomicUsize = AtomicUsize::new(0);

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

pub fn configure(on: bool, others: Others) {
    ENABLED.store(on, Ordering::Relaxed);
    OTHERS.store(others as u8, Ordering::Relaxed);
}

/// `5d1f0b7e-6c1a-4f0e-9a55-1e0c11e47a01` a como lo guarda el juego.
pub fn parse_uuid(text: &str) -> Option<Uuid> {
    let hex: String = text.chars().filter(|c| *c != '-').collect();
    if hex.len() != 32 {
        return None;
    }
    Some([u64::from_str_radix(&hex[..16], 16).ok()?, u64::from_str_radix(&hex[16..], 16).ok()?])
}

/// Los paquetes sobre los que se hizo el de LeX.
pub fn load_needed(dir: &std::path::Path) {
    let ids = std::fs::read_to_string(dir.join("paquetes-base.json")).ok().and_then(|t| serde_json::from_str::<Vec<String>>(&t).ok()).unwrap_or_default();
    *NEEDED.lock().unwrap_or_else(|e| e.into_inner()) = ids.iter().filter_map(|t| parse_uuid(t)).collect();
}

fn hold<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn install(base: usize, at: &Packs) -> bool {
    ALLOW.store(at.allow, Ordering::Relaxed);
    let ok = unsafe { hook::inline(base + at.compose as usize, compose as *const (), &ORIGINAL) };
    if ok { info!("prioridad de paquetes: lista") } else { warning!("prioridad de paquetes: no se pudo enganchar") }
    #[cfg(target_os = "android")]
    if !server::install() {
        warning!("no se sabrá cuándo el mundo es tuyo: siempre irá el paquete ligero");
    }
    ok
}

/// Lo que hay que hacer con una lista, decidido antes de que el juego la monte.
struct Plan {
    /// Si el servidor no deja entrar los tuyos: copia de los que entran aun así.
    allowed: Vec<Item>,
    /// Los que van encima de todo, por su paquete.
    above: Vec<usize>,
}

unsafe extern "C" fn compose(manager: *mut u8, full: *mut Stack, global: *const Stack, level: *const Stack) -> usize {
    unsafe {
        let original: Compose = ORIGINAL.get();
        if !ENABLED.load(Ordering::Relaxed) || !crate::active() {
            return original(manager, full, global, level);
        }
        let allow = manager.add(ALLOW.load(Ordering::Relaxed) as usize);
        let mut status = Status { server: items(level).len(), forced: *allow == 0, placed: false, seen: true };
        let own = holds(manager, full).then_some(manager as usize);
        let (mine, plan) = crate::log::guard("lista de paquetes", || prepare(items(global), status.forced, own)).unwrap_or_default();
        let result = match &plan {
            // La lista del jugador que se le da al juego es de mentira, y solo la copia.
            Some(plan) if status.forced => {
                let all = plan.allowed.as_ptr_range();
                let some = Stack { begin: all.start.cast_mut(), end: all.end.cast_mut(), capacity: all.end.cast_mut(), ..*global };
                *allow = 1;
                let result = original(manager, full, &some, level);
                *allow = 0;
                result
            }
            _ => original(manager, full, global, level),
        };
        crate::log::guard("lista de paquetes", || {
            if let Some(plan) = &plan {
                raise(items_mut(full), &plan.above);
                status.placed = items(full).first().map(pack_of) == plan.above.first().copied();
            }
            if mine {
                tell(status, items(global).len(), items(full));
            }
        });
        result
    }
}

/// Si la lista es la que se usa de verdad: la guarda quien lleva los paquetes. El
/// juego hace otras de paso, por ejemplo mientras eliges en sus ajustes.
unsafe fn holds(manager: *const u8, full: *const Stack) -> bool {
    unsafe { (0..FIELDS).any(|i| *manager.cast::<usize>().add(i) == full as usize) }
}

unsafe fn items<'a>(stack: *const Stack) -> &'a [Item] {
    unsafe { items_mut(stack.cast_mut()) }
}
unsafe fn items_mut<'a>(stack: *mut Stack) -> &'a mut [Item] {
    unsafe {
        let (begin, len) = ((*stack).begin, ((*stack).end as usize).saturating_sub((*stack).begin as usize) / ITEM);
        if begin.is_null() { &mut [] } else { std::slice::from_raw_parts_mut(begin, len) }
    }
}
fn pack_of(item: &Item) -> usize {
    item[PACK / 8] as usize
}

/// Si la lista es de tu juego, y qué hacer con ella si LeX está entre tus paquetes.
fn prepare(yours: &[Item], forced: bool, own: Option<usize>) -> (bool, Option<Plan>) {
    let ids = identify(yours, &lex_core::PACK_ID, own.is_some());
    let mine = own.is_some_and(|manager| {
        if ids.is_some() {
            MINE.store(manager, Ordering::Relaxed);
        }
        [0, manager].contains(&MINE.load(Ordering::Relaxed))
    });
    if mine {
        VERSION.fetch_add(1, Ordering::Relaxed);
    }
    let Some(ids) = ids else { return (mine, None) };
    if mine {
        follow_yours(ids.iter().zip(yours).filter(|(id, _)| **id != lex_core::PACK_ID).map(|(id, item)| (spell_uuid(id), variant(item))).collect());
        crate::light::choose(hosting());
    }
    let others = OTHERS.load(Ordering::Relaxed);
    let needed = hold(&NEEDED).clone();
    let enters = |id: &Uuid| *id == lex_core::PACK_ID || others != Others::Needed as u8 || needed.contains(id);
    let allowed = if forced { ids.iter().zip(yours).filter(|(id, _)| enters(id)).map(|(_, item)| *item).collect() } else { Vec::new() };
    let lex = ids.iter().zip(yours).filter(|(id, _)| **id == lex_core::PACK_ID);
    let rest = ids.iter().zip(yours).filter(|(id, _)| **id != lex_core::PACK_ID && others == Others::Above as u8);
    (mine, Some(Plan { allowed, above: lex.chain(rest).map(|(_, item)| pack_of(item)).collect() }))
}

/// El mundo que se está abriendo es tuyo: el hilo de su servidor sigue en marcha. Acaba al
/// salir, y en los servidores de verdad no lo hay.
fn hosting() -> bool {
    let id = HOST.load(Ordering::Relaxed);
    id != 0 && std::path::Path::new(&format!("/proc/self/task/{id}")).exists()
}

/// Ese hilo se pone nombre a sí mismo al empezar.
#[cfg(target_os = "android")]
mod server {
    use std::ffi::{CStr, c_char, c_int};
    use std::sync::atomic::Ordering;

    use crate::hook::{GAME, Original, import};

    type Prctl = unsafe extern "C" fn(c_int, usize, usize, usize, usize) -> c_int;
    static ORIGINAL: Original = Original::new();

    unsafe extern "C" fn prctl(what: c_int, a: usize, b: usize, c: usize, d: usize) -> c_int {
        unsafe {
            if what == libc::PR_SET_NAME && a != 0 && CStr::from_ptr(a as *const c_char).to_bytes() == b"MC_SERVER" {
                super::HOST.store(libc::gettid() as u32, Ordering::Relaxed);
            }
            ORIGINAL.get::<Prctl>()(what, a, b, c, d)
        }
    }

    pub fn install() -> bool {
        unsafe { import(GAME, c"prctl", prctl as *const (), &ORIGINAL) }
    }
}

/// Pone esos paquetes al principio, en ese orden; los demás se quedan como estaban.
fn raise(full: &mut [Item], above: &[usize]) {
    for pack in above.iter().rev() {
        if let Some(i) = full.iter().position(|item| pack_of(item) == *pack) {
            full[..=i].rotate_right(1);
        }
    }
}

/// Lo que se enseña en el menú y se apunta cuando cambia.
fn tell(status: Status, yours: usize, full: &[Item]) {
    let path = hold(&PATH).clone().unwrap_or_else(|| KNOWN_PATH.to_vec());
    OFFHAND_SLOT.store(full.iter().any(|item| follow(item.as_ptr() as usize, &path) == Some(OFFHAND)), Ordering::Relaxed);
    let mut last = hold(&LAST);
    if *last != status {
        info!(
            "paquetes: {} del servidor{}, {yours} tuyos, {} en total; LeX {}",
            status.server,
            if status.forced { " (obligados)" } else { "" },
            full.len(),
            if status.placed { "el primero" } else { "no está en tu lista" }
        );
        *last = status;
    }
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
fn variant(item: &Item) -> Option<String> {
    let index = usize::try_from(item[VARIANT / 8] as i32).ok()?;
    let pack: usize = read(read::<usize>(pack_of(item))? + 8)?;
    let [begin, end] = read::<[usize; 2]>(pack + 0x10)?;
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
    let mut below = hold(&BELOW);
    if below.as_ref() == Some(&chosen) {
        return;
    }
    let begin = std::time::Instant::now();
    match crate::pack::follow(&chosen) {
        Ok(Some(needed)) => {
            info!("LeX adaptado a tus paquetes en {:.0?}: {chosen:?}", begin.elapsed());
            *hold(&NEEDED) = needed.iter().filter_map(|t| parse_uuid(t)).collect();
        }
        Ok(None) => {}
        Err(e) => warning!("LeX no se pudo adaptar a tus paquetes: {e}"),
    }
    *below = Some(chosen);
}

/// Identificador de cada elemento de tu lista, si LeX está en ella. El camino
/// conocido se comprueba primero; si una versión nueva lo cambió, se busca otro que
/// lleve a LeX.
fn identify(yours: &[Item], lex: &Uuid, search: bool) -> Option<Vec<Uuid>> {
    let all = |path: &[usize]| -> Option<Vec<Uuid>> {
        let ids: Vec<Uuid> = yours.iter().map(|item| follow(item.as_ptr() as usize, path)).collect::<Option<_>>()?;
        let unique: HashSet<&Uuid> = ids.iter().collect();
        (ids.contains(lex) && ids.iter().all(|id| id[0] != 0 && id[1] != 0) && unique.len() == ids.len()).then_some(ids)
    };
    let mut saved = hold(&PATH);
    if let Some(ids) = saved.as_deref().and_then(&all).or_else(|| all(&KNOWN_PATH)) {
        SETTLED.store(true, Ordering::Relaxed);
        return Some(ids);
    }
    // Buscar es lento y el juego espera: una sola vez, y en la lista de verdad.
    // Quien no tenga LeX en la suya no puede pagarlo cada vez.
    if yours.is_empty() || !search || SETTLED.swap(true, Ordering::Relaxed) {
        return None;
    }
    for path in yours.iter().flat_map(|item| discover(item.as_ptr() as usize, lex)) {
        if let Some(ids) = all(&path) {
            info!("camino nuevo al identificador de paquete: {path:X?}");
            *saved = Some(path);
            return Some(ids);
        }
    }
    None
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
            let words = words(at, if depth == 0 { ITEM / 8 } else { 64 });
            for (i, w) in words.iter().enumerate() {
                let mut here = path.clone();
                here.push(i * 8);
                if words.get(i + 1).is_some_and(|b| [*w, *b] == *needle) {
                    found.push(here);
                } else if depth < 4
                    && next.len() < 20_000
                    && let Some(to) = pointer(*w)
                    && seen.insert(to)
                {
                    next.push((to, here));
                }
            }
        }
        level = next;
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_read_like_the_game_keeps_them() {
        assert_eq!(parse_uuid("5d1f0b7e-6c1a-4f0e-9a55-1e0c11e47a01"), Some(lex_core::PACK_ID));
        assert_eq!(parse_uuid("corto"), None);
        assert_eq!(spell_uuid(&lex_core::PACK_ID), "5d1f0b7e-6c1a-4f0e-9a55-1e0c11e47a01");
    }

    /// Un paquete como lo guarda el juego, con sus variantes, y elementos que lo usan.
    struct Pack {
        _id: Box<[Uuid; 0x138 / 16 + 1]>,
        _variants: Box<[[u64; VARIANT_SIZE / 8]; 2]>,
        _middle: Box<[u64; 4]>,
        _holder: Box<[u64; 2]>,
        own: Box<u64>,
    }
    fn pack(id: Uuid) -> Pack {
        let at = |p: *const u64| p as u64;
        // El identificador está en 0x128, que no es múltiplo de 16.
        let mut manifest = Box::new([[0u64; 2]; 0x138 / 16 + 1]);
        manifest.as_flattened_mut()[0x128 / 8..][..2].copy_from_slice(&id);
        let mut variants = Box::new([[0u64; VARIANT_SIZE / 8]; 2]);
        for (v, name) in variants.iter_mut().zip([*b"\x0abajos", *b"\x0aaltos"]) {
            v[0] = u64::from_le_bytes([name[0], name[1], name[2], name[3], name[4], name[5], 0, 0]);
        }
        let first = at(variants.as_ptr().cast());
        let middle = Box::new([at(manifest.as_ptr().cast()), 0, first, first + 2 * VARIANT_SIZE as u64]);
        let holder = Box::new([0, at(middle.as_ptr())]);
        let own = Box::new(at(holder.as_ptr()));
        Pack { _id: manifest, _variants: variants, _middle: middle, _holder: holder, own }
    }
    fn item(p: &Pack, variant: i32) -> Item {
        let mut out = [7u64; ITEM / 8];
        out[PACK / 8] = &raw const *p.own as u64;
        out[VARIANT / 8] = u64::from(variant as u32);
        out
    }
    fn stack(all: &mut Vec<Item>) -> Stack {
        let r = all.as_mut_ptr_range();
        Stack { table: 0, begin: r.start, end: r.end, capacity: r.end }
    }

    #[test]
    fn the_way_to_a_pack_is_followed_and_found_again() {
        let p = pack(lex_core::PACK_ID);
        let one = item(&p, 1);
        let at = one.as_ptr() as usize;
        assert_eq!(follow(at, &KNOWN_PATH), Some(lex_core::PACK_ID));
        // Puede encontrarse antes otro camino que pase por algo de al lado: cualquiera vale.
        assert!(discover(at, &lex_core::PACK_ID).iter().any(|path| follow(at, path) == Some(lex_core::PACK_ID)));
        assert_eq!((variant(&one).as_deref(), variant(&item(&p, 0)).as_deref(), variant(&item(&p, -1)), variant(&item(&p, 2))), (Some("altos"), Some("bajos"), None, None));
    }

    /// Lo mismo que hace el juego: los del servidor y, si se permiten, los tuyos.
    unsafe extern "C" fn game(manager: *mut u8, full: *mut Stack, global: *const Stack, level: *const Stack) -> usize {
        unsafe {
            let mut at = (*full).begin;
            let allowed = *manager.add(0x16A) != 0;
            for from in [Some(level), allowed.then_some(global)].into_iter().flatten() {
                for i in items(from) {
                    at.write(*i);
                    at = at.add(1);
                }
            }
            (*full).end = at;
            items(level).len()
        }
    }

    #[test]
    fn lex_goes_first_whatever_the_server_says() {
        let ids = [lex_core::PACK_ID, [1, 1], [2, 2], [3, 3], [4, 4]];
        let packs = ids.map(pack);
        let [lex, server, texture, sky, other] = [0, 1, 2, 3, 4].map(|i| item(&packs[i], 0));
        ORIGINAL.set(game as *const ());
        ALLOW.store(0x16A, Ordering::Relaxed);
        let run = |allow: u8, yours: &[Item], theirs: &[Item], others: Others| {
            let (mut yours, mut theirs, mut room) = (yours.to_vec(), theirs.to_vec(), vec![[0u64; ITEM / 8]; 8]);
            let (global, level, mut full) = (stack(&mut yours), stack(&mut theirs), Box::new(stack(&mut room)));
            full.end = full.begin;
            let mut manager = [0u64; 0x170 / 8];
            manager[0x50 / 8] = &raw const *full as u64;
            let manager = manager.as_mut_ptr().cast::<u8>();
            configure(true, others);
            unsafe {
                *manager.add(0x16A) = allow;
                MINE.store(0, Ordering::Relaxed);
                compose(manager, &mut *full, &global, &level);
                assert_eq!(*manager.add(0x16A), allow);
                items(&*full).iter().map(|i| follow(i.as_ptr() as usize, &KNOWN_PATH).unwrap()).collect::<Vec<_>>()
            }
        };
        let _turn = crate::alone();
        crate::ACTIVE.store(true, Ordering::Relaxed);
        *hold(&NEEDED) = vec![[3, 3]];
        let yours = [texture, lex, sky, other];
        // En tu mundo todo sigue en su orden, con LeX delante.
        assert_eq!(run(1, &yours, &[], Others::Needed), [ids[0], [2, 2], [3, 3], [4, 4]]);
        assert_eq!(run(1, &yours, &[server], Others::Needed), [ids[0], [1, 1], [2, 2], [3, 3], [4, 4]]);
        assert_eq!((status().placed, status().forced, status().server), (true, false, 1));
        // El servidor obliga los suyos: LeX, los suyos y lo que LeX necesita.
        assert_eq!(run(0, &yours, &[server], Others::Needed), [ids[0], [1, 1], [3, 3]]);
        assert_eq!((status().placed, status().forced), (true, true));
        assert_eq!(run(0, &yours, &[server], Others::Below), [ids[0], [1, 1], [2, 2], [3, 3], [4, 4]]);
        assert_eq!(run(0, &yours, &[server], Others::Above), [ids[0], [2, 2], [3, 3], [4, 4], [1, 1]]);
        // Si has quitado LeX de tu lista, manda el servidor como siempre.
        assert_eq!(run(0, &[texture, sky], &[server], Others::Below), [[1, 1]]);
        assert!(!status().placed);
        configure(true, Others::Needed);
    }
}
