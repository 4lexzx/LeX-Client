//! Más estelas, cada una de su mundo: lava, hojas, tinta, telarañas, engranajes, naipes, humo
//! de ninja, luces de neón y petardos.

use super::art::*;
use super::trails::{back, feet, helix, spray, wake};
use super::When::*;
use super::*;

/// Un vaho que se abre y se va, del color que toque.
fn haze(when: When, each: f32, from: u32, to: u32, much: f32) -> Emit {
    emit(&MIST).any(4).on(when).steady(each).life(mid(3, 0.6, 1.0)).from(feet(mid(2, 0.14, 0.4))).fly(up(), 0.35).spin(r(2) * 360.0, wide(1, 60.0)).wide(grow(0.35, 0.95, 1.6)).shift(from, to).alpha(fade(0.15, 0.7) * much)
}

/// Por donde pisas, el suelo se funde.
pub(super) fn lava() -> Vec<Emit> {
    let pool = |when, each| emit(&LAVA).on(when).flat().steady(each).any(4).life(mid(4, 1.5, 2.2)).from(at(0.0, mid(2, 0.035, 0.06), wide(1, 0.14))).spin(r(2) * 360.0, 0.0).wide(grow(0.35, 0.86, 8.0) * mid(2, 0.8, 1.2)).shift(0xFFFFFF, 0x6A3426).alpha(fade(0.0, 0.35));
    let blob = |when, each| emit(&DOT).on(when).glow().steady(each).life(mid(4, 0.4, 0.8)).from(feet(0.1)).fly(toward(r(1) * 360.0, mid(2, 50.0, 85.0)), mid(3, 1.4, 3.0)).pull(-9.0).wide(mid(4, 0.05, 0.11)).shift(0xFFE27A, 0xC22A04);
    vec![
        pool(Run, 8.0),
        emit(&GLOW).on(Run).flat().glow().steady(6.0).life(0.9).from(at(0.0, 0.07, 0.0)).wide(1.0).tint(0xFF6A14).alpha(fade(0.1, 0.7) * 0.5),
        blob(Run, 18.0),
        emit(&ROCK).on(Run).steady(5.0).any(4).life(mid(4, 0.6, 1.0)).from(feet(0.1)).fly(toward(r(1) * 360.0, mid(2, 50.0, 80.0)), mid(3, 1.8, 3.0)).pull(-10.0).lands(0.3, 3.0).spin(r(2) * 360.0, wide(3, 400.0)).wide(mid(4, 0.1, 0.17) * shrink()).tint(0x6A4A42),
        haze(Run, 4.0, 0x3A2A26, 0x14100E, 0.5),
        pool(Still, 0.7).from(disc(0.4, mid(3, 0.035, 0.06))).wide(grow(0.2, 0.5, 8.0)),
        blob(Still, 4.0),
        blob(Air, 20.0),
        emit(&LAVA).on(Leap).flat().any(4).life(2.0).from(at(0.0, 0.05, 0.0)).wide(grow(0.5, 1.6, 7.0)).alpha(fade(0.0, 0.4)),
        spray(&DOT, 16, 4.4).glow().life(mid(4, 0.4, 0.8)).pull(-9.0).wide(0.08).shift(0xFFE27A, 0xC22A04),
        blob(Swim, 20.0).from(wake()).fly(up(), 0.5).pull(0.0).life(0.28).wide(0.06),
    ]
}

