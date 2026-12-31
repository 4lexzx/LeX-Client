//! Segador: hueso, trapos negros y almas verdes. La pala es la de un sepulturero y la
//! azada, la guadaña.

use std::f32::consts::TAU;

use super::*;

const OSSEIN: Ramp = Ramp([0x54493A, 0x958A70, 0xC9BE9F, 0xE8E0C6, 0xF8F3E0, 0xFFFFF6]);
const RAG: Ramp = Ramp([0x0A0A0E, 0x15151C, 0x24252F, 0x393B49, 0x565A6C, 0x8A8FA4]);
/// Las almas: del borde al centro.
const SOUL: [u32; 4] = [0x0C6E3C, 0x26D266, 0x98FF9A, 0xF4FFE8];

fn soul(v: f32) -> Rgba {
    lit(SOUL[(v.clamp(0.0, 0.999) * 4.0) as usize])
}
fn bone(base: f32) -> impl Fn(&Dot) -> Rgba + Send + Sync + 'static {
    move |d| OSSEIN.at(base + (d.far / 0.8).min(1.0) * 0.2 + d.grain(0.14, 3) - if d.speck(1.0, 63) > 0.45 { 0.16 } else { 0.0 })
}
/// Un hueso largo, más grueso en los extremos.
fn rib(points: &[[f32; 4]]) -> Shape {
    vein(bend(points, 12), 1.0, |d| OSSEIN.at(0.42 + (d.far / 0.6).min(1.0) * 0.2 + d.t * 0.22 + d.grain(0.12, 3)))
}
/// Una garra forjada con lo que sea la herramienta.
fn claw(points: &[[f32; 4]]) -> Shape {
    vein(bend(points, 12), 1.0, |d| d.ore().at(0.38 + (d.far / 0.5).min(1.0) * 0.16 + d.t * 0.36 + d.grain(0.08, 3)))
}
/// Fuego de almas que lame hacia arriba: `sway`, desde qué momento.
fn wisp(points: &[[f32; 4]], sway: f32) -> Shape {
    vein(bend(points, 10), 1.0, move |d| {
        let reach = 0.72 + ((d.time + sway) * TAU).sin() * 0.28;
        if d.t > reach { CLEAR } else { soul(1.0 - d.t * 0.72 + ((d.t * 2.0 - d.time + sway) * TAU).sin() * 0.16) }
    })
    .lit()
}
/// Una grieta por la que asoman las almas.
fn crack(points: &[P2], wide: P2, half: f32) -> Shape {
    stroke(points.to_vec(), wide, half, |d| soul(0.55 + ((d.t * 2.0 - d.time) * TAU).sin() * 0.3 + d.grain(0.2, 9))).lit()
}
/// Una calavera que mira por las dos caras. `k`, su tamaño.
fn skull(s: &mut Vec<Shape>, at: P2, k: f32) {
    let half: Vec<P2> = [[0.0, 2.5], [1.5, 2.2], [2.4, 1.0], [2.35, -0.4], [1.6, -1.0], [1.45, -2.0], [0.95, -2.5], [0.0, -2.55]].iter().map(|p| [p[0] * k, p[1] * k]).collect();
    let dome = flat(both(&half), move |_, far| if far < 0.45 { 1.1 * k } else { 1.75 * k }, move |d| {
        let (x, y) = (d.x / k, d.y / k);
        if y < -1.3 && d.front() {
            // Los dientes.
            return if (x * 1.5 + 0.5).rem_euclid(1.0) < 0.22 || (y + 1.35).abs() < 0.12 { OSSEIN.at(0.06) } else { OSSEIN.at(0.86) };
        }
        OSSEIN.at(0.5 + y * 0.12 + if d.far < 0.4 { -0.1 } else { 0.06 } + d.grain(0.12, 3))
    });
    s.push(dome.set([at[0], at[1], 0.0], 0.0));
    for e in SIDES {
        s.push(
            ball([at[0] + 1.0 * k * e, at[1] + 0.25 * k, 0.0], [0.72 * k, 0.72 * k, 1.95 * k], move |d| {
                let l = d.x.hypot(d.y) / (0.72 * k);
                if l > 0.72 || !d.front() { rgb(0x0E0B08) } else { soul(1.08 - l * 0.9 + (d.time * TAU).sin() * 0.1) }
            })
            .lit(),
        );
        for z in SIDES {
            // Las cejas, enfadadas.
            s.push(vein(vec![([at[0] + 0.3 * k * e, at[1] + 0.8 * k, 1.7 * k * z], 0.36), ([at[0] + 1.9 * k * e, at[1] + 1.35 * k, 1.55 * k * z], 0.4)], 1.0, |d| OSSEIN.at(0.84 + d.grain(0.1, 3))));
        }
    }
    s.push(flat(vec![[-0.34 * k, -0.95 * k], [0.0, -0.3 * k], [0.34 * k, -0.95 * k]], even(1.8 * k), |_| rgb(0x0E0B08)).set([at[0], at[1], 0.0], 0.0));
}
/// Vértebras por una línea, con su púa hacia el lado `out` de por donde va.
fn spine(s: &mut Vec<Shape>, points: &[[f32; 4]], gap: f32, out: f32, thorn: f32) {
    let line = bend(points, 40);
    let mut run = gap * 0.4;
    s.push(vein(line.iter().map(|(p, r)| (*p, r * 0.55)).collect(), 1.0, |d| OSSEIN.at(0.2 + d.grain(0.1, 3))));
    for w in line.windows(2) {
        let step = [w[1].0[0] - w[0].0[0], w[1].0[1] - w[0].0[1]];
        let l = step[0].hypot(step[1]).max(1e-3);
        run += l;
        if run < gap {
            continue;
        }
        run = 0.0;
        let (p, r) = w[1];
        let turn = step[1].atan2(step[0]).to_degrees() - 90.0;
        s.push(block([0.0; 3], [r * 2.0, gap * 0.64, r * 1.9], bone(0.4)).set(p, turn));
        let side = [-step[1] / l * out, step[0] / l * out];
        let at = |far: f32, up: f32, w: f32| [p[0] + side[0] * far + step[0] / l * up, p[1] + side[1] * far + step[1] / l * up, p[2], w];
        s.push(rib(&[at(r * 0.7, 0.0, r * 0.52), at(r * 0.8 + thorn * 0.6, 0.35, r * 0.4), at(r * 0.8 + thorn, 1.0, 0.1)]));
    }
}
/// El mango: un fémur envuelto en trapos.
fn handle(s: &mut Vec<Shape>, top: f32) {
    s.push(rod(-9.2, top, 0.78, |d| if (-7.4..-1.4).contains(&d.y) { d.wrap(RAG, 1.25) } else { bone(0.44)(d) }));
    knob(s, -9.6);
    for y in [-1.2, -7.6] {
        s.push(band(y, 1.15, 0.9));
    }
}
fn knob(s: &mut Vec<Shape>, y: f32) {
    for k in SIDES {
        s.push(ball([0.75 * k, y, 0.0], [1.0, 1.05, 1.1], bone(0.46)));
    }
}
/// Un jirón que cuelga y se mece.
fn rag(a: &mut Arm, at: V3, name: &str, long: f32, from: f32) {
    dangling(a, name, ROOT, at, 8.0, from);
    let line = vec![[-0.75, 0.3], [0.75, 0.3], [0.95, -long * 0.5], [0.55, -long * 0.82], [0.2, -long * 0.7], [-0.1, -long], [-0.5, -long * 0.74], [-0.95, -long * 0.9]];
    a.carve(name, vec![flat(line, even(0.3), |d| RAG.at(0.44 + (d.x * 5.0 + (d.y * 0.8).sin()).sin() * 0.16 + d.grain(0.16, 3))).set(at, -42.0)]);
}
/// Acero mellado y con vetas.
fn worn(d: &Dot) -> Rgba {
    let r = d.ore();
    let scratch = ((d.at[0] * 1.1 + d.at[1] * 2.3).sin() + (d.at[1] * 0.7).sin()).abs() < 0.12;
    r.at(if d.far < 0.36 { 0.98 } else if d.far < 0.9 { 0.7 } else if scratch { 0.18 } else { 0.4 } + d.speck(0.14, 5) + d.grain(0.06, 3))
}

