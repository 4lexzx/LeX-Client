//! Lo que pasa donde cae alguien: se tiene que ver desde lejos.

use super::art::*;
use super::*;

const fn kill(id: &'static str, name: &'static str, lasts: f32, peak: f32, room: [f32; 2], parts: fn() -> Vec<Emit>) -> Spark {
    Spark { id, name, lasts, peak, room, near: false, parts, light: None }
}
pub static ALL: &[Spark] = &[
    kill("kill-wrath", "Ira divina", 2.6, 0.17, [4.8, 6.4], wrath),
    kill("kill-blackhole", "Agujero negro", 3.45, 1.3, [4.8, 3.6], blackhole),
    kill("kill-meteor", "Meteorito", 3.1, 0.62, [5.4, 6.0], meteor),
    kill("kill-execution", "Ejecución", 2.2, 0.62, [4.4, 4.6], execution),
    kill("kill-grave", "Tumba", 3.8, 1.45, [3.8, 3.4], grave),
    kill("kill-soul", "Alma arrancada", 3.0, 0.95, [3.6, 4.4], soul),
    kill("kill-explosion", "Explosión", 2.45, 0.24, [5.2, 4.6], explosion),
    kill("kill-frozen", "Congelado", 2.25, 0.6, [3.8, 3.4], frozen),
    kill("kill-tornado", "Tornado", 3.3, 1.2, [4.6, 4.6], tornado),
    kill("kill-anvil", "Yunque", 2.3, 1.0, [4.4, 4.4], anvil),
    kill("kill-rocket", "Fuegos artificiales", 2.6, 1.3, [6.4, 7.6], rocket),
    kill("kill-glitch", "Error del sistema", 2.3, 0.75, [3.8, 3.2], glitch),
];

fn wrath() -> Vec<Emit> {
    let strike = |wait: f32, x: f32, z: f32, wide: f32| emit(&BOLT).upright().wait(wait).life(0.36).from(at(x, wide * 1.75, z)).wide(wide);
    vec![
        strike(0.0, 0.0, 0.0, 2.2),
        strike(0.13, 0.7, 0.5, 1.6),
        strike(0.27, -0.6, -0.5, 1.8),
        strike(0.46, 0.1, 0.0, 1.3),
        flash(0x9CCBFF, 8.0, 0.2, 1.2),
        flash(0x6FB0FF, 6.0, 0.22, 1.0).wait(0.27),
        pool(0x2F7BFF, 5.0, 1.4),
        cracks(0x64B4FF, 4.2, 1.8),
        wave(0x7FC4FF, 6.4, 0.5),
        wave(0xFFFFFF, 3.6, 0.36).wait(0.1),
        // Sigue cargado un rato.
        emit(&ARC).glow().during(1.1, 24.0).looped(24.0).life(mid(4, 0.1, 0.24)).from(rim(mid(2, 0.2, 1.7), mid(3, 0.1, 0.7))).spin(r(2) * 360.0, 0.0).wide(mid(4, 0.5, 1.2)),
        embers(46, 0xFFFFFF, 0x2A7BFF, 9.0).pull(-9.0),
        stones(16, 9.0),
        dust(14, 0x39435C, 5.0),
        plume(0.7, 12.0, 0x232A3C, 1.2).wait(0.2),
    ]
}

/// En espiral hacia el centro, a esa altura: por dónde va una partícula.
fn sink(reach: f32, turns: f32, height: f32, tall: f32) -> [M; 3] {
    let left = M::E(format!("math.max(1 - {}, 0)", t()), 2);
    let (a, d) = (r(1) * 360.0 + t() * (360.0 * turns), &left * (mid(2, 0.55, 1.0) * reach));
    [cos(&a) * &d, wide(3, tall) * &left + height, sin(&a) * &d]
}
/// Un aro que se cierra.
fn shut(color: u32, reach: f32, life: f32) -> Emit {
    emit(&RING).glow().life(life).wide(reach).frame((1.0 - t()) * 7.9).tint(color).alpha(clamp(t() * 3.0, 0.0, 1.0))
}

