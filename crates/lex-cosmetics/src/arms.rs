//! Las armas y las herramientas que llevas en la mano, con cuerpo de verdad en vez del
//! dibujo plano. Cambian cómo se ven, no lo que hacen.
//!
//! Cada diseño tiene dos partes: la de metal, que se pinta con el material de cada
//! herramienta (madera, hierro, diamante…), y la que tiene luz propia y se mueve.

use std::sync::Arc;

use crate::craft::P2;
use crate::forge::{Bit, Skinned, aim, plus, surnamed, voxels_with};
use crate::formula::*;
use crate::model::{Bone, Cube, Face, Model, Paint, Rgba, Spot, V3};
use crate::paint::{CLEAR, Ramp, brush, chance, lit, rgb};

use crate::carve::*;

mod dragon;
mod frost;
mod galaxy;
mod kraken;
mod neon;
mod reaper;
mod seraph;
mod shogun;

/// Lo que se puede cambiar.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Tool {
    Sword,
    Pickaxe,
    Axe,
    Shovel,
    Hoe,
    Bow,
}
impl Tool {
    pub const ALL: [Tool; 6] = [Tool::Sword, Tool::Pickaxe, Tool::Axe, Tool::Shovel, Tool::Hoe, Tool::Bow];
    /// Como la llama el juego.
    pub fn key(self) -> &'static str {
        ["sword", "pickaxe", "axe", "shovel", "hoe", "bow"][self as usize]
    }
    pub fn name(self) -> &'static str {
        ["Espada", "Pico", "Hacha", "Pala", "Azada", "Arco"][self as usize]
    }
}

/// De qué está hecha una herramienta.
pub struct Tier {
    /// Como empieza su nombre en el juego.
    pub key: &'static str,
    pub name: &'static str,
    pub ramp: Ramp,
    /// Su luz: del borde al centro.
    pub lamp: [u32; 3],
}
pub static TIERS: [Tier; 7] = [
    Tier { key: "wooden", name: "Madera", ramp: Ramp([0x2E1B0A, 0x4A2E14, 0x6B4520, 0x8A5F30, 0xA97C48, 0xC9A06C]), lamp: [0x6E3A0C, 0xB06A20, 0xE8A850] },
    Tier { key: "stone", name: "Piedra", ramp: Ramp([0x323237, 0x4A4A50, 0x626268, 0x79797F, 0x909097, 0xAAAAB1]), lamp: [0x3E4248, 0x7A8088, 0xB9BEC4] },
    Tier { key: "copper", name: "Cobre", ramp: Ramp([0x6A2410, 0xA8431C, 0xDC6A34, 0xF58E56, 0xFFB68A, 0xFFE0CC]), lamp: [0xC8400A, 0xFF7A30, 0xFFC8A0] },
    Tier { key: "iron", name: "Hierro", ramp: Ramp([0x7C8698, 0xA4AEBE, 0xC8D0DB, 0xE3E8EF, 0xF6F9FC, 0xFFFFFF]), lamp: [0x9CC8FF, 0xE6F2FF, 0xFFFFFF] },
    Tier { key: "golden", name: "Oro", ramp: Ramp([0x9A5A00, 0xD48A00, 0xF8B800, 0xFFD62A, 0xFFEE7A, 0xFFFBD0]), lamp: [0xE09000, 0xFFD818, 0xFFFAC0] },
    Tier { key: "diamond", name: "Diamante", ramp: Ramp([0x005A66, 0x008E9A, 0x10C4C8, 0x3FEDE6, 0x9CFFF6, 0xECFFFD]), lamp: [0x0AA6C0, 0x2CF2EA, 0xE4FFFD] },
    Tier { key: "netherite", name: "Netherita", ramp: Ramp([0x120E12, 0x221B22, 0x352A35, 0x4A3B49, 0x665160, 0xB48CD8]), lamp: [0x5A12B8, 0xA238FF, 0xE8C8FF] },
];
/// El que se enseña si nadie dice otra cosa.
pub const DIAMOND: usize = 5;
/// Píxeles por unidad: uno por cada cubito tallado, y así cada dibujo cuesta poco.
pub const DENSITY: f32 = 2.0;
/// El lado de un cubito, medio píxel del juego, y las casillas vacías que se admiten en una
/// lámina.
const CELL: f32 = 0.5;
const SPARE: i32 = 96;

/// De qué depende su luz.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lamp {
    /// Se mueve: un dibujo por momento.
    Moves,
    /// Es del color del material: un dibujo para cada uno.
    Tier,
}

pub struct Design {
    pub id: &'static str,
    pub name: &'static str,
    pub tool: Tool,
    make: fn(&mut Arm),
    /// Dibujos de su luz, y cuántos por segundo.
    pub frames: usize,
    pub fps: f32,
    pub lamp: Lamp,
    /// Lo que salta al pegar con ella.
    pub hit: &'static str,
    /// Lo que deja detrás al moverse: el golpe y la flecha.
    wake: fn(f32, f32, f32) -> Rgba,
}