pub fn sword(a: &mut Arm) {
    let mut s = Vec::new();
    let line: Vec<P2> = vec![[-1.3, -0.4], [-1.7, 2.8], [-1.3, 3.3], [-1.95, 4.4], [-2.2, 7.4], [-1.7, 7.9], [-2.2, 9.0], [-1.9, 11.8], [-0.6, 14.4], [1.5, 16.0], [1.4, 13.4], [1.0, 10.8], [1.0, -0.4]];
    s.push(flat(line, |p, far| if far < 0.85 && p[0] < 0.2 { 0.3 } else { 0.8 }, worn));
    s.push(crack(&[[-0.3, 2.0], [-0.1, 4.0], [-0.7, 5.6], [-0.2, 7.0], [-0.6, 8.8], [-0.1, 10.2], [-0.2, 12.4]], [0.42, 0.24], 0.9));
    spine(&mut s, &[[1.5, 1.4, 0.0, 0.85], [1.55, 6.0, 0.0, 0.75], [1.4, 10.6, 0.0, 0.55]], 1.5, -1.0, 1.5);
    s.push(rod(-9.4, -1.6, 0.8, |d| if d.y > -8.4 { d.wrap(RAG, 1.25) } else { bone(0.44)(d) }));
    knob(&mut s, -9.8);
    // Las costillas hacen de guarda.
    for k in SIDES {
        s.push(claw(&[[1.6 * k, -1.0, 0.0, 0.72], [4.0 * k, -1.1, 0.0, 0.66], [5.8 * k, 0.5, 0.0, 0.52], [5.7 * k, 2.7, 0.0, 0.34], [4.5 * k, 4.0, 0.0, 0.1]]));
        s.push(rib(&[[1.4 * k, -1.8, 0.0, 0.6], [3.2 * k, -2.6, 0.0, 0.52], [4.9 * k, -2.0, 0.0, 0.38], [5.6 * k, -0.7, 0.0, 0.1]]));
    }
    skull(&mut s, [0.0, -0.3], 1.0);
    for (x, t) in [(-0.9, 0.0), (0.0, 0.4), (0.9, 0.7)] {
        for z in SIDES {
            s.push(wisp(&[[x, 1.8, 1.3 * z, 0.62], [x * 1.3, 3.2, 1.5 * z, 0.46], [x * 1.1 + 0.3 * z, 4.8 - x.abs(), 1.3 * z, 0.12]], t));
        }
    }
    a.carve(ROOT, s);
    rag(a, [0.4, -8.4, 0.0], "lexArmaTrapo", 4.8, 0.0);
    slash(a, [7.0, 20.4], 108.0);
}

