//! Las opciones del juego (brillo, campo de visión, balanceo…) en vivo.
//!
//! Se encuentran por la forma del objeto que las guarda y por su nombre en
//! `options.txt`, así que no hay direcciones atadas a una versión.

use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use windows::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL};

use super::memory::{each_chunk, read, text, write};
use crate::input::window;
use crate::{careful, info, warning};

const FOV: &str = "gfx_field_of_view";
const NEAR_TABLES: usize = 0x1000;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Float,
    Bool,
    Int,
    /// Un interruptor para cada forma de jugar (ratón, mando, táctil…).
    Switches,
}

/// La forma de jugar con teclado y ratón.
const MOUSE: u32 = 1;

/// Dónde está el valor para el ratón de una opción que tiene uno por forma de
/// jugar: es una tabla (factor de carga, lista, cuántos) detrás de `at`.
fn switch(at: usize, which: usize) -> Option<usize> {
    let [one, head, n] = read::<[u64; 3]>(at + 8 + which)?;
    (one == 0x3F80_0000 && (1..=8).contains(&n)).then_some(())?;
    let mut node = read::<usize>(head as usize)?;
    for _ in 0..n {
        let [key, _] = read::<[u32; 2]>(node + 0x10)?;
        if key == MOUSE {
            return Some(node + 0x14);
        }
        node = read(node)?;
    }
    None
}
/// Hay dos tablas seguidas: la de ahora y la de fábrica.
const CURRENT: usize = 0;
const FACTORY: usize = 0x40;

/// `at` apunta al puntero de su descripción; el valor va detrás.
#[derive(Clone, Copy, Debug)]
struct Entry {
    at: usize,
    info: usize,
    kind: Kind,
}

/// Márgenes ensanchados y cómo eran.
static RANGES: Mutex<BTreeMap<usize, [f32; 2]>> = Mutex::new(BTreeMap::new());
static ENTRIES: Mutex<Option<HashMap<String, Entry>>> = Mutex::new(None);
static READY: AtomicBool = AtomicBool::new(false);
static GAVE_UP: AtomicBool = AtomicBool::new(false);

fn entry(tag: &str) -> Option<Entry> {
    ENTRIES.lock().unwrap_or_else(|e| e.into_inner()).as_ref()?.get(tag).copied()
}

pub fn ready() -> bool {
    READY.load(Ordering::Acquire)
}
/// Ya no se van a encontrar en esta sesión.
pub fn gave_up() -> bool {
    GAVE_UP.load(Ordering::Relaxed)
}
pub fn count() -> usize {
    ENTRIES.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map_or(0, HashMap::len)
}
pub fn has(tag: &str) -> bool {
    entry(tag).is_some()
}

/// Valor actual; los enteros y los interruptores también como decimal.
pub fn get(tag: &str) -> Option<f32> {
    let e = entry(tag)?;
    // Si el objeto ya no es el mismo, mejor no tocar nada.
    (read::<usize>(e.at)? == e.info).then_some(())?;
    match e.kind {
        Kind::Float => read::<f32>(e.at + 0x10),
        Kind::Bool => read::<u8>(e.at + 8).filter(|v| *v <= 1).map(f32::from),
        Kind::Int => read::<i32>(e.at + 0x10).map(|v| v as f32),
        Kind::Switches => read::<u8>(switch(e.at, CURRENT)?).filter(|v| *v <= 1).map(f32::from),
    }
}

/// El valor que trae el juego de fábrica: lo guarda justo detrás del de ahora.
pub fn factory(tag: &str) -> Option<f32> {
    let e = entry(tag)?;
    (read::<usize>(e.at)? == e.info).then_some(())?;
    match e.kind {
        Kind::Float => read::<f32>(e.at + 0x14).filter(|v| v.is_finite()),
        Kind::Bool => read::<u8>(e.at + 9).filter(|v| *v <= 1).map(f32::from),
        Kind::Int => read::<i32>(e.at + 0x14).map(|v| v as f32),
        Kind::Switches => read::<u8>(switch(e.at, FACTORY)?).filter(|v| *v <= 1).map(f32::from),
    }
}