macro_rules! set {
    ($id:literal, $name:literal, $from:ident, $frames:expr, $fps:expr) => {
        set!($id, $name, $from, $frames, $fps, Lamp::Moves, $frames)
    };
    // El arco no es de ningún material: su luz siempre se mueve.
    ($id:literal, $name:literal, $from:ident, $frames:expr, $fps:expr, $lamp:expr, $bow:expr) => {
        [
            Design { id: concat!("sword-", $id), name: $name, tool: Tool::Sword, make: $from::sword, frames: $frames, fps: $fps, lamp: $lamp, hit: concat!("hit-", $id), wake: $from::wake },
            Design { id: concat!("pickaxe-", $id), name: $name, tool: Tool::Pickaxe, make: $from::pickaxe, frames: $frames, fps: $fps, lamp: $lamp, hit: concat!("hit-", $id), wake: $from::wake },
            Design { id: concat!("axe-", $id), name: $name, tool: Tool::Axe, make: $from::axe, frames: $frames, fps: $fps, lamp: $lamp, hit: concat!("hit-", $id), wake: $from::wake },
            Design { id: concat!("shovel-", $id), name: $name, tool: Tool::Shovel, make: $from::shovel, frames: $frames, fps: $fps, lamp: $lamp, hit: concat!("hit-", $id), wake: $from::wake },
            Design { id: concat!("hoe-", $id), name: $name, tool: Tool::Hoe, make: $from::hoe, frames: $frames, fps: $fps, lamp: $lamp, hit: concat!("hit-", $id), wake: $from::wake },
            Design { id: concat!("bow-", $id), name: $name, tool: Tool::Bow, make: $from::bow, frames: $bow, fps: $fps, lamp: Lamp::Moves, hit: concat!("hit-", $id), wake: $from::wake },
        ]
    };
}
/// Los juegos completos: uno de cada, en el orden de [`Tool::ALL`].
pub static SETS: [[Design; 6]; 8] = [
    set!("dragon", "Dragón negro", dragon, 6, 8.0),
    set!("shogun", "Shogun", shogun, 8, 9.0),
    set!("reaper", "Segador", reaper, 6, 8.0),
    set!("kraken", "Kraken", kraken, 6, 8.0),
    set!("frost", "Escarcha", frost, 6, 7.0),
    set!("neon", "Neón", neon, 7, 9.0, Lamp::Tier, 8),
    set!("seraph", "Serafín", seraph, 6, 7.0),
    set!("galaxy", "Galaxia", galaxy, 8, 7.0),
];

/// Una hoja distinta para el sitio de la espada, con lo demás del mismo juego.
macro_rules! blade {
    ($kind:literal, $make:ident, $id:literal, $name:literal, $from:ident, $frames:expr, $fps:expr) => {
        blade!($kind, $make, $id, $name, $from, $frames, $fps, Lamp::Moves)
    };
    ($kind:literal, $make:ident, $id:literal, $name:literal, $from:ident, $frames:expr, $fps:expr, $lamp:expr) => {
        Design { id: concat!($kind, "-", $id), name: $name, tool: Tool::Sword, make: $from::$make, frames: $frames, fps: $fps, lamp: $lamp, hit: concat!("hit-", $id), wake: $from::wake }
    };
}
/// Guadañas y hachas de guerra: se llevan en lugar de la espada, para el PvP.
pub static BLADES: [Design; 16] = [
    blade!("scythe", hoe, "dragon", "Garra de dragón", dragon, 6, 8.0),
    blade!("scythe", hoe, "shogun", "Kama del shogun", shogun, 8, 9.0),
    blade!("scythe", hoe, "reaper", "Guadaña del segador", reaper, 6, 8.0),
    blade!("scythe", hoe, "kraken", "Garfio del kraken", kraken, 6, 8.0),
    blade!("scythe", hoe, "frost", "Guadaña de escarcha", frost, 6, 7.0),
    blade!("scythe", hoe, "neon", "Guadaña de neón", neon, 7, 9.0, Lamp::Tier),
    blade!("scythe", hoe, "seraph", "Guadaña del serafín", seraph, 6, 7.0),
    blade!("scythe", hoe, "galaxy", "Guadaña lunar", galaxy, 8, 7.0),
    blade!("battleaxe", axe, "dragon", "Hacha de dragón", dragon, 6, 8.0),
    blade!("battleaxe", axe, "shogun", "Hacha del shogun", shogun, 8, 9.0),
    blade!("battleaxe", axe, "reaper", "Hacha del segador", reaper, 6, 8.0),
    blade!("battleaxe", axe, "kraken", "Hacha del kraken", kraken, 6, 8.0),
    blade!("battleaxe", axe, "frost", "Hacha de escarcha", frost, 6, 7.0),
    blade!("battleaxe", axe, "neon", "Hacha de neón", neon, 7, 9.0, Lamp::Tier),
    blade!("battleaxe", axe, "seraph", "Hacha del serafín", seraph, 6, 7.0),
    blade!("battleaxe", axe, "galaxy", "Hacha del eclipse", galaxy, 8, 7.0),
];

