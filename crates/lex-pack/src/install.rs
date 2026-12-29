//! Pone el paquete de LeX en el juego, arriba del todo, en todas las cuentas.

use std::path::Path;

use serde_json::{Value as Json, json};

use crate::build::{self, ID, Wearing};
use crate::source::{Chosen, Game, loose};

/// Escribe un archivo de forma que nunca quede a medias.
fn save(at: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let part = at.with_extension("lex-parte");
    std::fs::write(&part, bytes)?;
    std::fs::rename(&part, at)
}

/// LeX el primero de la lista de una cuenta, con su versión de ahora; lo demás,
/// igual que estaba. La primera vez se guarda una copia de la lista original.
fn on_top(home: &Path, version: &Json) -> std::io::Result<()> {
    let at = home.join("minecraftpe").join("global_resource_packs.json");
    let Ok(old) = std::fs::read(&at) else {
        if !home.join("minecraftpe").is_dir() {
            return Ok(());
        }
        return save(&at, json!([{ "pack_id": ID, "version": version }]).to_string().as_bytes());
    };
    // Si no se entiende, no se toca: es del usuario.
    let Some(Json::Array(mut all)) = loose(&old) else { return Ok(()) };
    if all.first().is_some_and(|p| p["pack_id"] == ID && p["version"] == *version) {
        return Ok(());
    }
    let copy = at.with_extension("json.lex-backup");
    if !copy.exists() {
        std::fs::write(&copy, &old)?;
    }
    all.retain(|p| p["pack_id"].as_str().is_none_or(|i| !i.eq_ignore_ascii_case(ID)));
    all.insert(0, json!({ "pack_id": ID, "version": version }));
    save(&at, &serde_json::to_vec_pretty(&all).unwrap_or_default())
}

/// Apunta para el cliente los paquetes que el de LeX necesita debajo.
fn remember(needed: &[String]) -> Result<(), String> {
    let Some(data) = std::env::var_os("APPDATA").map(|d| Path::new(&d).join("lex-client")) else { return Ok(()) };
    _ = std::fs::create_dir_all(&data);
    save(&data.join("paquetes-base.json"), json!(needed).to_string().as_bytes()).map_err(|e| e.to_string())
}

/// Con el juego abierto se han cambiado los paquetes: el de LeX pasa a estar
/// hecho sobre los de ahora. Lo llama el cliente justo antes de que el juego los
/// lea. Devuelve los que necesita debajo, o `None` si no había nada que hacer.
pub fn follow(game: &Game, chosen: &[Chosen]) -> Result<Option<Vec<String>>, String> {
    let layers = game.layers(chosen);
    let Some(from) = build::move_over(&build::home(game), &layers, &game.vanilla())? else { return Ok(None) };
    let needed: Vec<String> = from.into_iter().collect();
    remember(&needed)?;
    Ok(Some(needed))
}

pub struct Report {
    /// Archivos que cambiaron.
    pub changed: usize,
    pub files: usize,
    /// Paquetes sobre los que se construyó.
    pub based_on: Vec<String>,
}

/// Construye el paquete para la cuenta que jugó por última vez y lo instala. La
/// versión solo sube si cambia algo: si no, el juego lo volvería a leer entero.
pub fn run(game: &Game, wearing: &Wearing) -> Result<Report, String> {
    let home = game.current().ok_or("no hay ninguna cuenta de Minecraft en este PC")?;
    let folder = build::home(game);
    let layers = game.active(&home);
    let now = std::fs::read(folder.join("manifest.json")).ok().and_then(|b| loose(&b)).and_then(|j| {
        let v = &j["header"]["version"];
        (v[1] == 1).then(|| v[2].as_u64()).flatten()
    });
    let vanilla = game.vanilla();
    let version = now.unwrap_or(0) as u32;
    let base = build::player(&layers, &vanilla).ok_or("no se encuentra el jugador del juego")?;
    // El cliente los pone siempre con el nuestro, también en servidores que
    // obligan los suyos.
    let needed: Vec<String> = base.from.iter().cloned().collect();
    let mut files = build::build(base, &layers, &vanilla, wearing, version);
    let mut changed = build::write(&folder, &files).map_err(|e| format!("no se puede escribir en {}: {e}", folder.display()))?;
    let mut version = json!([1, 1, version]);
    if changed > 0 || now.is_none() {
        let next = now.map_or(0, |n| n as u32 + 1);
        build::stamp(&mut files, next);
        changed += build::write(&folder, &files).map_err(|e| e.to_string())?;
        version = json!([1, 1, next]);
    }
    for home in game.homes() {
        on_top(&home, &version).map_err(|e| format!("no se puede cambiar la lista de paquetes: {e}"))?;
    }
    remember(&needed)?;
    Ok(Report { changed, files: files.len(), based_on: layers.into_iter().filter(|l| l.id != ID).map(|l| l.name).collect() })
}

