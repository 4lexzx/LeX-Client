//! Neón: cuerpo negro mate, como de máquina, y hojas de luz del color de cada material.

use super::*;
use crate::paint::mix;

const MATT: Ramp = Ramp([0x07080C, 0x11131A, 0x1C1F29, 0x2A2E3B, 0x424860, 0x747C9A]);

/// La luz del material: 0 en el borde, 1 en el centro.
fn lamp(tier: &Tier, v: f32) -> Rgba {
    lit(tier.lamp[(v.clamp(0.0, 0.999) * 3.0) as usize])
}
/// Una hoja de luz: el borde de color y el centro casi blanco.
fn beam(d: &Dot) -> Rgba {
    lamp(d.tier, if d.far < 0.3 { 0.1 } else if d.far < 0.6 { 0.5 } else { 0.9 })
}
/// Una rendija encendida.
fn slit(d: &Dot) -> Rgba {
    lamp(d.tier, 0.5)
}
/// Chapa negra, con sus juntas y los cantos claros.
fn shell(d: &Dot) -> Rgba {
    let (u, v) = (d.at[1] + d.at[0] * 0.7, d.at[1] - d.at[0] * 0.7);
    let seam = (u / 3.7).rem_euclid(1.0) < 0.07 || (v / 5.3).rem_euclid(1.0) < 0.05;
    let bolt = d.front() && d.far > 0.5 && d.far < 0.8 && (d.at[1] / 2.5).rem_euclid(1.0) < 0.1;
    let tone = if d.far < 0.32 { 0.82 } else if d.far < 0.62 { 0.5 } else { 0.36 };
    MATT.at(tone + d.grain(0.05, 3) - if seam { 0.3 } else { 0.0 } + if bolt { 0.36 } else { 0.0 })
}
/// Goma con dibujo de panal.
fn rubber(d: &Dot) -> Rgba {
    let (u, v) = (d.y / 1.15, d.across() / 0.95);
    let row = u.floor();
    let cell = (v + if row.rem_euclid(2.0) < 1.0 { 0.5 } else { 0.0 }).rem_euclid(1.0) - 0.5;
    let edge = (u.rem_euclid(1.0) - 0.5).abs().max(cell.abs());
    MATT.at(if edge > 0.4 { 0.1 } else { 0.42 + d.grain(0.08, 7) })
}
fn handle(s: &mut Vec<Shape>, top: f32) {
    s.push(rod(-8.6, top, 0.82, |d| if (-7.6..-1.6).contains(&d.y) { rubber(d) } else { shell(d) }));
    for y in [-1.4, -7.8] {
        s.push(rod(y - 0.5, y + 0.5, 1.25, shell));
        s.push(rod(y - 0.26, y + 0.26, 1.4, slit).lit());
    }
    s.push(block([0.0, -9.2, 0.0], [2.0, 1.6, 1.8], shell));
    s.push(block([0.0, -10.0, 0.0], [1.0, 0.9, 1.0], beam).lit());
}
/// El reactor: un aro negro con la luz dentro y tres radios.
fn core(s: &mut Vec<Shape>, at: P2, r: f32, half: f32) {
    s.push(coin([at[0], at[1], 0.0], r, half - 0.4, shell));
    s.push(
        coin([at[0], at[1], 0.0], r * 0.68, half, |d| {
            let spoke = ((d.d * 3.0).rem_euclid(1.0) - 0.5).abs() < 0.09 && d.t > 0.42;
            if spoke { MATT.at(0.2) } else { lamp(d.tier, 1.05 - d.t * 0.9) }
        })
        .lit(),
    );
}
/// Destellos que corren por un filo, uno detrás de otro: de dónde a dónde y cuántos.
fn pulses(a: &mut Arm, from: P2, to: P2, n: usize, size: V3) {
    let turn = (to[1] - from[1]).atan2(to[0] - from[0]).to_degrees() - 90.0;
    for i in 0..n {
        let name = format!("lexArmaPulso{i}");
        a.bone(&name, ROOT, [from[0], from[1], 0.0]);
        let u = raw(&format!("math.mod(query.life_time * 0.9 + {:.3}, 1.0)", i as f32 / n as f32));
        let paint = brush(|s| lit(TIERS[(s.time * 7.0 + 0.5) as usize % 7].lamp[2]));
        let half = size.map(|v| v / 2.0);
        a.of(true, &name).cube([from[0] - half[0], from[1] - half[1], -half[2]], size, &paint);
        a.moves(&name, |b| {
            _ = b.turn([0.0, 0.0, turn]).moves(&u * (to[0] - from[0]), &u * (to[1] - from[1]), "").scales(crate::rite::grown(sin(&u * 180.0)));
        });
    }
}
/// Una placa que flota junto a su sitio.
fn hovering(a: &mut Arm, name: &str, at: V3, line: Vec<P2>, by: P2, from: f32) {
    a.bone(name, ROOT, at);
    a.carve(name, vec![flat(line.clone(), even(0.8), shell), flat(line, |_, far| if far < 0.55 { -1.0 } else { 0.9 }, slit).lit()]);
    let u = sin(life() * 150.0 + from);
    a.moves(name, |b| _ = b.moves(&u * by[0], &u * by[1], ""));
}

