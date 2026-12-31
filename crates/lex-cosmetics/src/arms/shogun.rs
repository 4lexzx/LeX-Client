//! Shogun: acero con su temple, laca negra, cordón rojo trenzado y oro.

use super::*;
use crate::paint::GOLD;

const LACQUER: Ramp = Ramp([0x0D0A0C, 0x1D181C, 0x30292E, 0x4A3F46, 0x6E6068, 0xA89AA2]);
const RED: Ramp = Ramp([0x3A0508, 0x660A11, 0x98131B, 0xC4242A, 0xE64C42, 0xFF9478]);
const RAY: Ramp = Ramp([0x8C7F6C, 0xB3A792, 0xD2C8B4, 0xE8E0CF, 0xF6F1E6, 0xFFFFFF]);
const BAMBOO: Ramp = Ramp([0x5A4320, 0x87683A, 0xB08E56, 0xCFB079, 0xE8D3A2, 0xFFF3CF]);

/// El acero, con la línea del temple ondulada junto al filo. `edge`: si el filo es la
/// primera mitad de la silueta.
fn steel(edge: bool) -> impl Fn(&Dot) -> Rgba + Send + Sync + 'static {
    move |d| {
        let r = d.ore();
        let along = d.at[1] + d.at[0] * 0.6;
        if (d.t < 0.5) == edge {
            let temper = 0.72 + (along * 2.3).sin() * 0.16 + (along * 5.1).sin() * 0.08;
            r.at(if d.far < 0.32 { 1.0 } else if d.far < temper { 0.84 } else if d.far < temper + 0.2 { 0.62 } else { 0.42 } + d.grain(0.05, 3))
        } else {
            r.at(if d.far < 0.32 { 0.7 } else { 0.38 } + d.grain(0.05, 3))
        }
    }
}
/// El cordón cruzado de la empuñadura, que deja ver rombos de piel de raya.
fn braid(d: &Dot) -> Rgba {
    let u = (d.y / 1.45).rem_euclid(1.0) - 0.5;
    let v = d.across() / 0.95;
    let gap = u.abs() * 2.1 + v.abs() * 1.05;
    if d.face.side() && gap < 0.62 {
        return RAY.at(0.62 + d.grain(0.5, 21));
    }
    let twist = ((u.abs() * 2.0 - v.abs()) * 9.0).sin();
    RED.at(0.5 + twist * 0.14 + d.grain(0.12, 7) - if gap < 0.86 { 0.24 } else { 0.0 })
}
fn gold(base: f32) -> impl Fn(&Dot) -> Rgba + Send + Sync + 'static {
    move |d| d.plate(GOLD, base)
}
fn lacquer(d: &Dot) -> Rgba {
    let shine = if (d.at[0] * 1.3 + d.at[1] * 0.35).sin() > 0.82 { 0.3 } else { 0.0 };
    LACQUER.at(0.36 + shine + d.grain(0.08, 3))
}
/// Una borla roja con su nudo de oro.
fn tassel(a: &mut Arm, at: V3, name: &str, from: f32) {
    dangling(a, name, ROOT, at, 9.0, from);
    let strands = |d: &Dot| {
        let turn = (d.d * 14.0).sin();
        RED.at(0.5 + turn * 0.2 - d.t * 0.1 + d.grain(0.2, 5))
    };
    let mut s = vec![
        vein(vec![([0.0, 0.0, 0.0], 0.3), ([0.0, -1.7, 0.0], 0.3)], 1.0, |d| RED.at(0.5 + d.grain(0.3, 4))),
        lathe(vec![[-6.2, 0.5], [-5.2, 1.05], [-3.6, 0.95], [-2.6, 0.7]], strands),
        ball([0.0, -2.2, 0.0], [0.85, 0.62, 0.85], gold(0.55)),
    ];
    s = s.into_iter().map(|p| p.set(at, -38.0)).collect();
    a.carve(name, s);
}
/// El sello: una flor de oro sobre laca.
fn crest(at: V3, r: f32, half: f32) -> Shape {
    coin(at, r, half, move |d| {
        if !d.front() {
            return d.plate(GOLD, 0.5);
        }
        let (l, turn) = (d.x.hypot(d.y) / r, d.y.atan2(d.x) - std::f32::consts::FRAC_PI_2);
        let petal = (turn * 2.5).cos().abs();
        if l > 0.84 {
            GOLD.at(0.72 + d.y * 0.1)
        } else if l < 0.17 {
            RED.at(0.66)
        } else if l < 0.34 + petal * 0.4 {
            GOLD.at(0.5 + petal * 0.4 - l * 0.12)
        } else {
            LACQUER.at(0.24 + d.grain(0.1, 3))
        }
    })
}
/// El mango: laca, empuñadura trenzada, anillas y la contera de oro.
fn handle(s: &mut Vec<Shape>, top: f32) {
    s.push(rod(-9.0, top, 0.8, |d| if (-7.6..-1.4).contains(&d.y) { braid(d) } else { lacquer(d) }));
    for y in [-1.2, -7.8, 1.2] {
        s.push(band(y, 1.15, 0.7));
    }
    s.push(lathe(vec![[-10.6, 0.3], [-9.6, 1.1], [-8.8, 1.1]], fitting(0.5)));
}
/// El reflejo que recorre el filo: pasa y tarda en volver.
fn glint(a: &mut Arm, room: [P2; 2], z: f32, line: Vec<P2>) {
    sheen(a, ROOT, room, z, move |p, time| {
        let (d, t) = crate::craft::near(&line, p);
        let at = time * 2.2 - 0.15;
        let near = (t - at).abs();
        if d < 0.6 - near * 5.0 { lit(if d < 0.24 && near < 0.05 { 0xFFFFFF } else { 0xFFE9D0 }) } else { CLEAR }
    });
}

