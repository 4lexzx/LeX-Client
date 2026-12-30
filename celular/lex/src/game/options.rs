//! Las opciones del juego (brillo, campo de visión, balanceo…) en vivo, y cómo
//! las tenías antes de que LeX las tocara.
//!
//! El juego apunta cada opción, al crearla, llamando a una función de una tabla. LeX
//! está puesto antes de que arranque: ocupa ese sitio y las recoge según nacen, sin
//! rebuscar por la memoria. De ahí en adelante se guardan como en PC.

use std::collections::{BTreeMap, HashMap};
use std::ffi::{c_int, c_void};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use super::memory::{bytes_of, read, text_of, write};
use super::offsets;
use crate::hook::scan::arm;
use crate::hook::{Original, vtable};
use crate::{careful, info, warning};

const FOV: &str = "gfx_field_of_view";

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Float,
    Bool,
    Int,
    /// Un interruptor para cada forma de jugar.
    Switches,
}

/// Las formas de jugar que puede haber en un celular: con ratón, con el dedo y con mando.
const MODES: [u32; 3] = [1, 2, 3];
/// Separa el nombre de una opción de la forma de jugar: «ctrl_togglecrouch@2».
const OF: char = '@';

/// El valor de ahora, y detrás el que trae el juego de fábrica.
const CURRENT: usize = 0;
const FACTORY: usize = 1;

#[derive(Clone, Copy, PartialEq, Debug)]
struct Entry {
    at: usize,
    /// Su clase y su ficha: si cambian, ya no es la misma opción.
    table: usize,
    info: usize,
    kind: Kind,
}

/// Dónde está el valor de una forma de jugar: es una tabla (casillas, cuántas, la
/// primera, cuántos hay y factor de carga) con una ficha para cada una.
fn switch(at: usize, mode: u32) -> Option<usize> {
    let [_, _, mut node, n, full] = read::<[u64; 5]>(at)?;
    (full as u32 == 0x3F80_0000 && (1..=8).contains(&n)).then_some(())?;
    for _ in 0..n {
        let [next, _, key] = read::<[u64; 3]>(node as usize)?;
        if key as u32 == mode {
            return Some(node as usize + 0x14);
        }
        node = next;
    }
    None
}

impl Entry {
    fn alive(&self) -> bool {
        read::<[usize; 2]>(self.at) == Some([self.table, self.info])
    }

    /// Otra opción puede mandar sobre esta: cuenta la última de la cadena.
    fn ruling(mut self) -> Option<Entry> {
        for _ in 0..4 {
            match read::<usize>(self.info + OVER.load(Ordering::Relaxed))? {
                0 => return Some(self),
                other => {
                    let [table, info] = read::<[usize; 2]>(other)?;
                    self = Entry { at: other, table, info, ..self };
                }
            }
        }
        None
    }

    /// Dónde está su valor, y cuántos bytes ocupa.
    fn place(&self, mode: u32, which: usize) -> Option<usize> {
        match self.kind {
            Kind::Float | Kind::Int => Some(self.at + 0x18 + which * 4),
            Kind::Bool => Some(self.at + 0x10 + which),
            Kind::Switches => switch(self.at + 0x10 + which * 0x28, mode),
        }
    }

    fn value(&self, mode: u32, which: usize) -> Option<f32> {
        let at = self.place(mode, which)?;
        match self.kind {
            Kind::Float => read::<f32>(at).filter(|v| v.is_finite()),
            Kind::Int => read::<i32>(at).map(|v| v as f32),
            Kind::Bool | Kind::Switches => read::<u8>(at).filter(|v| *v <= 1).map(f32::from),
        }
    }
}

