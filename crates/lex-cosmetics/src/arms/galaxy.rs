//! Galaxia: metal que enmarca un trozo de cielo, lunas, planetas con anillos y
//! constelaciones.

use std::f32::consts::TAU;

use super::*;
use crate::paint::{cloud, smoke};

const SPACE: Ramp = Ramp([0x080524, 0x160D4C, 0x2B1A86, 0x4E34C4, 0x8C64F0, 0xD8C2FF]);
const DUST: Ramp = Ramp([0x1A0630, 0x4A1068, 0x8A1E90, 0xD044B0, 0xFF8AC8, 0xFFE0F2]);
const MOON: Ramp = Ramp([0x4C4868, 0x7E7A9C, 0xB2AEC6, 0xDCD8E2, 0xF6F0E8, 0xFFFFFF]);
const NIGHT: Ramp = Ramp([0x0A0A1C, 0x141432, 0x20204C, 0x31316C, 0x4A4A94, 0x7C7CC8]);

/// Un trozo de cielo: nubes de gas que se mueven y estrellas que titilan.
fn sky(at: V3, time: f32) -> Rgba {
    let (s, c) = (time * TAU).sin_cos();
    let gas = smoke(at[0] * 0.16 + s * 0.35 + 3.0, at[1] * 0.16 + c * 0.35, 5);
    let warm = cloud(at[0] * 0.13 - c * 0.3, at[1] * 0.13 + 9.0 + s * 0.3, 8);
    let q = |v: f32| (v * 2.0 + 0.5).floor() as i32;
    let own = chance(q(at[0]) + q(at[2]) * 7, q(at[1]), 19);
    if own > 0.93 {
        let beat = ((own * 90.0 + time) * TAU).sin();
        return lit(if beat > 0.4 { 0xFFFFFF } else if beat > -0.4 { 0xD6D8FF } else { 0x7C78D8 });
    }
    if warm > 0.56 { DUST.glow(gas * 0.95) } else { SPACE.glow(gas * 1.05 - 0.06) }
}
fn space(d: &Dot) -> Rgba {
    sky(d.at, d.time)
}
/// Lo de dentro de una silueta, desde `rim` unidades de su borde.
fn window(line: Vec<P2>, rim: f32, half: f32) -> Shape {
    flat(line, move |_, far| if far < rim { -1.0 } else { half }, space).lit()
}
fn moon(d: &Dot) -> Rgba {
    cratered(d, MOON)
}
/// La misma luna, de lo que sea la herramienta.
fn crater(d: &Dot) -> Rgba {
    cratered(d, d.ore())
}
fn cratered(d: &Dot, r: Ramp) -> Rgba {
    let crater = cloud(d.at[0] * 0.9 + 5.0, d.at[1] * 0.9, 27);
    r.at(if d.far < 0.3 { 0.9 } else { 0.6 } + if d.t < 0.5 { 0.1 } else { -0.14 } - if crater > 0.64 { 0.24 } else { 0.0 } + d.grain(0.06, 3))
}
fn silver(base: f32) -> impl Fn(&Dot) -> Rgba + Send + Sync + 'static {
    move |d| d.plate(MOON, base)
}
/// Una estrella de cuatro puntas, con luz.
fn spark(at: V3, r: f32, half: f32, from: f32) -> Shape {
    star(at, 4, [r, r * 0.3], half, move |d| {
        let beat = ((d.time + from) * TAU).sin() * 0.2;
        let l = d.x.hypot(d.y) / r;
        lit(if l < 0.3 + beat { 0xFFFFFF } else if l < 0.62 + beat { 0xE6DCFF } else { 0xA98CFF })
    })
    .lit()
}
/// Un planeta de bandas, con sus anillos.
fn planet(s: &mut Vec<Shape>, at: P2, r: f32, half: f32) {
    let at = [at[0], at[1], 0.0];
    let ring = |d: &Dot| lit(if (0.42..0.6).contains(&d.t) { 0x6A4AB8 } else if d.t < 0.42 { 0xFFD9A0 } else { 0xE8B8FF });
    s.push(orbit(at, [r * 1.25, r * 1.95], 0.3, 24.0, 20.0, ring).lit());
    s.push(ball(at, [r, r, half], move |d| {
        // Bandas inclinadas como los anillos, con su mancha.
        let v = (d.y * 0.94 - d.x * 0.34) / r;
        let wave = v * 4.0 + (d.x * 2.0).sin() * 0.16;
        let spot = (d.x / r - 0.36).hypot((v + 0.36) * 1.5) < 0.24;
        let shade = if d.x - d.y < -0.6 * r { 0.16 } else if d.x - d.y > 0.7 * r { -0.2 } else { 0.0 };
        if spot { DUST.at(0.62 + shade) } else if wave.rem_euclid(1.0) < 0.5 { SPACE.at(0.7 + shade) } else { Ramp([0x5A2A5E, 0x8E4478, 0xC86C86, 0xF0A08A, 0xFFD2A4, 0xFFF2D8]).at(0.62 + shade) }
    }));
    // La mitad de los anillos que pasa por delante.
    s.push(orbit(at, [r * 1.25, r * 1.95], 0.3, 24.0, 20.0, ring).lit());
}
/// Algo que da vueltas alrededor del mango.
fn circling(a: &mut Arm, name: &str, y: f32, far: f32, r: f32, speed: f32, coat: impl Fn(&Dot) -> Rgba + Send + Sync + 'static) {
    a.bone(name, ROOT, [0.0, y, 0.0]);
    a.carve(name, vec![ball([far, y, 0.0], [r; 3], coat)]);
    a.moves(name, |b| _ = b.turn([0.0, 0.0, 14.0]).rotates("", life() * speed, ""));
}
fn handle(s: &mut Vec<Shape>, top: f32) {
    s.push(rod(-8.6, top, 0.8, |d| {
        let dot = d.speck(1.0, 71) > 0.44;
        if dot { MOON.at(0.9) } else if (-7.6..-1.6).contains(&d.y) { d.wrap(NIGHT, 1.15) } else { NIGHT.at(0.42 + d.grain(0.16, 3)) }
    }));
    for y in [-1.4, -7.8] {
        s.push(band(y, 1.2, 0.7));
    }
    s.push(lathe(vec![[-9.6, 0.5], [-9.0, 1.2], [-8.4, 1.1]], fitting(0.5)));
    s.push(spark([0.0, -10.9, 0.0], 2.1, 0.8, 0.0));
}

