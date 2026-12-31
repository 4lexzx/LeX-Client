//! Kraken: tentáculos con ventosas que agarran un ancla, un garfio y una venera; bronce
//! viejo y la luz del fondo del mar.

use std::f32::consts::TAU;

use super::*;

const FLESH: Ramp = Ramp([0x2A0F2E, 0x481A48, 0x6E2A66, 0x994286, 0xC46CA6, 0xEFA9CC]);
const CUP: Ramp = Ramp([0x9A5A66, 0xC98890, 0xEBB9B2, 0xF8DCCB, 0xFFF1E4, 0xFFFFFF]);
const BRONZE: Ramp = Ramp([0x1C2A24, 0x33493A, 0x6A5A2C, 0x9C7F3C, 0xCBAF62, 0xF4E3A4]);
const ROPE: Ramp = Ramp([0x4A3820, 0x6E5633, 0x947849, 0xB89A66, 0xD8BE8C, 0xF3E2BC]);
/// La luz de lo hondo: del borde al centro.
const DEEP: [u32; 4] = [0x067A80, 0x12C2B4, 0x6CF6D4, 0xF0FFF6];

fn deep(v: f32) -> Rgba {
    lit(DEEP[(v.clamp(0.0, 0.999) * 4.0) as usize])
}
fn bronze(base: f32) -> impl Fn(&Dot) -> Rgba + Send + Sync + 'static {
    // Con verdín a manchas.
    move |d| if d.speck(1.0, 33) > 0.34 { BRONZE.at(0.2 + d.grain(0.2, 3)) } else { d.plate(BRONZE, base + 0.12) }
}
/// Lo que sea la herramienta, comido por el mar.
fn rusty(base: f32) -> impl Fn(&Dot) -> Rgba + Send + Sync + 'static {
    move |d| if d.speck(1.0, 33) > 0.34 { d.ore().at(0.2 + d.grain(0.2, 3)) } else { d.plate(d.ore(), base + 0.12) }
}
fn flesh(d: &Dot) -> Rgba {
    let spot = d.speck(1.0, 51) > 0.3;
    let round = (d.far / 0.9).min(1.0);
    FLESH.at(0.3 + round * 0.26 + if spot { 0.2 } else { 0.0 } + d.grain(0.1, 3))
}
/// Un tentáculo por esos puntos, con ventosas al lado `cups` de por donde va (1, a su
/// izquierda).
fn tentacle(s: &mut Vec<Shape>, points: &[[f32; 4]], cups: f32) {
    let line = bend(points, points.len() * 6);
    let n = line.len();
    let mut run = 0.0;
    for i in 1..n - 1 {
        let (a, r) = line[i];
        let step = [line[i + 1].0[0] - line[i - 1].0[0], line[i + 1].0[1] - line[i - 1].0[1]];
        let l = step[0].hypot(step[1]).max(1e-3);
        run += l / 2.0;
        if run < r * 1.35 + 0.35 || r < 0.42 {
            continue;
        }
        run = 0.0;
        let out = [-step[1] / l * cups, step[0] / l * cups];
        let size = (r * 0.62).max(0.42);
        for z in SIDES {
            s.push(ball([a[0] + out[0] * r * 0.72, a[1] + out[1] * r * 0.72, a[2] + z * r * 0.62], [size; 3], |d| if d.x.hypot(d.y) < 0.2 { CUP.at(0.1) } else { CUP.at(0.62 + d.y * 0.2 + d.grain(0.1, 3)) }));
        }
    }
    // La carne, por debajo de las ventosas.
    let at = s.len();
    s.insert(at, vein(line, 1.0, flesh));
    // Que las ventosas queden encima.
    let cups: Vec<Shape> = s.drain(..at).collect();
    s.extend(cups);
}
/// Un tentáculo que sube dando vueltas alrededor del eje: de una altura a otra, a esa
/// distancia, con esas vueltas.
fn coil(s: &mut Vec<Shape>, [low, high]: P2, r: P2, turns: f32, thick: P2, from: f32) {
    const N: usize = 40;
    let line: Vec<(V3, f32)> = (0..=N)
        .map(|i| {
            let t = i as f32 / N as f32;
            let (sin, cos) = (from + t * turns * TAU).sin_cos();
            let far = r[0] + (r[1] - r[0]) * t;
            ([cos * far, low + (high - low) * t, sin * far * 0.86], thick[0] + (thick[1] - thick[0]) * t)
        })
        .collect();
    s.push(vein(line, 1.0, |d| {
        // Las ventosas, por la cara de abajo.
        let cup = (d.d * 1.25).rem_euclid(1.0);
        if d.face == Face::Down || cup < 0.34 && d.far < 0.3 { CUP.at(0.6 + d.grain(0.2, 3)) } else { flesh(d) }
    }));
}
/// El ojo del pulpo: amarillo, con la pupila tumbada.
fn eye(at: V3, r: V3) -> Shape {
    lens(at, [r[0], r[1]], r[2], move |d| {
        let (u, v) = (d.x / r[0], d.y / r[1]);
        if !d.front() {
            return lit(0xB87A10);
        }
        if v.abs() < 0.3 && u.abs() < 0.72 {
            return rgb(0x0A0612);
        }
        lit(if d.t > 0.8 { 0xC98A12 } else if v > 0.2 { 0xFFF2A0 } else { 0xFFCF38 })
    })
    .lit()
}
/// La cabeza: un bulto con el ojo entre dos párpados.
fn body(s: &mut Vec<Shape>, at: P2, r: V3) {
    s.push(ball([at[0], at[1], 0.0], r, flesh));
    for z in SIDES {
        for k in SIDES {
            let p = |x: f32, y: f32| [at[0] + x * r[0], at[1] + y * r[1] * k, z * (r[2] - 0.1), 0.45];
            s.push(vein(bend(&[p(-0.72, 0.1), p(0.0, 0.62), p(0.72, 0.1)], 8), 1.0, move |d| FLESH.at(0.72 + d.y * 0.02 + d.grain(0.12, 3))));
        }
    }
    s.push(eye([at[0], at[1], 0.0], [r[0] * 0.66, r[1] * 0.56, r[2] + 0.2]));
}
/// Cuerda con anillas de bronce y una perla al final.
fn handle(s: &mut Vec<Shape>, top: f32) {
    s.push(haft(-8.8, top, 0.8, ROPE, [-7.8, -1.4], ROPE));
    for y in [-1.2, -8.0] {
        s.push(band(y, 1.2, 0.8));
    }
    pearl(s, [0.0, -9.8, 0.0], 1.25);
}
fn pearl(s: &mut Vec<Shape>, at: V3, r: f32) {
    s.push(ball(at, [r; 3], move |d| deep(0.86 - (d.x * 0.3 - d.y * 0.4 + d.t * 0.4) + (d.time * TAU).sin() * 0.1)).lit());
    for k in SIDES {
        s.push(vein(bend(&[[at[0] + 0.7 * k, at[1] + r + 0.4, 0.0, 0.45], [at[0] + (r + 0.15) * k, at[1] + 0.2, 0.0, 0.42], [at[0] + 0.5 * k, at[1] - r, 0.0, 0.3]], 8), 1.0, rusty(0.5)));
    }
}
/// Olas grabadas en el metal.
fn waves(d: &Dot) -> Rgba {
    let r = d.ore();
    let row = (d.at[1] / 2.1).floor();
    let up = d.at[1] / 2.1 - row;
    let crest = 0.34 + ((d.at[0] + row * 0.9) * 2.4).sin() * 0.2;
    r.at(if d.far < 0.36 { 1.0 } else if d.far < 0.85 { 0.78 } else if (up - crest).abs() < 0.12 { 0.86 } else if up < crest { 0.32 } else { 0.5 } + d.grain(0.05, 3))
}