fn blackhole() -> Vec<Emit> {
    const Y: f32 = 1.35;
    const END: f32 = 2.05;
    let size = || clamp(age() * 3.4, 0.0, 1.0) * clamp((END - 0.02 - age()) * 7.0, 0.0, 1.0) * (sin(age() * 620.0) * 0.04 + 1.0);
    vec![
        // Lo oscurece todo a su alrededor.
        emit(&HALO).life(END).from(at(0.0, Y, 0.0)).wide(size() * 6.0).tint(0x04000A).alpha(0.95),
        emit(&HOLE).life(END).looped(13.0).from(at(0.0, Y, 0.0)).wide(size() * 2.9),
        shut(0x9A35FF, 5.0, 0.6).flat().during(1.8, 3.0).from(at(0.0, 0.07, 0.0)),
        pool(0x5A14B8, 4.6, 2.0),
        emit(&MOTE).during(1.5, 44.0).frame(r(4) * 4.0).life(mid(4, 0.5, 0.9)).path(sink(2.6, 0.9, Y, 1.5)).wide(mid(3, 0.09, 0.2)),
        emit(&DOT).glow().during(1.5, 60.0).life(mid(4, 0.45, 0.8)).path(sink(3.0, 0.7, Y, 1.2)).wide(mid(3, 0.05, 0.09)).shift(0xFFFFFF, 0xB24BFF).alpha(clamp(t() * 5.0, 0.0, 1.0)),
        emit(&MIST).any(4).during(1.4, 16.0).life(0.9).path(sink(2.3, 0.8, Y, 1.0)).spin(r(2) * 360.0, 200.0).wide(grow(1.3, 0.2, 1.0)).tint(0x3A1670).alpha(fade(0.2, 0.2) * 0.8),
        emit(&ROCK).during(1.2, 12.0).any(4).life(0.9).path({
            let [x, _, z] = sink(1.9, 0.6, Y, 0.0);
            at(x, t() * t() * (Y - 0.1) + 0.1, z)
        }).spin(0.0, 500.0).wide(grow(0.3, 0.1, 1.0)).solid(),
        // Se traga a sí mismo.
        flash(0xD9A8FF, 7.0, 0.24, Y).wait(END),
        hoop(0xC46BFF, 5.0, 0.42, Y).wait(END),
        wave(0xA040FF, 6.0, 0.5).wait(END),
        embers(54, 0xFFFFFF, 0x7A1FD0, 9.0).from(at(0.0, Y, 0.0)).pull(-1.0).wait(END),
        emit(&MOTE).wait(END).burst(26).life(mid(4, 0.4, 0.8)).from(at(0.0, Y, 0.0)).fly(toward(r(1) * 360.0, wide(2, 80.0)), mid(3, 2.0, 7.0)).drag(3.0).wide(mid(4, 0.14, 0.26)),
    ]
}

