//! Auras: lo que te rodea. Son piezas de verdad, con volumen, que cambian de
//! formación con lo que haces: de pie dan vueltas a tu alrededor, agachado se
//! recogen contigo, corriendo se van detrás como la cola de un cometa, al saltar
//! se abren de golpe y nadando se estiran a lo largo del cuerpo, pequeñas, para
//! no tapar nada. Y cada cierto tiempo, cada una hace lo suyo.
//!
//! Variables: `lex_m00`–`lex_m42` cuánto hay de cada cosa (0 quieto, 1 corriendo,
//! 2 en el aire, 3 agachado, 4 nadando; juntas suman 1) y con cuánto retraso (0
//! enseguida, 2 lo último); `lex_mt` segundos que lleva haciendo lo suyo (con
//! menos de 0, los que faltan), `lex_ml` cuánto dura, `lex_mp` por dónde va (0–1)
//! y `lex_ms` con cuánta fuerza; `lex_mb` el estallido al saltar, al caer o al
//! recibir un golpe (`lex_mh`); `lex_mx` y `lex_my` desde dónde mira la cámara
//! respecto al cuerpo; `lex_mk` agachado, de golpe, como el propio cuerpo; y
//! `lex_g0`–`lex_g11` las cuentas de cada una.

mod back;
mod beings;
mod forces;
mod glow;
mod light;
mod realms;
pub(crate) use realms::glyph;

use crate::dance::{arc, drift, rise};
use crate::formula::*;
use crate::model::{Bone, Face, Model, Paint, Spot, V3};
use crate::paint::*;

pub struct Aura {
    pub id: &'static str,
    pub name: &'static str,
    pub model: fn() -> Model,
    /// Píxeles por unidad.
    pub density: f32,
    pub frames: usize,
    pub fps: f32,
}
const fn aura(id: &'static str, name: &'static str, model: fn() -> Model, density: f32, frames: usize, fps: f32) -> Aura {
    Aura { id, name, model, density, frames, fps }
}

pub static ALL: [Aura; 25] = [
    aura("aura-skulls", "Calaveras", beings::skulls, 4.0, 8, 12.0),
    aura("aura-dragons", "Cuatro dragones", beings::dragons, 4.0, 1, 1.0),
    aura("aura-ember", "Fuego", forces::fire, 3.0, 8, 13.0),
    aura("aura-void", "Vacío", realms::void, 3.0, 8, 12.0),
    aura("aura-bolt", "Tormenta", forces::storm, 3.0, 8, 16.0),
    aura("aura-bats", "Murciélagos", beings::bats, 4.0, 1, 1.0),
    aura("aura-frost", "Ventisca", forces::frost, 3.0, 1, 1.0),
    aura("aura-shadow", "Sombras", forces::shadows, 3.0, 8, 8.0),
    aura("aura-blades", "Espadas espectrales", beings::blades, 4.0, 1, 1.0),
    aura("aura-rune", "Runas", realms::runes, 4.0, 8, 8.0),
    aura("aura-lava", "Anillo de lava", forces::lava, 3.0, 8, 9.0),
    aura("aura-blood", "Sangre", forces::blood, 3.0, 8, 9.0),
    aura("aura-galaxy", "Galaxia", realms::galaxy, 3.0, 8, 7.0),
    aura("aura-code", "Código", realms::code, 3.0, 16, 13.0),
    aura("aura-aurora", "Aurora boreal", glow::aurora, 3.0, 1, 1.0),
    aura("aura-unleashed", "Energía desatada", light::unleashed, 3.0, 8, 14.0),
    aura("aura-comets", "Cometas", light::comets, 3.0, 1, 1.0),
    aura("aura-tide", "Corriente de agua", light::tide, 3.0, 8, 10.0),
    aura("aura-honeycomb", "Escudo de panal", light::honeycomb, 4.0, 8, 7.0),
    aura("aura-blackflash", "Relámpago negro", light::blackflash, 3.0, 8, 15.0),
    aura("aura-ribbons", "Cintas de luz", back::ribbons, 3.0, 8, 9.0),
    aura("aura-ninetails", "Nueve colas", back::tails, 3.0, 8, 12.0),
    aura("aura-drums", "Tambores del trueno", back::drums, 4.0, 8, 15.0),
    aura("aura-speed", "Velocista", back::speed, 3.0, 8, 17.0),
    aura("aura-clock", "Reloj del tiempo", back::clock, 4.0, 1, 1.0),
];