pub fn pickaxe(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 6.0);
    let top = through(&[[1.2, 8.0], [4.0, 8.9], [7.0, 7.6], [9.2, 4.6], [10.0, 0.6]], 5);
    let line: Vec<P2> = top.into_iter().chain(through(&[[7.8, 3.6], [5.8, 5.2], [3.6, 5.8], [1.2, 5.0]], 5)).collect();
    for k in SIDES {
        let one = flat(line.clone(), thick(0.5, 1.2), |d| d.forged(d.ore()));
        s.push(if k < 0.0 { one.mirrored() } else { one });
        s.push(crack(&[[3.0 * k, 7.2], [4.8 * k, 7.1], [6.4 * k, 6.1], [7.6 * k, 4.6]], [0.32, 0.2], 1.4));
        // Vértebras por encima.
        spine(&mut s, &[[2.0 * k, 8.5, 0.0, 0.8], [4.4 * k, 9.0, 0.0, 0.68], [6.8 * k, 7.9, 0.0, 0.52]], 1.45, k, 1.3);
        s.push(rib(&[[1.4 * k, 5.4, 0.9, 0.5], [2.9 * k, 4.2, 1.0, 0.42], [3.0 * k, 2.6, 0.9, 0.1]]));
        s.push(rib(&[[1.4 * k, 5.4, -0.9, 0.5], [2.9 * k, 4.2, -1.0, 0.42], [3.0 * k, 2.6, -0.9, 0.1]]));
    }
    skull(&mut s, [0.0, 6.6], 1.15);
    for (x, h, t) in [(0.0, 4.2, 0.0), (-1.3, 3.0, 0.35), (1.3, 3.0, 0.65)] {
        s.push(wisp(&[[x, 8.8, 0.0, 0.95], [x * 1.2 + 0.3, 8.8 + h * 0.5, 0.0, 0.66], [x * 1.1, 8.8 + h, 0.0, 0.12]], t));
    }
    a.carve(ROOT, s);
    rag(a, [0.6, 3.0, 0.0], "lexArmaTrapo", 4.0, 1.0);
    slash(a, [8.0, 16.0], 96.0);
}

