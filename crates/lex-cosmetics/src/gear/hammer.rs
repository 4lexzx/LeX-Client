//! El martillo del trueno: un bloque de acero cepillado con los cantos en bisel, un cordón
//! trenzado alrededor de cada boca, el mango forrado de cuero y su correa. A ratos se eleva,
//! le caen tres rayos del cielo, se queda cargado y baja.

use std::f32::consts::TAU;
use std::sync::Arc;

use super::*;
use crate::craft::P2;
use crate::light::art::{bell, bolts, cell, dice, ease, halo, shock};

/// Acero claro, casi blanco donde le da la luz.
const BRUSHED: Ramp = Ramp([0x1E2024, 0x4C5057, 0x83888F, 0xB4B9BF, 0xDDE1E5, 0xFFFFFF]);
/// Cuero oscuro del mango.
const HIDEBOUND: Ramp = Ramp([0x1C0F0A, 0x352016, 0x523424, 0x734A34, 0x97684C, 0xC2946F]);
/// El color de sus rayos, y el del cordón encendido.
const SPARK: u32 = 0x58B4FF;
const LIVE: u32 = 0xD8F4FF;

/// Medio largo de la cabeza: hasta dónde llega el cuerpo y hasta dónde, el bisel de la boca.
const NECK: f32 = 2.5;
const END: f32 = 3.7;
/// Medio alto, medio fondo y lo que se come cada canto: en el cuerpo y en la boca.
const TRUNK: [f32; 3] = [2.1, 1.95, 0.46];
const LIP: [f32; 3] = [1.42, 1.3, 0.34];

/// Qué es cada cara de la cabeza.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Slab {
    Side,
    Edge,
    Bevel,
    Corner,
    Mouth,
}
/// Dónde cae un punto: en qué cara, hacia qué lado mira (0 atrás, 1 abajo, 2 delante, 3
/// arriba), a cuánto del centro, a lo largo de la cabeza y de través, y a cuánto del borde.
struct On {
    slab: Slab,
    side: usize,
    at: P2,
    room: f32,
}

/// La cabeza, algo mayor con `more`; con `only`, solo esas caras.
fn head(b: &mut Bone, o: V3, more: f32, only: Option<Slab>, f: impl Fn(On) -> Rgba + Send + Sync + 'static) {
    let f = Arc::new(f);
    let shows = |s: Slab| only.is_none_or(|o| o == s);
    // Los ocho vértices de un corte, desde arriba hacia atrás y dando la vuelta.
    let cut = |x: f32, [tall, deep, slope]: [f32; 3]| {
        let (h, d) = (tall + more, deep + more);
        let (a, e) = (h - slope, d - slope);
        [[h, e], [a, d], [-a, d], [-h, e], [-h, -e], [-a, -d], [a, -d], [h, -e]].map(|[y, z]| plus(o, [x, y, z]))
    };
    let trunk = [-NECK, NECK].map(|x| cut(x, TRUNK));
    let lips = [-END - more, END + more].map(|x| cut(x, LIP));
    for i in 0..8 {
        let (j, side) = ((i + 1) % 8, i / 2);
        // Las impares son las caras grandes; las pares, los cantos.
        let [slab, bevel] = if i % 2 == 1 { [Slab::Side, Slab::Bevel] } else { [Slab::Edge, Slab::Corner] };
        let out = minus(between(trunk[0][i], trunk[0][j], 0.5), plus(o, [-NECK, 0.0, 0.0]));
        let wide = long(minus(trunk[0][j], trunk[0][i]));
        // La de delante se recorre de abajo arriba.
        let up = if side == 2 { -1.0 } else { 1.0 };
        if shows(slab) {
            let g = f.clone();
            facet(b, [trunk[0][i], trunk[1][i], trunk[1][j], trunk[0][j]], out, move |w, t, _| {
                let at = [(t * 2.0 - 1.0) * NECK, (0.5 - w) * wide * up];
                g(On { slab, side, at, room: (NECK - at[0].abs()).min(wide * 0.5 - at[1].abs()) })
            });
        }
        if shows(bevel) {
            for (k, body, lip) in [(-1.0f32, trunk[0], lips[0]), (1.0, trunk[1], lips[1])] {
                let g = f.clone();
                let narrow = long(minus(lip[j], lip[i]));
                let tall = long(minus(between(lip[i], lip[j], 0.5), between(body[i], body[j], 0.5)));
                facet(b, [body[i], body[j], lip[j], lip[i]], plus(out, [k, 0.0, 0.0]), move |w, t, _| {
                    let (x, y) = ((w - 0.5) * tall, (0.5 - t) * wide);
                    let half = (wide + (narrow - wide) * w) * 0.5;
                    g(On { slab: bevel, side, at: [x, y * up], room: (tall * 0.5 - x.abs()).min(half - y.abs()) })
                });
            }
        }
    }
    if shows(Slab::Mouth) {
        let [h, d, slope] = LIP;
        for (k, face) in [(-1.0f32, Face::West), (1.0, Face::East)] {
            let (g, z0) = (f.clone(), o[2]);
            let y0 = o[1];
            let paint = brush(move |s| {
                let [y, z] = [s.at[1] - y0, s.at[2] - z0];
                let room = (h - y.abs()).min(d - z.abs()).min((h + d - slope - y.abs() - z.abs()) * 0.7071);
                if room < 0.0 { CLEAR } else { g(On { slab: Slab::Mouth, side: 0, at: [z, y], room }) }
            });
            b.cube([o[0] + k * (END + more) - if k > 0.0 { 0.02 } else { 0.0 }, o[1] - h, o[2] - d], [0.02, h * 2.0, d * 2.0], &paint).only(&[face]);
        }
    }
}

