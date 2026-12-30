//! Lo que cada jugador carga encima en un servidor: solo los cosméticos que llevas y los
//! últimos que te has puesto.
//!
//! El paquete de LeX va sobre el jugador, y para el juego eso son todos los jugadores: cada
//! uno arrastra los modelos, los movimientos y los efectos de todos los cosméticos aunque
//! no los lleve. En un mundo tuyo da igual, pero en el lobby de un servidor hay decenas. Por
//! eso ahí, y en el inicio, el juego lee uno ligero; en tus mundos, el entero, para que te
//! puedas cambiar de todo sin salir.
//!
//! El juego vuelve a leer los paquetes cada vez que entras a un sitio. Lo que te pongas en
//! un servidor y no estuviera entre los últimos se ve al volver a entrar.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{LazyLock, Mutex, RwLock};

use lex_cosmetics::catalog::{self, Slot};
use serde_json::{Map, Value as Json, json};

use crate::hook::files;
use crate::{info, warning};

/// Los cosméticos que hay, por su nombre en el paquete: `wings_seraph`.
pub type Keep = BTreeSet<String>;
/// Lo que llevas en cada ranura.
pub type Worn = [Option<usize>; Slot::ALL.len()];

/// Cuántos hay a mano, contando lo que llevas. Cada uno lo paga todo el lobby.
const RECENT: usize = 10;
const NOTE: &str = "ligero.json";
/// Sube cuando cambia lo que se quita, para que se haga otra vez.
const SHAPE: u32 = 2;
/// El juego lee una mientras se prepara la otra.
const FOLDERS: [&str; 2] = ["ligero-a", "ligero-b"];
/// Lo que cambia de uno a otro. Los dibujos, los sonidos y la interfaz son los del entero.
pub const PARTS: [&str; 6] = ["entity", "animation_controllers", "render_controllers", "animations", "models", "particles"];

/// De qué cosmético es algo del paquete, por su nombre: `lex_m_wings_seraph`,
/// `cape_hex_12`. `None`: es de todos.
fn owner(name: &str) -> Option<&'static str> {
    static ALL: LazyLock<HashSet<String>> = LazyLock::new(|| Slot::ALL.iter().flat_map(|s| catalog::of(*s)).map(|i| i.key()).collect());
    let name = name.strip_prefix("lex_").unwrap_or(name);
    let name = name.strip_prefix("m_").unwrap_or(name);
    let one = || {
        let (head, number) = name.rsplit_once('_')?;
        number.bytes().all(|b| b.is_ascii_digit()).then(|| ALL.get(head))?
    };
    ALL.get(name).or_else(one).map(String::as_str)
}

fn gone(name: &str, keep: &Keep) -> bool {
    match name {
        // Lo que mueve las capas es de todas ellas: sobra cuando no queda ninguna.
        "lex_m_cape" => !keep.iter().any(|k| k.starts_with("cape_")),
        _ => owner(name).is_some_and(|o| !keep.contains(o)),
    }
}

/// Las sentencias de un bloque, cada una con su punto y coma.
fn sentences(body: &str) -> Vec<&str> {
    let (mut out, mut from, mut depth) = (Vec::new(), 0, 0);
    for (i, b) in body.bytes().enumerate() {
        match b {
            b'{' | b'(' | b'[' => depth += 1,
            b'}' | b')' | b']' => depth -= 1,
            b';' if depth == 0 => {
                out.push(body[from..=i].trim());
                from = i + 1;
            }
            _ => {}
        }
    }
    out.push(body[from..].trim());
    out.retain(|s| !s.is_empty());
    out
}

/// De qué cosmético es una sentencia que solo cuenta con él puesto:
/// `variable.lex_i3 == 15 ? { … };`.
fn only_with(sentence: &str) -> Option<&'static str> {
    let (slot, rest) = sentence.strip_prefix("variable.lex_i")?.split_once(" == ")?;
    let (item, _) = rest.split_once(" ? {")?;
    let item = catalog::of(*Slot::ALL.get(slot.parse::<usize>().ok()?)?).get(item.parse::<usize>().ok()?.checked_sub(1)?)?;
    owner(&item.key())
}

