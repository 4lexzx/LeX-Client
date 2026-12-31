//! Piezas con las que se montan las mascotas: el esqueleto, bloques con las
//! aristas marcadas, barras en cualquier dirección, ojos que se cierran, alas
//! que ondulan de una pieza, fuego y telas rotas.

use std::sync::Arc;

use crate::craft::{P2, Plane, curve, inside, lerp, near, polar, sag};
use crate::model::{Bone, Face, Model, Paint, Rgba, Spot, V3};
use crate::paint::{CLEAR, Ramp, brush, chance, cloud, lit, rgb, skin as wrap};
use crate::pets::rig::*;
use crate::wings::{Hide, skin};

/// Un valor del esqueleto, como fórmula.
pub fn q(i: usize) -> String {
    format!("variable.lex_q{i}")
}
/// El mismo, multiplicado.
pub fn qx(i: usize, by: f32) -> String {
    if by == 1.0 { q(i) } else { format!("variable.lex_q{i} * {by:.3}") }
}
fn minus(k: f32, i: usize) -> String {
    if k > 0.0 { format!("variable.lex_q{i} * -1") } else { q(i) }
}

// --- piezas ---

/// Entre dos sitios cualesquiera: `wide` a lo ancho y `deep` de fondo.
pub fn bar(bone: &mut Bone, a: V3, b: V3, wide: f32, deep: f32, more: f32, paint: &Paint) {
    let d: V3 = std::array::from_fn(|i| b[i] - a[i]);
    let long = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-3);
    let (tilt, lean) = ((-d[2] / long).clamp(-1.0, 1.0).asin().to_degrees(), d[0].atan2(d[1]).to_degrees());
    bone.cube([a[0] - wide / 2.0, a[1] - more, a[2] - deep / 2.0], [wide, long + more * 2.0, deep], paint).spun(a, [tilt, 0.0, lean]);
}
/// Barras seguidas, cada vez más finas.
pub fn chain(bone: &mut Bone, points: &[V3], wide: P2, deep: P2, paint: &Paint) {
    let n = points.len() - 1;
    for i in 0..n {
        let t = if n > 1 { i as f32 / (n - 1) as f32 } else { 0.0 };
        let w = wide[0] + (wide[1] - wide[0]) * t;
        bar(bone, points[i], points[i + 1], w, deep[0] + (deep[1] - deep[0]) * t, w * 0.16, paint);
    }
}
/// En espejo.
pub fn flip(p: V3, k: f32) -> V3 {
    [p[0] * k, p[1], p[2]]
}
pub fn flips(points: &[V3], k: f32) -> Vec<V3> {
    points.iter().map(|p| flip(*p, k)).collect()
}
/// Una púa en rombo, medio hundida en el lomo.
pub fn spike(bone: &mut Bone, at: V3, size: f32, wide: f32, paint: &Paint) {
    bone.block(at, [wide, size, size], paint).spun(at, [45.0, 0.0, 0.0]);
}
/// Un bloque girado sobre su centro.
pub fn tilted(bone: &mut Bone, at: V3, size: V3, turn: V3, paint: &Paint) {
    bone.block(at, size, paint).spun(at, turn);
}
/// Un bloque a cada lado, girado en espejo.
pub fn pair(bone: &mut Bone, at: V3, size: V3, turn: V3, paint: &Paint) {
    for k in [1.0, -1.0] {
        tilted(bone, flip(at, k), size, [turn[0], turn[1] * k, turn[2] * k], paint);
    }
}

// --- el esqueleto ---

/// A qué altura quedan tus ojos, en unidades del modelo. Medido en el juego.
pub const EYES: f32 = 27.52;

/// La raíz: el sitio, el giro y el tamaño los pone el cliente.
///
/// Con tus ojos el juego te dibuja pegado a la vista, y la mascota iría con ella: los tres
/// primeros deshacen hacia dónde miras para que siga en su sitio. Desde fuera no hacen nada.
pub fn root(m: &mut Model, scale: f32) {
    let eyes = [0.0, EYES, 0.0];
    let lens = || "1 - variable.lex_ns".to_string();
    m.bone("lexVista", "", eyes).motion.scale = [lens(), lens(), "1".into()];
    m.bone("lexVistaAlto", "lexVista", eyes).rotates("variable.lex_na", "", "");
    m.bone("lexVistaLado", "lexVistaAlto", eyes).rotates("", "variable.lex_nb", "").moves("", "variable.lex_ny", "");
    let size = if scale == 1.0 { q(SIZE) } else { format!("{} * {scale:.3}", q(SIZE)) };
    m.bone("lexPet", "lexVistaLado", [0.0; 3]).moves(q(X), q(Y), q(Z)).rotates("", q(YAW), "").scales(size);
}
/// Mete un hueso justo por encima de la raíz.
pub fn above_root<'a>(m: &'a mut Model, name: &str, pivot: V3) -> &'a mut Bone {
    let at = m.bones.iter().position(|b| b.name == "lexPet").expect("aún no hay raíz");
    m.bones[at].parent = name.into();
    m.bone(name, "lexVistaLado", pivot);
    let last = m.bones.len() - 1;
    m.bones[at..=last].rotate_right(1);
    &mut m.bones[at]
}

pub const LEGS: [(&str, f32); 4] = [("DI", 1.0), ("DD", -1.0), ("TI", 1.0), ("TD", -1.0)];

/// Un punto del plano de simetría: hacia delante y altura.
pub fn mid([ahead, up]: P2) -> V3 {
    [0.0, up, -ahead]
}