/// El cordón de los biseles, trenzado con tres cabos. Si el punto cae en uno, lo alto que va.
fn braid([across, along]: P2) -> Option<f32> {
    let mut top: Option<(f32, f32)> = None;
    for k in 0..3 {
        let a = (along / 1.72 + k as f32 / 3.0) * TAU;
        let (far, high) = ((across - a.sin() * 0.31).abs(), (a * 2.0).sin());
        // El de encima deja un filo de sombra en el de debajo.
        if far < 0.17 && top.is_none_or(|t| high > t.0) {
            top = Some((high, far));
        }
    }
    top.filter(|t| t.1 < 0.105).map(|t| t.0 * 0.5 + 0.5)
}

/// Lo que cambia el tono del acero de un punto a otro: los pelos del cepillado en diagonal,
/// manchas suaves, algún arañazo y un reflejo ancho que cruza la cara.
fn brushing([x, y]: P2, seed: u32) -> f32 {
    let (a, b) = (x * 0.86 + y * 0.5, y * 0.86 - x * 0.5);
    let far = seed as f32 * 7.3;
    let hair = (cloud(a * 0.55 + far, b * 7.0, 3) - 0.5) * 0.15 + (cloud(a * 1.6 + far, b * 13.0, 5) - 0.5) * 0.09;
    let stain = (cloud(x * 0.8 + far, y * 0.8 + 3.0, 8) - 0.5) * 0.18;
    let scratch = if cloud(a * 0.4 + far, b * 9.0 + 5.0, 13) > 0.86 { 0.1 } else { 0.0 };
    hair + stain + scratch + bell(a - 0.7 + (seed % 3) as f32 * 0.6, 0.9) * 0.13
}

/// De qué color es cada punto de la cabeza.
fn steel(p: On) -> Rgba {
    let On { slab, side, at, room } = p;
    let grain = brushing(at, side as u32 * 5 + slab as u32);
    let (light, rim) = match slab {
        Slab::Side => ([0.7, 0.42, 0.62, 0.86][side], 0.12),
        Slab::Edge | Slab::Corner => ([0.95, 0.52, 0.46, 0.92][side], 0.0),
        Slab::Mouth => (0.6, 0.12),
        Slab::Bevel => {
            // Un marco claro y, dentro, el cordón sobre fondo oscuro.
            let base = [0.62, 0.4, 0.56, 0.74][side];
            return if room < 0.17 {
                BRUSHED.smooth(base + 0.2 + grain * 0.6)
            } else {
                match braid(at) {
                    Some(high) => BRUSHED.smooth(base * 0.8 + high * 0.34),
                    None => BRUSHED.smooth(0.05 + base * 0.08),
                }
            };
        }
    };
    // En las dos caras grandes, un surco cerca del mango que sube un escalón en cada punta.
    if slab == Slab::Side && side % 2 == 0 {
        let low = -1.24 + ease((at[0].abs() - 1.15) / 0.36) * 0.38;
        let off = at[1] - low;
        if off.abs() < 0.075 {
            return BRUSHED.smooth(0.1);
        }
        if (0.075..0.19).contains(&off) {
            return BRUSHED.smooth(light + 0.2 + grain * 0.5);
        }
    }
    BRUSHED.smooth(light + grain + if room < rim { 0.2 } else if room < rim + 0.13 { -0.07 } else { 0.0 })
}

