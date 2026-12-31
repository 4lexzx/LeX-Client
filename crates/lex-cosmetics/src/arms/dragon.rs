//! Dragón negro: una cabeza que muerde la hoja, cuernos, un ala, la punta de la cola, una
//! garra y un arco que dispara por la boca.

use std::f32::consts::TAU;

use super::*;
use crate::paint::{GOLD, mix};

/// Escamas casi negras, con un tono violeta.
const HIDE: Ramp = Ramp([0x0B0910, 0x181420, 0x292237, 0x413656, 0x62547F, 0x9688B6]);
const HORN: Ramp = Ramp([0x4E3B28, 0x8A6E4A, 0xC2A574, 0xE6CFA0, 0xFBEBC4, 0xFFFAEA]);
const GRIP: Ramp = Ramp([0x26060A, 0x480A10, 0x731219, 0x9E1E26, 0xC8363A, 0xEE6E66]);
const SKIN: Ramp = Ramp([0x2A0A12, 0x4A1019, 0x701A20, 0x982C28, 0xC04A34, 0xE8825A]);
/// Las brasas: del borde al centro.
const EMBER: [u32; 4] = [0xB81E06, 0xFF5A0C, 0xFFAA24, 0xFFF0A0];

fn ember(v: f32) -> Rgba {
    lit(EMBER[(v.clamp(0.0, 0.999) * 4.0) as usize])
}
/// Una brasa que corre a lo largo de lo que sea.
fn flowing(times: f32) -> impl Fn(&Dot) -> Rgba + Send + Sync + 'static {
    move |d| {
        let v = ((d.t * times - d.time) * TAU).sin() * 0.5 + 0.5;
        ember(0.28 + v * 0.62 + d.grain(0.22, 11))
    }
}
/// El ojo, con su raja; se ve por las dos caras.
fn eye(at: V3, r: V3, tilt: f32) -> Shape {
    lens(at, [r[0], r[1]], r[2], move |d| {
        let (u, v) = (d.x / r[0], d.y / r[1]);
        if d.front() && u.abs() < 0.2 && v.abs() < 0.86 {
            return rgb(0x120305);
        }
        let beat = (d.time * TAU).sin() * 0.06;
        ember(1.08 - d.t * 0.72 + beat + if v > 0.3 { -0.12 } else { 0.0 })
    })
    .turned(tilt)
    .lit()
}
fn hide(size: f32) -> impl Fn(&Dot) -> Rgba + Send + Sync + 'static {
    move |d| d.scales(HIDE, size)
}
/// Un cuerno por esos puntos.
fn horn(points: &[[f32; 4]], rings: f32) -> Shape {
    vein(bend(points, 14), 1.0, move |d| d.horn(HORN, rings))
}
/// Lo mismo, forjado con lo que sea la herramienta.
fn prong(points: &[[f32; 4]], rings: f32) -> Shape {
    vein(bend(points, 14), 1.0, move |d| d.horn(d.ore(), rings))
}
/// Púas de escama, más claras hacia la punta.
fn spike(points: &[[f32; 4]]) -> Shape {
    vein(bend(points, 8), 1.0, |d| HIDE.at(0.2 + d.t * 0.62 + d.grain(0.1, 8)))
}
/// La cabeza vista desde arriba, con el morro hacia delante y los cuernos hacia atrás. `k`,
/// su tamaño.
fn head(k: f32) -> Vec<Shape> {
    let bony = |points: &[[f32; 4]]| -> Vec<[f32; 4]> { points.iter().map(|p| p.map(|v| v * k)).collect() };
    let half: Vec<P2> = [[0.0, 6.3], [0.9, 6.1], [1.35, 5.2], [1.15, 4.0], [1.45, 2.9], [2.4, 1.9], [2.95, 0.5], [2.5, -1.0], [1.5, -2.1], [0.0, -2.5]].iter().map(|p| [p[0] * k, p[1] * k]).collect();
    let mut s = Vec::new();
    for e in SIDES {
        let p = |x: f32, y: f32, z: f32, w: f32| [x * e, y, z, w];
        // Los cuernos largos, los cortos y las púas de la cara.
        s.push(horn(&bony(&[p(2.0, -0.6, 0.0, 1.15), p(3.8, -1.6, 0.0, 1.0), p(5.0, -3.8, 0.0, 0.72), p(5.1, -6.6, 0.0, 0.14)]), 7.0));
        s.push(horn(&bony(&[p(2.5, 1.1, 0.0, 0.7), p(4.3, 0.9, 0.0, 0.55), p(5.7, -0.4, 0.0, 0.12)]), 4.0));
        // Los dientes, por los lados del morro.
        for (y, l) in [(5.3, 0.75), (4.3, 0.85), (3.4, 0.7)] {
            s.push(vein(vec![([1.0 * e * k, y * k, 0.0], 0.44), ([(1.35 + l) * e * k, (y + 0.55) * k, 0.0], 0.14)], 1.0, |d| HORN.at(0.72 + d.t * 0.28)));
        }
    }
    let line = both(&through(&half, 3));
    s.push(flat(line, move |p, far| (if p[1] > 3.2 * k { 1.3 } else { 1.8 }) - if far < 0.4 { 0.5 } else { 0.0 }, |d| {
        let edge = if d.far < 0.35 { 0.22 } else { 0.0 };
        let v = d.scales(HIDE, 0.95);
        if edge > 0.0 { mix(v, HIDE.at(0.78), 0.7) } else { v }
    }));
    for z in SIDES {
        // El caballete del morro, hasta la nuca.
        for (y, r) in [(4.7, 0.42), (3.5, 0.5), (2.2, 0.56), (0.9, 0.6), (-0.5, 0.56), (-1.7, 0.46)] {
            s.push(ball([0.0, y * k, z * if y > 3.2 { 1.3 } else { 1.8 }], [r, 0.62 * k, 0.75], |d| HIDE.at(0.82 - d.t * 0.2 + d.grain(0.1, 3))));
        }
        for e in SIDES {
            // Las cejas, que acaban en punta, y los agujeros de la nariz.
            s.push(vein(bend(&bony(&[[0.55 * e, 3.7, 1.35 * z / k, 0.42], [1.35 * e, 2.7, 1.9 * z / k, 0.56], [2.5 * e, 1.7, 1.8 * z / k, 0.52], [3.5 * e, 1.9, 1.3 * z / k, 0.2]]), 10), 1.0, |d| HIDE.at(0.84 + d.grain(0.12, 3))));
            s.push(vein(bend(&bony(&[[1.0 * e, 0.2, 1.8 * z / k, 0.36], [2.0 * e, -0.2, 1.8 * z / k, 0.42], [2.6 * e, 0.4, 1.6 * z / k, 0.3]]), 8), 1.0, |d| HIDE.at(0.66 + d.grain(0.12, 3))));
            s.push(ball([0.62 * e * k, 5.5 * k, 1.3 * z], [0.36, 0.5, 0.45], flat_color(0x050308)));
        }
    }
    for e in SIDES {
        s.push(eye([1.62 * e * k, 1.15 * k, 0.0], [1.0 * k.max(0.9), 0.68 * k.max(0.9), 1.9], -30.0 * e));
    }
    s
}
/// Una garra que agarra una bola de brasas, al final del mango.
fn talon(shapes: &mut Vec<Shape>, y: f32) {
    shapes.push(ball([0.0, y - 1.7, 0.0], [1.3, 1.3, 1.3], |d| ember(0.95 - d.t * 0.75 + (d.time * TAU).sin() * 0.08 + d.grain(0.2, 12))).lit());
    for (x, z) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        let p = |r: f32, y: f32, w: f32| [x * r, y, z * r, w];
        shapes.push(vein(bend(&[p(0.6, y + 0.3, 0.7), p(1.5, y - 0.9, 0.6), p(1.6, y - 2.0, 0.45), p(0.8, y - 3.1, 0.2)], 10), 1.0, |d| if d.t < 0.5 { HIDE.at(0.5 + d.grain(0.2, 3)) } else { HORN.at(0.5 + d.t * 0.45) }));
    }
    shapes.push(band(y + 0.2, 1.2, 0.9));
}
/// El mango de las herramientas.
fn handle(shapes: &mut Vec<Shape>, top: f32) {
    shapes.push(haft(-8.0, top, 0.8, HIDE, [-7.6, -1.6], GRIP));
    for y in [-1.4, -4.6] {
        shapes.push(band(y, 1.2, 0.6));
    }
    talon(shapes, -7.9);
}
/// La cabeza sin cara: un nudo de escamas con el ojo y sus párpados.
fn socket(shapes: &mut Vec<Shape>, y: f32, tilt: f32) {
    shapes.push(ball([0.0, y, 0.0], [2.5, 2.3, 1.9], hide(0.9)));
    for k in SIDES {
        for z in SIDES {
            let p = |x: f32, dy: f32, w: f32| [x * k, y + dy, 1.75 * z, w];
            shapes.push(vein(bend(&[p(0.0, 1.45, 0.45), p(1.1, 1.0, 0.5), p(1.9, 0.0, 0.45)], 8), 1.0, |d| HIDE.at(0.72 + d.grain(0.16, 3))));
            shapes.push(vein(bend(&[p(0.0, -1.45, 0.45), p(1.1, -1.0, 0.5), p(1.9, 0.0, 0.45)], 8), 1.0, |d| HIDE.at(0.5 + d.grain(0.16, 3))));
        }
    }
    shapes.push(eye([0.0, y, 0.0], [1.45, 1.05, 2.35], tilt));
}