/// Una línea de lo que el jugador calcula en cada fotograma, sin lo de los que no están.
/// `None`: no queda nada en ella.
fn trim(line: &str, keep: &Keep) -> Option<String> {
    let same = || Some(line.to_string());
    let Some((when, rest)) = line.split_once(" ? {").filter(|_| line.contains("variable.lex_i")) else { return same() };
    let Some(body) = rest.trim_end().trim_end_matches(';').trim_end().strip_suffix('}') else { return same() };
    // `condición ? { … } : { … };` y parecidos se quedan como están.
    let mut depth = 0i32;
    let whole = body.bytes().all(|b| {
        depth += i32::from(b == b'{') - i32::from(b == b'}');
        depth >= 0
    });
    let all = sentences(body);
    let left: Vec<&str> = all.iter().copied().filter(|s| only_with(s).is_none_or(|o| keep.contains(o))).collect();
    match () {
        () if !whole || left.len() == all.len() => same(),
        () if left.is_empty() => None,
        () => Some(format!("{when} ? {{ {} }};", left.join(" "))),
    }
}

/// El jugador, sin nombrar nada que no esté.
fn player(j: &mut Json, keep: &Keep, seal: u32) {
    let d = &mut j["minecraft:client_entity"]["description"];
    for part in ["textures", "geometry", "animations", "particle_effects"] {
        if let Some(all) = d[part].as_object_mut() {
            all.retain(|name, _| !gone(name, keep));
        }
    }
    if let Some(lines) = d["scripts"]["pre_animation"].as_array_mut() {
        let greeting = format!(", {})", catalog::stamp());
        *lines = std::mem::take(lines)
            .into_iter()
            .filter_map(|l| {
                let Json::String(l) = l else { return Some(l) };
                let l = trim(&l, keep)?;
                // Al saludar dice cuál de los que ha hecho LeX es este.
                Some(Json::String(if l.contains("variable.lex_c = ") { l.replace(&greeting, &format!(", {seal})")) } else { l }))
            })
            .collect();
    }
}

/// Los movimientos y efectos que se encienden solos: fuera los estados de los que no están.
fn controllers(j: &mut Json, keep: &Keep) {
    let named = |entry: &Json| match entry {
        Json::String(s) => gone(s, keep),
        Json::Object(o) => o.get("effect").and_then(Json::as_str).map_or_else(|| o.keys().any(|k| gone(k, keep)), |e| gone(e, keep)),
        _ => false,
    };
    for one in j["animation_controllers"].as_object_mut().into_iter().flat_map(Map::values_mut) {
        let first = one["initial_state"].as_str().unwrap_or("default").to_string();
        let Some(states) = one["states"].as_object_mut() else { continue };
        let mut dead = HashSet::new();
        for (name, state) in states.iter_mut() {
            let (mut had, mut has) = (0, 0);
            for part in ["animations", "particle_effects"] {
                if let Some(all) = state.get_mut(part).and_then(Json::as_array_mut) {
                    had += all.len();
                    all.retain(|e| !named(e));
                    has += all.len();
                }
            }
            if had > 0 && has == 0 && *name != first {
                dead.insert(name.clone());
            }
        }
        states.retain(|name, _| !dead.contains(name));
        for state in states.values_mut() {
            if let Some(all) = state.get_mut("transitions").and_then(Json::as_array_mut) {
                all.retain(|t| t.as_object().is_none_or(|t| !t.keys().any(|to| dead.contains(to))));
            }
        }
    }
}

/// Las listas de modelos y dibujos van por número: en el sitio de lo que falta va otro de los
/// que sí están, que nunca se llega a pedir. Una ranura que se queda sin ninguno no se dibuja.
fn lists(j: &mut Json, keep: &Keep) {
    let gone = |e: &Json| e.as_str().and_then(|e| e.split_once('.')).is_some_and(|(_, name)| gone(name, keep));
    let Some(all) = j["render_controllers"].as_object_mut() else { return };
    all.retain(|_, one| {
        let kinds = one.get_mut("arrays").and_then(Json::as_object_mut).into_iter().flat_map(Map::values_mut);
        kinds.filter_map(Json::as_object_mut).flat_map(Map::values_mut).filter_map(Json::as_array_mut).all(|list| {
            let Some(stays) = list.iter().find(|e| !gone(e)).cloned() else { return false };
            for e in list.iter_mut().filter(|e| gone(e)) {
                e.clone_from(&stays);
            }
            true
        })
    });
}

/// Lo que nombra algo que se enciende: `"lex_c1"` o `{ "lex_c1": "cuándo" }`.
fn named(entry: &Json) -> impl Iterator<Item = &str> {
    entry.as_str().into_iter().chain(entry.as_object().into_iter().flat_map(|o| o.keys().map(String::as_str)))
}

