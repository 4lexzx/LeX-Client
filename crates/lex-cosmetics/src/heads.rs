//! Lo de la cabeza: cuernos, sombreros, cascos, coronas, cintas, máscaras y
//! aparatos. Todo cuelga del hueso de la cabeza y deja sitio a la capa de fuera
//! de la skin y al casco. Cada cosa tiene su movimiento tranquilo, lo suyo cada
//! cierto tiempo, y se entera de si corres, saltas, te agachas o nadas.

use std::sync::Arc;

use crate::body::{decode, shrink};
use crate::forge::*;
use crate::formula::*;
use crate::model::{Bone, Face, Model, Picture, Rgba, V3};
use crate::paint::*;
use crate::rite::*;

mod anime;
mod cloth;
mod crowns;
mod east;
mod faces;
mod fit;
mod hats;
mod helms;
pub(crate) use helms::glint;
mod heroes;
mod horns;
mod legends;
mod masks;
mod spirits;

/// Píxeles por unidad: el grano de las mascotas.
const GRAIN: f32 = 4.0;

const SIDES: [(f32, &str); 2] = [(1.0, "I"), (-1.0, "D")];
/// El reloj de la cabeza.
const C: Clock = HEAD;
const UP: V3 = [0.0, 1.0, 0.0];
const BACK: V3 = [0.0, 0.0, 1.0];

/// Con su reloj en marcha y el hueso del que cuelga todo.
fn base(id: &str, lasts: f32) -> Model {
    let mut m = Model::new();
    m.before = C.each_frame(id, lasts);
    // A la medida de la cabeza; con un casco de armadura puesto, por encima de él.
    m.bone("lexAjuste", "head", [0.0, 28.0, 0.0]).scales(0.9 + raw("(variable.lex_he ?? 0)") * 0.1);
    m.bone("lexCabeza", "lexAjuste", [0.0, 32.0, 0.0]);
    m
}
fn own(i: usize) -> M {
    C.own(i)
}
/// El logo de LeX, el original, a un ancho dado en píxeles.
fn logo(wide: usize) -> Picture {
    decode(include_bytes!("../assets/logo.png")).map(|p| shrink(&p, wide, wide)).unwrap_or_default()
}

// --- colores ---

pub(crate) const INK: Ramp = Ramp([0x070709, 0x0F0F14, 0x1A1A22, 0x292934, 0x40404F, 0x68687C]);
pub(crate) const EMBER: Ramp = Ramp([0x6B0E08, 0xA81C0C, 0xE0421A, 0xFF7A2A, 0xFFB45A, 0xFFF0C0]);
pub(crate) const VOID: Ramp = Ramp([0x08060F, 0x120D20, 0x1E1534, 0x2E204F, 0x473276, 0x6E52A8]);
pub(crate) const RAMHORN: Ramp = Ramp([0x15100D, 0x271D18, 0x3F3129, 0x5C4A3D, 0x806C59, 0xB09A80]);
pub(crate) const PALE: Ramp = Ramp([0x4A4136, 0x716553, 0x9A8B72, 0xC2B293, 0xE2D5B8, 0xFFF7E0]);
pub(crate) const HIDE: Ramp = Ramp([0x16050A, 0x2A0A10, 0x47101A, 0x6B1823, 0x96272F, 0xCB4A45]);
pub(crate) const ASH: Ramp = Ramp([0x0D0A0A, 0x1A1514, 0x2A2321, 0x3E3532, 0x5A4E49, 0x837369]);
pub(crate) const DUSK: Ramp = Ramp([0x19191C, 0x2B2B30, 0x434248, 0x625F63, 0x88837F, 0xBBB3A6]);
pub(crate) const OLDGOLD: Ramp = Ramp([0x3A230B, 0x6B4413, 0xA06C1D, 0xD09A30, 0xF2CB5E, 0xFFF0B4]);
/// Laca negra y seda roja, las de las armaduras de samurái.
pub(crate) const LACQUER: Ramp = Ramp([0x08080B, 0x111117, 0x1D1D26, 0x2D2D3A, 0x4A4A60, 0x8585A3]);
pub(crate) const SILK: Ramp = Ramp([0x2E0509, 0x540A12, 0x86131D, 0xB8212A, 0xE2413F, 0xFF8A78]);

// --- piezas ---