pub fn sword(a: &mut Arm) {
    let mut s = Vec::new();
    // El filo de luz, entero, y el lomo negro en dos tramos.
    s.push(flat(vec![[-1.8, 0.0], [-1.8, 11.2], [1.3, 16.0], [0.9, 12.6], [-0.1, 11.2], [-0.1, 0.0]], even(0.3), beam).lit());
    s.push(flat(vec![[-0.4, -0.8], [-0.4, 5.6], [0.4, 6.6], [1.7, 6.6], [1.7, -0.8]], even(0.8), shell));
    s.push(flat(vec![[-0.3, 7.4], [-0.3, 11.2], [0.9, 12.9], [1.7, 14.4], [1.7, 8.4], [0.9, 7.4]], even(0.8), shell));
    for y in [1.0, 2.4, 3.8, 9.2, 10.6] {
        s.push(stroke(vec![[0.3, y], [1.2, y + 0.7]], [0.28, 0.28], 0.9, slit).lit());
    }
    // La guarda.
    s.push(rod(-8.6, -1.6, 0.86, |d| if (-7.6..-2.6).contains(&d.y) { rubber(d) } else { shell(d) }));
    for y in [-7.8, -5.0] {
        s.push(rod(y - 0.26, y + 0.26, 1.1, slit).lit());
    }
    s.push(block([0.0, -9.2, 0.0], [2.2, 1.7, 2.0], shell));
    s.push(block([0.0, -10.1, 0.0], [1.0, 0.9, 1.0], beam).lit());
    s.extend(pair(flat(vec![[0.0, -0.4], [3.0, -0.6], [5.2, 0.9], [6.0, 2.9], [6.2, 0.1], [4.6, -2.0], [2.0, -2.9], [0.0, -2.9]], even(1.3), shell)));
    s.extend(pair(stroke(vec![[1.8, -1.7], [4.2, -1.0], [5.6, 0.8]], [0.3, 0.24], 1.4, slit).lit()));
    core(&mut s, [0.0, -1.5], 1.9, 2.1);
    a.carve(ROOT, s);
    pulses(a, [-1.0, 0.4], [-1.0, 11.0], 3, [0.7, 2.0, 0.9]);
    for (name, k) in [("lexArmaPlacaI", 1.0), ("lexArmaPlacaD", -1.0)] {
        hovering(a, name, [3.6 * k, 1.8, 0.0], vec![[2.7 * k, 0.9], [3.6 * k, 1.6], [4.6 * k, 3.8], [3.6 * k, 3.2], [2.7 * k, 2.1]], [0.22 * k, 0.3], if k > 0.0 { 0.0 } else { 90.0 });
    }
    slash(a, [6.0, 20.6], 116.0);
}

