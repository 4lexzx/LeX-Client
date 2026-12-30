//! Cómo vas: tu skin, la que llevas en el juego, y lo que tienes puesto. Desde dentro del juego
//! es donde se sabe, y se le dice a la app de LeX, que te dibuja en su portada (`figura`).

use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Mutex;
use std::time::Duration;

use lex_cosmetics::body;
use lex_cosmetics::catalog::{self, Slot};
use lex_cosmetics::stage::Skin;

use crate::game::{players, wardrobe};
use crate::{info, sys};

/// Lo que se ve estando quieto.
const SLOTS: [Slot; 6] = [Slot::Cape, Slot::Wings, Slot::Pet, Slot::Head, Slot::Body, Slot::Aura];

/// Un nombre para cada skin con cada ropa.
fn name(skin: &Skin, worn: &[&str]) -> String {
    let mut h = DefaultHasher::new();
    (skin.picture.w, skin.picture.px.as_flattened(), worn).hash(&mut h);
    format!("{}-{:016x}", env!("CARGO_PKG_VERSION"), h.finish())
}

/// Lo que se le dice a la app: el nombre, una barra y los cosméticos.
fn line(skin: &Skin, worn: &[&str]) -> String {
    format!("{}|{}", name(skin, worn), worn.join(","))
}

/// El nombre que sabe la app: vacío si ninguno, y nada si no hay app a quien decírselo.
static THERE: Mutex<Option<String>> = Mutex::new(None);

pub fn there(name: Option<String>) {
    *THERE.lock().unwrap_or_else(|e| e.into_inner()) = name;
}

/// Si ya no vas como sabe la app, se le dice. Escribe un archivo: fuera del hilo del juego.
pub fn renew() {
    // Mientras se le dice una cosa no se empieza con otra.
    let mut there = THERE.lock().unwrap_or_else(|e| e.into_inner());
    let (Some(old), Some(skin)) = (there.as_ref(), players::known_skin()) else { return };
    let worn: Vec<&str> = SLOTS.into_iter().filter_map(|s| Some(catalog::of(s).get(wardrobe::worn(s)?)?.id)).collect();
    let new = name(&skin, &worn);
    if *old == new {
        return;
    }
    let given = sys::give_skin(&body::encode(&skin.picture), &line(&skin, &worn));
    info!("la app de LeX sabe cómo vas: {given}");
    if given {
        *there = Some(new);
    }
}

/// Mientras el juego está abierto se mira de vez en cuando: al cerrarlo de golpe no da tiempo.
pub fn watch() {
    while crate::active() {
        std::thread::sleep(Duration::from_secs(12));
        renew();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_app_knows_when_something_changes() {
        let (plain, mut other) = (Skin::default(), Skin::default());
        other.picture.px[700] = [1, 2, 3, 255];
        let (some, more) = (["wings-frost"], ["wings-frost", "pet-icedragon"]);
        let all = [line(&plain, &[]), line(&plain, &some), line(&plain, &more), line(&other, &more)];
        assert!((0..4).all(|i| (0..i).all(|j| name_of(&all[i]) != name_of(&all[j]))), "{all:?}");
        assert_eq!(line(&plain, &some), all[1]);
    }
    fn name_of(line: &str) -> &str {
        line.split('|').next().unwrap()
    }

    /// Lo que acepta la app, aunque se lleve lo de nombre más largo.
    #[test]
    fn the_app_takes_whatever_you_wear() {
        let long: Vec<&str> = SLOTS.into_iter().map(|s| catalog::of(s).iter().map(|i| i.id).max_by_key(|id| id.len()).unwrap()).collect();
        let all = line(&Skin::default(), &long);
        let (name, ids) = all.split_once('|').unwrap();
        assert!(name.len() < 60 && name.chars().all(|c| c.is_ascii_hexdigit() || c == '.' || c == '-'), "{all}");
        assert!(ids.len() < 400 && ids.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == ',' || c == '-'), "{all}");
        for id in SLOTS.into_iter().flat_map(catalog::of).map(|i| i.id) {
            assert!(id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'), "{id}");
        }
    }
}
