//! De leyenda, a la espalda: un espadón de verdugo, una calabaza de arena, orbes
//! negros, tentáculos, un escudo que va y vuelve, un arco y un bastón de luz.

use std::f32::consts::TAU;

use super::*;
use crate::craft::{self, P2};
use crate::hands::{ball, sheet};

const DARK: Ramp = Ramp([0x07080B, 0x11131A, 0x1E212C, 0x323746, 0x505870, 0x98A4C0]);
/// Hierro mate de las armas grandes.
const IRONY: Ramp = Ramp([0x14161B, 0x2B2E36, 0x484D58, 0x6E7582, 0xA9B1BD, 0xF0F4F8]);
const EDGED: Ramp = Ramp([0x272C38, 0x475062, 0x74809A, 0xA8B4C8, 0xDDE5EF, 0xFFFFFF]);
const RAG: Ramp = Ramp([0x5C5246, 0x857868, 0xAEA08C, 0xCDC1AD, 0xE6DDCC, 0xFBF6EA]);
const LUNA: Ramp = Ramp([0x04102E, 0x0A2A72, 0x1454C8, 0x3C96FF, 0xA0DCFF, 0xF4FCFF]);
const SAND: Ramp = Ramp([0x5E4324, 0x86633A, 0xAD8752, 0xCDAA70, 0xE4C891, 0xF8E8BE]);
const CLAY: Ramp = Ramp([0x5A4326, 0x80643B, 0xA98A55, 0xC9AC74, 0xE0C893, 0xF4E4BC]);
const KAGUNE: Ramp = Ramp([0x140206, 0x460812, 0x7C111F, 0xAE1C2B, 0xDC3841, 0xFF8672]);
/// El azul metálico del centro del escudo.
const HERALD: Ramp = Ramp([0x061A4C, 0x0A3486, 0x1254BC, 0x1F7CDE, 0x5CB4F6, 0xBFE8FF]);
const HERO: Ramp = Ramp([0x3A0508, 0x740C12, 0xB3161E, 0xDE2E30, 0xF7685C, 0xFFB8A6]);
const LASER: Ramp = Ramp([0x5A0006, 0xA80010, 0xF0121E, 0xFF4A48, 0xFFA8A0, 0xFFFFFF]);

/// La hoja del espadón, con el lomo en −2,3 y el filo en 2,3: un agujero redondo cerca de la
/// punta y una muesca de media luna junto al puño. Lo que queda hasta el borde, y lo que
/// queda hasta la parte que corta.
fn verdict([x, y]: P2) -> Option<[f32; 2]> {
    let tip: f32 = 20.8 - 4.6 * ((x + 2.3) / 4.6).clamp(0.0, 1.0).powf(1.8);
    let sharp = ((tip - y) * 0.82).min(2.3 - x);
    let bite = (x - 2.5).hypot(y - 4.3) - 1.85;
    let hole = (x - 0.05).hypot(y - 15.2) - 1.2;
    // La raíz se estrecha hacia el puño.
    let root = if y < 1.3 { 1.5 - (1.3 - y) * 0.5 - (x + 0.8).abs() } else { 9.0 };
    let d = sharp.min(x + 2.3).min(bite).min(hole).min(root).min(y - 0.2);
    (d > 0.0).then_some([d, sharp])
}
/// Espadón de verdugo: una plancha enorme con su agujero y su media luna, y un puño largo y
/// fino. A ratos se descuelga, se le enciende el filo, da una vuelta entera y lanza una luna.
pub fn cleaver() -> Model {
    let mut m = base("body-cleaver", 6.0);
    let c = C.turn();
    // 0: se despega; 1: el filo encendido; 2: el giro.
    m.before.push(C.set(0, arc(&c, 0.06, 0.22, 0.66, 0.84) * C.now()));
    m.before.push(C.set(1, arc(&c, 0.08, 0.24, 0.6, 0.76) * C.now()));
    m.before.push(C.set(2, rest(keys(&c, &[(0.16, 0.0), (0.3, 0.1), (0.4, -0.94), (0.48, -1.02), (0.58, -1.0)]), 1.0) * -360.0 * C.now()));
    let tail = Hang { links: 3, rest: 6.0, run: 58.0, fall: 4.0, swim: 4.0, low: 4.0, force: 70.0, brake: 7.5, quick: 14.0, wave: 1.0, aside: 1.8 };
    m.before.extend(C.hang(tail, [own(0) * 30.0, own(0) * sin(life() * 280.0) * 30.0]));
    baldric(&mut m, -1.0, LEATHER, M::N(1.0));
    slung(&mut m, [0.6, 16.0, 3.7], true, caped(28.0, 0.0), [caped(-6.6, 0.0), M::N(0.0), winged(1.8, 0.0)]);
    let (guard, tip) = ([-2.9, 23.8, 3.7], [5.3, 4.4, 3.7]);
    let down = unit(minus(tip, guard));
    let lie = aim(down, BACK);
    let grip = between(guard, tip, 0.35);
    let b = m.bone("lexEspadon", "lexColgada", grip);
    b.moves(own(0) * -0.6, own(0) * 1.0, own(0) * winged(9.0, 5.8)).rotates("", "", own(2) + step(0.0) * go() * 1.1 + thump(0) * 2.0);
    cutout(b, guard, lie, [[-2.4, 0.0], [2.4, 21.0]], 0.0, 0.56, 6.0, move |p, _| match verdict(p) {
        None => CLEAR,
        // El bisel, con un brillo que lo recorre.
        Some([_, s]) if s < 0.52 => IRONY.at(0.98 - if (p[1] * 0.9 + p[0] * 2.0).sin() > 0.86 { 0.0 } else { 0.1 }),
        Some([_, s]) if s < 0.7 => IRONY.at(0.32),
        Some([d, _]) if d < 0.2 => IRONY.at(0.84),
        Some(_) => {
            // El cosido de aspas a lo largo del lomo.
            let (u, v) = ((p[1] * 1.7).rem_euclid(1.0) - 0.5, (p[0] + 1.72) / 0.56);
            let stitch = v.abs() < 0.5 && (u.abs() - v.abs()).abs() < 0.17 && p[1] > 1.6;
            // Dos reflejos anchos en diagonal, y algún arañazo.
            let sheen = (p[1] * 0.42 + p[0] * 0.5 - 1.2).sin().max(0.0).powi(3) * 0.2;
            let worn = chance((p[1] * 1.5 + p[0] * 5.0) as i32, (p[0] * 2.0) as i32, 5) > 0.95;
            IRONY.at(if stitch { 0.14 } else { 0.42 + sheen + if worn { 0.14 } else { 0.0 } })
        }
    });
    // El puño: un collar, la vara vendada y el pomo.
    let back = |d: f32| plus(guard, times(down, -d));
    let line = [(-0.5, 0.75), (0.3, 0.75), (0.7, 0.42), (7.6, 0.42), (7.7, 0.66), (8.5, 0.6), (8.56, 0.0)].map(|(d, r)| (back(d), r));
    tube(b, &line, BACK, 8, |turn, d, r, s| {
        let light = (1.0 - ((turn - 0.1 + 0.5).rem_euclid(1.0) - 0.5).abs() * 4.0).max(0.0) * 0.3;
        if (1.2..8.1).contains(&d) && r < 0.44 {
            // Tela cruzada, con el hueco entre vuelta y vuelta en sombra.
            RAG.at(if (d * 1.5 + turn).rem_euclid(1.0) < 0.24 { 0.02 } else { 0.24 + light + (chance(s.x, (d * 1.5 + turn) as i32, 4) - 0.5) * 0.1 })
        } else {
            IRONY.at(0.3 + light * 1.4)
        }
    });
    let mut parent = "lexEspadon".to_string();
    for i in 0..3 {
        let p = plus(back(8.0), [0.0, i as f32 * -1.6, 0.45]);
        let me = format!("lexCinta{i}");
        let [x, z] = C.link(i);
        let b = m.bone(&me, &parent, p);
        b.rotates(x, sin(life() * 90.0 - i as f32 * 40.0) * 12.0, z);
        b.cube([p[0] - 0.42, p[1] - 1.65, p[2] - 0.06], [0.84, 1.75, 0.12], &brush(move |s| if i == 2 && s.y >= s.h - 1 - (s.x % 2) { CLEAR } else { RAG.at(0.34 + if s.y % 3 == 0 { -0.16 } else { 0.06 }) }));
        parent = me;
    }
    // El filo encendido, y su luna.
    let b = m.bone("lexFilo", "lexEspadon", guard);
    b.motion.scale = ["1".into(), "1".into(), grown(own(1)).to_string()];
    sheet(b, plus(guard, times(down, 10.5)), lie, [2.4, 10.5], 0.66, move |[x, y], _| match verdict([x, y + 10.5]) {
        Some([_, s]) if s < 0.42 + chance((y * 3.0) as i32, 1, 7) * 0.5 => LUNA.glow(0.98 - chance((y * 3.0) as i32, 2, 7) * 0.2),
        _ => CLEAR,
    });
    let center = plus(grip, [0.0, 0.0, 0.3]);
    let from = down[1].atan2(down[0]).to_degrees();
    trailing(&mut m, "lexLuna", "lexEspadon", center, [6.4, 16.4], &[from + 8.0], 226.0, LUNA, arc(&c, 0.315, 0.35, 0.42, 0.5) * C.now());
    trailing(&mut m, "lexSombra", "lexEspadon", plus(center, [0.0, 0.0, -0.4]), [4.6, 13.0], &[from + 8.0], 250.0, DARK, arc(&c, 0.32, 0.355, 0.43, 0.52) * C.now());
    sparks(&mut m, "lexAscua", "lexEspadon", plus(grip, times(down, 6.0)), 6, 9.0, 0.5, [LUNA.glow(0.85), LUNA.glow(0.55)], own(1));
    m
}

