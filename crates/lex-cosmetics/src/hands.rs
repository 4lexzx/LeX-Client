//! Lo de las manos: sobre todo efectos, con la mano de tu skin a la vista. Fuego
//! que te sube por el brazo, rayos, agua, sombras, cosas que giran alrededor del
//! puño… y unas pocas que sí se ponen. Todo cuelga de los brazos, así que va con
//! ellos al andar y al pegar, pero lo que arde o flota sigue derecho aunque el brazo
//! se balancee. Cada cosa tiene su movimiento tranquilo y lo suyo cada cierto
//! tiempo, con un reloj aparte del de la cabeza y el del cuerpo.

use std::f32::consts::TAU;

use crate::craft::{jagged, near};
use crate::forge::*;
use crate::formula::*;
use crate::heads::{EMBER, INK, OLDGOLD, PALE, burst, glint, sparks, wave_ring};
use crate::model::{Bone, Face, Model, Paint, Rgba, Spot, V3};
use crate::paint::*;
use crate::rite::*;

mod anime;
mod flames;
mod forces;
mod legends;
mod rings;
mod shell;
mod spells;
mod strange;
mod worn;

/// Píxeles por unidad: el grano de las mascotas, y otro más fino para la luz.
const GRAIN: f32 = 4.0;
const FINE: f32 = 6.0;
/// La izquierda y la derecha: hacia dónde queda fuera, y su letra.
const SIDES: [(f32, &str); 2] = [(1.0, "I"), (-1.0, "D")];
/// El reloj de las manos.
const C: Clock = HANDS;
const UP: V3 = [0.0, 1.0, 0.0];
const BACK: V3 = [0.0, 0.0, 1.0];
const WALLS: [Face; 4] = [Face::North, Face::South, Face::East, Face::West];
/// El centro del brazo, contado desde el del cuerpo.
const ARM: f32 = 6.0;

/// Con su reloj en marcha y dos huesos por mano: `lexMano`, para lo que va puesto
/// (con brazos finos se estrecha hacia el cuerpo), y `lexAire`, para lo que va
/// alrededor (se arrima sin deformarse).
fn base(id: &str, lasts: f32) -> Model {
    let mut m = Model::new();
    m.before = C.each_frame(id, lasts);
    let slim = || raw("variable.lex_slim ?? 0");
    for (k, side) in SIDES {
        let arm = if k > 0.0 { "leftArm" } else { "rightArm" };
        m.bone(&format!("lexMano{side}"), arm, [k * 4.0, 12.0, 0.0]).motion.scale[0] = (1.0 - slim() * 0.21).into();
        m.bone(&format!("lexAire{side}"), arm, [k * ARM, 13.0, 0.0]).moves(slim() * (-0.5 * k), "", "");
    }
    m
}
/// Un hueso con el puño como centro que no se balancea con el brazo.
fn calm(m: &mut Model, k: f32, side: &str) -> String {
    let name = format!("lexLlano{side}");
    m.bone(&name, &format!("lexAire{side}"), spot(k, 0.0, 13.0, 0.0)).rotates(level(k), "", "");
    name
}
fn own(i: usize) -> M {
    C.own(i)
}
/// Un sitio de la mano `k`: cuánto hacia fuera del centro del brazo, a qué altura
/// y cuánto hacia atrás.
fn spot(k: f32, out: f32, y: f32, z: f32) -> V3 {
    [k * (ARM + out), y, z]
}
/// Hacia fuera desde el eje del brazo.
fn outward(k: f32, p: V3) -> V3 {
    unit([p[0] - k * ARM, 0.0, p[2]])
}
/// Una caja alrededor del brazo, centrada a la altura `y`.
fn cuff(b: &mut Bone, k: f32, y: f32, tall: f32, wide: f32, paint: &Paint) {
    b.block(spot(k, 0.0, y, 0.0), [wide, tall, wide], paint);
}
/// Lo recorrido alrededor del brazo en una caja de `wide` de lado: el dibujo pasa
/// de una cara a otra sin saltos.
fn round(s: &Spot, k: f32, wide: f32) -> f32 {
    let (x, z, h) = (s.at[0] - k * ARM, s.at[2], wide / 2.0);
    match s.face {
        Face::North => x + h,
        Face::East => z + h + wide,
        Face::South => h - x + wide * 2.0,
        _ => h - z + wide * 3.0,
    }
}
/// Una mancha que hierve y se repite sin salto cuando el dibujo vuelve a empezar.
fn boil(time: f32, f: impl Fn(f32) -> f32) -> f32 {
    f(time) * (1.0 - time) + f(time - 1.0) * time
}

