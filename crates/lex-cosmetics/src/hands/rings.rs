//! Los diez anillos: cinco de bronce viejo en cada antebrazo, sin guante.

use super::*;

const BRONZE: Ramp = Ramp([0x140B07, 0x2E1D11, 0x52371F, 0x805833, 0xB98A54, 0xF0D2A0]);
const SUN: Ramp = Ramp([0x7A2E04, 0xC85A08, 0xFF8E16, 0xFFBC40, 0xFFE38C, 0xFFFDF0]);

/// El contorno del brazo con las esquinas en chaflán: así el anillo va pegado.
const SNUG: [[f32; 2]; 8] = [[2.42, -1.86], [2.42, 1.86], [1.86, 2.42], [-1.86, 2.42], [-2.42, 1.86], [-2.42, -1.86], [-1.86, -2.42], [1.86, -2.42]];

/// El metal: bronce liso con los cantos claros y una ranura por la que corre la luz, partida
/// a trechos por una marca. `hot`: recién soltado, casi todo luz.
fn metal(a: &Along, hot: bool) -> Rgba {
    let n = (a.d * 6.0).floor() as i32;
    if !matches!(a.spot.face, Face::South | Face::North) {
        return BRONZE.at(0.66 + daylight(a.spot.face));
    }
    let row = ((a.v + 1.0) * 2.5).floor() as i32;
    let wave = (1.0 - ((a.t * 2.0 - a.spot.time).rem_euclid(1.0) - 0.5).abs() * 3.0).max(0.0);
    let mark = n.rem_euclid(9) == 0;
    let worn = if chance(n, row, 9) > 0.86 { 0.1 } else { 0.0 };
    match row {
        2 if mark => BRONZE.at(0.86),
        2 => SUN.glow(if hot { 0.96 } else { 0.42 + wave * 0.5 }),
        _ if hot => SUN.glow(0.5 + if row >= 4 { 0.16 } else { 0.0 }),
        4.. => BRONZE.at(0.94 - worn),
        3 => BRONZE.at(0.68 - worn),
        1 => BRONZE.at(0.5 - worn),
        _ => BRONZE.at(0.3 - worn),
    }
}
/// Un anillo ceñido al brazo.
fn tight(b: &mut Bone, at: V3) {
    const SIZE: [f32; 2] = [0.8, 0.26];
    let round: f32 = (0..8).map(|i| (SNUG[(i + 1) % 8][0] - SNUG[i][0]).hypot(SNUG[(i + 1) % 8][1] - SNUG[i][1])).sum();
    let mut from = 0.0;
    for i in 0..8 {
        let [p, q] = [SNUG[i], SNUG[(i + 1) % 8]].map(|[x, z]| plus(at, [x, 0.0, z]));
        let (l, out, start) = (long(minus(q, p)), minus(between(p, q, 0.5), at), from);
        let paint = brush(move |s| {
            let d = start + s.at[1] - p[1];
            let v = if matches!(s.face, Face::East | Face::West) { (s.at[2] - p[2]) / (SIZE[1] / 2.0) } else { (s.at[0] - p[0]) / (SIZE[0] / 2.0) };
            metal(&Along { t: (d / round).clamp(0.0, 1.0), d, v, spot: *s }, false)
        });
        beam(b, p, q, out, SIZE, 0.06, &paint);
        from += l;
    }
}
/// El mismo, suelto: redondo y encendido.
fn loose(b: &mut Bone, at: V3) {
    hoop(b, at, [3.0, 0.0, 0.0], [0.0, 0.0, 3.0], 16, [0.0, 1.0], [0.8, 0.34], |a| metal(a, true));
}

