//! Alas. Cada una es un esqueleto de verdad: brazo, antebrazo, garra y dedos
//! curvos con la membrana entre ellos, plumas una a una, cristales, cuchillas…
//! y todas se abren, se pliegan y baten según te mueves.

use std::f32::consts::TAU;

use crate::craft::*;
use crate::dance::{self, Dance, Piece};
use crate::formula::{M, life, sin, var};
use crate::model::{ACROSS, Bone, Model, Paint, Rgba, Spot, V3};
use crate::paint::*;

mod small;

/// Píxeles por unidad: el grano de los modelos buenos de Minecraft.
pub const DENSITY: f32 = 3.0;

/// Las dos alas, de un hueso común: de él depende el tamaño.
fn pair(f: impl Fn(&mut Model, f32, &str)) -> Model {
    let mut m = Model::new();
    m.bone("lexAlas", "body", [0.0, 21.5, 2.0]).scales("variable.lex_wz");
    f(&mut m, 1.0, "I");
    f(&mut m, -1.0, "D");
    m
}

/// De dónde nacen: arriba, en los omóplatos, y a los lados. El centro de la
/// espalda es para la capa: aquí nada la tapa.
fn blade_bone(k: f32) -> V3 {
    [k * 3.9, 20.8, 3.1]
}

/// Lo que hace cada ala; 1 la izquierda, −1 la derecha.
type Moves = dyn Fn(f32) -> Dance;

/// Un temblor corto, distinto para cada pieza.
fn tremble(d: &Dance, i: usize, degrees: f32) -> M {
    var("z") * sin(life() * (2700 + (i * 7 % 5) * 160) as f32 + (i * 73 % 360) as f32) * (degrees * d.shake)
}

/// El hombro: lleva la postura del ala entera, y se rezaga al girar.
fn shoulder<'a>(m: &'a mut Model, k: f32, name: &str, at: V3, d: &Dance) -> &'a mut Bone {
    let lasts = format!("variable.lex_sl = {:.1};", d.lasts);
    for line in std::iter::once(lasts).chain(d.before.iter().map(|(i, sum)| format!("variable.lex_o{i} = {sum};"))) {
        if !m.before.contains(&line) {
            m.before.push(line);
        }
    }
    let b = m.bone(name, "lexAlas", at);
    b.rotates(
        &d.pitch + tremble(d, 1, 1.3),
        &d.close * -k + var("r1") * 0.7,
        (&d.raise + var("h1") * d.bounce + tremble(d, 2, 1.6)) * -k + var("r1") * 0.55,
    );
    b.moves(&d.shift[0] * (k * ACROSS), d.shift[1].clone(), d.shift[2].clone());
    if d.whole != M::N(1.0) {
        b.scales(d.whole.clone());
    }
    b
}
/// El codo sigue al hombro con retraso.
fn elbow<'a>(m: &'a mut Model, k: f32, name: &str, parent: &str, at: V3, d: &Dance) -> &'a mut Bone {
    let b = m.bone(name, parent, at);
    b.rotates("", (&d.back + var("h2") * (0.3 * d.bounce)) * -k, (&d.fold + (var("h2") - var("h1")) * (0.6 * d.bounce) + tremble(d, 3, 1.8)) * -k);
    b
}

/// Una pieza en su sitio de la fila: hacia dónde apunta, cuánto se abre y qué
/// ángulo le falta para quedar plegada sobre la última.
#[derive(Clone, Copy)]
struct Place {
    angle: f32,
    fan: f32,
    shut: f32,
    /// Cuánto cede con el aire.
    soft: f32,
    /// El hueso ya mira hacia donde apunta: dentro se dibuja en recto.
    aimed: bool,
}

/// Un dedo, una pluma, un cristal…
#[allow(clippy::too_many_arguments)]
fn piece<'a>(m: &'a mut Model, name: &str, parent: &str, at: V3, p: Piece, to: Place, d: &Dance) -> &'a mut Bone {
    let (k, soft) = (p.k, to.soft);
    let give = (var("h3") - var("h2")) * (soft * d.bounce);
    let b = m.bone(name, parent, at);
    if to.aimed {
        b.turn([0.0, 0.0, -k * to.angle]);
    }
    b.rotates(
        (d.twist)(p),
        ((d.bend)(p) * soft.max(0.35) - &give * 0.55 + tremble(d, 4 + p.i, 1.3 + soft * 2.6)) * -k,
        ((d.fan)(p) * to.fan - (d.shut)(p) * to.shut + (d.swing)(p) + give + tremble(d, 9 + p.i, 1.1 + soft * 2.2)) * -k + var("r3") * 0.3,
    );
    let (s, c) = to.angle.to_radians().sin_cos();
    let out = (d.out)(p);
    b.moves(&out * (c * k * ACROSS), &out * s + (d.lift)(p), (d.depth)(p));
    let size = (d.size)(p);
    if size != M::N(1.0) {
        b.scales(size);
    }
    b
}

// --- alas con membrana ---

/// Qué lleva pintado la piel entre los huesos.
#[derive(Clone, Copy)]
pub(crate) enum Skin {
    /// Oscura, con pliegues.
    Folds,
    /// Con venas encendidas.
    Veins(u32),
    /// De oscura en los huesos a viva en el centro, y rota.
    Torn(f32),
    /// Un trozo de cielo con estrellas.
    Stars,
    /// Solo jirones.
    Rags,
    /// Ninguna: solo los huesos.
    Bare,
    /// Cristal negro con el contorno y los huesos encendidos, de todos los colores.
    Neon,
}

#[derive(Clone, Copy)]
pub(crate) struct Hide {
    pub bone: Ramp,
    pub skin: Ramp,
    pub claw: Ramp,
    pub look: Skin,
    /// Grueso de los huesos.
    pub thick: f32,
}

