//! Lo que dejas al pasar. Quieto, casi nada; corriendo, todo; al saltar y al
//! caer, un golpe; y nadando, poco y detrás de los pies.

use super::art::*;
use super::When::*;
use super::{glow, steps, *};

/// La vista previa: tú y dos bloques y pico de estela.
const fn trail(id: &'static str, name: &'static str, parts: fn() -> Vec<Emit>) -> Spark {
    Spark { id, name, lasts: 0.0, peak: 0.0, room: [3.6, 2.6], near: false, parts, light: None }
}
/// Una que además deja una cinta de luz.
const fn ribbon(id: &'static str, name: &'static str, parts: fn() -> Vec<Emit>, light: fn() -> Model) -> Spark {
    Spark { light: Some(light), ..trail(id, name, parts) }
}
pub static ALL: &[Spark] = &[
    trail("trail-fire", "Fuego", fire),
    trail("trail-bolt", "Rayos", bolt),
    trail("trail-souls", "Almas en pena", souls),
    trail("trail-ender", "Ender", ender),
    trail("trail-smoke", "Humo negro", smoke),
    trail("trail-blood", "Sangre", blood),
    trail("trail-skulls", "Muertos vivientes", skulls),
    trail("trail-stars", "Nebulosa", stars),
    trail("trail-frost", "Ventisca", frost),
    trail("trail-water", "Agua", water),
    trail("trail-code", "Código", code),
    trail("trail-rgb", "RGB", rgb),
    trail("trail-coins", "Monedas", coins),
    trail("trail-crit", "Críticos", crit),
    trail("trail-notes", "Ecualizador", notes),
    trail("trail-hearts", "Corazón roto", hearts),
    trail("trail-lava", "Suelo de lava", steps::lava),
    trail("trail-leaves", "Hojas de otoño", steps::leaves),
    trail("trail-ink", "Tinta china", steps::ink),
    trail("trail-webs", "Telarañas", steps::webs),
    trail("trail-gears", "Engranajes", steps::gears),
    trail("trail-cards", "Baraja de póker", steps::cards),
    trail("trail-ninja", "Humo ninja", steps::ninja),
    ribbon("trail-neon", "Moto de neón", steps::neon, glow::neon),
    trail("trail-crackers", "Traca de petardos", steps::crackers),
];

/// En los pies, algo repartidas.
pub(super) fn feet(height: impl Into<M>) -> [M; 3] {
    at(wide(1, 0.14), height, wide(2, 0.24))
}
/// En la espalda, entre esas alturas: ahí se quedan, flotando, mientras tú sigues.
pub(super) fn back(low: f32, high: f32, side: f32) -> [M; 3] {
    at(mid(1, -0.4, -0.15), mid(3, low, high), wide(2, side))
}
/// Dando vueltas a tu alrededor según salen: detrás de ti queda la hélice.
pub(super) fn helix(speed: f32, start: f32, r: f32, high: f32) -> [M; 3] {
    at(-0.15, sin(since() * speed + start) * r + high, cos(since() * speed + start) * r)
}
/// Detrás de los pies, nadando.
pub(super) fn wake() -> [M; 3] {
    at(mid(1, -0.55, -0.1), mid(2, 0.12, 0.4), wide(3, 0.22))
}
/// Onda en el suelo al saltar y al caer.
pub(super) fn ripple(color: u32, wide: f32) -> Emit {
    emit(&RING).on(Leap).flat().glow().life(0.42).from(at(0.0, 0.06, 0.0)).wide(wide).tint(color).alpha(fade(0.0, 0.5))
}
/// Las que salen disparadas alrededor al saltar y al caer.
pub(super) fn spray(art: &'static Art, n: u32, speed: f32) -> Emit {
    emit(art).on(Leap).burst(n).from(rim(0.2, 0.1)).fly(toward(r(1) * 360.0, mid(2, 12.0, 55.0)), mid(3, speed * 0.55, speed))
}
/// Un resplandor en los pies.
pub(super) fn halo(when: When, color: u32, each: f32, wide: f32) -> Emit {
    emit(&HALO).on(when).glow().steady(each).life(0.4).from(feet(0.16)).wide(wide * 1.3).tint(color).alpha(fade(0.15, 0.7) * 0.42)
}