// --- las cuentas de todas ---

/// Cuántas cuentas propias puede llevar cada una.
pub const OWN: usize = 12;

/// Se acerca a un valor sin pasarse.
fn follow(x: &str, goal: &str, speed: f32) -> String {
    format!("variable.lex_{x} = variable.lex_{x} + ({goal} - variable.lex_{x}) * math.min(variable.lex_dt * {speed:.1}, 1);")
}

/// Lo que valen al principio.
pub fn start() -> Vec<String> {
    let mut out: Vec<String> = ["mk", "mx", "my", "mh", "mb", "mp", "ms"].iter().map(|v| format!("variable.lex_{v} = 0;")).collect();
    for g in 0..3 {
        out.extend((0..5).map(|s| format!("variable.lex_m{s}{g} = {};", i32::from(s == 0))));
    }
    out.extend((0..OWN).map(|i| format!("variable.lex_g{i} = 0;")));
    out.push("variable.lex_mt = -3; variable.lex_ml = 4;".into());
    out
}

/// En cada fotograma, si llevas alguna.
pub fn each_frame() -> Vec<String> {
    let (dry, up) = ("(1 - variable.lex_n)", "(1 - variable.lex_s)");
    let goals = [
        format!("math.min(variable.lex_v, 1) * {dry} * {up} * (1 - variable.lex_a)"),
        format!("variable.lex_a * {dry} * {up}"),
        format!("variable.lex_s * {dry}"),
        "variable.lex_n".to_string(),
    ];
    let mut out = Vec::new();
    for (g, speed) in [14.0, 8.5, 5.5].into_iter().enumerate() {
        for (s, goal) in goals.iter().enumerate() {
            out.push(follow(&format!("m{}{g}", s + 1), &format!("({goal})"), speed));
        }
        out.push(format!("variable.lex_m0{g} = 1 - variable.lex_m1{g} - variable.lex_m2{g} - variable.lex_m3{g} - variable.lex_m4{g};"));
    }
    out.extend([
        "variable.lex_mk = (query.is_sneaking && !query.is_sleeping && !query.is_swimming) ? 1 : 0;".to_string(),
        // Hacia donde miras, que en F5 es también donde está la cámara: detrás o
        // delante, lo que es plano se ve igual.
        "variable.lex_mx = query.target_x_rotation;".to_string(),
        "variable.lex_my = query.target_y_rotation;".to_string(),
        "variable.lex_mh = variable.lex_hu > 8 ? 1 : variable.lex_mh * (1 - math.min(variable.lex_dt * 2.6, 1));".to_string(),
        follow("mb", "math.max(math.max(variable.lex_ja, variable.lex_la), variable.lex_mh)", 18.0),
        // Lo suyo: de pie cada diez segundos y en marcha cada quince. En el aire,
        // agachado o nadando, espera.
        "variable.lex_mt = variable.lex_mt + variable.lex_dt * (variable.lex_mt >= 0 ? 1 : (1 - variable.lex_m20 - variable.lex_m30 - variable.lex_m40) * (1 - variable.lex_m10 * 0.35));".to_string(),
        "variable.lex_mt = variable.lex_mt > variable.lex_ml ? -9 - math.mod(query.life_time * 1.3, 3) : variable.lex_mt;".to_string(),
        "variable.lex_mp = math.clamp(variable.lex_mt / variable.lex_ml, 0, 1);".to_string(),
        "variable.lex_ms = math.hermite_blend(math.clamp(variable.lex_mt * 2.6, 0, 1)) * math.hermite_blend(math.clamp((variable.lex_ml - variable.lex_mt) * 2.6, 0, 1));".to_string(),
    ]);
    out
}