pub fn pickaxe(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 6.0);
    let edge = vec![[4.2, 8.8], [7.0, 8.0], [9.2, 5.2], [10.2, 0.2], [8.2, 3.6], [6.6, 5.4], [4.2, 6.2]];
    let arm = vec![[0.8, 8.5], [3.6, 9.3], [5.2, 9.1], [5.8, 7.6], [5.0, 5.4], [3.4, 5.2], [0.8, 4.7]];
    for one in [flat(edge, even(0.3), beam).lit(), flat(arm, thick(0.4, 0.8), shell), stroke(vec![[1.8, 7.3], [3.6, 7.6], [4.6, 7.2]], [0.3, 0.24], 1.4, slit).lit(), block([2.6, 9.7, 0.0], [1.8, 0.9, 1.4], shell)] {
        s.extend(pair(one));
    }
    s.push(block([0.0, 8.9, 0.0], [2.2, 1.4, 1.8], shell));
    s.push(block([0.0, 9.8, 0.0], [1.2, 0.9, 1.0], beam).lit());
    core(&mut s, [0.0, 6.6], 2.3, 2.1);
    a.carve(ROOT, s);
    slash(a, [8.0, 16.4], 98.0);
}

pub fn axe(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 7.4);
    // La media luna de luz flota delante del bastidor.
    let edge = through(&[[-5.4, 13.4], [-8.7, 11.0], [-10.0, 6.4], [-8.7, 1.8], [-5.4, -0.6]], 6);
    s.push(flat(edge.into_iter().chain(through(&[[-7.0, 2.8], [-7.9, 6.4], [-7.0, 10.0]], 5)).collect(), even(0.3), beam).lit());
    s.push(flat(vec![[-0.6, 9.4], [-3.0, 10.2], [-5.6, 12.4], [-6.4, 11.3], [-5.0, 9.0], [-7.0, 8.0], [-7.2, 6.4], [-7.0, 4.8], [-5.0, 3.8], [-6.4, 1.5], [-5.6, 0.4], [-3.0, 2.6], [-0.6, 3.4]], thick(0.4, 0.9), shell));
    s.push(stroke(vec![[-2.0, 8.4], [-4.0, 9.2], [-5.5, 11.0]], [0.3, 0.24], 1.4, slit).lit());
    s.push(stroke(vec![[-2.0, 4.4], [-4.0, 3.6], [-5.5, 1.8]], [0.3, 0.24], 1.4, slit).lit());
    s.push(stroke(vec![[-3.0, 6.4], [-6.4, 6.4]], [0.36, 0.3], 1.4, slit).lit());
    // El propulsor, por detrás.
    s.push(flat(vec![[0.8, 8.6], [3.4, 8.9], [4.6, 8.0], [4.6, 4.8], [3.4, 3.9], [0.8, 4.2]], thick(0.4, 0.9), shell));
    s.push(block([4.8, 6.4, 0.0], [0.9, 2.4, 1.6], beam).lit());
    core(&mut s, [0.0, 6.4], 2.3, 2.1);
    a.carve(ROOT, s);
    // El chorro.
    a.bone("lexArmaChorro", ROOT, [5.0, 6.4, 0.0]);
    a.carve("lexArmaChorro", vec![flat(vec![[5.0, 7.3], [6.4, 6.9], [8.0, 6.4], [6.4, 5.9], [5.0, 5.5]], even(0.3), beam).lit()]);
    a.moves("lexArmaChorro", |b| b.motion.scale[0] = (0.7 + sin(life() * 1500.0) * 0.16 + swinging() * 0.8).into());
    slash(a, [6.0, 17.0], 106.0);
}

