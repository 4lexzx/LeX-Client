//! `client.json`: la configuración del cliente, los perfiles y su archivo.
//!
//! Es el mismo formato de las versiones anteriores. Lo que haya en el archivo y
//! no conozcamos (módulos de otra versión, campos nuevos) se conserva tal cual.

use crate::catalog;
use crate::module::Module;
use crate::value::{Color, Key, Value, key_from, key_json};
use serde_json::{Map, Value as Json, json};
use std::path::{Path, PathBuf};

pub struct Config {
    pub modules: Vec<Module>,
    pub theme: Theme,
    /// Nombre del perfil en uso.
    pub profile: String,
    /// El archivo completo, para no perder lo que no entendemos.
    raw: Json,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Theme {
    pub accent: Color,
    pub menu_key: Key,
    pub animations: bool,
    /// Tamaño de la interfaz; 0 = automático.
    pub scale: f32,
    /// Oscurece el juego detrás del menú.
    pub dim: bool,
    /// Cuánto pone LeX de los demás paquetes del usuario cuando un servidor
    /// obliga los suyos: solo los necesarios, debajo o encima de los del servidor.
    pub own_packs: u8,
    /// La barra lateral, recogida: solo los iconos.
    pub compact: bool,
    /// Los iconos, sobre el color de su categoría.
    pub tiles: bool,
    /// Al entrar en un mundo recuerda con qué tecla se abre LeX.
    pub welcome: bool,
    /// El HUD ya deja libre el sitio del chat de abajo.
    pub chat_room: bool,
}

impl Default for Theme {
    fn default() -> Self {
        Theme { accent: catalog::ACCENT, menu_key: Key::new(76), animations: true, scale: 0.0, dim: true, own_packs: 0, compact: false, tiles: false, welcome: true, chat_room: true }
    }
}

impl Default for Config {
    fn default() -> Self {
        Config { modules: catalog::all(), theme: Theme::default(), profile: "Principal".into(), raw: json!({}) }
    }
}

impl Config {
    pub fn module(&self, id: &str) -> &Module {
        self.modules.iter().find(|m| m.id == id).unwrap_or_else(|| panic!("no existe el módulo {id}"))
    }

    pub fn module_mut(&mut self, id: &str) -> &mut Module {
        self.modules.iter_mut().find(|m| m.id == id).unwrap_or_else(|| panic!("no existe el módulo {id}"))
    }

    pub fn from_json(raw: Json) -> Config {
        let mut c = Config::default();
        c.apply(&raw);
        // «Vida» del HUD ahora son los corazones sobre los jugadores.
        if raw["modules"]["Vida"]["enabled"].as_bool() == Some(true) {
            c.module_mut("Vida de jugadores").enabled = true;
        }
        let gui = &raw["clickgui"];
        let theme = &gui["theme"];
        if let Some(v) = theme["accent"].as_u64() {
            c.theme.accent = Color::from_argb(v as u32);
        }
        if let Some(k) = key_from(&theme["menuKey"]).filter(|k| k.is_set()) {
            c.theme.menu_key = k;
        }
        c.theme.animations = theme["animations"].as_bool().unwrap_or(true);
        c.theme.dim = theme["dimBackground"].as_bool().unwrap_or(true);
        c.theme.scale = theme["scale"].as_f64().unwrap_or(0.0) as f32;
        c.theme.own_packs = theme["ownPacks"].as_u64().unwrap_or(0).min(2) as u8;
        c.theme.compact = theme["compact"].as_bool().unwrap_or(false);
        c.theme.tiles = theme["tiles"].as_bool().unwrap_or(false);
        c.theme.welcome = theme["welcome"].as_bool().unwrap_or(true);
        c.theme.chat_room = theme["chat_room"].as_bool().unwrap_or(false);
        if let Some(list) = gui["favorites"].as_array() {
            for m in &mut c.modules {
                m.favorite = list.iter().filter_map(Json::as_str).any(|f| f == m.id || former(m.id) == Some(f));
            }
        }
        if let Some(p) = raw["perfil"].as_str() {
            c.profile = p.into();
        }
        c.raw = raw;
        c
    }