pub fn sword(a: &mut Arm) {
    let mut s = Vec::new();
    // Un alfanje ancho.
    let line: Vec<P2> = through(&[[-1.4, -0.6], [-2.1, 3.4], [-2.8, 7.4], [-2.7, 11.0], [-1.2, 13.8], [2.0, 15.6]], 5).into_iter().chain(through(&[[1.7, 12.9], [1.1, 11.3], [1.35, 8.0], [1.2, 4.0], [1.3, -0.6]], 5)).collect();
    s.push(flat(line, thin(0.95), waves));
    s.push(haft(-9.0, -1.0, 0.82, ROPE, [-8.6, -2.0], ROPE));
    s.push(band(-8.6, 1.2, 0.8));
    pearl(&mut s, [0.0, -10.2, 0.0], 1.25);
    // Uno trepa por la hoja, otro protege la mano y los demás se enroscan.
    coil(&mut s, [0.4, 8.6], [2.2, 1.9], 1.9, [0.85, 0.24], 3.4);
    let mut t = Vec::new();
    tentacle(&mut t, &[[1.4, -0.8, 0.0, 1.0], [3.4, -1.6, 0.0, 0.92], [4.2, -4.2, 0.0, 0.8], [3.4, -7.2, 0.0, 0.62], [1.3, -9.0, 0.0, 0.42]], 1.0);
    s.append(&mut t);
    tentacle(&mut t, &[[-1.4, -0.4, 0.0, 1.0], [-3.6, -0.8, 0.0, 0.88], [-5.4, 0.6, 0.0, 0.72], [-5.6, 2.8, 0.0, 0.56], [-4.2, 3.6, 0.0, 0.42], [-3.5, 2.5, 0.0, 0.24]], 1.0);
    s.append(&mut t);
    tentacle(&mut t, &[[-1.0, -1.4, 0.0, 0.8], [-2.6, -2.6, 0.0, 0.66], [-4.2, -2.6, 0.0, 0.48], [-4.8, -1.5, 0.0, 0.22]], -1.0);
    s.append(&mut t);
    body(&mut s, [0.0, -0.4], [2.5, 1.95, 2.1]);
    a.carve(ROOT, s);
    slash(a, [7.0, 20.0], 110.0);
}