fn fire() -> Vec<Emit> {
    let lick = |when, each| emit(&FLAME).on(when).steady(each).life(mid(3, 0.42, 0.78)).from(feet(mid(4, 0.12, 0.28))).fly(up(), mid(4, 0.35, 0.95)).wide(mid(3, 0.26, 0.46));
    let ember = |when, each| emit(&DOT).on(when).glow().steady(each).life(mid(4, 0.5, 1.0)).from(feet(mid(3, 0.1, 0.5))).fly(toward(r(1) * 360.0, mid(2, 35.0, 85.0)), mid(3, 0.6, 1.7)).drag(1.2).wide(mid(4, 0.035, 0.06)).shift(0xFFF0A0, 0xFF3A08).alpha(fade(0.0, 0.3));
    vec![
        // El suelo se queda ardiendo.
        emit(&CRACK).on(Run).flat().glow().steady(7.0).life(1.3).from(at(0.0, 0.05, wide(1, 0.14))).wide(mid(2, 0.55, 0.9)).frame(1.0 + r(3) * 2.9).shift(0xFFA030, 0xB81800).alpha(fade(0.05, 0.7)),
        lick(Run, 30.0),
        ember(Run, 16.0),
        emit(&SMOKE).on(Run).steady(5.0).life(mid(2, 0.7, 1.1)).from(feet(0.45)).fly(up(), 0.9).wide(grow(0.22, 0.6, 1.0)).tint(0x2A2422).alpha(fade(0.2, 0.7) * 0.55),
        lick(Still, 7.0).from(rim(0.36, 0.14)).wide(mid(3, 0.18, 0.28)),
        ember(Still, 4.0).from(rim(0.4, 0.1)),
        lick(Air, 34.0).from(feet(mid(4, -0.1, 0.2))).fly(up(), wide(3, 0.4)),
        ember(Air, 20.0).pull(-2.5),
        spray(&FLAME, 14, 3.4).life(mid(4, 0.35, 0.6)).drag(3.0).pull(1.6).wide(mid(4, 0.26, 0.44)),
        spray(&DOT, 14, 4.2).glow().life(mid(4, 0.4, 0.8)).pull(-6.0).wide(0.055).shift(0xFFF0A0, 0xFF3A08),
        lick(Swim, 16.0).from(wake()).life(mid(3, 0.18, 0.28)).fly(up(), 0.3).wide(0.17),
        emit(&BUBBLE).on(Swim).steady(16.0).life(mid(4, 0.18, 0.28)).from(wake()).fly(up(), 0.9).wide(mid(3, 0.05, 0.1)),
    ]
}

fn bolt() -> Vec<Emit> {
    let zap = |when, each| emit(&ARC).on(when).steady(each).life(mid(4, 0.1, 0.2)).from(feet(mid(3, 0.08, 0.4))).spin(r(2) * 360.0, 0.0).wide(mid(3, 0.36, 0.78)).any(4);
    let spark = |when, each| emit(&DOT).on(when).glow().steady(each).life(mid(4, 0.25, 0.55)).from(feet(0.12)).fly(toward(r(1) * 360.0, mid(2, 15.0, 80.0)), mid(3, 1.4, 3.4)).pull(-7.0).wide(mid(4, 0.03, 0.06)).shift(0xFFFFFF, 0x2A7BFF);
    vec![
        // Se queda cargado por donde pisas.
        emit(&CRACK).on(Run).flat().glow().steady(9.0).life(mid(2, 0.35, 0.8)).from(at(wide(4, 0.1), 0.05, wide(1, 0.16))).spin(0.0, 0.0).wide(mid(2, 0.6, 1.05)).frame(1.0 + r(3) * 2.9).tint(0x4FA6FF).alpha(fade(0.0, 0.8) * (sin(age() * 2600.0) * 0.25 + 0.75)),
        zap(Run, 26.0),
        spark(Run, 20.0),
        // De vez en cuando, un latigazo hacia arriba.
        emit(&BOLT).on(Run).upright().steady(3.2).life(0.2).from(at(0.0, 0.62, wide(1, 0.3))).size(mid(3, 0.3, 0.42), mid(3, 1.1, 1.5)),
        zap(Still, 11.0).from(rim(0.42, mid(3, 0.08, 0.7))).wide(mid(3, 0.26, 0.5)),
        spark(Still, 4.0),
        zap(Air, 24.0).from(feet(mid(3, -0.25, 0.3))),
        spark(Air, 18.0),
        emit(&BOLT).on(Leap).upright().life(0.24).from(at(0.0, 1.35, 0.0)).size(0.78, 2.7),
        emit(&ARC).on(Leap).burst(9).life(mid(4, 0.16, 0.34)).from(rim(mid(2, 0.4, 1.0), 0.14)).spin(r(3) * 360.0, 0.0).wide(mid(4, 0.45, 0.8)).looped(24.0),
        spray(&DOT, 18, 5.0).glow().life(mid(4, 0.3, 0.6)).pull(-9.0).wide(0.05).shift(0xFFFFFF, 0x2A7BFF),
        zap(Swim, 18.0).from(wake()).wide(mid(3, 0.18, 0.34)),
    ]
}

