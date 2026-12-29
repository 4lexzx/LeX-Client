//! Lo que el launcher guarda y lo que lee del cliente.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use lex_cosmetics::catalog::{self, Slot};
use lex_cosmetics::stage::Skin;
use lex_pack::start::{Java, Look, Worn};
use lex_ui::closet::Dress;
use serde_json::{Map, Value as Json, json};

/// Carpeta de datos de LeX.
pub fn dir() -> PathBuf {
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("lex-client")
}

pub fn read(at: &Path) -> Map<String, Json> {
    std::fs::read(at).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

pub fn write(at: &Path, j: &Map<String, Json>) {
    let part = at.with_extension("parte");
    if std::fs::write(&part, serde_json::to_vec_pretty(j).unwrap_or_default()).is_ok() {
        _ = std::fs::rename(&part, at);
    }
}

/// Las opciones de la propia ventana.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Own {
    /// Qué hace al abrirse el juego.
    pub after: usize,
    /// Ajustes de FPS elegidos con el juego abierto: `Some(None)` = los de antes.
    pub pending: Option<Option<usize>>,
}

const PENDING: &str = "pending";
const AFTER: &str = "after";
/// Volver a los gráficos de antes de LeX.
const BEFORE: &str = "restore";

impl Own {
    fn file() -> PathBuf {
        dir().join("launcher.json")
    }
    pub fn load() -> Own {
        Own::from(&read(&Own::file()))
    }
    fn from(j: &Map<String, Json>) -> Own {
        let pending = j.get(PENDING).and_then(Json::as_str).and_then(|p| if p == BEFORE { Some(None) } else { lex_pack::speed::PRESETS.iter().position(|q| q.key == p).map(Some) });
        Own { after: j.get(AFTER).and_then(Json::as_u64).map_or(0, |v| v.min(2) as usize), pending }
    }
    /// Conserva lo que haya de otras versiones.
    pub fn save(&self) {
        let mut j = read(&Own::file());
        self.put(&mut j);
        write(&Own::file(), &j);
    }
    fn put(&self, j: &mut Map<String, Json>) {
        j.insert(AFTER.into(), json!(self.after));
        j.insert(PENDING.into(), self.pending.map_or(Json::Null, |p| json!(p.map_or(BEFORE, |i| lex_pack::speed::PRESETS[i].key))));
    }
}

/// Lo que llevas puesto, por ranuras.
pub fn wearing() -> lex_pack::build::Wearing {
    read(&dir().join("loadout.json")).into_iter().filter_map(|(k, v)| if v.is_null() { Some((k, None)) } else { Some((k, Some(v.as_str()?.to_string()))) }).collect()
}

/// Cómo quieres el inicio del juego.
pub fn start(game: &lex_pack::Game) -> Look {
    // Leerlo a mano: si el archivo está dañado, apartarlo le toca al cliente.
    let raw = std::fs::read(dir().join("client.json")).ok().and_then(|b| serde_json::from_slice(lex_core::config::strip_bom(&b)).ok());
    let config = raw.map(lex_core::Config::from_json).unwrap_or_default();
    let m = config.module("Inicio estilo Java");
    let offset = game.current().and_then(|h| lex_pack::Game::options(&h).get("gfx_guiscale_offset")?.parse().ok()).unwrap_or(0);
    Look {
        java: m.enabled.then(|| Java::new(screen(), offset, m.choice("Tamaño") as i32 - 1, m.on("Tu personaje"))),
        // Si es de la tienda del juego, como se vio la última vez.
        skin: crate::skins::current(game).or_else(|| skin().map(|s| Skin::clone(&s))).map(Worn),
    }
}

/// Lo que mide tu pantalla, en puntos de verdad.
fn screen() -> [u32; 2] {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn EnumDisplaySettingsW(device: *const u16, which: u32, out: *mut u32) -> i32;
    }
    const NOW: u32 = u32::MAX;
    // Una ficha de 220 letras: lo que ocupa va en la 68, y la pantalla en la 172.
    let mut mode = [0u32; 55];
    mode[17] = 220;
    match unsafe { EnumDisplaySettingsW(std::ptr::null(), NOW, mode.as_mut_ptr()) } {
        0 => [1920, 1080],
        _ => [mode[43], mode[44]].map(|v| v.max(1)),
    }
}