/// Forma de un ala con membrana, en unidades desde el hombro.
struct Frame {
    elbow: P2,
    wrist: P2,
    thumb: &'static [P2],
    /// Los dedos, del de fuera al de dentro: por dónde pasan.
    fingers: [&'static [P2]; 3],
    fan: [f32; 3],
    /// Dónde acaba la membrana en el cuerpo.
    root: P2,
    /// Púas del dedo de fuera: en qué nudillo y cuánto miden.
    spikes: &'static [(usize, f32)],
    /// Lo grande que es, y cuánto se mete la piel entre dedo y dedo.
    size: f32,
    dip: f32,
}

/// Recogida en media luna: ancha, con la muñeca a la altura de la cara y la
/// garra apenas por encima de la cabeza.
const DRAGON: Frame = Frame {
    elbow: [7.6, 2.4],
    wrist: [13.2, 6.8],
    thumb: &[[13.2, 6.8], [14.3, 9.6], [13.8, 11.8], [12.2, 13.2]],
    fingers: [
        &[[13.2, 6.8], [17.8, 4.2], [19.4, -1.2], [17.4, -7.0], [12.8, -11.2], [7.4, -13.2]],
        &[[13.2, 6.8], [13.8, 2.0], [12.2, -3.2], [8.8, -7.2], [5.4, -9.0]],
        &[[13.2, 6.8], [10.2, 2.8], [7.6, -0.8], [5.0, -3.8], [3.2, -5.2]],
    ],
    fan: [40.0, 23.0, 8.0],
    root: [0.6, -2.4],
    spikes: &[(2, 2.6), (4, 2.3), (6, 1.9)],
    size: 1.0,
    dip: 0.3,
};
/// Abierta hacia los lados, con los dedos separados.
const DEMON: Frame = Frame {
    elbow: [6.4, 2.8],
    wrist: [11.0, 8.0],
    thumb: &[[11.0, 8.0], [11.4, 10.2], [10.6, 12.0], [9.0, 12.8]],
    fingers: [
        &[[11.0, 8.0], [17.0, 9.0], [21.8, 5.6], [24.0, 0.0], [22.8, -5.8]],
        &[[11.0, 8.0], [15.4, 4.0], [17.4, -1.8], [16.8, -7.6], [14.6, -11.4]],
        &[[11.0, 8.0], [11.6, 2.4], [10.8, -3.4], [8.6, -8.8], [6.2, -11.8]],
    ],
    fan: [26.0, 15.0, 6.0],
    root: [0.6, -5.0],
    spikes: &[(3, 1.7), (6, 1.4)],
    size: 1.0,
    dip: 0.3,
};

fn membrane_wing(f: &'static Frame, h: Hide, moves: &Moves) -> Model {
    pair(|m, k, side| {
        let w = moves(k);
        let plane = Plane { at: blade_bone(k), side: k };
        let name = |n: &str| format!("lexAla{n}{side}");
        let (bone, claw) = if matches!(h.look, Skin::Neon) { (tube(), tube()) } else { (Shade::new(h.bone).paint(), Shade::new(h.claw).base(0.62).paint()) };
        let g = h.thick;
        let small = |p: P2| p.map(|v| v * f.size);

        let b = shoulder(m, k, &name("Hombro"), plane.at, &w);
        plane.chain(b, &curve(&[small([-0.6, -1.2]), lerp([0.0, 0.0], f.elbow, 0.4), f.elbow], 3), [3.0 * g, 2.5 * g], [2.8 * g, 2.4 * g], 0.0, &bone);
        // Del cuerpo al dedo de dentro; por debajo de él sobra piel, para que al
        // abrir no se vea un hueco.
        let inner = curve(f.fingers[2], 10);
        let spare = swung(&inner, f.wrist, 24.0, 0.86);
        let mut rim = sag(spare[9], inner[9], f.wrist, 0.1, 3);
        rim.extend(sag(inner[9], f.root, f.wrist, 0.22, 6));
        let mut shape = vec![f.root, small([0.0, 0.4]), lerp([0.0, 0.0], f.elbow, 0.4), f.elbow, f.wrist];
        shape.extend(&spare[1..10]);
        shape.extend(&rim);
        skin_at(&plane, b, h, shape, vec![vec![small([0.0, 0.4]), f.elbow, f.wrist], inner], rim, -0.16 * f.size, 7, f.size);

        let b = elbow(m, k, &name("Codo"), &name("Hombro"), plane.point(f.elbow), &w);
        plane.chain(b, &curve(&[f.elbow, add(lerp(f.elbow, f.wrist, 0.5), small([0.5, -0.6])), f.wrist], 3), [2.6 * g, 2.3 * g], [2.5 * g, 2.2 * g], 0.0, &bone);
        // Nudillo y garra.
        plane.bar(b, add(f.wrist, small([-1.2, -0.6])), add(f.wrist, small([1.1, 0.6])), 2.9 * g, 2.7 * g, 0.0, 0.2, &bone);
        let thumb = curve(f.thumb, 5);
        plane.chain(b, &thumb[..4], [2.0 * g, 1.3 * g], [2.0 * g, 1.2 * g], 0.0, &bone);
        plane.chain(b, &thumb[3..], [1.1 * g, 0.6 * f.size.max(0.6)], [1.0 * g, 0.6 * f.size.max(0.6)], 0.0, &claw);

        for (i, points) in f.fingers.into_iter().enumerate() {
            let line = curve(points, [9, 7, 6][i]);
            let n = line.len();
            let to = Place { angle: -110.0, fan: f.fan[i], shut: 0.0, soft: 0.9 - i as f32 * 0.2, aimed: false };
            let b = piece(m, &name(&format!("Dedo{i}")), &name("Codo"), plane.point(f.wrist), Piece { i, n: 3, k }, to, &w).turn([0.0, -k * [5.0, 0.0, -5.0][i], 0.0]);
            let (wide, d) = ([[2.3, 1.1], [1.8, 0.9], [1.5, 0.8]][i].map(|v| v * g), [[2.2, 1.1], [1.7, 0.9], [1.4, 0.8]][i].map(|v| v * g));
            let z = i as f32 * 0.12 * f.size;
            plane.chain(b, &line[..n - 1], wide, d, z, &bone);
            plane.bar(b, line[n - 2], line[n - 1], wide[1] * 0.75, d[1] * 0.75, z, 0.15, &claw);
            if i == 0 {
                // Púas por fuera, en los nudillos.
                for &(at, long) in f.spikes {
                    let (p, v) = (line[at], sub(line[at + 1], line[at - 1]));
                    let out = [-v[1] / len(v), v[0] / len(v)];
                    let tip = add(p, [out[0] * long - v[0] / len(v) * 1.2 * f.size, out[1] * long - v[1] / len(v) * 1.2 * f.size]);
                    plane.bar(b, p, lerp(p, tip, 0.62), 1.5 * g, 1.4 * g, 0.0, 0.2, &bone);
                    plane.bar(b, lerp(p, tip, 0.55), tip, 0.9 * g, 0.9 * g, 0.0, 0.1, &claw);
                }
            }
            if i < 2 {
                let (mine, next) = (curve(points, 14), curve(f.fingers[i + 1], 14));
                let mut rim = sag(mine[13], next[13], f.wrist, f.dip, 8);
                let mut shape = mine[..14].to_vec();
                if i == 0 {
                    let spare = swung(&next, f.wrist, -20.0, 0.84);
                    rim.extend(sag(next[13], spare[13], f.wrist, 0.1, 3));
                    shape.extend(&rim);
                    shape.extend(spare[1..14].iter().rev());
                } else {
                    shape.extend(&rim);
                    shape.extend(next[1..14].iter().rev());
                }
                skin_at(&plane, b, h, shape, vec![mine, next], rim, i as f32 * 0.16 * f.size, i as u32 + 1, f.size);
            }
        }
    })
}

/// El color del neón en cada sitio: va subiendo por el ala.
fn hue(x: f32, y: f32, time: f32, much: f32) -> Rgba {
    let c = hsv(time - y * 0.045 + x * 0.03, 0.72, much);
    [c[0], c[1], c[2], 3]
}
/// Un tubo encendido.
fn tube() -> Paint {
    brush(|s| hue(s.at[0].abs(), s.at[1], s.time, 1.0))
}

/// La piel entre los huesos, con el borde roto.
#[allow(clippy::too_many_arguments)]
pub(crate) fn skin(plane: &Plane, bone: &mut Bone, h: Hide, shape: Vec<P2>, bones: Vec<Vec<P2>>, rim: Vec<P2>, z: f32, seed: u32) {
    skin_at(plane, bone, h, shape, bones, rim, z, seed, 1.0);
}
/// Lo mismo con el dibujo al tamaño del ala.
#[allow(clippy::too_many_arguments)]
fn skin_at(plane: &Plane, bone: &mut Bone, h: Hide, shape: Vec<P2>, bones: Vec<Vec<P2>>, rim: Vec<P2>, z: f32, seed: u32, size: f32) {
    if matches!(h.look, Skin::Bare) {
        return;
    }
    let low = shape.iter().fold([99.0f32; 2], |a, p| [a[0].min(p[0]), a[1].min(p[1])]).map(|v| (v - 0.5).floor());
    let high = shape.iter().fold([-99.0f32; 2], |a, p| [a[0].max(p[0]), a[1].max(p[1])]).map(|v| (v + 0.5).ceil());
    plane.sheet(bone, low, high, z, move |p, s| {
        if !inside(&shape, p) {
            return CLEAR;
        }
        let (edge, along) = near(&rim, p);
        let bone = bones.iter().map(|b| near(b, p).0).fold(f32::MAX, f32::min);
        if let Skin::Neon = h.look {
            // El contorno, y una rejilla que apenas se ve.
            let cell = [p[0], p[1]].map(|v| (v * DENSITY).floor() as i32);
            return if edge < 0.5 {
                hue(p[0] + 3.9, p[1] + 20.8, s.time, 1.0)
            } else if cell[0].rem_euclid(5) == 0 || cell[1].rem_euclid(5) == 0 {
                mix(hue(p[0] + 3.9, p[1] + 20.8, s.time, 0.5), [6, 7, 12, 3], 0.55)
            } else {
                h.skin.at(0.1 + (bone * 0.2).min(0.3))
            };
        }
        // Lo que sigue se mide como en un ala grande.
        let (edge, bone, q) = (edge / size, bone / size, p.map(|v| v / size));
        // Mellas en el borde, de uno a tres píxeles; las rotas, mucho más.
        let bite = chance((along * 24.0) as i32, 0, seed ^ 90);
        let torn = match h.look {
            Skin::Torn(k) => bite * 0.8 + (cloud(along * 9.0, 0.0, seed ^ 3) * 4.6 - 1.6).max(0.0) * k,
            Skin::Rags => 1.0 + cloud(along * 12.0, 0.0, seed ^ 3) * 12.0,
            _ => bite * 0.77,
        };
        if edge < torn {
            return CLEAR;
        }
        if let Skin::Torn(k) = h.look
            && cloud(q[0] * 0.42 + 7.0, q[1] * 0.42, seed ^ 77) < 0.2 * k
            && bone > 1.6
        {
            return CLEAR;
        }
        let fold = (along * TAU * 4.0 + cloud(q[0] * 0.3, q[1] * 0.3, seed) * 2.0).sin();
        let grain = (chance((p[0] * 1.5) as i32, (p[1] * 1.5) as i32, seed) - 0.5) * 0.1;
        let hem = if edge < torn + 0.7 { 0.16 } else { 0.0 };
        match h.look {
            Skin::Torn(_) => h.skin.at(0.1 + (bone * 0.12).min(0.62) + fold * 0.1 + grain - hem),
            Skin::Stars => nebula(h.skin, p, s, bone),
            Skin::Veins(v) => {
                let line = (cloud(q[0] * 0.5, q[1] * 0.5, 31 + seed) - cloud(q[0] * 0.5 + 9.0, q[1] * 0.5, 37 + seed)).abs();
                let beat = 0.5 + 0.5 * ((s.time - bone * 0.09) * TAU).sin();
                if line < 0.035 && bone > 0.9 {
                    let c = mix(lit(v), [0, 0, 0, 2], 0.45 - beat * 0.45);
                    if beat > 0.8 && line < 0.018 { mix(c, [255, 255, 255, 2], 0.45) } else { c }
                } else if line < 0.075 && bone > 0.7 {
                    mix(h.skin.at(0.4), rgb(v), 0.3)
                } else {
                    h.skin.at(0.3 + (bone * 0.07).min(0.3) + fold * 0.09 + grain - hem)
                }
            }
            _ => h.skin.at(0.3 + (bone * 0.07).min(0.3) + fold * 0.09 + grain - hem),
        }
    });
}

/// Nubes de color y estrellas que parpadean.
fn nebula(r: Ramp, p: P2, s: &Spot, bone: f32) -> Rgba {
    let (x, y) = ((p[0] * DENSITY).floor() as i32, (p[1] * DENSITY).floor() as i32);
    let star = chance(x, y, 5);
    if star > 0.965 {
        let on = ((s.time + chance(x, y, 9)) * TAU).sin() * 0.5 + 0.5;
        return lit(if on > 0.45 { 0xFFFFFF } else { 0x9FB4FF });
    }
    let drift = (s.time * TAU).sin() * 0.25;
    r.glow((smoke(p[0] * 0.24 + drift, p[1] * 0.24, 21) * 1.5 - 0.42 + (bone * 0.02).min(0.1)).clamp(0.0, 0.99))
}

// --- alas de plumas ---

/// Cómo es una pluma.
#[derive(Clone, Copy)]
struct Plume {
    body: Ramp,
    tip: Ramp,
    /// Desde dónde manda el color de la punta, y desde dónde brilla.
    turn: f32,
    lit: f32,
    base: f32,
    /// Cuántos cortes tiene y cuánto ondea el borde, como una llama.
    rag: f32,
    flame: f32,
    /// Todos los colores, uno detrás de otro.
    rainbow: bool,
    sharp: bool,
    /// Franjas oscuras por unidad, como las de un halcón.
    bars: f32,
}

const WHITE_PLUME: Plume = Plume { body: Ramp([0x7D88A8, 0xA3AECB, 0xC6D0E4, 0xE1E8F4, 0xF4F7FC, 0xFFFFFF]), tip: Ramp([0x6E7FA8, 0x93A7CE, 0xB5C9E8, 0xD3E3F7, 0xECF5FF, 0xFFFFFF]), turn: 0.62, lit: 2.0, base: 0.74, rag: 0.4, flame: 0.0, rainbow: false, sharp: false, bars: 0.0 };

impl Plume {
    fn at(&self, p: P2, long: f32, half: f32, seed: u32, time: f32) -> Rgba {
        let (t, v) = (p[0] / long, p[1] / half);
        let px = 1.0 / DENSITY;
        let shaft = p[1] >= 0.0 && p[1] < px;
        let end = if self.sharp { 0.5 } else { 0.7 };
        let round = if t > end { (1.0 - ((t - end) / (1.0 - end)).powf(if self.sharp { 1.3 } else { 2.2 })).max(0.0) } else { 1.0 };
        let root = ((t - 0.02) / 0.17).clamp(0.0, 1.0).sqrt();
        let wave = self.flame * ((p[0] * 1.3 + f32::from(seed as u8)).sin() * 0.22 + (p[0] * 2.9).sin() * 0.14);
        let wide = round * root * if v > 0.0 { 0.8 } else { 1.0 } * (1.0 + wave * if v > 0.0 { 1.0 } else { -1.0 }) - if self.flame > 0.0 { 0.12 } else { 0.0 };
        if v.abs() > wide && !(shaft && t < 0.96) {
            return CLEAR;
        }
        // Las barbas se separan en cortes en diagonal.
        let barb = ((p[0] - p[1].abs() * 0.9) * DENSITY).floor() as i32;
        if v.abs() > 0.5 && t > 0.3 && t < 0.93 && chance(barb.div_euclid(2), i32::from(v > 0.0), seed) < self.rag * 0.2 {
            return CLEAR;
        }
        let border = wide - v.abs() < 1.05 * px / half;
        let tone = self.base + if shaft { 0.24 } else if barb.rem_euclid(4) == 0 { -0.09 } else { 0.0 } + if v > 0.0 { 0.05 } else { -0.05 } + if border { if v > 0.0 { 0.14 } else { -0.18 } } else { 0.0 } + (0.5 - t) * 0.1 - if self.bars > 0.0 && t > 0.2 && (p[0] * self.bars).fract() < 0.4 { 0.32 } else { 0.0 };
        let mixed = t + (chance((p[0] * 2.0) as i32, (p[1] * 3.0) as i32, seed ^ 8) - 0.5) * 0.12;
        let shine = mixed > self.lit;
        let tone = if shine { tone + ((time + t * 0.6 + f32::from(seed as u8) * 0.13) * TAU).sin() * 0.1 } else { tone };
        if self.rainbow {
            let c = hsv(time + t * 0.35 + f32::from(seed as u8) * 0.02, 0.62 - (tone - 0.5) * 0.5, (0.72 + tone * 0.4).min(1.0));
            return [c[0], c[1], c[2], if t > 0.45 { 3 } else { 255 }];
        }
        let ramp = if mixed > self.turn { self.tip } else { self.body };
        if shine { ramp.glow(tone) } else { ramp.at(tone) }
    }
    /// Nace en `at` y apunta a `angle` grados (0 = hacia fuera).
    #[allow(clippy::too_many_arguments)]
    fn put(self, plane: &Plane, bone: &mut Bone, at: P2, angle: f32, long: f32, wide: f32, z: f32, roll: f32, seed: u32) {
        let half = wide / 2.0;
        let snap = |v: f32| (v * DENSITY).round() / DENSITY;
        let long = snap(long);
        plane.tilted(bone, at, angle, roll, z, |local, bone| {
            local.layers(bone, [0.0, -snap(half)], [long, snap(half)], 0.0, 0.34, move |p, time| self.at(p, long, half, seed, time));
        });
    }
}

/// Cómo se reparten las plumas.
#[derive(Clone, Copy)]
struct Fan {
    /// Las largas: del ángulo de fuera al de dentro, y cuánto miden en cada extremo y en medio.
    angles: P2,
    long: [f32; 3],
    count: usize,
    wide: f32,
    /// Las del antebrazo: cuánto miden.
    second: P2,
    /// Cuánto sube la muñeca.
    raise: f32,
    size: f32,
}
const ANGEL: Fan = Fan { angles: [12.0, -80.0], long: [11.0, 15.0, 12.0], count: 8, wide: 3.6, second: [12.0, 8.0], raise: 0.0, size: 0.84 };

fn feather_wing(fan: Fan, long: Plume, cover: Plume, arm: Shade, moves: &Moves) -> Model {
    pair(|m, k, side| feathers(m, k, side, "Ala", blade_bone(k), fan, long, cover, arm, &moves(k)))
}

#[allow(clippy::too_many_arguments)]
fn feathers(m: &mut Model, k: f32, side: &str, tag: &str, at: V3, f: Fan, long: Plume, cover: Plume, arm: Shade, w: &Dance) {
    let plane = Plane { at, side: k };
    let name = |n: &str| format!("lex{tag}{n}{side}");
    let z = f.size;
    let scale = |p: P2| [p[0] * z, p[1] * z];
    let (el, wr, tip) = (scale([6.6, 2.6 + f.raise * 0.3]), scale([11.6, 6.8 + f.raise]), scale([15.0, 8.2 + f.raise]));
    let skin = arm.paint();

    let b = shoulder(m, k, &name("Hombro"), plane.at, w);
    plane.chain(b, &curve(&[[-0.7, -0.7], lerp([0.0, 0.0], el, 0.45), el], 3), [2.4 * z, 3.0 * z], [2.4 * z, 2.6 * z], 0.0, &skin);
    // Junto al cuerpo: cortas y colgando.
    for i in 0..4 {
        let t = i as f32 / 3.0;
        let base = lerp([0.9, -0.2], el, t * 0.92);
        long.put(&plane, b, base, -78.0 - t * 8.0, (f.second[1] * 0.72 + t * f.second[1] * 0.3) * z, f.wide * 0.95 * z, 0.1 + i as f32 * 0.07, 9.0, 40 + i);
        cover.put(&plane, b, add(base, [0.3, 0.6]), -72.0 - t * 10.0, f.second[1] * 0.46 * z, f.wide * 0.9 * z, 0.75 + i as f32 * 0.05, 11.0, 60 + i);
    }

    let b = elbow(m, k, &name("Codo"), &name("Hombro"), plane.point(el), w);
    plane.chain(b, &curve(&[el, add(lerp(el, wr, 0.5), [0.5, -0.4]), wr], 3), [3.0 * z, 3.3 * z], [2.6 * z, 2.8 * z], 0.0, &skin);
    for i in 0..6 {
        let t = i as f32 / 5.0;
        let base = lerp(lerp(el, [0.0, 0.0], 0.08), wr, t);
        long.put(&plane, b, base, -86.0 + t * 4.0, (f.second[1] + (f.second[0] - f.second[1]) * t) * z, f.wide * z, 0.0 - i as f32 * 0.06, 9.0, 20 + i);
    }
    for i in 0..5 {
        let t = i as f32 / 4.0;
        cover.put(&plane, b, add(lerp(el, wr, t), [0.0, 0.3]), -92.0 + t * 20.0, (f.second[1] * 0.5 + t * 1.6) * z, f.wide * 0.95 * z, 0.85 - i as f32 * 0.05, 11.0, 70 + i);
        cover.put(&plane, b, add(lerp(el, wr, t), [0.2, 0.9]), -80.0 + t * 24.0, (f.second[1] * 0.3 + t * 0.6) * z, f.wide * 0.8 * z, 1.25 - i as f32 * 0.04, 13.0, 80 + i);
    }

    // La mano: la muñeca redonda y las plumas largas, cada una con su hueso.
    let hand = Place { angle: 0.0, fan: 10.0, shut: 38.0, soft: 0.4, aimed: false };
    let b = piece(m, &name("Mano"), &name("Codo"), plane.point(wr), Piece { i: 0, n: f.count, k }, hand, &Dance { size: std::rc::Rc::new(|_| M::N(1.0)), twist: std::rc::Rc::new(|_| M::N(0.0)), ..w.clone() });
    plane.chain(b, &[lerp(wr, tip, -0.12), lerp(wr, tip, 0.5), tip], [3.4 * z, 2.2 * z], [3.0 * z, 1.9 * z], 0.0, &skin);
    for i in 0..5 {
        let t = i as f32 / 4.0;
        cover.put(&plane, b, lerp(wr, tip, 1.0 - t), f.angles[0] * 0.8 + (f.angles[1] - f.angles[0] * 0.8) * t, (f.long[1] * 0.42 - (t - 0.5).abs() * 1.4) * z, f.wide * 0.95 * z, 0.95 + i as f32 * 0.05, 11.0, 90 + i);
    }
    for i in 0..f.count {
        let t = i as f32 / (f.count - 1) as f32;
        let l = if t < 0.45 { f.long[0] + (f.long[1] - f.long[0]) * (t / 0.45) } else { f.long[1] + (f.long[2] - f.long[1]) * ((t - 0.45) / 0.55) };
        let base = lerp(tip, wr, t);
        let angle = f.angles[0] + (f.angles[1] - f.angles[0]) * t;
        // Plegadas no quedan del todo igual: asoma el canto de cada una.
        let to = Place { angle, fan: 34.0 * (1.0 - t), shut: (angle - f.angles[1]) * 0.86, soft: 0.85 - t * 0.5, aimed: true };
        let b = piece(m, &name(&format!("Pluma{i}")), &name("Mano"), plane.point(base), Piece { i, n: f.count, k }, to, w);
        long.put(&plane, b, base, 0.0, l * z, f.wide * z, 0.45 - i as f32 * 0.07, 8.0, i as u32);
    }
}

/// Plumas largas que cuelgan de la cintura y se quedan atrás al moverte.
fn tail(m: &mut Model, look: Plume, count: usize, long: f32, wide: f32) {
    let mid = (count - 1) as f32 / 2.0;
    for i in 0..count {
        let off = i as f32 - mid;
        let at = [off * 1.1, 13.2, 2.6];
        let b = m.bone(&format!("lexCola{i}"), "body", at);
        b.rotates(format!("10 + variable.lex_v * 34 + math.clamp(variable.lex_f, -6, 20) * 2.4 + math.sin(variable.lex_p * 0.7 + {}) * 9 + variable.lex_z * math.sin(query.life_time * 2500 + {0}) * 3", i * 50), format!("variable.lex_r2 * 0.6 + math.sin(variable.lex_b * 0.5 + {}) * 5", i * 70), format!("{:.1} + variable.lex_r2 * 0.5 + math.sin(variable.lex_b * 0.66 + {}) * 6", off * -9.0, i * 40));
        b.scales("(variable.lex_cape ?? 0) > 0 ? 0 : 1");
        let plane = Plane { at, side: 1.0 };
        look.put(&plane, b, [0.0, 0.0], -90.0, long - off.abs() * 2.0, wide, i as f32 * 0.1, 0.0, 130 + i as u32);
    }
}

// --- cristales, cuchillas y energía ---

/// Un cristal de base cuadrada, de canto, con la punta escalonada.
const GEM: &[(f32, f32, f32)] = &[(0.0, 0.1, 0.6), (0.08, 0.2, 0.84), (0.18, 0.72, 1.0), (0.7, 0.8, 0.8), (0.78, 0.87, 0.6), (0.85, 0.94, 0.4), (0.92, 1.0, 0.2)];
/// `steps`: de dónde a dónde va cada tramo y lo ancho que es.
#[allow(clippy::too_many_arguments)]
fn prism(plane: &Plane, bone: &mut Bone, at: P2, angle: f32, long: f32, wide: f32, z: f32, look: &Paint, steps: &[(f32, f32, f32)]) {
    plane.tilted(bone, at, angle, 45.0, z, |local, bone| {
        for &(from, to, w) in steps {
            let (w, a, b) = (wide * w, from * long, to * long);
            let x = if local.side > 0.0 { local.at[0] + a } else { local.at[0] - b };
            bone.cube([x, local.at[1] - w / 2.0, local.at[2] - w / 2.0], [b - a, w, w], look);
        }
    });
}
/// Caras de distinto tono, aristas claras y una franja de luz en diagonal.
fn facets(r: Ramp, from: V3, far: f32) -> Paint {
    brush(move |s| {
        let side = match s.face {
            crate::model::Face::Up => 0.3,
            crate::model::Face::South => 0.12,
            crate::model::Face::North => 0.0,
            _ => -0.14,
        };
        let long = ((s.at[0] - from[0]).abs() / far).clamp(0.0, 1.0);
        let band = ((s.at[0] - from[0]).abs() * DENSITY) as i32 - s.y;
        let shine = matches!(band.rem_euclid(17), 5 | 6 | 8);
        let tone = 0.24 + side + long * 0.26 + if s.y == 0 && s.h > 2 { 0.24 } else if s.y == s.h - 1 && s.h > 2 { -0.1 } else { 0.0 } + if shine { 0.18 } else { 0.0 };
        if tone > 0.86 || long > 0.9 { r.glow(tone.min(0.99)) } else { r.at(tone) }
    })
}

fn crystals(r: Ramp, rock: Option<Ramp>, set: &'static [(f32, f32, f32)], moves: &Moves) -> Model {
    pair(|m, k, side| {
        let w = moves(k);
        let plane = Plane { at: blade_bone(k), side: k };
        let root = format!("lexAlaHombro{side}");
        let b = shoulder(m, k, &root, plane.at, &w);
        // Un racimo de piedra o de cristal en la espalda.
        let base = rock.map_or_else(|| facets(r, plane.at, 9.0), |r| Shade::new(r).noise(0.4).paint());
        for (i, (x, y, size, turn)) in [(1.0, 0.0, 3.0, 20.0), (2.7, 1.6, 2.4, 48.0), (2.7, -1.6, 2.2, 70.0)].into_iter().enumerate() {
            let c = plane.point([x, y]);
            b.block([c[0], c[1], c[2] + i as f32 * 0.2], [size, size, size * 0.9], &base).spun(c, [18.0, 30.0 * k, turn * k]);
        }
        for (i, (angle, long, wide)) in set.iter().copied().enumerate() {
            let from = polar([2.2, 0.0], angle, 2.2);
            let last = set[set.len() - 1].0;
            let to = Place { angle, fan: 26.0 - i as f32 * 5.0, shut: (angle - last) * 0.9, soft: 0.6, aimed: true };
            let b = piece(m, &format!("lexAlaPunta{i}{side}"), &root, plane.point(from), Piece { i, n: set.len(), k }, to, &w);
            let z = (i % 2) as f32 * 0.9 - 0.4;
            if let Some(rock) = rock {
                // La piedra envuelve la base del cristal.
                let stone = Shade::new(rock).noise(0.45).seed(i as u32 + 3).paint();
                plane.tilted(b, from, 0.0, 45.0, z, |l, b| {
                    for (a, e, w) in [(0.0, 0.22, 1.14), (0.18, 0.36, 1.26), (0.32, 0.42, 1.1)] {
                        let (a, e, w) = (a * long, e * long, w * wide);
                        b.cube([if k > 0.0 { l.at[0] + a } else { l.at[0] - e }, l.at[1] - w / 2.0, l.at[2] - w / 2.0], [e - a, w, w], &stone);
                    }
                });
            }
            prism(&plane, b, from, 0.0, long, wide, z, &facets(r, plane.point(from), long), GEM);
        }
    })
}

/// Una hoja de metal: filo claro, canal oscuro y punta.
fn blade(r: Ramp, edge: Option<u32>, long: f32, wide: f32) -> impl Fn(P2, f32) -> Rgba + Send + Sync + 'static {
    move |p, time| {
        let t = p[0] / long;
        // Recta por arriba y con curva por abajo, como una guadaña.
        let (top, low) = (wide * 0.5 * (1.0 - ((t - 0.55).max(0.0) / 0.45).powi(2) * 0.9), -wide * 0.5 * (1.0 - t.powf(2.4)) * (0.72 + 0.28 * (t * 9.0).sin().abs()));
        if p[1] > top || p[1] < low || t < 0.0 {
            return CLEAR;
        }
        let (up, down) = (top - p[1], p[1] - low);
        let px = 1.0 / DENSITY;
        if let Some(e) = edge
            && down < px * 1.05
        {
            return if ((time - t) * TAU).sin() > -0.4 { lit(e) } else { mix(lit(e), [0, 0, 0, 2], 0.35) };
        }
        let tone = if up < px * 1.05 { 0.86 } else if down < px * 1.05 { 0.96 } else if (p[1] - wide * 0.12).abs() < px * 0.6 && t < 0.78 { 0.16 } else { 0.42 + ((p[0] * 0.8 + p[1]).sin() * 0.5 + 0.5).powi(4) * 0.26 };
        r.at(tone)
    }
}