/// Chispas que suben flotando desde un sitio y se apagan. `much`: cuánto se ven.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sparks(m: &mut Model, name: &str, parent: &str, at: V3, n: usize, high: f32, size: f32, colors: [Rgba; 2], much: M) {
    for i in 0..n {
        let f = i as f32;
        let x = rest(life() * (0.4 + (i % 3) as f32 * 0.07) + f / n as f32 + at[0] * 0.13, 1.0);
        let b = m.bone(&format!("{name}{i}"), parent, at);
        b.moves(sin(&x * 310.0 + f * 97.0) * 0.8, &x * high, cos(&x * 270.0 + f * 61.0) * 0.7);
        b.scales(grown((1.0 - &x) * min(&x * 6.0, 1.0) * &much));
        b.block(at, [size; 3], &plain(colors[i % 2]));
    }
}
/// Trozos que salen disparados en todas direcciones cuando `x` va de 0 a 1.
#[allow(clippy::too_many_arguments)]
pub(crate) fn burst(m: &mut Model, name: &str, parent: &str, at: V3, n: usize, far: f32, size: f32, colors: [Rgba; 2], x: M) {
    for i in 0..n {
        let f = i as f32;
        // Repartidos por una esfera, sin filas.
        let up = 1.0 - (f + 0.5) / n as f32 * 2.0;
        let (s, c) = (f * 2.4).sin_cos();
        let flat = (1.0 - up * up).sqrt() * far;
        let b = m.bone(&format!("{name}{i}"), parent, at);
        let go = 1.0 - (1.0 - &x) * (1.0 - &x);
        b.moves(&go * (c * flat), &go * (up * far) - &x * &x * (far * 0.35), &go * (s * flat));
        b.rotates(&x * 420.0, &x * (300.0 + f * 30.0), "");
        b.scales(grown((1.0 - &x) * min(&x * 14.0, 1.0)));
        b.block(at, [size * (0.7 + (i % 3) as f32 * 0.25); 3], &plain(colors[i % 2]));
    }
}
/// Una onda que se abre: un aro que crece y se desvanece cuando `x` va de 0 a 1.
#[allow(clippy::too_many_arguments)]
pub(crate) fn wave_ring(m: &mut Model, name: &str, parent: &str, at: V3, axes: [V3; 2], thick: f32, r: Ramp, x: M) {
    // Dos aros: el de fuera, entero; el de dentro, a trazos y un poco más lento. Se van
    // rompiendo al final en vez de quedarse parados.
    for (n, (big, until)) in [(1.0f32, 0.86f32), (0.8, 0.98)].into_iter().enumerate() {
        let b = m.bone(&if n == 0 { name.to_string() } else { format!("{name}b") }, parent, at);
        let open = (1.0 - (1.0 - &x) * (1.0 - &x)) * big;
        b.scales(pick(both(below(0.004, &x), below(&x, until)), open, 0.001));
        let thick = thick * if n == 0 { 1.0 } else { 0.62 };
        hoop(b, at, axes[0], axes[1], 16, [0.0, 1.0], [thick, thick], move |a| if n == 1 && (a.t * 11.0).fract() > 0.62 { CLEAR } else { r.glow(0.62 + (a.d * 0.8).sin() * 0.25) });
    }
}

/// Dos cintas que cuelgan de un sitio en `n` tramos de `long`: siguen a la cadena del reloj
/// y caen a plomo mires donde mires. `[apart, open]`: lo separadas que nacen y los grados
/// que se abren. `f` recibe el ancho (de −1 a 1), lo recorrido, lo mismo de 0 a 1, y el
/// momento.
#[allow(clippy::too_many_arguments)]
fn tails(m: &mut Model, name: &str, at: V3, [apart, open]: [f32; 2], n: usize, long: f32, wide: f32, thick: f32, f: impl Fn(f32, f32, f32, f32) -> Rgba + Send + Sync + 'static) {
    let f = Arc::new(f);
    for (k, side) in SIDES {
        let mut parent = "lexCabeza".to_string();
        for i in 0..n {
            let from = i as f32 * long;
            let p = plus(at, [k * apart, -from, if k > 0.0 { 0.0 } else { thick * 0.5 }]);
            let me = format!("{name}{side}{i}");
            let [x, z] = C.link(i);
            let b = m.bone(&me, &parent, p);
            // Una va un poco por detrás de la otra, para que no sean dos copias.
            let late = if k > 0.0 { M::N(0.0) } else { sin(var("p") * 0.8 + i as f32 * 63.0) * (1.2 + i as f32 * 0.6) };
            if i > 0 {
                b.rotates(x * if at[2] < 0.0 { 0.3 } else { 1.0 } + late, "", z);
            } else if at[2] < 0.0 {
                // Por delante no se mete en el pecho.
                b.rotates(clamp(x * 0.2 + plumb(), -80.0, 6.0) + late, "", z - k * open);
            } else {
                b.rotates(clamp(x + plumb(), -3.0, 158.0) + late, "", z - k * open);
            }
            let f = f.clone();
            cutout(b, p, [0.0; 3], [[-wide / 2.0, -long - 0.1], [wide / 2.0, 0.0]], 0.0, thick, GRAIN, move |[x, y], time| f(x / (wide / 2.0), from - y, (from - y) / (n as f32 * long), time));
            parent = me;
        }
    }
}