/// Si entre dos valores de una opción no se nota la diferencia.
pub fn alike(tag: &str, a: f32, b: f32) -> bool {
    let Some(e) = entry(tag).filter(|e| e.kind == Kind::Float) else { return a == b };
    let own = RANGES.lock().unwrap_or_else(|e| e.into_inner()).get(&e.at).copied();
    let [low, high] = own.or_else(|| read(e.at + 8)).unwrap_or([0.0, 0.0]);
    (a - b).abs() <= (high - low) * 0.02
}

pub fn set(tag: &str, value: f32) -> bool {
    let Some(now) = get(tag) else { return false };
    if now == value {
        return true;
    }
    let Some(e) = entry(tag) else { return false };
    match e.kind {
        Kind::Float => {
            // El juego recorta al margen declarado: se ensancha lo justo.
            if let Some([low, high]) = read::<[f32; 2]>(e.at + 8) {
                if value < low || value > high {
                    RANGES.lock().unwrap_or_else(|e| e.into_inner()).entry(e.at).or_insert([low, high]);
                }
                if value < low {
                    write(e.at + 8, value);
                }
                if value > high {
                    write(e.at + 0xC, value);
                }
            }
            write(e.at + 0x10, value)
        }
        Kind::Bool => write(e.at + 8, u8::from(value != 0.0)),
        Kind::Int => write(e.at + 0x10, value as i32),
        Kind::Switches => switch(e.at, CURRENT).is_some_and(|at| write(at, u8::from(value != 0.0))),
    }
}

/// La función del juego que avisa a quien esté pendiente de una opción.
static ANNOUNCER: AtomicUsize = AtomicUsize::new(0);
/// Opciones cambiadas de las que todavía no se ha avisado.
static CHANGED: Mutex<Vec<(String, Entry)>> = Mutex::new(Vec::new());
/// De qué se avisó, con qué valor, cuándo y cuántas veces seguidas.
static SAID: Mutex<BTreeMap<usize, (f32, Instant, u8)>> = Mutex::new(BTreeMap::new());

/// Hay opciones que el juego solo mira cuando le dicen que han cambiado: la
/// sincronía vertical, la distancia de visión, la luz suave… Estas son las que
/// tienen a alguien apuntado para enterarse.
fn awaited(e: &Entry) -> bool {
    // Una lista enlazada que da la vuelta: vacía, se apunta a sí misma.
    let head = e.info + 8;
    read::<usize>(head).is_some_and(|first| first != head && first != 0)
}

/// Como [`set`], y además el juego lo aplica al momento.
pub fn change(tag: &str, value: f32) -> bool {
    if get(tag) == Some(value) {
        return true;
    }
    if !set(tag, value) {
        return false;
    }
    let Some(e) = entry(tag).filter(|e| ANNOUNCER.load(Ordering::Acquire) != 0 && awaited(e) && careful::allowed(tag)) else { return true };
    if worth_saying(&mut SAID.lock().unwrap_or_else(|e| e.into_inner()), e.at, value, Instant::now()) {
        let mut all = CHANGED.lock().unwrap_or_else(|e| e.into_inner());
        if !all.iter().any(|o| o.1.at == e.at) {
            all.push((tag.into(), e));
        }
        drop(all);
        window::call_announce();
    }
    true
}

/// Si el juego no acepta un valor y lo vuelve a cambiar, no se insiste: rehacer
/// el mundo una y otra vez sería peor.
fn worth_saying(said: &mut BTreeMap<usize, (f32, Instant, u8)>, at: usize, value: f32, now: Instant) -> bool {
    let last = said.get(&at).filter(|s| s.0 == value);
    if last.is_some_and(|s| s.2 >= 4 || now.duration_since(s.1) < Duration::from_secs(2)) {
        return false;
    }
    let times = last.map_or(0, |s| s.2) + 1;
    said.insert(at, (value, now, times));
    true
}

/// Avisa de lo cambiado. Solo desde el hilo principal del juego, que es donde
/// lo hacen sus propios ajustes.
pub fn announce() {
    let how = ANNOUNCER.load(Ordering::Acquire);
    let all = std::mem::take(&mut *CHANGED.lock().unwrap_or_else(|e| e.into_inner()));
    careful::begin(all.iter().map(|c| c.0.clone()));
    for (_, e) in all {
        if how != 0 && read::<usize>(e.at) == Some(e.info) {
            // Recibe la lista de quien está pendiente y la opción.
            unsafe { std::mem::transmute::<usize, extern "system" fn(usize, usize)>(how)(e.info, e.at - 8) };
        }
    }
}

