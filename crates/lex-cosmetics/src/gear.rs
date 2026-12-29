//! Lo del cuerpo: armas a la espalda, mochilas, colas, patas, cadenas y
//! hombreras. Todo va por fuera de la armadura, deja sitio a la capa (con ella
//! puesta se recuesta encima, se aparta o pasa a la cadera) y no choca con las alas.

use crate::forge::*;
use crate::formula::*;
use crate::heads::{EMBER, HIDE, INK, OLDGOLD, PALE, burst, glint, sparks, wave_ring};
use crate::model::{Bone, Face, Model, Rgba, V3};
use crate::paint::*;
use crate::rite::*;

mod blades;
mod iron;
mod packs;
mod tails;

/// Píxeles por unidad: el grano de las mascotas.
const GRAIN: f32 = 4.0;
const SIDES: [(f32, &str); 2] = [(1.0, "I"), (-1.0, "D")];
/// El reloj del cuerpo.
const C: Clock = BODY;
const UP: V3 = [0.0, 1.0, 0.0];
const BACK: V3 = [0.0, 0.0, 1.0];

/// Con su reloj en marcha y el hueso del que cuelga todo.
fn base(id: &str, lasts: f32) -> Model {
    let mut m = Model::new();
    m.before = C.each_frame(id, lasts);
    m.bone("lexCuerpo", "body", [0.0, 24.0, 0.0]);
    m
}
fn own(i: usize) -> M {
    C.own(i)
}
/// Una cosa si llevas capa, y otra si no.
fn caped(yes: impl Into<M>, no: impl Into<M>) -> M {
    pick(raw("(variable.lex_i0 ?? 0) > 0"), yes, no)
}
/// Lo mismo, con las alas.
fn winged(yes: impl Into<M>, no: impl Into<M>) -> M {
    pick(raw("(variable.lex_i1 ?? 0) > 0"), yes, no)
}

/// 1 con capa o con alas: lo largo deja entonces la espalda libre y pasa a la
/// cadera.
fn laden() -> M {
    pick(raw("(variable.lex_i0 ?? 0) + (variable.lex_i1 ?? 0) > 0"), 1.0, 0.0)
}

/// El hueso `lexColgada`, para lo que cuelga de la espalda: da botes contigo y,
/// si `leans`, con capa se recuesta encima de ella. `turn` y `shift`, lo que gira
/// y se corre de más.
fn slung(m: &mut Model, center: V3, leans: bool, turn: M, shift: [M; 3]) {
    let b = m.bone("lexEspalda", "lexCuerpo", [0.0, 24.0, 2.6]);
    let lean = if leans { caped(clamp(raw("variable.lex_c2 ?? 5.5"), 4.5, 9.0), 0.0) } else { M::N(0.0) };
    b.rotates(lean + thump(0) * 2.4 + kick(1) * 2.0 + sin(life() * 70.0) * 0.5, "", "");
    b.moves("", clamp(var("f"), 0.0, 14.0) * air() * 0.06 - thump(0) * 0.25 + step(0.0) * go() * 0.14, "");
    let b = m.bone("lexColgada", "lexEspalda", center);
    b.rotates("", "", turn + trail(2) * 0.22 + step(0.0) * go() * 1.3 + sin(life() * 53.0) * 0.6);
    let [x, y, z] = shift;
    b.moves(x, y, z);
}
/// El giro que lleva dos direcciones, perpendiculares entre sí, a otras dos.
fn swing(from: [V3; 2], to: [V3; 2]) -> V3 {
    let (a, b) = ([from[0], from[1], cross(from[0], from[1])], [to[0], to[1], cross(to[0], to[1])]);
    let turned = |v: V3| (0..3).fold([0.0; 3], |sum, i| plus(sum, times(b[i], dot(a[i], v))));
    aim(turned(UP), turned(BACK))
}
/// Dónde queda la boca de una vaina en la cadera del lado `k`, y hacia dónde
/// mira la empuñadura: adelante, y la punta atrás, abajo y hacia fuera.
fn hip(k: f32) -> [V3; 2] {
    [[k * 5.9, 10.5, -2.0], unit([k * -0.22, 0.24, -0.95])]
}
/// Lo que se inclina en la cadera según la postura: agachado sigue igual respecto
/// al suelo, y nadando va pegado a la pierna.
fn hang_down() -> M {
    sea() * -68.0 - low() * 26.0
}
/// El hueso `name`, que lleva a la cadera del lado `k` lo que en la espalda tiene
/// la boca en `mouth` y apunta hacia `out`. `much`: 1 en la cadera, 0 a la
/// espalda; por el camino se abre hacia fuera, para no cruzarte. Cuelga de otro,
/// `nameGira`, que lo inclina según la postura.
fn at_hip(m: &mut Model, name: &str, parent: &str, k: f32, mouth: V3, out: V3, much: M) {
    let [place, ahead] = hip(k);
    let side = unit(minus([k, 0.0, 0.0], times(ahead, ahead[0] * k)));
    let [x, y, z] = swing([out, BACK], [ahead, side]);
    let far = minus(place, mouth);
    let wide = &much * (1.0 - &much) * (k * 34.0);
    let turning = format!("{name}Gira");
    m.bone(&turning, parent, place).rotates(&much * hang_down(), "", "");
    let b = m.bone(name, &turning, mouth);
    b.moves(&much * far[0] + wide, &much * far[1], &much * far[2]);
    b.rotates(&much * (x + thump(0) * 7.0 - kick(1) * 6.0), &much * (y + step(k * 40.0) * go() * 3.0), &much * z);
}
/// Dónde acaba un punto que en la espalda está en `p`.
fn hipped(k: f32, mouth: V3, out: V3, p: V3) -> V3 {
    let [place, ahead] = hip(k);
    let side = unit(minus([k, 0.0, 0.0], times(ahead, ahead[0] * k)));
    let (a, b) = ([out, BACK, cross(out, BACK)], [ahead, side, cross(ahead, side)]);
    let v = minus(p, mouth);
    (0..3).fold(place, |sum, i| plus(sum, times(b[i], dot(a[i], v))))
}

