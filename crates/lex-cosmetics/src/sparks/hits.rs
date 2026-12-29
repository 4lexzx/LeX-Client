//! Lo que salta donde pegas: rápido y sin tapar a quien tienes delante.

use super::art::*;
use super::*;

const fn hit(id: &'static str, name: &'static str, lasts: f32, peak: f32, parts: fn() -> Vec<Emit>) -> Spark {
    Spark { id, name, lasts, peak, room: [2.6, 2.6], front: 0.45, parts }
}
pub static ALL: &[Spark] = &[
    hit("hit-impact", "Impacto", 0.6, 0.08, impact),
    hit("hit-slash", "Tajo", 0.6, 0.11, slash),
    hit("hit-claws", "Garras", 0.6, 0.17, claws),
    hit("hit-bolt", "Descarga", 0.6, 0.06, bolt),
    hit("hit-blood", "Sangre", 0.8, 0.13, blood),
    hit("hit-skull", "Calavera", 0.65, 0.3, skull),
    hit("hit-ice", "Hielo roto", 0.7, 0.12, ice),
    hit("hit-sparks", "Chispas", 0.7, 0.13, sparks),
    hit("hit-pixels", "Píxeles", 0.7, 0.15, pixels),
    hit("hit-daze", "Aturdido", 0.95, 0.45, daze),
];

/// A la altura del pecho.
const CHEST: f32 = 1.15;
fn chest() -> [M; 3] {
    at(0.0, CHEST, 0.0)
}
fn all_around() -> [M; 3] {
    toward(r(1) * 360.0, wide(2, 70.0))
}
/// Trocitos que salen despedidos y caen.
fn bits(art: &'static Art, n: u32, speed: f32) -> Emit {
    emit(art).burst(n).life(mid(4, 0.3, 0.6)).from(chest()).fly(all_around(), mid(3, speed * 0.4, speed)).drag(1.6).pull(-9.0)
}

fn impact() -> Vec<Emit> {
    vec![
        flash(0xFFB040, 2.2, 0.16, CHEST),
        emit(&BURST).life(0.28).from(chest()).spin(e(1) * 360.0, 0.0).wide(1.45),
        hoop(0xFFA030, 2.1, 0.26, CHEST),
        bits(&CRIT, 8, 6.0).spin(0.0, wide(3, 400.0)).wide(mid(4, 0.16, 0.28)),
        bits(&DOT, 14, 7.0).glow().wide(mid(4, 0.05, 0.08)).shift(0xFFF6C0, 0xFF5A10),
    ]
}
fn slash() -> Vec<Emit> {
    vec![
        emit(&SLASH).life(0.27).from(chest()).spin(e(1) * 50.0 - 55.0, 0.0).wide(2.1),
        // De vuelta, cruzado.
        emit(&SLASH).wait(0.09).life(0.24).from(chest()).spin(e(1) * 50.0 + 195.0, 0.0).wide(1.8),
        emit(&FLARE).glow().life(0.13).from(chest()).spin(45.0, 0.0).wide(1.15).tint(0x8FC4FF),
        flash(0x5AA8FF, 1.9, 0.16, CHEST),
        bits(&STAR4, 7, 4.5).glow().pull(-2.0).wide(mid(4, 0.14, 0.26)).tint(0xCFEBFF),
        bits(&DOT, 16, 7.5).glow().wide(mid(4, 0.04, 0.07)).shift(0xFFFFFF, 0x3E95FF),
    ]
}

fn claws() -> Vec<Emit> {
    vec![
        emit(&CLAW).life(0.42).from(chest()).spin(e(1) * 36.0 - 18.0, 0.0).wide(1.6),
        flash(0xFF1C28, 1.8, 0.2, CHEST),
        bits(&BLOOD, 12, 4.5).any(4).pull(-12.0).wide(mid(3, 0.08, 0.15)),
        bits(&DOT, 10, 5.0).glow().wide(0.055).shift(0xFF9A90, 0xC00818),
    ]
}
fn bolt() -> Vec<Emit> {
    vec![
        flash(0x4FA6FF, 2.8, 0.16, CHEST),
        emit(&BOLT).upright().life(0.2).from(at(0.0, 1.75, 0.0)).size(0.62, 2.6),
        // Le recorre el cuerpo.
        emit(&ARC).burst(6).looped(26.0).life(mid(4, 0.14, 0.42)).from(at(wide(1, 0.4), mid(2, 0.2, 1.9), wide(3, 0.4))).spin(r(4) * 360.0, 0.0).wide(mid(3, 0.3, 0.56)),
        bits(&DOT, 20, 7.0).glow().wide(mid(4, 0.04, 0.075)).shift(0xFFFFFF, 0x2A7BFF),
        hoop(0x7FC4FF, 2.0, 0.24, CHEST),
    ]
}
fn blood() -> Vec<Emit> {
    vec![
        emit(&SPLAT).any(4).life(0.24).from(chest()).spin(e(1) * 360.0, 0.0).wide(grow(0.7, 1.5, 3.0)).alpha(fade(0.0, 0.5)),
        bits(&BLOOD, 24, 6.0).any(4).life(mid(4, 0.45, 0.8)).pull(-14.0).lands(0.0, 14.0).wide(mid(3, 0.09, 0.19)),
        emit(&SMOKE).burst(4).life(0.4).from(chest()).fly(all_around(), 1.6).drag(3.0).wide(grow(0.4, 1.0, 2.0)).tint(0x9A0E18).alpha(fade(0.0, 0.8) * 0.6),
        emit(&SPLAT).flat().any(4).life(0.8).from(at(0.0, 0.05, 0.0)).wide(grow(0.3, 1.1, 5.0)).alpha(fade(0.0, 0.5)),
    ]
}
fn skull() -> Vec<Emit> {
    vec![
        flash(0x1FB8B4, 2.0, 0.3, 1.3),
        emit(&SOULFLAME).burst(12).life(mid(4, 0.25, 0.5)).from(rim(0.42, mid(2, 0.3, 0.9))).fly(toward(r(1) * 360.0, mid(3, 10.0, 60.0)), mid(3, 1.0, 2.4)).drag(2.0).wide(mid(4, 0.2, 0.36)),
        hoop(0x45E6DA, 2.2, 0.3, 1.3),
        emit(&SKULL).looped(14.0).life(0.6).from(at(0.0, 1.25, 0.0)).fly(up(), 4.4).drag(3.6).wide(grow(0.3, 1.0, 5.0)).alpha(fade(0.0, 0.35)),
    ]
}