pub fn axe(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 7.6);
    let line = vec![[-0.6, 8.2], [-3.0, 9.0], [-4.8, 12.6], [-7.8, 11.2], [-8.6, 9.2], [-8.0, 8.6], [-9.7, 6.8], [-9.4, 4.4], [-8.6, 4.0], [-8.8, 2.2], [-6.6, 0.0], [-4.4, -0.8], [-3.2, 3.2], [-0.6, 4.4]];
    s.push(flat(line, thick(0.5, 1.8), worn));
    s.push(crack(&[[-2.6, 6.4], [-4.0, 7.2], [-4.6, 6.2], [-6.0, 7.0], [-7.4, 6.2]], [0.46, 0.22], 1.4));
    s.push(crack(&[[-4.6, 6.2], [-5.0, 4.4], [-6.4, 3.4]], [0.34, 0.2], 1.4));
    // Las costillas la sujetan.
    for z in SIDES {
        s.push(rib(&[[-0.8, 7.4, 1.4 * z, 0.6], [-2.8, 9.0, 1.5 * z, 0.52], [-5.0, 9.6, 1.3 * z, 0.4], [-6.8, 9.0, 1.0 * z, 0.12]]));
        s.push(rib(&[[-0.8, 5.0, 1.4 * z, 0.6], [-2.6, 3.0, 1.5 * z, 0.52], [-4.4, 2.0, 1.3 * z, 0.4], [-6.2, 2.0, 1.0 * z, 0.12]]));
    }
    spine(&mut s, &[[1.4, 7.0, 0.0, 0.95], [3.8, 7.4, 0.0, 0.8], [5.8, 6.0, 0.0, 0.6], [6.6, 3.8, 0.0, 0.42]], 1.5, 1.0, 1.4);
    skull(&mut s, [0.0, 6.3], 1.12);
    for (x, h, t) in [(-0.4, 4.2, 0.0), (0.9, 3.0, 0.5)] {
        s.push(wisp(&[[x, 8.6, 0.0, 0.9], [x + 0.6, 8.6 + h * 0.5, 0.0, 0.62], [x + 0.2, 8.6 + h, 0.0, 0.12]], t));
    }
    a.carve(ROOT, s);
    rag(a, [0.6, 3.2, 0.0], "lexArmaTrapo", 4.4, 2.0);
    slash(a, [6.0, 16.6], 104.0);
}