/// Las que ha ido creando el juego: la opción, su clase y su ficha.
static SEEN: Mutex<Vec<[usize; 3]>> = Mutex::new(Vec::new());
static COUNT: AtomicUsize = AtomicUsize::new(0);
/// Cuántas había al ponerles nombre, y cuántas al mirar por última vez y cuándo.
static NAMED: AtomicUsize = AtomicUsize::new(0);
static CALM: Mutex<(usize, f64)> = Mutex::new((0, 0.0));
/// Con el mismo nombre puede haber varias: vale la primera que siga viva.
static ENTRIES: Mutex<Option<HashMap<String, Vec<Entry>>>> = Mutex::new(None);
static READY: AtomicBool = AtomicBool::new(false);
static GAVE_UP: AtomicBool = AtomicBool::new(false);
/// Desfase, en la ficha de una opción, de la que manda sobre ella.
static OVER: AtomicUsize = AtomicUsize::new(0);
/// Márgenes ensanchados y cómo eran.
static RANGES: Mutex<BTreeMap<usize, [f32; 2]>> = Mutex::new(BTreeMap::new());

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(|e| e.into_inner())
}

type Register = unsafe extern "C" fn(*mut c_void, *mut usize) -> *mut c_void;
type Sensitivity = unsafe extern "C" fn(*mut c_void, u32) -> f32;
type Poll = unsafe extern "C" fn(c_int, *mut c_int, *mut c_int, *mut *mut c_void) -> c_int;
static REGISTER: Original = Original::new();
static SENSITIVITY: Original = Original::new();
static POLL: Original = Original::new();
/// Por cuánto se multiplica lo que gira la vista, como decimal.
static TURNING: AtomicU32 = AtomicU32::new(0x3F80_0000);

/// El juego apunta una opción nueva. Al guardarla vacía lo que le dan: se mira antes.
unsafe extern "C" fn register(all: *mut c_void, option: *mut usize) -> *mut c_void {
    unsafe {
        let at = option.as_ref().copied().unwrap_or(0);
        if let Some([table, info]) = read::<[usize; 2]>(at) {
            let mut seen = lock(&SEEN);
            seen.push([at, table, info]);
            COUNT.store(seen.len(), Ordering::Release);
        }
        REGISTER.get::<Register>()(all, option)
    }
}

unsafe extern "C" fn sensitivity(all: *mut c_void, mode: u32) -> f32 {
    let own = unsafe { SENSITIVITY.get::<Sensitivity>()(all, mode) };
    if crate::active() { own * f32::from_bits(TURNING.load(Ordering::Relaxed)) } else { own }
}

/// Se gira más o menos deprisa de lo que dice el juego. 1 es lo normal.
pub fn turn_by(by: f32) {
    TURNING.store(by.clamp(0.02, 4.0).to_bits(), Ordering::Relaxed);
}
/// Si se puede cambiar lo que se gira.
pub fn turns() -> bool {
    SENSITIVITY.is_set()
}

/// El hilo del juego pregunta en cada vuelta si Android tiene algo para él: al acabar es
/// buen momento para lo que solo acepta desde ahí. El otro que pregunta, el que marca el
/// ritmo de los fotogramas, se queda esperando.
unsafe extern "C" fn poll(wait: c_int, file: *mut c_int, events: *mut c_int, data: *mut *mut c_void) -> c_int {
    let what = unsafe { POLL.get::<Poll>()(wait, file, events, data) };
    if what >= 0 && !data.is_null() {
        unsafe { crate::input::focus::seen(what, *data, crate::sys::looper) };
    } else if wait == 0 && PENDING.load(Ordering::Relaxed) && crate::active() {
        crate::log::guard("avisar de las opciones", announce);
    }
    what
}

/// Hay que llamarla antes de que el juego arranque.
pub fn install(base: usize, o: Option<&offsets::Options>) {
    let ok = o.is_some_and(|o| {
        OVER.store(o.over as usize, Ordering::Relaxed);
        if let Some(at) = o.sensitivity {
            unsafe { vtable::replace((base + at as usize) as _, 0, sensitivity as *const (), &SENSITIVITY) };
        }
        unsafe { vtable::replace((base + o.register as usize) as _, 0, register as *const (), &REGISTER) }
    });
    GAVE_UP.store(!ok, Ordering::Relaxed);
    if ok && !unsafe { crate::hook::import(crate::hook::GAME, c"ALooper_pollOnce", poll as *const (), &POLL) } {
        warning!("algunas opciones no se aplicarán hasta volver a entrar");
    }
}