/// Cuerpo, lomo, cuello de tres trozos, cabeza, boca, las patas que tenga y la
/// cola de ocho. Las patas se dibujan rectas hacia abajo desde la cadera.
pub fn skeleton(b: &Beast) -> Model {
    let mut m = Model::new();
    root(&mut m, b.size);
    m.bone("petCuerpo", "lexPet", mid(b.core)).moves("", q(BODY_Y), "").rotates(q(BODY_P), q(BODY_W), q(BODY_R));
    m.bone("petLomo", "petCuerpo", mid(b.waist)).rotates(q(REAR_P), q(REAR_W), "");
    head_bones(&mut m, b, "petCuerpo");
    leg_bones(&mut m, b, "petCuerpo", "petLomo");
    if b.link > 0.0 {
        tail_bones(&mut m, b, "petLomo");
    }
    m
}
pub fn head_bones(m: &mut Model, b: &Beast, parent: &str) {
    for i in 0..3 {
        let up = if i == 0 { parent.to_string() } else { format!("petCuello{}", i - 1) };
        m.bone(&format!("petCuello{i}"), &up, mid(b.neck[i])).rotates(q(NECK + i * 2), q(NECK + i * 2 + 1), "");
    }
    m.bone("petCabeza", "petCuello2", mid(b.neck[3])).rotates(q(HEAD_P), q(HEAD_W), q(HEAD_R));
    m.bone("petBoca", "petCabeza", mid(b.jaw)).rotates(q(JAW), "", "");
}
pub fn leg_bones(m: &mut Model, b: &Beast, front: &str, hind: &str) {
    for (i, (name, k)) in LEGS.into_iter().enumerate() {
        let back = i > 1;
        let (hip, [upper, lower], parent) = if back { (b.hind, b.back, hind) } else { (b.front, b.fore, front) };
        if upper <= 0.0 {
            continue;
        }
        let (x, z, v) = (b.wide[usize::from(back)] * k, -hip[0], LEG + i * 4);
        let heel = hip[1] - upper - lower;
        let toes = if back && b.meta > 0.0 { [x, heel - b.meta, z] } else { [x, heel - b.ankle * 0.7, z - b.ankle] };
        m.bone(&format!("petMuslo{name}"), parent, [x, hip[1], z]).rotates(q(v), "", "");
        m.bone(&format!("petPata{name}"), &format!("petMuslo{name}"), [x, hip[1] - upper, z]).rotates(q(v + 1), "", "");
        m.bone(&format!("petPie{name}"), &format!("petPata{name}"), [x, heel, z]).rotates(q(v + 2), "", "");
        m.bone(&format!("petDedos{name}"), &format!("petPie{name}"), toes).rotates(q(v + 3), "", "");
    }
}
pub fn tail_bones(m: &mut Model, b: &Beast, parent: &str) {
    for i in 0..LINKS {
        let up = if i == 0 { parent.to_string() } else { format!("petCola{}", i - 1) };
        m.bone(&format!("petCola{i}"), &up, link(b, i as f32)).rotates(q(TAIL + i * 2), q(TAIL + i * 2 + 1), "");
    }
}
/// Dónde cae un punto de la cola, contando en trozos.
pub fn link(b: &Beast, i: f32) -> V3 {
    [0.0, b.tail[1], -b.tail[0] + b.link * i]
}
/// Lo que cuelga: trozos hacia abajo. Devuelve los nombres.
pub fn hanging(m: &mut Model, name: &str, parent: &str, at: V3, link: f32, n: usize, by: f32) -> Vec<String> {
    (0..n)
        .map(|i| {
            let (up, me) = (if i == 0 { parent.to_string() } else { format!("{name}{}", i - 1) }, format!("{name}{i}"));
            m.bone(&me, &up, [at[0], at[1] - link * i as f32, at[2]]).rotates(qx(TAIL + i * 2, by), "", qx(TAIL + i * 2 + 1, -by));
            me
        })
        .collect()
}

/// Un hueso ya creado.
pub fn of<'a>(m: &'a mut Model, name: &str) -> &'a mut Bone {
    let i = m.bones.iter().position(|b| b.name == name).unwrap_or_else(|| panic!("falta el hueso {name}"));
    &mut m.bones[i]
}
/// Dónde gira.
pub fn joint(m: &Model, name: &str) -> V3 {
    m.bones.iter().find(|b| b.name == name).unwrap_or_else(|| panic!("falta el hueso {name}")).pivot
}

/// Otra cabeza más, a un lado: mira un poco a su aire. `tag` distingue sus huesos
/// y `apart` es lo que se separa del cuello del medio.
pub fn extra_head(m: &mut Model, tag: &str, aside: f32, apart: V3, b: &Beast) {
    let k = aside.signum();
    // Lo que aúlla de más, o de menos, que la del centro.
    let howl = format!("({} - {})", q(STAR + if k > 0.0 { 1 } else { 2 }), q(STAR));
    for i in 0..3 {
        let up = if i == 0 { "petCuerpo".to_string() } else { format!("petCuello{}{tag}", i - 1) };
        m.bone(&format!("petCuello{i}{tag}"), &up, mid(b.neck[i])).turn([0.0, if i < 2 { -aside * 0.5 } else { 0.0 }, 0.0]).rotates(
            format!("{} + math.sin(query.life_time * {} + {:.0}) * 3 - {howl} * 9", q(NECK + i * 2), 97 - i * 11, k * 70.0 - i as f32 * 50.0),
            format!("{} * 0.5 + math.sin(query.life_time * {} + {:.0}) * 4", q(NECK + i * 2 + 1), 61 + i * 9, k * 40.0 - i as f32 * 50.0),
            "",
        );
        if i == 0 {
            of(m, &format!("petCuello0{tag}")).moves(format!("{:.2}", apart[0]), format!("{:.2}", apart[1]), format!("{:.2}", apart[2]));
        }
    }
    m.bone(&format!("petCabeza{tag}"), &format!("petCuello2{tag}"), mid(b.neck[3])).turn([0.0, aside * 0.35, 0.0]).rotates(
        format!("{} + math.sin(query.life_time * 83 + {:.0}) * 5 - {howl} * 15", q(HEAD_P), k * 110.0),
        format!("{} * 0.5 + math.sin(query.life_time * 47 + {:.0}) * 13", q(HEAD_W), k * 25.0),
        format!("{} + math.sin(query.life_time * 71 + {:.0}) * 6", q(HEAD_R), k * 45.0),
    );
    m.bone(&format!("petBoca{tag}"), &format!("petCabeza{tag}"), mid(b.jaw)).rotates(format!("{} * 0.9 + 4 + math.sin(query.life_time * 130 + {:.0}) * 4 + {howl} * 24", q(JAW), k * 60.0), "", "");
}

/// Orejas que se mueven: devuelve el nombre del hueso.
pub fn ear(m: &mut Model, tag: &str, k: f32, at: V3) -> String {
    let (name, i) = if k > 0.0 { (format!("petOreja{tag}I"), 0) } else { (format!("petOreja{tag}D"), 1) };
    m.bone(&name, &format!("petCabeza{tag}"), at).rotates(q(EAR + i), "", "");
    name
}

// --- alas ---

/// El hombro, y dentro un plano donde se dibuja: `x` hacia fuera e `y` hacia
/// delante si va tumbada, o hacia arriba si va de pie. Devuelve sus nombres.
pub fn shoulder(m: &mut Model, k: f32, parent: &str, at: V3, lying: bool) -> [String; 2] {
    let side = if k > 0.0 { "I" } else { "D" };
    let (arm, plane) = (format!("petAla{side}"), format!("petAlaPlano{side}"));
    let b = m.bone(&arm, parent, at);
    if lying {
        b.rotates(q(WING + 2), minus(k, WING + 1), format!("{} + {}", minus(k, WING), q(WING + 7)));
        m.bone(&plane, &arm, at).turn([90.0, 0.0, 0.0]);
    } else {
        // De pie, «subir» es echarla hacia atrás, y «hacia atrás» es bajarla.
        b.rotates("", minus(k, WING), format!("{} + {}", qx(WING + 1, k), q(WING + 7)));
        m.bone(&plane, &arm, at);
    }
    [arm, plane]
}