pub fn sword(a: &mut Arm) {
    let mut s = Vec::new();
    let line = both(&through(&[[0.0, 16.0], [1.3, 13.8], [2.35, 10.6], [2.2, 6.4], [1.75, 2.8], [2.1, -0.4]], 4));
    s.push(flat(line.clone(), |_, far| if far < 0.5 { 0.3 } else { 0.8 }, |d| d.metal(0.0)));
    s.push(window(line, 1.15, 0.9));
    s.push(rod(-8.6, -1.4, 0.85, |d| if d.speck(1.0, 71) > 0.44 { MOON.at(0.9) } else { d.wrap(NIGHT, 1.15) }));
    s.push(band(-5.4, 1.15, 0.6));
    s.push(lathe(vec![[-9.6, 0.5], [-9.0, 1.25], [-8.2, 1.15]], fitting(0.5)));
    s.push(spark([0.0, -10.9, 0.0], 2.2, 0.8, 0.0));
    // La luna, con los cuernos hacia la punta, y el planeta en medio.
    s.push(crescent([0.0, 1.9, 0.0], [5.6, 5.2], 2.4, |far| if far < 0.5 { 0.8 } else { 1.3 }, crater));
    planet(&mut s, [0.0, -1.6], 1.75, 2.1);
    for k in SIDES {
        s.push(spark([5.1 * k, 4.6, 0.0], 1.5, 0.3, 0.5));
    }
    a.carve(ROOT, s);
    circling(a, "lexArmaLuna", 6.4, 3.9, 0.9, 110.0, |d| MOON.at(0.62 + (d.y - d.x) * 0.24 - if d.speck(1.0, 7) > 0.32 { 0.2 } else { 0.0 }));
    circling(a, "lexArmaMarte", 9.6, 3.2, 0.62, -160.0, |d| Ramp([0x4A1410, 0x7E2A1C, 0xB84A2C, 0xE2764A, 0xF8AE80, 0xFFE0C4]).at(0.55 + (d.y - d.x) * 0.3));
    slash(a, [7.0, 20.6], 110.0);
}