/// Un dibujo plano que se ve igual por los dos lados, sin canto: para lo que es
/// solo luz. `half`: medio ancho y media altura; `thick`, lo que separa sus caras.
pub(crate) fn sheet(b: &mut Bone, at: V3, turn: V3, half: [f32; 2], thick: f32, f: impl Fn([f32; 2], f32) -> Rgba + Send + Sync + 'static) {
    let paint = brush(move |s| f([s.at[0] - at[0], s.at[1] - at[1]], s.time));
    b.block(at, [half[0] * 2.0, half[1] * 2.0, thick], &paint).only(&[Face::North, Face::South]).spun(at, turn);
}
/// Un eslabón de `a` a `b`. `front`: hacia dónde mira de frente; `flat`, si es de
/// los que se ven enteros o de los que van de canto.
fn link(bone: &mut Bone, a: V3, b: V3, front: V3, flat: bool, wide: f32, ink: impl Fn(f32) -> Rgba + Send + Sync + 'static) {
    let (l, d) = (long(minus(b, a)), unit(minus(b, a)));
    let side = if flat { front } else { cross(d, front) };
    cutout(bone, a, aim(d, side), [[-wide / 2.0, 0.0], [wide / 2.0, l]], 0.0, wide * 0.3, GRAIN, move |[x, y], _| {
        let (dx, dy) = (wide / 2.0 - x.abs(), y.min(l - y));
        if dx > 0.27 && dy > 0.27 { CLEAR } else { ink(0.5 + if x < 0.0 { 0.24 } else { -0.05 } + if y > l - 0.3 { 0.12 } else { 0.0 }) }
    });
}
/// El mismo eslabón encendido: solo sus dos caras, un pelo por fuera del frío.
fn hot_link(bone: &mut Bone, a: V3, b: V3, front: V3, flat: bool, wide: f32) {
    let (l, d) = (long(minus(b, a)), unit(minus(b, a)));
    let side = if flat { front } else { cross(d, front) };
    sheet(bone, between(a, b, 0.5), aim(d, side), [wide / 2.0, l / 2.0], wide * 0.3 + 0.1, move |[x, y], _| {
        let (dx, dy) = (wide / 2.0 - x.abs(), l / 2.0 - y.abs());
        if dx > 0.33 && dy > 0.33 { CLEAR } else { EMBER.glow(0.62 + if x < 0.0 { 0.26 } else { 0.0 } + if y > l / 2.0 - 0.3 { 0.1 } else { 0.0 }) }
    });
}
/// Una vuelta (o las que sean) alrededor del brazo, pegada a él: `turns` vueltas
/// de `low` a `high`, empezando a `from` vueltas de la parte de fuera.
fn coil(k: f32, half: f32, [low, high]: [f32; 2], from: f32, turns: f32, n: usize) -> Vec<V3> {
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let (s, c) = ((from + t * turns) * TAU).sin_cos();
            // Entre un círculo y un cuadrado: así ni flota ni se mete en el brazo.
            let far = half / c.abs().max(s.abs()).powf(0.72);
            spot(k, c * far, low + (high - low) * t, s * far)
        })
        .collect()
}
/// Lo mismo en redondo, para lo que da vueltas: gira sin rozar las esquinas.
fn helix(k: f32, far: impl Fn(f32) -> f32, [low, high]: [f32; 2], from: f32, turns: f32, n: usize) -> Vec<V3> {
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let (s, c) = ((from + t * turns) * TAU).sin_cos();
            spot(k, c * far(t), low + (high - low) * t, s * far(t))
        })
        .collect()
}
/// Algo largo enrollado al brazo, un tramo por trozo de `line`: el lomo (la cara
/// de atrás) mira siempre hacia fuera. En `v`, 1 es arriba.
fn wound(b: &mut Bone, k: f32, line: &[V3], size: impl Fn(f32) -> [f32; 2], f: impl Fn(&Along) -> Rgba + Clone + Send + Sync + 'static) {
    let each: Vec<f32> = line.windows(2).map(|w| long(minus(w[1], w[0]))).collect();
    let (total, mut from) = (each.iter().sum::<f32>(), 0.0);
    for (w, l) in line.windows(2).zip(&each) {
        let (g, start, t) = (f.clone(), from, (from + l / 2.0) / total);
        limb(b, w, outward(k, between(w[0], w[1], 0.5)), |_| size(t), move |a| g(&Along { t: ((start + a.d) / total).clamp(0.0, 1.0), d: start + a.d, v: a.v * k, ..*a }));
        if size(t)[1] < 0.2 {
            // Una cinta de luz no tiene canto.
            b.only(&[Face::North, Face::South]);
        }
        from += l;
    }
}