/// Los diseños de una herramienta: primero el de cada juego y luego los sueltos.
pub fn of(tool: Tool) -> impl Iterator<Item = &'static Design> {
    SETS.iter().map(move |s| &s[tool as usize]).chain(BLADES.iter().filter(move |d| d.tool == tool))
}

/// El hueso del que cuelga todo.
pub const ROOT: &str = "lexArma";

/// Un arma a medio hacer: lo de metal y lo de luz, con los mismos huesos.
pub struct Arm {
    pub metal: Model,
    pub light: Model,
}
impl Arm {
    fn new() -> Arm {
        let mut a = Arm { metal: Model::new(), light: Model::new() };
        a.bone(ROOT, "", [0.0; 3]);
        a
    }
    pub(crate) fn of(&mut self, light: bool, bone: &str) -> &mut Bone {
        crate::forge::of(if light { &mut self.light } else { &mut self.metal }, bone)
    }
    fn bone(&mut self, name: &str, parent: &str, pivot: V3) {
        self.metal.bone(name, parent, pivot);
        self.light.bone(name, parent, pivot);
    }
    /// Cómo se mueve un hueso, en las dos partes.
    fn moves(&mut self, name: &str, f: impl Fn(&mut Bone)) {
        f(self.of(false, name));
        f(self.of(true, name));
    }
    /// Junta las figuras y las pone en ese hueso.
    fn carve(&mut self, bone: &str, shapes: Vec<Shape>) {
        let grid = Arc::new(Grid::fill(CELL, 0.0, &shapes, |_, _| true));
        let Some(area) = grid.area() else { return };
        let shapes = Arc::new(shapes);
        for kind in [Kind::Still, Kind::Light] {
            let what = |p: V3| match grid.of(p) {
                0 => Bit::Air,
                i if shapes[i - 1].kind() == kind => Bit::Full,
                _ => Bit::Core,
            };
            let (grid, shapes) = (grid.clone(), shapes.clone());
            let skin: Skinned = Arc::new(move |p, face, time| grid.of(p).checked_sub(1).and_then(|i| shapes.get(i)).map_or(CLEAR, |s| s.look(p, face, time)));
            voxels_with(self.of(kind == Kind::Light, bone), area, CELL, SPARE, &what, true, skin);
        }
    }
    /// Quita los huesos que no llevan nada ni sostienen a otro.
    fn tidy(&mut self) {
        for m in [&mut self.metal, &mut self.light] {
            for i in (1..m.bones.len()).rev() {
                if m.bones[i].cubes.is_empty() && !m.bones.iter().any(|b| b.parent == m.bones[i].name) {
                    m.bones.remove(i);
                }
            }
        }
    }
}

