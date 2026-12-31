//! Lo del torso: ropa, bufandas y cinturones. Todo fino y pegado al cuerpo; con peto
//! puesto, se ensancha lo justo para ir por encima, y deja la espalda libre para lo que
//! lleves en ella. La ropa se queda quieta y solo la mueve la tela; lo demás hace lo suyo
//! cada cierto tiempo, con un reloj aparte.

use std::f32::consts::TAU;

use crate::forge::*;
use crate::formula::*;
use crate::gear::{caped, iron, tomoe, trailing};
use crate::hands::sheet;
use crate::heads::{EMBER, INK, LACQUER, OLDGOLD, PALE, SILK, burst, glint, sparks, wave_ring};
use crate::model::{Bone, Face, Model, Paint, Rgba, Spot, V3};
use crate::paint::*;
use crate::rite::*;

mod anime;
mod armor;
mod cloths;
mod cut;
mod emblems;
mod relics;
mod street;
mod tales;

pub(crate) use cut::armored;

/// Píxeles por unidad: el grano de las mascotas, y otro más fino para la luz.
const GRAIN: f32 = 4.0;
const FINE: f32 = 6.0;
/// La izquierda y la derecha: hacia dónde queda fuera, y su letra.
const SIDES: [(f32, &str); 2] = [(1.0, "I"), (-1.0, "D")];
/// El reloj del torso.
const C: Clock = TORSO;
const BACK: V3 = [0.0, 0.0, 1.0];

/// Con su reloj en marcha y tres huesos: `lexTorso`, que va con el cuerpo, y un
/// `lexHombro` por brazo, que con brazos finos se estrecha hacia el cuerpo.
fn base(id: &str, lasts: f32) -> Model {
    let mut m = Model::new();
    m.before = C.each_frame(id, lasts);
    bones(&mut m);
    m
}
fn bones(m: &mut Model) {
    m.bone("lexTorso", "body", [0.0, 24.0, 0.0]);
    for (k, side) in SIDES {
        let arm = if k > 0.0 { "leftArm" } else { "rightArm" };
        m.bone(&format!("lexHombro{side}"), arm, [k * 4.0, 24.0, 0.0]).motion.scale[0] = (1.0 - raw("variable.lex_slim ?? 0") * 0.14).into();
    }
}
fn own(i: usize) -> M {
    C.own(i)
}
/// Lo que gira una pierna al andar: con menos de 0, hacia delante.
fn leg(k: f32) -> M {
    raw(&format!("((variable.tcos0 ?? 0) * {:.2} * (1 - variable.lex_n))", -1.4 * k))
}
/// Un sitio del lado `k`.
fn at(k: f32, x: f32, y: f32, z: f32) -> V3 {
    [k * x, y, z]
}
/// Una tira de tela que cuelga en `links` trozos encadenados: `name0`, `name1`… El
/// primero cuelga de `parent`. `swing` da lo que gira cada uno.
#[allow(clippy::too_many_arguments)]
fn strip(m: &mut Model, name: &str, parent: &str, from: V3, links: usize, long: f32, wide: impl Fn(f32) -> f32, swing: impl Fn(usize) -> [M; 3], paint: &Paint) {
    let mut parent = parent.to_string();
    for i in 0..links {
        let p = plus(from, [0.0, -(i as f32) * long, 0.0]);
        let me = format!("{name}{i}");
        let b = m.bone(&me, &parent, p);
        let [x, y, z] = swing(i);
        b.rotates(x, y, z);
        let w = wide((i as f32 + 0.5) / links as f32);
        // Un pelo más larga, para que al doblarse no se abra.
        b.cube([p[0] - w / 2.0, p[1] - long - 0.12, p[2] - 0.13], [w, long + 0.24, 0.26], paint);
        parent = me;
    }
}

macro_rules! worn {
    ($id:literal, $name:literal, $frames:literal, $make:expr) => {
        worn!($id, $name, $frames, $make, GRAIN)
    };
    ($id:literal, $name:literal, $frames:literal, $make:expr, $density:expr) => {
        Thing { id: $id, name: $name, model: $make, frames: $frames, fps: if $frames > 12 { 14.0 } else { 10.0 }, density: $density }
    };
}

pub static ALL: [Thing; 36] = [
    worn!("torso-haori", "Haori de llamas", 8, cloths::haori),
    worn!("torso-clouds", "Abrigo de nubes", 1, tales::clouds, FINE),
    worn!("torso-samurai", "Armadura de samurái", 1, tales::samurai, FINE),
    worn!("torso-taichi", "Túnica del yin y el yang", 1, tales::taichi, FINE),
    worn!("torso-wolf", "Abrigo del lobo", 1, tales::wolf, FINE),
    worn!("torso-dragon", "Chaqueta del dragón", 1, street::sukajan, FINE),
    worn!("torso-biker", "Chupa de la calavera", 1, street::biker, FINE),
    worn!("torso-varsity", "Chaqueta universitaria", 1, street::varsity, FINE),
    worn!("torso-hoodie", "Sudadera de neón", 1, street::hoodie, FINE),
    worn!("torso-suit", "Traje de etiqueta", 1, street::suit, FINE),
    worn!("torso-trench", "Gabardina", 1, street::trench, FINE),
    worn!("torso-cyber", "Chaqueta cibernética", 1, street::cyber, FINE),
    worn!("torso-racer", "Mono de carreras", 1, street::racer, FINE),
    worn!("torso-jersey", "Camiseta 10", 1, street::jersey, FINE),
    worn!("torso-pirate", "Casaca de capitán pirata", 1, tales::pirate, FINE),
    worn!("torso-wizard", "Túnica de mago", 1, tales::wizard, FINE),
    worn!("torso-knight", "Tabardo de caballero", 1, tales::knight, FINE),
    worn!("torso-astronaut", "Traje espacial", 1, tales::astronaut, FINE),
    worn!("torso-tactical", "Uniforme táctico", 1, tales::tactical, FINE),
    worn!("torso-scientist", "Bata de científico loco", 1, tales::scientist, FINE),
    worn!("torso-checks", "Haori de cuadros", 1, anime::checks, FINE),
    worn!("torso-gi", "Gi naranja", 1, anime::gi, 8.0),
    worn!("torso-alchemist", "Abrigo de alquimista", 1, anime::alchemist, 8.0),
    worn!("torso-admiral", "Abrigo de almirante", 1, anime::admiral, 8.0),
    worn!("torso-scout", "Chaqueta de exploración", 1, anime::scout, 8.0),
    worn!("torso-flak", "Chaleco ninja", 1, anime::flak, FINE),
    worn!("torso-ribs", "Esqueleto y corazón", 1, armor::ribs, FINE),
    worn!("torso-reactor", "Reactor", 24, armor::reactor, 10.0),
    worn!("torso-belt", "Cinturón de transformación", 1, armor::belt, FINE),
    worn!("torso-scarf", "Bufanda ninja", 8, cloths::scarf),
    worn!("torso-harness", "Arnés de kunáis", 1, cloths::harness),
    worn!("torso-beads", "Rosario de monje", 1, relics::beads, FINE),
    worn!("torso-firecrackers", "Petardos chinos", 8, relics::firecrackers, FINE),
    worn!("body-skullbelt", "Cinturón de calaveras", 1, iron::belt),
    worn!("body-chains", "Cadenas", 1, iron::chains),
    worn!("body-spikes", "Hombreras con pinchos", 1, iron::pauldrons),
];