pub fn sword(a: &mut Arm) {
    let mut s = Vec::new();
    // La hoja: filo por un lado y las púas del lomo por el otro.
    let edge = [[-1.5, 0.0], [-2.1, 3.6], [-2.45, 7.4], [-2.2, 10.8], [-1.1, 13.4], [0.6, 15.8]];
    let back = [[1.1, 13.4], [3.0, 12.4], [1.55, 11.4], [1.7, 9.9], [3.4, 8.6], [1.7, 7.6], [1.75, 6.2], [3.3, 5.0], [1.6, 4.0], [1.5, 0.0]];
    let line: Vec<P2> = through(&edge, 4).into_iter().chain(back).collect();
    s.push(flat(line, |p, far| if far < if p[0] > 0.2 { 0.4 } else { 0.95 } { 0.3 } else { 0.8 }, |d| d.metal(-0.2)));
    // El fuego del ojo sube por la hoja.
    s.push(stroke(vec![[0.0, 1.0], [0.1, 3.0], [-0.5, 4.4], [0.4, 5.9], [-0.5, 7.4], [0.2, 9.0], [-0.3, 10.4], [0.0, 12.6]], [0.62, 0.24], 0.9, flowing(1.0)).lit());
    for (k, y) in [(-1.0, 3.9), (1.0, 5.6), (-1.0, 7.0)] {
        s.push(stroke(vec![[0.0, y], [0.8 * k, y + 0.9], [0.9 * k, y + 2.0]], [0.32, 0.2], 0.9, flowing(1.0)).lit());
    }
    // El puño.
    s.push(haft(-8.2, -1.8, 0.8, HIDE, [-8.0, -2.4], GRIP));
    talon(&mut s, -8.0);
    s.push(band(-3.2, 1.3, 0.8));
    // La guarda: el ojo, con dos cuernos que suben por los lados de la hoja y dos que bajan.
    for k in SIDES {
        s.push(prong(&[[1.6 * k, -0.9, 0.0, 1.2], [3.8 * k, -1.3, 0.0, 1.15], [5.6 * k, -0.2, 0.0, 0.92], [6.3 * k, 2.0, 0.0, 0.62], [5.7 * k, 4.6, 0.0, 0.12]], 7.0));
        s.push(spike(&[[1.6 * k, -2.0, 0.0, 0.8], [3.1 * k, -3.2, 0.0, 0.6], [4.6 * k, -3.2, 0.0, 0.12]]));
        s.push(spike(&[[1.3 * k, 0.8, 0.0, 0.8], [2.6 * k, 2.0, 0.0, 0.55], [3.0 * k, 3.6, 0.0, 0.12]]));
    }
    socket(&mut s, -0.7, 0.0);
    a.carve(ROOT, s);
    slash(a, [7.0, 19.0], 104.0);
}