impl Design {
    /// Los dibujos que hacen falta para verla moverse con un solo material.
    pub fn moments(&self) -> usize {
        if self.lamp == Lamp::Tier { 1 } else { self.frames }
    }
    pub fn parts(&self) -> Arm {
        let mut a = Arm::new();
        (self.make)(&mut a);
        a.tidy();
        a
    }
    /// La flecha de un arco, ya en vuelo: apunta hacia −z y tiene el culatín en z = 13, como
    /// la del juego. Detrás lleva una estela que se alarga con lo rápido que va
    /// (`variable.lex_av`, de 0 a 1).
    pub fn arrow(&self) -> Arm {
        const NAME: &str = "lexArmaFlecha";
        const TAIL: f32 = 40.0;
        let Arm { metal, light } = self.parts();
        let nock = metal.bones.iter().find(|b| b.name == NAME).map_or(0.0, |b| b.pivot[0]);
        let mut out = Arm { metal: Model::new(), light: Model::new() };
        out.bone("body", "", [0.0, 1.0, 0.0]);
        out.bone("lexFlecha", "body", [0.0, 1.0, 0.0]);
        // El juego la adelgaza al animarla: aquí se compensa.
        out.moves("lexFlecha", |b| {
            b.rotation = [0.0, -90.0, 0.0];
            b.motion.scale = [String::new(), "1.28".into(), "1.28".into()];
        });
        for (lit, from) in [(false, metal), (true, light)] {
            for c in from.bones.into_iter().filter(|b| b.name == NAME).flat_map(|b| b.cubes) {
                let by = [13.0 - nock, 1.0, 0.0];
                out.of(lit, "lexFlecha").cubes.push(Cube { origin: plus(c.origin, by), pivot: plus(c.pivot, by), ..c });
            }
        }
        out.bone("lexFlechaCola", "lexFlecha", [13.0, 1.0, 0.0]);
        out.moves("lexFlechaCola", |b| b.motion.scale[0] = pick(raw("variable.lex_av > 0.04"), var("av"), 0.0).into());
        let (wake, same) = (self.wake, self.id == "bow-neon");
        let paint = brush(move |s| {
            let along = (s.at[0] - 13.0) / TAIL;
            let across = (s.at[1] - 1.0).hypot(s.at[2]) / 1.5;
            // El del neón es del color del material: el arco no tiene, y se queda con uno.
            wake(along.clamp(0.0, 1.0), 1.0 - across.min(1.0) * 0.8, if same { DIAMOND as f32 / TIERS.len() as f32 } else { s.time })
        });
        let tail = out.of(true, "lexFlechaCola");
        tail.cube([13.0, -0.5, -0.02], [TAIL, 3.0, 0.04], &paint).only(&[Face::North, Face::South]);
        tail.cube([13.0, 0.98, -1.5], [TAIL, 0.04, 3.0], &paint).only(&[Face::Up, Face::Down]);
        out
    }
    /// Las dos partes en una, con ese material, para verla fuera del juego.
    pub fn whole(&self, tier: usize) -> Model {
        let Arm { mut metal, light } = self.parts();
        let still = |p: &Paint, time: f32| -> Paint {
            let p = p.clone();
            brush(move |s| p(&Spot { time, ..*s }))
        };
        let time = tier as f32 / TIERS.len() as f32;
        for c in metal.bones.iter_mut().flat_map(|b| &mut b.cubes) {
            c.paint = still(&c.paint, time);
        }
        for mut b in light.bones {
            if self.lamp == Lamp::Tier {
                for c in &mut b.cubes {
                    c.paint = still(&c.paint, time);
                }
            }
            match metal.bones.iter_mut().find(|m| m.name == b.name) {
                Some(to) => to.cubes.extend(b.cubes),
                None => metal.bones.push(b),
            }
        }
        metal
    }
}

// --- cómo se lleva ---

/// Dónde pone Java un objeto en la mano: giros, desplazamiento en píxeles y tamaño.
#[derive(Clone, Copy, Debug)]
pub struct Display {
    pub turn: V3,
    pub shift: V3,
    pub size: f32,
}
/// Vistos desde fuera: lo que se empuña y el arco.
pub const HELD: Display = Display { turn: [0.0, -90.0, 55.0], shift: [0.0, 4.0, 0.5], size: 0.85 };
pub const HELD_BOW: Display = Display { turn: [-80.0, 260.0, -40.0], shift: [-1.0, -2.0, 2.5], size: 0.9 };
/// Con tus ojos, los dos igual.
pub const SEEN: Display = Display { turn: [0.0, -90.0, 25.0], shift: [1.13, 3.2, 1.13], size: 0.68 };

impl Display {
    pub fn of(tool: Tool) -> Display {
        if tool == Tool::Bow { HELD_BOW } else { HELD }
    }
    /// Un punto del dibujo (contado desde su centro, en píxeles) girado como Java: primero
    /// Z, luego Y y luego X.
    pub fn turned(&self, v: V3) -> V3 {
        let [x, y, z] = self.turn.map(|a| a.to_radians().sin_cos());
        let v = [v[0] * z.1 - v[1] * z.0, v[0] * z.0 + v[1] * z.1, v[2]];
        let v = [v[0] * y.1 + v[2] * y.0, v[1], v[2] * y.1 - v[0] * y.0];
        [v[0], v[1] * x.1 - v[2] * x.0, v[1] * x.0 + v[2] * x.1]
    }
}
/// De un punto del arma (de pie) a uno del dibujo de Java, que va en diagonal y mira hacia
/// ti.
pub fn drawn(p: V3) -> V3 {
    let k = std::f32::consts::FRAC_1_SQRT_2;
    [(p[0] + p[1]) * k, (p[1] - p[0]) * k, -p[2]]
}
/// Dónde queda el puño en la mano derecha, vista desde fuera y con el brazo caído, y hacia
/// dónde van la punta del arma y su cara de atrás.
fn fist(d: &Display) -> [V3; 3] {
    // El puño está a un píxel hacia fuera, dos hacia delante y diez por debajo del hombro.
    let place = |h: V3| [-5.0 - h[0], 22.0 + h[2], -h[1]];
    let way = |v: V3| {
        let h = d.turned(drawn(v));
        [-h[0], h[2], -h[1]]
    };
    [place(plus([1.0, 2.0, -10.0], d.shift)), way([0.0, 1.0, 0.0]), way([0.0, 0.0, 1.0])]
}
/// El sitio y el giro del arma en la mano derecha.
pub fn grip(d: &Display) -> (V3, V3) {
    let [at, up, back] = fist(d);
    (at, aim(up, back))
}
/// Y en la izquierda: como en un espejo. Lo que queda delante pasa a ser lo de detrás, pero
/// un arma es igual por las dos caras.
pub fn grip_left(d: &Display) -> (V3, V3) {
    let [[x, y, z], up, back] = fist(d);
    ([-x, y, z], aim([-up[0], up[1], up[2]], [back[0], -back[1], -back[2]]))
}

