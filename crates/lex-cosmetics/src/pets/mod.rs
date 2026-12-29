//! Mascotas.

mod air;
mod beasts;
mod cat;
mod crow;
mod dragons;
mod fliers;
pub mod brain;
mod ground;
mod hole;
pub mod kit;
mod prowlers;
mod reapers;
pub mod rig;
mod snakes;

use crate::model::Model;
use brain::{Act, Nature, Star, Temper};
use rig::Rig;

/// Píxeles por unidad: son pequeñas y la cara necesita detalle.
pub const DENSITY: f32 = 4.0;

#[derive(Clone, Copy)]
pub struct Pet {
    pub id: &'static str,
    pub name: &'static str,
    pub temper: Temper,
    pub rig: Rig,
    pub model: fn() -> Model,
    pub frames: usize,
    pub fps: f32,
}

/// Una mascota sin dibujos animados.
const fn pet(id: &'static str, name: &'static str, temper: Temper, rig: Rig, model: fn() -> Model) -> Pet {
    Pet { id, name, temper, rig, model, frames: 1, fps: 0.0 }
}
/// Con dibujos animados: llamas, brillos…
const fn moving(p: Pet, frames: usize, fps: f32) -> Pet {
    Pet { frames, fps, ..p }
}
const fn temper(nature: Nature, acts: &'static [(Act, f32)], room: f32, height: f32, eyes: f32) -> Temper {
    Temper { nature, acts, room, height, eyes, beat: 1.0, star: Star::None, every: 20.0 }
}
/// Con su animación propia, cada tantos segundos.
const fn shines(t: Temper, star: Star, every: f32) -> Temper {
    Temper { star, every, ..t }
}

/// Aletea más deprisa, o más despacio, que las demás.
const fn beats(t: Temper, beat: f32) -> Temper {
    Temper { beat, ..t }
}

/// En qué orden salen en el menú, y con ello su número en el paquete.
const ORDER: [&str; 17] = [
    "pet-skulldemon",
    "pet-demon",
    "pet-blackdragon",
    "pet-icedragon",
    "pet-eclipsewyvern",
    "pet-infernowyvern",
    "pet-rexfire",
    "pet-rexvenom",
    "pet-cerberus",
    "pet-obsidian",
    "pet-triceratops",
    "pet-vampirecat",
    "pet-crow",
    "pet-bonebat",
    "pet-cobra",
    "pet-blackwidow",
    "pet-blackhole",
];

/// Las que se están rehaciendo: todavía no salen.
const LATER: [&str; 3] = ["pet-reaper", "pet-deathangel", "pet-neonsnake"];

pub fn all() -> impl Iterator<Item = &'static Pet> {
    let every = || reapers::ALL.iter().chain(&snakes::ALL).chain(&beasts::ALL).chain(&fliers::ALL).chain(&crow::ALL).chain(&dragons::ALL).chain(&cat::ALL).chain(&hole::ALL).chain(&prowlers::ALL);
    debug_assert!(every().all(|p| ORDER.contains(&p.id) != LATER.contains(&p.id)), "hay mascotas sin sitio en el menú");
    ORDER.iter().map(move |id| every().find(|p| p.id == *id).unwrap_or_else(|| panic!("falta {id}")))
}