type Files = BTreeMap<PathBuf, Json>;
fn of<'a>(files: &'a Files, part: &'a str) -> impl Iterator<Item = &'a Json> {
    files.iter().filter(move |f| f.0.starts_with(part)).map(|f| f.1)
}
fn of_mut<'a>(files: &'a mut Files, part: &'a str) -> impl Iterator<Item = &'a mut Json> {
    files.iter_mut().filter(move |f| f.0.starts_with(part)).map(|f| f.1)
}
fn states(j: &Json) -> impl Iterator<Item = &Json> {
    j["animation_controllers"].as_object().into_iter().flat_map(Map::values).filter_map(|c| c["states"].as_object()).flat_map(Map::values)
}

/// Lo de una ranura en la que no hay nada sobra entero: lo que la enciende, sus modelos y sus
/// movimientos. El juego no llega a saber que existe.
fn tidy(files: &mut Files) {
    // Lo que se enciende solo y no enciende nada, y lo que solo encendía eso.
    loop {
        let mut idle = HashSet::new();
        for all in of_mut(files, "animation_controllers").filter_map(|j| j["animation_controllers"].as_object_mut()) {
            all.retain(|name, one| {
                let does = |s: &Json| s.as_object().is_some_and(|s| s.iter().any(|(k, v)| k != "transitions" && v.as_array().is_none_or(|v| !v.is_empty())));
                let busy = one["states"].as_object().is_some_and(|s| s.values().any(does));
                if !busy {
                    idle.insert(name.clone());
                }
                busy
            });
        }
        if idle.is_empty() {
            break;
        }
        let mut lost = HashSet::new();
        for d in of_mut(files, "entity").map(|j| &mut j["minecraft:client_entity"]["description"]) {
            if let Some(all) = d["animations"].as_object_mut() {
                all.retain(|alias, what| {
                    let stays = what.as_str().is_none_or(|w| !idle.contains(w));
                    if !stays {
                        lost.insert(alias.clone());
                    }
                    stays
                });
            }
            if let Some(all) = d["scripts"]["animate"].as_array_mut() {
                all.retain(|e| !named(e).any(|n| lost.contains(n)));
            }
        }
        for one in of_mut(files, "animation_controllers").filter_map(|j| j["animation_controllers"].as_object_mut()).flat_map(Map::values_mut) {
            for state in one["states"].as_object_mut().into_iter().flat_map(Map::values_mut) {
                if let Some(all) = state.get_mut("animations").and_then(Json::as_array_mut) {
                    all.retain(|e| !named(e).any(|n| lost.contains(n)));
                }
            }
        }
    }
    // Lo que el jugador dice tener y ya no pide nadie.
    let drawn: String = of(files, "render_controllers").map(Json::to_string).collect();
    let draws: HashSet<String> = of(files, "render_controllers").filter_map(|j| j["render_controllers"].as_object()).flat_map(|o| o.keys().cloned()).collect();
    let mut moved: HashSet<String> = of(files, "animation_controllers").flat_map(states).filter_map(|s| s["animations"].as_array()).flatten().flat_map(named).map(str::to_string).collect();
    let (mut moves, mut models) = (HashSet::new(), HashSet::new());
    for j in of_mut(files, "entity") {
        let d = &mut j["minecraft:client_entity"]["description"];
        moved.extend(d["scripts"]["animate"].as_array().into_iter().flatten().flat_map(named).map(str::to_string));
        if let Some(all) = d["render_controllers"].as_array_mut() {
            all.retain(|e| named(e).all(|n| !n.starts_with("controller.render.lex.") || draws.contains(n)));
        }
        for (part, kind) in [("geometry", "Geometry"), ("textures", "Texture")] {
            if let Some(all) = d[part].as_object_mut() {
                all.retain(|name, _| !name.starts_with("lex_") || drawn.contains(&format!("\"{kind}.{name}\"")));
            }
        }
        if let Some(all) = d["animations"].as_object_mut() {
            all.retain(|name, _| !name.starts_with("lex") || moved.contains(name));
        }
        if let Some(all) = d.as_object_mut() {
            all.retain(|_, part| part.as_object().is_none_or(|p| !p.is_empty()));
        }
        let d = &j["minecraft:client_entity"]["description"];
        let values = |part: &str| d[part].as_object().into_iter().flat_map(Map::values).filter_map(Json::as_str).map(str::to_string).collect::<Vec<_>>();
        moves.extend(values("animations"));
        models.extend(values("geometry"));
    }
    for all in of_mut(files, "animations").filter_map(|j| j["animations"].as_object_mut()) {
        all.retain(|name, _| !name.starts_with("animation.lex.") || moves.contains(name));
    }
    for all in of_mut(files, "models").filter_map(|j| j["minecraft:geometry"].as_array_mut()) {
        all.retain(|m| m["description"]["identifier"].as_str().is_none_or(|n| !n.starts_with("geometry.lex.") || models.contains(n)));
    }
    files.retain(|_, j| {
        let lists = ["animation_controllers", "render_controllers", "animations", "minecraft:geometry"].iter().filter_map(|k| j.get(k));
        lists.clone().count() == 0 || lists.into_iter().any(|l| l.as_object().is_none_or(|o| !o.is_empty()) && l.as_array().is_none_or(|a| !a.is_empty()))
    });
}