/// Calabaza de arena: agrietada, con su faja. A ratos salta el corcho, la arena sale
/// en dos chorros que serpentean y forman una garra, y vuelve a meterse.
pub fn gourd() -> Model {
    let mut m = base("body-gourd", 7.4);
    let c = C.turn();
    // 0: hasta dónde llega la arena; 1: el corcho; 2: la garra se cierra.
    m.before.push(C.set(0, keys(&c, &[(0.12, 0.0), (0.4, 1.0), (0.72, 1.0), (0.9, 0.0)]) * C.now()));
    m.before.push(C.set(1, keys(&c, &[(0.05, 0.0), (0.12, 1.0), (0.9, 1.0), (0.96, 0.0)]) * C.now()));
    m.before.push(C.set(2, keys(&c, &[(0.42, 0.0), (0.5, 1.0), (0.58, 0.1), (0.64, 1.0), (0.72, 0.4)]) * C.now()));
    presses(&mut m, 7);
    baldric(&mut m, 1.0, LEATHER, M::N(1.0));
    baldric(&mut m, -1.0, SILK_BAND, M::N(1.0));
    // Con capa o alas sigue en su sitio, por encima.
    let o = [0.4, 17.4, 5.4];
    slung(&mut m, o, true, M::N(0.0), [M::N(0.0), M::N(0.0), caped(0.9, 0.0) + winged(0.5, 0.0)]);
    let b = m.bone("lexCalabaza", "lexColgada", o);
    b.turn([0.0, 0.0, -13.0]).rotates("", "", sin(life() * 61.0) * 0.8 + step(0.0) * go() * 1.6 + own(0) * buzz(900.0, 0.0) * 0.8);
    // Barro liso, torneado, con una grieta en el cuello y la espiral de la tormenta pintada
    // en la panza.
    let crack = craft::jagged([1.7, 4.9], [0.5, 1.7], 0.22, 3, 4);
    let profile = [[-6.8f32, 0.0f32], [-6.8, 1.9], [-5.7, 3.1], [-3.6, 3.7], [-1.3, 3.2], [0.6, 2.1], [2.2, 2.65], [3.9, 2.5], [5.2, 1.2], [6.1, 1.0]];
    lathe(b, plus(o, [0.0, 0.0, 0.3]), &profile, 10, false, move |turn, y, s| {
        // Lo que se aparta de la parte de fuera, medido sobre el barro.
        let u = (turn - 0.25) * TAU * if y < 0.6 { 3.6 } else { 2.5 };
        let sun = ((turn - 0.33) * TAU).cos();
        let light = 0.5 + sun * 0.15 + (y + 3.0) * 0.018 + (cloud(u * 0.5, y * 0.9, 3) - 0.5) * 0.16 + (chance((u * 4.0) as i32, s.y, 7) - 0.5) * 0.05;
        let (r, a) = (u.hypot(y + 3.4), (y + 3.4).atan2(u) / TAU);
        let storm = y < 0.0 && r < 2.35 && (r < 0.3 || (a - r * 0.62).rem_euclid(1.0) < 0.36);
        let ring = y < 0.0 && (2.7..3.0).contains(&r);
        if storm || ring { mix(CLAY.at(light), rgb(0x3E1710), 0.86) } else if y > 1.4 && craft::near(&crack, [u, y]).0 < 0.14 { CLAY.at(0.04) } else { CLAY.at(light) }
    });
    // La faja de la cintura, el cuello y la boca.
    hoop(b, plus(o, [0.0, 0.75, 0.3]), [2.35, 0.0, 0.0], [0.0, 0.0, 2.35], 10, [0.0, 1.0], [1.15, 0.6], |a| SILK_BAND.at(0.5 + daylight(a.spot.face) + if (a.d * 1.2 + a.v).rem_euclid(1.0) < 0.24 { -0.2 } else { 0.0 }));
    hoop(b, plus(o, [0.0, 6.2, 0.3]), [1.15, 0.0, 0.0], [0.0, 0.0, 1.15], 8, [0.0, 1.0], [0.6, 0.55], |a| CLAY.at(0.72 + daylight(a.spot.face)));
    // Dos puntas de la faja, sueltas a un lado.
    for (i, (x, long)) in [(-1.5f32, 4.6f32), (-0.5, 3.4)].into_iter().enumerate() {
        let p = plus(o, [x, 0.5, 2.9]);
        cutout(b, p, [16.0 - i as f32 * 5.0, 0.0, -9.0 + i as f32 * 13.0], [[-0.6, -long], [0.6, 0.0]], 0.0, 0.2, GRAIN, move |[x, y], _| {
            if -y > long - 0.7 + (x * 5.0).sin().abs() * 0.6 { CLEAR } else { SILK_BAND.at(0.5 + (x * 2.4).sin() * 0.14 - if y < -long + 1.3 && y > -long + 0.95 { 0.24 } else { 0.0 }) }
        });
    }
    let mouth = plus(o, [0.0, 6.6, 0.0]);
    let b = m.bone("lexCorcho", "lexCalabaza", mouth);
    b.moves(own(1) * -4.4, own(1) * 3.0 + own(1) * sin(life() * 120.0) * 0.6, own(1) * 1.0).rotates(own(1) * life() * 0.0, own(1) * 40.0, own(1) * 100.0);
    b.block(plus(mouth, [0.0, 0.5, 0.0]), [1.5, 1.5, 1.5], &solid(LEATHER, 0.55, 3));
    // Los chorros de arena: dos serpientes cada vez más gordas, y una garra en la punta de
    // cada una. La arena no para de subir por ellas.
    let flowing = |more: f32| {
        brush(move |s| {
            let run = |t: f32| cloud(s.at[0] * 0.9 + s.at[2] * 0.8 + 9.0, (s.at[1] - t * 4.0) * 0.9, 17);
            let n = run(s.time) * (1.0 - s.time) + run(s.time - 1.0) * s.time;
            let grain = chance(s.x + s.face as i32 * 31, s.y + (s.time * 8.0) as i32 * 7, 5);
            if s.face.side() && (s.x == 0 || s.x == s.w - 1) && grain < 0.42 { CLEAR } else { SAND.at(0.3 + more + n * 0.42 + daylight(s.face) * 0.6 + if grain > 0.86 { 0.24 } else if grain < 0.14 { -0.2 } else { 0.0 }) }
        })
    };
    for (k, side) in SIDES {
        let mut parent = "lexCalabaza".to_string();
        for i in 0..8 {
            let f = i as f32;
            let p = plus(mouth, [k * 0.4, f * 2.1, 0.0]);
            let me = format!("lexArena{side}{i}");
            let b = m.bone(&me, &parent, p);
            // Sale hacia arriba, se abre a un lado y se vuelve hacia delante.
            let open = if i == 0 { 26.0 } else if i < 4 { 21.0 } else { -14.0 };
            let ahead = if i < 3 { 4.0 } else { 19.0 };
            b.rotates(ahead + sin(life() * 190.0 - f * 50.0) * 5.0, "", (open + sin(life() * 150.0 - f * 46.0 + k * 60.0) * 6.0) * k);
            if i == 0 {
                b.scales(shown(below(0.03, own(0))));
            } else {
                b.scales(shown(below(f / 8.0, own(0))));
            }
            let wide = 1.7 + f * 0.27;
            for (w, d) in [(wide, wide * 0.66), (wide * 0.66, wide)] {
                b.block(plus(p, [0.0, 1.05, 0.0]), [w, 2.7, d], &flowing(0.0));
            }
            // Granos que lo rodean.
            for j in 0..3 {
                let g = j as f32;
                let q = plus(p, [(f * 2.1 + g * 2.1).sin() * wide * 0.8, 0.3 + g * 0.8, (f * 1.7 + g * 2.6).cos() * wide * 0.8]);
                b.block(q, [0.4 + g * 0.12; 3], &plain(SAND.at(0.5 + g * 0.16)));
            }
            parent = me;
        }
        // La garra.
        let palm = plus(mouth, [k * 0.4, 17.0, 0.0]);
        let b = m.bone(&format!("lexPalma{side}"), &parent, palm);
        b.scales(shown(below(0.96, own(0))));
        b.block(plus(palm, [0.0, 1.4, 0.0]), [5.4, 3.4, 2.4], &flowing(0.06)).block(plus(palm, [0.0, 0.2, 0.0]), [4.2, 1.6, 3.0], &flowing(-0.04));
        // Cuatro dedos y el pulgar: dos falanges y la uña.
        for j in 0..5 {
            let thumb = j == 4;
            let g = if thumb { 0.0 } else { j as f32 - 1.5 };
            let q = plus(palm, if thumb { [k * -2.6, 1.0, 0.4] } else { [g * 1.38, 3.0, 0.0] });
            let me = format!("lexDedo{side}{j}");
            let b = m.bone(&me, &format!("lexPalma{side}"), q);
            let long = if thumb { 1.7 } else { 2.3 - g.abs() * 0.24 };
            if thumb {
                b.rotates(own(2) * 40.0 + 14.0, "", (46.0 - own(2) * 30.0) * -k);
            } else {
                b.rotates(own(2) * 62.0 + 6.0, "", g * (11.0 - own(2) * 9.0));
            }
            b.cube([q[0] - 0.62, q[1] - 0.2, q[2] - 0.62], [1.24, long + 0.4, 1.24], &flowing(0.04));
            let tip = plus(q, [0.0, long, 0.0]);
            let b = m.bone(&format!("{me}b"), &me, tip);
            b.rotates(own(2) * 66.0 + 14.0, "", "");
            b.cube([tip[0] - 0.52, tip[1] - 0.2, tip[2] - 0.52], [1.04, 1.5, 1.04], &flowing(0.1));
            thorn(b, plus(tip, [0.0, 1.1, 0.0]), plus(tip, [0.0, 3.0, 0.4]), 0.86, 3, &solid(SAND, 0.74, 9));
        }
    }
    // Un hilo de arena que siempre se escapa.
    for i in 0..6 {
        let f = i as f32;
        let x = rest(life() * 0.5 + f / 6.0, 1.0);
        let at = plus(o, [2.4, -4.8, 2.2]);
        let b = m.bone(&format!("lexGrano{i}"), "lexColgada", at);
        b.moves(sin(&x * 200.0 + f * 70.0) * 0.7, &x * &x * -7.0, sin(&x * 160.0 + f * 40.0) * 0.6).scales(grown((1.0 - &x) * (1.0 - own(3))));
        b.block(at, [0.4; 3], &plain(SAND.at(0.55 + (i % 3) as f32 * 0.14)));
    }
    m
}
/// La faja de la calabaza.
const SILK_BAND: Ramp = Ramp([0x33060A, 0x5C0E14, 0x8C1A20, 0xB62C2E, 0xDA5248, 0xF69A84]);