/// Un hueso del ala: por dónde va, grueso al empezar y al acabar, y a qué
/// distancia del plano.
pub struct Rib {
    pub line: Vec<P2>,
    pub thick: P2,
    pub z: f32,
    pub paint: Paint,
}
/// Un ala dibujada entera y partida en tiras que se doblan una tras otra: la ola
/// corre del hombro a la punta. `cuts` son los dobleces, hacia fuera.
#[allow(clippy::too_many_arguments)]
pub fn sail(m: &mut Model, k: f32, parent: &str, at: V3, lying: bool, cuts: &[f32], [low, high]: [P2; 2], ribs: &[Rib], draw: impl Fn(P2, &Spot) -> Rgba + Send + Sync + 'static) {
    let side = if k > 0.0 { "I" } else { "D" };
    let [_, flat] = shoulder(m, k, parent, at, lying);
    let (plane, draw) = (Plane { at, side: k }, Arc::new(draw));
    let n = cuts.len() + 1;
    let mut up = flat;
    for i in 0..n {
        let from = if i == 0 { low[0] } else { cuts[i - 1] };
        let to = if i == n - 1 { high[0] } else { cuts[i] };
        if i > 0 {
            // Primero manda la muñeca y hacia fuera la punta.
            let u = i as f32 / (n - 1) as f32;
            let (a, b) = (0.75 * (1.0 - u) + 0.2, u * 0.72);
            let name = format!("petVela{i}{side}");
            m.bone(&name, &up, plane.point([from, 0.0])).rotates("", format!("({} * {a:.2} + {} * {b:.2}) * {:.0}", q(WING + 5), q(WING + 6), -k), "");
            up = name;
        }
        let bone = of(m, &up);
        let f = draw.clone();
        // Se solapan un pelo para que no se abra la junta.
        plane.sheet(bone, [from - if i > 0 { 0.06 } else { 0.0 }, low[1]], [to, high[1]], 0.0, move |p, s| f(p, s));
        for r in ribs {
            let line = split(&r.line, cuts);
            let all = (line.len() - 1) as f32;
            for (j, w) in line.windows(2).enumerate() {
                let x = (w[0][0] + w[1][0]) / 2.0;
                let mine = x >= from && (x < to || i == n - 1) || i == 0 && x < from;
                if mine {
                    let wide = r.thick[0] + (r.thick[1] - r.thick[0]) * (j as f32 + 0.5) / all;
                    plane.bar(bone, w[0], w[1], wide, wide, r.z, wide * 0.18, &r.paint);
                }
            }
        }
    }
}
/// La misma línea, con un punto más en cada doblez que cruza.
fn split(line: &[P2], cuts: &[f32]) -> Vec<P2> {
    let mut out = vec![line[0]];
    for w in line.windows(2) {
        let mut on: Vec<f32> = cuts.iter().filter(|c| (w[0][0] - **c) * (w[1][0] - **c) < -1e-6).map(|c| (c - w[0][0]) / (w[1][0] - w[0][0])).collect();
        on.sort_by(f32::total_cmp);
        out.extend(on.into_iter().map(|t| lerp(w[0], w[1], t)));
        out.push(w[1]);
    }
    out
}

/// Piel de ala a manchas planas con el filo de tinta: oscura junto a las varillas y
/// clara donde se tensa.
pub fn panes(f: &Fan, r: Ramp, ink: u32, hem: f32, seed: u32) -> impl Fn(P2, &Spot) -> Rgba + Send + Sync + 'static {
    let f = f.clone();
    move |p, _| {
        let p = p.map(|v| fat(v) + 0.25);
        let Some([rim, bone, along]) = f.read(p) else { return CLEAR };
        // El borde, comido a mordiscos iguales.
        let bite = if chance((along * 6.0) as i32, 0, seed) > 0.62 { 0.5 } else { 0.0 };
        if rim < bite {
            CLEAR
        } else if rim < bite + hem {
            rgb(ink)
        } else {
            let patch = cloud(p[0] * 0.42, p[1] * 0.42, seed) - 0.5;
            r.at(0.16 + (bone * 0.17).min(0.5) + patch * 0.6)
        }
    }
}

/// La silueta de un ala de piel: brazo hasta la muñeca, dedos en abanico y arcos
/// entre ellos hasta el cuerpo.
#[derive(Clone)]
pub struct Fan {
    pub arm: Vec<P2>,
    pub fingers: Vec<Vec<P2>>,
    pub rims: Vec<Vec<P2>>,
    pub shape: Vec<P2>,
}
/// `root` es donde la piel vuelve al cuerpo; `deep`, lo hondos que son los arcos.
pub fn fan(arm: &[P2], tips: &[&[P2]], root: P2, deep: f32) -> Fan {
    let wrist = arm[arm.len() - 1];
    let fingers: Vec<Vec<P2>> = tips.iter().map(|t| curve(&[&[wrist], *t].concat(), 9)).collect();
    let ends: Vec<P2> = fingers.iter().map(|f| f[9]).chain([root]).collect();
    let rims: Vec<Vec<P2>> = ends.windows(2).map(|w| sag(w[0], w[1], wrist, deep, 9)).collect();
    let mut shape = vec![root];
    shape.extend(arm);
    shape.extend(&fingers[0][1..]);
    for r in &rims {
        shape.extend(&r[1..r.len() - 1]);
        shape.push(r[r.len() - 1]);
    }
    Fan { arm: arm.to_vec(), fingers, rims, shape }
}
impl Fan {
    /// Está dentro; a cuánto del borde roto, a cuánto del hueso más cercano y
    /// por qué parte del borde cae.
    pub fn read(&self, p: P2) -> Option<[f32; 3]> {
        if !inside(&self.shape, p) {
            return None;
        }
        let (mut rim, mut along) = (f32::MAX, 0.0);
        for (i, r) in self.rims.iter().enumerate() {
            let (d, t) = near(r, p);
            if d < rim {
                (rim, along) = (d, i as f32 + t);
            }
        }
        let bone = self.fingers.iter().map(|f| near(f, p).0).fold(near(&self.arm, p).0, f32::min);
        Some([rim, bone, along])
    }
    /// La caja del dibujo.
    pub fn frame(&self) -> [P2; 2] {
        let low = self.shape.iter().fold([99.0f32; 2], |a, p| [a[0].min(p[0]), a[1].min(p[1])]).map(|v| (v * 2.0 - 0.5).floor() / 2.0);
        let high = self.shape.iter().fold([-99.0f32; 2], |a, p| [a[0].max(p[0]), a[1].max(p[1])]).map(|v| (v * 2.0 + 0.5).ceil() / 2.0);
        [low, high]
    }
    pub fn ribs(&self, arm: P2, finger: P2, paint: &Paint) -> Vec<Rib> {
        let mut out = vec![Rib { line: self.arm.clone(), thick: arm, z: 0.0, paint: paint.clone() }];
        out.extend(self.fingers.iter().enumerate().map(|(i, f)| Rib { line: f.clone(), thick: finger.map(|w| w * (1.0 - i as f32 * 0.1)), z: 0.0, paint: paint.clone() }));
        out
    }
}
/// Piel de ala: oscura junto a los huesos, clara donde se tensa, con pliegues que
/// siguen los dedos y el borde mellado. `torn` abre rotos.
pub fn webbing(f: &Fan, r: Ramp, torn: f32, seed: u32) -> impl Fn(P2, &Spot) -> Rgba + Send + Sync + 'static {
    let f = f.clone();
    move |p, _| {
        let Some([rim, bone, along]) = f.read(p) else { return CLEAR };
        let bite = chance((along * 9.0) as i32, 0, seed ^ 90);
        let rag = bite * 0.6 + (cloud(along * 5.0, 0.0, seed ^ 3) * 5.0 - 1.7).max(0.0) * torn;
        if rim < rag || (torn > 0.0 && bone > 1.2 && cloud(p[0] * 0.55 + 7.0, p[1] * 0.55, seed ^ 77) < 0.24 * torn) {
            return CLEAR;
        }
        let fold = (along * 17.0 + cloud(p[0] * 0.35, p[1] * 0.35, seed) * 3.0).sin() * 0.08;
        let grain = (chance((p[0] * 2.0).floor() as i32, (p[1] * 2.0).floor() as i32, seed) - 0.5) * 0.1;
        let hem = if rim < rag + 0.35 { 0.22 } else { 0.0 };
        r.at(0.16 + (bone * 0.12).min(0.5) + fold + grain + hem)
    }
}