/// Brazo mecánico con hojas en abanico.
fn blades(metal: Ramp, dark: Ramp, glow: u32, moves: &Moves) -> Model {
    pair(|m, k, side| {
        let w = moves(k);
        let plane = Plane { at: blade_bone(k), side: k };
        let name = |n: &str| format!("lexAla{n}{side}");
        let (steel, plate) = (Shade::new(metal).noise(0.08).paint(), Shade::new(dark).noise(0.1).paint());
        let core = brush(move |s| if s.edge() { dark.at(0.3) } else { lit(glow) });
        let (el, wr) = ([6.2, 2.4], [10.0, 6.6]);
        let b = shoulder(m, k, &name("Hombro"), plane.at, &w);
        plane.bar(b, [-0.6, -0.4], [2.6, 1.6], 3.6, 3.2, 0.0, 0.2, &plate);
        plane.bar(b, [1.8, 1.2], el, 2.0, 1.9, 0.0, 0.4, &steel);
        plane.bar(b, [2.0, 2.4], [5.0, 4.6], 0.8, 0.8, 0.5, 0.2, &plate);
        let b = elbow(m, k, &name("Codo"), &name("Hombro"), plane.point(el), &w);
        let hinge = |b: &mut Bone, at: P2, w: f32| {
            let c = plane.point(at);
            b.block(c, [w, w, 3.0], &plate).spun(c, [0.0, 0.0, 45.0]);
            b.block(c, [w * 0.55, w * 0.55, 3.4], &core);
        };
        hinge(b, el, 2.6);
        plane.bar(b, el, wr, 1.9, 1.8, 0.0, 0.2, &steel);
        plane.bar(b, add(el, [1.0, 0.4]), add(wr, [0.9, -0.8]), 0.7, 0.8, 0.4, 0.0, &plate);
        hinge(b, wr, 3.0);
        for (i, (angle, long, wide)) in [(40.0, 11.0, 3.0), (17.0, 14.0, 3.4), (-6.0, 15.5, 3.6), (-29.0, 15.0, 3.4), (-53.0, 13.5, 3.2), (-78.0, 11.5, 2.8)].into_iter().enumerate() {
            let from = polar(wr, angle, 1.6);
            let to = Place { angle, fan: 34.0, shut: angle + 84.0, soft: 0.5, aimed: true };
            let b = piece(m, &name(&format!("Hoja{i}")), &name("Codo"), plane.point(from), Piece { i, n: 6, k }, to, &w);
            let z = 0.5 - i as f32 * 0.2;
            plane.tilted(b, from, 0.0, 0.0, z, |l, b| {
                let long = (long * DENSITY).round() / DENSITY;
                l.plate(b, [0.0, -2.0], [long, 2.0], 0.0, 0.6, DENSITY, blade(metal, Some(glow), long, wide));
                // El mango que la sujeta.
                let x = if k > 0.0 { l.at[0] - 1.0 } else { l.at[0] - 2.4 };
                b.cube([x, l.at[1] - 0.8, l.at[2] - 0.7], [3.4, 1.6, 1.4], &plate);
            });
        }
    })
}