/// Orbes negros: nueve esferas que flotan en corro a tu espalda. A ratos se juntan en
/// una, revientan en un aro el doble de grande y vuelven a su sitio.
pub fn orbs() -> Model {
    let mut m = base("body-orbs", 6.6);
    let c = C.turn();
    // 0: lo lejos que están; 1: la grande; 2: la onda; 3: giro de más.
    m.before.push(C.set(0, 1.0 + keys(&c, &[(0.04, 0.0), (0.24, -0.96), (0.42, -0.96), (0.5, 0.62), (0.72, 0.5), (0.92, 0.0)]) * C.now()));
    m.before.push(C.set(1, (arc(&c, 0.2, 0.3, 0.42, 0.45)) * C.now()));
    m.before.push(C.set(2, clamp((&c - 0.43) * 3.0, 0.0, 1.0) * C.now()));
    m.before.push(C.set(3, rest(keys(&c, &[(0.05, 0.0), (0.42, 1.2), (0.6, 2.0), (0.9, 3.0)]), 1.0) * 360.0 * C.now()));
    let at = [0.0, 19.0, 6.4];
    let b = m.bone("lexCorro", "lexCuerpo", at);
    b.moves("", sin(life() * 59.0) * 0.5 - clamp(var("f"), -8.0, 18.0) * -0.08 + caped(1.6, 0.0), min(pace(), 1.3) * 1.6 + winged(3.0, 0.0) + caped(1.2, 0.0));
    b.rotates(min(pace(), 1.2) * 11.0 + sin(life() * 41.0) * 3.0, trail(2) * 0.8, "");
    m.bone("lexGiro", "lexCorro", at).rotates("", "", life() * 24.0 + own(3));
    let shade = |[x, y, z]: V3, _: f32| {
        // Negro del todo, con un filo de luz fría por arriba y otro morado debajo.
        let l = y * 0.75 - x * 0.45 + z * 0.3;
        if l > 1.02 { lit(0xDCE4FF) } else if l > 0.86 { lit(0x5A6090) } else if l < -0.98 { lit(0x4A2E9C) } else { lit(0x050508) }
    };
    for i in 0..9 {
        let f = i as f32;
        let (s, q) = (f / 9.0 * TAU).sin_cos();
        let b = m.bone(&format!("lexOrbe{i}"), "lexGiro", at);
        let far = own(0) * 6.4 + sin(life() * 67.0 + f * 80.0) * 0.3;
        b.moves(&far * q, &far * s, sin(life() * 83.0 + f * 130.0) * 0.5);
        b.rotates("", "", life() * -24.0 - own(3)).scales(1.0 - own(1) * 0.5);
        ball(b, at, 1.12, shade);
    }
    let b = m.bone("lexGrande", "lexCorro", at);
    b.scales(grown(own(1) * (1.0 + buzz(1500.0, 0.0) * 0.03)));
    ball(b, at, 3.4, shade);
    // El hilo de luz que las une.
    let b = m.bone("lexHilo", "lexGiro", at);
    b.scales(own(0));
    hoop(b, at, [6.4, 0.0, 0.0], [0.0, 6.4, 0.0], 18, [0.0, 1.0], [0.14, 0.14], |a| if (a.d * 0.9).rem_euclid(1.0) < 0.62 { lit(0x7C62E8) } else { CLEAR });
    wave_ring(&mut m, "lexOnda", "lexCorro", at, [[13.0, 0.0, 0.0], [0.0, 13.0, 0.0]], 0.7, VIOLET, own(2));
    burst(&mut m, "lexTrozo", "lexCorro", at, 10, 9.0, 0.7, [lit(0x050508), lit(0x8C70FF)], own(2));
    glint(&mut m, "lexDestello", "lexCorro", plus(at, [0.0, 0.0, 3.6]), 7.0, 0xCFC2FF, arc(&c, 0.38, 0.43, 0.45, 0.54) * C.now());
    m
}