fn meteor() -> Vec<Emit> {
    const FALL: f32 = 0.46;
    // Baja en diagonal; el rastro sale por donde va pasando.
    let line = |left: M, spread: f32| at(&left * 1.6 + wide(1, spread), &left * 7.6 + 0.5 + wide(2, spread), &left * 3.4 + wide(3, spread));
    let left = || 1.0 - since() * (1.0 / FALL);
    vec![
        emit(&METEOR).looped(14.0).life(FALL + 0.02).path(line(1.0 - age() * (1.0 / FALL), 0.0)).spin(0.0, 300.0).wide(2.3).solid(),
        emit(&HALO).glow().life(FALL).path(line(1.0 - age() * (1.0 / FALL), 0.0)).wide(5.4).tint(0xFF7A1C).alpha(0.75),
        emit(&FLAME).during(FALL, 110.0).life(mid(4, 0.3, 0.6)).from(line(left(), 0.5)).fly(toward(r(1) * 360.0, wide(2, 60.0)), 0.5).spin(wide(3, 40.0), 0.0).wide(mid(4, 0.6, 1.25)),
        emit(&SMOKE).during(FALL, 40.0).life(mid(4, 0.7, 1.3)).from(line(left(), 0.3)).fly(up(), 0.4).wide(grow(0.8, 1.5, 2.0)).tint(0x2A211E).alpha(fade(0.1, 0.7) * 0.7),
        pool(0xFF6A10, 3.0, 0.5),
        flash(0xFFC36A, 9.0, 0.22, 1.0).wait(FALL),
        emit(&BOOM).wait(FALL).life(0.8).from(at(0.0, 1.3, 0.0)).wide(4.0),
        emit(&BOOM).wait(FALL + 0.06).burst(5).life(mid(4, 0.5, 0.8)).from(rim(1.1, mid(3, 0.4, 1.6))).spin(r(2) * 360.0, 0.0).wide(mid(4, 1.2, 2.0)),
        wave(0xFFB050, 7.4, 0.55).wait(FALL),
        wave(0xFF5A10, 5.0, 0.8).wait(FALL + 0.08),
        cracks(0xFF7A1C, 5.2, 1.9).wait(FALL),
        stones(26, 11.0).wait(FALL),
        embers(60, 0xFFF3B0, 0xE02A08, 11.0).wait(FALL).pull(-6.0),
        dust(18, 0x3A2C26, 7.0).wait(FALL),
        plume(0.8, 18.0, 0x241C1A, 1.3).wait(FALL + 0.1),
    ]
}

fn execution() -> Vec<Emit> {
    const FALL: f32 = 0.27;
    let y = || clamp(1.0 - age() * (1.0 / FALL), 0.0, 1.0) * 5.6 + 1.42 + clamp(age() * 9.0 - FALL * 9.0, 0.0, 1.0) * -0.06;
    vec![
        emit(&AXE).upright().life(2.1).path(at(0.0, y() - (1.0 - shrink()) * 1.3, 0.0)).spin(clamp(1.0 - age() * (1.0 / FALL), 0.0, 1.0) * -40.0, 0.0).wide(shrink() * 2.35).solid(),
        flash(0xFF5A50, 6.5, 0.2, 1.0).wait(FALL),
        // El corte.
        emit(&DOT).wait(FALL).glow().life(0.16).from(at(0.0, 1.25, 0.0)).size(grow(1.0, 6.0, 3.0), (1.0 - t()) * 0.1),
        wave(0xFF2A30, 6.0, 0.5).wait(FALL),
        cracks(0xFF3A30, 3.6, 1.8).wait(FALL),
        emit(&SPLAT).wait(FALL).flat().life(1.9).from(at(0.0, 0.04, 0.0)).wide(grow(0.8, 3.4, 7.0)).alpha(fade(0.0, 0.3)),
        emit(&BLOOD).wait(FALL).burst(46).any(3).life(mid(4, 0.7, 1.3)).from(at(0.0, 0.7, 0.0)).fly(toward(r(1) * 360.0, mid(2, 25.0, 85.0)), mid(3, 2.5, 7.5)).pull(-14.0).lands(0.0, 14.0).wide(mid(3, 0.11, 0.24)),
        emit(&SMOKE).wait(FALL).burst(8).life(0.7).from(at(0.0, 0.8, 0.0)).fly(toward(r(1) * 360.0, wide(2, 50.0)), 2.2).drag(3.0).wide(grow(0.6, 1.4, 2.0)).tint(0x7A0A12).alpha(fade(0.0, 0.8) * 0.6),
        stones(12, 7.0).wait(FALL),
        // Lo que queda sale rodando.
        emit(&SKULL).wait(FALL + 0.05).frame(1.0).life(1.6).from(at(0.0, 1.5, 0.0)).fly(toward(e(1) * 360.0, 68.0), 4.8).pull(-10.0).lands(0.35, 1.6).spin(0.0, 420.0).wide(shrink() * 0.62).solid(),
    ]
}