pub fn shovel(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 4.0);
    // Un ataúd, con su tapa y su cruz.
    let line = both(&[[0.0, 14.4], [2.1, 14.4], [3.9, 10.4], [2.6, 4.2]]);
    s.push(flat(line, |_, far| if far < 0.45 { 0.8 } else if far < 1.1 { 1.3 } else { 0.8 }, |d| {
        let r = d.ore();
        let plank = (d.x * 1.1).rem_euclid(1.0) < 0.16;
        r.at(if d.far < 0.45 { 0.95 } else if d.far < 1.1 { 0.7 } else if plank { 0.2 } else { 0.42 } + d.grain(0.08, 3))
    }));
    s.push(crack(&[[0.0, 5.4], [0.0, 13.0]], [0.75, 0.75], 0.9));
    s.push(crack(&[[-2.2, 10.4], [2.2, 10.4]], [0.75, 0.75], 0.9));
    s.push(block([0.0, 9.2, 0.0], [0.9, 7.6, 2.5], bone(0.6)));
    s.push(block([0.0, 10.4, 0.0], [4.4, 0.9, 2.5], bone(0.6)));
    for k in SIDES {
        s.push(rib(&[[1.2 * k, 3.6, 0.0, 0.66], [3.6 * k, 3.0, 0.0, 0.58], [5.2 * k, 4.6, 0.0, 0.44], [5.4 * k, 7.0, 0.0, 0.1]]));
        s.push(rib(&[[1.0 * k, 2.4, 0.0, 0.56], [2.8 * k, 1.4, 0.0, 0.46], [4.3 * k, 1.8, 0.0, 0.1]]));
    }
    skull(&mut s, [0.0, 3.5], 0.98);
    a.carve(ROOT, s);
    rag(a, [0.6, 1.0, 0.0], "lexArmaTrapo", 4.0, 3.0);
    slash(a, [8.0, 18.6], 92.0);
}

pub fn hoe(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 9.0);
    // La guadaña.
    let top = through(&[[0.6, 10.4], [-3.4, 11.8], [-7.6, 10.4], [-10.8, 6.6], [-12.0, 1.0]], 6);
    let line: Vec<P2> = top.into_iter().chain(through(&[[-9.4, 5.0], [-6.4, 7.6], [-3.0, 8.6], [0.6, 7.6]], 6)).collect();
    s.push(flat(line, |_, far| if far < 0.6 { 0.3 } else { 0.8 }, |d| if d.t > 0.5 && d.far < 0.36 { rgb(0xF4FFE8) } else { worn(d) }));
    s.push(crack(&[[-2.0, 9.8], [-4.6, 10.0], [-7.2, 8.8], [-9.0, 6.8]], [0.32, 0.2], 0.9));
    spine(&mut s, &[[0.4, 10.8, 0.0, 0.9], [-3.2, 12.1, 0.0, 0.75], [-6.8, 11.2, 0.0, 0.55]], 1.55, -1.0, 1.5);
    s.push(rib(&[[0.9, 8.6, 0.0, 0.8], [2.8, 9.6, 0.0, 0.66], [4.4, 8.8, 0.0, 0.46], [5.0, 7.0, 0.0, 0.1]]));
    for z in SIDES {
        s.push(rib(&[[-0.6, 7.6, 1.2 * z, 0.52], [-2.4, 6.4, 1.2 * z, 0.44], [-3.2, 4.6, 1.0 * z, 0.1]]));
    }
    skull(&mut s, [0.0, 8.7], 1.05);
    a.carve(ROOT, s);
    rag(a, [0.6, 5.6, 0.0], "lexArmaTrapo", 5.4, 0.6);
    rag(a, [-0.2, 5.2, 0.4], "lexArmaTrapo2", 3.8, 1.6);
    slash(a, [8.0, 17.6], 104.0);
}