/// Lleva un modelo entero a otro sitio.
pub fn moved(m: &mut Model, by: V3) {
    for b in &mut m.bones {
        b.pivot = plus(b.pivot, by);
        for c in &mut b.cubes {
            (c.origin, c.pivot) = (plus(c.origin, by), plus(c.pivot, by));
        }
    }
}
/// En la mano de tu personaje.
pub fn held(tool: Tool, mut m: Model) -> Model {
    let d = Display::of(tool);
    let (at, turn) = grip(&d);
    moved(&mut m, at);
    let root = &mut m.bones[0];
    (root.parent, root.rotation) = ("rightArm".into(), turn);
    root.scales(d.size);
    m
}
/// Suelta y de frente, en diagonal como el dibujo del inventario.
pub fn icon(mut m: Model) -> Model {
    m.bones[0].rotation = [0.0, 0.0, 45.0];
    m
}
/// Un juego entero en una tarjeta: el hacha y la espada, cruzadas.
pub fn emblem(set: usize) -> Model {
    let [sword, _, axe, ..] = &SETS[set];
    let mut m = icon(sword.whole(DIAMOND));
    let mut back = surnamed(axe.whole(DIAMOND), "Otra");
    moved(&mut back, [0.0, 0.0, 2.6]);
    back.bones[0].rotation = [0.0, 0.0, -45.0];
    m.bones.extend(back.bones);
    m.before.extend(back.before);
    m
}

// --- piezas que comparten ---

/// Un mango liso con sus vueltas de cuero entre `wrap[0]` y `wrap[1]`.
fn haft(from: f32, to: f32, r: f32, body: Ramp, wrap: P2, hide: Ramp) -> Shape {
    rod(from, to, r, move |d| {
        if (wrap[0]..wrap[1]).contains(&d.y) {
            return d.wrap(hide, 1.05);
        }
        let v = d.across();
        body.at(0.5 - v * 0.2 + ((v * 2.4 + d.y * 0.18).sin() * 0.1) + d.grain(0.16, 2))
    })
}
/// Una pieza lisa de lo que sea la herramienta. En el arco no: no es de ningún material.
fn fitting(base: f32) -> impl Fn(&Dot) -> Rgba + Send + Sync + 'static {
    move |d| d.plate(d.ore(), base)
}
/// Una anilla de lo mismo alrededor del mango.
fn band(y: f32, r: f32, tall: f32) -> Shape {
    rod(y - tall / 2.0, y + tall / 2.0, r, fitting(0.52))
}

/// El rastro del golpe: un arco que aparece por detrás de la hoja mientras baja y se va
/// apagando. `reach`, de dónde a dónde llega contando desde el puño; `coat` recibe por dónde
/// va (0, junto a la hoja), a qué altura de ella (0 dentro, 1 fuera) y el momento.
fn swoosh(arm: &mut Arm, reach: P2, wide: f32, coat: impl Fn(f32, f32, f32) -> Rgba + Clone + Send + Sync + 'static) {
    const N: usize = 10;
    let t = swinging();
    let hand = [0.0, -4.6, 0.0];
    arm.bone("lexArmaTajo", ROOT, hand);
    let step = wide / N as f32;
    for i in 0..N {
        // Hacia atrás de como baja: por el lado contrario al filo.
        let away = (i as f32 + 0.5) * step;
        let (s, c) = away.to_radians().sin_cos();
        let name = format!("lexArmaTajo{i}");
        let k = i as f32 / N as f32;
        // Más estrecho cuanto más atrás, y siempre por fuera: ahí es donde se cierra.
        let (low, high) = (reach[0] + (reach[1] - reach[0]) * k * 0.72, reach[1] - k * k * 1.2);
        let at = [hand[0] + s * high, hand[1] + c * high, 0.0];
        arm.bone(&name, "lexArmaTajo", at);
        // Se enciende cuando la hoja pasa y dura menos cuanto más lejos queda.
        let on = crate::rite::arc(&t, 0.1 + k * 0.1, 0.2 + k * 0.12, 0.42 + k * 0.08, 0.74 - k * 0.1);
        let f = coat.clone();
        let paint = brush(move |s| {
            let [u, v] = s.uv();
            let (u, v) = if s.face.side() { (u, 1.0 - v) } else { (0.5, 0.9) };
            // Una cara va del revés que la otra.
            let u = if s.face == Face::North { u } else { 1.0 - u };
            let edge = (chance(s.x / 2, i as i32, 71) - 0.5) * 0.1;
            f((k + u / N as f32).clamp(0.0, 1.0), (v + edge).clamp(0.0, 1.0), s.time)
        });
        let arc = 2.0 * high * (step.to_radians() / 2.0).tan() + 0.06;
        arm.of(true, &name).cube([at[0] - arc / 2.0, at[1] - (high - low), -0.06], [arc, high - low, 0.12], &paint);
        arm.moves(&name, |b| {
            _ = b.turn([0.0, 0.0, away]);
            b.motion.scale = [String::new(), crate::rite::grown(on.clone()).into(), String::new()];
            // Mientras no se vea, que no haya nada.
            b.motion.scale[0] = pick(below(on.clone(), 0.02), 0.0, 1.0).into();
        });
    }
}
/// Por dónde va el golpe, de 0 a 1; 0 si no pegas.
pub fn swinging() -> M {
    var("swing")
}