/// Piel de músculo: granate, con una malla fina de escamas alargadas, estrías a lo largo que se
/// encienden por turnos, el canto de arriba casi negro y la punta como una uña. `turn`: por
/// dónde va la vuelta (0 detrás, 0,25 por fuera, 0,75 arriba); `d`: lo recorrido.
fn kagune(turn: f32, d: f32, total: f32, r: f32, time: f32) -> Rgba {
    let t = d / total;
    // Rojo por detrás y por debajo, y negro solo el canto de arriba.
    let ridge = ((turn - 0.75) * TAU).cos().max(0.0).powf(2.2);
    let gloss = (1.0 - ((turn - 0.93).rem_euclid(1.0).min((0.93 - turn).rem_euclid(1.0)) * r * TAU).abs() / 0.36).max(0.0);
    let tone = 0.46 - ridge * 0.42 + ((turn - 0.2) * TAU).cos() * 0.05 + (cloud(d * 0.5, turn * 7.0, 7) - 0.5) * 0.14;
    if t > 0.9 {
        // La uña: oscura, con el filo claro.
        let e = (t - 0.9) * 10.0;
        return if gloss > 0.2 || e > 0.8 { KAGUNE.glow(0.8) } else { KAGUNE.at((tone * (1.0 - e * 0.7)).max(0.05)) };
    }
    // Las estrías: largas, dos por costado, y la luz va hacia la punta.
    let vein = [0.05f32, 0.27, 0.5, 0.86].iter().enumerate().map(|(i, v)| {
        let bend = (d * 0.36 + i as f32 * 2.1).sin() * 0.055 + (d * 0.83 + i as f32).sin() * 0.02;
        let on = (d * 0.17 + i as f32 * 0.37).fract() < 0.62;
        if on { ((turn - v - bend) * r * TAU).abs() } else { 9.0 }
    }).fold(9.0f32, f32::min);
    let pulse = (1.0 - ((t * 1.4 - time).rem_euclid(1.0) - 0.5).abs() * 4.0).max(0.0);
    if vein < 0.15 && t > 0.05 {
        return KAGUNE.glow(0.62 + pulse * 0.3);
    }
    // La malla: rombos alargados, más pequeños hacia la punta.
    let (u, v) = (turn * 7.0, d * 0.46 + t * t * 2.6);
    let line = |x: f32| ((x.rem_euclid(1.0)) - 0.5).abs();
    let mesh = line(u + v).min(line(u - v));
    let scale = (((u + v).rem_euclid(1.0) + (v - u).rem_euclid(1.0)) - 1.0) * 0.12;
    if mesh < 0.075 { KAGUNE.at((tone - 0.2).max(0.02)) } else { KAGUNE.at((tone + scale + gloss * 0.2 + pulse * 0.05).clamp(0.02, 0.9)) }
}

