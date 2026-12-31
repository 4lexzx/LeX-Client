//! La tuya: en primera persona pasa justo delante.

use super::art::*;
use super::*;

const fn death(id: &'static str, name: &'static str, lasts: f32, peak: f32, room: [f32; 2], parts: fn() -> Vec<Emit>) -> Spark {
    Spark { id, name, lasts, peak, room, near: false, parts, light: None }
}
pub static ALL: &[Spark] = &[
    death("death-reaper", "La Muerte", 3.4, 1.3, [4.4, 3.8], reaper),
    death("death-implode", "Implosión", 2.3, 0.36, [4.4, 3.6], implode),
    death("death-ashes", "Cenizas", 2.95, 0.75, [3.6, 3.6], ashes),
    death("death-void", "Vacío", 3.2, 1.1, [4.6, 3.2], void),
    death("death-ascension", "Ascensión", 3.6, 1.2, [4.4, 4.6], ascension),
    death("death-bleed", "Desangrado", 3.1, 1.25, [4.2, 3.0], bleed),
    death("death-pixels", "Píxeles", 2.7, 0.38, [3.6, 3.6], pixels),
    death("death-frozen", "Era glacial", 3.1, 1.0, [4.6, 3.6], frozen),
];

/// Por donde estaba el cuerpo: ancho, alto y fondo, a esa altura.
fn body(height: impl Into<M>) -> [M; 3] {
    at(wide(1, 0.24), height, wide(2, 0.42))
}
fn anywhere() -> [M; 3] {
    toward(r(1) * 360.0, wide(2, 80.0))
}

fn reaper() -> Vec<Emit> {
    const CUT: f32 = 1.28;
    vec![
        emit(&MIST).any(4).during(2.0, 20.0).life(mid(3, 0.8, 1.4)).from(disc(1.1, 0.22)).fly(up(), mid(3, 0.1, 0.7)).spin(r(2) * 360.0, wide(1, 50.0)).wide(grow(0.8, 1.7, 2.0)).shift(0x4A3278, 0x0A0612).alpha(fade(0.15, 0.6) * 0.85),
        pool(0x6A2AD0, 4.6, 2.2),
        emit(&REAPER).upright().life(2.2).from(at(0.0, 1.62, 0.0)).wide(3.0).solid(),
        cracks(0x8A4BFF, 3.8, 2.2),
        wave(0x7A4BE0, 5.0, 0.6),
        // El tajo, y lo que se lleva.
        emit(&SLASH).wait(CUT).life(0.3).from(at(0.0, 1.35, 0.0)).spin(24.0, 0.0).wide(3.4).tint(0xFF5A60),
        flash(0xFF2A3A, 6.0, 0.2, 1.3).wait(CUT),
        emit(&BLOOD).wait(CUT).burst(26).any(3).life(mid(4, 0.5, 0.9)).from(at(0.0, 1.2, 0.0)).fly(anywhere(), mid(3, 2.0, 6.0)).pull(-13.0).wide(mid(3, 0.1, 0.2)),
        emit(&SPIRIT).wait(CUT + 0.08).looped(9.0).life(1.1).from(at(0.0, 1.0, 0.0)).fly(up(), 1.7).wide(grow(0.3, 1.0, 3.0)).alpha(fade(0.1, 0.5)),
        emit(&SOULFLAME).during(2.0, 16.0).life(mid(4, 0.5, 0.9)).from(rim(1.35, 0.2)).fly(up(), mid(3, 0.3, 1.0)).wide(mid(4, 0.22, 0.4)),
        emit(&DOT).glow().during(2.0, 18.0).life(mid(4, 0.8, 1.4)).from(disc(1.4, 0.2)).fly(up(), mid(3, 0.6, 1.8)).wide(0.06).shift(0xFF9AA0, 0xC01028).alpha(fade(0.1, 0.4)),
    ]
}