fn grave() -> Vec<Emit> {
    vec![
        emit(&MIST).any(4).during(2.3, 13.0).life(mid(3, 0.9, 1.5)).from(disc(1.2, 0.2)).fly(toward(r(1) * 360.0, 10.0), 0.4).spin(r(2) * 360.0, wide(1, 30.0)).wide(grow(0.9, 1.9, 2.0)).tint(0x2C6A4E).alpha(fade(0.25, 0.6) * 0.62),
        emit(&TOMB).upright().life(2.8).from(at(0.0, 0.92, 0.0)).wide(1.62).frame(sprout(13.0, rest(floor(age() * 4.0), 2.0) + 6.1)).solid(),
        pool(0x1FA860, 4.0, 2.6),
        cracks(0x3EE88A, 3.6, 2.6),
        wave(0x3EE88A, 5.0, 0.5),
        // La tierra que levanta.
        stones(18, 5.5).tint(0xA9764A),
        dust(12, 0x4A3524, 3.6),
        // Una mano tras otra, todo alrededor.
        emit(&HAND).wait(0.45).upright().during(0.6, 12.0).life(mid(4, 1.5, 1.8)).from(turn(12.0, mid(2, 1.0, 1.4), 0.44)).frame(sprout(12.0, rest(floor(age() * 6.0 + r(3) * 3.0), 3.0) + 3.1)).wide(0.7).solid(),
        emit(&SOULFLAME).during(2.2, 20.0).life(mid(4, 0.5, 0.9)).from(rim(1.15, 0.2)).fly(up(), mid(3, 0.3, 0.8)).wide(mid(4, 0.22, 0.4)).tint(0x9CFF9A),
        emit(&SPIRIT).wait(0.75).looped(8.0).life(1.9).from(at(0.0, 1.5, 0.0)).fly(up(), 0.95).wide(grow(0.5, 1.35, 3.0)).tint(0xC8FFC0).alpha(fade(0.15, 0.45)),
    ]
}

fn soul() -> Vec<Emit> {
    // Pequeñas, girando hacia arriba alrededor de la grande.
    let helix = |reach: f32, tall: f32, turns: f32| {
        let a = r(1) * 360.0 + t() * (360.0 * turns);
        let d = (1.0 - t() * 0.6) * reach;
        at(cos(&a) * &d, t() * tall + 0.2, sin(&a) * &d)
    };
    vec![
        emit(&BEAM).upright().glow().life(2.1).looped(9.0).from(at(0.0, 2.6, 0.0)).size(clamp(t() * 8.0, 0.0, 1.0) * 2.5, 5.2).tint(0x1AA7A8).alpha(fade(0.08, 0.4) * 0.9),
        emit(&SPIRIT).looped(8.0).life(2.2).from(at(0.0, 1.15, 0.0)).fly(up(), 1.05).wide(grow(0.8, 2.0, 4.0)).alpha(fade(0.06, 0.3)),
        flash(0x45E6DA, 5.0, 0.3, 1.0),
        pool(0x12A9AE, 4.0, 2.0),
        cracks(0x45E6DA, 3.4, 1.9),
        wave(0x7FFFF0, 5.4, 0.55),
        emit(&GHOST).wait(0.15).burst(5).looped(10.0).life(mid(4, 1.3, 1.9)).path(helix(1.25, 3.2, 1.3)).wide(0.48).alpha(fade(0.12, 0.35) * 0.9),
        emit(&SOULFLAME).burst(18).life(mid(4, 0.6, 1.1)).from(rim(mid(2, 0.5, 1.1), 0.25)).fly(up(), mid(3, 0.5, 1.6)).wide(mid(4, 0.3, 0.55)),
        emit(&DOT).glow().during(1.7, 44.0).life(mid(4, 0.7, 1.3)).path(helix(1.0, 3.6, 0.8)).wide(mid(3, 0.05, 0.09)).tint(0xA9FFF3).alpha(fade(0.1, 0.4)),
    ]
}