/// Llamas pegadas a la piel, de `low` hacia arriba, con huecos por los que se ve la
/// mano.
fn licking(b: &mut Bone, k: f32, low: f32, tall: f32, wide: f32, r: Ramp, seed: u32) {
    let paint = brush(move |s| {
        let (u, h) = (round(s, k, wide), s.at[1] - low);
        let up = h / tall;
        let lick = boil(s.time, |t| cloud(u * 0.95, h * 0.6 - t * 4.0, seed));
        let hole = boil(s.time, |t| cloud(u * 0.75 + 9.0, h * 0.45 - t * 3.0, seed ^ 5));
        let edge = 0.22 + lick * 0.82;
        // Por abajo también es desigual: nada de una raya recta sobre los nudillos.
        let foot = (cloud(u * 1.1 + 4.0, 2.0, seed ^ 9) - 0.24) * 3.0;
        if up > edge || h < foot || hole > 0.5 + (1.0 - up) * 0.08 { CLEAR } else { r.glow(0.95 - up / edge * 0.7 + (lick - 0.5) * 0.24 - if h - foot < 0.4 { 0.24 } else { 0.0 }) }
    });
    b.block(spot(k, 0.0, low + tall / 2.0, 0.0), [wide, tall, wide], &paint).only(&WALLS);
}
/// Lenguas de fuego en esos sitios de la mano (fuera, altura, atrás, ancho y alto),
/// que bailan cada una a lo suyo y se van hacia atrás al correr. `more`: lo que
/// crecen de más.
#[allow(clippy::too_many_arguments)]
fn blaze(m: &mut Model, name: &str, parent: &str, k: f32, list: &[[f32; 5]], r: Ramp, seed: u32, more: M) {
    for (i, [x, y, z, wide, tall]) in list.iter().copied().enumerate() {
        let (f, at) = (i as f32, spot(k, x, y, z));
        let b = m.bone(&format!("{name}{i}"), parent, at);
        b.rotates(min(pace(), 1.2) * -40.0 + sin(life() * (170.0 + f * 11.0) + f * 80.0 + k * 30.0) * 6.0 - hit() * 14.0, "", (6.0 + sin(life() * 150.0 + f * 110.0) * 6.0) * (if x.abs() > 1.0 { x.signum() * k } else { 0.3 * k }));
        b.scales(max(0.88 + sin(life() * (260.0 + f * 23.0) + f * 70.0) * 0.09 + &more + hit() * 0.4 - sea() * 0.35, 0.05));
        flame(b, at, wide, tall, r, seed + i as u32 + if k > 0.0 { 0 } else { 7 });
    }
}