/// Lo que se tensa un arco: de qué punto cuelga cada pala, dónde ata la cuerda y dónde se
/// pone la flecha.
struct Strung {
    hinge: P2,
    tip: P2,
    /// La de abajo, si no es igual que la de arriba.
    low: Option<[P2; 2]>,
    /// Los grados que ceden las palas y lo que se echa atrás la cuerda.
    give: f32,
    draw: f32,
}
/// A qué altura del arco se pone la flecha.
const NOCK: f32 = 0.0;

/// Las palas y la cuerda, con sus movimientos. Deja los huesos `lexArmaArriba` y
/// `lexArmaAbajo` para las palas y `lexArmaFlecha` para la flecha, que apunta hacia −x y
/// solo se ve al tensar.
fn strung(arm: &mut Arm, s: &Strung, string: u32, core: u32) {
    let pull = var("bow_p");
    arm.metal.before.push("variable.lex_bow_p = variable.lex_pull + math.sin(query.life_time * 5200) * math.exp(variable.lex_loose * -9) * 0.09;".into());
    arm.bone("lexArmaCuerda", ROOT, [0.0; 3]);
    let [low_hinge, low_tip] = s.low.unwrap_or([[s.hinge[0], -s.hinge[1]], [s.tip[0], -s.tip[1]]]);
    for (side, k, hinge, tip) in [("Arriba", 1.0, s.hinge, s.tip), ("Abajo", -1.0, low_hinge, low_tip)] {
        let limb = format!("lexArma{side}");
        arm.bone(&limb, ROOT, [hinge[0], hinge[1], 0.0]);
        arm.moves(&limb, |b| _ = b.rotates("", "", &pull * (s.give * k)));
        // Dónde va a parar la punta de la pala, y desde ahí la cuerda.
        let v = |n: &str| var(&format!("bow_{n}{}", if k > 0.0 { "a" } else { "b" }));
        let mut set = |n: &str, m: M| arm.metal.before.push(format!("variable.lex_bow_{n}{} = {m};", if k > 0.0 { "a" } else { "b" }));
        let (dx, dy) = (tip[0] - hinge[0], tip[1] - hinge[1]);
        let turn = &pull * (s.give * k);
        set("x", cos(&turn) * dx + sin(&turn) * dy - dx);
        set("y", cos(&turn) * dy - sin(&turn) * dx - dy);
        // De la punta al culatín.
        let (gx, gy) = (&pull * s.draw - v("x"), M::N(NOCK - tip[1]) - v("y"));
        set("r", if k > 0.0 { -atan2(gx.clone(), -gy.clone()) } else { atan2(gx.clone(), gy.clone()) });
        set("l", raw(&format!("math.sqrt({} + {})", &gx * &gx, &gy * &gy)) / (NOCK - tip[1]).abs());
        let name = format!("lexArmaCuerda{side}");
        arm.bone(&name, "lexArmaCuerda", [tip[0], tip[1], 0.0]);
        let paint = brush(move |s| if s.w > 1 && s.x > 0 { lit(core) } else { lit(string) });
        arm.of(true, &name).cube([tip[0] - 0.14, tip[1].min(NOCK), -0.14], [0.28, (tip[1] - NOCK).abs(), 0.28], &paint);
        arm.moves(&name, |b| {
            b.moves(v("x"), v("y"), "").rotates("", "", v("r"));
            b.motion.scale[1] = v("l").into();
        });
    }
    arm.bone("lexArmaFlecha", ROOT, [s.tip[0], NOCK, 0.0]);
    let nocked = pick(raw("variable.lex_pull > 0.02"), 1.0, 0.0);
    arm.moves("lexArmaFlecha", |b| _ = b.moves(&pull * s.draw, "", "").scales(nocked.clone()));
    // La fuerza que coge la flecha: crece con lo que tensas, late cuando está a tope y, al
    // soltar, sale por delante y se deshace.
    arm.bone("lexArmaCarga", ROOT, [s.tip[0] - 12.0, NOCK, 0.0]);
    let full = pick(raw("variable.lex_pull > 0.98"), sin(life() * 900.0) * 0.12, 0.0);
    let shot = raw("variable.lex_loose < 0.18");
    let grown = pick(shot.clone(), 1.3 - var("loose") * 7.0, clamp((var("pull") - 0.12) * 1.14, 0.0, 1.0) + full);
    // Si ya no apuntas, se queda donde estaba.
    let ahead = pick(shot, var("loose") * var("aim") * -80.0, var("bow_p") * s.draw);
    arm.moves("lexArmaCarga", |b| _ = b.moves(ahead.clone(), "", "").scales(pick(raw(&format!("({grown}) > 0.02")), grown.clone(), 0.0)));
}