pub fn pickaxe(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 6.0);
    // Una luna enorme, con el cielo por dentro.
    let shape = |half: fn(f32) -> f32| crescent([0.0, 0.0, 0.0], [9.0, 8.8], 3.7, half, |d| {
        let r = d.ore();
        r.at(if d.far < 0.4 { if d.t < 0.5 { 0.98 } else { 0.8 } } else { 0.5 } + d.grain(0.06, 3))
    }).turned(180.0);
    s.push(shape(|far| if far < 0.5 { 0.3 } else if far < 1.1 { 0.8 } else { 1.3 }));
    s.push(crescent([0.0, 0.0, 0.0], [9.0, 8.8], 3.7, |far| if far < 1.2 { -1.0 } else { 1.4 }, space).turned(180.0).lit());
    planet(&mut s, [0.0, 6.9], 2.1, 2.3);
    for k in SIDES {
        s.push(spark([4.4 * k, 9.4, 0.0], 1.8, 0.3, 0.2));
        s.push(spark([7.6 * k, 7.0, 0.0], 1.2, 0.3, 0.7));
    }
    s.push(spark([0.0, 11.6, 0.0], 2.3, 0.3, 0.5));
    a.carve(ROOT, s);
    circling(a, "lexArmaLuna", 3.4, 3.0, 0.8, 130.0, |d| MOON.at(0.62 + (d.y - d.x) * 0.24 - if d.speck(1.0, 7) > 0.32 { 0.2 } else { 0.0 }));
    slash(a, [8.0, 16.0], 98.0);
}

pub fn axe(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 7.6);
    // Un eclipse: la luna es el filo y dentro queda el sol tapado.
    s.push(crescent([-4.2, 6.4, 0.0], [6.6, 5.0], 2.5, |far| if far < 0.5 { 0.3 } else if far < 1.1 { 0.8 } else { 1.3 }, |d| {
        let r = d.ore();
        r.at(if d.far < 0.4 { if d.t < 0.5 { 0.98 } else { 0.8 } } else { 0.5 } + d.grain(0.06, 3))
    }).turned(-90.0));
    s.push(crescent([-4.2, 6.4, 0.0], [6.6, 5.0], 2.5, |far| if far < 1.2 { -1.0 } else { 1.4 }, space).turned(-90.0).lit());
    // Los brazos que la sujetan.
    for k in SIDES {
        s.push(vein(bend(&[[0.0, 6.4 + 1.6 * k, 0.0, 0.8], [-1.0, 6.4 + 3.6 * k, 0.0, 0.66], [-2.4, 6.4 + 5.0 * k, 0.0, 0.5]], 8), 1.0, fitting(0.5)));
    }
    s.push(star([-3.5, 6.4, 0.0], 12, [3.0, 2.2], 0.3, |d| {
        let l = d.x.hypot(d.y);
        lit(if l > 2.5 { 0xD048B0 } else if l > 2.1 { 0xFFB050 } else { 0xFFF6D0 })
    }).lit());
    s.push(coin([-3.5, 6.4, 0.0], 1.75, 0.8, |d| rgb(if d.front() { 0x05040C } else { 0x120E28 })));
    s.push(rod(4.4, 8.4, 1.3, fitting(0.5)));
    // Por detrás, un cometa.
    s.push(vein(bend(&[[1.2, 6.4, 0.0, 1.3], [3.4, 7.0, 0.0, 0.95], [5.6, 8.4, 0.0, 0.5], [7.0, 10.0, 0.0, 0.1]], 10), 1.0, |d| if d.t < 0.2 { lit(0xFFFFFF) } else { DUST.glow(0.95 - d.t * 0.6 + ((d.t * 3.0 - d.time) * TAU).sin() * 0.14) }).lit());
    s.push(spark([1.6, 6.4, 0.0], 2.2, 1.4, 0.0));
    a.carve(ROOT, s);
    circling(a, "lexArmaLuna", 10.4, 2.4, 0.75, 130.0, |d| MOON.at(0.62 + (d.y - d.x) * 0.24 - if d.speck(1.0, 7) > 0.32 { 0.2 } else { 0.0 }));
    slash(a, [6.0, 17.0], 104.0);
}

