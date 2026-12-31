//! Todo lo que se puede llevar puesto, por ranuras. El orden dentro de cada una
//! es el número con el que se entienden el pack y el cliente.

use std::sync::LazyLock;

use crate::arms::{self, DIAMOND, Design, Tool};
use crate::forge::{Thing, surnamed};
use crate::model::{Model, Picture, Sheet};
use crate::path::TRAIL;
use crate::pets::{self, Pet};
use crate::sparks::{self, Spark};
use crate::{auras, capes, gear, hands, heads, torso, wings};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Slot {
    Cape,
    Wings,
    /// Lo que va a la espalda, a la cadera o hace de cola.
    Body,
    /// Armaduras, hombreras, bufandas y cinturones.
    Torso,
    Head,
    Hands,
    Pet,
    Aura,
    /// Lo que dejas al pasar.
    Trail,
    /// Lo que se ve al pegar, al matar y al morir.
    Hit,
    Kill,
    Death,
    /// Cómo se ve lo que llevas en la mano.
    Arm(Tool),
}

impl Slot {
    pub const ALL: [Slot; 18] = [
        Slot::Cape,
        Slot::Wings,
        Slot::Body,
        Slot::Torso,
        Slot::Head,
        Slot::Hands,
        Slot::Pet,
        Slot::Aura,
        Slot::Trail,
        Slot::Hit,
        Slot::Kill,
        Slot::Death,
        Slot::Arm(Tool::Sword),
        Slot::Arm(Tool::Pickaxe),
        Slot::Arm(Tool::Axe),
        Slot::Arm(Tool::Shovel),
        Slot::Arm(Tool::Hoe),
        Slot::Arm(Tool::Bow),
    ];
    /// Como se enseñan: las armas van todas en el mismo sitio.
    pub const TABS: [Slot; 13] = [
        Slot::Cape,
        Slot::Wings,
        Slot::Body,
        Slot::Torso,
        Slot::Head,
        Slot::Hands,
        Slot::Arm(Tool::Sword),
        Slot::Pet,
        Slot::Aura,
        Slot::Trail,
        Slot::Hit,
        Slot::Kill,
        Slot::Death,
    ];
    /// Con la que se guarda lo elegido.
    pub fn key(self) -> &'static str {
        match self {
            Slot::Cape => "cape",
            Slot::Wings => "wings",
            Slot::Pet => "pet",
            Slot::Head => "head",
            Slot::Body => "body",
            Slot::Torso => "torso",
            Slot::Hands => "hands",
            Slot::Aura => "aura",
            Slot::Trail => "trail",
            Slot::Hit => "hit",
            Slot::Kill => "kill",
            Slot::Death => "death",
            Slot::Arm(t) => t.key(),
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Slot::Cape => "Capas",
            Slot::Wings => "Alas",
            Slot::Pet => "Mascotas",
            Slot::Head => "Cabeza",
            Slot::Body => "Espalda",
            Slot::Torso => "Torso",
            Slot::Hands => "Manos",
            Slot::Aura => "Auras",
            Slot::Trail => "Estelas",
            Slot::Hit => "Golpes",
            Slot::Kill => "Bajas",
            Slot::Death => "Muertes",
            Slot::Arm(t) => t.name(),
        }
    }
    /// En qué sitio de [`Slot::TABS`] se enseña, y cómo se llama ese sitio.
    pub fn tab(self) -> Slot {
        if let Slot::Arm(_) = self { Slot::Arm(Tool::Sword) } else { self }
    }
    pub fn title(self) -> &'static str {
        if let Slot::Arm(_) = self { "Armas" } else { self.name() }
    }
    /// La herramienta que cambia de aspecto, si es de eso.
    pub fn tool(self) -> Option<Tool> {
        if let Slot::Arm(t) = self { Some(t) } else { None }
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
    Arm(&'static Design),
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
    /// Sus dibujos de luz.
    pub lights: Vec<Picture>,
    /// Dibujos por segundo.
    pub fps: f32,
    /// Quién es, si es una mascota.
    pub pet: Option<&'static Pet>,
    /// Lo que salta al pegar con ella, si es un arma.
    pub hit: Option<&'static Spark>,
}

impl Built {
    pub fn new(model: Model, sheet: Sheet, fps: f32) -> Built {
        let lights = model.shine();
        Built { model, sheet, lights, fps, pet: None, hit: None }
    }
}

/// Un arma suelta, para su tarjeta: con todos sus dibujos, o con uno.
fn loose(model: Model, frames: usize, fps: f32) -> Built {
    let sheet = model.paint(arms::DENSITY, frames);
    Built::new(model, sheet, fps)
}
/// Un juego de armas entero, en una sola tarjeta.
pub fn emblem(set: usize, live: bool) -> Option<Built> {
    let d = &arms::SETS.get(set)?[0];
    Some(loose(arms::emblem(set), if live { d.moments() } else { 1 }, d.fps))
}

impl Item {
    /// Cómo se ve en su tarjeta: las armas, sueltas.
    pub fn card(&self, live: bool) -> Built {
        match self.arm() {
            Some(d) => loose(arms::icon(d.whole(DIAMOND)), if live { d.moments() } else { 1 }, d.fps),
            None if live => self.build(),
            None => self.still(),
        }
    }
    /// Unas alas de las pequeñas.
    pub fn small(&self) -> bool {
        self.id.starts_with("wings-mini-")
    }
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
                    Slot::Torso => surnamed(model(), "Tor"),
                    Slot::Hands => surnamed(model(), "Man"),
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
                let model = Model { sparks: Some(s), ..s.light.map_or_else(Model::new, |light| light()) };
                let sheet = model.paint(1.0, 1);
                (model, sheet, None)
            }
            Make::Arm(d) => {
                let model = arms::held(d.tool, d.whole(DIAMOND));
                let sheet = model.paint(arms::DENSITY, frames.min(d.moments()));
                (model, sheet, None)
            }
        };
        let hit = self.arm().and_then(|d| sparks::HITS.iter().find(|s| s.id == d.hit));
        Built { pet, hit, ..Built::new(model, sheet, self.fps) }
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
    /// El diseño, si es de un arma.
    pub fn arm(&self) -> Option<&'static Design> {
        if let Make::Arm(d) = self.make { Some(d) } else { None }
    }
    /// Nombre corto para los archivos del juego, sin guiones: serían restas.
    pub fn key(&self) -> String {
        self.id.replace('-', "_")
    }
    /// Comparte el modelo con las primeras de su ranura.
    pub fn shares_model(&self) -> bool {
        matches!(self.make, Make::Cape(_))
    }
}