/// Algo que cuelga de `at` y se mece: el mango queda tumbado, así que cae hacia el filo.
fn dangling(arm: &mut Arm, name: &str, parent: &str, at: V3, sway: f32, from: f32) {
    arm.bone(name, parent, at);
    arm.moves(name, |b| _ = b.rotates(sin(life() * 130.0 + from) * (sway * 0.6), "", sin(life() * 97.0 + from * 1.7) * sway - swinging() * 26.0));
}

/// Luz por encima de las dos caras de la pieza, sin quitar nada de lo que hay debajo: un
/// reflejo que pasa, unas runas, unas venas. `z`, a qué altura; `f` recibe el punto y el
/// momento.
fn sheen(arm: &mut Arm, bone: &str, [low, high]: [P2; 2], z: f32, f: impl Fn(P2, f32) -> Rgba + Send + Sync + 'static) {
    let paint = brush(move |s| f([s.at[0], s.at[1]], s.time));
    arm.of(true, bone).cube([low[0], low[1], -z], [high[0] - low[0], high[1] - low[1], z * 2.0], &paint).only(&[Face::North, Face::South]);
}

/// Una moneda de cara: medio grueso `half`.
fn coin(at: V3, r: f32, half: f32, coat: impl Fn(&Dot) -> Rgba + Send + Sync + 'static) -> Shape {
    lens(at, [r, r], half, coat)
}
/// Lo mismo, ovalada: un ojo.
fn lens(at: V3, r: P2, half: f32, coat: impl Fn(&Dot) -> Rgba + Send + Sync + 'static) -> Shape {
    let least = r[0].min(r[1]);
    Shape::new(
        [-r[0], -r[1], -half],
        [r[0], r[1], half],
        move |v| {
            let l = (v[0] / r[0]).hypot(v[1] / r[1]);
            Hit { on: l < 1.0 && v[2].abs() <= half, far: (1.0 - l) * least, t: l, d: v[1].atan2(v[0]) / std::f32::consts::TAU }
        },
        coat,
    )
    .at(at)
}
/// Una luna: el círculo de radio `r[0]` menos el de radio `r[1]`, que está `up` más arriba.
/// Abre hacia arriba.
fn crescent(at: V3, r: P2, up: f32, half: impl Fn(f32) -> f32 + Send + Sync + 'static, coat: impl Fn(&Dot) -> Rgba + Send + Sync + 'static) -> Shape {
    Shape::new(
        [-r[0], -r[0], -3.0],
        [r[0], r[0], 3.0],
        move |v| {
            let (out, inside) = (r[0] - v[0].hypot(v[1]), v[0].hypot(v[1] - up) - r[1]);
            let far = out.min(inside);
            // El borde de fuera va primero: es el que lleva la luz.
            Hit { on: far > 0.0 && v[2].abs() <= half(far), far, t: if out < inside { 0.25 } else { 0.75 }, d: v[1].atan2(v[0]) / std::f32::consts::TAU }
        },
        coat,
    )
    .at(at)
}
/// Una estrella de `n` puntas, entre dos radios, con una punta hacia arriba.
fn star(at: V3, n: usize, [out, inner]: P2, half: f32, coat: impl Fn(&Dot) -> Rgba + Send + Sync + 'static) -> Shape {
    let line = (0..n * 2)
        .map(|i| {
            let (s, c) = (i as f32 * std::f32::consts::PI / n as f32).sin_cos();
            let r = if i % 2 == 0 { out } else { inner };
            [s * r, c * r]
        })
        .collect();
    flat(line, even(half), coat).at(at)
}
/// Un disco de cara a donde va la flecha.
fn target(at: V3, [near, away]: P2, half: f32, coat: impl Fn(&Dot) -> Rgba + Send + Sync + 'static) -> Shape {
    Shape::new(
        [-half, -away, -away],
        [half, away, away],
        move |v| {
            let r = v[1].hypot(v[2]);
            let far = (away - r).min(r - near);
            Hit { on: far > 0.0 && v[0].abs() <= half, far, t: (r - near) / (away - near), d: v[2].atan2(v[1]) / std::f32::consts::TAU }
        },
        coat,
    )
    .at(at)
}
/// Un aro plano alrededor de `at`, entre dos radios, tumbado `tilt` grados hacia ti y girado
/// `roll`.
fn orbit(at: V3, [near, away]: P2, half: f32, tilt: f32, roll: f32, coat: impl Fn(&Dot) -> Rgba + Send + Sync + 'static) -> Shape {
    let (s, c) = tilt.to_radians().sin_cos();
    Shape::new(
        [-away; 3],
        [away; 3],
        move |v| {
            let (y, z) = (v[1] * c + v[2] * s, v[2] * c - v[1] * s);
            let r = v[0].hypot(z);
            let far = (away - r).min(r - near);
            Hit { on: far > 0.0 && y.abs() <= half, far, t: (r - near) / (away - near), d: z.atan2(v[0]) / std::f32::consts::TAU }
        },
        coat,
    )
    .set(at, roll)
}