fn souls() -> Vec<Emit> {
    let wisp = |when, each| emit(&SOULFLAME).on(when).steady(each).life(mid(3, 0.4, 0.8)).from(feet(mid(4, 0.1, 0.2))).fly(up(), mid(4, 0.3, 0.8)).wide(mid(3, 0.16, 0.32));
    // Suben culebreando y se deshacen.
    let ghost = |when, each: f32, tall: f32| emit(&GHOST).on(when).steady(each).looped(9.0).life(mid(4, 0.95, 1.35)).from(at(mid(1, -0.5, 0.0), 0.1, wide(2, 0.42))).fly(up(), mid(3, 0.55, 0.95)).spin(wide(2, 9.0), wide(1, 14.0)).wide(grow(tall * 0.45, tall, 2.0)).alpha(fade(0.22, 0.5) * 0.92);
    vec![
        wisp(Run, 20.0),
        ghost(Run, 6.5, 0.46).from(back(0.35, 1.05, 0.42)).fly(up(), mid(3, 0.1, 0.4)),
        emit(&DOT).on(Run).glow().steady(12.0).life(mid(4, 0.6, 1.1)).from(feet(0.2)).fly(up(), mid(3, 0.5, 1.4)).wide(0.04).tint(0x7FFFF0).alpha(fade(0.2, 0.5)),
        ghost(Still, 1.1, 0.34).from(rim(0.5, 0.05)),
        wisp(Still, 5.0).from(rim(0.38, 0.1)),
        wisp(Air, 22.0),
        ghost(Air, 5.0, 0.36),
        emit(&GHOST).on(Leap).burst(5).looped(10.0).life(mid(4, 0.8, 1.2)).from(rim(0.35, 0.3)).fly(toward(r(1) * 360.0, 38.0), 2.2).drag(1.4).pull(0.6).wide(grow(0.22, 0.46, 2.0)).alpha(fade(0.1, 0.5)),
        spray(&SOULFLAME, 10, 2.6).life(0.5).drag(3.0).wide(0.26),
        wisp(Swim, 15.0).from(wake()).life(0.26).wide(0.15),
        ghost(Swim, 5.0, 0.2).from(wake()).life(0.28),
    ]
}

fn ender() -> Vec<Emit> {
    // Nacen fuera y se cierran sobre ti: por dónde vas queda el hueco.
    let mote = |when, each| emit(&MOTE).on(when).steady(each).life(mid(4, 0.5, 1.0)).from(at(wide(1, 0.35), mid(3, 0.05, 1.1), wide(2, 0.45))).fly(toward(r(3) * 720.0, wide(4, 40.0)), mid(2, 0.2, 0.9)).drag(0.8).wide(mid(4, 0.09, 0.2));
    vec![
        // Un portal de pie, que se cierra detrás de ti.
        emit(&PORTAL).on(Run).steady(1.6).looped(10.0).life(0.9).from(at(-0.35, 0.85, 0.0)).size(grow(0.95, 0.2, 0.7), grow(1.45, 0.3, 0.7)).alpha(fade(0.08, 0.35)),
        emit(&MIST).any(4).on(Run).steady(16.0).life(mid(3, 0.6, 1.0)).from(feet(mid(2, 0.15, 0.7))).fly(up(), 0.35).spin(r(2) * 360.0, wide(1, 60.0)).wide(grow(0.45, 1.05, 1.0)).shift(0x8A2AE8, 0x1A0640).alpha(fade(0.15, 0.6) * 0.85),
        mote(Run, 54.0),
        emit(&STAR4).on(Run).glow().steady(9.0).life(0.4).from(at(wide(1, 0.3), mid(3, 0.1, 1.0), wide(2, 0.4))).wide(mid(4, 0.12, 0.22)).tint(0xD98CFF),
        mote(Still, 18.0).from(at(wide(1, 0.6), mid(3, 0.05, 1.5), wide(2, 0.6))),
        mote(Air, 34.0).from(feet(mid(3, -0.1, 0.9))),
        // Se cierra un portal donde pisas.
        emit(&MOTE).on(Leap).burst(26).life(mid(4, 0.45, 0.9)).from(rim(0.15, mid(3, 0.1, 1.3))).fly(toward(r(1) * 360.0, wide(2, 25.0)), mid(4, 1.6, 3.8)).drag(3.2).wide(mid(4, 0.09, 0.18)),
        mote(Swim, 34.0).from(wake()).fly(up(), wide(2, 0.4)).life(0.27).wide(0.08),
    ]
}

fn smoke() -> Vec<Emit> {
    let puff = |when, each| emit(&MIST).any(4).on(when).steady(each).life(mid(3, 0.75, 1.25)).from(feet(mid(3, 0.12, 0.34))).fly(toward(r(1) * 360.0, mid(2, 30.0, 85.0)), mid(3, 0.25, 0.75)).drag(0.8).spin(r(2) * 360.0, wide(1, 70.0)).wide(grow(0.42, 1.15, 2.0)).shift(0x3A3547, 0x08070B).alpha(fade(0.08, 0.6) * 0.95);
    let eye = |when, each| emit(&DOT).on(when).glow().steady(each).life(mid(4, 0.5, 0.95)).from(feet(0.25)).fly(toward(r(1) * 360.0, mid(2, 40.0, 85.0)), mid(3, 0.5, 1.4)).drag(1.0).wide(mid(4, 0.035, 0.06)).shift(0xFFB0A0, 0xE0101E).alpha(fade(0.0, 0.4));
    vec![
        puff(Run, 22.0),
        eye(Run, 13.0),
        halo(Run, 0xC00818, 5.0, 0.9),
        puff(Still, 7.0).from(rim(0.34, 0.1)).wide(grow(0.3, 0.75, 2.0)),
        eye(Still, 2.0),
        puff(Air, 24.0),
        eye(Air, 12.0),
        emit(&MIST).any(4).on(Leap).burst(18).life(mid(3, 0.6, 1.0)).from(rim(0.25, 0.16)).fly(toward(r(1) * 360.0, mid(2, 2.0, 22.0)), mid(3, 2.2, 4.0)).drag(3.4).spin(r(2) * 360.0, wide(3, 90.0)).wide(grow(0.45, 1.15, 2.0)).shift(0x3C3848, 0x08070B).alpha(fade(0.0, 0.6)),
        spray(&DOT, 14, 4.2).glow().life(mid(4, 0.4, 0.8)).pull(-3.0).drag(1.5).wide(0.055).shift(0xFFC0B0, 0xE0101E),
        puff(Swim, 20.0).from(wake()).life(0.28).wide(grow(0.14, 0.3, 1.0)),
    ]
}