fn implode() -> Vec<Emit> {
    const Y: f32 = 1.1;
    const END: f32 = 0.78;
    // Todo va hacia dentro, cada vez más deprisa.
    let fall = |reach: f32| {
        let left = 1.0 - t() * t();
        let (a, u, d) = (r(1) * 360.0 + t() * 120.0, wide(2, 75.0), &left * mid(3, reach * 0.6, reach));
        [cos(&a) * cos(&u) * &d, sin(&u) * &d + Y, sin(&a) * cos(&u) * &d]
    };
    let shut = |wait: f32, color: u32| emit(&RING).wait(wait).glow().life(0.36).from(at(0.0, Y, 0.0)).wide(4.4).frame((1.0 - t()) * 7.9).tint(color).alpha(clamp(t() * 3.0, 0.0, 1.0));
    vec![
        shut(0.0, 0xFF5A20),
        shut(0.18, 0xFF8A30),
        shut(0.38, 0xFFD080),
        emit(&DOT).glow().during(0.5, 130.0).life(mid(4, 0.24, 0.4)).path(fall(2.4)).wide(mid(4, 0.06, 0.13)).shift(0xFF3A10, 0xFFF3B0).alpha(clamp(t() * 5.0, 0.0, 1.0)),
        emit(&ROCK).during(0.45, 30.0).any(4).life(0.36).path(fall(1.9)).spin(0.0, 500.0).wide(grow(0.3, 0.12, 1.0)).solid(),
        // El núcleo se pone al rojo y desaparece.
        emit(&HALO).glow().life(END).from(at(0.0, Y, 0.0)).wide(grow(0.8, 4.6, 1.0) * clamp((1.0 - t()) * 14.0, 0.0, 1.0)).shift(0xFF4A10, 0xFFF0C0),
        emit(&METEOR).looped(18.0).life(END).from(at(0.0, Y, 0.0)).spin(0.0, 720.0).wide(grow(0.2, 1.5, 1.0) * clamp((1.0 - t()) * 10.0, 0.0, 1.0)),
        flash(0xFFE8C0, 9.0, 0.24, Y).wait(END),
        emit(&BOOM).wait(END).life(0.75).from(at(0.0, Y + 0.1, 0.0)).wide(3.5),
        hoop(0xFFB050, 5.6, 0.42, Y).wait(END),
        wave(0xFF8A30, 7.0, 0.5).wait(END),
        cracks(0xFF6A18, 4.4, 1.1).wait(END),
        embers(80, 0xFFF3B0, 0xE02A08, 12.0).wait(END).from(at(0.0, Y, 0.0)).pull(-5.0),
        dust(14, 0x2E2523, 6.0).wait(END),
        stones(16, 9.0).wait(END),
    ]
}

fn ashes() -> Vec<Emit> {
    const LONG: f32 = 1.15;
    // La llama baja de la cabeza a los pies y detrás solo queda ceniza.
    let front = || 1.95 - since() * (1.9 / LONG);
    vec![
        emit(&ASH).during(LONG, 150.0).any(3).life(mid(4, 0.8, 1.5)).from(body(front() + wide(3, 0.1))).fly(toward(r(4) * 360.0, mid(2, 10.0, 80.0)), mid(3, 0.4, 1.7)).drag(0.6).pull(0.5).spin(r(2) * 360.0, wide(1, 200.0)).wide(mid(4, 0.09, 0.2)).tint(0x5A5560).alpha(fade(0.0, 0.4)),
        emit(&FLAME).during(LONG, 70.0).life(mid(4, 0.22, 0.42)).from(body(front())).fly(up(), 0.7).wide(mid(3, 0.28, 0.5)),
        emit(&HALO).glow().during(LONG, 22.0).life(0.2).from(body(front())).wide(2.2).tint(0xFF6A18).alpha(fade(0.0, 1.0) * 0.6),
        emit(&DOT).glow().during(LONG, 70.0).life(mid(4, 0.6, 1.3)).from(body(front())).fly(toward(r(4) * 360.0, mid(2, 20.0, 85.0)), mid(3, 0.8, 2.6)).drag(0.8).wide(mid(4, 0.045, 0.085)).shift(0xFFE48A, 0xFF2A08).alpha(fade(0.0, 0.4)),
        emit(&MIST).any(4).during(LONG + 0.3, 13.0).life(mid(3, 0.8, 1.5)).from(body(1.0)).fly(up(), mid(3, 0.8, 1.9)).spin(r(2) * 360.0, wide(1, 40.0)).wide(grow(0.5, 1.5, 2.0)).tint(0x1C181B).alpha(fade(0.2, 0.6) * 0.75),
        pool(0xFF5A10, 2.8, 1.5),
        cracks(0xFF6A18, 2.6, 2.1),
        // El montón que queda.
        emit(&ASH).wait(0.25).during(1.1, 46.0).any(4).life(1.1).from(disc(0.6, mid(3, 0.03, 0.14))).wide(mid(4, 0.1, 0.2)).tint(0x3A363C).alpha(fade(0.1, 0.4)),
    ]
}