// --- con qué se escriben ---

/// Un sitio: x hacia la izquierda del cuerpo, y hacia arriba y z hacia atrás.
type P = [M; 3];
macro_rules! p {
    ($x:expr, $y:expr, $z:expr $(,)?) => {
        [M::from($x), M::from($y), M::from($z)]
    };
}
use p;

/// La que lleva las piezas: con el cuerpo en todo, menos al agacharse, que se
/// queda derecha a tu alrededor.
fn around(lasts: f32, own: Vec<(usize, M)>) -> Model {
    let mut m = Model::new();
    m.before.push(format!("variable.lex_ml = {lasts:.1};"));
    m.before.extend(own.iter().map(|(i, sum)| format!("variable.lex_g{i} = {sum};")));
    let k = var("mk");
    m.bone("aura", "root", [0.0; 3]).rotates(&k * -28.0, "", "").moves("", &k * 2.65, &k * -7.65);
    m
}

fn own(i: usize) -> M {
    var(&format!("g{i}"))
}
/// Por dónde va lo suyo (0–1) y cuánto lo está haciendo.
fn go() -> M {
    var("mp")
}
fn now() -> M {
    var("ms")
}
fn burst() -> M {
    var("mb")
}
/// Deprisa al caer: de 0 a 1.
fn falling() -> M {
    clamp(var("f") * 0.09, 0.0, 1.0)
}

/// Cuánto hay de cada cosa, con el retraso de ese grupo.
fn share(s: usize, g: usize) -> M {
    var(&format!("m{s}{g}"))
}
/// Lo que toca según lo que haces: quieto, corriendo, en el aire, agachado y
/// nadando.
fn form(g: usize, v: [M; 5]) -> M {
    // Lo que más se repite se escribe una sola vez: las partes suman 1.
    let count = |x: f32| v.iter().filter(|m| matches!(m, M::N(y) if *y == x)).count();
    let common = v.iter().filter_map(|m| if let M::N(x) = m { Some(*x) } else { None }).max_by_key(|x| count(*x)).unwrap_or(0.0);
    let mut sum = M::N(common);
    for (s, v) in v.into_iter().enumerate() {
        sum = sum + share(s, g) * (v - common);
    }
    sum
}
fn by(g: usize, v: [f32; 5]) -> M {
    form(g, v.map(M::N))
}
fn spot(g: usize, v: [P; 5]) -> P {
    let [a, b, c, d, e] = v;
    let mut all = [a, b, c, d, e].map(|p| p.map(Some));
    std::array::from_fn(|k| form(g, std::array::from_fn(|s| all[s][k].take().unwrap_or(M::N(0.0)))))
}

/// En corro: a tantos grados, con ese radio y a esa altura.
fn ring(a: &M, r: impl Into<M>, y: impl Into<M>) -> P {
    let r = r.into();
    [cos(a) * &r, y.into(), sin(a) * &r]
}
/// Hacia dónde mira, como dirección en el suelo: al cambiar de una a otra gira
/// siempre por el lado corto.
fn face(g: usize, v: [[M; 2]; 5]) -> M {
    let mut all = v.map(|d| d.map(Some));
    let mut part = |k: usize| form(g, std::array::from_fn(|s| all[s][k].take().unwrap_or(M::N(0.0))));
    let (x, z) = (part(0), part(1));
    atan2(-x, -z)
}
fn outward(a: &M) -> [M; 2] {
    [cos(a), sin(a)]
}
fn along(a: &M, way: f32) -> [M; 2] {
    [sin(a) * -way, cos(a) * way]
}
fn ahead() -> [M; 2] {
    [M::N(0.0), M::N(-1.0)]
}