fn explosion() -> Vec<Emit> {
    vec![
        flash(0xFFD08A, 9.0, 0.2, 1.1),
        emit(&BOOM).life(0.8).from(at(0.0, 1.35, 0.0)).spin(e(1) * 360.0, 0.0).wide(3.9),
        emit(&BOOM).burst(4).life(mid(4, 0.55, 0.8)).from(rim(0.9, mid(3, 0.5, 2.0))).spin(r(2) * 360.0, 0.0).wide(mid(4, 1.4, 2.2)),
        emit(&BOOM).wait(0.13).burst(5).life(mid(4, 0.5, 0.75)).from(rim(1.35, mid(3, 0.6, 2.6))).spin(r(2) * 360.0, 0.0).wide(mid(4, 1.0, 1.8)),
        wave(0xFFC060, 7.6, 0.5),
        hoop(0xFFA040, 5.4, 0.4, 1.3),
        cracks(0xFF7A1C, 4.4, 1.7),
        pool(0xFF5A10, 4.6, 1.2),
        stones(26, 11.0),
        embers(64, 0xFFF3B0, 0xE02A08, 12.0).pull(-6.0),
        // Las que dejan estela.
        emit(&FLAME).burst(16).life(mid(4, 0.5, 0.9)).from(at(0.0, 1.0, 0.0)).fly(toward(r(1) * 360.0, mid(2, 5.0, 75.0)), mid(3, 3.0, 6.5)).drag(1.8).pull(-6.0).spin(wide(1, 60.0), 0.0).wide(mid(4, 0.35, 0.7)),
        plume(0.6, 26.0, 0x2A2320, 1.35).wait(0.12),
    ]
}

fn frozen() -> Vec<Emit> {
    const END: f32 = 1.12;
    let crack = || pick(below(age(), 0.82), 0.0, pick(below(age(), 0.97), 1.0, 2.0));
    vec![
        emit(&BLOCK).upright().life(END).from(at(0.0, 1.2, 0.0)).wide(1.8).frame(min(age() * 15.0, 3.0) + crack() + 0.05).solid(),
        emit(&HALO).glow().life(END).from(at(0.0, 1.1, 0.0)).wide(4.6).tint(0x2F7FD8).alpha(fade(0.2, 0.2) * 0.5),
        // Púas alrededor, de abajo arriba.
        emit(&SPIKE).upright().during(0.3, 36.0).life(mid(4, 1.0, 1.3)).from(turn(36.0, mid(2, 0.95, 1.5), 0.62)).spin(wide(3, 9.0), 0.0).wide(mid(2, 0.44, 0.6)).frame(floor(r(3) * 2.99) * 5.0 + sprout(22.0, 4.1)).solid(),
        emit(&CRACK).flat().life(2.0).from(at(0.0, 0.05, 0.0)).wide(4.2).frame(clamp(age() * 18.0, 0.0, 3.5)).tint(0xC4ECFF).alpha(fade(0.0, 0.5)),
        wave(0x9CDCFF, 5.4, 0.5),
        emit(&SMOKE).burst(12).life(mid(4, 0.9, 1.5)).from(rim(0.5, 0.2)).fly(toward(r(1) * 360.0, 6.0), 2.4).drag(2.6).wide(grow(0.6, 1.4, 2.0)).tint(0xDDF2FF).alpha(fade(0.0, 0.8) * 0.55),
        emit(&SNOW).during(1.1, 34.0).any(4).life(mid(4, 0.6, 1.1)).path({
            let a = r(1) * 360.0 + age() * 240.0;
            at(cos(&a) * mid(2, 0.8, 1.4), mid(3, 0.1, 1.4) + age() * 0.9, sin(&a) * mid(2, 0.8, 1.4))
        }).wide(mid(4, 0.12, 0.26)).alpha(fade(0.15, 0.3)),
        // Y estalla.
        flash(0xCBEBFF, 6.0, 0.2, 1.1).wait(END),
        hoop(0x9CDCFF, 4.0, 0.34, 1.1).wait(END),
        wave(0xD8F4FF, 5.6, 0.45).wait(END),
        emit(&SHARD).wait(END).burst(52).any(4).life(mid(4, 0.6, 1.1)).from(at(wide(1, 0.4), mid(2, 0.2, 2.1), wide(3, 0.4))).fly(toward(r(1) * 360.0, wide(2, 60.0)), mid(3, 2.0, 7.0)).drag(1.0).pull(-13.0).lands(0.25, 5.0).spin(r(3) * 360.0, wide(1, 600.0)).wide(mid(4, 0.18, 0.5)).alpha(fade(0.0, 0.2)),
    ]
}