/// Dónde hay una grieta, sobre una pieza larga.
fn cracked(a: &Along, seed: u32, wide: f32) -> bool {
    let (x, y) = (a.v * 0.9 + a.spot.face as i32 as f32 * 3.7, a.d * 0.95);
    (cloud(x, y, seed) - cloud(x + 7.3, y + 2.1, seed ^ 9)).abs() < wide
}

/// Luz que recorre una pieza larga: la misma forma, un pelo más gorda y solo con
/// las grietas, en `n` tramos que se encienden cuando `x` pasa por ellos.
#[allow(clippy::too_many_arguments)]
fn climbing(m: &mut Model, name: &str, parent: &str, line: &[V3], n: usize, size: impl Fn(f32) -> [f32; 2] + Copy, when: impl Fn(f32) -> M, f: impl Fn(&Along) -> Rgba + Send + Sync + 'static) {
    let (all, f) = (line.len() - 1, Arc::new(f));
    for j in 0..n {
        let (from, to) = (all * j / n, all * (j + 1) / n);
        let b = m.bone(&format!("{name}{j}"), parent, line[from]);
        b.scales(shown(when(j as f32 / n as f32)));
        let (t0, t1) = (from as f32 / all as f32, to as f32 / all as f32);
        let g = f.clone();
        limb(b, &line[from..=to], BACK, |t| size(t0 + (t1 - t0) * t).map(|w| w + 0.14), move |a| g(&Along { t: t0 + (t1 - t0) * a.t, d: a.d + t0 * 100.0, ..*a }));
    }
}

macro_rules! head {
    ($id:literal, $name:literal, $frames:literal, $make:expr) => {
        head!($id, $name, $frames, $make, GRAIN)
    };
    ($id:literal, $name:literal, $frames:literal, $make:expr, $density:expr) => {
        Thing { id: $id, name: $name, model: $make, frames: $frames, fps: if $frames > 12 { 14.0 } else { 10.0 }, density: $density }
    };
}