/// Un remolino de hojas secas que se posan detrás de ti.
pub(super) fn leaves() -> Vec<Emit> {
    let leaf = |when, each| emit(&LEAF).on(when).steady(each).looped(9.0).life(mid(4, 1.2, 2.0)).from(at(wide(1, 0.4), mid(3, 0.15, 1.2), wide(2, 0.5))).fly(toward(r(1) * 360.0, mid(2, -20.0, 45.0)), mid(3, 0.5, 1.3)).drag(1.1).pull(-1.2).lands(0.0, 6.0).spin(r(2) * 360.0, wide(3, 130.0)).wide(mid(4, 0.15, 0.26) * shrink()).rainbow(r(2) * 46.0 + 2.0);
    vec![
        leaf(Run, 19.0).from(helix(820.0, 0.0, 0.5, 0.74)).fly(up(), wide(3, 0.3)).drag(0.6),
        // Las que ya estaban en el suelo.
        emit(&LEAF).on(Run).flat().steady(7.0).frame(0.0).life(mid(4, 1.4, 2.2)).from(at(0.0, mid(2, 0.03, 0.05), wide(1, 0.4))).spin(r(3) * 360.0, 0.0).wide(mid(4, 0.16, 0.26) * shrink()).rainbow(r(2) * 46.0),
        haze(Run, 5.0, 0xD8B06A, 0x6A4A28, 0.3),
        leaf(Still, 1.8).from(at(wide(1, 0.6), mid(3, 0.6, 1.0), wide(2, 0.6))).fly(up(), 0.0),
        leaf(Air, 14.0),
        spray(&LEAF, 16, 3.8).looped(13.0).life(mid(4, 0.9, 1.5)).drag(1.8).pull(-2.0).lands(0.0, 6.0).spin(r(3) * 360.0, wide(2, 200.0)).wide(mid(4, 0.18, 0.28) * shrink()).rainbow(r(2) * 46.0),
        leaf(Swim, 11.0).from(wake()).fly(up(), 0.2).life(0.28).wide(0.12),
    ]
}

/// Brochazos de tinta en el suelo, gotas y, de vez en cuando, el sello rojo.
pub(super) fn ink() -> Vec<Emit> {
    const BLACK: u32 = 0x15151D;
    let drop = |when, each| emit(&BLOOD).on(when).steady(each).any(4).life(mid(4, 0.5, 0.9)).from(feet(mid(3, 0.1, 0.6))).fly(toward(r(1) * 360.0, mid(2, 20.0, 75.0)), mid(3, 0.8, 2.2)).pull(-8.0).wide(mid(4, 0.05, 0.12)).tint(BLACK).alpha(fade(0.0, 0.25));
    vec![
        emit(&STROKE).on(Run).flat().steady(6.0).any(4).life(mid(4, 1.4, 2.2)).from(at(0.0, mid(2, 0.03, 0.05), wide(1, 0.18))).spin(r(3) * 360.0, 0.0).wide(mid(2, 0.75, 1.15)).alpha(fade(0.0, 0.35) * 0.95),
        emit(&SPLAT).on(Run).flat().steady(3.0).any(4).life(mid(4, 1.4, 2.0)).from(at(0.0, mid(2, 0.03, 0.05), wide(1, 0.24))).spin(r(3) * 360.0, 0.0).wide(grow(0.2, 0.44, 6.0)).tint(BLACK).alpha(fade(0.0, 0.35)),
        emit(&SEAL).on(Run).flat().steady(0.9).life(2.2).from(at(-0.2, 0.06, wide(1, 0.3))).spin(wide(2, 14.0), 0.0).wide(0.3).alpha(fade(0.04, 0.3)),
        drop(Run, 22.0),
        haze(Run, 8.0, 0x2A2A38, 0x08080E, 0.5),
        emit(&STROKE).on(Still).flat().steady(0.6).any(4).life(1.8).from(disc(0.4, mid(3, 0.03, 0.05))).spin(r(3) * 360.0, 0.0).wide(0.6).alpha(fade(0.04, 0.35) * 0.95),
        drop(Still, 3.0),
        drop(Air, 20.0),
        // Un golpe de pincel en redondo.
        emit(&SPLAT).on(Leap).flat().any(4).life(1.9).from(at(0.0, 0.05, 0.0)).wide(grow(0.4, 1.3, 7.0)).tint(BLACK).alpha(fade(0.0, 0.4)),
        emit(&STROKE).on(Leap).flat().burst(5).any(4).life(mid(4, 0.9, 1.4)).from(rim(0.55, mid(3, 0.05, 0.08))).spin(r(1) * 360.0, 0.0).wide(0.8).alpha(fade(0.0, 0.4)),
        spray(&BLOOD, 16, 4.4).any(4).life(mid(4, 0.5, 0.9)).pull(-11.0).wide(mid(3, 0.06, 0.13)).tint(BLACK),
        haze(Swim, 18.0, 0x20202C, 0x08080E, 0.8).from(wake()).life(0.28).wide(grow(0.14, 0.32, 1.0)),
    ]
}