pub fn pickaxe(a: &mut Arm) {
    let mut s = Vec::new();
    s.push(haft(-9.2, 8.0, 0.8, ROPE, [-7.8, -1.4], ROPE));
    for y in [-1.2, -8.0] {
        s.push(band(y, 1.2, 0.8));
    }
    // Un ancla: el arganeo abajo y las uñas de picos.
    s.push(orbit([0.0, -10.4, 0.0], [0.8, 1.75], 0.45, 90.0, 0.0, rusty(0.45)));
    let top = through(&[[0.0, 10.2], [3.2, 9.6], [6.2, 7.6], [8.2, 4.6]], 5);
    let line: Vec<P2> = top.into_iter().chain([[9.9, 5.4], [9.3, 0.0], [5.6, 3.6], [7.0, 3.9]]).chain(through(&[[5.4, 5.9], [3.0, 7.2], [0.0, 7.4]], 5)).collect();
    for k in SIDES {
        let one = flat(line.clone(), thick(0.5, 1.1), |d| d.forged(d.ore()));
        s.push(if k < 0.0 { one.mirrored() } else { one });
    }
    s.push(block([0.0, 8.8, 0.0], [3.4, 3.0, 2.6], rusty(0.45)));
    s.push(block([0.0, 2.6, 0.0], [6.4, 1.1, 1.1], rusty(0.5)));
    for k in SIDES {
        s.push(ball([3.4 * k, 2.6, 0.0], [0.8; 3], rusty(0.6)));
    }
    // El pulpo, abrazado a la caña.
    coil(&mut s, [6.4, -0.4], [1.6, 1.35], 2.2, [0.85, 0.24], 0.6);
    let mut t = Vec::new();
    tentacle(&mut t, &[[1.0, 8.0, 0.9, 0.9], [3.2, 9.6, 1.2, 0.75], [5.4, 8.6, 1.3, 0.58], [6.6, 6.8, 1.2, 0.4], [6.2, 5.6, 1.1, 0.2]], -1.0);
    s.append(&mut t);
    tentacle(&mut t, &[[-1.0, 8.0, -0.9, 0.9], [-3.2, 9.6, -1.2, 0.75], [-5.4, 8.6, -1.3, 0.58], [-6.6, 6.8, -1.2, 0.4], [-6.2, 5.6, -1.1, 0.2]], 1.0);
    s.append(&mut t);
    tentacle(&mut t, &[[0.0, 9.6, 0.0, 0.85], [0.6, 11.4, 0.0, 0.66], [2.0, 12.0, 0.0, 0.48], [2.5, 10.9, 0.0, 0.22]], 1.0);
    s.append(&mut t);
    body(&mut s, [0.0, 7.9], [2.35, 2.0, 2.1]);
    a.carve(ROOT, s);
    slash(a, [8.0, 16.0], 96.0);
}