/// Una espada de Minecraft dibujada en diagonal, píxel a píxel.
const SWORD: [&str; 16] = [
    ".............ooo",
    "............owwo",
    "...........owmwo",
    "..........owmbo.",
    ".........owmbo..",
    "........owmbo...",
    ".......owmbo....",
    "..oo..owmbo.....",
    "..ogoowmbo......",
    "...oggmbo.......",
    "...oogbo........",
    "...oHogoo.......",
    "..oHo.oggo......",
    "oooho..ooo......",
    "oggo............",
    "ooo.............",
];
/// Espadas que flotan en abanico a la espalda.
fn swords(r: Ramp, guard: Ramp, shine: bool, moves: &Moves) -> Model {
    pair(|m, k, side| {
        let w = moves(k);
        let plane = Plane { at: blade_bone(k), side: k };
        let root = format!("lexAlaHombro{side}");
        shoulder(m, k, &root, plane.at, &w);
        for (i, (angle, size)) in [(50.0, 0.7), (22.0, 0.86), (-8.0, 0.74)].into_iter().enumerate() {
            let from = polar([0.4, 0.0], angle, 1.6);
            let to = Place { angle, fan: 26.0 - i as f32 * 8.0, shut: angle + 12.0, soft: 0.5, aimed: true };
            let p = Piece { i, n: 3, k };
            let name = format!("lexAlaEspada{i}{side}");
            // La espada gira sobre su centro, dentro del hueso que la lleva.
            let spin = (w.twist)(p) * -k;
            piece(m, &name, &root, plane.point(from), p, to, &Dance { twist: std::rc::Rc::new(|_| M::N(0.0)), ..w.clone() });
            let middle = [from[0] + 16.0 * size * 0.5_f32.sqrt(), from[1]];
            let b = m.bone(&format!("{name}Giro"), &name, plane.point(middle)).rotates("", "", spin);
            // El dibujo va en diagonal: se gira para que la hoja apunte hacia fuera.
            plane.tilted(b, from, -45.0, 0.0, i as f32 * 0.3 - 0.6, |l, b| {
                let side = 16.0 * size;
                l.plate(b, [0.0, 0.0], [side, side], 0.0, 1.0, 1.0 / size, move |p, time| {
                    let (x, y) = ((p[0] / size) as usize, 15 - ((p[1] / size) as usize).min(15));
                    let sheen = shine && ((x as f32 - y as f32) / 16.0 * 0.5 + time).rem_euclid(1.0) < 0.1;
                    match SWORD[y].as_bytes()[x.min(15)] {
                        b'o' => if x < 6 && y > 10 { guard.at(0.05) } else { r.at(0.05) },
                        b'w' => if sheen { lit(0xFFFFFF) } else { r.at(0.9) },
                        b'm' => if sheen { lit(0xFFFFFF) } else { r.at(0.66) },
                        b'b' => r.at(0.4),
                        b'g' => r.at(0.46),
                        b'H' => guard.at(0.75),
                        b'h' => guard.at(0.4),
                        _ => CLEAR,
                    }
                });
            });
        }
    })
}