/// Los archivos de una carpeta y de las de dentro, desde ella.
fn every(folder: &Path) -> Vec<PathBuf> {
    let (mut out, mut open) = (Vec::new(), vec![folder.to_path_buf()]);
    while let Some(dir) = open.pop() {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let p = e.path();
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                open.push(p);
            } else if let Ok(rest) = p.strip_prefix(folder) {
                out.push(rest.to_path_buf());
            }
        }
    }
    out
}

/// Hace en `to` el paquete ligero de `full`. La nota va la última: sin ella no vale.
fn make(full: &Path, to: &Path, keep: &Keep, seal: u32, note: &Json) -> std::io::Result<usize> {
    _ = std::fs::remove_dir_all(to);
    let mut count = 0;
    let mut put = |rest: &Path, bytes: &[u8]| -> std::io::Result<()> {
        count += 1;
        let at = to.join(rest);
        std::fs::create_dir_all(at.parent().unwrap_or(to))?;
        std::fs::write(at, bytes)
    };
    let mut files = Files::new();
    for part in PARTS {
        std::fs::create_dir_all(to.join(part))?;
        for file in every(&full.join(part)) {
            let rest = Path::new(part).join(&file);
            let name = file.file_name().and_then(|n| n.to_str()).unwrap_or_default();
            if part == "particles" && gone(name.split('.').next().unwrap_or(name), keep) {
                continue;
            }
            let bytes = std::fs::read(full.join(&rest))?;
            if part == "particles" {
                put(&rest, &bytes)?;
                continue;
            }
            let mut j: Json = serde_json::from_slice(&bytes)?;
            match part {
                "entity" => player(&mut j, keep, seal),
                "animation_controllers" => controllers(&mut j, keep),
                "render_controllers" => lists(&mut j, keep),
                _ => {}
            }
            files.insert(rest, j);
        }
    }
    tidy(&mut files);
    for (rest, j) in &files {
        put(rest, &serde_json::to_vec(j)?)?;
    }
    std::fs::write(to.join(NOTE), note.to_string())?;
    Ok(count)
}

/// Un número que dice cuál es: viaja como uno con decimales, y hasta aquí es exacto.
fn seal(note: &Json) -> u32 {
    let h = note.to_string().bytes().fold(0x811C_9DC5u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193)) % 16_000_000;
    if h == catalog::stamp() || h == 0 { h + 1 } else { h }
}

fn name(slot: Slot, item: usize) -> Option<String> {
    catalog::of(slot).get(item).map(|i| i.key())
}
fn names(worn: &Worn) -> Vec<String> {
    Slot::ALL.into_iter().zip(worn).filter_map(|(s, on)| name(s, (*on)?)).collect()
}

/// Lo último que te has puesto va delante. Dice si ha cambiado algo.
fn remember(recent: &mut Vec<String>, worn: &Worn) -> bool {
    let (old, on) = (recent.clone(), names(worn));
    recent.retain(|n| !on.contains(n));
    recent.truncate(RECENT.saturating_sub(on.len()));
    recent.splice(0..0, on);
    *recent != old
}

#[derive(Default)]
struct State {
    /// El paquete entero, y dónde se guarda lo de LeX.
    full: PathBuf,
    own: PathBuf,
    recent: Vec<String>,
    /// Los que se han hecho, con el número que dicen al saludar.
    made: Vec<(u32, Keep)>,
    /// El último que se ha hecho, y el que lee el juego si no lee el entero.
    ready: Option<usize>,
    shown: Option<usize>,
    worn: Worn,
    /// Desde cuándo hay que hacer otro.
    due: Option<f64>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);
/// El que tiene puesto el juego, por su número; cero, el entero.
static LIVE: AtomicU32 = AtomicU32::new(0);
/// Los que hay en él, por ranura y número. `None`: todos. Se mira en cada fotograma, y lo demás
/// puede estar ocupado haciendo otro.
static HERE: RwLock<Option<Vec<Vec<bool>>>> = RwLock::new(None);