    /// Pone los módulos como dice un archivo o un perfil; los que no salgan en
    /// él se quedan como están.
    fn apply(&mut self, raw: &Json) {
        for m in &mut self.modules {
            let mut j = &raw["modules"][m.id];
            if j.is_null() && let Some(old) = former(m.id) {
                j = &raw["modules"][old];
            }
            if !j.is_object() {
                continue;
            }
            m.enabled = j["enabled"].as_bool().unwrap_or(m.enabled);
            for s in &mut m.settings {
                if let Some(v) = j["settings"].get(s.name).and_then(|j| Value::from_json(s.kind, j)) {
                    s.value = v;
                }
            }
            if let Some(k) = key_from(&j["keybind"]) {
                m.keybind = k;
            }
            if let Some(extra) = j["extra"].as_object() {
                m.extra = extra.clone();
                if m.is_hud() {
                    for (i, axis) in ["x", "y"].into_iter().enumerate() {
                        if let Some(Json::Number(v)) = m.extra.remove(axis) {
                            m.place[i] = (v.as_f64().unwrap_or(0.0) as f32).clamp(0.0, 1.0);
                        }
                    }
                    if let Some(Json::Array(list)) = m.extra.remove("piezas") {
                        for (part, j) in m.parts.iter_mut().zip(list) {
                            let axis = |i: usize| Some((j.get(i)?.as_f64()? as f32).clamp(0.0, 1.0));
                            *part = axis(0).zip(axis(1)).map(|(x, y)| [x, y]);
                        }
                    }
                    if let Some(Json::Array(list)) = m.extra.remove("tamaños") {
                        for (size, j) in m.sizes.iter_mut().zip(list) {
                            *size = j.as_f64().map_or(1.0, |v| (v as f32).clamp(0.1, 6.0));
                        }
                    }
                }
            }
        }
        self.renew_glint();
    }

    /// El brillo de encantamiento venía de fábrica igual que el del juego, y
    /// encenderlo no se notaba. A quien no lo haya tocado le llega el de ahora.
    fn renew_glint(&mut self) {
        const OLD: Color = Color::rgb(255, 79, 217);
        let glint = self.module_mut("Brillo de encantamiento");
        if glint.color("Color") == OLD && !glint.on("Color propio") && glint.float("Fuerza") == 1.0 {
            for s in glint.settings.iter_mut().filter(|s| s.name.starts_with("Color")) {
                s.value = s.default;
            }
        }
    }

    pub fn to_json(&self) -> Json {
        let mut raw = self.raw.clone();
        if !raw.is_object() {
            raw = json!({});
        }
        raw["version"] = json!(1);
        raw["profile"] = json!("client");
        raw["perfil"] = json!(self.profile);
        if !raw["modules"].is_object() {
            raw["modules"] = json!({});
        }
        for m in &self.modules {
            raw["modules"][m.id] = module_json(m, &raw["modules"][m.id]);
        }
        if !raw["clickgui"].is_object() {
            raw["clickgui"] = json!({});
        }
        let gui = &mut raw["clickgui"];
        gui["favorites"] = self.modules.iter().filter(|m| m.favorite).map(|m| m.id).collect();
        if !gui["theme"].is_object() {
            gui["theme"] = json!({});
        }
        let t = &mut gui["theme"];
        t["accent"] = json!(self.theme.accent.to_argb());
        t["menuKey"] = key_json(self.theme.menu_key);
        t["animations"] = json!(self.theme.animations);
        t["dimBackground"] = json!(self.theme.dim);
        t["scale"] = json!(self.theme.scale);
        t["ownPacks"] = json!(self.theme.own_packs);
        t["compact"] = json!(self.theme.compact);
        t["tiles"] = json!(self.theme.tiles);
        t["welcome"] = json!(self.theme.welcome);
        t["chat_room"] = json!(self.theme.chat_room);
        raw
    }

    pub fn load(path: &Path) -> Config {
        match std::fs::read(path).ok().and_then(|b| serde_json::from_slice(strip_bom(&b)).ok()) {
            Some(raw) => Config::from_json(raw),
            // Un archivo dañado se aparta en vez de sobrescribirlo.
            None => {
                if path.exists() {
                    _ = std::fs::rename(path, path.with_extension("roto.json"));
                }
                Config::default()
            }
        }
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        write_atomic(path, serde_json::to_string_pretty(&self.to_json())?.as_bytes())
    }

    /// Solo lo que cambia de un perfil a otro: los módulos.
    fn profile_json(&self) -> Json {
        json!({ "modules": self.modules.iter().map(|m| (m.id.to_string(), module_json(m, &Json::Null))).collect::<Map<_, _>>() })
    }
}

/// Cómo se llamaba antes un módulo, para no perder lo que tuviera guardado.
fn former(id: &str) -> Option<&'static str> {
    (id == "Sin mareos").then_some("Visión clara")
}