/// Rayos que cambian de forma varias veces por segundo.
fn bolts(core: u32, glow: u32, dark: u32, size: f32, moves: &Moves) -> Model {
    pair(|m, k, side| {
        let w = moves(k);
        let plane = Plane { at: blade_bone(k), side: k };
        let root = format!("lexAlaHombro{side}");
        shoulder(m, k, &root, plane.at, &w);
        for shape in 0..3u32 {
            let b = m.bone(&format!("lexAlaRayo{shape}{side}"), &root, plane.at);
            let grown = (w.size)(Piece { i: shape as usize, n: 3, k });
            b.scales(format!("math.floor(math.mod(query.life_time * 9 + {}, 3)) == {shape} ? {grown} : 0.001", if k > 0.0 { 0 } else { 1 }));
            for (i, (angle, long)) in [(44.0, 13.0), (22.0, 18.0), (0.0, 19.0), (-25.0, 16.0), (-52.0, 12.0)].into_iter().enumerate() {
                let (n, long, thin) = (7, long * size, size.sqrt());
                let mut line = vec![[0.0, 0.0]];
                for j in 1..=n {
                    let t = j as f32 / n as f32;
                    let off = (chance(j, i as i32, 50 + shape) - 0.5) * 4.4 * size * (1.0 - t * 0.4) * if j % 2 == 0 { 1.0 } else { -1.0 };
                    line.push(add(polar([0.0, 0.0], angle - t * 14.0, long * t), polar([0.0, 0.0], angle + 90.0, off.abs() * if j % 2 == 0 { 0.7 } else { -0.7 })));
                }
                let from = line[3];
                let branch = vec![from, add(from, polar([0.0, 0.0], angle - 50.0, 2.6 * size)), add(from, polar([0.0, 0.0], angle - 26.0, 5.6 * size))];
                let low = line.iter().chain(&branch).fold([99.0f32; 2], |a, p| [a[0].min(p[0]), a[1].min(p[1])]).map(|v| (v - 1.5).floor());
                let high = line.iter().chain(&branch).fold([-99.0f32; 2], |a, p| [a[0].max(p[0]), a[1].max(p[1])]).map(|v| (v + 1.5).ceil());
                plane.layers(b, low, high, (i as f32 * 0.3 - 0.6) * size, 0.5 * thin, move |p, _| {
                    let ((d, t), (e, u)) = (near(&line, p), near(&branch, p));
                    let (w, x) = (1.25 * thin * (1.0 - t * 0.72), 0.62 * thin * (1.0 - u * 0.7));
                    let a = (d / w).min(e / x);
                    if a < 0.42 { lit(core) } else if a < 0.78 { lit(glow) } else if a < 1.05 { lit(dark) } else { CLEAR }
                });
            }
        }
        // Un núcleo en la espalda.
        let ball = brush(move |s| if s.edge() { lit(glow) } else { lit(core) });
        let b = m.bone(&format!("lexAlaNucleo{side}"), &root, plane.at);
        b.rotates("query.life_time * 210", "query.life_time * 170", "");
        b.block(plane.at, [2.4 * size.sqrt(); 3], &ball);
    })
}