pub fn axe(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 7.6);
    let edge = through(&[[-4.0, 12.6], [-7.6, 11.0], [-9.6, 7.0], [-8.8, 2.4], [-5.2, -0.8]], 6);
    let line: Vec<P2> = edge.into_iter().chain(through(&[[-5.4, 2.2], [-3.6, 4.2], [-0.6, 4.8]], 4)).chain(through(&[[-0.6, 7.6], [-3.4, 8.2], [-4.4, 10.2]], 4)).collect();
    s.push(flat(line, thick(0.5, 1.8), waves));
    let mut t = Vec::new();
    // Dos la sujetan por las caras y uno se enrosca por detrás.
    for z in SIDES {
        tentacle(&mut t, &[[-0.6, 7.2, 1.3 * z, 0.9], [-2.8, 9.0, 1.4 * z, 0.75], [-5.2, 9.0, 1.3 * z, 0.58], [-6.6, 7.4, 1.1 * z, 0.42], [-5.8, 6.2, 1.1 * z, 0.2]], -1.0);
        s.append(&mut t);
        tentacle(&mut t, &[[-0.6, 4.8, 1.3 * z, 0.85], [-2.8, 3.4, 1.4 * z, 0.7], [-5.0, 3.2, 1.3 * z, 0.52], [-6.2, 4.4, 1.1 * z, 0.22]], 1.0);
        s.append(&mut t);
    }
    tentacle(&mut t, &[[1.0, 6.6, 0.0, 1.1], [3.4, 7.8, 0.0, 0.95], [5.6, 7.0, 0.0, 0.78], [6.2, 4.8, 0.0, 0.6], [4.8, 3.6, 0.0, 0.44], [3.8, 4.6, 0.0, 0.24]], 1.0);
    s.append(&mut t);
    tentacle(&mut t, &[[0.2, 7.6, 0.0, 0.9], [0.8, 9.6, 0.0, 0.72], [2.4, 10.6, 0.0, 0.5], [3.2, 9.4, 0.0, 0.22]], 1.0);
    s.append(&mut t);
    coil(&mut s, [4.0, -0.8], [1.5, 1.3], 1.5, [0.8, 0.24], 1.0);
    body(&mut s, [0.0, 6.1], [2.4, 2.15, 2.2]);
    a.carve(ROOT, s);
    slash(a, [6.0, 16.4], 104.0);
}