/// Un ángulo que no para: tantos grados por segundo en cada cosa, y algo de más.
fn turning(i: usize, speeds: [f32; 5], more: impl Into<M>) -> (usize, M) {
    (i, rest(own(i) + var("dt") * (by(0, speeds) + more.into()), 3600.0))
}

/// Lo que se ciñen al cuerpo las de piezas grandes, para no llenar la pantalla.
const SNUG: f32 = 0.86;

/// Una pieza suelta de las grandes: dónde está, cómo está girada y su tamaño.
fn piece<'a>(m: &'a mut Model, name: &str, at: P, turn: P, size: impl Into<M>) -> &'a mut Bone {
    let [x, y, z] = at;
    placed(m, name, [x * SNUG, y, z * SNUG], turn, size.into() * SNUG)
}
/// Lo mismo, tal cual se dice.
fn placed<'a>(m: &'a mut Model, name: &str, at: P, turn: P, size: impl Into<M>) -> &'a mut Bone {
    let ([x, y, z], [a, b, c], size) = (at, turn, size.into());
    let bone = m.bone(name, "aura", [0.0; 3]).moves(x, y, z).rotates(a, b, c);
    if size != M::N(1.0) {
        bone.scales(size);
    }
    bone
}

/// Una lámina suelta de cara a −Z y a +Z.
fn card(bone: &mut Bone, center: V3, wide: f32, tall: f32, paint: &Paint) {
    bone.block(center, [wide, tall, 0.04], paint).only(&[Face::North, Face::South]);
}
/// Lo mismo, de cara a los lados.
fn side_card(bone: &mut Bone, center: V3, deep: f32, tall: f32, paint: &Paint) {
    bone.block(center, [0.04, tall, deep], paint).only(&[Face::East, Face::West]);
}
/// Tumbada en el suelo.
fn floor_card(bone: &mut Bone, center: V3, wide: f32, paint: &Paint) {
    bone.block(center, [wide, 0.04, wide], paint).only(&[Face::Up, Face::Down]);
}

// --- pinceles ---

/// Manchas que se repiten cada `period` filas: para lo que sube o baja en bucle.
pub(crate) fn loopy(x: f32, y: f32, period: i32, seed: u32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (ease(x - i), ease(y - j));
    let c = |a: i32, b: i32| chance(i as i32 + a, (j as i32 + b).rem_euclid(period), seed);
    let low = c(0, 0) + (c(1, 0) - c(0, 0)) * u;
    let high = c(0, 1) + (c(1, 1) - c(0, 1)) * u;
    low + (high - low) * v
}

/// Una lengua de fuego desde `base`: sube ondeando, en bucle. `axis` es el eje
/// a lo ancho.
fn flame(axis: usize, base: V3, wide: f32, tall: f32, r: Ramp, seed: u32) -> Paint {
    brush(move |s| {
        let y = (s.at[1] - base[1]) / tall;
        let sway = (s.time * std::f32::consts::TAU + y * 4.2 + seed as f32).sin() * 0.26 * y;
        let x = (s.at[axis] - base[axis]) / (wide / 2.0) - sway;
        let n = loopy(x * 1.5 + 4.0, y * 3.0 - s.time * 4.0, 4, seed);
        let m = loopy(x * 3.0 + 9.0, y * 6.5 - s.time * 9.0, 9, seed ^ 9);
        // Barriga abajo y punta arriba.
        let body = (1.0 - y).powf(0.7) * (0.62 + 0.38 * (y * 7.0).min(1.0));
        let heat = body * 1.3 - x.abs() * (0.85 + y * 0.75) + (n - 0.5) * 0.85 + (m - 0.5) * 0.4 - y * 0.1;
        if heat < 0.18 { CLEAR } else { r.glow((heat - 0.1) * 0.95) }
    })
}