/// Un ala que además se pliega sobre el lomo, dedo a dedo.
#[allow(clippy::too_many_arguments)]
pub(crate) fn folding(m: &mut Model, k: f32, parent: &str, at: V3, h: Hide, bone: &Paint, claw: &Paint, size: f32) {
    let side = if k > 0.0 { "I" } else { "D" };
    let [_, flat] = shoulder(m, k, parent, at, true);
    let plane = Plane { at, side: k };
    let by = |p: P2| [p[0] * size, p[1] * size];
    let (elbow, wrist, root) = (by([3.9, 1.7]), by([7.6, 4.2]), by([0.5, -5.0]));
    let fingers = [[[7.6, 4.2], [11.0, 3.0], [13.6, 0.0], [14.6, -4.0]], [[7.6, 4.2], [9.2, 0.8], [9.6, -3.4], [8.8, -7.2]], [[7.6, 4.2], [6.8, 0.6], [5.6, -3.2], [4.2, -6.4]]].map(|f| f.map(by));
    // Los huesos no engordan tanto como crece el ala.
    let w = size.powf(0.6) * h.thick;
    let shut = [92.0, 55.0, 30.0];

    let b = of(m, &flat);
    plane.chain(b, &curve(&[[-0.3, -0.3], lerp([0.0, 0.0], elbow, 0.5), elbow], 2), [1.9 * w, 1.5 * w], [1.8 * w, 1.5 * w], 0.0, bone);
    let inner = curve(&fingers[2], 8);
    let rim = sag(inner[8], root, wrist, 0.2, 6);
    let mut shape = vec![root, [0.0, 0.3], elbow, wrist];
    shape.extend(&inner[1..8]);
    shape.extend(&rim);
    skin(&plane, b, h, shape, vec![vec![[0.0, 0.3], elbow, wrist], inner], rim, -0.12, 17);

    let codo = format!("petCodo{side}");
    m.bone(&codo, &flat, plane.point(elbow)).rotates("", qx(WING + 5, -k * 0.6), qx(WING + 3, -k));
    let b = of(m, &codo);
    plane.chain(b, &[elbow, lerp(elbow, wrist, 0.55), wrist], [1.5 * w, 1.3 * w], [1.5 * w, 1.3 * w], 0.0, bone);
    plane.bar(b, wrist, crate::craft::add(wrist, by([0.3, 1.9])), 0.9 * w, 0.9 * w, 0.0, 0.2, claw);
    plane.bar(b, crate::craft::add(wrist, by([0.3, 1.7])), crate::craft::add(wrist, by([-0.6, 2.9])), 0.55 * w, 0.55 * w, 0.0, 0.1, claw);

    for (i, points) in fingers.into_iter().enumerate() {
        let line = curve(&points, 6);
        let (name, tip) = (format!("petDedoAla{i}{side}"), format!("petPunta{i}{side}"));
        m.bone(&name, &codo, plane.point(wrist)).rotates("", qx(WING + 5, -k * (0.6 - i as f32 * 0.12)), format!("(1 - {}) * {:.0}", q(WING + 4), k * shut[i]));
        // La mitad de fuera llega más tarde.
        m.bone(&tip, &name, plane.point(line[3])).rotates("", qx(WING + 6, -k * (0.8 - i as f32 * 0.12)), "");
        let z = i as f32 * 0.1;
        plane.chain(of(m, &name), &line[..4], [(1.15 - i as f32 * 0.15) * w, 0.8 * w], [(1.1 - i as f32 * 0.15) * w, 0.8 * w], z, bone);
        let t = of(m, &tip);
        plane.chain(t, &line[3..6], [0.75 * w, 0.6 * w], [0.75 * w, 0.6 * w], z, bone);
        plane.bar(t, line[5], line[6], 0.45 * w, 0.45 * w, z, 0.1, claw);
        if i < 2 {
            let (mine, next) = (curve(&points, 10), curve(&fingers[i + 1], 10));
            // Dos paños: el de la mano y el de la punta, que se dobla con ella.
            let (z, seed) = (0.08 + i as f32 * 0.12, i as u32 + 21);
            let cut = [vec![mine[5], next[5]], vec![next[5], mine[5]]];
            let mut near_half = mine[..6].to_vec();
            near_half.extend(next[1..6].iter().rev());
            skin(&plane, of(m, &name), h, near_half, vec![mine.clone(), next.clone()], vec![[99.0, 99.0], [99.0, 98.0]], z, seed);
            let rim = sag(mine[9], next[9], wrist, 0.26, 7);
            let mut far_half = vec![cut[1][0], cut[1][1]];
            far_half.extend(&mine[6..10]);
            far_half.extend(&rim);
            far_half.extend(next[6..10].iter().rev());
            skin(&plane, of(m, &tip), h, far_half, vec![mine, next], rim, z, seed);
        }
    }
}