static ITEMS: LazyLock<Vec<Vec<Item>>> = LazyLock::new(|| {
    let mut capes: Vec<Item> = capes::ALL.iter().enumerate().map(|(i, c)| Item { id: c.id, name: c.name, slot: Slot::Cape, frames: c.frames, fps: c.fps, make: Make::Cape(i) }).collect();
    let wings = wings::ALL.iter().map(|w| Item { id: w.id, name: w.name, slot: Slot::Wings, frames: w.frames, fps: w.fps, make: Make::Model { model: w.model, density: wings::DENSITY } }).collect();
    let pets = pets::all().map(|p| Item { id: p.id, name: p.name, slot: Slot::Pet, frames: p.frames, fps: p.fps, make: Make::Pet(p) }).collect();
    let worn = |slot, all: &'static [Thing]| all.iter().map(|t| Item { id: t.id, name: t.name, slot, frames: t.frames, fps: t.fps, make: Make::Model { model: t.model, density: t.density } }).collect::<Vec<Item>>();
    capes.extend(worn(Slot::Cape, &capes::RELIEF));
    let auras = auras::ALL.iter().map(|a| Item { id: a.id, name: a.name, slot: Slot::Aura, frames: a.frames, fps: a.fps, make: Make::Model { model: a.model, density: a.density } }).collect();
    let sparks = |slot: Slot, all: &'static [Spark]| all.iter().map(|s| Item { id: s.id, name: s.name, slot, frames: 1, fps: 1.0, make: Make::Spark(s) }).collect();
    let mut all = vec![capes, wings, worn(Slot::Body, &gear::ALL), worn(Slot::Torso, &torso::ALL), worn(Slot::Head, &heads::ALL), worn(Slot::Hands, &hands::ALL), pets, auras, sparks(Slot::Trail, sparks::TRAILS), sparks(Slot::Hit, sparks::HITS), sparks(Slot::Kill, sparks::KILLS), sparks(Slot::Death, sparks::DEATHS)];
    all.extend(Tool::ALL.map(|t| arms::of(t).map(|d| Item { id: d.id, name: d.name, slot: Slot::Arm(t), frames: d.frames, fps: d.fps, make: Make::Arm(d) }).collect()));
    all
});

/// Lo que comparten todas las de una ranura: lo que vale al principio, y lo que
/// se calcula en cada fotograma si llevas alguna.
pub fn start(slot: Slot) -> Vec<String> {
    match slot {
        Slot::Aura => auras::start(),
        Slot::Trail => vec![TRAIL.start()],
        _ => Vec::new(),
    }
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
        "wings-miniangelrgb" | "wings-minirgb" => "wings-mini-neon",
        "wings-morpho" | "wings-minimorpho" => "wings-end",
        "wings-miniend" => "wings-mini-dragon",
        "wings-minifrost" => "wings-mini-frost",
        "wings-minigold" => "wings-gold",
        "wings-minimagma" => "wings-mini-ember",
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

/// Qué dibujo de su animación toca ahora y, en centenas, cuántos son: van todos en un solo
/// archivo, uno debajo de otro.
pub fn picture(slot: Slot, index: usize, time: f32) -> usize {
    let Some(item) = of(slot).get(index) else { return 0 };
    let all = item.frames.clamp(1, 99);
    all * 100 + (time.max(0.0) * item.fps) as usize % all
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
            for (i, item) in of(slot).iter().enumerate() {
                assert!(seen.insert(item.id), "repetido: {}", item.id);
                assert_eq!(find(slot, item.id), Some(i));
                assert_eq!(picture(slot, i, 0.0), item.frames.max(1) * 100, "{}", item.id);
                assert!(picture(slot, i, 1e4) % 100 < item.frames.max(1));
            }
        }
    }

    /// Todas las ranuras se enseñan en algún sitio, y cada arma tiene su golpe.
    #[test]
    fn everything_has_its_place() {
        for (i, slot) in Slot::ALL.into_iter().enumerate() {
            assert_eq!(slot.index(), i);
            assert!(Slot::TABS.contains(&slot.tab()), "{slot:?}");
        }
        for d in arms::SETS.iter().flatten().chain(&arms::BLADES) {
            assert!(find(Slot::Hit, d.hit).is_some(), "{}", d.hit);
        }
    }

    /// El juego mueve los huesos por su nombre: lo que se lleva a la vez no puede
    /// compartirlos, dentro de cada cosa no puede haber dos iguales, y todos
    /// cuelgan de uno que existe. Armas solo hay una en la mano.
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
                    let other = *whose.entry(name.clone()).or_insert(slot.tab());
                    assert_eq!(other, slot.tab(), "{}: el hueso {name} también es de otra ranura", item.id);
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