fn blood() -> Vec<Emit> {
    let drip = |when, each| emit(&BLOOD).on(when).steady(each).any(4).life(mid(4, 0.7, 1.2)).from(at(wide(1, 0.24), mid(3, 0.5, 1.15), wide(2, 0.3))).fly(toward(r(1) * 360.0, mid(3, -10.0, 40.0)), mid(4, 0.2, 0.9)).pull(-9.0).lands(0.0, 12.0).wide(mid(3, 0.08, 0.17)).alpha(fade(0.0, 0.25));
    // Las huellas se quedan un rato.
    let print = |when, each| emit(&SPLAT).on(when).flat().steady(each).any(3).life(mid(4, 1.6, 2.4)).from(at(0.0, mid(2, 0.03, 0.055), wide_step())).spin(r(2) * 360.0, 0.0).wide(grow(0.2, 0.42, 6.0) * mid(2, 0.8, 1.3)).alpha(fade(0.0, 0.35) * 0.96);
    vec![
        print(Run, 7.0),
        drip(Run, 34.0),
        emit(&MIST).any(4).on(Run).steady(14.0).life(mid(3, 0.5, 0.9)).from(feet(mid(2, 0.2, 0.6))).spin(r(2) * 360.0, wide(1, 60.0)).wide(grow(0.35, 0.95, 1.0)).shift(0xC01422, 0x3A0408).alpha(fade(0.15, 0.7) * 0.8),
        print(Still, 0.7).from(disc(0.45, mid(3, 0.03, 0.055))),
        drip(Still, 4.0),
        drip(Air, 24.0),
        emit(&SPLAT).on(Leap).flat().any(3).life(2.2).from(at(0.0, 0.05, 0.0)).wide(grow(0.4, 1.5, 7.0)).alpha(fade(0.0, 0.4)),
        spray(&BLOOD, 18, 4.4).any(4).life(mid(4, 0.6, 1.0)).pull(-12.0).lands(0.0, 12.0).wide(mid(3, 0.08, 0.15)),
        emit(&MIST).any(4).on(Swim).steady(18.0).life(0.28).from(wake()).wide(grow(0.18, 0.4, 1.0)).tint(0xA8101C).alpha(fade(0.1, 0.7) * 0.85),
    ]
}

fn skulls() -> Vec<Emit> {
    // Las manos salen del suelo a por ti, y no llegan.
    let hand = |when, each: f32, wide: f32| emit(&HAND).on(when).upright().steady(each).life(mid(4, 0.8, 1.1)).wide(wide).frame(sprout(14.0, rest(floor(age() * 7.0 + r(3) * 3.0), 3.0) + 3.1)).solid();
    let wisp = |when, each| emit(&SOULFLAME).on(when).steady(each).life(mid(3, 0.35, 0.65)).from(feet(0.12)).fly(up(), mid(4, 0.3, 0.7)).wide(mid(3, 0.13, 0.24));
    vec![
        emit(&MIST).any(4).on(Run).steady(14.0).life(mid(3, 0.7, 1.1)).from(feet(0.14)).fly(toward(r(1) * 360.0, 12.0), 0.4).spin(r(2) * 360.0, wide(1, 50.0)).wide(grow(0.45, 1.1, 2.0)).shift(0x2F7A5E, 0x0A1A16).alpha(fade(0.15, 0.7) * 0.75),
        hand(Run, 5.0, 0.44).from(at(mid(1, -0.5, -0.2), 0.3, wide(2, 0.5))),
        emit(&SKULL).on(Run).steady(2.6).looped(9.0).life(mid(4, 0.8, 1.1)).from(at(-0.3, 0.2, wide(2, 0.45))).fly(up(), mid(3, 0.7, 1.1)).spin(wide(1, 16.0), wide(2, 50.0)).wide(grow(0.16, 0.36, 3.0)).alpha(fade(0.1, 0.35)),
        wisp(Run, 13.0),
        hand(Still, 0.55, 0.36).from(rim(0.72, 0.25)),
        wisp(Still, 3.0).from(rim(0.4, 0.1)),
        wisp(Air, 16.0),
        emit(&SKULL).on(Air).steady(5.0).looped(9.0).life(0.8).from(feet(0.0)).fly(up(), wide(3, 0.4)).spin(wide(1, 30.0), wide(2, 160.0)).wide(0.3).alpha(fade(0.1, 0.4)),
        emit(&HAND).on(Leap).upright().burst(6).life(mid(4, 0.7, 1.0)).from(rim(mid(2, 0.55, 0.95), 0.32)).wide(0.46).frame(sprout(16.0, rest(floor(age() * 7.0 + r(3) * 3.0), 3.0) + 3.1)).solid(),
        spray(&SKULL, 4, 3.2).looped(12.0).life(0.8).pull(-6.0).spin(0.0, wide(3, 400.0)).wide(0.3).alpha(fade(0.0, 0.3)),
        wisp(Swim, 15.0).from(wake()).life(0.26),
        emit(&SKULL).on(Swim).steady(4.0).looped(9.0).life(0.28).from(wake()).wide(0.16).alpha(fade(0.2, 0.4)),
    ]
}