/// Un anillo de láminas alrededor de un punto, con el dibujo que dé `f`: vuelta
/// (0–1) y altura (0–1).
#[allow(clippy::too_many_arguments)]
pub fn ring(bone: &mut Bone, at: V3, far: f32, tall: f32, n: usize, lean: f32, f: impl Fn(f32, f32, f32) -> Rgba + Send + Sync + 'static) {
    let f = Arc::new(f);
    let wide = 2.0 * far * (std::f32::consts::PI / n as f32).tan() + 0.1;
    for i in 0..n {
        let f = f.clone();
        let paint = brush(move |s| {
            let u = (s.at[0] - at[0]) / wide + 0.5;
            f((i as f32 + u) / n as f32, (s.at[1] - at[1]) / tall, s.time)
        });
        bone.cube([at[0] - wide / 2.0, at[1], at[2] - far - 0.02], [wide, tall, 0.04], &paint).only(&[Face::North, Face::South]);
        bone.spun([at[0], at[1], at[2]], [lean, i as f32 / n as f32 * 360.0, 0.0]);
    }
}

// --- superficies ---

/// Una hoja, púa ancha o aleta: sale de `from` hacia donde digan cabeceo y giro
/// (contados desde atrás), estrecha al nacer, ancha en medio y fina en la punta.
/// Los dos colores son el cuerpo y la punta.
pub fn leaf(bone: &mut Bone, from: V3, [tip, turn]: P2, long: f32, wide: f32, thick: f32, paints: [&Paint; 2]) {
    let ((sx, cx), (sy, cy)) = (tip.to_radians().sin_cos(), turn.to_radians().sin_cos());
    let d = [sy * cx, sx, cy * cx];
    for (n, (a, b, w)) in [(0.0, 0.42, 0.62), (0.2, 0.78, 1.0), (0.7, 1.0, 0.5)].into_iter().enumerate() {
        let at: V3 = std::array::from_fn(|k| from[k] + d[k] * long * (a + b) / 2.0);
        // El del medio, un pelo más grueso: que no parpadeen al solaparse.
        tilted(bone, at, [wide * w, thick + if n == 1 { 0.08 } else { 0.0 }, long * (b - a)], [tip, turn, 0.0], paints[n / 2]);
    }
}
/// Una fila de placas alrededor de un cuerpo, como un pelaje de esquirlas: cada
/// una sigue la curva, con el borde de atrás levantado y una punta que asoma.
/// `angles` son los grados desde lo más alto.
#[allow(clippy::too_many_arguments)]
pub fn shag(bone: &mut Bone, at: V3, r: P2, angles: &[f32], plate: V3, tip: f32, seed: u32, [base, tips]: [Ramp; 2], light: f32) {
    for (j, &a) in angles.iter().enumerate() {
        let (n, (s, c), (st, ct)) = (seed + j as u32 * 3, a.to_radians().sin_cos(), tip.to_radians().sin_cos());
        let own = light + (chance(j as i32, 3, seed) - 0.5) * 0.2;
        let long = plate[2] * (0.86 + 0.3 * chance(j as i32, 5, seed));
        let p = [at[0] + s * r[0], at[1] + c * r[1], at[2]];
        tilted(bone, p, [plate[0], plate[1], long], [tip, 0.0, -a], &slab_by(base, n, 0.6, own));
        let far = long * 0.62;
        let q = [p[0] + s * st * far, p[1] + c * st * far, p[2] + ct * far];
        tilted(bone, q, [plate[0] * 0.54, plate[1] * 0.84, long * 0.5], [tip, 0.0, -a], &slab_by(tips, n + 1, 0.5, own + 0.05));
    }
}
/// Un ojo que se ve de frente y de lado: luz, sombra bajo la ceja y la pupila
/// siempre hacia delante. Los colores: la luz, su borde y la pupila.
pub fn glare(at: V3, size: V3, [light, rim, pupil]: [u32; 3]) -> Paint {
    brush(move |s| {
        let on = |v: f32, k: usize| (v - at[k]) / size[k] + 0.5;
        let (x, y, z) = (on(s.at[0].abs(), 0), on(s.at[1], 1), on(s.at[2], 2));
        let along = if matches!(s.face, Face::North | Face::South) { x } else { z };
        if matches!(s.face, Face::Up | Face::Down | Face::South) || y > 0.82 {
            rgb(pupil)
        } else if (0.14..0.46).contains(&along) && y < 0.72 {
            rgb(pupil)
        } else if y < 0.2 || along > 0.86 {
            lit(rim)
        } else {
            lit(light)
        }
    })
}
/// Medio píxel del jugador: el tamaño de punto de todas las mascotas.
pub fn fat(v: f32) -> f32 {
    (v * 2.0).floor() / 2.0
}
/// El tono de un bloque: manchas planas a píxel gordo, más claro por arriba y con
/// un toque de luz en el canto de arriba, a trozos, como dado a pincel.
pub fn tone(s: &Spot, seed: u32, edge: f32) -> f32 {
    let side = match s.face {
        Face::Up => 0.13,
        Face::Down => -0.2,
        Face::East | Face::West => -0.03,
        _ => 0.0,
    };
    let [u, v] = wrap(s);
    let (u, v) = (fat(u + 40.0), fat(v + 40.0));
    let patch = cloud(u * 0.62, v * 0.62, seed) - 0.5;
    let fleck = chance((u * 2.0) as i32, (v * 2.0) as i32, seed ^ 11);
    let fleck = if fleck > 0.93 { 0.1 } else if fleck < 0.06 { -0.1 } else { 0.0 };
    let (down, rim) = if s.face.side() {
        let t = s.y as f32 / s.h as f32;
        (0.06 - t * 0.14, s.h >= 5 && s.y < 2 && chance((u * 2.0) as i32, 1, seed ^ 5) > 0.22)
    } else {
        (0.0, false)
    };
    0.36 + side + down + patch * 0.34 + fleck + if rim { edge * 0.36 } else { 0.0 }
}
/// Un bloque con las aristas marcadas.
pub fn slab(r: Ramp, seed: u32) -> Paint {
    slab_by(r, seed, 0.4, 0.0)
}
/// Con más o menos arista, y más o menos claro.
pub fn slab_by(r: Ramp, seed: u32, edge: f32, light: f32) -> Paint {
    brush(move |s| r.at(tone(s, seed, edge) + light))
}
/// Un bloque con algo pintado encima donde diga `f`.
pub fn over(base: Paint, f: impl Fn(&Spot) -> Option<Rgba> + Send + Sync + 'static) -> Paint {
    brush(move |s| f(s).unwrap_or_else(|| base(s)))
}
/// Franjas a lo ancho: barrigas y colas segmentadas. `every` es lo que mide cada
/// una y `axis` por dónde se cuentan.
pub fn bands(r: Ramp, every: f32, axis: usize, seed: u32) -> Paint {
    brush(move |s| {
        let at = s.at[axis] / every;
        let t = at.rem_euclid(1.0);
        let step = if t < 0.16 { -0.34 } else if t > 0.8 { 0.16 } else { 0.0 };
        r.at(tone(s, seed, 0.12) + 0.2 + step + (chance(at.floor() as i32, 3, seed) - 0.5) * 0.08)
    })
}
/// Escamas menudas con la luz de arriba.
pub fn hide(r: Ramp, seed: u32) -> Paint {
    brush(move |s| {
        let row = s.y.div_euclid(2);
        let x = (s.x + (row % 2) * 2).rem_euclid(4);
        let scale = match (x, s.y.rem_euclid(2)) {
            (0, _) => -0.1,
            (1, 0) => 0.12,
            (_, 1) => -0.04,
            _ => 0.03,
        };
        r.at(tone(s, seed, 0.3) + 0.06 + scale + (chance(s.x / 4, row, seed) - 0.5) * 0.12)
    })
}
/// Cuerno o garra: de la base a la punta, con anillos. `t` va de 0 a 1.
pub fn horn(r: Ramp, from: f32, to: f32, axis: usize) -> Paint {
    brush(move |s| {
        let t = ((s.at[axis] - from) / (to - from)).clamp(0.0, 1.0);
        let ring = if ((s.at[axis] * 2.2) as i32).rem_euclid(2) == 0 { 0.07 } else { -0.05 };
        r.at(0.2 + t * 0.62 + ring + if s.x == 0 { 0.1 } else { 0.0 })
    })
}
/// Cada bloque es un anillo: la mitad oscura y la otra clara, a lo largo de su `y`.
pub fn ringed(r: Ramp, every: f32, light: f32, seed: u32) -> Paint {
    brush(move |s| {
        let along = if s.face.side() { s.y as f32 / s.h as f32 * (s.h as f32 / 4.0) } else { 0.0 };
        let dark = (along / every).rem_euclid(1.0) < 0.42;
        r.at(tone(s, seed, 0.2) + light + if dark { -0.17 } else { 0.1 })
    })
}
/// Un solo color de una paleta, para detalles.
pub fn dot(c: Rgba) -> Paint {
    brush(move |_| c)
}
/// Un dibujo de letras que ocupa toda la cara a píxel gordo; el punto deja ver lo
/// de debajo. En las demás caras del bloque, solo lo de debajo.
pub fn art<const N: usize>(face: Face, rows: &'static [&'static str], colors: [(char, Rgba); N], back: Paint) -> Paint {
    let (w, h) = (rows[0].chars().count() as i32, rows.len() as i32);
    brush(move |s| {
        if s.face != face {
            return back(s);
        }
        let (x, y) = (s.x * w / s.w, s.y * h / s.h);
        let c = rows[y as usize].chars().nth(x as usize);
        c.and_then(|c| colors.iter().find(|k| k.0 == c)).map_or_else(|| back(s), |k| k.1)
    })
}
/// Tela que acaba en jirones: `from` es donde empieza a romperse y `to` la punta
/// más larga. Más arriba, tela entera.
pub fn rags(r: Ramp, from: f32, to: f32, every: f32, seed: u32) -> Paint {
    let cloth = drape(r, seed);
    brush(move |s| {
        if !s.face.side() {
            return if s.at[1] < from { CLEAR } else { cloth(s) };
        }
        let [u, _] = wrap(s);
        let strip = (u / every).floor();
        let (long, bite) = (chance(strip as i32, 5, seed), chance((u * 2.0).floor() as i32, 9, seed) * 0.16);
        let end = from + (to - from) * (0.25 + long * 0.75 - bite);
        if s.at[1] < end { CLEAR } else if s.at[1] < end + 0.3 { r.at(0.62) } else { cloth(s) }
    })
}
/// Tela pesada: pliegues verticales anchos y arista de luz.
pub fn drape(r: Ramp, seed: u32) -> Paint {
    brush(move |s| {
        let [u, v] = wrap(s);
        let fold = (u * 1.9 + cloud(u * 0.5, v * 0.16, seed) * 4.5).sin();
        r.at(tone(s, seed, 0.34) + if s.face.side() { fold * 0.11 } else { 0.0 })
    })
}
/// Hueso viejo: claro, con poros y la arista gastada.
pub fn bony(r: Ramp, seed: u32) -> Paint {
    brush(move |s| {
        let [u, v] = wrap(s);
        // Alguna muesca suelta, del mismo píxel gordo que lo demás.
        let pore = chance((u * 2.0).floor() as i32, (v * 2.0).floor() as i32, seed) > 0.965;
        r.at(tone(s, seed, 0.18) + 0.32 - if pore { 0.2 } else { 0.0 })
    })
}
/// Brasa: del negro de la base a la punta al rojo blanco, siguiendo `axis`.
pub fn ember(dark: Ramp, hot: Ramp, from: f32, to: f32, axis: usize, seed: u32) -> Paint {
    brush(move |s| {
        let [u, v] = wrap(s);
        let t = (s.at[axis] - from) / (to - from) + (chance((u * 2.0).floor() as i32, (v * 2.0).floor() as i32, seed) - 0.5) * 0.3;
        if t < 0.0 { dark.at(tone(s, seed, 0.36)) } else { hot.glow(0.18 + t * 0.8 + if s.y == 0 { 0.1 } else { 0.0 }) }
    })
}