/// Una bola de radio `r` hecha con seis bloques. `f` recibe el punto visto desde el
/// centro (de −1 a 1) y el momento.
pub(crate) fn ball(b: &mut Bone, at: V3, r: f32, f: impl Fn(V3, f32) -> Rgba + Send + Sync + 'static) {
    let paint = brush(move |s| f(times(minus(s.at, at), 1.0 / r), s.time));
    let (a, m, z) = (r * 2.0, r * 1.62, r * 1.12);
    for size in [[a, z, z], [z, a, z], [z, z, a], [m, m, z], [m, z, m], [z, m, m]] {
        b.block(at, size, &paint);
    }
}
/// Lo mismo, por dentro oscura y cruzada por venas de luz que hierven.
pub(crate) fn plasma(b: &mut Bone, at: V3, r: f32, ramp: Ramp, seed: u32) {
    ball(b, at, r, move |[x, y, z], time| {
        let n = |o: f32, t: f32| cloud(x * 1.5 + z * 0.9 + o + t * 1.6, y * 1.7 - z * 0.7 + o * 1.3 - t * 1.2, seed);
        let vein = boil(time, |t| (n(0.0, t) - n(7.3, t)).abs());
        ramp.glow(if vein < 0.045 { 1.0 } else if vein < 0.1 { 0.78 } else if vein < 0.17 { 0.56 } else if vein < 0.26 { 0.4 } else { 0.2 })
    });
}
/// Esquirlas: en qué trozo de piedra cae un punto (de 0 a 1) y lo que le falta para
/// el borde.
fn shards(u: f32, v: f32, seed: u32) -> [f32; 2] {
    let (iu, iv) = (u.floor() as i32, v.floor() as i32);
    let (mut best, mut next, mut who) = (9.0f32, 9.0f32, 0.0);
    for (i, j) in (-1..=1).flat_map(|i| (-1..=1).map(move |j| (iu + i, iv + j))) {
        let d = (i as f32 + chance(i, j, seed) - u).hypot(j as f32 + chance(i, j, seed ^ 7) - v);
        if d < best {
            (next, best, who) = (best, d, chance(i, j, seed ^ 13));
        } else {
            next = next.min(d);
        }
    }
    [who, next - best]
}
/// Da vueltas alrededor de la mano sin meterse en el cuerpo: `a`, por dónde va (en
/// grados); `far`, hasta dónde llega a lo ancho y a lo hondo.
fn orbit<'a>(b: &'a mut Bone, k: f32, a: &M, far: [f32; 2], up: M) -> &'a mut Bone {
    b.moves(cos(a) * (far[0] * k), up, sin(a) * far[1])
}
/// Calambres por la piel: rayitos que reptan alrededor del brazo. Cada uno dura
/// unos dibujos y sale otro.
#[allow(clippy::too_many_arguments)]
fn crawl(b: &mut Bone, k: f32, low: f32, tall: f32, wide: f32, r: Ramp, seed: u32, n: u32) {
    let around = wide * 4.0;
    let all: Vec<Vec<Vec<[f32; 2]>>> = (0..8u32)
        .map(|t| {
            (0..n)
                .filter(|i| (t + 8 - i * 8 / n) % 8 < 4)
                .map(|i| {
                    let c = |j: i32| chance(j, i as i32, seed);
                    let from = [c(0) * around, low + tall * c(1) * 0.42];
                    let to = [from[0] + (c(2) - 0.5) * wide * 2.4, from[1] + tall * (0.3 + c(3) * 0.28)];
                    jagged(from, to, 0.3, 3, seed + i * 31 + t * 7)
                })
                .collect()
        })
        .collect();
    let paint = brush(move |s| {
        let (u, y) = (round(s, k, wide), s.at[1]);
        let d = all[((s.time * 8.0) as usize).min(7)].iter().flat_map(|l| [0.0, -around, around].map(|o| near(l, [u + o, y]).0)).fold(9.0, f32::min);
        if d < 0.1 { r.glow(1.0) } else if d < 0.26 { r.glow(0.56) } else { CLEAR }
    });
    b.block(spot(k, 0.0, low + tall / 2.0, 0.0), [wide, tall, wide], &paint).only(&WALLS);
}
/// Una lámina de `wide` de lado con rayos que salen del centro hacia fuera; `axis`
/// es su eje a lo ancho.
pub(crate) fn arcs(b: &mut Bone, center: V3, wide: f32, axis: usize, seed: u32, n: u32, r: Ramp) {
    let all: Vec<Vec<Vec<[f32; 2]>>> = (0..8u32)
        .map(|t| {
            (0..n)
                .filter(|i| (t + 8 - i * 8 / n) % 8 < 3)
                .map(|i| {
                    let c = |j: i32| chance(j, i as i32, seed ^ 31);
                    let (s, q) = ((i as f32 / n as f32 + c(0) * 0.16) * TAU).sin_cos();
                    let far = wide * (0.33 + c(1) * 0.15);
                    jagged([q * wide * 0.12, s * wide * 0.12], [q * far, s * far], 0.3, 3, seed + t * 17 + i)
                })
                .collect()
        })
        .collect();
    let paint = brush(move |s| {
        let p = [s.at[axis] - center[axis], s.at[1] - center[1]];
        let d = all[((s.time * 8.0) as usize).min(7)].iter().map(|l| near(l, p)).map(|(d, t)| d + t * 0.07).fold(9.0, f32::min);
        if d < 0.13 { r.glow(1.0) } else if d < 0.32 { r.glow(0.56) } else { CLEAR }
    });
    let (size, faces) = if axis == 0 { ([wide, wide, 0.04], [Face::North, Face::South]) } else { ([0.04, wide, wide], [Face::East, Face::West]) };
    b.block(center, size, &paint).only(&faces);
}