fn stars() -> Vec<Emit> {
    let cloud = |when, each| emit(&MIST).any(4).on(when).steady(each).life(mid(3, 0.9, 1.4)).from(feet(mid(3, 0.15, 0.6))).fly(toward(r(1) * 360.0, wide(2, 40.0)), 0.22).spin(r(2) * 360.0, wide(1, 40.0)).wide(grow(0.5, 1.2, 2.0)).shift(0x9A4BFF, 0x142A9E).alpha(fade(0.15, 0.6) * 0.8);
    let glint = |when, each| emit(&STAR4).on(when).glow().steady(each).looped(7.0).life(mid(4, 0.6, 1.4)).from(at(wide(1, 0.3), mid(3, 0.05, 0.95), wide(2, 0.42))).fly(up(), 0.12).wide(mid(4, 0.09, 0.24)).shift(0xFFFFFF, 0x7FA8FF).alpha(fade(0.1, 0.4));
    let star = |when, each| emit(&STAR).on(when).steady(each).looped(11.0).life(mid(4, 0.7, 1.1)).from(at(-0.1, mid(3, 0.2, 0.8), wide(2, 0.35))).fly(toward(r(1) * 360.0, 30.0), 0.5).drag(1.0).pull(-0.5).wide(mid(3, 0.14, 0.24)).alpha(fade(0.05, 0.3));
    // Dos hilos de luz que se trenzan detrás de ti.
    let strand = |start: f32, light: u32, color: u32| emit(&DOT).on(Run).steady(56.0).life(mid(4, 0.95, 1.2)).from(helix(1150.0, start, 0.38, 0.8)).wide(grow(0.13, 0.03, 1.0)).shift(light, color).alpha(fade(0.0, 0.5));
    vec![
        strand(0.0, 0xE7B0FF, 0x9A2CFF),
        strand(180.0, 0xA9D2FF, 0x2F5CFF),
        cloud(Run, 7.0),
        glint(Run, 14.0),
        star(Run, 5.0),
        cloud(Still, 4.0).from(rim(0.4, 0.12)).wide(grow(0.25, 0.6, 2.0)),
        glint(Still, 5.0).from(at(wide(1, 0.6), mid(3, 0.05, 1.4), wide(2, 0.6))),
        cloud(Air, 20.0).from(feet(0.0)),
        glint(Air, 24.0).from(feet(mid(3, -0.2, 0.6))),
        spray(&STAR, 9, 4.0).looped(14.0).life(0.8).pull(-7.0).wide(mid(4, 0.16, 0.26)).alpha(fade(0.0, 0.3)),
        spray(&STAR4, 16, 3.6).glow().looped(9.0).life(mid(4, 0.5, 0.9)).drag(2.0).wide(0.18).tint(0xBFD0FF),
        glint(Swim, 24.0).from(wake()).life(0.28).wide(0.11),
        cloud(Swim, 14.0).from(wake()).life(0.28).wide(0.26),
    ]
}