/// Tentáculos carmesí: cuatro miembros gruesos como un brazo que te salen de los riñones. Reptan
/// por su cuenta; a ratos se encogen y se lanzan a la vez, rectos como lanzas.
pub fn tentacles() -> Model {
    let mut m = base("body-tentacles", 6.0);
    let c = C.turn();
    // 0: encogidos; 1: estirados como lanzas.
    m.before.push(C.set(0, arc(&c, 0.05, 0.28, 0.34, 0.39) * C.now()));
    m.before.push(C.set(1, (arc(&c, 0.34, 0.39, 0.46, 0.56) + arc(&c, 0.56, 0.61, 0.7, 0.84)) * C.now()));
    // La grieta: carne oscura con el borde roto y vetas encendidas.
    let b = m.bone("lexRaiz", "lexCuerpo", [0.0, 15.4, 2.4]);
    b.moves("", "", caped(0.4, 0.0));
    cutout(b, [0.0, 15.4, 2.3], [0.0; 3], [[-4.0, -3.4], [4.0, 3.6]], 0.0, 0.24, GRAIN * 1.5, |[x, y], time| {
        let (r, turn) = ((x / 3.9).hypot(y / 3.3), y.atan2(x));
        let edge = 0.8 + (turn * 5.0 + 1.0).sin() * 0.11 + (turn * 9.0).cos() * 0.09;
        let vein = (cloud(x * 1.3 + 7.0, y * 1.3, 5) - 0.5).abs() < 0.05;
        if r > edge { CLEAR } else if r > edge - 0.1 { KAGUNE.at(0.1) } else if vein { KAGUNE.glow(0.62 + (time * TAU).sin() * 0.1) } else { KAGUNE.at(0.2 + (1.0 - r) * 0.2) }
    });
    // Cada uno, con el giro de cada tramo (hacia delante y hacia fuera).
    type Turns = [[f32; 2]; 8];
    const HIGH: Turns = [[-58.0, 58.0], [-4.0, 6.0], [14.0, -20.0], [20.0, -26.0], [22.0, -22.0], [28.0, -8.0], [30.0, 0.0], [24.0, 4.0]];
    const LOW: Turns = [[-42.0, 104.0], [4.0, -14.0], [8.0, -8.0], [6.0, 18.0], [8.0, 27.0], [8.0, 27.0], [10.0, 24.0], [6.0, 14.0]];
    for (k, side) in SIDES {
        for (n, (from, turns, size)) in [([1.5f32, 16.6, 2.0], HIGH, 1.0f32), ([1.7, 14.2, 2.0], LOW, 0.92)].into_iter().enumerate() {
            let from = flip(from, k);
            let step_ = 2.9 * size;
            let total = step_ * 8.9;
            // Gordo desde la raíz, algo más al salir, y en aguja en el último tercio.
            let thick = move |t: f32| size * if t < 0.2 { 1.5 + (t * 5.0).powf(0.7) * 0.4 } else if t < 0.5 { 1.9 - (t - 0.2) * 0.7 } else { 1.69 * (1.0 - ((t - 0.5) / 0.5).powf(1.5)).max(0.0) };
            let spear = if n == 0 { [-18.0, 50.0] } else { [-18.0, 114.0] };
            let beat = n as f32 * 130.0 + k * 40.0;
            let mut parent = "lexRaiz".to_string();
            for i in 0..8 {
                let f = i as f32;
                let p = plus(from, [0.0, f * step_, 0.0]);
                let me = format!("lexTenta{side}{n}{i}");
                let b = m.bone(&me, &parent, p);
                let [x, z] = turns[i];
                let stay = 1.0 - own(1);
                if i == 0 {
                    b.rotates(&stay * (x + sin(life() * 41.0 + beat) * 4.0 + own(0) * 12.0 - min(pace(), 1.2) * 9.0) + own(1) * spear[0], "", (&stay * (z + sin(life() * 37.0 + beat) * 4.0 + own(0) * 10.0 - clamp(var("f"), -8.0, 14.0) * 1.0) + own(1) * spear[1]) * k);
                } else {
                    // Pesan: la ola pasa despacio; al encogerse se rizan, y al clavarse se ponen rectos.
                    b.rotates(&stay * (x + sin(life() * 66.0 - f * 46.0 + beat) * 4.0 - own(0) * 7.0), "", &stay * (z + sin(life() * 54.0 - f * 42.0 + beat) * 5.0 + own(0) * (z * 0.3)) * k);
                }
                let at = |j: f32| thick((f + j) * step_ / total);
                // Cada tramo empieza un poco antes y más fino: la junta no se abre al doblarse.
                let mut line = vec![(plus(p, [0.0, -0.8 * size, 0.0]), at(0.0) * 0.95)];
                if i < 7 {
                    line.push((plus(p, [0.0, step_, 0.0]), at(1.0)));
                } else {
                    line.extend([0.5, 1.1, 1.9].map(|j| (plus(p, [0.0, step_ * j, 0.0]), at(j).max(0.0))));
                }
                let start = f * step_ - 0.8 * size;
                tube(b, &line, BACK, if i < 6 { 9 } else { 7 }, move |turn, d, r, s| kagune(if k > 0.0 { turn } else { 1.0 - turn }, start + d, total, r, s.time));
                parent = me;
            }
            glint(&mut m, &format!("lexPunta{side}{n}"), &parent, plus(from, [0.0, 8.9 * step_, 0.0]), 3.4, 0xFFC4B8, own(1));
        }
    }
    sparks(&mut m, "lexAscua", "lexCuerpo", [0.0, 15.4, 4.4], 5, 8.0, 0.36, [KAGUNE.glow(0.85), KAGUNE.glow(0.6)], 0.4 + own(1) * 0.8);
    m
}