pub fn sword(a: &mut Arm) {
    let mut s = Vec::new();
    let edge = through(&[[-1.0, -1.4], [-1.55, 2.2], [-1.7, 6.0], [-1.3, 9.6], [-0.3, 12.8], [1.9, 15.6]], 5);
    let line: Vec<P2> = edge.iter().copied().chain(through(&[[1.8, 13.7], [1.35, 11.6], [0.8, 8.8], [0.55, 5.8], [0.62, 2.2], [1.0, -1.4]], 5)).collect();
    s.push(flat(line, |p, far| if far < 0.45 && p[0] < 0.4 { 0.3 } else { 0.8 }, steel(true)));
    // La empuñadura, larga.
    s.push(rod(-10.2, -1.6, 0.92, braid));
    s.push(lathe(vec![[-11.4, 0.9], [-10.8, 1.25], [-10.0, 1.2]], fitting(0.52)));
    s.push(band(-2.9, 1.3, 0.8));
    // La guarda redonda, calada, y su collar.
    s.push(rod(-2.6, -1.9, 2.9, |d| {
        let r = d.x.hypot(d.z);
        let petal = (d.d * TAU * 4.0).cos();
        if r > 2.45 { d.ore().at(0.62 + d.grain(0.2, 3)) } else if petal > 0.55 && r > 1.5 { d.ore().at(0.42) } else { LACQUER.at(0.4 + d.grain(0.12, 3)) }
    }));
    for k in SIDES {
        s.push(ball([2.75 * k, -2.25, 0.0], [0.7, 0.75, 1.3], fitting(0.6)));
        s.push(ball([0.0, -2.25, 2.75 * k], [1.3, 0.75, 0.7], fitting(0.6)));
    }
    s.push(block([0.0, -1.2, 0.0], [2.6, 1.3, 1.8], fitting(0.6)));
    a.carve(ROOT, s);
    tassel(a, [0.0, -11.0, 0.0], "lexArmaBorla", 0.0);
    glint(a, [[-2.0, -1.0], [2.0, 15.6]], 0.82, edge);
    slash(a, [6.0, 20.0], 116.0);
}