fn frost() -> Vec<Emit> {
    let flake = |when, each| emit(&SNOW).on(when).steady(each).any(4).life(mid(4, 0.8, 1.5)).from(at(wide(1, 0.35), mid(3, 0.2, 1.3), wide(2, 0.5))).fly(toward(r(1) * 360.0, -20.0), mid(3, 0.3, 0.7)).pull(-0.35).spin(r(2) * 360.0, wide(1, 150.0)).wide(mid(4, 0.1, 0.2)).alpha(fade(0.1, 0.35));
    // Púas que brotan del suelo.
    let spike = |when, each| emit(&SPIKE).on(when).upright().steady(each).life(mid(4, 0.7, 1.1)).from(at(wide(1, 0.2), 0.32, wide(2, 0.45))).spin(wide(1, 10.0), 0.0).wide(mid(2, 0.2, 0.34)).frame(floor(r(3) * 2.99) * 5.0 + sprout(24.0, 4.1)).solid();
    vec![
        emit(&MIST).any(4).on(Run).steady(12.0).life(mid(3, 0.6, 1.0)).from(feet(0.16)).fly(toward(r(1) * 360.0, 8.0), 0.5).spin(r(2) * 360.0, wide(1, 60.0)).wide(grow(0.45, 1.1, 2.0)).tint(0xE8F6FF).alpha(fade(0.15, 0.7) * 0.6),
        spike(Run, 14.0),
        flake(Run, 20.0),
        flake(Still, 7.0).from(at(wide(1, 0.7), mid(3, 0.6, 1.9), wide(2, 0.7))),
        spike(Still, 1.6).from(rim(0.55, 0.3)),
        flake(Air, 26.0).from(feet(mid(3, 0.0, 0.8))),
        emit(&SPIKE).on(Leap).upright().burst(11).life(mid(4, 0.6, 0.9)).from(rim(mid(2, 0.6, 1.0), 0.46)).spin(wide(1, 10.0), 0.0).wide(mid(2, 0.32, 0.46)).frame(floor(r(3) * 2.99) * 5.0 + sprout(24.0, 4.1)).solid(),
        spray(&SHARD, 12, 4.2).any(4).life(mid(4, 0.5, 0.8)).pull(-10.0).spin(r(3) * 360.0, wide(1, 500.0)).wide(mid(4, 0.1, 0.2)),
        flake(Swim, 24.0).from(wake()).life(0.28).wide(0.1),
    ]
}

fn water() -> Vec<Emit> {
    let drop = |when, each| emit(&DROP).on(when).steady(each).life(mid(4, 0.35, 0.65)).from(feet(0.1)).fly(toward(r(1) * 360.0, mid(2, 40.0, 80.0)), mid(3, 1.8, 3.4)).pull(-11.0).wide(mid(4, 0.07, 0.14));
    let ring = |when, each, wide| emit(&RING).on(when).flat().steady(each).life(mid(2, 0.6, 0.9)).from(at(0.0, 0.05, wide_step())).wide(wide).tint(0x8CCBFF).alpha(fade(0.0, 0.7) * 0.8);
    vec![
        emit(&PUDDLE).on(Run).flat().steady(7.0).life(1.2).from(at(0.0, 0.04, wide(1, 0.12))).spin(r(3) * 360.0, 0.0).wide(mid(2, 0.8, 1.2)).frame(min(age() * 14.0, 5.0)).tint(0x58A8FF).alpha(fade(0.0, 0.7) * 0.85),
        ring(Run, 6.0, 1.05),
        emit(&SPLASH).on(Run).upright().steady(11.0).life(0.4).from(at(wide(1, 0.12), mid(3, 0.2, 0.36), wide(2, 0.24))).wide(mid(3, 0.55, 1.0)),
        drop(Run, 38.0),
        ring(Still, 1.6, 1.3),
        emit(&DROP).on(Still).steady(4.0).life(0.5).from(at(wide(1, 0.25), mid(3, 0.7, 1.4), wide(2, 0.3))).pull(-9.0).wide(0.08),
        emit(&DROP).on(Air).steady(28.0).life(mid(4, 0.4, 0.7)).from(feet(mid(3, 0.0, 0.6))).fly(toward(r(1) * 360.0, 0.0), 0.5).pull(-8.0).wide(mid(4, 0.06, 0.11)),
        emit(&SPLASH).on(Leap).upright().life(0.46).from(at(0.0, 0.46, 0.0)).size(1.75, 1.15),
        ripple(0x4FA0FF, 3.0),
        ripple(0xBFE4FF, 2.0).life(0.6),
        spray(&DROP, 22, 5.2).fly(toward(r(1) * 360.0, mid(2, 40.0, 80.0)), mid(3, 2.6, 5.0)).life(mid(4, 0.5, 0.8)).pull(-13.0).wide(mid(4, 0.08, 0.14)),
        emit(&BUBBLE).on(Swim).steady(34.0).life(mid(4, 0.18, 0.29)).from(wake()).fly(up(), 0.8).wide(mid(3, 0.06, 0.14)),
    ]
}
/// Un pie y otro.
fn wide_step() -> M {
    floor(r(3) * 1.999) * 0.3 - 0.15
}