fn ice() -> Vec<Emit> {
    vec![
        // Se agrieta y revienta.
        emit(&CRACK).glow().life(0.3).from(chest()).spin(e(1) * 360.0, 0.0).wide(1.8).frame(clamp(age() * 40.0, 0.0, 3.5)).tint(0xA8E4FF).alpha(fade(0.0, 0.6)),
        flash(0x6FC4FF, 2.0, 0.16, CHEST),
        bits(&SHARD, 20, 6.0).any(4).life(mid(4, 0.4, 0.7)).pull(-12.0).spin(r(3) * 360.0, wide(1, 600.0)).wide(mid(4, 0.16, 0.36)),
        bits(&SNOW, 8, 2.6).any(4).pull(-2.0).spin(0.0, wide(1, 200.0)).wide(mid(4, 0.16, 0.26)).alpha(fade(0.0, 0.4)),
        emit(&SMOKE).burst(4).life(0.45).from(chest()).fly(all_around(), 1.2).drag(3.0).wide(grow(0.4, 1.0, 2.0)).tint(0xCDEBFF).alpha(fade(0.0, 0.9) * 0.42),
    ]
}
fn sparks() -> Vec<Emit> {
    vec![
        emit(&FLARE).glow().life(0.2).from(chest()).wide(2.3).tint(0xFFE2A0),
        flash(0xFF9A30, 2.0, 0.16, CHEST),
        bits(&DOT, 44, 10.0).glow().life(mid(4, 0.3, 0.7)).drag(2.4).pull(-13.0).lands(0.4, 3.0).wide(mid(4, 0.035, 0.075)).shift(0xFFFDE0, 0xFF6A0A).alpha(fade(0.0, 0.2)),
        bits(&STAR4, 8, 4.0).glow().looped(16.0).wide(mid(4, 0.12, 0.22)).tint(0xFFC860),
    ]
}
fn pixels() -> Vec<Emit> {
    // Dos colores: cada píxel, uno.
    let neon = |e: Emit| {
        let mut e = e;
        let k = floor(r(1) * 2.99);
        e.tint = [clamp(&k * 0.9 + 0.08, 0.0, 1.0), clamp(1.0 - &k * 0.55, 0.15, 1.0), M::N(1.0), e.tint[3].clone()];
        e
    };
    vec![
        neon(bits(&DOT, 40, 5.5)).life(mid(4, 0.35, 0.7)).drag(3.2).pull(-2.5).wide(floor(mid(3, 1.0, 3.99)) * 0.065 * clamp((1.0 - t()) * 3.0, 0.0, 1.0)),
        // Franjas que se descolocan.
        neon(emit(&DOT).burst(9)).glow().life(mid(4, 0.12, 0.34)).from(at(wide(1, 0.3), mid(2, 0.3, 1.9), wide(3, 0.3))).size(mid(3, 0.35, 1.3), 0.06),
        flash(0xC060FF, 1.8, 0.16, CHEST),
        hoop(0x40E0FF, 1.9, 0.24, CHEST),
    ]
}
fn daze() -> Vec<Emit> {
    let round = |n: u32, art: &'static Art, wide: f32| {
        let a = r(1) * 0.0 + floor(r(2) * n as f32) * (360.0 / n as f32) + age() * 400.0;
        emit(art).looped(12.0).life(0.95).path(at(cos(&a) * 0.5, 2.08 + sin(age() * 700.0 + r(3) * 360.0) * 0.05, sin(&a) * 0.5)).wide(wide).alpha(fade(0.06, 0.2))
    };
    vec![
        emit(&BURST).life(0.24).from(at(0.0, 1.62, 0.0)).spin(e(1) * 360.0, 0.0).wide(1.1),
        round(6, &STAR, 0.36).burst(6),
        round(9, &STAR4, 0.17).burst(9).glow().tint(0xFFE070),
        emit(&RING).flat().glow().frame(4.0).life(0.95).from(at(0.0, 2.08, 0.0)).wide(1.5).tint(0xFFC040).alpha(fade(0.1, 0.3) * 0.5),
        bits(&CRIT, 6, 4.5).wide(0.2),
    ]
}