pub fn pickaxe(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 5.0);
    // Dos cuernos forjados.
    let claw = through(&[[1.2, 8.4], [3.6, 9.0], [6.0, 8.1], [8.1, 5.6], [9.0, 1.8], [7.2, 4.2], [5.2, 5.4], [3.2, 5.7], [1.2, 5.1]], 5);
    for k in SIDES {
        let one = flat(claw.clone(), thick(0.5, 1.2), |d| d.forged(d.ore()));
        s.push(if k < 0.0 { one.mirrored() } else { one });
        s.push(stroke(through(&[[2.6 * k, 7.1], [4.6 * k, 6.9], [6.2 * k, 5.9]], 5), [0.32, 0.22], 1.4, flowing(1.0)).lit());
        // Las fundas de cuerno.
        for (x, y, r) in [(1.9, 6.8, 1.95), (2.9, 7.1, 1.65)] {
            s.push(ball([x * k, y, 0.0], [0.62, r, 1.7], move |d| HORN.at(0.42 + d.y * 0.16 + d.grain(0.14, 3))));
        }
        s.push(spike(&[[1.1 * k, 4.6, 0.0, 0.7], [2.3 * k, 3.3, 0.0, 0.5], [2.6 * k, 1.8, 0.0, 0.1]]));
    }
    socket(&mut s, 6.4, 0.0);
    // La cresta, por arriba.
    for (x, y, h) in [(0.0, 8.0, 3.2), (1.15, 7.8, 1.9), (-1.15, 7.8, 1.9)] {
        s.push(horn(&[[x, y, 0.0, 0.75], [x * 1.5, y + h * 0.6, 0.0, 0.5], [x * 1.9, y + h, 0.0, 0.1]], 3.0));
    }
    a.carve(ROOT, s);
    slash(a, [8.0, 16.0], 96.0);
}