fn void() -> Vec<Emit> {
    const LONG: f32 = 2.35;
    let open = || clamp(age() * 4.0, 0.0, 1.0) * clamp((LONG - age()) * 4.5, 0.0, 1.0);
    // En espiral hacia el pozo.
    let spiral = |reach: f32, turns: f32, y: f32| {
        let left = M::E(format!("math.max(1 - {}, 0)", t()), 2);
        let (a, d) = (r(1) * 360.0 + t() * (360.0 * turns), &left * mid(2, reach * 0.7, reach));
        [cos(&a) * &d, &left * mid(3, 0.0, y) + 0.1, sin(&a) * &d]
    };
    let arms = |art, wait| emit(art).wait(wait).upright().during(0.5, 6.0).life(mid(4, 1.75, 1.95)).from(turn(6.0, mid(2, 1.0, 1.9), mid(3, 0.62, 1.34))).wide(mid(3, 1.0, 2.2)).frame(pick(below(age(), 0.3), age() * 16.0, pick(below(left(), 0.25), left() * 19.0, rest(age() * 8.0 + r(1) * 5.0, 5.0) + 5.0))).solid();
    vec![
        // Se abre un pozo bajo los pies.
        emit(&PORTAL).flat().looped(12.0).life(LONG).from(at(0.0, 0.05, 0.0)).wide(open() * 4.4),
        pool(0x7A1FD0, 5.6, 2.3),
        // Los brazos que te agarran, uno tras otro.
        arms(&TENTACLE, 0.1),
        arms(&TENTACLE_LEFT, 0.18),
        // El grande, justo donde estabas.
        emit(&TENTACLE).wait(0.3).upright().life(1.7).from(at(0.0, 1.64, 0.0)).wide(2.72).frame(pick(below(age(), 0.3), age() * 16.0, pick(below(left(), 0.25), left() * 19.0, rest(age() * 7.0, 5.0) + 5.0))).solid(),
        emit(&DOT).glow().during(1.9, 70.0).life(mid(4, 0.5, 0.9)).path(spiral(2.6, 0.8, 1.6)).wide(mid(3, 0.05, 0.1)).shift(0xF3D6FF, 0x9A35FF),
        emit(&MOTE).during(1.8, 30.0).life(mid(4, 0.6, 1.0)).path(spiral(2.2, 0.6, 2.4)).wide(mid(4, 0.1, 0.2)),
        emit(&MIST).any(4).during(1.9, 20.0).life(mid(3, 0.8, 1.3)).from(disc(1.7, 0.2)).fly(up(), mid(3, 0.2, 0.8)).spin(r(2) * 360.0, wide(1, 50.0)).wide(grow(0.8, 1.8, 2.0)).shift(0x7A2AE0, 0x16062E).alpha(fade(0.2, 0.6) * 0.75),
        flash(0x9A35FF, 5.0, 0.3, 0.8),
        wave(0xB24BFF, 6.4, 0.5),
        // Y se cierra.
        flash(0xD9A8FF, 5.0, 0.22, 0.4).wait(LONG - 0.1),
        wave(0xC46BFF, 5.4, 0.34).wait(LONG - 0.1),
    ]
}

fn ascension() -> Vec<Emit> {
    // Todo sube a la vez.
    let y = || t() * t() * 1.5 + 1.2;
    vec![
        emit(&BEAM).upright().glow().life(2.6).looped(9.0).from(at(0.0, 2.9, 0.0)).size(clamp(t() * 7.0, 0.0, 1.0) * 3.2, 5.8).tint(0x9A5A0C).alpha(fade(0.06, 0.3) * 0.7),
        emit(&HALO).glow().life(2.6).path(at(0.0, y(), 0.0)).wide(5.2).tint(0x3E1E02).alpha(fade(0.15, 0.3) * 0.7),
        emit(&WINGS).life(2.6).looped(7.0).path(at(0.0, y() + 0.15, 0.0)).wide(clamp(t() * 7.0, 0.0, 1.0) * 3.3).alpha(fade(0.05, 0.25)),
        // La aureola.
        emit(&RING).flat().glow().frame(3.0).life(2.6).path(at(0.0, y() + 1.05, 0.0)).wide(1.6).tint(0xFFE38A).alpha(fade(0.15, 0.25)),
        emit(&FIGURE).life(2.6).path(at(0.0, y() - 0.08, 0.0)).wide(clamp(t() * 9.0, 0.0, 1.0) * 1.3).alpha(fade(0.05, 0.25)),
        pool(0xC07A18, 4.4, 2.4),
        cracks(0xFFC040, 3.6, 2.2),
        wave(0xFFE7A8, 6.0, 0.6),
        flash(0xFFE2A0, 5.0, 0.26, 1.2),
        emit(&STAR4).glow().during(2.1, 26.0).looped(8.0).life(mid(4, 0.8, 1.5)).from(disc(1.2, mid(3, 0.1, 1.4))).fly(up(), mid(3, 0.8, 2.0)).wide(mid(4, 0.14, 0.3)).tint(0xFFE9B0).alpha(fade(0.1, 0.4)),
        emit(&DOT).glow().during(2.1, 50.0).life(mid(4, 0.8, 1.5)).from(disc(1.4, 0.1)).fly(up(), mid(3, 1.0, 3.0)).wide(mid(4, 0.045, 0.08)).shift(0xFFFFFF, 0xFFA820).alpha(fade(0.05, 0.4)),
    ]
}