/// Paneles por los que cae código.
fn code(r: Ramp, moves: &Moves) -> Model {
    pair(|m, k, side| {
        let w = moves(k);
        let plane = Plane { at: blade_bone(k), side: k };
        let name = |n: &str| format!("lexAla{n}{side}");
        let rim = brush(move |s| if s.h > 3 && s.y == s.h / 2 { r.glow(0.72) } else { COAL.at(if s.y == 0 { 0.7 } else { 0.36 }) });
        let (el, wr) = ([6.2, 2.6], [10.6, 7.0]);
        let b = shoulder(m, k, &name("Hombro"), plane.at, &w);
        plane.bar(b, [-0.8, -0.6], el, 1.8, 1.8, 0.0, 0.3, &rim);
        let b = elbow(m, k, &name("Codo"), &name("Hombro"), plane.point(el), &w);
        plane.bar(b, el, wr, 1.7, 1.7, 0.0, 0.4, &rim);
        for (i, (at, angle, long, wide)) in [(1.0, 20.0, 11.0, 3.4), (1.0, -2.0, 14.0, 3.8), (0.92, -24.0, 15.5, 4.0), (0.8, -46.0, 15.5, 4.0), (0.6, -66.0, 14.0, 4.0), (0.3, -82.0, 12.0, 3.8)].into_iter().enumerate() {
            let from = lerp(el, wr, at);
            let to = Place { angle, fan: 40.0 - i as f32 * 7.0, shut: angle + 82.0, soft: 0.9 - i as f32 * 0.13, aimed: true };
            let b = piece(m, &name(&format!("Panel{i}")), &name("Codo"), plane.point(from), Piece { i, n: 6, k }, to, &w);
            plane.tilted(b, from, 0.0, 6.0, 0.6 - i as f32 * 0.22, |l, b| {
                l.plate(b, [0.6, -2.0], [long, 2.0], 0.0, 0.4, DENSITY, move |p, time| {
                    let half = wide / 2.0;
                    // Corte en diagonal en la punta.
                    if p[1].abs() > half || p[0] > long - (half - p[1]) * 1.1 {
                        return CLEAR;
                    }
                    let px = 1.0 / DENSITY;
                    if half - p[1].abs() < px * 1.05 || long - (half - p[1]) * 1.1 - p[0] < px * 1.3 {
                        return r.glow(0.62);
                    }
                    // Columnas de signos de 3×4 píxeles que bajan hacia la punta.
                    let (x, y) = ((p[0] * DENSITY) as i32, ((p[1] + half) * DENSITY) as i32);
                    let column = y / 4;
                    let speed = 1 + (chance(column, i as i32, 3) * 2.0) as i32;
                    let fall = (time * speed as f32 + chance(column, i as i32, 4)).fract() * 16.0;
                    let row = x / 4;
                    let behind = (fall - row as f32).rem_euclid(16.0);
                    let on = y % 4 != 3 && x % 4 != 3 && chance(x + column * 31, y + row * 17, 6) > 0.42;
                    if on && behind < 9.0 { r.glow(0.99 - behind * 0.1) } else { r.at(0.02) }
                });
            });
        }
    })
}