fn module_json(m: &Module, old: &Json) -> Json {
    let mut settings = old["settings"].as_object().cloned().unwrap_or_default();
    for s in &m.settings {
        settings.insert(s.name.into(), s.value.to_json());
    }
    let mut extra = m.extra.clone();
    if m.is_hud() {
        extra.insert("x".into(), json!(m.place[0]));
        extra.insert("y".into(), json!(m.place[1]));
        if m.parts.iter().any(Option::is_some) {
            extra.insert("piezas".into(), json!(m.parts));
        }
        if m.sizes.iter().any(|s| *s != 1.0) {
            extra.insert("tamaños".into(), json!(m.sizes));
        }
    }
    json!({ "enabled": m.enabled, "extra": extra, "keybind": key_json(m.keybind), "settings": settings })
}

pub fn strip_bom(b: &[u8]) -> &[u8] {
    b.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(b)
}

/// Escribe en un archivo aparte y lo cambia de golpe: si se va la luz a medias,
/// queda el anterior entero.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("nuevo");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)
}

/// Perfiles guardados: un archivo por perfil en `perfiles/`.
pub struct Profiles(PathBuf);

impl Profiles {
    pub fn new(dir: &Path) -> Self {
        Profiles(dir.join("perfiles"))
    }

    fn file(&self, name: &str) -> PathBuf {
        let safe: String = name.trim().chars().map(|c| if c.is_alphanumeric() || " -_()".contains(c) { c } else { '_' }).collect();
        self.0.join(format!("{safe}.json"))
    }

    pub fn list(&self) -> Vec<String> {
        let mut out: Vec<String> = std::fs::read_dir(&self.0)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
            .filter_map(|e| Some(e.path().file_stem()?.to_str()?.to_string()))
            .collect();
        out.sort_by_key(|n| n.to_lowercase());
        out
    }

    pub fn save(&self, name: &str, config: &Config) -> std::io::Result<()> {
        write_atomic(&self.file(name), serde_json::to_string_pretty(&config.profile_json())?.as_bytes())
    }

    pub fn load(&self, name: &str, config: &mut Config) -> bool {
        let Some(raw) = std::fs::read(self.file(name)).ok().and_then(|b| serde_json::from_slice::<Json>(strip_bom(&b)).ok()) else { return false };
        config.apply(&raw);
        config.profile = name.into();
        true
    }