/// Escudo de héroe: redondo y abombado, de acero cepillado, con una estrella en el centro. A ratos sale volando,
/// rebota de un lado a otro y vuelve a tu espalda con un golpe seco.
pub fn shield() -> Model {
    let mut m = base("body-shield", 5.8);
    let c = C.turn();
    // 0: vuela; 1: gira; 2: el golpe de vuelta; 4–5: rebotes.
    m.before.push(C.set(0, keys(&c, &[(0.05, 0.0), (0.14, 1.0), (0.72, 1.0), (0.8, 0.0)]) * C.now()));
    m.before.push(C.set(1, rest(keys(&c, &[(0.05, 0.0), (0.2, 0.5), (0.7, 6.0), (0.8, 7.003)]), 1.0) * 360.0 * C.now()));
    m.before.push(C.set(2, clamp((&c - 0.79) * 4.6, 0.0, 1.0) * C.now()));
    m.before.push(C.set(4, clamp((&c - 0.3) * 5.0, 0.0, 1.0) * C.now()));
    m.before.push(C.set(5, clamp((&c - 0.5) * 5.0, 0.0, 1.0) * C.now()));
    presses(&mut m, 6);
    baldric(&mut m, 1.0, LEATHER, M::N(1.0));
    // Con capa o alas va encima, en su sitio.
    let at = [0.0, 17.7, 3.4];
    slung(&mut m, at, true, M::N(0.0), [M::N(0.0), M::N(0.0), caped(0.5, 0.0) + winged(1.2, 0.0)]);
    let way = |c: &M, axis: usize| {
        let stops: [(f32, V3); 8] = [(0.05, [0.0, 0.0, 0.0]), (0.14, [0.0, 0.5, 5.0]), (0.3, [12.0, 5.0, 6.0]), (0.31, [12.0, 5.0, 6.0]), (0.5, [-12.0, -4.0, 7.0]), (0.51, [-12.0, -4.0, 7.0]), (0.7, [0.0, 1.5, 9.0]), (0.8, [0.0, 0.0, 0.0])];
        keys(c, &stops.map(|(t, v)| (t, v[axis])))
    };
    let b = m.bone("lexEscudo", "lexColgada", at);
    b.moves(way(&c, 0) * C.now(), way(&c, 1) * C.now(), way(&c, 2) * C.now());
    b.rotates(own(0) * 24.0, "", own(1) + sin(life() * 57.0) * 0.6 + own(2) * (1.0 - own(2)) * buzz(2100.0, 0.0) * 12.0);
    // Metal cepillado en redondo: la luz cae en dos abanicos, arriba y abajo, y los costados
    // quedan en sombra; encima, los surcos del torno.
    let brushed = |turn: f32, r: f32| {
        let fan = |at: f32, wide: f32| (1.0 - ((turn - at + 0.5).rem_euclid(1.0) - 0.5).abs() / wide).max(0.0).powf(1.4);
        fan(0.27, 0.13) * 0.4 + fan(0.72, 0.1) * 0.2 + fan(0.52, 0.06) * 0.12 - fan(0.02, 0.12) * 0.12 + (chance((r * 9.0) as i32, 3, 9) - 0.5) * 0.05
    };
    // Tres anillos y el centro, cada uno en su tramo: así los bordes salen redondos.
    const RINGS: [f32; 3] = [4.84, 3.6, 2.31];
    let line = [(-0.3f32, 5.74f32), (0.0, 6.0), (0.56, RINGS[0]), (0.98, RINGS[1]), (1.24, RINGS[2]), (1.34, 0.0)].map(|(z, r)| (plus(at, [0.0, 0.0, z]), r));
    tube(b, &line, [1.0, 0.0, 0.0], 32, move |turn, d, r, _| {
        let light = brushed(turn, r);
        // Entre anillo y anillo, un surco fino.
        if RINGS.iter().any(|q| (r - q).abs() < 0.07) {
            return DARK.at(0.3);
        }
        if d < 0.4 {
            EDGED.smooth(0.55 + light)
        } else if r > RINGS[0] || (r < RINGS[1] && r > RINGS[2]) {
            HERO.smooth((0.4 + light * 1.0).max(0.1))
        } else if r > RINGS[1] {
            EDGED.smooth((0.56 + light * 1.0).min(1.0))
        } else {
            HERALD.smooth((0.36 + light * 1.2).max(0.08))
        }
    });
    // Por dentro: acero liso y las dos correas.
    tube(b, &[(plus(at, [0.0, 0.0, -0.28]), 5.76), (plus(at, [0.0, 0.0, -0.34]), 0.0)], [1.0, 0.0, 0.0], 16, move |turn, _, r, _| EDGED.at(0.24 + brushed(turn, r) * 0.6));
    for x in [-1.9f32, 1.9] {
        b.block(plus(at, [x, 0.0, -0.5]), [1.1, 6.0, 0.3], &solid(LEATHER, 0.45, 3));
    }
    // La estrella, en relieve: cinco brazos que tocan el borde del azul, cada uno con una mitad
    // clara y otra oscura.
    let point = |a: f32, r: f32, z: f32| plus(at, [r * a.to_radians().cos(), r * a.to_radians().sin(), z]);
    for i in 0..5 {
        let a = 90.0 + i as f32 * 72.0;
        for (s, tone) in [(1.0f32, 0.58f32), (-1.0, 0.86)] {
            let (tip, dip, middle) = (point(a, 2.3, 1.44), point(a + s * 36.0, 0.9, 1.5), point(0.0, 0.0, 1.78));
            let tone = tone + a.to_radians().sin() * 0.08;
            facet(b, [tip, dip, middle, middle], BACK, move |w, _, _| EDGED.smooth((tone + w * 0.06).clamp(0.0, 1.0)));
        }
    }
    // Su estela: aros que se quedan atrás.
    for j in 1..4 {
        let late = &c - j as f32 * 0.022;
        let b = m.bone(&format!("lexEstela{j}"), "lexColgada", at);
        b.moves(way(&late, 0) * C.now(), way(&late, 1) * C.now(), way(&late, 2) * C.now()).rotates(24.0, "", "").scales(grown(own(0) * (1.0 - j as f32 * 0.17)));
        hoop(b, at, [5.6, 0.0, 0.0], [0.0, 5.6, 0.0], 12, [0.0, 1.0], [0.3, 0.34], move |a| if (a.d * 0.45).rem_euclid(1.0) < 0.6 { HERO.glow(0.98 - j as f32 * 0.16) } else { CLEAR });
    }
    for (n, (p, i)) in [([12.6f32, 22.8, 9.4], 4usize), ([-12.6, 13.8, 10.4], 5)].into_iter().enumerate() {
        burst(&mut m, &format!("lexChoque{n}x"), "lexColgada", p, 6, 6.0, 0.5, [lit(0xFFF4C8), lit(0xFF9A48)], own(i));
    }
    wave_ring(&mut m, "lexOnda", "lexColgada", plus(at, [0.0, 0.0, 1.4]), [[10.5, 0.0, 0.0], [0.0, 10.5, 0.0]], 0.5, HERO, own(2));
    glint(&mut m, "lexBrillo", "lexEscudo", plus(at, [-3.0, 3.2, 1.4]), 4.6, 0xFFFFFF, clamp(sin(life() * 37.0) * 9.0 - 8.0, 0.0, 1.0) + own(2) * (1.0 - own(2)) * 3.0);
    m
}