fn state() -> std::sync::MutexGuard<'static, Option<State>> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

impl State {
    /// Lo hace, o encuentra ya hecho el que toca.
    fn renew(&mut self) -> std::io::Result<()> {
        self.due = None;
        let begin = std::time::Instant::now();
        let base = std::fs::read_to_string(self.full.join("hecho.json"))?;
        let keep: Keep = self.recent.iter().cloned().collect();
        let note = json!({ "lex": env!("CARGO_PKG_VERSION"), "forma": SHAPE, "de": base, "con": keep });
        let seal = seal(&note);
        let same = |i: &usize| std::fs::read(self.own.join(FOLDERS[*i]).join(NOTE)).is_ok_and(|b| serde_json::from_slice::<Json>(&b).is_ok_and(|j| j == note));
        let ready = match (0..FOLDERS.len()).find(same) {
            Some(i) => i,
            None => {
                // Nunca en la que está leyendo el juego.
                let next = (0..FOLDERS.len()).find(|i| self.shown != Some(*i)).unwrap_or(0);
                self.ready = None;
                let count = make(&self.full, &self.own.join(FOLDERS[next]), &keep, seal, &note)?;
                info!("paquete ligero: {} cosméticos, {count} archivos, en {:.0?}", keep.len(), begin.elapsed());
                next
            }
        };
        self.ready = Some(ready);
        self.made.retain(|m| m.0 != seal);
        self.made.push((seal, keep));
        Ok(())
    }

    fn save(&self) {
        if let Err(e) = std::fs::write(self.own.join("recientes.json"), json!(self.recent).to_string()) {
            warning!("no se puede guardar lo último que te has puesto: {e}");
        }
    }
}

/// Al abrir el juego, antes de que lea nada. `full`: el paquete entero.
pub fn install(full: &Path, own: &Path, worn: Worn) {
    let recent = std::fs::read(own.join("recientes.json")).ok().and_then(|b| serde_json::from_slice::<Vec<String>>(&b).ok()).unwrap_or_default();
    let recent: Vec<String> = recent.into_iter().filter(|n| owner(n) == Some(n)).collect();
    let mut s = State { full: full.to_path_buf(), own: own.to_path_buf(), recent, worn, ..State::default() };
    if remember(&mut s.recent, &worn) {
        s.save();
    }
    s.due = Some(0.0);
    *state() = Some(s);
    choose(false);
}

/// El paquete entero ha cambiado: hay que hacer otro.
pub fn follow() {
    if let Some(s) = state().as_mut() {
        s.due = Some(0.0);
    }
}

/// El juego está a punto de leer sus paquetes. `yours`: para un mundo tuyo.
pub fn choose(yours: bool) {
    #[cfg(feature = "dev")]
    let yours = crate::dev::whole_pack().unwrap_or(yours);
    let mut lock = state();
    let Some(s) = lock.as_mut() else { return };
    s.shown = None;
    if !yours {
        if (s.due.is_some() || s.ready.is_none())
            && let Err(e) = s.renew()
        {
            warning!("el paquete ligero no se pudo hacer: {e}");
        }
        s.shown = s.ready;
    }
    info!("el juego va a leer {}", s.shown.map_or("el paquete entero", |i| FOLDERS[i]));
    let from = s.shown.map(|i| s.own.join(FOLDERS[i]));
    #[cfg(feature = "dev")]
    let from = crate::dev::other_pack().or(from);
    files::show(from.as_deref());
}

/// El paquete saluda diciendo cuál es. Dice si es uno de los de LeX de ahora.
pub fn greeted(number: f32) -> bool {
    let number = number as u32;
    let live = LIVE.load(Ordering::Relaxed);
    if number == if live == 0 { catalog::stamp() } else { live } {
        return true;
    }
    let keep = state().as_ref().and_then(|s| s.made.iter().find(|m| m.0 == number).map(|m| m.1.clone()));
    let known = keep.is_some();
    *HERE.write().unwrap_or_else(|e| e.into_inner()) = keep.map(|k| Slot::ALL.map(|s| catalog::of(s).iter().map(|i| k.contains(&i.key())).collect()).into());
    LIVE.store(if known { number } else { 0 }, Ordering::Relaxed);
    info!("el juego lleva el paquete {}", if known { "ligero" } else if number == catalog::stamp() { "entero" } else { "de otra versión" });
    known || number == catalog::stamp()
}