fn bleed() -> Vec<Emit> {
    // Cortes que no se ven venir: uno, otro y otro.
    let cut = |wait: f32, deg: f32, wide: f32| emit(&SLASH).wait(wait).life(0.24).from(at(0.0, 1.15, 0.0)).spin(deg, 0.0).wide(wide).tint(0xFF6A66);
    let burst = |wait: f32, n: u32, y: f32| emit(&BLOOD).wait(wait).burst(n).any(3).life(mid(4, 0.6, 1.2)).from(at(0.0, y, 0.0)).fly(anywhere(), mid(3, 2.0, 6.5)).pull(-14.0).lands(0.0, 14.0).wide(mid(4, 0.11, 0.26));
    vec![
        cut(0.0, -35.0, 2.7),
        cut(0.12, 150.0, 2.5),
        cut(0.24, 80.0, 2.9),
        flash(0xFF2030, 4.6, 0.18, 1.2),
        flash(0xFF2030, 5.4, 0.22, 1.2).wait(0.24),
        burst(0.0, 18, 1.3),
        burst(0.12, 18, 1.0),
        burst(0.24, 34, 1.2),
        // El charco crece hasta llenarlo todo.
        emit(&PUDDLE).wait(0.2).flat().life(2.4).from(at(0.0, 0.045, 0.0)).spin(e(1) * 360.0, 0.0).wide(4.6).frame(min(age() * 5.0, 5.0)).tint(0xE8323C).alpha(fade(0.0, 0.14)),
        // Una fuente que sube y se agota.
        emit(&BLOOD).wait(0.24).during(1.1, 90.0).any(3).life(mid(4, 0.7, 1.1)).from(at(wide(1, 0.12), 0.5, wide(2, 0.12))).fly(toward(r(1) * 360.0, mid(2, 68.0, 88.0)), mid(3, 3.6, 7.4)).pull(-13.0).lands(0.0, 14.0).wide(mid(4, 0.1, 0.22)),
        emit(&SPLAT).wait(0.24).life(0.3).from(at(0.0, 1.2, 0.0)).any(4).wide(grow(0.9, 2.6, 3.0)).alpha(fade(0.0, 0.5)),
        wave(0xE01828, 5.4, 0.5).wait(0.24),
        // Y del charco salen manos.
        emit(&HAND).wait(0.8).upright().during(0.55, 14.0).life(mid(4, 1.3, 1.5)).from(turn(14.0, mid(2, 0.7, 1.6), 0.5)).frame(sprout(12.0, rest(floor(age() * 6.0 + r(3) * 3.0), 3.0) + 3.1)).wide(0.8).tint(0xE8323C).solid(),
        emit(&MIST).any(4).during(2.0, 9.0).life(1.1).from(disc(1.2, 0.25)).fly(up(), 0.4).wide(grow(0.8, 1.7, 2.0)).tint(0x8C0F1A).alpha(fade(0.2, 0.7) * 0.5),
    ]
}