pub fn ready() -> bool {
    let seen = COUNT.load(Ordering::Acquire);
    if seen != NAMED.load(Ordering::Acquire) {
        settle(seen, crate::now());
    }
    READY.load(Ordering::Acquire)
}

/// Les pone nombre cuando dejan de llegar: el juego las crea todas seguidas.
fn settle(seen: usize, now: f64) {
    let mut calm = lock(&CALM);
    if calm.0 != seen {
        *calm = (seen, now);
    }
    if now - calm.1 < 0.25 {
        return;
    }
    NAMED.store(seen, Ordering::Release);
    let Some(all) = named(&lock(&SEEN).clone()) else {
        if !READY.load(Ordering::Relaxed) {
            GAVE_UP.store(true, Ordering::Relaxed);
            warning!("opciones del juego: {seen} con una forma que no se conoce");
        }
        return;
    };
    match announcer(&all) {
        Some(at) => ANNOUNCER.store(at, Ordering::Release),
        None => warning!("no se encontró cómo avisar al juego de un cambio en sus opciones"),
    }
    info!("opciones del juego: {} de {seen}", all.len());
    *lock(&ENTRIES) = Some(all);
    READY.store(true, Ordering::Release);
}

/// En la ficha está su nombre de `options.txt`: el sitio se aprende con una y vale para
/// todas. La clase dice cómo guarda el valor.
fn named(seen: &[[usize; 3]]) -> Option<HashMap<String, Vec<Entry>>> {
    type Card = [u64; 64];
    let cards: Vec<Option<Card>> = seen.iter().map(|s| read(s[2])).collect();
    let mut known = [0u8; 24];
    known[0] = (FOV.len() as u8) << 1;
    known[1..=FOV.len()].copy_from_slice(FOV.as_bytes());
    let place = cards.iter().flatten().find_map(|c| bytes_of(c).chunks_exact(8).enumerate().find(|(i, _)| bytes_of(c)[i * 8..].starts_with(&known[..=FOV.len()])).map(|(i, _)| i))?;
    let names: Vec<Option<String>> = cards.iter().map(|c| text_of(c.as_ref()?.get(place..place + 3)?.try_into().ok()?, 96)).collect();
    let table = |tag: &str| names.iter().position(|n| n.as_deref() == Some(tag)).map(|i| seen[i][1]);
    let kinds: HashMap<usize, Kind> = [("game_thirdperson", Kind::Int), ("gfx_viewdistance", Kind::Int), ("gfx_smoothlighting", Kind::Bool), ("ctrl_togglecrouch", Kind::Switches), (FOV, Kind::Float)]
        .into_iter()
        .filter_map(|(tag, kind)| Some((table(tag)?, kind)))
        .collect();
    let mut out: HashMap<String, Vec<Entry>> = HashMap::new();
    for (name, [at, table, info]) in names.into_iter().zip(seen) {
        if let (Some(name), Some(kind)) = (name.filter(|n| !n.is_empty()), kinds.get(table)) {
            out.entry(name).or_default().push(Entry { at: *at, table: *table, info: *info, kind: *kind });
        }
    }
    Some(out)
}

/// Ya no se van a encontrar en esta sesión.
pub fn gave_up() -> bool {
    GAVE_UP.load(Ordering::Relaxed)
}
pub fn count() -> usize {
    lock(&ENTRIES).as_ref().map_or(0, HashMap::len)
}