fn code() -> Vec<Emit> {
    // Columnas que suben: la primera letra, casi blanca.
    let rain = |when, each| emit(&GLYPH).on(when).steady(each).frame(rest(r(2) * 12.0 + floor(age() * 7.0) * 5.0, 12.0)).life(mid(4, 0.7, 1.3)).from(at(wide(1, 0.3), mid(3, 0.05, 0.4), floor(r(2) * 7.99) * 0.13 - 0.455)).fly(up(), mid(3, 0.35, 1.25)).wide(mid(4, 0.13, 0.2)).shift(0xEFFFF2, 0x08D048).alpha(fade(0.0, 0.35));
    vec![
        rain(Run, 42.0),
        emit(&DOT).on(Run).glow().steady(12.0).life(mid(4, 0.3, 0.7)).from(feet(mid(3, 0.05, 0.8))).size(mid(4, 0.05, 0.3), 0.035).tint(0x2BFF6E).alpha(fade(0.0, 0.5)),
        rain(Still, 8.0).from(at(wide(1, 0.5), mid(3, 0.05, 0.6), wide(2, 0.55))),
        rain(Air, 40.0).fly(up(), mid(3, -0.8, 0.2)),
        emit(&GLYPH).on(Leap).burst(26).any(2).life(mid(4, 0.5, 0.9)).from(rim(0.3, 0.15)).fly(toward(r(1) * 360.0, mid(2, 15.0, 70.0)), mid(3, 1.8, 3.8)).drag(2.4).wide(0.18).shift(0xE8FFF0, 0x08D048).alpha(fade(0.0, 0.4)),
        emit(&WINDOW).on(Leap).looped(10.0).life(0.55).from(at(-0.2, 1.15, 0.75)).size(clamp(t() * 12.0, 0.0, 1.0) * 0.66, clamp(t() * 12.0, 0.0, 1.0) * 0.37).alpha(fade(0.0, 0.12)),
        rain(Swim, 26.0).from(wake()).life(0.28).wide(0.09),
    ]
}

fn rgb() -> Vec<Emit> {
    // El color depende de lo que lleva en el aire: detrás de ti queda el arcoíris.
    let hue = || age() * 330.0;
    let band = |when, each| emit(&DOT).on(when).glow().steady(each).life(mid(4, 0.85, 1.05)).from(at(wide(1, 0.06), mid(3, 0.08, 0.95), wide(2, 0.12))).fly(up(), wide(2, 0.12)).wide(grow(0.17, 0.03, 1.0)).rainbow(hue()).alpha(fade(0.0, 0.5) * 0.95);
    // Seis franjas desde la espalda, una encima de otra, cada una siempre de su color.
    let which = || floor(r(2) * 5.999);
    let stripe = |when, each| emit(&DOT).on(when).steady(each).life(mid(4, 0.8, 1.05)).from(at(wide(1, 0.14) - 0.15, 1.02 - which() * 0.115, 0.0)).size(0.34, grow(0.13, 0.05, 1.0)).rainbow(which() * 56.0).alpha(fade(0.0, 0.45));
    vec![
        stripe(Run, 100.0),
        emit(&STAR4).on(Run).glow().steady(12.0).looped(9.0).life(mid(4, 0.5, 1.0)).from(at(wide(1, 0.3), mid(3, 0.05, 1.0), wide(2, 0.4))).wide(mid(4, 0.1, 0.2)).rainbow(hue()).alpha(fade(0.0, 0.4)),
        band(Still, 16.0).from(rim(0.42, mid(3, 0.02, 0.1))).fly(up(), 0.9).rainbow(r(1) * 360.0 + age() * 200.0).wide(grow(0.09, 0.02, 1.0)),
        stripe(Air, 90.0),
        spray(&DOT, 30, 4.6).glow().life(mid(4, 0.4, 0.8)).pull(-8.0).wide(0.09).rainbow(r(1) * 360.0).alpha(fade(0.0, 0.4)),
        band(Swim, 40.0).from(wake()).life(0.28).wide(0.08).rainbow(age() * 1200.0),
    ]
}

fn coins() -> Vec<Emit> {
    let coin = |when, each| emit(&COIN).on(when).steady(each).looped(14.0).life(mid(4, 0.9, 1.4)).from(feet(0.15)).fly(toward(r(1) * 360.0, mid(2, 55.0, 85.0)), mid(3, 2.6, 4.2)).pull(-13.0).lands(0.45, 2.5).wide(mid(4, 0.22, 0.32) * shrink()).solid();
    let glint = |when, each| emit(&STAR4).on(when).glow().steady(each).looped(9.0).life(0.45).from(at(wide(1, 0.35), mid(3, 0.05, 0.6), wide(2, 0.42))).wide(mid(4, 0.12, 0.24)).tint(0xFFE07A);
    vec![
        coin(Run, 20.0),
        glint(Run, 14.0),
        coin(Still, 1.8),
        glint(Still, 4.0),
        coin(Air, 12.0).from(feet(0.0)).fly(toward(r(1) * 360.0, 20.0), 1.2),
        glint(Air, 14.0).from(feet(mid(3, -0.2, 0.4))),
        spray(&COIN, 15, 5.4).looped(16.0).fly(toward(r(1) * 360.0, mid(2, 45.0, 80.0)), mid(3, 3.0, 5.6)).life(mid(4, 0.9, 1.4)).pull(-14.0).lands(0.45, 2.0).wide(shrink() * 0.28).solid(),
        glint(Swim, 14.0).from(wake()).life(0.26).wide(0.11),
        coin(Swim, 9.0).from(wake()).fly(up(), 0.3).pull(-1.5).life(0.28).wide(0.14),
    ]
}