pub fn axe(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 5.4);
    // Un ala abierta: la piel es el filo.
    let wing = vec![[-0.6, 7.6], [-2.2, 9.0], [-4.0, 10.3], [-6.4, 10.2], [-9.2, 8.8], [-8.0, 6.9], [-9.4, 4.4], [-7.7, 3.2], [-7.8, 0.4], [-5.2, 1.6], [-2.8, 3.2], [-0.6, 4.2]];
    s.push(flat(wing, thin(1.0), |d| {
        // Las venas de la piel, entre dedo y dedo.
        let fold = ((d.at[1] - 7.4).atan2(d.at[0] + 1.6) * 11.0).sin();
        let tone = if d.far < 0.42 { 0.96 } else if d.far < 0.9 { 0.74 } else { 0.42 + fold * 0.13 };
        d.ore().at(tone + d.grain(0.08, 3))
    }));
    let root: P2 = [-2.4, 8.4];
    for (to, bow) in [([-8.9, 8.7], 0.9), ([-9.0, 4.5], 0.9), ([-7.5, 0.8], 0.7)] {
        let mid = [(root[0] + to[0]) * 0.5, (root[1] + to[1]) * 0.5 + bow];
        s.push(stroke(through(&[root, mid, to], 6), [0.52, 0.2], 1.0, |d| HIDE.at(0.34 + d.t * 0.42 + d.grain(0.14, 3))));
    }
    s.push(vein(bend(&[[-0.2, 6.8, 0.0, 1.15], [-2.0, 8.6, 0.0, 0.95], [-4.0, 10.2, 0.0, 0.62]], 8), 1.0, hide(0.8)));
    s.push(horn(&[[-3.8, 10.1, 0.0, 0.62], [-4.2, 11.4, 0.0, 0.46], [-5.4, 12.3, 0.0, 0.1]], 3.0));
    // Por detrás, los cuernos.
    s.push(horn(&[[0.8, 7.0, 0.0, 1.1], [3.0, 7.9, 0.0, 0.92], [5.0, 7.3, 0.0, 0.6], [6.2, 5.4, 0.0, 0.1]], 5.0));
    s.push(horn(&[[0.4, 7.8, 0.0, 0.7], [1.6, 9.4, 0.0, 0.52], [3.2, 10.0, 0.0, 0.1]], 3.0));
    s.push(spike(&[[0.9, 4.9, 0.0, 0.7], [2.6, 4.7, 0.0, 0.5], [3.7, 3.6, 0.0, 0.1]]));
    socket(&mut s, 6.0, 0.0);
    a.carve(ROOT, s);
    slash(a, [6.0, 15.4], 100.0);
}

