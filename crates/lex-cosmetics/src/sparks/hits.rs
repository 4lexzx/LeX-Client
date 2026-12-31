//! Lo que salta donde pegas: rápido y sin tapar a quien tienes delante.

use super::art::*;
use super::*;

const fn hit(id: &'static str, name: &'static str, lasts: f32, peak: f32, parts: fn() -> Vec<Emit>) -> Spark {
    Spark { id, name, lasts, peak, room: [2.6, 2.6], near: true, parts, light: None }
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
    // Los de las armas: cada juego trae el suyo.
    hit("hit-dragon", "Mordisco de dragón", 0.65, 0.22, dragon),
    hit("hit-shogun", "Corte de tinta", 0.65, 0.12, shogun),
    hit("hit-reaper", "Siega", 0.85, 0.16, reaper),
    hit("hit-kraken", "Latigazo", 0.8, 0.3, kraken),
    hit("hit-frost", "Copo roto", 0.75, 0.2, frost),
    hit("hit-neon", "Hexágono", 0.6, 0.13, neon),
    hit("hit-seraph", "Cruz de luz", 1.0, 0.12, seraph),
    hit("hit-galaxy", "Supernova", 0.65, 0.22, galaxy),
];

/// A la altura del pecho: lo que hay del suelo del efecto al sitio del golpe.
pub const CHEST: f32 = 1.15;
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
        // De vuelta, cruzado: tarda un poco en verse.
        emit(&SLASH).life(0.33).from(chest()).spin(e(1) * 50.0 + 195.0, 0.0).wide(clamp((age() - 0.09) * 200.0, 0.0, 1.0) * 1.8).frame(clamp((age() - 0.09) * (SLASH.frames as f32 / 0.24), 0.0, SLASH.frames as f32 - 0.1)),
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
        flash(0x4FA6FF, 2.8, 0.2, CHEST),
        emit(&BOLT).upright().life(0.28).from(at(0.0, 1.75, 0.0)).size(0.62, 2.6),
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
    vec![
        emit(&BURST).life(0.24).from(at(0.0, 1.3, 0.0)).spin(e(1) * 360.0, 0.0).wide(1.1),
        // Las estrellas dan vueltas alrededor de la cabeza.
        emit(&DIZZY).looped(15.0).life(0.95).from(at(0.0, 1.62, 0.0)).wide(1.5).alpha(fade(0.06, 0.2)),
        bits(&CRIT, 6, 4.5).wide(0.2),
    ]
}

// --- los de las armas ---