fn pixels() -> Vec<Emit> {
    const LONG: f32 = 0.95;
    // El cuerpo entero, en cubitos: de los pies a la cabeza se sueltan y suben.
    let tall = || floor(r(1) * 15.99) * 0.122 + 0.06;
    let free = || clamp(age() - tall() * (LONG / 1.95) - 0.12, 0.0, 9.0);
    let cube = |n: u32, big: f32| {
        // Ancho en los brazos, estrecho en la cabeza y en las piernas.
        let arms = below(abs(tall() - 1.05), 0.4);
        let side = (floor(r(2) * 7.99) * 0.122 - 0.427) * pick(arms, 1.0, 0.5);
        let deep = floor(r(3) * 1.99) * 0.13 - 0.065;
        let (a, gone) = (r(4) * 1440.0, free());
        emit(&DOT).burst(n).life(2.1).path([deep + cos(&a) * &gone * 1.3, tall() + &gone * &gone * 1.5 + &gone * 0.3, side + sin(&a) * &gone * 1.3]).wide(clamp(1.0 - free() * 0.85, 0.0, 1.0) * big)
    };
    let mut solid = cube(150, 0.135).solid();
    // Del morado al cian, según la altura; al soltarse, blanco.
    let k = || tall() * 0.5;
    solid.tint = [clamp(0.6 - k() * 0.55 + free() * 1.6, 0.0, 1.0), clamp(k() * 0.75 + 0.12 + free() * 1.6, 0.0, 1.0), M::N(1.0), M::N(1.0)];
    vec![
        solid,
        cube(40, 0.07).glow().tint(0xBFF4FF),
        // La línea que lo va borrando.
        emit(&DOT).glow().life(LONG).path(at(0.0, t() * 1.95 + 0.05, 0.0)).size(1.7, 0.05).tint(0x9CF4FF),
        emit(&HALO).glow().life(LONG).path(at(0.0, t() * 1.95 + 0.05, 0.0)).wide(2.8).tint(0x2F6BFF).alpha(0.7),
        wave(0x40D8FF, 4.6, 0.5),
        wave(0xA050FF, 3.4, 0.6),
        emit(&GLYPH).glow().during(1.6, 26.0).any(3).life(mid(4, 0.6, 1.1)).from(disc(1.0, 0.1)).fly(up(), mid(4, 0.8, 2.2)).wide(0.14).tint(0x7FB8FF).alpha(fade(0.1, 0.4)),
        emit(&STAR4).glow().wait(LONG).burst(16).looped(10.0).life(mid(4, 0.5, 1.0)).from(at(0.0, 1.9, 0.0)).fly(anywhere(), mid(3, 0.8, 3.2)).drag(2.0).wide(mid(4, 0.16, 0.32)).tint(0xBFE8FF),
        flash(0x7FA8FF, 4.0, 0.25, 1.9).wait(LONG),
    ]
}

fn frozen() -> Vec<Emit> {
    // Las púas brotan cada vez más lejos.
    let spikes = |wait: f32, seconds: f32, each: f32, far: f32, tall: f32| emit(&SPIKE).wait(wait).upright().during(seconds, each).life(2.2 - wait).from(turn(each, mid(2, far * 0.8, far * 1.15), tall * 0.48)).spin(wide(1, 8.0), 0.0).wide(tall * 0.41).frame(floor(r(3) * 2.99) * 5.0 + sprout(20.0, 4.1)).solid();
    let storm = |reach: f32, speed: f32| {
        let a = r(1) * 360.0 + age() * speed;
        let d = mid(2, reach * 0.55, reach);
        at(cos(&a) * &d, mid(3, 0.1, 1.9) + age() * 0.8, sin(&a) * &d)
    };
    vec![
        emit(&CRACK).flat().life(2.4).from(at(0.0, 0.05, 0.0)).wide(5.0).frame(clamp(age() * 9.0, 0.0, 3.5)).tint(0xC4ECFF).alpha(fade(0.0, 0.3)),
        pool(0x3E95E8, 5.0, 2.2),
        spikes(0.0, 0.16, 36.0, 0.42, 2.5),
        spikes(0.16, 0.22, 40.0, 1.0, 1.7),
        spikes(0.36, 0.3, 44.0, 1.65, 1.15),
        wave(0x9CDCFF, 6.0, 0.6),
        flash(0x9CDCFF, 5.0, 0.24, 1.0),
        emit(&SNOW).during(2.0, 50.0).any(4).life(mid(4, 0.6, 1.1)).path(storm(1.9, 330.0)).wide(mid(4, 0.13, 0.28)).alpha(fade(0.15, 0.3)),
        emit(&DOT).during(2.0, 60.0).life(mid(4, 0.5, 0.9)).path(storm(1.6, 470.0)).wide(mid(4, 0.05, 0.09)).tint(0xE8F8FF).alpha(fade(0.15, 0.3)),
        emit(&MIST).during(1.9, 14.0).any(4).life(mid(4, 0.7, 1.2)).path(storm(1.6, 200.0)).wide(grow(0.9, 1.9, 2.0)).tint(0xE4F5FF).alpha(fade(0.3, 0.5) * 0.4),
        stones(12, 6.0).tint(0xCFEFFF),
    ]
}