/// La opción que manda y la forma de jugar que se pregunta: si no se dice, la de ahora.
fn entry(tag: &str) -> Option<(Entry, u32)> {
    let (tag, mode) = tag.split_once(OF).map_or((tag, None), |(t, m)| (t, m.parse().ok()));
    let e = lock(&ENTRIES).as_ref()?.get(tag)?.iter().copied().find(Entry::alive)?;
    Some((e.ruling()?, mode.unwrap_or_else(crate::input::mode)))
}

/// Los nombres con los que se cambia una opción: si tiene un valor para cada forma de
/// jugar, uno por cada una; así cada valor vuelve a su sitio.
pub fn each(tag: &str) -> Vec<String> {
    match entry(tag) {
        Some((e, _)) if e.kind == Kind::Switches => MODES.iter().filter(|m| e.place(**m, CURRENT).is_some()).map(|m| format!("{tag}{OF}{m}")).collect(),
        _ => vec![tag.into()],
    }
}

/// Valor actual; los enteros y los interruptores también como decimal.
pub fn get(tag: &str) -> Option<f32> {
    let (e, mode) = entry(tag)?;
    e.value(mode, CURRENT)
}
/// El valor que trae el juego de fábrica: lo guarda justo detrás del de ahora.
pub fn factory(tag: &str) -> Option<f32> {
    let (e, mode) = entry(tag)?;
    e.value(mode, FACTORY)
}

/// Todas, con su valor: para revisar versiones nuevas.
#[cfg(feature = "dev")]
pub fn all() -> Vec<(String, f32)> {
    let mut tags: Vec<String> = lock(&ENTRIES).as_ref().map(|e| e.keys().cloned().collect()).unwrap_or_default();
    tags.sort();
    tags.into_iter().filter_map(|t| Some((t.clone(), get(&t)?))).collect()
}

/// Si entre dos valores de una opción no se nota la diferencia.
pub fn alike(tag: &str, a: f32, b: f32) -> bool {
    let Some((e, _)) = entry(tag).filter(|e| e.0.kind == Kind::Float) else { return a == b };
    let own = lock(&RANGES).get(&e.at).copied();
    let [low, high] = own.or_else(|| read(e.at + 0x10)).unwrap_or([0.0, 0.0]);
    (a - b).abs() <= (high - low) * 0.002
}

pub fn set(tag: &str, value: f32) -> bool {
    let Some((e, mode)) = entry(tag) else { return false };
    let Some(at) = e.value(mode, CURRENT).and_then(|now| if now == value { None } else { e.place(mode, CURRENT) }) else { return e.value(mode, CURRENT) == Some(value) };
    match e.kind {
        Kind::Float => {
            // El juego recorta al margen declarado: se ensancha lo justo.
            if let Some([low, high]) = read::<[f32; 2]>(e.at + 0x10)
                && !(low..=high).contains(&value)
            {
                lock(&RANGES).entry(e.at).or_insert([low, high]);
                write(e.at + 0x10, [low.min(value), high.max(value)]);
            }
            write(at, value)
        }
        Kind::Int => write(at, value as i32),
        Kind::Bool | Kind::Switches => write(at, u8::from(value != 0.0)),
    }
}

/// La función del juego que avisa a quien esté pendiente de una opción.
static ANNOUNCER: AtomicUsize = AtomicUsize::new(0);
/// Opciones cambiadas de las que todavía no se ha avisado.
static CHANGED: Mutex<Vec<(String, Entry)>> = Mutex::new(Vec::new());
static PENDING: AtomicBool = AtomicBool::new(false);
/// De qué se avisó, con qué valor, cuándo y cuántas veces seguidas.
static SAID: Mutex<BTreeMap<usize, (f32, Instant, u8)>> = Mutex::new(BTreeMap::new());