pub fn shovel(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 4.0);
    // Un campo de energía entre dos brazos.
    s.push(
        flat(both(&[[0.0, 14.6], [1.8, 12.0], [2.9, 9.4], [2.9, 6.4], [1.6, 4.8]]), even(0.3), |d| {
            let line = (d.y * 0.95).rem_euclid(1.0) < 0.26;
            lamp(d.tier, if d.far < 0.36 { 0.9 } else if line { 0.5 } else { 0.1 })
        })
        .lit(),
    );
    s.extend(pair(flat(vec![[0.6, 3.0], [2.6, 3.2], [4.4, 5.2], [4.8, 8.4], [4.0, 11.6], [3.2, 11.0], [3.4, 8.4], [3.0, 6.2], [1.6, 4.9], [0.6, 4.8]], even(1.3), shell)));
    s.extend(pair(stroke(vec![[2.4, 4.3], [3.7, 5.8], [4.1, 8.4], [3.8, 10.4]], [0.3, 0.24], 1.4, slit).lit()));
    core(&mut s, [0.0, 4.2], 1.9, 2.1);
    a.carve(ROOT, s);
    pulses(a, [0.0, 6.0], [0.0, 13.4], 2, [1.4, 0.8, 0.8]);
    slash(a, [8.0, 19.0], 94.0);
}

pub fn hoe(a: &mut Arm) {
    let mut s = Vec::new();
    handle(&mut s, 7.4);
    let edge = through(&[[-3.4, 10.6], [-7.4, 9.9], [-10.2, 6.6], [-11.0, 0.8]], 6);
    s.push(flat(edge.into_iter().chain(through(&[[-8.8, 5.2], [-6.6, 7.6], [-3.4, 8.2]], 5)).collect(), even(0.3), beam).lit());
    s.push(flat(vec![[0.8, 9.6], [-2.8, 10.9], [-5.6, 10.5], [-6.6, 9.3], [-5.2, 7.7], [-3.2, 7.5], [-1.0, 6.0], [0.8, 6.0]], thick(0.4, 0.8), shell));
    s.push(stroke(vec![[-1.6, 8.8], [-3.4, 9.3], [-5.2, 9.1]], [0.3, 0.24], 1.4, slit).lit());
    s.push(flat(vec![[0.8, 9.2], [3.2, 9.8], [5.4, 8.6], [3.6, 7.8], [3.4, 6.4], [0.8, 6.2]], thick(0.4, 0.8), shell));
    s.push(stroke(vec![[1.8, 8.0], [3.6, 8.7]], [0.3, 0.24], 1.4, slit).lit());
    core(&mut s, [0.0, 7.7], 2.0, 2.1);
    a.carve(ROOT, s);
    slash(a, [8.0, 17.0], 100.0);
}

/// La luz del arco, que no es de ningún material: del cian al violeta, corriendo.
fn stream(v: f32) -> Rgba {
    let u = (v.rem_euclid(1.0) * 2.0 - 1.0).abs();
    let [a, b] = [lit(0x18E8FF), lit(0xC038FF)];
    mix(a, b, (u * 4.0).floor() / 3.0)
}

