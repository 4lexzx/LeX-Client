//! Todo lo que se puede llevar puesto, por ranuras. El orden dentro de cada una
//! es el número con el que se entienden el pack y el cliente.

use std::sync::LazyLock;

use crate::forge::{Thing, surnamed};
use crate::model::{Model, Sheet};
use crate::pets::{self, Pet};
use crate::sparks::{self, Spark};
use crate::{auras, capes, gear, heads, wings};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Slot {
    Cape,
    Wings,
    Pet,
    Head,
    Body,
    Aura,
    /// Lo que dejas al pasar.
    Trail,
    /// Lo que se ve al pegar, al matar y al morir.
    Hit,
    Kill,
    Death,
}

impl Slot {
    pub const ALL: [Slot; 10] = [Slot::Cape, Slot::Wings, Slot::Pet, Slot::Head, Slot::Body, Slot::Aura, Slot::Trail, Slot::Hit, Slot::Kill, Slot::Death];
    /// Con la que se guarda lo elegido.
    pub fn key(self) -> &'static str {
        match self {
            Slot::Cape => "cape",
            Slot::Wings => "wings",
            Slot::Pet => "pet",
            Slot::Head => "head",
            Slot::Body => "body",
            Slot::Aura => "aura",
            Slot::Trail => "trail",
            Slot::Hit => "hit",
            Slot::Kill => "kill",
            Slot::Death => "death",
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Slot::Cape => "Capas",
            Slot::Wings => "Alas",
            Slot::Pet => "Mascotas",
            Slot::Head => "Cabeza",
            Slot::Body => "Cuerpo",
            Slot::Aura => "Auras",
            Slot::Trail => "Estelas",
            Slot::Hit => "Golpes",
            Slot::Kill => "Bajas",
            Slot::Death => "Muertes",
        }
    }
    pub fn index(self) -> usize {
        Slot::ALL.iter().position(|s| *s == self).unwrap_or(0)
    }
    /// Está hecho de partículas: no tiene modelo.
    pub fn sparks(self) -> bool {
        matches!(self, Slot::Trail | Slot::Hit | Slot::Kill | Slot::Death)
    }
}

/// Cómo está hecho.
#[derive(Clone, Copy)]
enum Make {
    /// Una capa: todas comparten la forma, cambia el dibujo.
    Cape(usize),
    Model { model: fn() -> Model, density: f32 },
    Pet(&'static Pet),
    Spark(&'static Spark),
}

pub struct Item {
    pub id: &'static str,
    pub name: &'static str,
    pub slot: Slot,
    /// Dibujos de su animación y cuántos por segundo.
    pub frames: usize,
    pub fps: f32,
    make: Make,
}

/// Un cosmético listo para dibujarse.
pub struct Built {
    pub model: Model,
    pub sheet: Sheet,
    /// Dibujos por segundo.
    pub fps: f32,
    /// Quién es, si es una mascota.
    pub pet: Option<&'static Pet>,
}

impl Item {
    /// Con un solo dibujo, para las tarjetas.
    pub fn still(&self) -> Built {
        self.made(1)
    }
    pub fn build(&self) -> Built {
        self.made(self.frames)
    }
    fn made(&self, frames: usize) -> Built {
        let (model, sheet, pet) = match self.make {
            Make::Cape(i) => (capes::model(), if frames == 1 { capes::ALL[i].still() } else { capes::ALL[i].sheet() }, None),
            Make::Model { model, density } => {
                let model = match self.slot {
                    Slot::Head => surnamed(model(), "Cab"),
                    Slot::Body => surnamed(model(), "Cue"),
                    _ => model(),
                };
                let sheet = model.paint(density, frames);
                (model, sheet, None)
            }
            Make::Pet(p) => {
                let model = (p.model)();
                let sheet = model.paint(pets::DENSITY, frames);
                (model, sheet, Some(p))
            }
            Make::Spark(s) => {
                let model = Model { sparks: Some(s), ..Model::new() };
                let sheet = model.paint(1.0, 1);
                (model, sheet, None)
            }
        };
        Built { model, sheet, fps: self.fps, pet }
    }
    /// Quién es, si es una mascota.
    pub fn pet(&self) -> Option<&'static Pet> {
        if let Make::Pet(p) = self.make { Some(p) } else { None }
    }
    /// Cuánto sobresale por encima de la cabeza, en unidades del modelo, si llega
    /// a la altura del nombre.
    pub fn rise(&self) -> f32 {
        if self.slot == Slot::Head { heads::rise(self.id) } else { 0.0 }
    }
    /// Sus partículas, si es de eso.
    pub fn spark(&self) -> Option<&'static Spark> {
        if let Make::Spark(s) = self.make { Some(s) } else { None }
    }
    /// Nombre corto para los archivos del juego, sin guiones: serían restas.
    pub fn key(&self) -> String {
        self.id.replace('-', "_")
    }
    /// Todas las de su ranura comparten modelo.
    pub fn shares_model(&self) -> bool {
        matches!(self.make, Make::Cape(_))
    }
}