/// Diez anillos: cinco ceñidos a cada antebrazo, sin abultar, que bajan de golpe hacia el
/// puño al pegar. Unas veces salen disparados uno tras otro, dan vueltas a tu
/// alrededor en espiral con su estela y vuelven a su sitio; otras se colocan detrás de ti en
/// una rueda, se atan con hilos de luz y sueltan una onda.
pub fn ten() -> Model {
    let mut m = base("hand-tenrings", 7.4);
    let c = C.turn();
    m.before.extend(C.by_turns());
    let (swirl, wheel) = ((1.0 - C.other()) * C.now(), C.other() * C.now());
    // a0…a4: cuánto se ha ido cada anillo. El del puño sale el primero y vuelve el último.
    let gone = |j: usize| C.var(&format!("a{j}"));
    for j in 0..5 {
        let f = j as f32;
        let (go, back) = (0.08 + f * 0.022, 0.8 - f * 0.022);
        let x = keys(&c, &[(go, 0.0), (go + 0.13, 1.0), (back, 1.0), (back + 0.13, 0.0)]) * C.now();
        m.before.push(format!("variable.lex_man_a{j} = {x};"));
    }
    // 0: cargados; 1: por dónde van dando vueltas; 2: la rueda; 3: la onda; 4: las estelas.
    m.before.push(C.set(0, (arc(&c, 0.0, 0.07, 0.16, 0.28) + arc(&c, 0.86, 0.93, 0.95, 1.0)) * C.now()));
    m.before.push(C.set(1, rise(&c, 0.05, 0.95) * (C.other() * -950.0 + 1260.0)));
    m.before.push(C.set(2, arc(&c, 0.3, 0.42, 0.68, 0.78) * &wheel));
    m.before.push(C.set(3, clamp((&c - 0.47) * 4.0, 0.0, 1.0) * &wheel));
    m.before.push(C.set(4, arc(&c, 0.22, 0.34, 0.66, 0.78) * &swirl));
    for (k, side) in SIDES {
        let arm = format!("lexAire{side}");
        for j in 0..5usize {
            let f = j as f32;
            let at = spot(k, 0.0, 13.3 + f * 1.16, 0.0);
            let b = m.bone(&format!("lexAnillo{side}{j}"), &arm, at);
            // Al pegar caen hacia el puño; cargados, vibran.
            b.moves("", hit() * -(0.2 + f * 0.36) + own(0) * buzz(1900.0, f * 70.0) * 0.07, "");
            b.scales(pick(below(gone(j), 0.02), 1.0, 0.001));
            tight(b, at);
        }
        // Los hilos de luz que los unen, y el puño cargado.
        let seed = if k > 0.0 { 4 } else { 23 };
        let b = m.bone(&format!("lexHilos{side}"), &arm, spot(k, 0.0, 16.0, 0.0));
        b.scales(pick(below(gone(4), 0.02), 1.0, 0.001));
        crawl(b, k, 12.6, 6.4, 4.7, SUN, seed, 2);
        let fist = spot(k, 0.4, 12.6, 0.0);
        glint(&mut m, &format!("lexPuno{side}"), &arm, fist, 7.0, 0xFFD27A, own(0) * 0.9 + hit() * 0.7);
        sparks(&mut m, &format!("lexMota{side}"), &arm, spot(k, 0.8, 12.6, 0.0), 3, 7.5, 0.34, [SUN.glow(0.95), SUN.glow(0.6)], 0.55 + own(0) * 0.6);
    }
    // Los mismos, sueltos: van con el cuerpo.
    let middle = [0.0, 17.0, 6.4];
    m.bone("lexSueltos", "body", [0.0, 15.0, 0.0]);
    for i in 0..10usize {
        let (j, k) = (i / 2, if i % 2 == 0 { 1.0f32 } else { -1.0 });
        let f = i as f32;
        let from = spot(k, 0.0, 13.3 + j as f32 * 1.16, 0.0);
        let way = own(1) + f * 36.0;
        // En espiral, de las rodillas al pecho; o en la rueda, a la espalda.
        let high = 4.2 + f * 1.62;
        let there = [
            cos(&way) * (C.other() * 1.9 + 10.6) - from[0],
            pick(below(0.5, C.other()), sin(&way) * 12.5 + (middle[1] - from[1]), sin(life() * 88.0 + f * 40.0) * 0.7 + (high - from[1])),
            pick(below(0.5, C.other()), M::N(middle[2]), sin(&way) * 10.6),
        ];
        let b = m.bone(&format!("lexVuelo{i}"), "lexSueltos", from);
        let [x, y, z] = there.map(|v| v * gone(j));
        b.moves(x, y, z).rotates(gone(j) * 90.0, pick(below(0.5, C.other()), M::N(0.0), 0.0 - way), "");
        b.scales(pick(below(gone(j), 0.02), M::N(0.001), 1.0 - gone(j) * 0.16));
        loose(b, from);
        // Su estela: rayas que se quedan atrás, más cortas cuanto más finas.
        let hub = [0.0, high, 0.0];
        let b = m.bone(&format!("lexEstela{i}"), "lexSueltos", hub);
        b.rotates("", 0.0 - (own(1) + f * 36.0), "").moves("", sin(life() * 88.0 + f * 40.0) * 0.7, "");
        b.motion.scale = [grown(own(4)).to_string(), grown(own(4)).to_string(), grown(own(4)).to_string()];
        let first = b.cubes.len();
        hoop(b, hub, [10.6, 0.0, 0.0], [0.0, 0.0, 10.6], 6, [-0.24, -0.014], [5.2, 0.1], move |a| {
            let lane = ((a.v + 1.0) * 8.0).floor() as i32;
            let long = chance(lane, i as i32, 57);
            if long < 0.5 || 1.0 - a.t > (long - 0.44) * 1.6 { CLEAR } else { SUN.glow(0.3 + a.t * 0.42) }
        });
        for c in &mut b.cubes[first..] {
            c.only = vec![Face::North, Face::South];
        }
    }
    // La rueda: el aro que los ata, la estrella de diez puntas y el corazón.
    let b = m.bone("lexRueda", "lexSueltos", middle);
    b.rotates("", "", 0.0 - own(1));
    b.motion.scale = [grown(own(2)).to_string(), grown(own(2)).to_string(), "1".into()];
    hoop(b, middle, [12.5, 0.0, 0.0], [0.0, 12.5, 0.0], 20, [0.0, 1.0], [0.2, 0.2], |a| SUN.glow(if (a.d * 0.8).rem_euclid(1.0) < 0.7 { 0.95 } else { 0.55 }));
    hoop(b, middle, [7.0, 0.0, 0.0], [0.0, 7.0, 0.0], 14, [0.0, 1.0], [0.16, 0.16], |a| if (a.d * 0.45).rem_euclid(1.0) < 0.6 { SUN.glow(0.8) } else { CLEAR });
    let at = |i: usize| {
        let (s, q) = (i as f32 * 36.0).to_radians().sin_cos();
        plus(middle, [q * 12.4, s * 12.4, 0.0])
    };
    for i in 0..10 {
        beam(b, at(i), at((i + 3) % 10), BACK, [0.2, 0.12], 0.0, &brush(|s| SUN.glow(if s.y % 5 == 0 { 1.0 } else { 0.66 })));
    }
    glint(&mut m, "lexCorazon", "lexSueltos", plus(middle, [0.0, 0.0, 1.2]), 11.0, 0xFFE3A0, own(2) * (0.7 + buzz(420.0, 0.0) * 0.08));
    wave_ring(&mut m, "lexOnda", "lexSueltos", plus(middle, [0.0, 0.0, 0.6]), [[15.0, 0.0, 0.0], [0.0, 15.0, 0.0]], 0.7, SUN, own(3));
    m
}