pub fn pickaxe(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 7.0);
    // Dos hojas de hoz.
    let top = through(&[[1.0, 8.0], [3.8, 8.8], [6.8, 7.7], [9.0, 4.8], [9.8, 0.8]], 5);
    let line: Vec<P2> = top.into_iter().chain(through(&[[7.8, 3.8], [5.8, 5.6], [3.6, 6.1], [1.0, 5.5]], 5)).collect();
    for k in SIDES {
        let one = flat(line.clone(), |_, far| if far < 0.4 { 0.3 } else { 0.8 }, steel(false));
        s.push(if k < 0.0 { one.mirrored() } else { one });
        s.push(block([2.4 * k, 7.0, 0.0], [0.9, 3.4, 2.2], fitting(0.55)));
    }
    s.push(block([0.0, 6.9, 0.0], [4.2, 3.0, 2.2], lacquer));
    s.push(crest([0.0, 6.9, 0.0], 2.35, 1.8));
    s.push(lathe(vec![[9.0, 0.95], [9.8, 0.8], [10.8, 0.1]], fitting(0.6)));
    // El cordón que lo ata.
    for (y, r) in [(4.9, 1.25), (4.1, 1.15), (3.3, 1.05)] {
        s.push(rod(y - 0.45, y + 0.4, r, |d| RED.at(0.52 + ((d.y + d.d * 1.4) * 5.0).sin() * 0.16 + d.grain(0.12, 3))));
    }
    a.carve(ROOT, s);
    tassel(a, [-0.6, 3.4, 0.0], "lexArmaBorla", 1.0);
    slash(a, [8.0, 16.0], 96.0);
}

pub fn axe(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 9.0);
    // Una media luna enorme, con las puntas hacia atrás.
    let edge = through(&[[-4.8, 13.0], [-8.0, 10.6], [-9.5, 6.4], [-8.2, 2.0], [-4.8, -0.6]], 6);
    let line: Vec<P2> = edge.iter().copied().chain(through(&[[-4.6, 2.6], [-2.6, 4.6], [-0.6, 5.0]], 4)).chain(through(&[[-0.6, 7.8], [-2.6, 8.2], [-4.4, 10.0]], 4)).collect();
    s.push(flat(line, thick(0.5, 1.8), |d| {
        // Olas grabadas.
        let l = (d.at[0] + 0.5).hypot(d.at[1] - 6.4);
        let wave = ((l + (d.at[1].atan2(-d.at[0]) * 9.0).sin() * 0.3) * 2.6).sin();
        let r = d.ore();
        r.at(if d.far < 0.34 { 1.0 } else if d.far < 0.85 { 0.8 } else if wave > 0.62 { 0.26 } else { 0.5 + wave * 0.05 } + d.grain(0.05, 3))
    }));
    // Calada: un círculo.
    s.push(coin([-4.6, 6.4, 0.0], 0.95, 3.0, flat_color(0)).hole());
    s.push(block([0.0, 6.4, 0.0], [2.6, 4.4, 2.6], lacquer));
    for y in [4.3, 8.5] {
        s.push(block([0.0, y, 0.0], [3.1, 0.8, 3.0], fitting(0.56)));
    }
    s.push(crest([0.0, 6.4, 0.0], 1.6, 1.9));
    // Por detrás, el pico corto.
    s.push(flat(vec![[1.2, 7.6], [3.4, 7.2], [5.4, 5.2], [3.2, 5.8], [1.2, 5.2]], thick(0.4, 0.9), |d| d.forged(d.ore())));
    s.push(lathe(vec![[8.9, 1.0], [9.8, 0.85], [11.2, 0.1]], fitting(0.6)));
    for (y, r) in [(3.0, 1.2), (2.3, 1.1)] {
        s.push(rod(y - 0.4, y + 0.35, r, |d| RED.at(0.52 + ((d.y + d.d * 1.4) * 5.0).sin() * 0.16)));
    }
    a.carve(ROOT, s);
    tassel(a, [0.6, 2.4, 0.0], "lexArmaBorla", 2.0);
    slash(a, [6.0, 16.0], 104.0);
}

pub fn shovel(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 5.0);
    // Una lanza ancha con dos medias lunas a los lados.
    let half = through(&[[0.0, 14.0], [1.4, 11.6], [2.6, 8.8], [2.7, 6.6], [1.5, 4.8]], 5);
    s.push(flat(both(&half), |p, far| if far < 0.5 { 0.3 } else if p[0].abs() < 0.7 { 1.3 } else { 0.8 }, |d| {
        let r = d.ore();
        let temper = 0.75 + (d.y * 2.5).sin() * 0.18;
        r.at(if d.far < 0.32 { 1.0 } else if d.far < temper { 0.84 } else if d.x.abs() < 0.3 { 0.92 } else if d.x < 0.0 { 0.52 } else { 0.36 } + d.grain(0.05, 3))
    }));
    let line: Vec<P2> = through(&[[1.0, 5.4], [3.4, 5.4], [4.9, 7.0], [5.2, 9.8]], 5).into_iter().chain(through(&[[6.5, 7.4], [5.8, 4.8], [3.8, 3.6], [1.0, 3.9]], 5)).collect();
    for k in SIDES {
        let one = flat(line.clone(), |_, far| if far < 0.4 { 0.3 } else { 0.8 }, steel(true));
        s.push(if k < 0.0 { one.mirrored() } else { one });
    }
    s.push(lathe(vec![[2.4, 1.0], [3.4, 1.5], [5.2, 1.5], [6.0, 0.9]], fitting(0.55)));
    s.push(crest([0.0, 4.4, 0.0], 1.6, 1.9));
    a.carve(ROOT, s);
    tassel(a, [0.6, 2.2, 0.0], "lexArmaBorla", 3.0);
    slash(a, [8.0, 18.0], 92.0);
}