pub fn shovel(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 5.0);
    // La punta de la cola, afilada.
    let half = through(&[[0.0, 12.6], [1.7, 10.6], [3.2, 8.4], [3.7, 6.4], [2.9, 4.9], [1.5, 4.5], [0.8, 3.6]], 4);
    s.push(flat(both(&half), |p, far| if far < 0.5 { 0.3 } else if far < 1.1 || p[0].abs() < 0.7 { 0.8 } else { 0.3 }, |d| d.metal(0.0)));
    for k in SIDES {
        s.push(stroke(through(&[[0.4 * k, 5.6], [1.5 * k, 7.0], [1.4 * k, 9.0], [0.3 * k, 10.7]], 6), [0.3, 0.22], 0.9, flowing(1.0)).lit());
        // Las púas de los lados.
        s.push(horn(&[[1.0 * k, 4.4, 0.0, 0.75], [2.9 * k, 3.9, 0.0, 0.6], [4.4 * k, 4.7, 0.0, 0.35], [5.0 * k, 6.1, 0.0, 0.1]], 5.0));
        for (y, l) in [(2.7, 1.9), (0.9, 1.6)] {
            s.push(spike(&[[0.6 * k, y, 0.0, 0.6], [1.5 * k, y - 0.2, 0.0, 0.42], [(0.6 + l) * k, y - 1.2, 0.0, 0.1]]));
        }
    }
    // La cola: escamas y una cresta que sube por la hoja.
    s.push(lathe(vec![[-1.2, 0.9], [1.5, 1.3], [4.0, 1.75], [5.2, 1.4], [6.4, 0.3]], hide(0.8)));
    for (y, r) in [(6.6, 0.8), (8.0, 0.65), (9.3, 0.5)] {
        s.push(ball([0.0, y, 0.0], [0.5, r, 1.4], |d| HIDE.at(0.8 - d.t * 0.24 + d.grain(0.1, 3))));
    }
    s.push(eye([0.0, 4.1, 0.0], [0.95, 1.15, 2.1], 0.0));
    a.carve(ROOT, s);
    slash(a, [8.0, 17.0], 92.0);
}