fn tornado() -> Vec<Emit> {
    // Dando vueltas hacia arriba, cada vez más abiertas.
    let spin = |speed: f32, more: f32| {
        let a = r(1) * 360.0 + age() * speed;
        let d = t() * t() * 1.5 + 0.32 + more;
        at(cos(&a) * &d, t() * 4.0 + 0.05, sin(&a) * &d)
    };
    vec![
        emit(&MIST).any(4).during(2.1, 22.0).life(mid(3, 0.5, 0.9)).from(rim(0.4, 0.2)).fly(toward(r(1) * 360.0, 6.0), mid(3, 1.6, 3.4)).drag(2.4).spin(r(2) * 360.0, wide(1, 120.0)).wide(grow(0.6, 1.6, 2.0)).tint(0x7D8694).alpha(fade(0.1, 0.7) * 0.75),
        emit(&TORNADO).upright().life(2.5).looped(16.0).from(at(0.0, 2.1, 0.0)).wide(3.5).alpha(fade(0.1, 0.2)),
        emit(&ROCK).during(2.0, 16.0).any(4).life(mid(4, 0.8, 1.2)).path(spin(620.0, 0.12)).spin(r(2) * 360.0, 500.0).wide(mid(3, 0.16, 0.34) * shrink()).solid(),
        emit(&ASH).during(2.0, 46.0).any(4).life(mid(4, 0.8, 1.3)).path(spin(760.0, 0.2)).spin(r(2) * 360.0, 300.0).wide(mid(3, 0.08, 0.16)).tint(0xBFC6D2),
        // Con tormenta dentro.
        emit(&ARC).glow().during(2.1, 9.0).looped(24.0).life(mid(4, 0.12, 0.24)).from(at(wide(1, 0.6), mid(2, 0.8, 3.6), wide(3, 0.6))).spin(r(4) * 360.0, 0.0).wide(mid(4, 0.8, 1.5)),
        emit(&HALO).glow().during(2.1, 4.0).life(0.18).from(at(0.0, mid(2, 1.0, 3.2), 0.0)).wide(4.4).tint(0x4FA6FF).alpha(fade(0.0, 1.0) * 0.6),
        wave(0xB9C4D6, 5.4, 0.6),
        wave(0xB9C4D6, 4.4, 0.7).wait(0.7),
        wave(0xB9C4D6, 4.4, 0.7).wait(1.4),
        stones(10, 6.0),
    ]
}