    pub fn remove(&self, name: &str) -> std::io::Result<()> {
        std::fs::remove_file(self.file(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn old_file() -> Json {
        json!({
            "version": 1, "profile": "client",
            "clickgui": { "favorites": ["CPS"], "open": false, "tab": 2,
                "theme": { "accent": 4284596223u32, "opacity": 0.94, "menuKey": { "alt": false, "control": false, "key": 76, "shift": false } } },
            "modules": {
                "Vida": { "enabled": true },
                "Combo": { "enabled": true, "extra": { "x": 0.5, "y": 0.8307157754898071 }, "keybind": { "alt": false, "control": false, "key": 0, "shift": false }, "settings": { "Escala": 1.4, "Fondo": false } },
                "Zoom": { "enabled": true, "extra": {}, "keybind": { "key": 0 }, "settings": { "Tecla de zoom": { "alt": false, "control": false, "key": 71, "shift": false }, "Aumento": 4.0 } },
                "Crosshair": { "enabled": true, "extra": { "grid": "0110" }, "keybind": { "key": 0 }, "settings": {} },
                "Módulo de otra versión": { "enabled": true, "algo": 3 }
            }
        })
    }

    #[test]
    fn reads_the_previous_client_config() {
        let c = Config::from_json(old_file());
        let combo = c.module("Combo");
        assert!(combo.enabled && !combo.on("Fondo"));
        assert_eq!(combo.float("Escala"), 1.4);
        assert_eq!(combo.place, [0.5, 0.83071578]);
        assert!(c.module("Vida de jugadores").enabled);
        assert_eq!(c.module("Zoom").key("Tecla de zoom"), Key::new(71));
        assert!(c.module("CPS").favorite);
        assert_eq!(c.module("Crosshair").extra["grid"], "0110");
        // Lo que no estaba en el archivo queda de fábrica.
        assert!(c.module("FPS").enabled);
    }

    /// «Visión clara» era el nombre de lo que ahora es «Sin mareos».
    #[test]
    fn a_module_with_a_new_name_keeps_what_was_saved() {
        let old = json!({ "clickgui": { "favorites": ["Visión clara"] }, "modules": { "Visión clara": { "enabled": true }, "Brillo total": { "enabled": false } } });
        let mut c = Config::from_json(old);
        let now = c.module("Sin mareos");
        assert!(now.enabled && now.favorite);
        assert_eq!((c.module("Brillo total").label, c.module("Brillo total").enabled, c.module("Brillo total").favorite), ("Visión clara", false, false));
        // Y en adelante manda el nombre nuevo.
        c.module_mut("Sin mareos").enabled = false;
        assert!(!Config::from_json(c.to_json()).module("Sin mareos").enabled);
    }

    #[test]
    fn an_untouched_glint_starts_to_show() {
        let with = |settings: Json| Config::from_json(json!({ "modules": { "Brillo de encantamiento": { "enabled": true, "settings": settings } } }));
        let old = with(json!({ "Fuerza": 1.0, "Color propio": false, "Color": 0xFFFF4FD9u32, "Velocidad": 0.5 }));
        let new = Config::default();
        let look = |c: &Config| (c.module("Brillo de encantamiento").on("Color propio"), c.module("Brillo de encantamiento").color("Color"));
        assert_eq!(look(&old), look(&new));
        assert!(look(&new).0);
        // Lo que se haya elegido se respeta, también quitarle el color después.
        assert!(!look(&with(json!({ "Fuerza": 0.5, "Color propio": false, "Color": 0xFFFF4FD9u32 }))).0);
        let mut c = old;
        c.module_mut("Brillo de encantamiento").set("Color propio", Value::Bool(false));
        assert!(!look(&Config::from_json(c.to_json())).0);
    }

    #[test]
    fn writes_back_everything_it_does_not_know() {
        let c = Config::from_json(old_file());
        let out = c.to_json();
        assert_eq!(out["modules"]["Módulo de otra versión"], json!({ "enabled": true, "algo": 3 }));
        assert_eq!(out["clickgui"]["tab"], 2);
        assert_eq!(out["clickgui"]["theme"]["opacity"], 0.94);
        let again = Config::from_json(out.clone());
        assert_eq!(again.to_json(), out);
    }

    #[test]
    fn loose_pieces_keep_their_place() {
        let mut c = Config::default();
        assert!(c.to_json()["modules"]["Armadura"]["extra"].get("piezas").is_none());
        c.module_mut("Armadura").parts[2] = Some([0.25, 0.5]);
        c.module_mut("Armadura").set_scale(Some(2), 1.5);
        let mut again = Config::from_json(c.to_json());
        assert_eq!([None, Some(1), Some(2)].map(|part| again.module("Armadura").scale(part)), [1.0, 1.0, 1.5]);
        assert_eq!(again.module("Armadura").parts, [None, None, Some([0.25, 0.5]), None, None, None]);
        assert!(!again.module("Armadura").extra.contains_key("piezas"));
        // El tamaño del módulo vale para todas, además del de cada una.
        again.module_mut("Armadura").set("Escala", Value::Float(2.0));
        assert_eq!([Some(1), Some(2)].map(|part| again.module("Armadura").scale(part)), [2.0, 3.0]);
        again.module_mut("Armadura").gather();
        assert!(again.to_json()["modules"]["Armadura"]["extra"].get("tamaños").is_none());
    }

    #[test]
    fn profiles_only_change_modules() {
        let dir = std::env::temp_dir().join(format!("lex-perfiles-{}", std::process::id()));
        let profiles = Profiles::new(&dir);
        let mut c = Config::default();
        c.module_mut("FPS").enabled = false;
        profiles.save("PvP: noche", &c).unwrap();
        assert_eq!(profiles.list(), ["PvP_ noche"]);
        let mut other = Config::default();
        other.theme.accent = Color::rgb(1, 2, 3);
        assert!(profiles.load("PvP: noche", &mut other));
        assert!(!other.module("FPS").enabled && other.theme.accent == Color::rgb(1, 2, 3));
        profiles.remove("PvP: noche").unwrap();
        assert!(profiles.list().is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_broken_file_is_kept_aside() {
        let dir = std::env::temp_dir().join(format!("lex-roto-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("client.json");
        std::fs::write(&file, "{ esto no es json").unwrap();
        assert!(Config::load(&file).module("FPS").enabled);
        assert!(!file.exists() && dir.join("client.roto.json").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