/// Encuentra esa función: es lo último que hace el juego al leer una opción de
/// `options.txt`, sea de la clase que sea.
fn announcer(all: &HashMap<String, Entry>) -> Option<usize> {
    // mov rcx,[rsi+8]; mov rdx,rsi; call
    const LAST: [u8; 8] = [0x48, 0x8B, 0x4E, 0x08, 0x48, 0x89, 0xF2, 0xE8];
    let of = |tag: &str| {
        let table = read::<usize>(all.get(tag)?.at - 8)?;
        let load = read::<usize>(table + 0x20)?;
        let code = read::<[u8; 0x180]>(load)?;
        let end = code.windows(LAST.len()).position(|w| w == LAST)? + LAST.len();
        let by = i32::from_le_bytes(code.get(end..end + 4)?.try_into().ok()?);
        (load + end + 4).checked_add_signed(by as isize)
    };
    let found = of(FOV)?;
    ["gfx_smoothlighting", "gfx_viewdistance"].iter().all(|t| of(t) == Some(found)).then_some(found)
}

/// La memoria de una opción, para ver cómo la guarda una versión nueva.
#[cfg(feature = "dev")]
pub fn raw(tag: &str) -> String {
    let Some(e) = entry(tag) else { return "no existe".into() };
    let words: Vec<u64> = (0..20).filter_map(|i| read(e.at - 8 + i * 8)).collect();
    let mut out = format!("{tag} {e:x?}\n  {words:x?}\n");
    for map in if words.get(2) == Some(&0x3f80_0000) { [2, 10] } else { [3, 11] } {
        let (Some(head), Some(n)) = (words.get(map + 1), words.get(map + 2)) else { continue };
        let mut at = read::<u64>(*head as usize).unwrap_or(0);
        for _ in 0..(*n).min(8) {
            let Some(node) = read::<[u32; 8]>(at as usize) else { break };
            out += &format!("  mapa {map}: clave {} valor {:x} ({})\n", node[4], node[5], f32::from_bits(node[5]));
            at = u64::from(node[0]) | u64::from(node[1]) << 32;
        }
    }
    for (i, w) in words.iter().enumerate().skip(2).take(8) {
        if let Some(inner) = read::<[u64; 8]>(*w as usize) {
            out += &format!("  +{:x} → {inner:x?}\n", i * 8);
        }
    }
    out
}

/// Los márgenes vuelven a ser los del juego. Los valores ya tienen que estar
/// dentro de ellos.
pub fn restore_ranges() {
    for (at, range) in std::mem::take(&mut *RANGES.lock().unwrap_or_else(|e| e.into_inner())) {
        write(at + 8, range);
    }
}

/// Todas las opciones encontradas con su valor (para revisar versiones nuevas).
pub fn all() -> Vec<(String, f32)> {
    let mut tags: Vec<String> = ENTRIES.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|e| e.keys().cloned().collect()).unwrap_or_default();
    tags.sort();
    tags.into_iter().filter_map(|t| Some((t.clone(), get(&t)?))).collect()
}

pub fn start(module: std::ops::Range<usize>) {
    std::thread::spawn(move || {
        _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL) };
        for attempt in 0..12 {
            std::thread::sleep(Duration::from_secs(if attempt == 0 { 3 } else { 6 }));
            if !crate::active() {
                return;
            }
            let begin = std::time::Instant::now();
            if let Some(found) = crate::log::guard("opciones", || scan(&module)).flatten() {
                info!("opciones del juego: {} en {:?}", found.len(), begin.elapsed());
                match announcer(&found) {
                    Some(at) => ANNOUNCER.store(at, Ordering::Release),
                    None => warning!("algunas opciones no se aplicarán hasta volver a entrar"),
                }
                *ENTRIES.lock().unwrap_or_else(|e| e.into_inner()) = Some(found);
                READY.store(true, Ordering::Release);
                return;
            }
        }
        GAVE_UP.store(true, Ordering::Relaxed);
        warning!("no se encontraron las opciones del juego");
    });
}

struct Seed {
    at: usize,
    info: usize,
    /// Al revés: así esta nota no se parece a lo que se busca, y la búsqueda no
    /// se encuentra a sí misma en la memoria.
    table: usize,
}