/// Se teje una red donde pisas, y salen sus dueñas.
pub(super) fn webs() -> Vec<Emit> {
    let web = |when, each| emit(&WEB).on(when).flat().steady(each).life(mid(4, 1.4, 2.1)).from(at(0.0, mid(2, 0.03, 0.06), wide(1, 0.16))).spin(r(3) * 360.0, 0.0).wide(mid(2, 0.75, 1.15)).frame(sprout(14.0, 2.4)).alpha(fade(0.0, 0.3) * 0.9);
    let bug = |when, each: f32| emit(&SPIDER).on(when).steady(each).looped(11.0).life(mid(4, 0.9, 1.4)).from(at(wide(3, 0.2), 0.1, wide(2, 0.4))).fly(toward(r(1) * 360.0, 0.0), mid(3, 0.4, 1.0)).wide(mid(4, 0.17, 0.27) * shrink());
    let thread = |when, each| emit(&DOT).on(when).steady(each).life(mid(4, 0.6, 1.2)).from(at(wide(1, 0.4), mid(3, 0.3, 0.8), wide(2, 0.5))).fly(toward(r(1) * 360.0, 20.0), 0.2).spin(r(2) * 360.0, wide(3, 60.0)).size(0.016, mid(4, 0.2, 0.5)).tint(0xE8ECF4).alpha(fade(0.2, 0.5) * 0.7);
    vec![
        web(Run, 5.0),
        bug(Run, 4.0),
        thread(Run, 14.0),
        haze(Run, 6.0, 0x5A4A72, 0x181022, 0.5),
        web(Still, 0.5).from(disc(0.3, 0.04)).wide(0.8),
        bug(Still, 0.8).from(rim(0.4, 0.1)),
        thread(Still, 2.0),
        thread(Air, 18.0).from(feet(mid(3, 0.0, 0.7))),
        emit(&WEB).on(Leap).flat().life(1.8).from(at(0.0, 0.05, 0.0)).wide(1.9).frame(sprout(16.0, 2.4)).alpha(fade(0.0, 0.3)),
        emit(&SPIDER).on(Leap).burst(6).looped(14.0).life(mid(4, 0.7, 1.1)).from(rim(0.3, 0.1)).fly(toward(r(1) * 360.0, 0.0), mid(3, 1.0, 1.8)).wide(shrink() * 0.24),
        thread(Swim, 20.0).from(wake()).life(0.28).size(0.012, 0.2),
    ]
}