static ITEMS: LazyLock<Vec<Vec<Item>>> = LazyLock::new(|| {
    let capes = capes::ALL.iter().enumerate().map(|(i, c)| Item { id: c.id, name: c.name, slot: Slot::Cape, frames: c.frames, fps: c.fps, make: Make::Cape(i) }).collect();
    let wings = wings::ALL.iter().map(|w| Item { id: w.id, name: w.name, slot: Slot::Wings, frames: w.frames, fps: w.fps, make: Make::Model { model: w.model, density: wings::DENSITY } }).collect();
    let pets = pets::all().map(|p| Item { id: p.id, name: p.name, slot: Slot::Pet, frames: p.frames, fps: p.fps, make: Make::Pet(p) }).collect();
    let worn = |slot, all: &'static [Thing]| all.iter().map(|t| Item { id: t.id, name: t.name, slot, frames: t.frames, fps: t.fps, make: Make::Model { model: t.model, density: t.density } }).collect::<Vec<Item>>();
    let auras = auras::ALL.iter().map(|a| Item { id: a.id, name: a.name, slot: Slot::Aura, frames: a.frames, fps: a.fps, make: Make::Model { model: a.model, density: a.density } }).collect();
    let sparks = |slot: Slot, all: &'static [Spark]| all.iter().map(|s| Item { id: s.id, name: s.name, slot, frames: 1, fps: 1.0, make: Make::Spark(s) }).collect();
    vec![capes, wings, pets, worn(Slot::Head, &heads::ALL), worn(Slot::Body, &gear::ALL), auras, sparks(Slot::Trail, sparks::TRAILS), sparks(Slot::Hit, sparks::HITS), sparks(Slot::Kill, sparks::KILLS), sparks(Slot::Death, sparks::DEATHS)]
});

/// Lo que comparten todas las de una ranura: lo que vale al principio, y lo que
/// se calcula en cada fotograma si llevas alguna.
pub fn start(slot: Slot) -> Vec<String> {
    if slot == Slot::Aura { auras::start() } else { Vec::new() }
}
pub fn each_frame(slot: Slot) -> Vec<String> {
    if slot == Slot::Aura { auras::each_frame() } else { Vec::new() }
}

/// Los de una ranura, en su orden.
pub fn of(slot: Slot) -> &'static [Item] {
    &ITEMS[slot.index()]
}

/// Busca por nombre; entiende también los de versiones anteriores.
pub fn find(slot: Slot, id: &str) -> Option<usize> {
    let id = match id {
        "wings-miniangel" => "wings-angel",
        "wings-miniangelrgb" | "wings-minirgb" => "wings-rgb",
        "wings-miniend" | "wings-morpho" | "wings-minimorpho" => "wings-end",
        "wings-minifrost" => "wings-frost",
        "wings-minigold" => "wings-gold",
        "wings-minimagma" => "wings-magma",
        // Las mascotas corrientes se fueron: a la nueva que más se les parece.
        "pet-cat" | "pet-cat-black" | "pet-blackcat" | "pet-lynx" | "pet-wildlynx" | "pet-cat-orange" | "pet-redcat" | "pet-orangecat" | "pet-calico" | "pet-cat-gray" | "pet-cat-white"
        | "pet-graycat" | "pet-siamese" => "pet-vampirecat",
        "pet-panther" | "pet-tiger" | "pet-whitetiger" => "pet-obsidian",
        "pet-wolf" | "pet-whitewolf" | "pet-shadowwolf" | "pet-hellhound" | "pet-fox" | "pet-arcticfox" | "pet-kitsune" | "pet-hydra" => "pet-cerberus",
        "pet-dragon" | "pet-dragon-black" | "pet-enddragon" | "pet-babydragon" | "pet-babynight" | "pet-babyember" => "pet-blackdragon",
        "pet-dragonice" | "pet-dragonice-sapphire" | "pet-dragonice-white" => "pet-icedragon",
        "pet-dragonstorm" | "pet-dragonstorm-copper" | "pet-dragonstorm-electric" | "pet-stormdragon" | "pet-rgbdragon" => "pet-neonsnake",
        "pet-golddragon" => "pet-cobra",
        "pet-dragonfire" | "pet-dragonfire-black" | "pet-dragonfire-bronze" | "pet-firedragon" | "pet-magmadragon" => "pet-rexfire",
        "pet-emeralddragon" | "pet-wyvern-gold" | "pet-toxicwyvern" => "pet-rexvenom",
        "pet-wyvern" | "pet-wyvern-black" | "pet-ashwyvern" | "pet-wyvern-blue" | "pet-frostwyvern" => "pet-eclipsewyvern",
        "pet-wyvern-red" | "pet-bloodwyvern" => "pet-infernowyvern",
        "pet-bonedragon" => "pet-bonebat",
        // Orejas y flores se fueron: lo más parecido de lo que hay ahora.
        "head-cat" | "head-fox" => "head-kitsune",
        "head-flowers" => "head-crown",
        "trail-petals" => "trail-blood",
        "kill-skull" => "kill-execution",
        "kill-bolt" => "kill-wrath",
        "kill-firework" => "kill-rocket",
        "kill-crown" => "kill-blackhole",
        "death-soul" | "death-angel" => "death-ascension",
        "death-grave" | "death-coffin" => "death-bleed",
        other => other,
    };
    // Mientras se rehacen, la que más se les parece.
    let id = match id {
        "pet-reaper" | "pet-deathangel" => "pet-skulldemon",
        "pet-neonsnake" => "pet-cobra",
        other => other,
    };
    of(slot).iter().position(|i| i.id == id)
}