pub fn hoe(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 8.0);
    // La hoz, con la cadena al otro extremo.
    let top = through(&[[-0.6, 8.6], [-3.8, 9.4], [-7.2, 8.0], [-9.4, 4.6], [-9.8, 0.4]], 5);
    let line: Vec<P2> = top.into_iter().chain(through(&[[-8.2, 3.6], [-6.0, 6.0], [-3.4, 6.9], [-0.6, 6.4]], 5)).collect();
    s.push(flat(line, |_, far| if far < 0.4 { 0.3 } else { 0.8 }, steel(false)));
    s.push(block([0.0, 7.4, 0.0], [2.4, 3.0, 2.4], lacquer));
    for y in [5.8, 9.0] {
        s.push(block([0.0, y, 0.0], [2.9, 0.7, 2.8], fitting(0.56)));
    }
    s.push(block([-1.7, 7.5, 0.0], [0.8, 3.0, 2.0], fitting(0.6)));
    s.push(crest([0.0, 7.4, 0.0], 1.35, 1.75));
    s.push(flat(vec![[1.0, 8.2], [3.0, 8.0], [4.6, 6.6], [2.8, 6.9], [1.0, 6.6]], even(0.6), |d| d.forged(d.ore())));
    a.carve(ROOT, s);
    // Los eslabones, cada uno colgando del de antes.
    let mut parent = ROOT.to_owned();
    let mut at = [0.0, -10.2, 0.0];
    for i in 0..5 {
        let name = format!("lexArmaCadena{i}");
        a.bone(&name, &parent, at);
        let i_ = i as f32;
        a.moves(&name, |b| _ = b.rotates("", "", sin(life() * 110.0 - i_ * 46.0) * (4.0 + i_) - swinging() * 14.0));
        let next = [at[0] - 1.05, at[1] - 1.0, 0.0];
        let mid = crate::forge::between(at, next, 0.5);
        let link = move |d: &Dot| d.ore().at(0.55 + d.grain(0.3, 3) + if d.y > 0.2 { 0.2 } else { 0.0 });
        let one = if i % 2 == 0 { block([0.0; 3], [1.1, 1.7, 0.5], link) } else { block([0.0; 3], [0.5, 1.7, 1.1], link) };
        a.carve(&name, vec![one.set(mid, -46.0)]);
        (parent, at) = (name, next);
    }
    a.bone("lexArmaPesa", &parent, at);
    a.carve("lexArmaPesa", vec![ball([at[0] - 0.8, at[1] - 0.8, 0.0], [1.35, 1.35, 1.35], |d| d.ore().at(0.36 + d.y * 0.16 + d.grain(0.16, 3)))]);
    slash(a, [8.0, 16.0], 100.0);
}