pub fn shovel(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 4.6);
    let line = both(&through(&[[0.0, 14.8], [2.0, 12.4], [3.7, 9.4], [3.6, 6.4], [2.0, 4.6]], 4));
    s.push(flat(line.clone(), |_, far| if far < 0.45 { 0.3 } else { 0.8 }, |d| d.metal(0.0)));
    // Una galaxia espiral.
    let middle: P2 = [0.0, 9.2];
    s.push(
        flat(line, |_, far| if far < 1.1 { -1.0 } else { 0.9 }, move |d| {
            let (x, y) = (d.at[0] - middle[0], (d.at[1] - middle[1]) * 0.8);
            let l = x.hypot(y);
            let arm = (y.atan2(x) + l * 1.35 - d.time * std::f32::consts::PI).rem_euclid(std::f32::consts::PI) / std::f32::consts::PI;
            if l < 0.62 {
                lit(0xFFFBEA)
            } else if l < 1.1 {
                lit(0xFFD6A8)
            } else if arm < 0.42 - l * 0.03 {
                if chance((d.at[0] * 4.0) as i32, (d.at[1] * 4.0) as i32, 3) > 0.72 { lit(0xFFFFFF) } else { DUST.glow(0.94 - l * 0.13) }
            } else {
                sky(d.at, d.time)
            }
        })
        .lit(),
    );
    s.push(crescent([0.0, 6.6, 0.0], [4.6, 4.2], 1.9, |far| if far < 0.5 { 0.8 } else { 1.3 }, crater));
    planet(&mut s, [0.0, 3.2], 1.4, 1.9);
    for k in SIDES {
        s.push(spark([4.4 * k, 8.6, 0.0], 1.3, 0.3, 0.4));
    }
    a.carve(ROOT, s);
    circling(a, "lexArmaLuna", 0.4, 2.7, 0.75, 130.0, |d| MOON.at(0.62 + (d.y - d.x) * 0.24 - if d.speck(1.0, 7) > 0.32 { 0.2 } else { 0.0 }));
    slash(a, [8.0, 19.2], 94.0);
}

pub fn hoe(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 8.0);
    // La luna, de hoz.
    s.push(crescent([-4.8, 3.9, 0.0], [6.2, 5.5], 2.3, |far| if far < 0.5 { 0.3 } else if far < 1.0 { 0.8 } else { 1.3 }, |d| {
        let r = d.ore();
        r.at(if d.far < 0.4 { if d.t < 0.5 { 0.98 } else { 0.8 } } else { 0.5 } + d.grain(0.06, 3))
    }).turned(160.0));
    s.push(crescent([-4.8, 3.9, 0.0], [6.2, 5.5], 2.3, |far| if far < 1.0 { -1.0 } else { 1.4 }, space).turned(160.0).lit());
    planet(&mut s, [0.0, 7.6], 1.95, 2.2);
    s.push(spark([-7.4, 11.0, 0.0], 1.8, 0.3, 0.2));
    s.push(spark([0.0, 12.0, 0.0], 2.1, 0.3, 0.5));
    s.push(spark([3.6, 10.4, 0.0], 1.3, 0.3, 0.8));
    a.carve(ROOT, s);
    // Una estrella que cuelga de la luna.
    let from = [-6.6, 6.0, 0.0];
    dangling(a, "lexArmaEstrella", ROOT, from, 9.0, 0.0);
    a.carve("lexArmaEstrella", vec![vein(vec![(from, 0.3), ([-7.6, 3.8, 0.0], 0.3)], 1.0, fitting(0.6)), spark([-8.0, 2.4, 0.0], 2.0, 0.3, 0.0)]);
    slash(a, [8.0, 16.4], 98.0);
}