/// Una correa que cruza el pecho desde el hombro `k`, bajo la armadura.
fn baldric(m: &mut Model, k: f32, r: Ramp, shows: M) {
    let hide = brush(move |s| {
        let stitch = (s.x == 0 || s.x == s.w - 1) && s.y % 3 != 0;
        r.at(0.4 + daylight(s.face) + if stitch { 0.3 } else { 0.0 } + (chance(s.x, s.y, 3) - 0.5) * 0.12)
    });
    let b = m.bone(if k > 0.0 { "lexCorreaI" } else { "lexCorreaD" }, "lexCuerpo", [0.0, 19.0, 0.0]);
    b.scales(shows);
    let z = if k > 0.0 { -2.5 } else { -2.62 };
    beam(b, [k * 3.3, 24.2, z], [k * -4.2, 13.4, z], BACK, [1.5, 0.45], 0.0, &hide);
    b.cube([k * 3.3 - 0.75, 24.05, -2.6], [1.5, 0.5, 5.4], &hide);
    b.block([k * -4.35, 13.6, 0.0], [0.45, 1.5, 5.2], &hide);
    // La hebilla.
    b.block([k * 0.9, 20.75, z - 0.3], [1.9, 1.5, 0.35], &plate_metal(OLDGOLD, 0.55, 3)).spun([k * 0.9, 20.75, z - 0.3], [0.0, 0.0, k * 35.0]);
}
/// El cinto del que cuelga lo que va en la cadera, con una trabilla a cada lado
/// de `sides`.
fn girdle(m: &mut Model, r: Ramp, sides: &[f32], shows: M) {
    let cloth = brush(move |s| {
        let fold = s.face.side() && s.h > 4 && (s.y == 2 || s.y == s.h - 3);
        let edge = if s.y == 0 { 0.2 } else if s.y == s.h - 1 { -0.14 } else { 0.0 };
        r.at(0.44 + daylight(s.face) + if fold { -0.22 } else { edge } + (chance(s.x / 2, s.y, 3) - 0.5) * 0.12)
    });
    let b = m.bone("lexCinto", "lexCuerpo", [0.0, 12.8, 0.0]);
    b.scales(shows);
    b.cube([-4.5, 11.8, -2.55], [9.0, 1.9, 5.1], &cloth);
    for k in sides {
        let [place, ahead] = hip(*k);
        // Abraza la vaina un poco por detrás de la boca.
        let at = plus(place, times(ahead, -1.9));
        beam(b, plus(at, times(ahead, -0.8)), plus(at, times(ahead, 0.8)), UP, [1.75, 2.35], 0.0, &cloth);
        beam(b, [k * 4.3, 12.7, at[2]], plus(at, [k * -0.4, 0.6, 0.0]), BACK, [0.6, 1.5], 0.1, &cloth);
    }
}
/// Un eslabón de `a` a `b`, visto de frente (`flat`) o de canto. `ink` da el
/// color de cada tono.
fn link(bone: &mut Bone, a: V3, b: V3, flat: bool, wide: f32, ink: impl Fn(f32) -> Rgba + Send + Sync + 'static) {
    let (l, d) = (long(minus(b, a)), unit(minus(b, a)));
    // De frente, el ancho cruza la cadena; de canto, va hacia fuera.
    let front = if d[2].abs() > 0.8 { UP } else { BACK };
    let side = if flat { front } else { cross(d, front) };
    cutout(bone, a, aim(d, side), [[-wide / 2.0, 0.0], [wide / 2.0, l]], 0.0, wide * 0.29, GRAIN, move |[x, y], _| {
        let (dx, dy) = (wide / 2.0 - x.abs(), y.min(l - y));
        if dx > 0.27 && dy > 0.27 { CLEAR } else { ink(0.5 + if x < 0.0 { 0.24 } else { -0.05 } + if y > l - 0.3 { 0.12 } else { 0.0 }) }
    });
}

macro_rules! gear {
    ($id:literal, $name:literal, $frames:literal, $make:expr) => {
        Thing { id: $id, name: $name, model: $make, frames: $frames, fps: if $frames > 12 { 14.0 } else { 10.0 }, density: GRAIN }
    };
}

pub static ALL: [Thing; 11] = [
    gear!("body-katana", "Katana", 1, blades::katana),
    gear!("body-swords", "Dos espadas", 1, blades::swords),
    gear!("body-scythe", "Guadaña", 1, blades::scythe),
    gear!("body-blackhole", "Mochila agujero negro", 1, packs::black_hole),
    gear!("body-jetpack", "Mochila propulsora", 8, packs::jetpack),
    gear!("body-spider", "Patas de araña", 1, tails::spider),
    gear!("body-demontail", "Cola de demonio", 1, tails::demon),
    gear!("body-dragontail", "Cola de dragón", 1, tails::dragon),
    gear!("body-skullbelt", "Cinturón de calaveras", 1, iron::belt),
    gear!("body-chains", "Cadenas", 1, iron::chains),
    gear!("body-spikes", "Hombreras con pinchos", 1, iron::pauldrons),
];