pub fn shovel(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 4.6);
    // Una venera: abanico de nervios con el borde ondulado.
    let hinge: P2 = [0.0, 3.8];
    let n = 48;
    let mut line: Vec<P2> = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32 * 2.0 - 1.0;
            let turn = (t * 62.0_f32).to_radians();
            let r = 8.6 + (t * 62.0 / 124.0 * 7.0 * std::f32::consts::PI).cos().abs() * 0.8 - t * t * 1.4;
            [hinge[0] - turn.sin() * r, hinge[1] + turn.cos() * r]
        })
        .collect();
    line.extend([[1.6, 4.2], [2.4, 3.2], [-2.4, 3.2], [-1.6, 4.2]]);
    s.push(flat(line, |_, far| if far < 0.45 { 0.3 } else { 0.8 }, move |d| {
        let (x, y) = (d.at[0] - hinge[0], d.at[1] - hinge[1]);
        let rib = (x.atan2(y).to_degrees() / 124.0 * 7.0 * std::f32::consts::PI).cos().abs();
        let ring = (x.hypot(y) * 1.5).sin() > 0.86;
        d.ore().at(if d.far < 0.36 { 1.0 } else { 0.28 + rib * 0.5 - if ring { 0.12 } else { 0.0 } } + d.grain(0.06, 3))
    }));
    s.push(lathe(vec![[2.0, 1.0], [3.0, 1.7], [4.4, 1.5]], rusty(0.5)));
    coil(&mut s, [3.6, -0.8], [1.6, 1.3], 1.6, [0.85, 0.24], 0.4);
    let mut t = Vec::new();
    for k in SIDES {
        tentacle(&mut t, &[[0.8 * k, 3.6, 0.0, 0.95], [3.2 * k, 3.4, 0.0, 0.8], [5.0 * k, 4.8, 0.0, 0.62], [5.4 * k, 6.8, 0.0, 0.46], [4.4 * k, 7.4, 0.0, 0.22]], k);
        s.append(&mut t);
        tentacle(&mut t, &[[0.5 * k, 4.6, 0.9 * k, 0.7], [1.6 * k, 6.6, 1.2 * k, 0.54], [1.0 * k, 8.4, 1.2 * k, 0.4], [-0.1 * k, 8.2, 1.1 * k, 0.2]], k);
        s.append(&mut t);
    }
    pearl(&mut s, [0.0, 5.0, 0.0], 1.55);
    a.carve(ROOT, s);
    slash(a, [8.0, 17.6], 92.0);
}

pub fn hoe(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 7.0);
    // Un garfio.
    let line: Vec<P2> = through(&[[-0.6, 8.8], [-4.0, 9.8], [-7.4, 8.6], [-9.4, 5.4], [-9.0, 1.6], [-6.4, -0.4]], 6).into_iter().chain(through(&[[-7.0, 2.4], [-7.3, 5.0], [-5.8, 6.8], [-3.6, 7.4], [-0.6, 6.4]], 6)).collect();
    s.push(flat(line, thick(0.5, 1.1), |d| d.forged(d.ore())));
    let mut t = Vec::new();
    for z in SIDES {
        tentacle(&mut t, &[[-0.8, 7.0, 1.1 * z, 0.95], [-3.0, 8.4, 1.2 * z, 0.8], [-5.4, 8.6, 1.1 * z, 0.62], [-7.4, 7.0, 0.9 * z, 0.42], [-7.4, 5.4, 0.9 * z, 0.2]], -1.0);
        s.append(&mut t);
    }
    tentacle(&mut t, &[[1.0, 6.8, 0.0, 1.0], [3.2, 7.8, 0.0, 0.85], [5.0, 6.8, 0.0, 0.66], [5.2, 4.8, 0.0, 0.48], [4.0, 4.4, 0.0, 0.24]], 1.0);
    s.append(&mut t);
    tentacle(&mut t, &[[0.4, 8.2, 0.0, 0.85], [1.0, 10.0, 0.0, 0.64], [0.0, 11.2, 0.0, 0.46], [-1.1, 10.4, 0.0, 0.22]], 1.0);
    s.append(&mut t);
    coil(&mut s, [4.6, -0.6], [1.5, 1.3], 1.7, [0.8, 0.24], 2.0);
    body(&mut s, [0.0, 6.7], [2.3, 2.05, 2.1]);
    a.carve(ROOT, s);
    slash(a, [8.0, 16.0], 96.0);
}