pub fn hammer() -> Model {
    let mut m = base("body-hammer", 6.4);
    let c = C.turn();
    // 0: arriba; 1: los tres rayos; 2: la onda del suelo; 3: cargado; 4: con alas.
    m.before.push(C.set(0, keys(&c, &[(0.04, 0.0), (0.24, 1.0), (0.68, 1.0), (0.8, 0.0)]) * C.now()));
    m.before.push(C.set(1, (arc(&c, 0.28, 0.29, 0.33, 0.36) + arc(&c, 0.38, 0.39, 0.42, 0.46) + arc(&c, 0.5, 0.51, 0.57, 0.62)) * C.now()));
    m.before.push(C.set(2, clamp((&c - 0.51) * 3.2, 0.0, 1.0) * C.now()));
    m.before.push(C.set(3, arc(&c, 0.28, 0.3, 0.8, 0.98) * C.now()));
    m.before.push(C.set(4, winged(1.0, 0.0) * (1.0 - own(0))));
    presses(&mut m, 6);
    let strap = Hang { links: 1, rest: 0.0, run: 30.0, fall: 3.0, swim: 5.0, low: 0.0, force: 70.0, brake: 7.0, quick: 13.0, wave: 0.7, aside: 1.8 };
    m.before.extend(C.hang(strap, [M::N(0.0), M::N(0.0)]));
    baldric(&mut m, -1.0, LEATHER, M::N(1.0));

    // La luz: tres rayos del cielo, cuatro sueltos y un resplandor, uno al lado de otro; y
    // aparte, la onda del suelo.
    let volts = m.light([512, 256], true, {
        let (sky, loose, ball) = (bolts(3, [6.0, 22.0], 0.2, SPARK, false, 5), bolts(4, [2.8, 8.4], 0.1, SPARK, true, 40), halo(SPARK));
        move |u, v| match (u * 8.0) as usize {
            0..3 => sky(u * 8.0 / 3.0, v),
            3..7 => loose(u * 2.0 - 0.75, v),
            _ => ball(u * 8.0 - 7.0, v),
        }
    });
    let ring = m.light([256, 256], true, shock(SPARK, 6));
    m.lights[ring].burns((1.0 - own(2)) * clamp(own(2) * 12.0, 0.0, 1.0));
    let part = |i: usize| cell(i, 8);

    let o = [-2.7, 20.8, 4.9];
    slung(&mut m, o, true, M::N(0.0), [M::N(0.0), M::N(0.0), caped(0.3, 0.0)]);
    let b = m.bone("lexMartillo", "lexColgada", o);
    b.turn([0.0, 0.0, -32.0]);
    // Con alas va cabeza abajo entre las dos, con el mango hacia arriba; al elevarse, se
    // endereza y queda sobre tu cabeza.
    b.moves(own(0) * 2.7 + own(4) * 3.9, own(0) * (13.2 + sin(life() * 90.0) * 0.4) - own(4) * 6.6, own(0) * 2.7 + own(4) * 0.5);
    b.rotates("", "", own(0) * 32.0 + own(4) * 198.0 + own(1) * buzz(2600.0, 0.0) * 4.0);
    head(b, o, 0.0, None, steel);
    let p = |x: f32, y: f32, z: f32| plus(o, [x, y, z]);
    // Encima, un disco; del lado del mango, una placa en dos escalones.
    lathe(b, o, &[[2.04, 1.3], [2.34, 1.24], [2.48, 0.98], [2.48, 0.0]], 12, false, |turn, y, _| {
        let light = ((turn - 0.4) * TAU).cos() * 0.1;
        BRUSHED.smooth(if y > 2.44 { 0.84 + light } else { 0.62 + light })
    });
    b.block(p(0.0, -2.28, 0.0), [3.1, 0.5, 2.6], &plate_metal(BRUSHED, 0.62, 5)).block(p(0.0, -2.72, 0.0), [2.1, 0.5, 1.8], &plate_metal(BRUSHED, 0.5, 7));
    // El mango: el cuero va en tiras, en espiral, con un aro fino cada poco, y acaba en pomo.
    let line = [(-2.9, 0.86), (-3.3, 0.86), (-3.36, 0.56), (-10.2, 0.52), (-10.24, 0.72), (-10.5, 0.84), (-11.15, 0.84), (-11.46, 0.6), (-11.5, 0.0)].map(|(y, r)| (p(0.0, y, 0.0), r));
    tube(b, &line, BACK, 10, |turn, d, r, s| {
        let light = (1.0 - ((turn - 0.06 + 0.5).rem_euclid(1.0) - 0.5).abs() * 4.0).max(0.0) * 0.3 - (0.2 - (turn - 0.5).abs()).max(0.0) * 0.6;
        if !(0.5..7.32).contains(&d) || r > 0.6 {
            return BRUSHED.smooth(0.56 + light * 1.2 + if r > 0.8 && d > 7.6 && (turn * 8.0).rem_euclid(1.0) < 0.22 { -0.3 } else { 0.0 });
        }
        let (ring, wrap) = ((d - 0.62).rem_euclid(1.3), (d / 0.62 + turn).rem_euclid(1.0));
        if ring < 0.15 {
            BRUSHED.smooth(0.66 + light)
        } else {
            HIDEBOUND.smooth(0.4 + light + if wrap < 0.18 { -0.24 } else if wrap < 0.4 { 0.12 } else { 0.0 } + (chance(s.x, s.y, 4) - 0.5) * 0.07)
        }
    });
    // Cargado, se enciende el cordón y saltan rayos sueltos por el acero y por el mango. De
    // normal se le escapa alguno muy de vez en cuando.
    let b = m.bone("lexRunas", "lexMartillo", o);
    b.scales(shown(below(0.03, own(3))));
    head(b, o, 0.03, Some(Slab::Bevel), |p| if p.room >= 0.17 && braid(p.at).is_some() { lit(LIVE) } else { CLEAR });
    let b = m.bone("lexHalo", "lexMartillo", o);
    b.scales(grown(own(3) * (0.86 + buzz(1300.0, 0.0) * 0.06) + own(1) * 0.5));
    b.pane(volts, p(-6.5, -6.5, 0.0), [13.0, 13.0, 0.0], Face::South, part(7)).pane(volts, p(0.0, -6.5, -6.5), [0.0, 13.0, 13.0], Face::East, part(7));
    for i in 0..8 {
        let f = i as f32;
        let (at, along, out) = if i < 6 {
            // Alrededor de la cabeza, a lo largo.
            let (s, k) = (f * 60.0 + 14.0).to_radians().sin_cos();
            (p(if i % 2 == 0 { 0.9 } else { -0.9 }, s * 2.6, k * 2.45), unit([1.0, k * 0.34, s * -0.34]), [0.0, s, k])
        } else {
            (p(0.0, -6.6, 0.0), UP, if i == 6 { BACK } else { [1.0, 0.0, 0.0] })
        };
        let b = m.bone(&format!("lexArco{i}"), "lexMartillo", at);
        b.scales(shown(below(dice(13.0, f * 71.0), own(3) * 0.42 + 0.003)));
        b.pane(volts, plus(at, [-1.4, -4.2, 0.0]), [2.8, 8.4, 0.0], Face::South, part(3 + i % 4)).leant(at, aim(along, out));
    }
    // La correa: un lazo de cuero que sale del pomo y siempre cuelga hacia abajo.
    let q = p(0.0, -11.3, 0.0);
    let [x, z] = C.link(0);
    let b = m.bone("lexCorrea", "lexMartillo", q);
    b.rotates(x, "", z + 32.0 - own(0) * 32.0 - own(4) * 190.0);
    hoop(b, plus(q, [0.0, -1.85, 0.0]), [0.78, 0.0, 0.35], [0.0, 1.95, 0.0], 14, [0.0, 1.0], [0.72, 0.2], |a| HIDEBOUND.smooth(0.46 + daylight(a.spot.face) * 0.8 + if a.v.abs() > 0.72 { 0.16 } else { 0.0 }));

    // Los rayos del cielo: cada vez cae uno, sobre el martillo en alto.
    for n in 0..3 {
        let at = [0.0, 36.2, 7.6];
        let b = m.bone(&format!("lexRayo{n}"), "lexColgada", at);
        let who = rest(floor(life() * 14.0) * 1.7 + n as f32, 3.0);
        b.scales(shown(both(below(0.25, own(1)), below(who, 1.0))));
        b.pane(volts, plus(at, [-3.0, 0.0, 0.0]), [6.0, 22.0, 0.0], Face::South, part(n)).pane(volts, plus(at, [0.0, 0.0, -3.0]), [0.0, 22.0, 6.0], Face::East, part((n + 1) % 3));
    }
    // Y la onda que corre por el suelo, con cuatro grietas de luz.
    let floor_at = [0.0, 0.3, 0.0];
    m.bone("lexOnda", "root", floor_at).scales(pick(below(0.01, own(2)), 0.1 + rise(&own(2), 0.0, 0.9) * 0.9, 0.0)).pane(ring, [-17.0, 0.3, -17.0], [34.0, 0.0, 34.0], Face::Up, [0.0, 0.0, 1.0, 1.0]);
    for i in 0..4 {
        let b = m.bone(&format!("lexGrieta{i}"), "root", floor_at);
        b.scales(shown(both(both(below(0.03, own(2)), below(own(2), 0.5)), below(dice(17.0, i as f32 * 37.0), 0.66))));
        b.pane(volts, [-1.7, 0.36, 2.0], [3.4, 0.0, 12.0], Face::Up, part(3 + i)).leant(floor_at, [0.0, i as f32 * 90.0 + 32.0, 0.0]);
    }
    m
}