/// Hay opciones que el juego solo mira cuando le dicen que han cambiado: la distancia de
/// visión, la luz suave… Son las que tienen a alguien apuntado para enterarse.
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
    let Some((e, _)) = entry(tag).filter(|(e, _)| ANNOUNCER.load(Ordering::Acquire) != 0 && POLL.is_set() && awaited(e) && careful::allowed(tag)) else { return true };
    if worth_saying(&mut lock(&SAID), e.at, value, Instant::now()) {
        let mut all = lock(&CHANGED);
        if !all.iter().any(|o| o.1.at == e.at) {
            all.push((tag.into(), e));
        }
        PENDING.store(true, Ordering::Release);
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

/// Avisa de lo cambiado. Solo desde el hilo del juego, que es donde lo hacen sus
/// propios ajustes.
fn announce() {
    PENDING.store(false, Ordering::Relaxed);
    let how = ANNOUNCER.load(Ordering::Acquire);
    let all = std::mem::take(&mut *lock(&CHANGED));
    careful::begin(all.iter().map(|c| c.0.clone()));
    for (_, e) in all {
        if how != 0 && e.alive() {
            // Recibe la lista de quien está pendiente y la opción.
            unsafe { std::mem::transmute::<usize, extern "C" fn(usize, usize)>(how)(e.info, e.at) };
        }
    }
}

/// Encuentra esa función: es lo último que hace el juego al leer una opción de
/// `options.txt`, sea de la clase que sea.
fn announcer(all: &HashMap<String, Vec<Entry>>) -> Option<usize> {
    /// En la tabla de una opción, la función que la lee del archivo.
    const LOAD: usize = 0x18;
    // ldr x0, [x19, #8] · mov x1, x19
    const LAST: [u32; 2] = [0xF940_0660, 0xAA13_03E1];
    let of = |tag: &str| {
        let load = read::<usize>(all.get(tag)?.first()?.table + LOAD)?;
        let code = read::<[u32; 72]>(load)?;
        let from = code.windows(2).position(|w| w == LAST)? + 2;
        code[from..].iter().take(3).enumerate().find_map(|(i, w)| arm::call(*w, 0).map(|by| (load + (from + i) * 4).wrapping_add_signed(by as i32 as isize)))
    };
    let found = of(FOV)?;
    ["gfx_smoothlighting", "gfx_viewdistance"].iter().all(|t| of(t) == Some(found)).then_some(found)
}

/// Los márgenes que se ensancharon vuelven a ser los del juego. Los valores ya tienen
/// que estar dentro de ellos.
pub fn restore_ranges() {
    for (at, range) in std::mem::take(&mut *lock(&RANGES)) {
        write(at + 0x10, range);
    }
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
    pub fn apply(&mut self, wanted: &HashMap<String, f32>, get: impl Fn(&str) -> Option<f32>, mut set: impl FnMut(&str, f32) -> bool, rest: impl Fn(&str, f32, f32) -> f32) {
        let gone: Vec<String> = self.originals.keys().filter(|t| !wanted.contains_key(*t)).cloned().collect();
        for tag in gone {
            let own = self.originals[&tag];
            if get(&tag).is_some_and(|now| set(&tag, rest(&tag, own, now))) {
                self.originals.remove(&tag);
                self.dirty = true;
            }
        }
        for (tag, value) in wanted {
            let Some(now) = get(tag) else { continue };
            if !self.originals.contains_key(tag) {
                self.originals.insert(tag.clone(), now);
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

    /// Lo que se deja quieto hasta el final de las pruebas, como en la memoria del juego.
    fn still<T: Copy, const N: usize>(v: [T; N]) -> &'static mut [T; N] {
        Box::leak(Box::new(v))
    }
    fn at<T>(v: &T) -> u64 {
        (&raw const *v) as u64
    }
    fn two(a: f32, b: f32) -> u64 {
        u64::from(a.to_bits()) | u64::from(b.to_bits()) << 32
    }

    /// La ficha de una opción, con su nombre donde lo pone el juego y nadie pendiente.
    fn card(tag: &str) -> &'static mut [u64; 64] {
        let c = still([0u64; 64]);
        (c[1], c[2]) = (at(&c[1]), at(&c[1]));
        if tag.len() <= 22 {
            let mut short = [0u8; 24];
            short[0] = (tag.len() as u8) << 1;
            short[1..=tag.len()].copy_from_slice(tag.as_bytes());
            for i in 0..3 {
                c[34 + i] = u64::from_le_bytes(short[i * 8..][..8].try_into().unwrap());
            }
        } else {
            let text = Box::leak(format!("{tag}\0").into_boxed_str());
            c[34..37].copy_from_slice(&[(text.len() as u64).next_multiple_of(16) + 16 | 1, tag.len() as u64, text.as_ptr() as u64]);
        }
        c
    }

    /// Una tabla con un valor para cada forma de jugar.
    fn by_mode(values: [(u32, bool); 3]) -> [u64; 5] {
        let mut next = 0;
        for (mode, on) in values {
            next = at(still([next, u64::from(mode), u64::from(mode) | u64::from(on) << 32]));
        }
        [0x10, 5, next, values.len() as u64, 0x3F80_0000]
    }

    /// Todo el recorrido, con una maqueta de cómo las guarda el juego: nacen, se les pone
    /// nombre, se cambian, se avisa y vuelven a su sitio.
    #[test]
    fn options_are_caught_as_they_are_born_and_changed() {
        static HEARD: Mutex<Vec<[usize; 2]>> = Mutex::new(Vec::new());
        extern "C" fn hear(info: usize, option: usize) {
            lock(&HEARD).push([info, option]);
        }
        unsafe extern "C" fn keep(_: *mut c_void, option: *mut usize) -> *mut c_void {
            unsafe { std::mem::take(&mut *option) as *mut c_void }
        }
        // Lo que lee cada clase del archivo acaba avisando: ldr, mov, str y bl.
        static LOAD: [AtomicU32; 5] = [const { AtomicU32::new(0xD503_201F) }; 5];
        let here = at(&LOAD[4]);
        for (place, word) in LOAD[1..].iter().zip([0xF940_0660, 0xAA13_03E1, 0xBD00_1A61, 0x9400_0000 | (((hear as *const () as u64).wrapping_sub(here) >> 2) as u32 & 0x3FF_FFFF)]) {
            place.store(word, Ordering::Relaxed);
        }
        let table = || at(still([0, 0, 0, at(&LOAD), 0, 0]));
        let [float, flag, number, list, modes, words] = std::array::from_fn(|_| table());
        let wide = card(FOV);
        // Alguien está pendiente del campo de visión.
        wide[1] = 0x1234_5678;
        let light = card("gfx_smoothlighting");
        let fov = still([float, at(wide), two(30.0, 110.0), two(70.0, 60.0), 0]);
        let smooth = still([flag, at(light), 0x0101, 0]);
        let far = still([number, at(card("gfx_viewdistance")), 32 << 32 | 5, 32 << 32 | 12, 0]);
        let looks = still([list, at(card("game_thirdperson")), 0, 0, 0]);
        let crouch = card("ctrl_togglecrouch");
        let (now, own) = (by_mode([(1, false), (2, true), (3, false)]), by_mode([(1, false), (2, true), (3, false)]));
        let crouch = still([modes, at(crouch), now[0], now[1], now[2], now[3], now[4], own[0], own[1], own[2], own[3], own[4]]);
        let name = still([words, at(card("mp_username")), 0, 0]);
        let long = still([flag, at(card("una_opcion_con_un_nombre_bien_largo")), 0x0001, 0]);

        REGISTER.set(keep as *const ());
        let born = |option: u64| {
            let mut held = option as usize;
            let same = unsafe { register(std::ptr::null_mut(), &mut held) } as u64;
            assert_eq!((same, held), (option, 0));
        };
        OVER.store(0x1A0, Ordering::Relaxed);
        for one in [at(name), at(smooth), at(looks), at(fov), at(far), at(crouch), at(long)] {
            born(one);
        }
        // Mientras siguen llegando no se toca nada.
        settle(7, 10.0);
        assert!(!READY.load(Ordering::Relaxed) && get(FOV).is_none());
        settle(7, 10.3);
        assert!(READY.load(Ordering::Relaxed) && !gave_up());
        // La del nombre no se sabe cómo se guarda: se deja en paz.
        assert_eq!((count(), get("mp_username"), get("no_existe")), (6, None, None));
        assert_eq!((get(FOV), get("gfx_smoothlighting"), get("gfx_viewdistance"), get("una_opcion_con_un_nombre_bien_largo")), (Some(70.0), Some(1.0), Some(12.0), Some(1.0)));
        assert_eq!((factory(FOV), factory("gfx_viewdistance"), factory("una_opcion_con_un_nombre_bien_largo")), (Some(60.0), Some(32.0), Some(0.0)));
        // Tus 89 no son los 90 del módulo: al apagarlo vuelven los tuyos.
        assert!(alike(FOV, 90.0, 90.1) && !alike(FOV, 90.0, 89.0) && !alike("gfx_viewdistance", 6.0, 7.0));

        // Un valor para cada forma de jugar: cada uno por su lado.
        assert_eq!(each("ctrl_togglecrouch"), ["ctrl_togglecrouch@1", "ctrl_togglecrouch@2", "ctrl_togglecrouch@3"]);
        assert_eq!((each(FOV), each("no_existe")), (vec![FOV.to_string()], vec!["no_existe".to_string()]));
        assert!(set("ctrl_togglecrouch@1", 1.0));
        assert_eq!([1, 2, 3].map(|m| get(&format!("ctrl_togglecrouch@{m}"))), [Some(1.0), Some(1.0), Some(0.0)]);
        assert_eq!((factory("ctrl_togglecrouch@1"), factory("ctrl_togglecrouch@2")), (Some(0.0), Some(1.0)));

        // Se cambian, y el margen se ensancha para que el juego no lo recorte.
        assert!(set(FOV, 130.0) && set("gfx_smoothlighting", 0.0) && set("gfx_viewdistance", 6.0) && !set("no_existe", 1.0));
        assert_eq!((fov[2], fov[3], smooth[2], far[3]), (two(30.0, 130.0), two(130.0, 60.0), 0x0100, 32 << 32 | 6));

        // Solo se avisa de la que alguien espera, y con la vuelta del juego.
        POLL.set(keep as *const ());
        assert!(change(FOV, 95.0) && change("gfx_smoothlighting", 1.0));
        assert!(PENDING.load(Ordering::Relaxed) && lock(&HEARD).is_empty());
        announce();
        assert_eq!(*lock(&HEARD), [[at(wide) as usize, at(fov) as usize]]);
        restore_ranges();
        assert_eq!(fov[2], two(30.0, 110.0));

        // Otra manda sobre ella: se lee y se cambia la otra.
        let above = still([float, at(card(FOV)), two(30.0, 110.0), two(80.0, 60.0), 0]);
        wide[52] = at(above);
        assert!(get(FOV) == Some(80.0) && set(FOV, 81.0));
        assert_eq!((above[3], fov[3]), (two(81.0, 60.0), two(95.0, 60.0)));
        wide[52] = 0;
        // El juego la tira y hace otra: vale la nueva, y a la vieja no se la toca.
        let fresh = still([float, at(card(FOV)), two(30.0, 110.0), two(75.0, 60.0), 0]);
        born(at(fresh));
        fov[0] = words;
        assert_eq!(get(FOV), None);
        settle(8, 20.0);
        settle(8, 20.3);
        assert_eq!((get(FOV), count()), (Some(75.0), 6));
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
            let wanted: HashMap<String, f32> = wanted.iter().map(|(t, v)| (t.to_string(), *v)).collect();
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
            let wanted: HashMap<String, f32> = wanted.iter().map(|(t, v)| (t.to_string(), *v)).collect();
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