fn crit() -> Vec<Emit> {
    let hit = |when, each| emit(&CRIT).on(when).steady(each).life(mid(4, 0.4, 0.75)).from(feet(mid(3, 0.1, 0.9))).fly(toward(r(1) * 360.0, mid(2, 0.0, 75.0)), mid(3, 1.2, 3.0)).drag(1.6).pull(-4.0).spin(r(2) * 360.0, wide(3, 300.0)).wide(mid(4, 0.14, 0.27));
    vec![
        hit(Run, 40.0),
        // Tajos cortos en el aire.
        emit(&SLASH).on(Run).glow().steady(3.6).life(0.24).from(at(-0.35, mid(3, 0.3, 0.8), wide(2, 0.3))).spin(r(1) * 360.0, 0.0).wide(mid(4, 0.45, 0.75)).tint(0xFFB45A),
        hit(Still, 7.0).from(rim(0.45, mid(3, 0.1, 1.2))).fly(up(), 0.7),
        hit(Air, 26.0),
        emit(&BURST).on(Leap).life(0.26).from(at(0.0, 0.3, 0.0)).spin(e(1) * 360.0, 0.0).wide(1.15),
        spray(&CRIT, 20, 5.4).life(mid(4, 0.4, 0.7)).drag(2.0).pull(-6.0).spin(0.0, wide(3, 500.0)).wide(mid(4, 0.18, 0.32)),
        hit(Swim, 22.0).from(wake()).fly(up(), wide(3, 0.7)).life(0.26).wide(0.13),
    ]
}

fn notes() -> Vec<Emit> {
    // Las barras suben y bajan a su aire, cada una con su color.
    let bar = |when, each| emit(&DOT).on(when).glow().upright().steady(each).life(mid(4, 0.55, 0.95)).from(at(wide(1, 0.05), 0.5, floor(r(2) * 6.99) * 0.13 - 0.39)).size(0.085, abs(sin(age() * (260.0 + 330.0) + r(3) * 360.0)) * mid(3, 0.25, 0.8) * fade(0.1, 0.4) + 0.03).rainbow(r(2) * 170.0 + 190.0).alpha(fade(0.0, 0.3) * 0.9);
    let note = |when, each| emit(&NOTE).on(when).steady(each).any(2).life(mid(4, 0.9, 1.3)).from(at(wide(1, 0.25), mid(3, 0.5, 0.9), wide(2, 0.42))).fly(up(), mid(3, 0.6, 1.0)).spin(wide(1, 14.0), wide(2, 30.0)).wide(mid(4, 0.2, 0.3)).rainbow(r(3) * 200.0 + 180.0).alpha(fade(0.1, 0.3));
    vec![
        bar(Run, 40.0),
        note(Run, 6.0),
        note(Still, 1.4).from(rim(0.5, mid(3, 0.3, 1.2))),
        note(Air, 9.0).from(feet(0.1)),
        // Un golpe de graves.
        ripple(0xFF3EC8, 3.0),
        ripple(0x2BC8FF, 2.0).life(0.6),
        spray(&NOTE, 8, 3.6).any(2).life(0.8).drag(2.2).wide(0.28).rainbow(r(1) * 360.0).alpha(fade(0.0, 0.3)),
        note(Swim, 11.0).from(wake()).life(0.28).wide(0.15),
    ]
}

fn hearts() -> Vec<Emit> {
    let heart = |when, each| emit(&HEART).on(when).steady(each).looped(8.0).life(mid(4, 0.9, 1.4)).from(at(wide(1, 0.2), mid(3, 0.2, 0.6), wide(2, 0.4))).fly(up(), mid(3, 0.45, 0.85)).spin(wide(1, 14.0), wide(2, 24.0)).wide(grow(0.14, 0.32, 3.0)).alpha(fade(0.08, 0.3));
    let drop = |when, each| emit(&BLOOD).on(when).steady(each).any(4).life(0.7).from(at(wide(1, 0.2), mid(3, 0.4, 0.9), wide(2, 0.4))).pull(-7.0).wide(0.07);
    vec![
        emit(&MIST).any(4).on(Run).steady(14.0).life(mid(3, 0.6, 1.0)).from(feet(0.25)).fly(up(), 0.3).spin(r(2) * 360.0, wide(1, 60.0)).wide(grow(0.4, 1.0, 2.0)).shift(0xA0122A, 0x180308).alpha(fade(0.15, 0.6) * 0.8),
        heart(Run, 9.0).from(back(0.5, 1.15, 0.4)).fly(up(), mid(3, 0.15, 0.45)),
        drop(Run, 12.0),
        heart(Still, 1.6).from(rim(0.5, mid(3, 0.2, 1.0))),
        heart(Air, 9.0).from(feet(0.2)),
        drop(Air, 12.0),
        spray(&HEART, 8, 3.8).looped(10.0).life(0.8).drag(1.6).pull(-2.0).spin(0.0, wide(3, 260.0)).wide(0.3).alpha(fade(0.0, 0.3)),
        spray(&BLOOD, 12, 4.2).any(4).life(0.7).pull(-11.0).wide(0.1),
        heart(Swim, 11.0).from(wake()).life(0.28).wide(0.15),
    ]
}