pub static ALL: [Thing; 56] = [
    head!("head-horns", "Cuernos de demonio", 1, horns::demon),
    head!("head-hornsend", "Cuernos del End", 1, horns::ender),
    head!("head-ram", "Cuernos de carnero", 1, horns::ram),
    head!("head-dragonhorns", "Cuernos de dragón", 1, horns::dragon),
    head!("head-hornsfire", "Cuernos ardientes", 8, horns::burning),
    head!("head-hornsice", "Cuernos de hielo", 1, horns::frozen),
    head!("head-hornsbroken", "Cuernos rotos", 1, horns::broken),
    head!("head-hornsonyx", "Cuernos de ónice", 1, horns::onyx),
    head!("head-pirate", "Sombrero pirata", 1, hats::pirate),
    head!("head-cowboy", "Sombrero de forajido", 1, hats::cowboy),
    head!("head-wizard", "Sombrero de mago sombrío", 1, hats::wizard),
    head!("head-hat", "Chistera", 1, hats::tophat),
    head!("head-cap", "Gorra LeX", 1, hats::cap, 12.0),
    head!("head-samurai", "Kabuto", 1, helms::samurai),
    head!("head-knight", "Yelmo negro", 1, helms::knight),
    head!("head-reaper", "Capucha del segador", 1, helms::reaper),
    head!("head-astronaut", "Casco espacial", 8, helms::astronaut),
    head!("head-crown", "Corona real", 1, crowns::royal),
    head!("head-crownvoid", "Corona del vacío", 1, crowns::void),
    head!("head-crownice", "Corona de hielo", 1, crowns::ice),
    head!("head-halo", "Halo de luz", 1, crowns::halo),
    head!("head-halodark", "Halo oscuro", 1, crowns::eclipse),
    head!("head-band", "Bandana roja", 1, cloth::red),
    head!("head-bandlex", "Bandana LeX negra", 1, cloth::lex, 12.0),
    head!("head-bandblue", "Bandana LeX azul", 1, cloth::blue, 12.0),
    head!("head-bandwhite", "Bandana LeX blanca", 1, cloth::white, 12.0),
    head!("head-bandrgb", "Bandana RGB", 24, cloth::rgb_band),
    head!("head-bandglitch", "Bandana glitch", 8, cloth::glitch),
    head!("head-bandskull", "Bandana de calaveras", 1, cloth::bones),
    head!("head-kitsune", "Kitsune negra", 8, spirits::kitsune),
    head!("head-oni", "Máscara de oni", 1, spirits::oni),
    head!("head-skull", "Máscara de calavera", 8, spirits::bone_mask),
    head!("head-phones", "Auriculares RGB", 16, masks::phones),
    head!("head-goggles", "Gafas de aviador", 1, masks::goggles),
    head!("head-visor", "Visor táctico", 16, masks::visor),
    head!("head-ninja", "Máscara ninja", 8, east::ninja, 8.0),
    head!("head-kasa", "Sombrero de ronin", 1, east::kasa),
    head!("head-opera", "Las mil caras", 1, east::opera, 8.0),
    head!("head-cracked", "Máscara quebrada", 1, faces::cracked, 8.0),
    head!("head-ghoul", "Máscara del hambre", 1, faces::ghoul, 8.0),
    head!("head-flameskull", "Cráneo en llamas", 8, heroes::flameskull, 8.0),
    head!("head-hero", "Casco de héroe", 1, heroes::hero, 8.0),
    head!("head-gaze", "Mirada ardiente", 8, legends::gaze, 6.0),
    head!("head-thunder", "Mirada de trueno", 8, legends::thunder, 6.0),
    head!("head-goldhair", "Melena dorada", 8, legends::goldhair, 6.0),
    head!("head-straw", "Sombrero de paja", 1, legends::straw, 6.0),
    head!("head-arachnid", "Máscara arácnida", 1, heroes::arachnid, 8.0),
    head!("head-cowl", "Capucha nocturna", 1, heroes::cowl, 8.0),
    head!("head-spiral", "Máscara espiral", 1, faces::spiral, 8.0),
    head!("head-stone", "Máscara de piedra", 1, faces::stone, 8.0),
    head!("head-blindfold", "Venda negra", 1, faces::blindfold, 8.0),
    head!("head-commas", "Ojos de tres comas", 8, anime::commas, 12.0),
    head!("head-scouter", "Rastreador de poder", 8, anime::scouter, 8.0),
    head!("head-chainsaw", "Cabeza de motosierra", 4, anime::chainsaw, 8.0),
    head!("head-boar", "Cabeza de jabalí", 1, anime::boar, 8.0),
    head!("head-wolf", "Yelmo de la bestia", 8, anime::wolf, 8.0),
];

/// Lo que sobresalen por encima de la cabeza, en unidades del modelo, los que
/// llegan a la altura del nombre: así el nombre sube y no cae encima.
const TALL: [(&str, f32); 16] = [
    ("head-horns", 5.6),
    ("head-dragonhorns", 5.9),
    ("head-hornsfire", 5.7),
    ("head-hornsice", 5.9),
    ("head-hornsonyx", 8.3),
    ("head-pirate", 7.6),
    ("head-wizard", 9.0),
    ("head-hat", 6.8),
    ("head-samurai", 10.9),
    ("head-crownice", 5.1),
    ("head-halodark", 7.3),
    ("head-oni", 5.2),
    ("head-opera", 5.2),
    ("head-flameskull", 7.1),
    ("head-goldhair", 8.1),
    ("head-cowl", 5.2),
];

/// Cuánto sobresale por encima de la cabeza. 0 si no llega al nombre.
pub fn rise(id: &str) -> f32 {
    TALL.iter().find(|t| t.0 == id).map_or(0.0, |t| t.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Slot;
    use crate::stage::{Doing, Skin, Stage};

    /// La lista de alturas dice la verdad.
    #[test]
    fn tall_things_are_listed() {
        let mut wrong = Vec::new();
        for (i, h) in ALL.iter().enumerate() {
            let mut s = Stage::new(&Skin::default());
            s.wear(Slot::Head, Some(i));
            s.run(1.0, Doing::default());
            // En reposo: cuando hace lo suyo puede saltar más arriba.
            let mut high = f32::MAX;
            for _ in 0..16 {
                s.run(0.25, Doing::default());
                high = high.min(s.hat());
            }
            let told = rise(h.id);
            if (high > 5.0 && (high - told).abs() > 0.8) || (high <= 5.0 && told > 0.0) {
                wrong.push(format!("(\"{}\", {high:.1})", h.id));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join(", "));
    }
}