// --- las que hay ---

const FOREST: Hide = Hide { bone: Ramp([0x123A1C, 0x1F5A27, 0x2F7F32, 0x4DA83C, 0x86CF4B, 0xC9F072]), skin: Ramp([0x0B2014, 0x10301C, 0x174326, 0x1F5830, 0x2A6E3B, 0x3B8A4A]), claw: Ramp([0x6E8F2F, 0x93B83C, 0xB7DB55, 0xD5F07A, 0xEBFCA8, 0xFAFFDC]), look: Skin::Folds, thick: 1.0 };
const ENDER: Hide = Hide { bone: Ramp([0x08070C, 0x121018, 0x1D1A26, 0x2C2838, 0x443E56, 0x6A6284]), skin: Ramp([0x0B0713, 0x130C20, 0x1D1230, 0x2A1A45, 0x3A2560, 0x51357F]), claw: Ramp([0x5B2A86, 0x7B3BB5, 0x9C52DD, 0xBE77F5, 0xDDA8FF, 0xF7E6FF]), look: Skin::Veins(0xC45CFF), thick: 1.0 };
const CRIMSON: Hide = Hide { bone: Ramp([0x2A070B, 0x4B0D13, 0x74161B, 0xA32524, 0xD24A35, 0xF58A58]), skin: Ramp([0x1C0507, 0x33090C, 0x500F12, 0x6E181A, 0x8E2423, 0xB43A30]), claw: Ramp([0x5B5140, 0x877A60, 0xB0A283, 0xD2C6A6, 0xEAE1C8, 0xFFFBEE]), look: Skin::Folds, thick: 1.0 };
const LAVA: Hide = Hide { bone: Ramp([0x0E0A0B, 0x1C1416, 0x2D2022, 0x443033, 0x634548, 0x8C6462]), skin: Ramp([0x140B0A, 0x20110E, 0x311A14, 0x45251A, 0x5C3222, 0x78422B]), claw: Ramp([0xA8240A, 0xE84E10, 0xFF8A1F, 0xFFB03B, 0xFFD676, 0xFFF3B0]), look: Skin::Veins(0xFF8A1F), thick: 1.08 };
const FROST: Hide = Hide { bone: Ramp([0x1B4E86, 0x2F78B8, 0x55A6DE, 0x8CD0F5, 0xC2ECFF, 0xF7FFFF]), skin: Ramp([0x123A6B, 0x1C5590, 0x2C75B4, 0x4797D2, 0x73BDEC, 0xA8E0FC]), claw: Ramp([0x7CC6F4, 0xA5DDFA, 0xC8EEFF, 0xE2F8FF, 0xF4FDFF, 0xFFFFFF]), look: Skin::Folds, thick: 1.0 };
const STELLAR: Hide = Hide { bone: Ramp([0x0B0B2A, 0x17174A, 0x282A72, 0x4247A3, 0x6F78D6, 0xB2BEFF]), skin: Ramp([0x070720, 0x130F3E, 0x2A1766, 0x55248F, 0x9A3FB4, 0xF07FD0]), claw: Ramp([0x5C63C9, 0x838CEB, 0xA9B4FF, 0xCBD5FF, 0xE6ECFF, 0xFFFFFF]), look: Skin::Stars, thick: 1.0 };
const DEVIL: Hide = Hide { bone: Ramp([0x0D0507, 0x1C0A0D, 0x301216, 0x4A1B20, 0x6D2A2D, 0x99433F]), skin: Ramp([0x24060A, 0x4A0A10, 0x7D1118, 0xB01C20, 0xDC352C, 0xFF6B45]), claw: Ramp([0x3A3130, 0x5E5150, 0x857673, 0xAC9C97, 0xD2C5BF, 0xF6EEEA]), look: Skin::Torn(1.0), thick: 0.82 };
const VAMPIRE: Hide = Hide { bone: Ramp([0x060608, 0x0E0E12, 0x18181F, 0x26262F, 0x3B3B47, 0x5C5C6B]), skin: Ramp([0x0A080C, 0x141017, 0x201923, 0x2E2431, 0x413341, 0x5B4857]), claw: Ramp([0x5E5E6A, 0x80808C, 0xA3A3AE, 0xC4C4CD, 0xE0E0E6, 0xFFFFFF]), look: Skin::Torn(0.45), thick: 0.8 };
const REAPER: Hide = Hide { bone: BONE, skin: Ramp([0x141210, 0x211D19, 0x302A24, 0x40382F, 0x53493D, 0x6B5F50]), claw: Ramp([0x3A3329, 0x5B5140, 0x877A60, 0xB0A283, 0xD2C6A6, 0xEAE1C8]), look: Skin::Rags, thick: 0.72 };

const FALLEN: Plume = Plume { body: Ramp([0x070709, 0x101014, 0x1B1B22, 0x292932, 0x3D3D49, 0x5F5F6F]), tip: Ramp([0x3A060B, 0x650B12, 0x961720, 0xC62A2E, 0xEE5147, 0xFF9A83]), turn: 0.7, lit: 2.0, base: 0.52, rag: 0.8, flame: 0.0, rainbow: false, sharp: false, bars: 0.0 };
const RAVEN: Plume = Plume { body: Ramp([0x05070C, 0x0B0F18, 0x131A29, 0x1D2840, 0x2D3E62, 0x4C689B]), tip: Ramp([0x04060A, 0x090D15, 0x101622, 0x182236, 0x263552, 0x3E557F]), turn: 0.55, lit: 2.0, base: 0.46, rag: 0.7, flame: 0.0, rainbow: false, sharp: true, bars: 0.0 };
const DEATH: Plume = Plume { body: Ramp([0x060707, 0x0E1010, 0x1A1E1D, 0x2B312F, 0x47514D, 0x7C8B84]), tip: Ramp([0x040505, 0x0A0C0B, 0x131615, 0x212624, 0x39423F, 0x6A7872]), turn: 0.5, lit: 2.0, base: 0.44, rag: 1.6, flame: 0.0, rainbow: false, sharp: true, bars: 0.0 };
const PHOENIX: Plume = Plume { body: Ramp([0x5A0F06, 0x8E1A08, 0xC42F0B, 0xEB5714, 0xFF8A2A, 0xFFBE5C]), tip: Ramp([0xE84E10, 0xFF7A1A, 0xFFA02E, 0xFFC247, 0xFFE07D, 0xFFF8D0]), turn: 0.56, lit: 0.34, base: 0.52, rag: 0.4, flame: 1.0, rainbow: false, sharp: true, bars: 0.0 };
const EAGLE: Plume = Plume { body: Ramp([0x24140B, 0x3A2212, 0x57351C, 0x774C2A, 0x9C6B3E, 0xC59660]), tip: Ramp([0x160D08, 0x24160D, 0x362214, 0x4B311E, 0x664730, 0x8A6749]), turn: 0.68, lit: 2.0, base: 0.52, rag: 0.6, flame: 0.0, rainbow: false, sharp: false, bars: 0.0 };
const GOLDEN: Plume = Plume { body: GOLD, tip: Ramp([0xA8641B, 0xD9962B, 0xF5C447, 0xFFDD72, 0xFFEFA8, 0xFFFFE8]), turn: 0.6, lit: 0.82, base: 0.56, rag: 0.4, flame: 0.0, rainbow: false, sharp: false, bars: 0.0 };
const PRISM: Plume = Plume { rainbow: true, base: 0.55, ..WHITE_PLUME };
const STORM: Plume = Plume { body: Ramp([0x06142E, 0x0A2350, 0x10387E, 0x1A56B4, 0x3384E6, 0x7FC2FF]), tip: Ramp([0x1C6FE0, 0x2E97FF, 0x58B9FF, 0x8FD6FF, 0xC3ECFF, 0xFFFFFF]), turn: 0.6, lit: 0.55, base: 0.5, rag: 0.9, flame: 0.0, rainbow: false, sharp: true, bars: 0.0 };

