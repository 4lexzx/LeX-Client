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

mod cloth;
mod crowns;
mod hats;
mod helms;
pub(crate) use helms::glint;
mod horns;
mod masks;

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
    m.bone("lexCabeza", "head", [0.0, 32.0, 0.0]);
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
    let b = m.bone(name, parent, at);
    b.scales(pick(below(0.004, &x) , &x, 0.001));
    hoop(b, at, axes[0], axes[1], 16, [0.0, 1.0], [thick, thick], move |a| r.glow(0.62 + (a.d * 0.8).sin() * 0.25));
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

pub static ALL: [Thing; 35] = [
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
    head!("head-kitsune", "Kitsune negra", 8, masks::kitsune),
    head!("head-oni", "Máscara de oni", 1, masks::oni),
    head!("head-skull", "Máscara de calavera", 8, masks::bone_mask),
    head!("head-phones", "Auriculares RGB", 16, masks::phones),
    head!("head-goggles", "Gafas de aviador", 1, masks::goggles),
    head!("head-visor", "Visor táctico", 16, masks::visor),
];

/// Lo que sobresalen por encima de la cabeza, en unidades del modelo, los que
/// llegan a la altura del nombre: así el nombre sube y no cae encima.
const TALL: [(&str, f32); 17] = [
    ("head-horns", 6.7),
    ("head-dragonhorns", 7.1),
    ("head-hornsfire", 6.8),
    ("head-hornsice", 7.0),
    ("head-hornsbroken", 5.2),
    ("head-hornsonyx", 9.7),
    ("head-pirate", 9.0),
    ("head-wizard", 10.5),
    ("head-hat", 6.8),
    ("head-samurai", 10.9),
    ("head-knight", 5.6),
    ("head-astronaut", 7.0),
    ("head-crown", 5.1),
    ("head-crownice", 6.2),
    ("head-halo", 5.1),
    ("head-halodark", 8.6),
    ("head-oni", 5.2),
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