/// El suelo es una máquina: ruedas dentadas, vapor y chispas.
pub(super) fn gears() -> Vec<Emit> {
    let steam = |when, each| haze(when, each, 0xF4F4F8, 0x9AA2AE, 0.55).fly(up(), mid(4, 0.5, 1.2));
    let spark = |when, each| emit(&DOT).on(when).glow().steady(each).life(mid(4, 0.25, 0.6)).from(feet(0.1)).fly(toward(r(1) * 360.0, mid(2, 15.0, 70.0)), mid(3, 1.4, 3.2)).pull(-8.0).wide(mid(4, 0.03, 0.055)).shift(0xFFF4B8, 0xFF6A14);
    vec![
        emit(&GEAR).on(Run).flat().steady(8.0).looped(10.0).life(mid(4, 0.9, 1.5)).from(at(wide(3, 0.1), mid(2, 0.03, 0.07), wide(1, 0.4))).wide(clamp(age() * 9.0, 0.0, 1.0) * shrink() * mid(2, 0.4, 0.85)),
        emit(&GEAR).on(Run).steady(5.0).looped(16.0).life(mid(4, 0.8, 1.2)).from(feet(0.1)).fly(toward(r(1) * 360.0, mid(2, 50.0, 80.0)), mid(3, 2.2, 3.4)).pull(-11.0).lands(0.35, 3.0).wide(mid(4, 0.14, 0.24) * shrink()).solid(),
        steam(Run, 12.0),
        spark(Run, 14.0),
        emit(&GEAR).on(Still).flat().steady(0.9).looped(7.0).life(1.6).from(disc(0.45, mid(3, 0.03, 0.06))).wide(clamp(age() * 6.0, 0.0, 1.0) * shrink() * 0.5),
        steam(Still, 2.0).from(rim(0.35, 0.1)).fly(up(), mid(4, 0.25, 0.6)),
        steam(Air, 12.0),
        spark(Air, 16.0),
        emit(&GEAR).on(Leap).flat().looped(16.0).life(1.0).from(at(0.0, 0.05, 0.0)).wide(clamp(age() * 8.0, 0.0, 1.0) * shrink() * 1.8),
        spray(&GEAR, 7, 4.0).looped(18.0).life(mid(4, 0.8, 1.2)).pull(-12.0).lands(0.35, 3.0).wide(mid(4, 0.16, 0.26) * shrink()).solid(),
        spray(&DOT, 14, 4.6).glow().life(mid(4, 0.3, 0.6)).pull(-9.0).wide(0.05).shift(0xFFF4B8, 0xFF6A14),
        steam(Swim, 18.0).from(wake()).life(0.28).wide(grow(0.12, 0.28, 1.0)),
    ]
}

/// Se te van cayendo las cartas: ases de corazones y de picas.
pub(super) fn cards() -> Vec<Emit> {
    let card = |when, each| emit(&CARD).on(when).steady(each).looped(15.0).life(mid(4, 1.0, 1.5)).from(at(wide(1, 0.2), mid(3, 0.3, 0.9), wide(2, 0.4))).fly(toward(r(1) * 360.0, mid(2, 20.0, 75.0)), mid(3, 1.0, 2.4)).drag(1.0).pull(-4.0).lands(0.0, 6.0).spin(wide(3, 40.0), wide(2, 160.0)).wide(mid(4, 0.17, 0.24) * shrink()).solid();
    vec![
        card(Run, 13.0).from(back(0.55, 1.15, 0.3)).fly(toward(r(1) * 360.0, mid(2, 30.0, 80.0)), mid(3, 0.8, 1.9)),
        // Las que quedan boca arriba.
        emit(&CARD).on(Run).flat().steady(6.0).frame(floor(r(3) * 1.99) * 8.0).life(mid(4, 1.4, 2.2)).from(at(0.0, mid(2, 0.03, 0.06), wide(1, 0.4))).spin(r(4) * 360.0, 0.0).wide(shrink() * 0.24).solid(),
        emit(&STAR4).on(Run).glow().steady(9.0).looped(9.0).life(0.5).from(at(wide(1, 0.35), mid(3, 0.05, 0.9), wide(2, 0.45))).wide(mid(4, 0.1, 0.2)).tint(0xFFE07A),
        card(Still, 1.4).from(rim(0.35, mid(3, 0.5, 0.9))).fly(up(), 0.2),
        card(Air, 11.0),
        spray(&CARD, 13, 4.2).looped(18.0).life(mid(4, 0.9, 1.4)).drag(1.6).pull(-5.0).lands(0.0, 6.0).spin(wide(3, 60.0), wide(2, 240.0)).wide(shrink() * 0.22).solid(),
        card(Swim, 10.0).from(wake()).fly(up(), 0.2).pull(0.0).life(0.28).wide(0.12),
    ]
}