fn dragon() -> Vec<Emit> {
    vec![
        emit(&BITE).life(0.44).from(chest()).wide(1.75),
        flash(0xFF5A10, 2.4, 0.22, CHEST),
        // La llamarada de la boca.
        emit(&FLAME).burst(16).life(mid(4, 0.26, 0.55)).from(at(wide(1, 0.45), mid(2, 0.9, 1.4), wide(3, 0.45))).fly(toward(r(1) * 360.0, mid(3, 10.0, 70.0)), mid(3, 0.8, 2.6)).drag(2.0).wide(mid(4, 0.22, 0.44)),
        bits(&DOT, 22, 8.0).glow().wide(mid(4, 0.04, 0.08)).shift(0xFFF0A0, 0xE02A04),
        emit(&SMOKE).burst(4).life(0.6).from(at(0.0, 1.3, 0.0)).fly(all_around(), 1.3).drag(2.6).pull(1.4).wide(grow(0.3, 0.9, 2.0)).tint(0x2A2230).alpha(fade(0.0, 0.8) * 0.7),
    ]
}
fn shogun() -> Vec<Emit> {
    vec![
        // El sol rojo, detrás.
        emit(&HALO).life(0.34).from(chest()).wide(grow(1.2, 1.9, 3.0)).tint(0xD81820).alpha(fade(0.0, 0.5) * 0.85),
        emit(&INK).life(0.36).from(chest()).spin(e(1) * 40.0 - 60.0, 0.0).wide(2.3),
        emit(&INK).life(0.42).from(chest()).spin(e(1) * 40.0 + 200.0, 0.0).wide(clamp((age() - 0.1) * 200.0, 0.0, 1.0) * 1.9).frame(clamp((age() - 0.1) * (INK.frames as f32 / 0.31), 0.0, INK.frames as f32 - 0.1)),
        // Gotas de tinta y de rojo.
        bits(&BLOOD, 14, 6.0).any(4).pull(-12.0).lands(0.0, 14.0).wide(mid(3, 0.08, 0.17)).tint(0x2A1416),
        bits(&DOT, 12, 6.5).wide(mid(4, 0.05, 0.08)).shift(0xFF4A38, 0x8A0A12),
    ]
}
fn reaper() -> Vec<Emit> {
    vec![
        flash(0x20D060, 2.2, 0.26, CHEST),
        emit(&REAP).life(0.38).from(chest()).spin(e(1) * 60.0 - 40.0, 0.0).wide(2.5),
        // Un alma que se le escapa.
        emit(&GHOST).looped(12.0).life(0.8).from(at(0.0, 1.2, 0.0)).fly(toward(e(2) * 360.0, 74.0), 2.2).drag(0.8).wide(grow(0.35, 0.95, 3.0)).tint(0xB4FFB0).alpha(fade(0.05, 0.5)),
        emit(&SOULFLAME).burst(10).life(mid(4, 0.3, 0.6)).from(rim(0.45, mid(2, 0.3, 1.2))).fly(toward(r(1) * 360.0, mid(3, 20.0, 70.0)), mid(3, 0.8, 2.0)).drag(2.0).wide(mid(4, 0.18, 0.32)).tint(0xA8FFA0),
        bits(&DOT, 12, 5.0).glow().pull(1.5).wide(mid(4, 0.04, 0.07)).shift(0xF4FFE8, 0x18B050),
    ]
}
fn kraken() -> Vec<Emit> {
    let arm = |art: &'static Art, side: f32| emit(art).upright().looped(15.0).life(0.62).from(at(0.0, 0.62, side * 0.72)).wide(clamp(age() * 9.0, 0.0, 1.0) * 1.15 * shrink()).tint(0xE0A0C8);
    vec![
        emit(&SPLASH).upright().life(0.46).from(at(0.0, 0.95, 0.0)).wide(2.3).tint(0xB0FFF0),
        flash(0x18C8B4, 2.0, 0.2, CHEST),
        arm(&TENTACLE, -1.0),
        arm(&TENTACLE_LEFT, 1.0),
        bits(&DROP, 14, 6.0).pull(-13.0).lands(0.0, 14.0).wide(mid(3, 0.09, 0.16)).tint(0xA0FFE8),
        bits(&BUBBLE, 9, 2.4).any(4).life(mid(4, 0.4, 0.8)).pull(1.6).wide(mid(4, 0.12, 0.24)).alpha(fade(0.0, 0.3)),
        hoop(0x40E8D0, 2.2, 0.3, 0.9),
    ]
}
fn frost() -> Vec<Emit> {
    vec![
        emit(&FLAKE).life(0.5).from(chest()).spin(e(1) * 60.0, 40.0).wide(2.0),
        flash(0x6FC4FF, 2.1, 0.2, CHEST),
        // Agujas que brotan a sus pies.
        emit(&SPIKE).upright().solid().burst(5).life(0.6).from(rim(mid(2, 0.4, 0.75), 0.42)).frame(sprout(30.0, 4.0) + floor(r(3) * 2.99) * 5.0).wide(mid(4, 0.3, 0.46)),
        bits(&SHARD, 14, 5.6).any(4).life(mid(4, 0.4, 0.7)).pull(-11.0).spin(r(3) * 360.0, wide(1, 600.0)).wide(mid(4, 0.14, 0.3)),
        bits(&SNOW, 10, 2.4).any(4).pull(-1.6).spin(0.0, wide(1, 200.0)).wide(mid(4, 0.14, 0.24)).alpha(fade(0.0, 0.4)),
    ]
}
fn neon() -> Vec<Emit> {
    vec![
        emit(&HEX).life(0.38).from(chest()).spin(e(1) * 60.0, 90.0).wide(2.1),
        emit(&HEX).glow().life(0.3).wait(0.0).from(chest()).spin(e(1) * 60.0 + 30.0, -120.0).wide(1.15),
        flash(0x30D8FF, 2.0, 0.16, CHEST),
        bits(&HEX, 10, 4.6).frame(1.0).pull(-3.0).spin(r(3) * 360.0, wide(1, 500.0)).wide(mid(4, 0.12, 0.26) * shrink()),
        // Tiras de luz que salen a los lados.
        emit(&DOT).burst(10).glow().life(mid(4, 0.12, 0.3)).from(at(wide(1, 0.3), mid(2, 0.4, 1.9), wide(3, 0.4))).size(mid(3, 0.4, 1.5), 0.045).shift(0xFFFFFF, 0xA030FF),
    ]
}
fn seraph() -> Vec<Emit> {
    vec![
        flash(0xFFD860, 2.8, 0.26, CHEST),
        emit(&CROSS).upright().glow().life(0.42).from(at(0.0, 1.2, 0.0)).wide(1.7),
        hoop(0xFFE08A, 2.3, 0.34, CHEST),
        // Plumas que se quedan cayendo.
        emit(&PLUME).burst(9).any(4).life(mid(4, 0.6, 0.95)).from(chest()).fly(all_around(), mid(3, 1.8, 3.6)).drag(3.4).pull(-1.3).spin(r(3) * 360.0, wide(1, 160.0)).wide(mid(4, 0.13, 0.22)).alpha(fade(0.0, 0.3)),
        bits(&STAR4, 9, 4.0).glow().looped(16.0).pull(-1.0).wide(mid(4, 0.12, 0.24)).tint(0xFFE9A0),
    ]
}
fn galaxy() -> Vec<Emit> {
    vec![
        emit(&SPIRAL).life(0.55).from(chest()).spin(e(1) * 360.0, -160.0).wide(2.1),
        flash(0xA050FF, 2.6, 0.22, CHEST),
        hoop(0xE0B0FF, 2.5, 0.3, CHEST),
        bits(&STAR4, 16, 5.5).glow().looped(14.0).pull(-0.8).wide(mid(4, 0.12, 0.3)).shift(0xFFFFFF, 0xB070FF),
        bits(&DOT, 18, 6.5).glow().pull(0.0).wide(mid(4, 0.035, 0.07)).shift(0xFFD0F0, 0x5A30F0),
    ]
}