/// Arco y carcaj: el arco recurvo cruzado sobre las flechas. A ratos se suelta, se
/// tensa solo con una flecha de luz y la dispara al cielo, donde revienta.
pub fn bow() -> Model {
    let mut m = base("body-bow", 6.6);
    let c = C.turn();
    // 0: suelto; 1: la cuerda; 2: la flecha; 3: el estallido.
    m.before.push(C.set(0, arc(&c, 0.04, 0.2, 0.8, 0.96) * C.now()));
    m.before.push(C.set(1, keys(&c, &[(0.22, 0.0), (0.46, 1.0), (0.5, 1.0), (0.515, -0.22), (0.55, 0.12), (0.6, 0.0)]) * C.now()));
    m.before.push(C.set(2, clamp((&c - 0.5) * 8.0, 0.0, 1.0) * C.now()));
    m.before.push(C.set(3, clamp((&c - 0.6) * 3.0, 0.0, 1.0) * C.now()));
    baldric(&mut m, 1.0, LEATHER, M::N(1.0));
    slung(&mut m, [0.0, 17.0, 4.0], true, caped(-26.0, 0.0), [caped(6.2, 0.0), M::N(0.0), winged(1.8, 0.0)]);
    // El carcaj, con sus flechas.
    let (low, high) = ([3.4, 9.6, 3.9], [-2.6, 22.0, 3.9]);
    let up = unit(minus(high, low));
    let b = m.bone("lexCarcaj", "lexColgada", between(low, high, 0.5));
    limb(b, &[low, between(low, high, 0.5), high], BACK, |t| [2.5 + t * 0.5, 2.0 + t * 0.3], |a| {
        let band = a.t < 0.09 || a.t > 0.9 || (a.t - 0.5).abs() < 0.04;
        let stitch = a.v.abs() > 0.74 && (a.d * 1.6).rem_euclid(1.0) < 0.5;
        if band { OLDGOLD.at(0.62 + daylight(a.spot.face)) } else { LEATHER.at(0.46 + daylight(a.spot.face) + if stitch { 0.34 } else { (cloud(a.d * 0.8, a.v * 1.5, 4) - 0.5) * 0.3 }) }
    });
    for (n, (x, z, tall)) in [(-0.75f32, 0.5f32, 4.2f32), (0.1, -0.3, 5.0), (0.8, 0.45, 4.4), (0.4, 0.8, 3.6)].into_iter().enumerate() {
        let side = unit(cross(up, BACK));
        let a = plus(high, plus(times(side, x), [0.0, 0.0, z]));
        let e = plus(a, times(up, tall));
        let b = of(&mut m, "lexCarcaj");
        beam(b, a, e, BACK, [0.3, 0.3], 0.0, &solid(WOOD, 0.6, 3));
        for turn in [BACK, side] {
            beam(b, plus(e, times(up, -1.9)), plus(e, times(up, -0.1)), turn, [1.15, 0.12], 0.0, &brush(move |s| if s.y == 0 && (s.x == 0 || s.x == s.w - 1) { CLEAR } else if s.y % 3 == 2 { HERO.at(0.3) } else if n % 2 == 0 { HERO.at(0.62) } else { BONE.at(0.8) }));
        }
    }
    // El arco: vertical en su hueso, que en la espalda va cruzado.
    let o = [0.6, 17.0, 5.9];
    let b = m.bone("lexArco", "lexColgada", o);
    b.turn([0.0, 0.0, 34.0]).rotates("", "", own(0) * caped(-98.0, -124.0) + own(1) * buzz(1700.0, 0.0) * 0.5);
    b.moves(own(0) * caped(-6.2, -0.6), own(0) * 9.0, own(0) * winged(7.0, 3.0));
    let p = |x: f32, y: f32| plus(o, [x, y, 0.0]);
    let wood = |a: &Along| {
        let grip = a.t > 0.43 && a.t < 0.57;
        let ring = (a.t - 0.4).abs() < 0.015 || (a.t - 0.6).abs() < 0.015 || a.t < 0.03 || a.t > 0.97;
        if ring { OLDGOLD.at(0.78) } else if grip { LEATHER.at(if (a.d * 1.6).rem_euclid(1.0) < 0.3 { 0.16 } else { 0.55 }) } else { WOOD.at(0.5 + daylight(a.spot.face) + if a.v < -0.4 { 0.24 } else { 0.0 } + (cloud(a.d * 1.4, a.v, 6) - 0.5) * 0.3) }
    };
    let line = curve(&[p(1.9, 10.4), p(0.9, 9.2), p(1.7, 6.6), p(3.0, 3.0), p(2.5, 0.0), p(3.0, -3.0), p(1.7, -6.6), p(0.9, -9.2), p(1.9, -10.4)], 18);
    limb(b, &line, BACK, |t| [0.62 + (1.0 - (t - 0.5).abs() * 2.0) * 0.5, 0.75], wood);
    // La cuerda: dos mitades que se juntan donde se tira.
    for (n, h) in [1.0f32, -1.0].into_iter().enumerate() {
        let tip = p(1.0, h * 9.3);
        let b = m.bone(&format!("lexCuerda{n}"), "lexArco", tip);
        b.rotates("", "", own(1) * (26.0 * -h));
        b.motion.scale = ["1".into(), (1.0 + max(own(1), 0.0) * 0.11).into(), "1".into()];
        beam(b, tip, p(1.0, 0.0), BACK, [0.16, 0.16], 0.0, &plain(lit(0xEDE6D4)));
    }
    // La flecha de luz: apunta hacia +x en el arco, que al soltarse mira arriba.
    let b = m.bone("lexFlecha", "lexArco", p(1.0, 0.0));
    b.moves(own(1) * -4.4 * (1.0 - own(2)) + own(2) * own(2) * 26.0, "", "").scales(grown(clamp(own(1) * 3.0, 0.0, 1.0) * below(own(2), 0.001) + (1.0 - own(2)) * below(0.001, own(2))));
    beam(b, p(0.6, 0.0), p(8.4, 0.0), BACK, [0.42, 0.42], 0.0, &brush(|s| LUNA.glow(if s.y % 4 == 0 { 0.8 } else { 1.0 })));
    for turn in [0.0f32, 90.0] {
        // La punta, con sus dos lengüetas, y las plumas, cortadas al sesgo.
        sheet(b, p(9.4, 0.0), [turn, 0.0, 0.0], [1.9, 1.5], 0.14, |[x, y], _| {
            let half = (1.9 - x) * 0.42;
            let barb = -1.3 + y.abs() * -0.42;
            if y.abs() > half || (x < barb.max(-1.9)) || (x < -0.7 && y.abs() < 0.5 && y.abs() > 0.24) { CLEAR } else { LUNA.glow(if y.abs() > half - 0.32 { 0.98 } else { 0.72 }) }
        });
        sheet(b, p(1.7, 0.0), [turn, 0.0, 0.0], [1.7, 1.1], 0.14, |[x, y], _| {
            let (low, high) = (-1.7 + (1.1 - y.abs()) * 0.7, 1.5 - y.abs() * 0.9);
            if x < low || x > high { CLEAR } else { LUNA.glow(if ((x - y.abs() * 0.7) * 2.0).rem_euclid(1.0) < 0.36 { 0.52 } else { 0.86 }) }
        });
    }
    // El estallido, arriba: una lluvia de flechitas.
    let sky = [0.0, 40.0, 8.0];
    burst(&mut m, "lexLluvia", "lexCuerpo", sky, 14, 14.0, 0.7, [LUNA.glow(0.98), LUNA.glow(0.7)], own(3));
    wave_ring(&mut m, "lexOnda", "lexCuerpo", sky, [[9.0, 0.0, 0.0], [0.0, 9.0, 0.0]], 0.5, LUNA, own(3));
    glint(&mut m, "lexDestello", "lexCuerpo", sky, 9.0, 0xF4FCFF, arc(&c, 0.585, 0.605, 0.62, 0.7) * C.now());
    glint(&mut m, "lexPunta", "lexArco", p(9.6, 0.0), 4.0, 0xF4FCFF, own(1) * arc(&c, 0.3, 0.44, 0.49, 0.5));
    m
}