/// Todo lo que decide cómo queda el paquete: quién lo hace, sobre qué otros
/// paquetes y con qué puesto. Mientras no cambie, no hace falta rehacerlo.
fn recipe(game: &Game, wearing: &Wearing, who: &str) -> String {
    let when = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis());
    let mut out = format!("{who}\n{:?}\n", game.version());
    for l in game.current().map(|h| game.active(&h)).unwrap_or_default().iter().filter(|l| l.id != ID) {
        for f in &l.folders {
            out += &format!("{} {} {} {}\n", l.id, f.display(), when(&f.join("manifest.json")), when(&f.join("entity")));
        }
    }
    let mut on: Vec<_> = wearing.iter().collect();
    on.sort();
    out + &format!("{on:?}")
}

fn count(folder: &Path) -> usize {
    std::fs::read_dir(folder).into_iter().flatten().flatten().map(|e| if e.path().is_dir() { count(&e.path()) } else { 1 }).sum()
}

/// Como [`run`], pero solo si algo ha cambiado desde la última vez: así jugar no
/// espera. `who` es la versión del programa que lo hace.
pub fn run_if_needed(game: &Game, wearing: &Wearing, who: &str) -> Result<Option<Report>, String> {
    let note = std::env::var_os("APPDATA").map(|d| Path::new(&d).join("lex-client").join("paquete-hecho.txt"));
    let recipe = recipe(game, wearing, who);
    let folder = build::home(game);
    let same = note.as_ref().and_then(|n| std::fs::read_to_string(n).ok()).is_some_and(|t| t == format!("{} {recipe}", count(&folder)));
    let mine = std::fs::read(folder.join("manifest.json")).ok().and_then(|b| loose(&b)).map(|j| j["header"]["version"].clone());
    if let Some(version) = mine.filter(|_| same) {
        // Lo único que puede haber cambiado sin que se note es el orden.
        for home in game.homes() {
            on_top(&home, &version).map_err(|e| format!("no se puede cambiar la lista de paquetes: {e}"))?;
        }
        return Ok(None);
    }
    let done = run(game, wearing)?;
    if let Some(n) = note {
        _ = save(&n, format!("{} {recipe}", count(&folder)).as_bytes());
    }
    Ok(Some(done))
}

/// Saca a LeX de la lista de una cuenta y deja lo demás igual.
fn off_the_list(home: &Path) -> std::io::Result<()> {
    let at = home.join("minecraftpe").join("global_resource_packs.json");
    let Ok(old) = std::fs::read(&at) else { return Ok(()) };
    let Some(Json::Array(mut all)) = loose(&old) else { return Ok(()) };
    let before = all.len();
    all.retain(|p| p["pack_id"].as_str().is_none_or(|i| !i.eq_ignore_ascii_case(ID)));
    if all.len() == before { Ok(()) } else { save(&at, &serde_json::to_vec_pretty(&all).unwrap_or_default()) }
}

/// Quita el paquete de LeX del juego. No toca nada más.
pub fn remove(game: &Game) -> Result<(), String> {
    for home in game.homes() {
        off_the_list(&home).map_err(|e| format!("no se puede cambiar la lista de paquetes: {e}"))?;
    }
    let folder = build::home(game);
    if folder.is_dir() {
        std::fs::remove_dir_all(&folder).map_err(|e| format!("no se puede borrar {}: {e}", folder.display()))?;
    }
    Ok(())
}

/// LeX es el primero de la lista de la cuenta que se usa.
pub fn is_first(game: &Game) -> bool {
    let list = game.current().and_then(|h| std::fs::read(h.join("minecraftpe").join("global_resource_packs.json")).ok()).and_then(|b| loose(&b));
    list.is_some_and(|l| l[0]["pack_id"].as_str().is_some_and(|i| i.eq_ignore_ascii_case(ID))) && build::home(game).join("manifest.json").is_file()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goes_first_and_keeps_the_rest() {
        let home = std::env::temp_dir().join(format!("lex-lista-{}", std::process::id()));
        std::fs::create_dir_all(home.join("minecraftpe")).unwrap();
        let at = home.join("minecraftpe").join("global_resource_packs.json");
        let other = json!({ "pack_id": "d15d1028", "subpack": "SP2", "version": [1, 1, 69] });
        std::fs::write(&at, json!([other, { "pack_id": ID, "version": [1, 0, 93] }]).to_string()).unwrap();
        on_top(&home, &json!([1, 1, 4])).unwrap();
        let now = loose(&std::fs::read(&at).unwrap()).unwrap();
        assert_eq!(now, json!([{ "pack_id": ID, "version": [1, 1, 4] }, other]));
        assert!(at.with_extension("json.lex-backup").exists());
        // Lo que no se entiende se deja como está.
        std::fs::write(&at, "esto no es una lista").unwrap();
        on_top(&home, &json!([1, 1, 5])).unwrap();
        assert_eq!(std::fs::read(&at).unwrap(), b"esto no es una lista");
        off_the_list(&home).unwrap();
        assert_eq!(std::fs::read(&at).unwrap(), b"esto no es una lista");
        // Al quitarlo solo se va el nuestro.
        std::fs::write(&at, json!([{ "pack_id": ID, "version": [1, 1, 4] }, other]).to_string()).unwrap();
        off_the_list(&home).unwrap();
        assert_eq!(loose(&std::fs::read(&at).unwrap()).unwrap(), json!([other]));
        std::fs::remove_dir_all(&home).unwrap();
    }
}