/// De varios objetos con la misma descripción, el que usa el juego: a los demás
/// (copias que quedan en la memoria) no apunta nadie.
fn alive(found: Vec<Seed>) -> Vec<Seed> {
    let mut times: HashMap<usize, usize> = HashMap::new();
    for s in &found {
        *times.entry(s.info).or_default() += 1;
    }
    let doubt: HashMap<usize, usize> = found.iter().enumerate().filter(|(_, s)| times[&s.info] > 1).map(|(i, s)| (s.at - 8, i)).collect();
    if doubt.is_empty() {
        return found;
    }
    let (low, high) = doubt.keys().fold((usize::MAX, 0), |(l, h), a| (l.min(*a), h.max(*a)));
    let mut used = vec![false; found.len()];
    each_chunk(|_, q| {
        for w in q {
            if (low..=high).contains(&(*w as usize))
                && let Some(i) = doubt.get(&(*w as usize))
            {
                used[*i] = true;
            }
        }
        true
    });
    info!("opciones repetidas: {} de {}, con dueño {}", doubt.len(), found.len(), used.iter().filter(|u| **u).count());
    // Primero las que tienen dueño: se queda la primera de cada nombre.
    let mut order: Vec<(bool, Seed)> = found.into_iter().enumerate().map(|(i, s)| (doubt.contains_key(&(s.at - 8)) && !used[i], s)).collect();
    order.sort_by_key(|(orphan, _)| *orphan);
    order.into_iter().map(|(_, s)| s).collect()
}

fn scan(module: &std::ops::Range<usize>) -> Option<HashMap<String, Entry>> {
    // El campo de visión no se confunde con nada: de 30 a 110 y 60 de fábrica.
    // Otro LeX cargado antes puede haber ensanchado ese margen.
    let range = |w: u64| (0.1..=30.0).contains(&f32::from_bits(w as u32)) && (110.0..=180.0).contains(&f32::from_bits((w >> 32) as u32));
    let mut seeds = Vec::new();
    each_chunk(|base, q| {
        for (i, w) in q.windows(4).enumerate() {
            if w[3] >> 32 == 0x4270_0000 && range(w[2]) && module.contains(&(w[0] as usize)) {
                seeds.push(Seed { at: base + (i + 1) * 8, info: w[1] as usize, table: !w[0] as usize });
            }
        }
        true
    });
    // En su descripción está la etiqueta; su sitio vale para todas las demás.
    let tag_at = |info: usize| (0..0x400).step_by(8).find(|o| text(info + o, 64).as_deref() == Some(FOV));
    let (seed, tag) = seeds.iter().find_map(|s| Some((s, tag_at(s.info)?)))?;

    // Las tablas de todas las clases de opción van juntas en el ejecutable; las
    // descripciones, en cambio, pueden estar en cualquier parte.
    let near = !seed.table - NEAR_TABLES..!seed.table + NEAR_TABLES;
    let mut found = Vec::new();
    each_chunk(|base, q| {
        for (i, w) in q.windows(2).enumerate() {
            if near.contains(&(w[0] as usize)) && (0x1_0000..0x7FFF_FFFF_0000).contains(&w[1]) && w[1] % 8 == 0 {
                found.push(Seed { at: base + (i + 1) * 8, info: w[1] as usize, table: !w[0] as usize });
            }
        }
        true
    });
    let found = alive(found);
    let mut raw: HashMap<String, (Entry, usize)> = HashMap::new();
    for s in found {
        let Some(name) = text(s.info + tag, 64).filter(|t| t.contains('_') && t.bytes().all(|b| (32..127).contains(&b))) else { continue };
        raw.entry(name).or_insert((Entry { at: s.at, info: s.info, kind: Kind::Int }, s.table));
    }
    let flag = raw.get("gfx_smoothlighting").map(|e| e.1);
    let switches = raw.get("ctrl_togglecrouch").map(|e| e.1);
    let out: HashMap<String, Entry> = raw
        .into_iter()
        .map(|(tag, (mut e, table))| {
            if table == seed.table {
                e.kind = Kind::Float;
            } else if Some(table) == flag {
                e.kind = Kind::Bool;
            } else if Some(table) == switches {
                e.kind = Kind::Switches;
            }
            (tag, e)
        })
        .collect();
    out.contains_key(FOV).then_some(out)
}

/// Cambios que LeX mantiene mientras un módulo está activo. El valor que tenías
/// se guarda en disco, aunque ya fuera ese: así se sabe siempre qué es cosa de
/// un módulo, y si el juego se cierra de golpe vuelve a su sitio.
#[derive(Default)]
pub struct Keeper {
    originals: BTreeMap<String, f32>,
    dirty: bool,
}

