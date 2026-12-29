//! Que la capa de cada paquete no llene de errores el registro del juego.
//!
//! Las skins con forma propia, como los muñecos de los servidores, no tienen
//! marcado dónde va el cuello, y la capa de casi todos los paquetes pregunta por
//! él: son dos errores por muñeco y fotograma, que el juego escribe en el disco.
//! Solo lo necesitan los personajes de la tienda, que pueden ser más altos.

use serde_json::{Map, Value as Json, json};

use crate::build::{Files, ID, table, text};
use crate::source::{Layer, Vanilla, loose};

const NECK: &str = "get_root_locator_offset(";

/// La misma fórmula sin preguntar por el cuello a los muñecos que no lo tienen.
fn only_with_neck(formula: &str) -> String {
    let mut out = String::with_capacity(formula.len() + 64);
    let mut rest = formula;
    while let Some(at) = rest.find(NECK) {
        let start = ["query.", "q."].into_iter().find_map(|p| rest[..at].ends_with(p).then(|| at - p.len())).unwrap_or(at);
        let Some(end) = rest[at..].find(')').map(|e| at + e + 1) else { break };
        out += &rest[..start];
        out += &format!("(query.is_persona_or_premium_skin ? {} : 0)", &rest[start..end]);
        rest = &rest[end..];
    }
    out + rest
}

fn everywhere(j: &mut Json) {
    match j {
        Json::String(s) if s.contains(NECK) => *s = only_with_neck(s),
        Json::Array(a) => a.iter_mut().for_each(everywhere),
        Json::Object(o) => o.values_mut().for_each(everywhere),
        _ => {}
    }
}

/// Cambia las animaciones del jugador que preguntan por el cuello por una copia
/// que solo lo hace con quien lo tiene.
pub fn steady(files: &mut Files, d: &mut Json, layers: &[Layer], vanilla: &Vanilla) {
    let used: Vec<(String, String)> = table(d, "animations").iter().filter_map(|(k, v)| Some((k.clone(), v.as_str().filter(|v| v.starts_with("animation."))?.to_string()))).collect();
    let mut found: Map<String, Json> = Map::new();
    let mut look = |bytes: &[u8]| {
        if memchr::memmem::find(bytes, NECK.as_bytes()).is_none() {
            return;
        }
        let Some(Json::Object(all)) = loose(bytes).map(|mut j| j["animations"].take()) else { return };
        for (name, a) in all {
            if used.iter().any(|(_, u)| *u == name) && !found.contains_key(&name) {
                found.insert(name, a);
            }
        }
    };
    for l in layers.iter().filter(|l| l.id != ID) {
        l.every("animations").iter().for_each(|b| look(b));
    }
    vanilla.folder("animations").iter().for_each(|b| look(b));

    let mut out = Map::new();
    for (key, name) in used {
        let Some(mut a) = found.get(&name).filter(|a| a.to_string().contains(NECK)).cloned() else { continue };
        everywhere(&mut a);
        let ours = format!("animation.lex.firme.{}", out.len());
        table(d, "animations").insert(key, json!(ours));
        out.insert(ours, a);
    }
    if !out.is_empty() {
        files.insert(crate::build::STEADY.into(), text(&json!({ "format_version": "1.8.0", "animations": out })));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::Game;

    #[test]
    fn the_neck_is_only_asked_to_store_characters() {
        assert_eq!(only_with_neck("q.get_root_locator_offset('armor_offset.default_neck',1)"), "(query.is_persona_or_premium_skin ? q.get_root_locator_offset('armor_offset.default_neck',1) : 0)");
        assert_eq!(only_with_neck("2 - query.get_root_locator_offset('a', 1) * v.x"), "2 - (query.is_persona_or_premium_skin ? query.get_root_locator_offset('a', 1) : 0) * v.x");
        assert_eq!(only_with_neck("v.x + 1"), "v.x + 1");
    }

    #[test]
    fn the_cape_of_the_installed_game_is_steadied() {
        let Some(game) = Game::find() else { return };
        let vanilla = game.vanilla();
        let mut d = json!({ "animations": { "cape": "animation.player.cape", "other": "controller.animation.player.root" } });
        let mut files = Files::new();
        steady(&mut files, &mut d, &[], &vanilla);
        // Si esta versión del juego pregunta por el cuello, ya no a todos.
        if let Some(f) = files.values().next() {
            let t = String::from_utf8_lossy(f);
            assert_eq!(t.matches(NECK).count(), t.matches("is_persona_or_premium_skin").count());
            assert_eq!(d["animations"]["cape"], "animation.lex.firme.0");
        }
        assert_eq!(d["animations"]["other"], "controller.animation.player.root");
    }
}