/// Un dibujo hecho con letras, en el centro de la cara.
fn drawn(rows: &'static [&'static str], colors: &'static [(char, u32)]) -> Paint {
    brush(move |s: &Spot| {
        let (w, h) = (rows[0].len() as i32, rows.len() as i32);
        let (x, y) = (s.x * w / s.w.max(1), s.y * h / s.h.max(1));
        let c = rows.get(y as usize).and_then(|r| r.as_bytes().get(x as usize)).copied().unwrap_or(b' ') as char;
        colors.iter().find(|k| k.0 == c).map_or(CLEAR, |k| lit(k.1))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Slot;
    use crate::molang::{Names, Script, Values};
    use crate::stage::{Act, Skin, Stage};

    /// Las partes suman siempre 1, también a mitad de un cambio.
    #[test]
    fn shares_always_add_up() {
        let (mut names, mut values) = (Names::default(), Values::default());
        for l in crate::motion::start().iter().chain(&start()) {
            Script::new(l, &mut names).unwrap().run(&mut values);
        }
        let all: Vec<Script> = each_frame().iter().map(|l| Script::new(l, &mut names).unwrap()).collect();
        let f = Script::new(&by(1, [3.0; 5]).to_string(), &mut names).unwrap();
        for (what, value) in [("dt", 0.016), ("v", 1.2), ("a", 0.4), ("s", 0.7), ("n", 0.3)] {
            values.set(names.place(&format!("variable.lex_{what}")), value);
            for _ in 0..40 {
                all.iter().for_each(|s| {
                    s.run(&mut values);
                });
                for g in 0..3 {
                    let sum: f32 = (0..5).map(|s| values.get(names.place(&format!("variable.lex_m{s}{g}"))).unwrap()).sum();
                    assert!((sum - 1.0).abs() < 1e-4, "{sum}");
                }
                assert!((f.value(&values) - 3.0).abs() < 1e-3);
            }
        }
    }

    /// Nada se queda quieto, en ninguna postura; y todas tienen una formación
    /// distinta en cada una.
    #[test]
    fn they_never_stand_still_and_change_with_you() {
        let mut wrong = Vec::new();
        for i in 0..ALL.len() {
            let mut shapes = Vec::new();
            for act in Act::ALL {
                let mut s = Stage::new(&Skin::default());
                s.nobody();
                s.wear(Slot::Aura, Some(i));
                let doing = if act == Act::Jump { (crate::stage::Doing { air: true, ..Default::default() }, 0.0) } else { act.at(0.3) };
                s.run(2.0, doing.0);
                let a = s.corners();
                s.run(0.25, doing.0);
                let b = s.corners();
                let moved = a.iter().zip(&b).map(|(p, q)| (0..3).map(|k| (p[k] - q[k]).powi(2)).sum::<f32>().sqrt()).fold(0.0, f32::max);
                // Van más pegadas al cuerpo que al principio: lo que se mueven, también.
                if moved < 0.35 * SNUG {
                    wrong.push(format!("{} no se mueve: {act:?} {moved}", ALL[i].id));
                }
                shapes.push(b);
            }
            for a in 0..shapes.len() {
                for b in 0..a {
                    let far: f32 = shapes[a].iter().zip(&shapes[b]).map(|(p, q)| (0..3).map(|k| (p[k] - q[k]).powi(2)).sum::<f32>().sqrt()).sum::<f32>() / shapes[a].len() as f32;
                    if far < 2.5 * SNUG {
                        wrong.push(format!("{}: la postura {a} es como la {b} ({far})", ALL[i].id));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// Nadando en F5 no tapa la pantalla: ni el centro, ni más que tu cuerpo.
    #[test]
    fn swimming_leaves_the_screen_free() {
        let mut wrong = Vec::new();
        for i in 0..ALL.len() {
            let mut s = Stage::new(&Skin::default());
            s.nobody();
            s.wear(Slot::Aura, Some(i));
            for _ in 0..6 {
                s.run(0.7, Act::Swim.at(0.0).0);
                let p = s.f5(false, 160, 90);
                let filled = p.px.iter().filter(|c| c[3] > 100).count() as f32 / p.px.len() as f32;
                if filled > 0.045 {
                    wrong.push(format!("{} tapa el {:.1} %", ALL[i].id, filled * 100.0));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