pub fn bow(a: &mut Arm) {
    let tip: P2 = [1.6, 9.8];
    strung(a, &Strung { hinge: [-4.0, 2.6], tip, low: None, give: 7.0, draw: 5.0 }, 0x35D46C, 0xEAFFE0);
    let mut s = vec![rod(-3.0, 3.0, 0.88, |d| d.wrap(RAG, 1.25)).at([-4.0, 0.0, 0.0])];
    skull(&mut s, [-5.0, 0.0], 0.95);
    for (y, t) in [(1.6, 0.0), (-0.2, 0.5)] {
        s.push(wisp(&[[-6.8, y, 0.0, 0.7], [-8.2, y + 0.9, 0.0, 0.5], [-9.4, y + 2.2, 0.0, 0.12]], t));
    }
    a.carve(ROOT, s);
    for (bone_, k) in [("lexArmaArriba", 1.0), ("lexArmaAbajo", -1.0)] {
        let mut s = Vec::new();
        spine(&mut s, &[[-4.0, 2.8 * k, 0.0, 1.15], [-4.4, 4.8 * k, 0.0, 1.05], [-3.2, 7.0 * k, 0.0, 0.92], [-1.0, 8.6 * k, 0.0, 0.78], [1.7, 9.8 * k, 0.0, 0.6]], 1.35, k, 0.0);
        // Las costillas, por fuera.
        for (x, y, out, up, r) in [(-4.9, 3.9, 3.2, 2.0, 0.56), (-4.7, 5.4, 3.3, 2.6, 0.54), (-3.6, 7.0, 2.9, 2.9, 0.5), (-1.9, 8.3, 2.2, 2.9, 0.44)] {
            s.push(rib(&[[x, y * k, 0.0, r], [x - out * 0.7, (y + up * 0.3) * k, 0.0, r * 0.9], [x - out, (y + up * 0.75) * k, 0.0, r * 0.62], [x - out * 0.8, (y + up * 1.25) * k, 0.0, 0.1]]));
        }
        s.push(crack(&[[-4.1, 3.2 * k], [-4.2, 4.8 * k], [-3.1, 6.8 * k], [-1.2, 8.3 * k]], [0.3, 0.2], 1.4));
        s.push(rib(&[[1.4, 9.6 * k, 0.0, 0.66], [2.9, 10.5 * k, 0.0, 0.48], [3.2, 12.0 * k, 0.0, 0.1]]));
        a.carve(bone_, s);
    }
    // Un hueso afilado que arde.
    let x = tip[0];
    shaft(a, x, 13.2, OSSEIN);
    let mut s = vec![flat(vec![[x - 17.2, 0.0], [x - 14.6, 1.2], [x - 13.6, 1.9], [x - 13.0, 0.6], [x - 13.0, -0.6], [x - 13.6, -1.9], [x - 14.6, -1.2]], thick(0.4, 0.9), |d| OSSEIN.at(if d.far < 0.35 { 0.95 } else { 0.56 }))];
    for k in SIDES {
        s.push(flat(vec![[x - 0.3, 0.3 * k], [x + 0.2, 1.5 * k], [x - 1.4, 1.2 * k], [x - 1.8, 1.8 * k], [x - 3.0, 1.2 * k], [x - 3.8, 0.3 * k]], even(0.3), |d| RAG.at(0.5 + d.grain(0.3, 3))));
        s.push(ball([x - 13.2, 0.0, 0.0], [0.6, 0.95, 0.95], bone(0.5)));
    }
    a.carve("lexArmaFlecha", s);
    let mut s = Vec::new();
    for i in 0..4 {
        let (sin, cos) = (i as f32 * TAU / 4.0 + 0.4).sin_cos();
        s.push(wisp(&[[x - 15.8, 0.7 * sin, 0.7 * cos, 0.62], [x - 13.4, 1.7 * sin, 1.7 * cos, 0.7], [x - 10.6, 1.9 * sin, 1.9 * cos, 0.5], [x - 7.6, 1.3 * sin, 1.3 * cos, 0.12]], i as f32 * 0.25));
    }
    a.carve("lexArmaCarga", s);
}

/// El tajo: almas que se deshacen en hilachas.
fn slash(a: &mut Arm, reach: P2, wide: f32) {
    swoosh(a, reach, wide, wake);
}
pub(super) fn wake(k: f32, v: f32, _time: f32) -> Rgba {
    let wave = ((v * 17.0 + (k * 9.0).sin() * 1.6).sin() * 0.5 + 0.5) * (1.0 - (v - 0.8).max(0.0) * 4.0);
    let hair = chance((v * 24.0) as i32, 5, 47);
    if v < 0.9 && hair * 0.7 + wave * 0.5 > 1.3 - k * 1.25 {
        return CLEAR;
    }
    if v < 0.5 && wave > 0.72 { rgb(0x0B1A12) } else { soul(0.12 + v * 0.8 + wave * 0.14) }
}