// --- caras ---

/// Cómo son los ojos.
#[derive(Clone, Copy)]
pub struct Eye {
    pub iris: [u32; 2],
    /// Pupila en rendija, redonda, o sin pupila (todo brilla).
    pub pupil: Pupil,
    pub glow: bool,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pupil {
    Slit,
    Round,
    None,
}

impl Eye {
    pub fn paint(self) -> Paint {
        let ink = move |c: u32| if self.glow { lit(c) } else { rgb(c) };
        brush(move |s| {
            let [u, v] = s.uv();
            if !matches!(s.face, Face::North | Face::East | Face::West) {
                return rgb(0x0A0A10);
            }
            let (x, y) = ((u - 0.5) * 2.0, (v - 0.5) * 2.0);
            let ring = x.abs().max(y.abs());
            if s.x == s.w / 4 && s.y == s.h / 4 && self.pupil != Pupil::None {
                return lit(0xFFFFFF);
            }
            let dark = match self.pupil {
                Pupil::Slit => x.abs() < 0.24 && y.abs() < 0.86,
                Pupil::Round => (x * x + y * y) < 0.42,
                Pupil::None => false,
            };
            if dark {
                return rgb(0x07070C);
            }
            if ring > 0.86 && s.h > 4 && self.pupil != Pupil::None {
                return rgb(0x15131A);
            }
            ink(if y < 0.1 { self.iris[1] } else { self.iris[0] })
        })
    }
}

/// Un par de ojos con el dibujo que se quiera, y sus párpados, que se estiran
/// sobre el ojo al cerrarse. `turn` los inclina: cejas fruncidas.
pub fn stare(m: &mut Model, tag: &str, at: V3, size: V3, turn: V3, paint: &Paint, lid: &Paint) {
    let (head, lids) = (format!("petCabeza{tag}"), format!("petParpados{tag}"));
    m.bone(&lids, &head, [0.0, at[1] + size[1] / 2.0 + 0.05, at[2]]).motion.scale = ["1".into(), q(LIDS), "1".into()];
    for k in [1.0, -1.0] {
        let turn = [turn[0], turn[1] * k, turn[2] * k];
        tilted(of(m, &head), flip(at, k), size, turn, paint);
        tilted(of(m, &lids), flip(at, k), [size[0] + 0.14, size[1] + 0.1, size[2] + 0.14], turn, lid);
    }
}
pub fn eyes(m: &mut Model, tag: &str, at: V3, size: V3, eye: Eye, lid: &Paint) {
    stare(m, tag, at, size, [0.0; 3], &eye.paint(), lid);
}
/// Dientes seguidos, unos más largos que otros: puntas hacia abajo (`up` = −1) o
/// hacia arriba (1), de un sitio a otro.
pub fn teeth(bone: &mut Bone, a: V3, b: V3, n: usize, long: f32, wide: f32, up: f32, paint: &Paint) {
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let h = long * [1.0, 0.7, 0.85, 0.6][i % 4];
        let at: V3 = std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t);
        bone.block([at[0], at[1] + h * up / 2.0, at[2]], [wide, h, wide], paint);
    }
}