pub fn bow(a: &mut Arm) {
    let tip: P2 = [1.6, 9.8];
    strung(a, &Strung { hinge: [-4.0, 3.0], tip, low: None, give: 7.0, draw: 5.0 }, 0xA688FF, 0xFFFFFF);
    let mut s = vec![rod(-2.6, 2.6, 0.88, |d| if d.speck(1.0, 71) > 0.44 { MOON.at(0.9) } else { d.wrap(NIGHT, 1.15) }).at([-4.0, 0.0, 0.0])];
    for k in SIDES {
        s.push(rod(-0.5, 0.5, 1.6, silver(0.52)).at([-4.0, 2.9 * k, 0.0]));
    }
    // El planeta por el que sale la flecha.
    planet(&mut s, [-6.4, 0.0], 1.9, 2.0);
    s.push(block([-6.4, 0.0, 0.0], [8.0, 0.9, 0.9], flat_color(0)).hole());
    a.carve(ROOT, s);
    for (bone, k) in [("lexArmaArriba", 1.0), ("lexArmaAbajo", -1.0)] {
        let mut s = Vec::new();
        // La pala: metal de luna con el cielo por dentro.
        let limb = bend(&[[-4.0, 3.2 * k, 0.0, 1.25], [-4.5, 5.0 * k, 0.0, 1.2], [-3.3, 7.2 * k, 0.0, 1.05], [-1.4, 8.6 * k, 0.0, 0.88], [0.6, 9.4 * k, 0.0, 0.7], [2.2, 10.2 * k, 0.0, 0.5]], 24);
        s.push(vein(limb.clone(), 1.0, silver(0.46)));
        s.push(vein(limb.iter().map(|(p, r)| (*p, (r - 0.45).max(0.25))).collect(), 0.4, space).lit());
        // Una constelación por fuera.
        let stars: Vec<P2> = [[-4.9, 4.2], [-8.0, 5.6], [-7.0, 8.4], [-4.0, 9.6], [-2.6, 12.0], [1.4, 12.4]].iter().map(|p| [p[0], p[1] * k]).collect();
        s.push(stroke(stars.clone(), [0.26, 0.26], 0.3, |d| lit(if ((d.t * 4.0 - d.time) * TAU).sin() > 0.5 { 0xFFFFFF } else { 0x8E74F0 })).lit());
        s.push(stroke(vec![stars[2], [-3.4, 7.0 * k]], [0.26, 0.26], 0.3, |_| lit(0x8E74F0)).lit());
        for (i, r) in [(1, 1.8), (2, 1.3), (3, 1.5), (4, 1.9), (5, 1.3)] {
            s.push(spark([stars[i][0], stars[i][1], 0.0], r, 0.3, i as f32 * 0.2));
        }
        s.push(crescent([2.0, 10.6 * k, 0.0], [1.9, 1.7], 0.9, |_| 0.8, moon).turned(if k > 0.0 { -30.0 } else { -150.0 }));
        a.carve(bone, s);
    }
    // Una estrella fugaz.
    let x = tip[0];
    shaft(a, x, 12.6, NIGHT);
    let mut s = vec![star([x - 14.6, 0.0, 0.0], 4, [2.7, 0.8], 0.3, |d| lit(if d.x.hypot(d.y) < 0.9 { 0xFFFFFF } else { 0xD8C8FF })).turned(0.0).lit()];
    for k in SIDES {
        s.push(vein(bend(&[[x - 13.6, 0.4 * k, 0.0, 0.6], [x - 10.0, 0.9 * k, 0.0, 0.42], [x - 6.4, 0.7 * k, 0.0, 0.1]], 8), 1.0, |d| DUST.glow(0.95 - d.t * 0.5 + ((d.t * 2.0 - d.time) * TAU).sin() * 0.16)).lit());
        s.push(flat(vec![[x - 0.2, 0.3 * k], [x + 0.2, 1.9 * k], [x - 2.0, 1.3 * k], [x - 3.6, 0.3 * k]], even(0.3), |d| if d.far < 0.32 { MOON.at(0.9) } else { SPACE.at(0.62) }));
    }
    a.carve("lexArmaFlecha", s);
    // Una galaxia que se abre en la punta y gira.
    a.bone("lexArmaGiro", "lexArmaCarga", [x - 14.6, 0.0, 0.0]);
    a.carve("lexArmaGiro", vec![target([x - 14.6, 0.0, 0.0], [0.0, 4.2], 0.3, |d| {
        let l = d.t * 4.2;
        let arm = (d.d * 2.0 + l * 0.36).rem_euclid(1.0);
        if l < 0.7 { lit(0xFFFBEA) } else if arm < 0.5 - l * 0.06 { if d.speck(1.0, 3) > 0.3 { lit(0xFFFFFF) } else { DUST.glow(1.0 - d.t * 0.6) } } else if l < 2.2 { SPACE.glow(0.7 - d.t * 0.4) } else { CLEAR }
    }).lit()]);
    a.moves("lexArmaGiro", |b| _ = b.rotates(life() * 260.0, "", ""));
}

/// El tajo: un trozo de cielo con sus estrellas.
fn slash(a: &mut Arm, reach: P2, wide: f32) {
    swoosh(a, reach, wide, wake);
}
pub(super) fn wake(k: f32, v: f32, time: f32) -> Rgba {
    let at = [k * 18.0, v * 12.0, 0.0];
    let gas = smoke(k * 4.0 + 2.0, v * 2.2, 5);
    if v < 0.9 && gas < k * 0.75 - 0.05 {
        return CLEAR;
    }
    if v > 0.92 { lit(0xFFFFFF) } else if v > 0.8 { lit(0xF4B4FF) } else { sky(at, time) }
}