pub fn hoe(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 5.2);
    // Tres dedos con sus uñas, que son el filo.
    let claws: [(&[[f32; 4]], &[P2]); 2] = [
        (&[[-0.4, 7.2, 0.0, 1.5], [-2.4, 8.4, 0.0, 1.3], [-4.2, 8.6, 0.0, 1.15]], &[[-3.4, 9.9], [-5.6, 9.4], [-7.6, 7.2], [-8.6, 3.2], [-6.9, 5.6], [-5.2, 7.0], [-3.4, 7.4]]),
        (&[[-0.6, 5.0, 0.0, 1.05], [-2.2, 5.5, 0.0, 0.95], [-3.4, 5.2, 0.0, 0.8]], &[[-2.8, 6.1], [-4.4, 5.6], [-5.6, 4.0], [-5.9, 1.4], [-4.8, 3.2], [-3.8, 4.2], [-2.8, 4.4]]),
    ];
    for (toe, nail) in claws {
        s.push(flat(through(nail, 5), thick(0.45, 0.95), |d| d.forged(d.ore())));
        s.push(vein(bend(toe, 10), 1.0, hide(0.8)));
        let end = toe[toe.len() - 1];
        s.push(ball([end[0], end[1], 0.0], [0.6, end[3] + 0.25, end[3] + 0.25], |d| HORN.at(0.5 + d.y * 0.16 + d.grain(0.14, 3))));
    }
    s.push(stroke(through(&[[-5.0, 8.3], [-6.4, 7.3], [-7.4, 5.7]], 6), [0.3, 0.2], 1.4, flowing(1.0)).lit());
    // El espolón y la cresta.
    s.push(horn(&[[0.8, 6.8, 0.0, 1.1], [2.8, 7.6, 0.0, 0.85], [4.4, 7.0, 0.0, 0.5], [5.2, 5.5, 0.0, 0.1]], 4.0));
    s.push(horn(&[[0.3, 7.6, 0.0, 0.8], [1.0, 9.2, 0.0, 0.55], [0.8, 10.6, 0.0, 0.1]], 3.0));
    s.push(spike(&[[0.8, 4.8, 0.0, 0.7], [2.2, 4.0, 0.0, 0.45], [2.8, 2.6, 0.0, 0.1]]));
    socket(&mut s, 6.2, 0.0);
    a.carve(ROOT, s);
    slash(a, [8.0, 15.0], 92.0);
}