/// Tres pares: el de arriba y el de abajo, más pequeños.
fn seraph() -> Model {
    let arm = Shade::new(GOLD).base(0.55).noise(0.12);
    pair(|m, k, side| {
        feathers(m, k, side, "Arriba", [k * 3.6, 22.2, 3.8], Fan { angles: [48.0, -14.0], long: [8.5, 11.5, 8.0], count: 6, wide: 3.4, second: [6.0, 4.0], raise: 2.4, size: 0.66 }, WHITE_PLUME, GOLDEN, arm, &dance::seraph(0)(k));
        feathers(m, k, side, "Ala", [k * 3.9, 20.2, 3.1], Fan { angles: [2.0, -64.0], long: [11.5, 15.0, 12.0], size: 0.8, ..ANGEL }, WHITE_PLUME, WHITE_PLUME, arm, &dance::seraph(1)(k));
        feathers(m, k, side, "Abajo", [k * 4.2, 17.4, 2.9], Fan { angles: [-34.0, -92.0], long: [11.0, 14.0, 11.0], count: 6, wide: 3.4, second: [8.0, 6.0], raise: -9.0, size: 0.68 }, WHITE_PLUME, GOLDEN, arm, &dance::seraph(2)(k));
    })
}

pub struct Wing {
    pub id: &'static str,
    pub name: &'static str,
    pub model: fn() -> Model,
    pub frames: usize,
    pub fps: f32,
}

macro_rules! wing {
    ($id:literal, $name:literal, $frames:literal, $make:expr) => {
        Wing { id: $id, name: $name, model: || $make, frames: $frames, fps: if $frames > 12 { 14.0 } else { 9.0 } }
    };
}

pub static ALL: [Wing; 39] = [
    wing!("wings-dragon", "Dragón esmeralda", 1, membrane_wing(&DRAGON, FOREST, &dance::emerald)),
    wing!("wings-ender", "Dragón del End", 8, membrane_wing(&DRAGON, ENDER, &dance::ender)),
    wing!("wings-crimson", "Dragón carmesí", 1, membrane_wing(&DRAGON, CRIMSON, &dance::crimson)),
    wing!("wings-magma", "Dragón de lava", 8, membrane_wing(&DRAGON, LAVA, &dance::lava)),
    wing!("wings-frost", "Dragón de hielo", 1, membrane_wing(&DRAGON, FROST, &dance::frost)),
    wing!("wings-end", "Dragón estelar", 8, membrane_wing(&DRAGON, STELLAR, &dance::stellar)),
    wing!("wings-demon", "Demonio", 1, membrane_wing(&DEMON, DEVIL, &dance::demon)),
    wing!("wings-vampire", "Vampiro", 1, membrane_wing(&DEMON, VAMPIRE, &dance::vampire)),
    wing!("wings-bone", "Huesos", 1, membrane_wing(&DEMON, REAPER, &dance::bones)),
    wing!("wings-angel", "Ángel", 1, feather_wing(ANGEL, WHITE_PLUME, WHITE_PLUME, Shade::new(WHITE).base(0.62).noise(0.3), &dance::angel)),
    wing!("wings-seraph", "Serafín", 1, seraph()),
    wing!("wings-gold", "Arcángel dorado", 6, feather_wing(ANGEL, GOLDEN, WHITE_PLUME, Shade::new(GOLD).base(0.6), &dance::gold)),
    wing!("wings-fallen", "Ángel caído", 1, feather_wing(ANGEL, FALLEN, FALLEN, Shade::new(COAL).base(0.45), &dance::fallen)),
    wing!("wings-raven", "Cuervo", 1, feather_wing(Fan { angles: [20.0, -82.0], long: [12.0, 15.5, 12.0], count: 9, wide: 3.0, ..ANGEL }, RAVEN, RAVEN, Shade::new(RAVEN.body).base(0.5), &dance::raven)),
    wing!("wings-death", "Muerte", 1, feather_wing(Fan { angles: [-46.0, -98.0], long: [21.0, 25.0, 20.0], count: 7, wide: 3.2, second: [17.0, 10.0], raise: 1.8, size: 0.8 }, DEATH, DEATH, Shade::new(COAL).base(0.32), &dance::death)),
    wing!("wings-phoenix", "Fénix", 8, {
        let mut m = feather_wing(Fan { angles: [32.0, -76.0], long: [13.0, 15.5, 11.5], count: 9, wide: 3.6, ..ANGEL }, PHOENIX, PHOENIX, Shade::new(FIRE).base(0.42), &dance::phoenix);
        tail(&mut m, PHOENIX, 3, 15.0, 3.2);
        m
    }),
    wing!("wings-eagle", "Águila", 1, feather_wing(Fan { angles: [16.0, -80.0], long: [12.0, 15.5, 12.0], ..ANGEL }, EAGLE, EAGLE, Shade::new(EAGLE.body).base(0.55), &dance::eagle)),
    wing!("wings-storm", "Tormenta", 8, feather_wing(Fan { angles: [26.0, -78.0], long: [12.5, 15.5, 11.5], count: 9, wide: 2.9, ..ANGEL }, STORM, STORM, Shade::new(STORM.body).base(0.5), &dance::storm)),
    wing!("wings-rgb", "Arcoíris RGB", 16, feather_wing(ANGEL, PRISM, PRISM, Shade::new(Ramp([0x8E3BE8, 0xB04DF0, 0xD062F2, 0xE97CEB, 0xF7A0EE, 0xFFD0F7])).base(0.6), &dance::rgb)),
    wing!("wings-amethyst", "Amatista", 1, crystals(Ramp([0x3B1566, 0x5D2596, 0x8240C8, 0xAA67EC, 0xD39CFF, 0xF8E6FF]), None, &[(52.0, 10.0, 2.8), (29.0, 14.0, 3.5), (6.0, 15.0, 3.5), (-17.0, 13.0, 3.1), (-41.0, 10.0, 2.7), (-66.0, 8.0, 2.3)], &dance::amethyst)),
    wing!("wings-earth", "Tierra viva", 1, crystals(Ramp([0x0B5E3A, 0x12905A, 0x22C27C, 0x5CE8A2, 0xA6FBCB, 0xEFFFF6]), Some(Ramp([0x2B2E34, 0x3D4148, 0x52575F, 0x6A7079, 0x888F98, 0xAEB4BB])), &[(48.0, 11.5, 3.0), (22.0, 15.0, 3.6), (-4.0, 15.0, 3.5), (-31.0, 12.0, 3.0), (-60.0, 9.0, 2.6)], &dance::earth)),
    wing!("wings-blades", "Cuchillas", 8, blades(STEEL, COAL, 0xFF3B30, &dance::knives)),
    wing!("wings-swords", "Espadas de diamante", 12, swords(Ramp([0x0B3B3A, 0x1A7F7C, 0x2CC5BE, 0x4AEDD9, 0xA1FBE8, 0xFFFFFF]), WOOD, true, &dance::swords)),
    wing!("wings-bolt", "Rayo", 1, bolts(0xFFFFFF, 0x6FD3FF, 0x2B7BFF, 1.0, &dance::bolt)),
    wing!("wings-matrix", "Matrix", 16, code(Ramp([0x041008, 0x0A3A1A, 0x12702F, 0x1FB34A, 0x4BEE76, 0xE2FFE6]), &dance::matrix)),
    // Las pequeñas.
    wing!("wings-mini-dragon", "Mini dragón negro", 1, small::coal()),
    wing!("wings-mini-ember", "Mini dragón de brasas", 8, small::ember()),
    wing!("wings-mini-frost", "Mini dragón de hielo", 1, small::rime()),
    wing!("wings-mini-venom", "Mini dragón de veneno", 8, small::venom()),
    wing!("wings-mini-demon", "Mini demonio", 1, small::imp()),
    wing!("wings-mini-bat", "Mini murciélago", 1, small::bat()),
    wing!("wings-mini-bone", "Mini huesos", 1, small::ribs()),
    wing!("wings-mini-raven", "Mini cuervo", 1, small::crow()),
    wing!("wings-mini-hawk", "Mini halcón", 1, small::hawk()),
    wing!("wings-mini-soul", "Mini fuego azul", 8, small::soul()),
    wing!("wings-mini-shards", "Mini esquirlas", 1, small::shards()),
    wing!("wings-mini-kunai", "Mini kunáis", 12, small::kunais()),
    wing!("wings-mini-spark", "Mini chispa", 1, small::spark()),
    wing!("wings-mini-neon", "Mini neón RGB", 16, small::neon()),
];
