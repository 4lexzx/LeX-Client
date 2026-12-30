//! Lo que el cliente lee y cambia dentro del juego.
//!
//! Lo que no depende del sistema se lee tal cual de la versión de PC; el resto es
//! propio del celular, donde el juego guarda las cosas de otra forma.

pub mod attack;
pub mod crowd;
pub mod hands;
pub mod held;
pub mod items;
pub mod memory;
pub mod models;
pub mod molang;
pub mod offsets;
pub mod options;
pub mod packs;
pub mod parts;
pub mod players;
pub mod sounds;
pub mod view;

#[path = "../../../../crates/lex-client/src/game/effects.rs"]
pub mod effects;
#[path = "../../../../crates/lex-client/src/game/pet.rs"]
pub mod pet;
#[path = "../../../../crates/lex-client/src/game/swirls.rs"]
pub mod swirls;
#[path = "../../../../crates/lex-client/src/game/tags.rs"]
pub mod tags;
#[path = "../../../../crates/lex-client/src/game/wardrobe.rs"]
pub mod wardrobe;
#[path = "../../../../crates/lex-client/src/game/world.rs"]
pub mod world;

use crate::loader::{self, Screen};

/// Se está jugando, sin ninguna pantalla encima. Lo dice el lanzador; si no sabe
/// con esta versión del juego, vale que se esté dibujando tu jugador.
pub fn playing(now: f64) -> bool {
    match loader::screen() {
        Some(screen) => screen == Screen::World,
        None => molang::greeted() && world::with(|w| w.on_screen(now)),
    }
}

/// Prepara todo antes de que el juego lea sus paquetes. `root`: donde está LeX;
/// `dir`: su carpeta privada.
#[cfg(target_os = "android")]
pub fn start(root: &std::path::Path, dir: &std::path::Path) {
    use crate::{careful, info, warning};
    let Some(image) = memory::Image::of_the_game() else {
        warning!("no se encontró el programa del juego");
        return;
    };
    careful::open(dir.join("seguro.json"), format!("{} {:x}", env!("CARGO_PKG_VERSION"), image.stamp));
    let begin = std::time::Instant::now();
    let found = offsets::Offsets::find(&image, dir);
    let missing = found.missing();
    info!("funciones del juego buscadas en {:?}; faltan {}", begin.elapsed(), missing.len());
    if !missing.is_empty() {
        warning!("no se encontró en el juego lo que necesita: {}", missing.join(", "));
    }
    _ = offsets::LOST.set(missing);
    // Lo que llevas, antes que el paquete: el de los servidores solo trae eso.
    wardrobe::load(dir);
    // Sin la pregunta del paquete, LeX no puede decirle qué llevas puesto.
    if let Err(e) = crate::pack::install(root, dir, found.query.is_none()) {
        warning!("el paquete de LeX no se pudo poner: {e}");
    }
    packs::load_needed(dir);
    let base = image.base;
    if let Some(p) = &found.packs {
        packs::install(base, p);
    }
    if let Some(m) = &found.measure {
        models::install(base, m);
    }
    if let Some(q) = &found.query {
        molang::install(base, image.size, q);
    }
    if !found.attack.is_empty() {
        attack::install(base, &found.attack);
    }
    if let Some(at) = found.sound {
        sounds::install(base, at);
    }
    if let Some(h) = &found.hands {
        hands::install(base..base + image.size, h);
    }
    crate::net::install();
    options::install(base, found.options.as_ref());
    if let Some(at) = found.view {
        view::install(base, at);
    }
    if let Some(at) = found.motion {
        crate::input::motion::install(base, at);
    }
    players::install(found.name.unwrap_or(0));
    tags::install(found.tags.unwrap_or(0));
    players::start(dir, image.stamp);
}