/// Desapareces entre el humo y dejas estrellas clavadas.
pub(super) fn ninja() -> Vec<Emit> {
    let puff = |when, each| emit(&SMOKE).on(when).steady(each).life(mid(3, 0.6, 1.0)).from(feet(mid(3, 0.14, 0.34))).fly(toward(r(1) * 360.0, mid(2, 10.0, 70.0)), mid(4, 0.3, 0.9)).drag(1.2).spin(r(2) * 360.0, wide(1, 60.0)).wide(grow(0.3, 0.8, 2.0)).shift(0xE4E6EE, 0x7A7E8E).alpha(fade(0.05, 0.6) * 0.8);
    let star = |when, each| emit(&SHURIKEN).on(when).steady(each).looped(26.0).life(mid(4, 0.5, 0.8)).from(feet(mid(3, 0.2, 0.8))).fly(toward(r(1) * 360.0, mid(2, 0.0, 20.0)), mid(3, 2.4, 4.4)).drag(0.8).pull(-3.0).wide(mid(4, 0.13, 0.2) * shrink()).solid();
    vec![
        puff(Run, 20.0),
        star(Run, 5.0),
        emit(&SHURIKEN).on(Run).flat().steady(4.0).any(4).life(mid(4, 1.2, 1.9)).from(at(0.0, mid(2, 0.04, 0.06), wide(1, 0.45))).spin(r(3) * 360.0, 0.0).wide(shrink() * 0.2).solid(),
        // Papeles con un signo, que se consumen.
        emit(&GLYPH).on(Run).steady(5.0).any(2).life(mid(4, 0.6, 1.0)).from(at(wide(1, 0.3), mid(3, 0.1, 0.7), wide(2, 0.4))).fly(up(), 0.5).spin(wide(1, 20.0), wide(3, 60.0)).wide(0.13).shift(0xFF5A4A, 0x5A0A10).alpha(fade(0.05, 0.4)),
        puff(Still, 4.0).from(rim(0.34, 0.12)).wide(grow(0.2, 0.5, 2.0)),
        star(Still, 0.5).from(rim(0.3, 0.2)).fly(toward(r(1) * 360.0, 0.0), 0.8).pull(0.0),
        puff(Air, 20.0),
        star(Air, 6.0),
        // La bomba de humo.
        emit(&SMOKE).on(Leap).burst(18).life(mid(4, 0.6, 1.0)).from(rim(0.2, 0.2)).fly(toward(r(1) * 360.0, mid(2, 0.0, 40.0)), mid(3, 1.6, 3.6)).drag(3.4).spin(r(3) * 360.0, wide(2, 70.0)).wide(grow(0.4, 1.0, 2.0)).shift(0xF0F2F8, 0x6A6E7E).alpha(fade(0.0, 0.6) * 0.9),
        spray(&SHURIKEN, 8, 5.0).looped(28.0).fly(toward(r(1) * 360.0, mid(2, 2.0, 14.0)), 5.0).life(0.55).drag(1.0).wide(shrink() * 0.2).solid(),
        puff(Swim, 20.0).from(wake()).life(0.28).wide(grow(0.12, 0.28, 1.0)),
    ]
}