pub fn dress(skin: Option<Arc<Skin>>) -> Dress {
    let on = wearing();
    Dress { worn: Slot::ALL.map(|s| on.get(s.key()).and_then(|w| w.as_deref()).and_then(|w| catalog::find(s, w))), skin }
}

/// Se guarda como lo hace el cliente, que lo vuelve a leer enseguida.
pub fn wear(slot: Slot, on: Option<usize>) {
    let at = dir().join("loadout.json");
    let mut saved = read(&at);
    saved.insert(slot.key().into(), on.and_then(|i| catalog::of(slot).get(i)).map_or(Json::Null, |i| i.id.into()));
    write(&at, &saved);
}

/// Tu skin, como la dejó el cliente la última vez que jugaste.
pub fn skin() -> Option<Arc<Skin>> {
    let picture = std::fs::read(dir().join("skin.png")).ok().and_then(|b| lex_cosmetics::body::decode(&b))?;
    Some(Arc::new(Skin::new(picture)))
}

/// Tu nombre en el juego.
pub fn name() -> String {
    read(&dir().join("jugador.json")).get("nombre").and_then(Json::as_str).unwrap_or_default().to_string()
}

/// Cuándo se tocó un archivo por última vez.
pub fn stamp(name: &str) -> Option<std::time::SystemTime> {
    std::fs::metadata(dir().join(name)).and_then(|m| m.modified()).ok()
}

/// El cliente que lleva dentro este programa.
static INSIDE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/cliente.dll"));

/// El que haya al lado del programa.
fn beside() -> Option<PathBuf> {
    std::env::current_exe().ok().and_then(|p| Some(p.parent()?.join("LeXClient.dll"))).filter(|p| p.is_file())
}
pub fn has_client() -> bool {
    !INSIDE.is_empty() || beside().is_some()
}

/// Dónde está el cliente, sacándolo si hace falta. El juego bloquea el archivo
/// mientras lo usa: cada versión lleva su propio nombre.
pub fn client() -> Result<PathBuf, String> {
    if INSIDE.is_empty() {
        return beside().ok_or_else(|| "Falta LeXClient.dll junto al launcher.".into());
    }
    let folder = dir().join("bin");
    std::fs::create_dir_all(&folder).map_err(|e| format!("No se puede escribir en {}: {e}", folder.display()))?;
    let at = folder.join(format!("LeXClient-{:016x}.dll", print(INSIDE)));
    if std::fs::metadata(&at).is_ok_and(|m| m.len() == INSIDE.len() as u64) {
        return Ok(at);
    }
    let part = at.with_extension("parte");
    std::fs::write(&part, INSIDE).and_then(|()| std::fs::rename(&part, &at)).map_err(|e| format!("No se puede guardar el cliente: {e}. Revisa si tu antivirus lo bloqueó."))?;
    // Los de versiones anteriores ya no hacen falta; los que estén en uso se quedan.
    for e in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if e.path() != at && name.starts_with("LeXClient-") && name.ends_with(".dll") {
            _ = std::fs::remove_file(e.path());
        }
    }
    Ok(at)
}

/// Qué programa es este, para saber si el paquete lo hizo otro.
pub fn who() -> String {
    let me = std::env::current_exe().ok().and_then(|p| std::fs::metadata(p).ok());
    let when = me.as_ref().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis());
    format!("{} {} {when}", env!("CARGO_PKG_VERSION"), me.map_or(0, |m| m.len()))
}

/// Una huella del contenido (FNV-1a de 64 bits).
fn print(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_survive_and_keep_what_is_not_ours() {
        let mut j = Map::new();
        j.insert("preset".into(), json!("max"));
        for own in [Own { after: 2, pending: Some(Some(1)) }, Own { after: 0, pending: Some(None) }, Own { after: 1, pending: None }] {
            own.put(&mut j);
            assert_eq!(Own::from(&j), own);
            assert_eq!(j["preset"], "max");
        }
        assert_eq!(Own::from(&Map::new()), Own::default());
    }
}