pub fn bow(a: &mut Arm) {
    // Asimétrico, como los de verdad: la pala de arriba es más larga.
    let tip: P2 = [1.5, 13.0];
    strung(a, &Strung { hinge: [-3.7, 2.0], tip, low: Some([[-3.7, -2.0], [1.5, -8.8]]), give: 6.0, draw: 5.0 }, 0xD8D0C4, 0xFFFFFF);
    a.carve(ROOT, vec![
        rod(-2.6, 2.6, 0.95, braid).at([-3.7, 0.0, 0.0]),
        rod(-0.35, 0.35, 1.35, gold(0.55)).at([-3.7, 2.7, 0.0]),
        rod(-0.35, 0.35, 1.35, gold(0.55)).at([-3.7, -2.7, 0.0]),
    ]);
    // Laca negra con ataduras de junco rojo y oro.
    let bound = |d: &Dot| {
        let u = (d.d / 1.9).rem_euclid(1.0);
        if u < 0.3 {
            RED.at(0.5 + (d.d * 11.0).sin() * 0.14 + if d.far > 0.4 { 0.12 } else { -0.08 })
        } else if u < 0.38 || u > 0.93 {
            GOLD.at(0.62)
        } else {
            lacquer(d)
        }
    };
    let limbs: [(&str, [[f32; 4]; 6], V3); 2] = [
        ("lexArmaArriba", [[-3.7, 3.1, 0.0, 0.95], [-4.4, 5.2, 0.0, 0.95], [-3.9, 8.0, 0.0, 0.85], [-2.0, 10.8, 0.0, 0.75], [0.4, 12.6, 0.0, 0.62], [2.4, 14.2, 0.0, 0.5]], [1.5, 13.4, 0.0]),
        ("lexArmaAbajo", [[-3.7, -3.1, 0.0, 0.95], [-4.0, -4.2, 0.0, 0.92], [-3.1, -6.2, 0.0, 0.85], [-1.4, -7.8, 0.0, 0.72], [0.6, -8.7, 0.0, 0.6], [2.6, -9.6, 0.0, 0.5]], [1.5, -9.1, 0.0]),
    ];
    for (bone, line, end) in limbs {
        a.carve(bone, vec![vein(bend(&line, 26), 1.0, bound), ball(end, [0.85, 0.85, 0.85], gold(0.6)), ball([line[5][0] + 0.2, line[5][1], 0.0], [0.8, 0.8, 0.8], gold(0.6))]);
    }
    // La flecha: caña, plumas de halcón y punta de horquilla.
    let x = tip[0];
    shaft(a, x, 13.4, BAMBOO);
    let mut s = vec![flat(vec![[x - 17.0, 2.0], [x - 14.4, 1.35], [x - 13.0, 0.6], [x - 13.0, -0.6], [x - 14.4, -1.35], [x - 17.0, -2.0], [x - 15.0, 0.0]], even(0.3), |d| crate::paint::STEEL.at(if d.far < 0.35 { 1.0 } else { 0.6 }))];
    for k in SIDES {
        s.push(flat(vec![[x - 0.3, 0.3 * k], [x - 0.5, 1.6 * k], [x - 3.6, 1.5 * k], [x - 4.4, 0.3 * k]], even(0.3), |d| if (d.at[0] * 2.2).sin() > 0.35 { LACQUER.at(0.4) } else { RAY.at(0.85) }));
    }
    s.push(ball([x - 13.0, 0.0, 0.0], [0.6, 0.95, 0.95], gold(0.6)));
    a.carve("lexArmaFlecha", s);
    // El viento que se enrolla en la punta.
    let mut s = Vec::new();
    for (k, turn) in [(0, 0.0), (1, std::f32::consts::PI)] {
        let line: Vec<(V3, f32)> = (0..=18)
            .map(|i| {
                let t = i as f32 / 18.0;
                let (s, c) = (t * 9.0 + turn).sin_cos();
                let r = 1.0 + t * 1.5;
                ([x - 15.6 + t * 7.0, s * r, c * r], 0.34 - t * 0.14)
            })
            .collect();
        s.push(vein(line, 1.0, move |d| lit(if (d.t * 3.0 - d.time * 2.0 + k as f32 * 0.5).rem_euclid(1.0) < 0.5 { 0xFFFFFF } else { 0xFFD9C8 })).lit());
    }
    a.carve("lexArmaCarga", s);
}

/// El tajo: una pincelada roja y negra con el filo blanco, que se deshilacha por detrás.
fn slash(a: &mut Arm, reach: P2, wide: f32) {
    swoosh(a, reach, wide, wake);
}
pub(super) fn wake(k: f32, v: f32, _time: f32) -> Rgba {
    let hair = chance((v * 26.0) as i32, 3, 91);
    if v < 0.9 && hair > 1.25 - k * 1.1 {
        return CLEAR;
    }
    if v > 0.93 {
        lit(0xFFFFFF)
    } else if v > 0.8 {
        lit(0xFFC0A8)
    } else if hair > 0.68 {
        rgb(0x1A0507)
    } else {
        lit(if v > 0.45 { 0xF03A30 } else { 0xA80F18 })
    }
}
use std::f32::consts::TAU;