// --- fuego y humo ---

/// La llamarada: crece desde la boca y se retuerce.
pub fn breath(m: &mut Model, tag: &str, mouth: V3, r: Ramp) {
    let paint = brush(move |s: &Spot| {
        let far = ((mouth[2] - s.at[2]) / 12.0).clamp(0.0, 1.0);
        let [u, v] = s.uv();
        let lick = cloud(s.at[0] * 0.9 + u * 2.0, s.at[2] * 0.7 + s.time * 9.0 + s.at[1] * 0.6, 3);
        if lick < far * 0.62 - 0.02 || (chance(s.x, s.y + (s.time * 16.0) as i32, 5) < far * 0.3) {
            return CLEAR;
        }
        r.glow(1.05 - far * 0.75 + (lick - 0.5) * 0.4 - (v - 0.5).abs() * 0.2)
    });
    for (name, spin) in [("petFuego", 9.0), ("petFuegoB", -7.0)] {
        let b = m.bone(&format!("{name}{tag}"), &format!("petCabeza{tag}"), mouth);
        b.motion.scale = [q(FIRE), q(FIRE), q(FIRE)];
        b.motion.rotation = [String::new(), String::new(), qx(TURN, spin)];
        b.glow = true;
        let shift = if spin > 0.0 { 0.0 } else { 1.1 };
        for (i, w) in [0.8, 1.4, 2.1, 2.9, 3.5].into_iter().enumerate() {
            let z = mouth[2] - 1.0 - shift - i as f32 * 2.15;
            b.block([0.0, mouth[1], z], [w, w, 2.3], &paint);
        }
    }
}

/// Llamas que ondean, en láminas: hueso, sitio, ancho y alto de cada una.
pub fn flames(m: &mut Model, r: Ramp, spots: &[(&str, V3, f32, f32)]) {
    for (n, &(bone, at, wide, tall)) in spots.iter().enumerate() {
        let (b, seed) = (of(m, bone), n as u32 * 5 + 3);
        let paint = brush(move |s| {
            let up = (s.at[1] - at[1]) / tall;
            let side = ((s.at[2] - at[2]) / (wide / 2.0)).abs();
            // En bucle: se funden el principio y el final.
            let at = |t: f32| cloud(s.at[2] * 1.1 + seed as f32, s.at[1] * 0.75 - t * 6.0, seed);
            let lick = at(s.time) * (1.0 - s.time) + at(s.time - 1.0) * s.time;
            let edge = (1.0 - up * 0.85) * (0.62 + lick * 0.75);
            if side > edge || up > 0.45 + lick * 0.75 { CLEAR } else { r.glow(1.02 - up * 0.72 - side * 0.3 + (lick - 0.5) * 0.3) }
        });
        for x in [-0.35, 0.0, 0.35] {
            b.cube([at[0] + x - 0.02, at[1], at[2] - wide / 2.0], [0.04, tall, wide], &paint).only(&[Face::East, Face::West]);
        }
    }
}

/// Un disco tumbado de píxeles gordos, con el dibujo que dé `f`: lo lejos del
/// centro (0–1), el ángulo (grados) y el momento.
pub fn disc(bone: &mut Bone, at: V3, far: f32, f: impl Fn(f32, f32, &Spot) -> Rgba + Send + Sync + 'static) {
    let paint = brush(move |s| {
        let (x, z) = (s.at[0] - at[0], s.at[2] - at[2]);
        let r = x.hypot(z) / far;
        if r > 1.0 { CLEAR } else { f(r, x.atan2(z).to_degrees(), s) }
    });
    bone.cube([at[0] - far, at[1] - 0.02, at[2] - far], [far * 2.0, 0.04, far * 2.0], &paint).only(&[Face::Up, Face::Down]);
}
/// Punto en un círculo tumbado: grados y distancia.
pub fn around(at: V3, angle: f32, far: f32) -> V3 {
    let [x, z] = polar([at[0], at[2]], angle, far);
    [x, at[1], z]
}