impl Keeper {
    pub fn load(dir: &std::path::Path) -> Self {
        let originals = std::fs::read(dir.join("originales.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Keeper { originals, dirty: false }
    }

    pub fn save(&mut self, dir: &std::path::Path) {
        if std::mem::take(&mut self.dirty)
            && let Ok(json) = serde_json::to_vec_pretty(&self.originals)
            && let Err(e) = lex_core::config::write_atomic(&dir.join("originales.json"), &json)
        {
            warning!("originales.json: {e}");
        }
    }

    pub fn original(&self, tag: &str) -> Option<f32> {
        self.originals.get(tag).copied()
    }

    /// Aplica lo pedido y suelta lo que ya no se pide. `rest` dice a dónde
    /// vuelve algo al soltarlo: recibe lo que tenías y lo que hay. `get` y `set`
    /// se reciben para poder probarlo sin el juego.
    pub fn apply(&mut self, wanted: &HashMap<&str, f32>, get: impl Fn(&str) -> Option<f32>, mut set: impl FnMut(&str, f32) -> bool, rest: impl Fn(&str, f32, f32) -> f32) {
        let gone: Vec<String> = self.originals.keys().filter(|t| !wanted.contains_key(t.as_str())).cloned().collect();
        for tag in gone {
            let own = self.originals[&tag];
            if get(&tag).is_some_and(|now| set(&tag, rest(&tag, own, now))) {
                self.originals.remove(&tag);
                self.dirty = true;
            }
        }
        for (tag, value) in wanted {
            let Some(now) = get(tag) else { continue };
            if !self.originals.contains_key(*tag) {
                self.originals.insert((*tag).into(), now);
                self.dirty = true;
            }
            if now != *value {
                set(tag, *value);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn finds_options_by_shape_and_changes_them() {
        // Una maqueta de cómo los guarda el juego.
        #[repr(C)]
        struct Info {
            before: [u64; 5],
            tag: [u64; 4],
        }
        let info = |name: &str| {
            let text = Box::leak(format!("{name}\0").into_boxed_str());
            let tag = if name.len() < 16 {
                let mut inline = [0u8; 16];
                inline[..name.len()].copy_from_slice(name.as_bytes());
                [u64::from_le_bytes(inline[..8].try_into().unwrap()), u64::from_le_bytes(inline[8..].try_into().unwrap()), name.len() as u64, 15]
            } else {
                [text.as_ptr() as u64, 0, name.len() as u64, 31]
            };
            Info { before: [0; 5], tag }
        };
        let infos = Box::leak(Box::new([info(FOV), info("gfx_smoothlighting"), info("gfx_viewdistance")]));
        let tables = [0u64; 3];
        let table = |i: usize| (&raw const tables[i]) as u64;
        let bits = |a: f32, b: f32| u64::from(a.to_bits()) | u64::from(b.to_bits()) << 32;
        // Pieza a pieza: así no queda en la pila otra copia con la misma forma.
        let objects = Box::leak(vec![[0u64; 4]; 3].into_boxed_slice());
        for (i, (a, b)) in [(bits(30.0, 110.0), bits(70.0, 60.0)), (0x0101, 0), (0, 32 << 32 | 12)].into_iter().enumerate() {
            (objects[i][3], objects[i][2]) = (b, a);
            objects[i][1] = (&raw const infos[i]) as u64;
            objects[i][0] = table(i);
        }
        // El rango del «programa» del juego son aquí las tablas de la maqueta.
        let module = table(0) as usize..table(0) as usize + 24;
        let found = scan(&module).expect("no se encontraron");
        assert_eq!(found["gfx_smoothlighting"].kind, Kind::Bool);
        *ENTRIES.lock().unwrap() = Some(found);
        assert_eq!((get(FOV), get("gfx_smoothlighting"), get("gfx_viewdistance")), (Some(70.0), Some(1.0), Some(12.0)));
        // Al lado de cada valor está el de fábrica.
        assert_eq!((factory(FOV), factory("gfx_smoothlighting"), factory("gfx_viewdistance"), factory("no_existe")), (Some(60.0), Some(1.0), Some(32.0), None));
        assert!(alike(FOV, 90.0, 90.5) && !alike(FOV, 90.0, 95.0));
        assert!(alike("gfx_viewdistance", 6.0, 6.0) && !alike("gfx_viewdistance", 6.0, 7.0));
        assert!(set(FOV, 130.0) && set("gfx_smoothlighting", 0.0) && set("gfx_viewdistance", 6.0));
        assert_eq!((get(FOV), get("gfx_smoothlighting"), get("gfx_viewdistance")), (Some(130.0), Some(0.0), Some(6.0)));
        // El margen se ensanchó para que el juego no lo recorte.
        assert_eq!(objects[0][2], bits(30.0, 130.0));
        // Otra carga de LeX lo sigue reconociendo así, y al salir vuelve.
        assert_eq!(scan(&module).expect("no se encontraron con el margen ancho").len(), 3);
        restore_ranges();
        assert_eq!(objects[0][2], bits(30.0, 110.0));
        assert_eq!(get("no_existe"), None);
    }

    /// Un valor que el juego no acepta no se le repite sin parar.
    #[test]
    fn a_change_the_game_refuses_is_not_repeated_forever() {
        let (mut said, start) = (BTreeMap::new(), Instant::now());
        let mut say = |value: f32, ms: u64| worth_saying(&mut said, 1, value, start + Duration::from_millis(ms));
        assert!(say(8.0, 0) && !say(8.0, 250));
        // Encender y apagar deprisa sí se dice cada vez.
        assert!(say(6.0, 300) && say(8.0, 400) && say(6.0, 500));
        let times = (1..40).filter(|i| say(9.0, i * 3000)).count();
        assert_eq!(times, 4);
        assert!(say(6.0, 200_000));
    }

    /// Lo que ya estaba como lo pide el módulo también es cosa suya: al apagarlo
    /// se suelta, y al irse LeX queda como lo tenía el jugador.
    #[test]
    fn what_was_already_like_that_is_let_go_too() {
        let game = RefCell::new(HashMap::from([("a".to_string(), 0.0f32)]));
        let run = |k: &mut Keeper, wanted: &[(&str, f32)], rest: fn(&str, f32, f32) -> f32| {
            let wanted: HashMap<&str, f32> = wanted.iter().copied().collect();
            k.apply(&wanted, |t| game.borrow().get(t).copied(), |t, v| game.borrow_mut().insert(t.into(), v).is_some(), rest);
        };
        let factory = |_: &str, own: f32, now: f32| if own == now { 1.0 } else { own };
        let mut k = Keeper::default();
        run(&mut k, &[("a", 0.0)], factory);
        assert_eq!((game.borrow()["a"], k.original("a")), (0.0, Some(0.0)));
        run(&mut k, &[], factory);
        assert_eq!((game.borrow()["a"], k.original("a")), (1.0, None));
        // Y otra vez, las que se quiera.
        run(&mut k, &[("a", 0.0)], factory);
        assert_eq!(game.borrow()["a"], 0.0);
        run(&mut k, &[], factory);
        assert_eq!(game.borrow()["a"], 1.0);
        game.borrow_mut().insert("a".into(), 0.0);
        run(&mut k, &[("a", 0.0)], factory);
        run(&mut k, &[], |_, own, _| own);
        assert_eq!(game.borrow()["a"], 0.0);
    }

    #[test]
    fn the_keeper_puts_everything_back() {
        let game = RefCell::new(HashMap::from([("a".to_string(), 1.0f32), ("b".to_string(), 5.0)]));
        let run = |k: &mut Keeper, wanted: &[(&str, f32)]| {
            let wanted: HashMap<&str, f32> = wanted.iter().copied().collect();
            k.apply(&wanted, |t| game.borrow().get(t).copied(), |t, v| game.borrow_mut().insert(t.into(), v).is_some(), |_, own, _| own);
        };
        let dir = std::env::temp_dir().join(format!("lex-guardian-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut k = Keeper::default();
        run(&mut k, &[("a", 9.0), ("no_existe", 3.0)]);
        assert_eq!(game.borrow()["a"], 9.0);
        k.save(&dir);
        // El juego se cierra de golpe y se vuelve a abrir.
        let mut k = Keeper::load(&dir);
        run(&mut k, &[("a", 9.0)]);
        assert_eq!(k.original("a"), Some(1.0));
        run(&mut k, &[]);
        assert_eq!(game.borrow()["a"], 1.0);
        assert_eq!(k.original("a"), None);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