fn anvil() -> Vec<Emit> {
    const FALL: f32 = 0.36;
    let y = || clamp(1.0 - age() * (1.0 / FALL), 0.0, 1.0) * 6.2 + 0.76;
    // Al chocar se achata y vuelve.
    let squash = || exp(clamp(age() - FALL, 0.0, 9.0) * -9.0) * clamp(age() * 90.0 - FALL * 90.0, 0.0, 1.0);
    let round = |n: u32| {
        let a = floor(r(2) * n as f32) * (360.0 / n as f32) + age() * 320.0;
        at(cos(&a) * 0.95, 1.75 + sin(age() * 500.0 + r(3) * 360.0) * 0.06, sin(&a) * 0.95)
    };
    vec![
        // La sombra avisa.
        emit(&HALO).flat().life(FALL + 0.05).from(at(0.0, 0.05, 0.0)).wide(grow(0.8, 4.4, 1.0)).tint(0x000000).alpha(clamp(t(), 0.0, 1.0) * 0.9),
        emit(&ANVIL).upright().life(1.95).path(at(0.0, y() - squash() * 0.16 - (1.0 - shrink()) * 0.72, 0.0)).size((squash() * 0.6 + 2.1) * shrink(), (squash() * -0.4 + 1.47) * shrink()).solid(),
        flash(0xFFFFFF, 5.0, 0.13, 0.5).wait(FALL),
        emit(&CRACK).wait(FALL).flat().life(1.9).from(at(0.0, 0.05, 0.0)).wide(4.4).frame(clamp(age() * 24.0, 0.0, 3.5)).tint(0x0B0C12).alpha(fade(0.0, 0.3)),
        wave(0xE8EEF8, 6.4, 0.42).wait(FALL),
        dust(26, 0x9A948A, 7.5).wait(FALL),
        stones(24, 8.5).wait(FALL),
        emit(&DOT).wait(FALL).glow().burst(34).life(mid(4, 0.3, 0.7)).from(at(0.0, 0.2, 0.0)).fly(toward(r(1) * 360.0, mid(2, 5.0, 50.0)), mid(3, 3.0, 9.0)).pull(-12.0).lands(0.3, 3.0).wide(mid(4, 0.05, 0.09)).shift(0xFFFFFF, 0xFFA030),
        emit(&STAR).wait(FALL + 0.12).burst(7).looped(12.0).life(1.35).path(round(7)).wide(0.46).alpha(fade(0.1, 0.2)),
    ]
}

fn rocket() -> Vec<Emit> {
    const UP: f32 = 0.6;
    let rise = |k: M| (1.0 - (1.0 - &k) * (1.0 - &k)) * 4.6 + 0.4;
    // Una flor de chispas: todas a la misma velocidad hacen una bola.
    let bloom = |wait: f32, x: f32, y: f32, z: f32, hot: u32, cold: u32, speed: f32| {
        [
            emit(&HALO).wait(wait).glow().life(0.3).from(at(x, y, z)).wide(6.0).tint(cold).alpha(fade(0.0, 1.0)),
            emit(&FIREWORK).wait(wait).glow().life(1.05).from(at(x, y, z)).spin(e(2) * 360.0, 0.0).wide(speed * 0.95).tint(hot),
            emit(&STAR4).wait(wait).glow().burst(40).looped(10.0).life(mid(4, 0.8, 1.35)).from(at(x, y, z)).fly(ball(), mid(3, speed * 0.9, speed)).drag(2.2).pull(-1.9).wide(mid(4, 0.2, 0.34)).shift(hot, cold).alpha(fade(0.0, 0.4)),
            emit(&DOT).wait(wait).glow().burst(36).life(mid(4, 0.5, 1.1)).from(at(x, y, z)).fly(toward(r(1) * 360.0, wide(2, 80.0)), mid(3, speed * 0.3, speed * 0.75)).drag(1.8).pull(-2.4).wide(0.085).shift(0xFFFFFF, hot).alpha(fade(0.0, 0.4)),
        ]
    };
    let mut all = vec![
        emit(&ROCKET).looped(14.0).life(UP).path(at(0.0, rise(age() * (1.0 / UP)), 0.0)).wide(0.42).solid(),
        emit(&DOT).glow().during(UP, 90.0).life(mid(4, 0.3, 0.7)).from(at(wide(1, 0.05), rise(since() * (1.0 / UP)) - 0.35, wide(2, 0.05))).fly(toward(r(1) * 360.0, -60.0), mid(3, 0.4, 1.4)).pull(-3.0).wide(mid(4, 0.05, 0.09)).shift(0xFFF6C0, 0xFF5A10).alpha(fade(0.0, 0.4)),
        emit(&SMOKE).during(UP, 22.0).life(0.8).from(at(0.0, rise(since() * (1.0 / UP)) - 0.5, 0.0)).wide(grow(0.2, 0.55, 2.0)).tint(0x8A8D98).alpha(fade(0.0, 0.8) * 0.5),
        wave(0xFFB040, 3.6, 0.4),
        dust(8, 0x8A8D98, 3.0),
    ];
    all.extend(bloom(UP, 0.0, 5.0, 0.0, 0xFFD25A, 0xFF3A20, 6.4));
    all.extend(bloom(0.92, -0.9, 4.2, 1.5, 0x9CF4FF, 0x2A6BFF, 5.0));
    all.extend(bloom(1.2, 0.8, 5.6, -1.6, 0xFFB0F4, 0xB030FF, 5.4));
    all
}