pub fn bow(a: &mut Arm) {
    let tip: P2 = [1.6, 10.0];
    strung(a, &Strung { hinge: [-4.0, 3.0], tip, low: None, give: 7.0, draw: 5.0 }, 0x38D8FF, 0xFFFFFF);
    let mut s = vec![rod(-2.6, 2.6, 0.9, rubber).at([-4.0, 0.0, 0.0])];
    // El cuerpo, con el hueco de la flecha y la mira.
    s.push(flat(vec![[-3.2, 4.0], [-6.4, 4.2], [-8.4, 1.6], [-8.4, -1.6], [-6.4, -4.2], [-3.2, -4.0], [-3.2, -2.6], [-5.6, -2.6], [-6.6, -1.0], [-6.6, 1.0], [-5.6, 2.6], [-3.2, 2.6]], even(1.3), shell));
    s.push(stroke(vec![[-4.0, 3.3], [-6.1, 3.3], [-7.5, 1.4], [-7.5, -1.4], [-6.1, -3.3], [-4.0, -3.3]], [0.32, 0.32], 1.4, |d| stream(d.t - d.time)).lit());
    s.push(block([-7.4, 0.0, 0.0], [3.0, 1.0, 1.0], flat_color(0)).hole());
    a.carve(ROOT, s);
    for (bone, k) in [("lexArmaArriba", 1.0), ("lexArmaAbajo", -1.0)] {
        let p = |v: &[P2]| -> Vec<P2> { v.iter().map(|p| [p[0], p[1] * k]).collect() };
        let mut s = vec![
            // Dos tramos rectos, y una polea en la punta.
            flat(p(&[[-3.4, 3.4], [-5.8, 4.2], [-7.0, 7.0], [-4.4, 9.8], [-3.2, 8.6], [-5.0, 6.8], [-4.4, 5.6], [-2.9, 4.6]]), even(1.3), shell),
            flat(p(&[[-4.6, 9.0], [-3.8, 10.6], [0.4, 11.4], [1.9, 10.8], [1.6, 9.4], [-2.8, 8.6]]), even(0.8), shell),
            stroke(p(&[[-4.6, 4.6], [-6.0, 7.0], [-3.9, 9.4], [0.2, 10.4]]), [0.34, 0.26], 1.4, |d| stream(d.t * 0.8 - d.time)).lit(),
        ];
        s.push(coin([1.6, 10.0 * k, 0.0], 1.55, 0.8, shell));
        s.push(coin([1.6, 10.0 * k, 0.0], 0.95, 1.4, |d| if d.t < 0.45 { lit(0xFFFFFF) } else { stream(0.0) }).lit());
        // Las aletas.
        s.push(flat(p(&[[-6.0, 5.0], [-8.6, 7.4], [-9.0, 10.4], [-7.4, 8.8], [-6.4, 7.6]]), even(0.3), |d| if d.far < 0.36 { stream(0.5) } else { MATT.at(0.36) }).lit());
        a.carve(bone, s);
    }
    let x = tip[0];
    shaft(a, x, 13.0, MATT);
    let mut s = vec![flat(vec![[x - 17.6, 0.0], [x - 14.4, 1.9], [x - 13.4, 0.6], [x - 13.4, -0.6], [x - 14.4, -1.9]], even(0.3), |d| if d.far < 0.4 { lit(0x18E8FF) } else { lit(0xFFFFFF) }).lit()];
    for k in SIDES {
        s.push(flat(vec![[x - 0.2, 0.3 * k], [x + 0.4, 1.9 * k], [x - 2.4, 1.7 * k], [x - 3.8, 0.3 * k]], even(0.3), |d| if d.far < 0.36 { stream(0.5) } else { MATT.at(0.4) }).lit());
    }
    s.push(stroke(vec![[x - 12.6, 0.0], [x - 4.0, 0.0]], [0.2, 0.2], 0.6, |d| stream(d.t * 1.5 + d.time)).lit());
    a.carve("lexArmaFlecha", s);
    // Tres aros por los que pasa la flecha, cada vez más grandes.
    a.carve(
        "lexArmaCarga",
        [(x - 16.4, 1.7), (x - 13.6, 2.5), (x - 10.6, 3.3)].map(|(x, r)| target([x, 0.0, 0.0], [r - 0.6, r], 0.3, |d| if ((d.d + d.time * 0.25) * 4.0).rem_euclid(1.0) < 0.24 { CLEAR } else { stream(d.d + d.time) }).lit()).to_vec(),
    );
}

/// El tajo: tiras de luz, con fallos como los de una pantalla.
fn slash(a: &mut Arm, reach: P2, wide: f32) {
    swoosh(a, reach, wide, wake);
}
pub(super) fn wake(k: f32, v: f32, time: f32) -> Rgba {
    let tier = &TIERS[(time * 7.0 + 0.5) as usize % 7];
    let row = (v * 9.0).floor();
    let cut = chance((k * 16.0 + row * 3.0) as i32, row as i32, 37);
    if v < 0.9 && (cut < k * 0.8 - 0.05 || (v * 9.0).rem_euclid(1.0) < 0.24) {
        return CLEAR;
    }
    lamp(tier, if v > 0.9 { 0.9 } else if v > 0.6 { 0.5 } else { 0.1 })
}