pub fn bow(a: &mut Arm) {
    let tip: P2 = [1.6, 9.8];
    strung(a, &Strung { hinge: [-4.0, 3.0], tip, low: None, give: 7.0, draw: 5.0 }, 0x18B4A8, 0xC8FFEE);
    let mut s = vec![rod(-2.4, 2.4, 0.9, |d| d.wrap(ROPE, 1.05)).at([-4.0, 0.0, 0.0])];
    for k in SIDES {
        body(&mut s, [-4.3, 2.9 * k], [1.85, 1.6, 1.75]);
        s.push(ball([-5.2, 1.35 * k, 0.0], [0.6; 3], bronze(0.6)));
    }
    s.push(rod(-0.3, 0.3, 1.2, bronze(0.55)).at([-4.0, 0.0, 0.0]));
    a.carve(ROOT, s);
    for (bone, k) in [("lexArmaArriba", 1.0), ("lexArmaAbajo", -1.0)] {
        let mut s = Vec::new();
        let p = |x: f32, y: f32, z: f32, r: f32| [x, y * k, z, r];
        tentacle(&mut s, &[p(-4.3, 3.6, 0.0, 1.35), p(-4.4, 5.6, 0.0, 1.25), p(-3.0, 7.8, 0.0, 1.08), p(-0.8, 9.2, 0.0, 0.9), p(1.6, 9.8, 0.0, 0.76), p(3.6, 11.0, 0.0, 0.62), p(3.4, 13.0, 0.0, 0.5), p(1.7, 13.0, 0.0, 0.38), p(1.7, 11.9, 0.0, 0.22)], k);
        // Otro más pequeño que se le enrosca por fuera.
        let mut t = Vec::new();
        tentacle(&mut t, &[p(-4.9, 3.8, 0.0, 0.8), p(-6.8, 5.0, 0.0, 0.66), p(-7.4, 7.0, 0.0, 0.5), p(-6.2, 8.0, 0.0, 0.36), p(-5.5, 7.1, 0.0, 0.2)], k);
        s.append(&mut t);
        s.push(ball([1.6, 9.8 * k, 0.0], [0.95; 3], bronze(0.6)));
        a.carve(bone, s);
    }
    // Un arpón.
    let x = tip[0];
    shaft(a, x, 13.0, BRONZE);
    let mut s = vec![flat(vec![[x - 17.4, 0.0], [x - 14.8, 0.9], [x - 13.0, 2.2], [x - 13.2, 0.5], [x - 11.6, 0.5], [x - 11.6, -0.5], [x - 13.2, -0.5], [x - 13.0, -2.2], [x - 14.8, -0.9]], thick(0.4, 0.8), |d| crate::paint::STEEL.at(if d.far < 0.35 { 1.0 } else { 0.56 }))];
    for k in SIDES {
        s.push(flat(vec![[x - 0.4, 0.3 * k], [x - 0.2, 1.7 * k], [x - 2.6, 1.3 * k], [x - 3.4, 0.3 * k]], even(0.3), |d| FLESH.at(if d.far < 0.3 { 0.9 } else { 0.5 + (d.at[0] * 4.4).sin() * 0.2 })));
    }
    s.push(ball([x - 11.4, 0.0, 0.0], [0.6, 0.95, 0.95], bronze(0.6)));
    a.carve("lexArmaFlecha", s);
    // Un remolino de agua.
    let mut s = Vec::new();
    for k in 0..3 {
        let line: Vec<(V3, f32)> = (0..=18)
            .map(|i| {
                let t = i as f32 / 18.0;
                let (sin, cos) = (t * 8.0 + k as f32 * TAU / 3.0).sin_cos();
                let r = 1.0 + t * 2.0;
                ([x - 16.6 + t * 8.0, sin * r, cos * r], 0.42 - t * 0.2)
            })
            .collect();
        s.push(vein(line, 1.0, move |d| deep(0.95 - d.t * 0.5 + ((d.t * 3.0 - d.time) * TAU).sin() * 0.2)).lit());
    }
    a.carve("lexArmaCarga", s);
}

/// El tajo: una ola con la cresta de espuma.
fn slash(a: &mut Arm, reach: P2, wide: f32) {
    swoosh(a, reach, wide, wake);
}
pub(super) fn wake(k: f32, v: f32, _time: f32) -> Rgba {
    let foam = 0.82 + ((k * 40.0).sin() * 0.5 + (k * 23.0).sin() * 0.5) * 0.07;
    let drop = chance((k * 44.0) as i32, (v * 18.0) as i32, 29);
    if v < 0.72 && drop > 1.12 - k * 0.7 {
        return CLEAR;
    }
    if v > foam { lit(if drop > 0.3 { 0xFFFFFF } else { 0xCFFFF0 }) } else { deep(v * 0.74 + ((v * 9.0 + k * 6.0).sin()) * 0.1) }
}