/// Bastón de luz doble: dos hojas que zumban. A ratos da vueltas como una hélice,
/// rodeándote de un corro de luz, y las apaga y las enciende de golpe.
pub fn lightstaff() -> Model {
    let mut m = base("body-lightstaff", 6.0);
    let c = C.turn();
    // 0: suelto; 1: el giro; 2: lo largas que están las hojas.
    m.before.push(C.set(0, arc(&c, 0.03, 0.16, 0.74, 0.9) * C.now()));
    m.before.push(C.set(1, rest(keys(&c, &[(0.05, 0.0), (0.2, 0.3), (0.32, 1.4), (0.6, 4.6), (0.72, 5.0)]), 1.0) * 360.0 * C.now()));
    m.before.push(C.set(2, 1.0 - arc(&c, 0.76, 0.8, 0.84, 0.88) * C.now()));
    baldric(&mut m, -1.0, INK, M::N(1.0));
    let o = [0.0, 17.4, 4.4];
    slung(&mut m, o, true, caped(38.0, 0.0), [caped(-7.4, 0.0), M::N(0.0), winged(1.8, 0.0)]);
    let b = m.bone("lexBaston", "lexColgada", o);
    b.turn([0.0, 0.0, -38.0]).moves("", own(0) * 1.2, own(0) * winged(8.0, 4.4)).rotates("", "", own(1) + step(0.0) * go() * 1.2 + thump(0) * 2.0);
    let p = |y: f32| plus(o, [0.0, y, 0.0]);
    limb(b, &[p(-3.4), p(0.0), p(3.4)], BACK, |_| [1.05; 2], |a| {
        // Puño con estrías, dos anillas y un botón.
        let y = a.d - 3.4;
        let ring = (y.abs() - 3.0).abs() < 0.3 || y.abs() < 0.3;
        if ring { EDGED.at(0.8 + daylight(a.spot.face)) } else if y.abs() > 1.0 && (a.v * 1.6 + 8.0).rem_euclid(1.0) < 0.4 { DARK.at(0.1) } else { DARK.at(0.56 + daylight(a.spot.face)) }
    });
    b.block(plus(o, [0.0, 0.9, 0.62]), [0.4, 0.5, 0.2], &plain(LASER.glow(0.6)));
    for h in [1.0f32, -1.0] {
        thorn(of(&mut m, "lexBaston"), p(h * 3.3), p(h * 4.5), 1.3, 2, &plate_metal(EDGED, 0.6, 3));
        let me = format!("lexLuz{}", if h > 0.0 { "A" } else { "B" });
        let b = m.bone(&me, "lexBaston", p(h * 3.9));
        b.motion.scale = [(1.0 + buzz(1900.0, h * 50.0) * 0.06).into(), grown(own(2)).to_string(), (1.0 + buzz(1900.0, h * 50.0 + 90.0) * 0.06).into()];
        // El núcleo blanco y, por fuera, el rojo solo en los cantos.
        limb(b, &[p(h * 3.9), p(h * 9.6), p(h * 15.2)], BACK, |t| [1.02 - (t - 0.93).max(0.0) * 9.0; 2], |a| {
            if a.v.abs() > 0.42 || a.t > 0.97 { LASER.glow(0.56) } else { LASER.glow(1.0) }
        });
    }
    trailing(&mut m, "lexCorro", "lexBaston", plus(o, [0.0, 0.0, 0.1]), [4.4, 15.4], &[93.0, 273.0], 146.0, LASER, arc(&c, 0.2, 0.3, 0.62, 0.7) * C.now());
    m
}