macro_rules! hand {
    ($id:literal, $name:literal, $frames:literal, $density:expr, $make:expr) => {
        Thing { id: $id, name: $name, model: $make, frames: $frames, fps: if $frames > 12 { 14.0 } else { 11.0 }, density: $density }
    };
}

pub static ALL: [Thing; 38] = [
    hand!("hand-fire", "Manos de fuego", 8, GRAIN, flames::fire),
    hand!("hand-bolt", "Rayos", 8, FINE, forces::bolt),
    hand!("hand-runes", "Magia arcana", 1, 8.0, spells::runes),
    hand!("hand-gems", "Guantelete de las gemas", 1, 8.0, worn::gauntlet),
    hand!("hand-tenrings", "Diez anillos", 8, FINE, rings::ten),
    hand!("hand-chain", "Cadena infernal", 8, GRAIN, flames::chain),
    hand!("hand-dragon", "Dragón chino", 8, GRAIN, spells::dragon),
    hand!("hand-energy", "Esfera de energía", 8, FINE, forces::energy),
    hand!("hand-duality", "Azul y rojo", 8, FINE, legends::duality),
    hand!("hand-aura", "Aura de guerrero", 8, FINE, legends::aura),
    hand!("hand-obsidian", "Brazo de obsidiana", 8, FINE, legends::obsidian),
    hand!("hand-ring", "Anillo de voluntad", 8, GRAIN, legends::ring),
    hand!("hand-chaos", "Magia del caos", 8, FINE, legends::chaos),
    hand!("hand-shadow", "Llama maldita", 8, GRAIN, flames::cursed),
    hand!("hand-soulfire", "Espiral de fuego azul", 8, FINE, flames::spiral),
    hand!("hand-shuriken", "Shuriken gigante", 1, GRAIN, spells::shuriken),
    hand!("hand-claw", "Zarpa fantasma", 8, FINE, spells::claw),
    hand!("hand-symbiote", "Simbionte", 1, GRAIN, strange::symbiote),
    hand!("hand-souls", "Almas en pena", 8, GRAIN, spells::souls),
    hand!("hand-ice", "Hielo eterno", 1, FINE, forces::ice),
    hand!("hand-water", "Agua viva", 8, FINE, forces::water),
    hand!("hand-magma", "Rocas de magma", 8, GRAIN, flames::magma),
    hand!("hand-galaxy", "Galaxia", 1, FINE, forces::galaxy),
    hand!("hand-cube", "Cubo cósmico", 8, FINE, forces::cube),
    hand!("hand-wind", "Torbellino", 1, FINE, forces::wind),
    hand!("hand-blood", "Sangre", 8, GRAIN, strange::blood),
    hand!("hand-toxic", "Veneno", 8, GRAIN, strange::toxic),
    hand!("hand-web", "Araña y telaraña", 1, FINE, strange::web),
    hand!("hand-code", "Código", 8, FINE, strange::code),
    hand!("hand-rgb", "Ecualizador RGB", 24, GRAIN, strange::equalizer),
    hand!("hand-leaves", "Hojas de arce", 1, FINE, spells::leaves),
    hand!("hand-talisman", "Talismanes", 8, FINE, spells::talismans),
    hand!("hand-samurai", "Brazales de samurái", 1, GRAIN, worn::samurai),
    hand!("hand-ninja", "Vendas ninja", 1, GRAIN, worn::ninja),
    hand!("hand-claws", "Garras de acero", 1, 8.0, worn::claws),
    hand!("hand-automail", "Brazo de acero", 8, 8.0, anime::automail),
    hand!("hand-duel", "Disco de duelo", 1, 8.0, anime::duel),
    hand!("hand-curse", "Marcas malditas", 1, 8.0, anime::curse),
];