/// El palo de una flecha de `long` unidades, con el culatín en `x` y la punta hacia −x.
fn shaft(arm: &mut Arm, x: f32, long: f32, wood: Ramp) {
    let paint = brush(move |s| wood.at(0.5 + if s.uv()[1] < 0.5 { 0.16 } else { -0.12 } + (chance(s.x / 2, s.y, 61) - 0.5) * 0.24));
    arm.of(false, "lexArmaFlecha").cube([x - long, NOCK - 0.4, -0.4], [long, 0.8, 0.8], &paint);
}

/// Un color plano.
fn flat_color(c: u32) -> impl Fn(&Dot) -> crate::model::Rgba + Send + Sync + 'static {
    move |_| rgb(c)
}
/// Los dos lados.
const SIDES: [f32; 2] = [1.0, -1.0];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::Pose;

    /// De un vistazo se sabe de qué es cada una: lo forjado se ve, y entre dos materiales
    /// cambia mucho de color. Las de luz tienen cada una la suya.
    #[test]
    fn materials_are_told_apart() {
        let far = |a: Rgba, b: Rgba| (0..3).map(|i| (f32::from(a[i]) - f32::from(b[i])).powi(2)).sum::<f32>().sqrt();
        let mut wrong = Vec::new();
        for d in SETS.iter().flatten().filter(|d| d.tool != Tool::Bow) {
            if d.lamp == Lamp::Tier {
                continue;
            }
            let sheet = d.parts().metal.paint(DENSITY, TIERS.len());
            let px = |t: usize, i: usize| sheet.frames[t].px[i];
            let all = (0..sheet.frames[0].px.len()).filter(|i| px(0, *i)[3] > 0).collect::<Vec<_>>();
            // Lo que depende del material: ni el mango ni los adornos.
            let own: Vec<usize> = all.iter().copied().filter(|i| (1..TIERS.len()).any(|t| far(px(0, *i), px(t, *i)) > 30.0)).collect();
            let share = own.len() as f32 / all.len() as f32;
            if share < 0.16 {
                wrong.push(format!("{}: de lo forjado solo se ve el {:.0} %", d.id, share * 100.0));
            }
            for a in 0..TIERS.len() {
                for b in 0..a {
                    let mean = own.iter().map(|i| far(px(a, *i), px(b, *i))).sum::<f32>() / own.len().max(1) as f32;
                    if mean < 45.0 {
                        wrong.push(format!("{}: {} y {} se parecen, {mean:.0}", d.id, TIERS[a].name, TIERS[b].name));
                    }
                }
            }
        }
        for a in 0..TIERS.len() {
            for b in 0..a {
                let near = far(rgb(TIERS[a].lamp[1]), rgb(TIERS[b].lamp[1]));
                if near < 60.0 {
                    wrong.push(format!("las luces de {} y {} se parecen: {near:.0}", TIERS[a].name, TIERS[b].name));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// En la otra mano, cada punto del arma está justo enfrente.
    #[test]
    fn the_other_hand_is_a_mirror() {
        for tool in Tool::ALL {
            let d = Display::of(tool);
            let there = |(at, turn): (V3, V3), p: V3| {
                // Al dibujar, la izquierda y la derecha se cambian.
                let [x, y, z] = Pose::turned(turn).at([-p[0], p[1], p[2]]);
                [at[0] - x, at[1] + y, at[2] + z]
            };
            for p in [[0.0, 10.0, 0.0], [-4.0, 6.0, 0.0], [2.0, -8.0, 0.5]] {
                let (right, left) = (there(grip(&d), p), there(grip_left(&d), [p[0], p[1], -p[2]]));
                for (a, b) in right.into_iter().zip([-left[0], left[1], left[2]]) {
                    assert!((a - b).abs() < 1e-3, "{tool:?}: {right:?} {left:?}");
                }
            }
        }
    }
}