/// Una placa de canto: `x` va hacia atrás e `y` hacia arriba desde `at`, echada
/// `lean` grados hacia un lado.
#[allow(clippy::too_many_arguments)]
pub fn fin(bone: &mut Bone, at: V3, lean: f32, low: P2, high: P2, thick: f32, density: f32, f: impl Fn(P2, f32) -> Rgba + Send + Sync + 'static) {
    let from = bone.cubes.len();
    Plane { at, side: 1.0 }.plate(bone, low, high, 0.0, thick, density, f);
    for c in &mut bone.cubes[from..] {
        (c.pivot, c.rotation) = (at, [0.0, -90.0, lean]);
    }
}
/// Lo mismo en una sola lámina de píxeles gordos: para crestas de muchos picos.
pub fn crest(bone: &mut Bone, at: V3, lean: f32, low: P2, high: P2, f: impl Fn(P2, f32) -> Rgba + Send + Sync + 'static) {
    let from = bone.cubes.len();
    let fat = |v: f32| (v * 2.0).floor() / 2.0 + 0.25;
    Plane { at, side: 1.0 }.sheet(bone, low, high, 0.0, move |p, s| f(p.map(fat), s.time));
    for c in &mut bone.cubes[from..] {
        (c.pivot, c.rotation) = (at, [0.0, -90.0, lean]);
    }
}
/// Cómo es una pata: grueso (ancho y fondo) del muslo y de la caña, el pie
/// (ancho, alto y largo), cuántas garras y su medida.
#[derive(Clone, Copy)]
pub struct Limb {
    pub thigh: P2,
    pub shin: P2,
    pub paw: V3,
    pub claws: usize,
    pub nail: V3,
}
/// Las patas que tenga: delante y detrás.
pub fn limbs(m: &mut Model, b: &Beast, set: [Limb; 2], skin: &Paint, paw: &Paint, nail: &Paint) {
    for (i, (name, k)) in LEGS.into_iter().enumerate() {
        let hind = i > 1;
        let (l, [upper, lower]) = (set[usize::from(hind)], if hind { b.back } else { b.fore });
        if upper <= 0.0 {
            continue;
        }
        let tiptoe = hind && b.meta > 0.0;
        let [thigh, shin, foot, toes] = ["petMuslo", "petPata", "petPie", "petDedos"].map(|n| format!("{n}{name}"));
        let [hip, knee, heel, tip] = [&thigh, &shin, &foot, &toes].map(|n| joint(m, n));
        of(m, &thigh).block([hip[0] + 0.12 * k, hip[1] - upper * 0.42, hip[2]], [l.thigh[0], upper + 1.5, l.thigh[1]], skin);
        of(m, &shin).block([knee[0], knee[1] - lower / 2.0, knee[2]], [l.shin[0], lower + 0.9, l.shin[1]], skin);
        let (from, on) = if tiptoe { (tip, &toes) } else { (heel, &foot) };
        if tiptoe {
            of(m, &foot).block([heel[0], heel[1] - b.meta / 2.0, heel[2]], [l.shin[0] * 0.86, b.meta + 0.6, l.shin[1] * 0.8], skin);
        }
        let floor = from[1] - b.ankle;
        let middle = from[2] - l.paw[2] * 0.26;
        of(m, on).block([from[0], floor + l.paw[1] / 2.0, middle], l.paw, paw);
        let edge = middle - l.paw[2] / 2.0;
        for j in 0..l.claws {
            let x = (j as f32 - (l.claws as f32 - 1.0) / 2.0) * (l.paw[0] - 0.2) / l.claws as f32;
            of(m, &toes).block([from[0] + x, floor + l.nail[1] / 2.0, edge - l.nail[2] * 0.3], l.nail, nail);
        }
    }
}
/// La cola, un bloque por trozo: anchos, y alto respecto al ancho.
pub fn tail_blocks(m: &mut Model, b: &Beast, wide: [f32; LINKS], tall: f32, skin: impl Fn(usize) -> Paint) {
    for (i, w) in wide.into_iter().enumerate() {
        of(m, &format!("petCola{i}")).block(link(b, i as f32 + 0.5), [w, w * tall, b.link + 0.35 + w * 0.12], &skin(i));
    }
}

/// Un dibujo de letras a los dos lados, en espejo: la izquierda del dibujo es el
/// lado de dentro, el que da a la nariz. `inner` es donde empieza y `wide` lo que
/// ocupa hacia fuera.
pub fn twin<const N: usize>(inner: f32, wide: f32, rows: &'static [&'static str], colors: [(char, Rgba); N], back: Paint) -> Paint {
    let (w, h) = (rows[0].chars().count() as f32, rows.len() as i32);
    brush(move |s| {
        if s.face != Face::North {
            return back(s);
        }
        let (x, y) = (((s.at[0].abs() - inner) / wide * w).clamp(0.0, w - 1.0), s.y * h / s.h);
        let c = rows[y as usize].chars().nth(x as usize);
        c.and_then(|c| colors.iter().find(|k| k.0 == c)).map_or_else(|| back(s), |k| k.1)
    })
}

/// Losa: borde oscuro, una raya clara y rota por dentro y el centro a manchas. Cada
/// pieza se lee como una placa.
pub fn stone(r: Ramp, seed: u32, light: f32) -> Paint {
    brush(move |s| {
        let (x, y, w, h) = (s.x / 2, s.y / 2, (s.w + 1) / 2, (s.h + 1) / 2);
        let ring = x.min(y).min(w - 1 - x).min(h - 1 - y);
        let dice = chance(x + s.face as i32 * 31, y, seed);
        let base = tone(s, seed, 0.0) - 0.36;
        let t = if w.min(h) < 5 {
            0.34 + if y == 0 { 0.26 } else { 0.0 } + (dice - 0.5) * 0.12
        } else {
            match ring {
                0 => 0.2 + if y == 0 && dice > 0.3 { 0.2 } else { 0.0 },
                1 if dice > 0.4 && (x + y) % 9 != 0 => 0.6,
                1 => 0.36,
                _ => 0.3,
            }
        };
        r.at(t + base * 0.8 + light)
    })
}
/// Ondas de sonido que salen de la boca: tres anillos que crecen al alejarse. Se
/// ven lo que diga el canal `on`.
pub fn echo(m: &mut Model, tag: &str, mouth: V3, on: usize, r: Ramp) {
    for n in 0..2 {
        let age = format!("math.mod(query.life_time * 1.25 + {:.2}, 1)", n as f32 / 2.0);
        let name = format!("petFuegoEco{n}{tag}");
        let b = m.bone(&name, &format!("petCabeza{tag}"), mouth).moves("", "", format!("-1.5 - {age} * 9"));
        b.scales(format!("{} * (0.35 + {age} * 1.5) * math.min(1, (1 - {age}) * 6)", q(on))).glows();
        let from = b.cubes.len();
        disc(b, mouth, 3.0, move |d, a, _| if d > 1.0 || d < 0.7 || (a / 30.0).rem_euclid(1.0) > 0.8 { CLEAR } else { r.glow(0.95 - (d - 0.7) * 1.6) });
        for c in &mut b.cubes[from..] {
            (c.pivot, c.rotation) = (mouth, [90.0, 0.0, 0.0]);
        }
    }
}