/// Moto de neón: los raíles van aparte ([`super::glow::neon`]); esto son las chispas que saltan
/// de ellos.
pub(super) fn neon() -> Vec<Emit> {
    const LEFT: u32 = 0x5CF0FF;
    const RIGHT: u32 = 0xFF6CCB;
    let chip = |when, each, color: u32, side: f32| emit(&GLOW).on(when).glow().steady(each).life(mid(4, 0.35, 0.7)).from(at(wide(1, 0.2), mid(3, 0.03, 0.12), side)).fly(toward(r(1) * 360.0, mid(2, 25.0, 85.0)), mid(3, 0.4, 1.3)).pull(-1.6).wide(mid(4, 0.05, 0.11) * shrink()).tint(color).alpha(fade(0.05, 0.5));
    vec![
        chip(Run, 9.0, LEFT, -0.14),
        chip(Run, 9.0, RIGHT, 0.14),
        chip(Still, 1.5, LEFT, 0.0).from(rim(0.32, 0.04)),
        chip(Still, 1.5, RIGHT, 0.0).from(rim(0.32, 0.04)),
        chip(Air, 9.0, LEFT, -0.14),
        chip(Air, 9.0, RIGHT, 0.14),
        spray(&GLOW, 12, 3.2).glow().life(mid(4, 0.3, 0.6)).drag(2.0).wide(shrink() * 0.12).tint(LEFT),
        spray(&GLOW, 12, 2.6).glow().life(mid(4, 0.3, 0.6)).drag(2.0).wide(shrink() * 0.12).tint(RIGHT),
        chip(Swim, 14.0, LEFT, 0.0).from(wake()).fly(up(), 0.3).life(0.28),
    ]
}

/// Una traca detrás de ti: fogonazos, chispas y papelitos rojos.
pub(super) fn crackers() -> Vec<Emit> {
    let paper = |when, each| emit(&PAPER).on(when).steady(each).looped(14.0).life(mid(4, 0.9, 1.5)).from(feet(0.12)).fly(toward(r(1) * 360.0, mid(2, 40.0, 85.0)), mid(3, 1.6, 3.4)).drag(1.6).pull(-4.5).lands(0.0, 8.0).spin(r(2) * 360.0, wide(3, 300.0)).wide(mid(4, 0.05, 0.1) * shrink()).solid();
    let bang = |when, each| emit(&BURST).on(when).steady(each).life(0.18).from(at(wide(3, 0.2), mid(1, 0.1, 0.3), wide(2, 0.34))).spin(r(4) * 360.0, 0.0).wide(mid(3, 0.34, 0.6)).shift(0xFFFFFF, 0xFFB040);
    let spark = |when, each| emit(&DOT).on(when).glow().steady(each).life(mid(4, 0.25, 0.55)).from(feet(0.14)).fly(toward(r(1) * 360.0, mid(2, 5.0, 80.0)), mid(3, 1.6, 3.8)).pull(-6.0).wide(mid(4, 0.03, 0.055)).shift(0xFFF8C8, 0xFF7A18);
    vec![
        paper(Run, 28.0),
        // La alfombra roja que queda.
        emit(&PAPER).on(Run).flat().steady(14.0).frame(floor(r(1) * 1.999)).life(mid(4, 1.4, 2.2)).from(at(wide(3, 0.2), mid(2, 0.03, 0.05), wide(1, 0.44))).spin(r(3) * 360.0, 0.0).wide(shrink() * 0.09).solid(),
        bang(Run, 9.0),
        spark(Run, 18.0),
        haze(Run, 6.0, 0xD8D4D0, 0x6A6460, 0.4),
        paper(Still, 3.0).fly(toward(r(1) * 360.0, mid(2, 50.0, 85.0)), mid(3, 1.0, 1.8)),
        bang(Still, 1.0).from(rim(0.4, 0.15)).wide(0.3),
        paper(Air, 20.0),
        spark(Air, 16.0),
        emit(&BURST).on(Leap).burst(5).life(mid(4, 0.16, 0.3)).from(rim(mid(2, 0.2, 0.7), mid(3, 0.15, 0.5))).spin(r(4) * 360.0, 0.0).wide(mid(3, 0.5, 0.95)).shift(0xFFFFFF, 0xFFB040),
        spray(&PAPER, 30, 5.0).looped(15.0).life(mid(4, 0.9, 1.5)).drag(1.8).pull(-5.0).lands(0.0, 8.0).spin(r(3) * 360.0, wide(2, 400.0)).wide(mid(4, 0.06, 0.1) * shrink()).solid(),
        paper(Swim, 22.0).from(wake()).fly(up(), 0.4).pull(0.0).life(0.28).wide(0.05),
    ]
}