/// ¿Lo tiene ya el juego? Si no, sale al volver a entrar.
pub fn there(slot: Slot, item: usize) -> bool {
    HERE.read().unwrap_or_else(|e| e.into_inner()).as_ref().is_none_or(|h| h[slot.index()].get(item) == Some(&true))
}

/// En cada segundo. Cuando dejas de cambiarte prepara el del siguiente servidor, para que
/// al entrar ya esté.
pub fn tick(now: f64, worn: Worn) {
    // Si se está haciendo uno, ya se mirará.
    let Ok(mut lock) = STATE.try_lock() else { return };
    let Some(s) = lock.as_mut() else { return };
    if s.worn != worn {
        s.worn = worn;
        if remember(&mut s.recent, &worn) {
            s.due = Some(now);
        }
    }
    if s.due.is_none_or(|at| now - at < 1.5) {
        return;
    }
    drop(lock);
    std::thread::spawn(|| {
        crate::sys::in_background();
        if let Some(s) = state().as_mut().filter(|s| s.due.is_some()) {
            s.save();
            if let Err(e) = s.renew() {
                warning!("el paquete ligero no se pudo hacer: {e}");
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keep(all: &[&str]) -> Keep {
        all.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn everything_knows_whose_it_is() {
        let wings = catalog::of(Slot::Wings)[3].key();
        for n in [wings.clone(), format!("lex_{wings}"), format!("lex_m_{wings}"), format!("{wings}_12")] {
            assert_eq!(owner(&n), Some(wings.as_str()), "{n}");
        }
        for n in ["sparks", "lex_f_hit0", "lex_c1", "caja_ojos", "vida_12", "default", "cape", "lex_cape"] {
            assert_eq!(owner(n), None, "{n}");
        }
        // Uno cuyo nombre empieza como el de otro no se confunde con él.
        for slot in Slot::ALL {
            for i in catalog::of(slot) {
                assert_eq!(owner(&i.key()), Some(i.key().as_str()));
            }
        }
    }

    #[test]
    fn the_player_only_works_out_what_is_there() {
        let (a, b) = (catalog::of(Slot::Head)[0].key(), catalog::of(Slot::Head)[1].key());
        let line = "!x && variable.lex_on ? { variable.lex_a = 1; variable.lex_i3 == 1 ? { variable.lex_b = 2; variable.lex_c = (1; 2); }; variable.lex_i3 == 2 ? { variable.lex_b = 3; }; };";
        assert_eq!(trim(line, &keep(&[&a, &b])).as_deref(), Some(line));
        assert_eq!(trim(line, &keep(&[&b])).as_deref(), Some("!x && variable.lex_on ? { variable.lex_a = 1; variable.lex_i3 == 2 ? { variable.lex_b = 3; }; };"));
        assert_eq!(trim("y ? { variable.lex_i3 == 1 ? { variable.lex_b = 2; }; };", &keep(&[])), None);
        // Lo que no se entiende se queda como está.
        for other in ["variable.lex_x = variable.lex_i3 == 1 ? 2 : 3;", "v.a = 1;", "a ? { variable.lex_i3 == 1 ? { b; }; } : { c; };"] {
            assert_eq!(trim(other, &keep(&[])).as_deref(), Some(other));
        }
    }

    /// El paquete entero, como queda en el celular, y uno ligero hecho de él: nada de lo que
    /// nombra puede faltar, y nada de los demás puede quedar.
    #[test]
    fn a_light_pack_has_all_it_names_and_nothing_else() {
        use lex_pack::build::{self, Wearing};
        use lex_pack::start::Look;
        // Con `LEX_LIGERO=<carpeta>` se quedan ahí para mirarlos.
        let stay = std::env::var_os("LEX_LIGERO").map(PathBuf::from);
        let root = stay.clone().unwrap_or_else(|| std::env::temp_dir().join(format!("lex-ligero-{}", std::process::id())));
        let (full, to, game) = (root.join("entero"), root.join("ligero"), root.join("juego"));
        let entity = game.join("data/resource_packs/vanilla/entity");
        std::fs::create_dir_all(&entity).unwrap();
        std::fs::write(entity.join("player.entity.json"), r#"{"minecraft:client_entity":{"description":{"identifier":"minecraft:player","textures":{"default":"textures/entity/steve"},"geometry":{"default":"geometry.humanoid"},"animations":{"look":"animation.look"},"scripts":{"animate":["look"]}}}}"#).unwrap();
        let vanilla = crate::pack::vanilla(&game);
        let files = build::build(build::player(&[], &vanilla).unwrap(), &[], &vanilla, &Wearing::new(), &Look::default(), 0);
        build::write(&full, &files).unwrap();
        let one_of = |slots: &[Slot]| -> Keep { slots.iter().filter_map(|s| name(*s, catalog::of(*s).len() / 2)).collect() };
        // Nada puesto, solo de una ranura, y uno de cada: la última es la que se queda.
        for slots in [&[][..], &[Slot::Cape], &[Slot::Wings], &[Slot::Hit, Slot::Aura], &Slot::ALL] {
            light_pack(&full, &to, slots, &one_of(slots));
        }
        if stay.is_none() {
            std::fs::remove_dir_all(&root).unwrap();
        }
    }

    /// Ni listas ni grupos vacíos en ningún sitio.
    fn no_holes(j: &Json, at: &str) {
        match j {
            Json::Array(a) => {
                assert!(!a.is_empty(), "vacío: {at}");
                a.iter().enumerate().for_each(|(i, j)| no_holes(j, &format!("{at}[{i}]")));
            }
            Json::Object(o) => {
                assert!(!o.is_empty(), "vacío: {at}");
                o.iter().for_each(|(k, j)| no_holes(j, &format!("{at}.{k}")));
            }
            _ => {}
        }
    }

    fn light_pack(full: &Path, to: &Path, slots: &[Slot], with: &Keep) {
        assert_eq!(with.len(), slots.len());
        let begin = std::time::Instant::now();
        let count = make(full, to, with, 777, &json!({ "con": with })).unwrap();
        println!("{slots:?}: {count} archivos en {:?}", begin.elapsed());

        let all = |from: &Path, part: &str| -> Vec<Json> { every(&from.join(part)).iter().map(|f| serde_json::from_slice(&std::fs::read(from.join(part).join(f)).unwrap()).unwrap()).collect() };
        let keys = |all: Vec<Json>, key: &str| -> HashSet<String> { all.iter().flat_map(|j| j[key].as_object().into_iter().flatten().map(|e| e.0.clone()).collect::<Vec<_>>()).collect() };
        let models = |from: &Path| -> std::collections::HashMap<String, usize> { all(from, "models").iter().flat_map(|j| j["minecraft:geometry"].as_array().unwrap().iter().map(|m| (m["description"]["identifier"].as_str().unwrap().to_string(), m["bones"].as_array().unwrap().len())).collect::<Vec<_>>()).collect() };
        let effects: HashSet<String> = all(to, "particles").iter().map(|j| j["particle_effect"]["description"]["identifier"].as_str().unwrap().to_string()).collect();
        let (moves, machines, shapes) = (keys(all(to, "animations"), "animations"), keys(all(to, "animation_controllers"), "animation_controllers"), models(to));
        let player = all(to, "entity").remove(0);
        let d = &player["minecraft:client_entity"]["description"];
        let named = |part: &str| -> Vec<(String, String)> { d[part].as_object().into_iter().flatten().filter(|(n, _)| n.starts_with("lex")).map(|(n, v)| (n.clone(), v.as_str().unwrap().to_string())).collect() };
        for (n, v) in named("textures") {
            assert!(full.join(format!("{v}.png")).is_file(), "{n}: {v}");
        }
        for (n, v) in named("geometry") {
            assert!(shapes.contains_key(&v), "{n}: {v}");
        }
        for (n, v) in named("animations") {
            assert!(moves.contains(&v) || machines.contains(&v), "{n}: {v}");
        }
        for (n, v) in named("particle_effects") {
            assert!(effects.contains(&v), "{n}: {v}");
        }
        // Lo que se enciende solo y las listas, contra lo que el jugador dice tener.
        let has = |part: &str, n: &str| d[part].get(n).is_some();
        for one in all(to, "animation_controllers").iter().flat_map(|j| j["animation_controllers"].as_object().unwrap().values()) {
            let states = one["states"].as_object().unwrap();
            assert!(states.contains_key(one["initial_state"].as_str().unwrap_or("default")));
            for s in states.values() {
                for a in s["animations"].as_array().into_iter().flatten() {
                    let n = a.as_str().map_or_else(|| a.as_object().unwrap().keys().next().unwrap().clone(), str::to_string);
                    assert!(has("animations", &n), "{n}");
                }
                for e in s["particle_effects"].as_array().into_iter().flatten() {
                    assert!(has("particle_effects", e["effect"].as_str().unwrap()), "{e}");
                }
                for t in s["transitions"].as_array().into_iter().flatten().flat_map(|t| t.as_object().unwrap().keys()) {
                    assert!(states.contains_key(t), "{t}");
                }
            }
        }
        let entries = |from: &Path| -> BTreeMap<String, Vec<String>> {
            let mut out = BTreeMap::new();
            for j in all(from, "render_controllers") {
                for (name, one) in j["render_controllers"].as_object().unwrap() {
                    for (kind, list) in one["arrays"].as_object().into_iter().flatten().flat_map(|(_, k)| k.as_object().unwrap()) {
                        out.insert(format!("{name} {kind}"), list.as_array().unwrap().iter().map(|e| e.as_str().unwrap().to_string()).collect());
                    }
                }
            }
            out
        };
        let (whole, light) = (entries(full), entries(to));
        // Modelos y dibujos de cada ranura en la que hay algo, y de ninguna más.
        assert_eq!(light.len(), slots.iter().filter(|s| !s.sparks()).count() * 2);
        for (list, light) in &light {
            assert_eq!(whole[list].len(), light.len());
            for (was, is) in whole[list].iter().zip(light) {
                let ((kind, n), (_, before)) = (is.split_once('.').unwrap(), was.split_once('.').unwrap());
                // Lo que está sigue en su número; en los demás, otro de los que están.
                assert!(is == was || gone(before, with) && whole[list].contains(is), "{was} → {is}");
                assert!(!gone(n, with) && has(if kind == "Geometry" { "geometry" } else { "textures" }, n), "{is}");
            }
        }
        // Lo que se dibuja y se enciende existe, y no queda nada vacío.
        let drawn = keys(all(to, "render_controllers"), "render_controllers");
        let names = |list: &Json| -> Vec<String> { list.as_array().unwrap().iter().flat_map(|e| super::named(e).map(str::to_string).collect::<Vec<_>>()).collect() };
        for n in names(&d["render_controllers"]).iter().filter(|n| n.contains(".lex.")) {
            assert!(drawn.contains(n), "{n}");
        }
        for n in names(&d["scripts"]["animate"]) {
            assert!(has("animations", &n), "{n}");
        }
        for part in ["entity", "animation_controllers", "render_controllers"] {
            all(to, part).iter().for_each(|j| no_holes(j, part));
        }
        // Una ranura vacía no deja ni lo que la enciende ni su modelo.
        for (i, s) in Slot::ALL.into_iter().enumerate().filter(|(_, s)| !s.sparks()) {
            assert_eq!(has("animations", &format!("lex_c{i}")), slots.contains(&s), "{s:?}");
        }
        assert_eq!(has("geometry", "lex_cape"), slots.contains(&Slot::Cape));
        assert_eq!(has("animations", "lex"), slots.iter().any(|s| !s.sparks()));
        assert_eq!(has("animations", "lex_fx"), slots.iter().any(|s| s.sparks()));
        // De los demás no queda ni el nombre.
        let text = |from: &Path| -> String { ["entity", "animation_controllers", "render_controllers"].iter().flat_map(|p| all(from, p)).map(|j| j.to_string()).collect() };
        let light = text(to);
        for s in Slot::ALL {
            for i in catalog::of(s) {
                let (n, stays) = (format!("lex_{}\"", i.key()), with.contains(&i.key()));
                assert!(stays || !light.contains(&n), "queda {n}");
            }
        }
        assert!(light.contains(", 777)") && !light.contains(&format!(", {})", catalog::stamp())));
        let (before, after): (usize, usize) = (models(full).values().sum(), shapes.values().sum());
        println!("piezas: {before} → {after}; texto: {} → {}", text(full).len(), light.len());
        assert!(after * 6 < before && light.len() * 3 < text(full).len());
    }

    #[test]
    fn the_last_ones_you_wore_stay() {
        let mut worn: Worn = Default::default();
        let mut recent = Vec::new();
        assert!(!remember(&mut recent, &worn));
        for i in 0..30 {
            worn[Slot::Cape.index()] = Some(i);
            worn[Slot::Wings.index()] = Some(0);
            remember(&mut recent, &worn);
        }
        assert_eq!(recent.len(), RECENT);
        assert_eq!(recent[0], catalog::of(Slot::Cape)[29].key());
        // Las alas llevan puestas desde el principio.
        assert!(recent.contains(&catalog::of(Slot::Wings)[0].key()) && !recent.contains(&catalog::of(Slot::Cape)[0].key()));
        assert!(!remember(&mut recent, &worn));
    }
}