fn glitch() -> Vec<Emit> {
    const END: f32 = 1.2;
    let window = |wait: f32, y: f32| emit(&WINDOW).wait(wait).looped(9.0).life(END + 0.35 - wait).from(at(wide(1, 1.0), y, wide(3, 1.0))).size(clamp(age() * 14.0, 0.0, 1.0) * shrink() * 1.12, clamp(age() * 14.0, 0.0, 1.0) * 0.633).solid();
    let neon = |mut e: Emit| {
        let k = floor(r(1) * 2.99);
        e.tint = [clamp(&k * 0.9 + 0.08, 0.0, 1.0), clamp(1.0 - &k * 0.55, 0.15, 1.0), M::N(1.0), e.tint[3].clone()];
        e
    };
    vec![
        emit(&GLITCH).upright().life(END).looped(15.0).from(at(0.0, 1.05, 0.0)).wide(1.5).alpha(pick(below(sin(age() * 2900.0), -0.75), 0.25, 1.0)),
        flash(0x9A40FF, 4.0, 0.2, 1.0),
        window(0.08, 1.9),
        window(0.26, 0.75),
        window(0.42, 1.5),
        window(0.56, 2.35),
        window(0.68, 1.15),
        neon(emit(&DOT).during(END, 26.0)).glow().life(mid(4, 0.06, 0.2)).from(at(wide(1, 0.4), mid(2, 0.1, 2.0), wide(3, 0.4))).size(mid(3, 0.4, 2.2), 0.06),
        emit(&GLYPH).glow().during(1.3, 44.0).frame(rest(r(2) * 12.0 + floor(age() * 9.0) * 5.0, 12.0)).life(mid(4, 0.5, 1.0)).from(disc(1.3, mid(3, 0.0, 0.8))).fly(up(), mid(4, 0.6, 2.0)).wide(mid(4, 0.13, 0.2)).shift(0xD6FFE0, 0x05A03A).alpha(fade(0.0, 0.4)),
        wave(0xFF2A8A, 5.2, 0.42),
        wave(0x20D8FF, 4.2, 0.5),
        // Se apaga como una tele vieja.
        emit(&DOT).wait(END).glow().life(0.26).from(at(0.0, 1.05, 0.0)).size(grow(3.6, 0.05, 1.0), 0.07 + clamp(0.3 - t(), 0.0, 1.0) * 1.2),
        neon(emit(&DOT).wait(END).burst(56)).life(mid(4, 0.4, 0.9)).from(at(wide(1, 0.4), mid(2, 0.2, 1.9), wide(3, 0.4))).fly(toward(r(1) * 360.0, wide(2, 60.0)), mid(3, 1.0, 5.0)).drag(3.0).wide(floor(mid(3, 1.0, 3.99)) * 0.075 * clamp((1.0 - t()) * 3.0, 0.0, 1.0)),
        hoop(0x40E0FF, 3.6, 0.3, 1.05).wait(END),
    ]
}