/// Un número que cambia si cambia la lista: el paquete y el cliente se hablan de
/// los cosméticos por su orden, así que tienen que llevar la misma.
pub fn stamp() -> u32 {
    let mut h = 0x811C_9DC5u32;
    let mut add = |s: &str| {
        for b in s.bytes().chain([0]) {
            h = (h ^ u32::from(b)).wrapping_mul(0x0100_0193);
        }
    };
    for slot in Slot::ALL {
        add(slot.key());
        for i in of(slot) {
            add(i.id);
            add(&i.frames.to_string());
        }
    }
    add(&crate::pets::rig::COUNT.to_string());
    // Viaja como un número con decimales: hasta aquí es exacto.
    h % 16_000_000
}

/// Qué dibujo toca ahora, contando todos los de su ranura seguidos.
pub fn picture(slot: Slot, index: usize, time: f32) -> usize {
    let items = of(slot);
    let Some(item) = items.get(index) else { return 0 };
    let start: usize = items[..index].iter().map(|i| i.frames).sum();
    start + (time.max(0.0) * item.fps) as usize % item.frames.max(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::SKELETON;

    #[test]
    fn every_item_is_unique_and_counted() {
        let mut seen = std::collections::HashSet::new();
        for slot in Slot::ALL {
            assert!(!of(slot).is_empty(), "{slot:?}");
            let mut next = 0;
            for (i, item) in of(slot).iter().enumerate() {
                assert!(seen.insert(item.id), "repetido: {}", item.id);
                assert_eq!(find(slot, item.id), Some(i));
                assert_eq!(picture(slot, i, 0.0), next);
                next += item.frames;
                assert_eq!(picture(slot, i, 1e4) < next, true);
            }
        }
    }

    /// El juego mueve los huesos por su nombre: lo que se lleva a la vez no puede
    /// compartirlos, dentro de cada cosa no puede haber dos iguales, y todos
    /// cuelgan de uno que existe.
    #[test]
    fn nothing_moves_the_bones_of_another() {
        use std::collections::{HashMap, HashSet};
        let mut whose: HashMap<String, Slot> = HashMap::new();
        for slot in Slot::ALL {
            for item in of(slot) {
                let mut mine: HashSet<String> = HashSet::new();
                for b in item.still().model.bones {
                    let (name, up) = (b.name.to_lowercase(), b.parent.to_lowercase());
                    assert!(up.is_empty() || mine.contains(&up) || SKELETON.iter().any(|s| s.0 == b.parent), "{}: {name} cuelga de {up}, que no está", item.id);
                    assert!(mine.insert(name.clone()), "{}: dos huesos {name}", item.id);
                    let other = *whose.entry(name.clone()).or_insert(slot);
                    assert_eq!(other, slot, "{}: el hueso {name} también es de otra ranura", item.id);
                }
            }
        }
    }

    /// Quien llevaba una mascota de antes sigue teniendo una.
    #[test]
    fn every_old_pet_has_an_heir() {
        for id in [
            "arcticfox", "ashwyvern", "babydragon", "babyember", "babynight", "bloodwyvern", "bonedragon", "cerberus", "emeralddragon", "enddragon", "firedragon", "fox", "frostwyvern",
            "golddragon", "hellhound", "hydra", "icedragon", "kitsune", "magmadragon", "panther", "rgbdragon", "shadowwolf", "stormdragon", "tiger", "toxicwyvern", "whitetiger", "whitewolf", "wolf",
            "cat", "cat-black", "blackcat", "lynx", "wildlynx", "cat-orange", "redcat", "orangecat", "calico", "cat-gray", "cat-white", "graycat", "siamese", "dragon", "dragon-black", "dragonfire",
            "dragonfire-black", "dragonfire-bronze", "dragonice", "dragonice-sapphire", "dragonice-white", "dragonstorm", "dragonstorm-copper", "dragonstorm-electric", "wyvern", "wyvern-black",
            "wyvern-red", "wyvern-gold", "wyvern-blue",
        ] {
            assert!(find(Slot::Pet, &format!("pet-{id}")).is_some(), "{id}");
        }
    }
}