pub fn bow(a: &mut Arm) {
    let tip: P2 = [1.6, 9.4];
    strung(a, &Strung { hinge: [-4.0, 3.4], tip, low: None, give: 7.0, draw: 5.0 }, 0xC85010, 0xFFC060);
    let mut s = Vec::new();
    // El puño y la cabeza, que dispara por la boca.
    s.push(rod(-2.6, 2.6, 0.85, |d| d.wrap(GRIP, 1.05)).at([-4.0, 0.0, 0.0]));
    for y in [2.9, -2.9] {
        s.push(rod(-0.5, 0.5, 1.7, |d| d.plate(GOLD, 0.52)).at([-4.0, y, 0.0]));
    }
    s.extend(head(0.84).into_iter().map(|p| p.set([-6.0, 0.0, 0.0], 90.0)));
    // Por donde pasa la flecha.
    s.push(block([-6.0, 0.0, 0.0], [14.0, 0.9, 0.9], flat_color(0)).hole());
    a.carve(ROOT, s);
    for (side, k) in [("lexArmaArriba", 1.0), ("lexArmaAbajo", -1.0)] {
        let mut s = Vec::new();
        // La piel del ala, por fuera.
        let fin = vec![[-4.0, 4.0 * k], [-7.6, 6.4 * k], [-5.9, 6.8 * k], [-6.2, 9.6 * k], [-4.0, 8.6 * k], [-2.6, 10.8 * k], [-1.0, 8.4 * k], [-3.0, 6.0 * k]];
        s.push(flat(fin, even(0.3), move |d| {
            let fold = ((d.at[1].abs() - 2.0).atan2(d.at[0] + 1.4) * 12.0).sin();
            SKIN.at(if d.far < 0.35 { 0.9 } else { 0.42 + fold * 0.2 + d.grain(0.12, 3) })
        }));
        for (from, to) in [([-4.2, 4.2], [-7.6, 6.4]), ([-3.8, 5.6], [-6.2, 9.6]), ([-2.6, 7.0], [-2.6, 10.8])] {
            s.push(stroke(vec![[from[0], from[1] * k], [to[0], to[1] * k]], [0.45, 0.2], 0.8, |d| HIDE.at(0.4 + d.t * 0.4)));
        }
        // La pala: escamas en el arranque y cuerno hasta la punta.
        s.push(vein(bend(&[[-4.0, 3.3 * k, 0.0, 1.2], [-4.1, 4.8 * k, 0.0, 1.15], [-3.0, 6.5 * k, 0.0, 1.0], [-1.4, 7.9 * k, 0.0, 0.82], [0.4, 8.9 * k, 0.0, 0.65], [1.7, 9.5 * k, 0.0, 0.5]], 24), 1.0, |d| if d.t < 0.45 { d.scales(HIDE, 0.75) } else { d.horn(HORN, 9.0) }));
        s.push(ball([-2.5, 7.0 * k, 0.0], [1.15, 1.15, 1.25], |d| d.plate(GOLD, 0.5)));
        s.push(stroke(through(&[[-4.1, 3.7 * k], [-4.0, 4.8 * k], [-3.3, 6.0 * k]], 6), [0.3, 0.22], 1.4, flowing(1.0)).lit());
        // El remate, donde ata la cuerda.
        s.push(horn(&[[1.2, 9.3 * k, 0.0, 0.6], [2.4, 10.2 * k, 0.0, 0.42], [2.5, 11.6 * k, 0.0, 0.1]], 3.0));
        a.carve(side, s);
    }
    // La flecha, con la punta ardiendo.
    let x = tip[0];
    shaft(a, x, 13.0, HIDE);
    let mut s = Vec::new();
    s.push(flat(vec![[x - 16.0, 0.0], [x - 13.2, 1.5], [x - 12.6, 0.5], [x - 12.6, -0.5], [x - 13.2, -1.5]], even(0.3), |d| HORN.at(if d.far < 0.35 { 0.95 } else { 0.6 })));
    for k in SIDES {
        s.push(flat(vec![[x - 0.4, 0.3 * k], [x - 0.6, 1.4 * k], [x - 2.4, 1.4 * k], [x - 3.4, 0.3 * k]], even(0.3), |d| GRIP.at(if d.far < 0.3 { 0.86 } else { 0.5 + (d.at[0] * 4.0).sin() * 0.16 })));
        s.push(vein(bend(&[[x - 12.8, 0.6 * k, 0.0, 0.62], [x - 11.4, 1.1 * k, 0.0, 0.5], [x - 9.8, 0.9 * k, 0.0, 0.12]], 8), 1.0, flowing(1.0)).lit());
        s.push(vein(bend(&[[x - 12.8, 0.0, 0.6 * k, 0.62], [x - 11.2, 0.0, 1.1 * k, 0.5], [x - 9.4, 0.0, 0.9 * k, 0.12]], 8), 1.0, flowing(1.0)).lit());
    }
    a.carve("lexArmaFlecha", s);
    // La bola de fuego que se va haciendo en la punta.
    let mut s = vec![ball([x - 16.0, 0.0, 0.0], [1.5; 3], |d| ember(1.0 - d.t * 0.6 + d.grain(0.3, 15))).lit()];
    for i in 0..5 {
        let (sin, cos) = (i as f32 * TAU / 5.0).sin_cos();
        s.push(vein(bend(&[[x - 15.8, 1.0 * sin, 1.0 * cos, 0.75], [x - 13.4, 1.9 * sin, 1.9 * cos, 0.6], [x - 10.8, 1.6 * sin, 1.6 * cos, 0.12]], 8), 1.0, flowing(1.0)).lit());
    }
    a.carve("lexArmaCarga", s);
}

/// El tajo: una lengua de fuego que se rompe por dentro.
fn slash(a: &mut Arm, reach: P2, wide: f32) {
    swoosh(a, reach, wide, wake);
}
pub(super) fn wake(k: f32, v: f32, _time: f32) -> Rgba {
    let c = 0.2 + v * 0.95 - k * 0.55;
    let c = c.clamp(0.0, 0.999) * 3.0;
    let i = c as usize;
    let [a, b] = [EMBER[i], EMBER[(i + 1).min(3)]].map(lit);
    mix(a, b, c - i as f32)
}
