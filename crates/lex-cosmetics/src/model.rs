//! Modelos como los de Bedrock: huesos con cubos. Cada cara se pinta por código
//! y se guarda en una textura propia, sin huecos ni repeticiones.

use std::collections::HashMap;
use std::sync::Arc;

use serde_json::{Value, json};

use crate::light::{Glow, Pane};
use crate::molang::{Names, Script, Values};
use crate::sparks::Spark;

pub type V3 = [f32; 3];
pub type Rgba = [u8; 4];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Face {
    North,
    South,
    East,
    West,
    Up,
    Down,
}

impl Face {
    pub const ALL: [Face; 6] = [Face::North, Face::South, Face::East, Face::West, Face::Up, Face::Down];
    pub fn name(self) -> &'static str {
        match self {
            Face::North => "north",
            Face::South => "south",
            Face::East => "east",
            Face::West => "west",
            Face::Up => "up",
            Face::Down => "down",
        }
    }
    pub fn side(self) -> bool {
        !matches!(self, Face::Up | Face::Down)
    }
}

/// Un punto que pintar.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub face: Face,
    /// Píxel dentro de la cara y cuánto mide la cara.
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    /// Dónde está en el modelo, antes de girar el cubo o el hueso.
    pub at: V3,
    /// Momento de la animación, de 0 a 1.
    pub time: f32,
}

impl Spot {
    /// Posición dentro de la cara, de 0 a 1.
    pub fn uv(&self) -> [f32; 2] {
        [(self.x as f32 + 0.5) / self.w as f32, (self.y as f32 + 0.5) / self.h as f32]
    }
    /// Está en el borde de la cara.
    pub fn edge(&self) -> bool {
        self.x == 0 || self.y == 0 || self.x == self.w - 1 || self.y == self.h - 1
    }
}

/// Cómo se pinta un cubo.
pub type Paint = Arc<dyn Fn(&Spot) -> Rgba + Send + Sync>;

#[derive(Clone)]
pub struct Cube {
    pub origin: V3,
    pub size: V3,
    pub inflate: f32,
    pub pivot: V3,
    pub rotation: V3,
    pub paint: Paint,
    /// Caras que se dibujan; vacío = todas.
    pub only: Vec<Face>,
}

impl Cube {
    fn has(&self, face: Face) -> bool {
        self.only.is_empty() || self.only.contains(&face)
    }
    /// Todos sus números valen.
    pub fn sound(&self) -> bool {
        [self.origin, self.size, self.pivot, self.rotation].iter().flatten().chain([&self.inflate]).all(|v| v.is_finite())
    }
}

/// Movimiento de un hueso: fórmulas para girar (grados), mover (píxeles) y
/// escalar. Vacías si no hace falta.
#[derive(Clone, Default)]
pub struct Motion {
    pub rotation: [String; 3],
    pub position: [String; 3],
    pub scale: [String; 3],
}

impl Motion {
    pub fn is_still(&self) -> bool {
        self.rotation.iter().chain(&self.position).chain(&self.scale).all(String::is_empty)
    }
}

#[derive(Clone)]
pub struct Bone {
    pub name: String,
    pub parent: String,
    pub pivot: V3,
    pub rotation: V3,
    pub cubes: Vec<Cube>,
    pub motion: Motion,
    /// Brilla en la oscuridad.
    pub glow: bool,
    /// Sus caras de luz.
    pub panes: Vec<Pane>,
}

#[derive(Clone, Default)]
pub struct Model {
    pub bones: Vec<Bone>,
    /// Cuentas propias que se hacen una vez por fotograma, antes de moverlo.
    pub before: Vec<String>,
    /// Y lo que no tiene huesos, sino partículas.
    pub sparks: Option<&'static Spark>,
    /// Los dibujos de luz de verdad que llevan sus huesos.
    pub lights: Vec<Glow>,
}

/// En las animaciones, hacia qué lado va la x respecto a la del modelo. Medido
/// en el juego: hacia el mismo.
pub const ACROSS: f32 = 1.0;

/// Los huesos del jugador de los que cuelga todo, con sus nombres: así heredan
/// el movimiento del cuerpo en cualquier paquete.
pub const SKELETON: [(&str, &str, V3); 8] = [
    ("root", "", [0.0, 0.0, 0.0]),
    ("waist", "root", [0.0, 12.0, 0.0]),
    ("body", "waist", [0.0, 24.0, 0.0]),
    ("head", "body", [0.0, 24.0, 0.0]),
    ("rightArm", "body", [-5.0, 22.0, 0.0]),
    ("leftArm", "body", [5.0, 22.0, 0.0]),
    ("rightLeg", "root", [-1.9, 12.0, 0.0]),
    ("leftLeg", "root", [1.9, 12.0, 0.0]),
];

impl Model {
    pub fn new() -> Model {
        Model::default()
    }

    /// Añade un hueso y lo devuelve para ponerle cubos y movimiento.
    pub fn bone(&mut self, name: &str, parent: &str, pivot: V3) -> &mut Bone {
        self.bones.push(Bone { name: name.into(), parent: parent.into(), pivot, rotation: [0.0; 3], cubes: Vec::new(), motion: Motion::default(), glow: false, panes: Vec::new() });
        self.bones.last_mut().unwrap()
    }

    pub fn cubes(&self) -> usize {
        self.bones.iter().map(|b| b.cubes.len()).sum()
    }
}

impl Bone {
    pub fn turn(&mut self, rotation: V3) -> &mut Self {
        self.rotation = rotation;
        self
    }
    pub fn glows(&mut self) -> &mut Self {
        self.glow = true;
        self
    }
    pub fn cube(&mut self, origin: V3, size: V3, paint: &Paint) -> &mut Self {
        self.cubes.push(Cube { origin, size, inflate: 0.0, pivot: [0.0; 3], rotation: [0.0; 3], paint: paint.clone(), only: Vec::new() });
        self
    }
    /// Un cubo que mide `size` con su centro en `center`.
    pub fn block(&mut self, center: V3, size: V3, paint: &Paint) -> &mut Self {
        self.cube([center[0] - size[0] / 2.0, center[1] - size[1] / 2.0, center[2] - size[2] / 2.0], size, paint)
    }
    /// Gira el último cubo sobre un punto.
    pub fn spun(&mut self, pivot: V3, rotation: V3) -> &mut Self {
        if let Some(c) = self.cubes.last_mut() {
            (c.pivot, c.rotation) = (pivot, rotation);
        }
        self
    }
    /// Del último cubo, solo estas caras.
    pub fn only(&mut self, faces: &[Face]) -> &mut Self {
        if let Some(c) = self.cubes.last_mut() {
            c.only = faces.to_vec();
        }
        self
    }
    /// Agranda el último cubo sin cambiar su dibujo.
    pub fn inflated(&mut self, by: f32) -> &mut Self {
        if let Some(c) = self.cubes.last_mut() {
            c.inflate = by;
        }
        self
    }
    pub fn rotates(&mut self, x: impl Says, y: impl Says, z: impl Says) -> &mut Self {
        self.motion.rotation = [x.says(), y.says(), z.says()];
        self
    }
    pub fn moves(&mut self, x: impl Says, y: impl Says, z: impl Says) -> &mut Self {
        self.motion.position = [x.says(), y.says(), z.says()];
        self
    }
    pub fn scales(&mut self, all: impl Says) -> &mut Self {
        let all = all.says();
        self.motion.scale = [all.clone(), all.clone(), all];
        self
    }
}

/// Lo que vale como fórmula de un movimiento: un texto, una cuenta o un número suelto.
pub trait Says {
    fn says(self) -> String;
}
impl Says for &str {
    fn says(self) -> String {
        self.to_string()
    }
}
impl Says for String {
    fn says(self) -> String {
        self
    }
}
impl Says for &String {
    fn says(self) -> String {
        self.clone()
    }
}
impl Says for f32 {
    fn says(self) -> String {
        crate::formula::M::N(self).into()
    }
}

/// Una imagen con transparencia.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Picture {
    pub w: usize,
    pub h: usize,
    pub px: Vec<Rgba>,
}

impl Picture {
    pub fn new(w: usize, h: usize) -> Picture {
        Picture { w, h, px: vec![[0; 4]; w * h] }
    }
    pub fn at(&self, x: usize, y: usize) -> Rgba {
        self.px.get(y * self.w + x).copied().unwrap_or_default()
    }
}

/// Dónde está en la textura cada cara de cada cubo: hueso, cubo y cara.
pub struct Sheet {
    pub size: [usize; 2],
    pub places: HashMap<(usize, usize, Face), [usize; 4]>,
    /// Un dibujo por momento de la animación.
    pub frames: Vec<Picture>,
    pub density: f32,
}

impl Sheet {
    /// Todos los momentos en un solo dibujo, uno debajo de otro.
    pub fn film(&self) -> Picture {
        let mut all = Picture { w: self.size[0], h: self.size[1] * self.frames.len(), px: Vec::with_capacity(self.size[0] * self.size[1] * self.frames.len()) };
        self.frames.iter().for_each(|f| all.px.extend_from_slice(&f.px));
        all
    }
}

/// Cuánto miden las caras de un cubo, en píxeles.
fn face_size(face: Face, size: V3, density: f32) -> [usize; 2] {
    let [x, y, z] = size.map(|s| if s > 0.0 { (s * density).round().max(1.0) as usize } else { 0 });
    match face {
        Face::North | Face::South => [x, y],
        Face::East | Face::West => [z, y],
        Face::Up | Face::Down => [x, z],
    }
}

/// El punto del modelo que cae en un sitio (0–1) de una cara.
pub(crate) fn on_face(face: Face, o: V3, s: V3, u: f32, v: f32) -> V3 {
    let (x, y, z) = (|t: f32| o[0] + s[0] * t, |t: f32| o[1] + s[1] * t, |t: f32| o[2] + s[2] * t);
    match face {
        Face::North => [x(u), y(1.0 - v), z(0.0)],
        Face::South => [x(1.0 - u), y(1.0 - v), z(1.0)],
        Face::East => [x(1.0), y(1.0 - v), z(u)],
        Face::West => [x(0.0), y(1.0 - v), z(1.0 - u)],
        Face::Up => [x(u), y(1.0), z(1.0 - v)],
        Face::Down => [x(u), y(0.0), z(1.0 - v)],
    }
}

impl Model {
    /// Pinta todas las caras y las coloca juntas en una textura.
    pub fn paint(&self, density: f32, frames: usize) -> Sheet {
        let mut faces: Vec<((usize, usize, Face), [usize; 2])> = Vec::new();
        for (b, bone) in self.bones.iter().enumerate() {
            for (c, cube) in bone.cubes.iter().enumerate() {
                for face in Face::ALL.into_iter().filter(|f| cube.has(*f)) {
                    let size = face_size(face, cube.size, density);
                    if size[0] > 0 && size[1] > 0 {
                        faces.push(((b, c, face), size));
                    }
                }
            }
        }
        // Primero se pintan: las caras iguales comparten sitio.
        let draw = |(b, c, face): (usize, usize, Face), [w, h]: [usize; 2], time: f32| -> Vec<Rgba> {
            let cube = &self.bones[b].cubes[c];
            (0..w * h)
                .map(|i| {
                    let (x, y) = (i % w, i / w);
                    let at = on_face(face, cube.origin, cube.size, (x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32);
                    (cube.paint)(&Spot { face, x: x as i32, y: y as i32, w: w as i32, h: h as i32, at, time })
                })
                .collect()
        };
        let mut unique: Vec<([usize; 2], Vec<Vec<Rgba>>)> = Vec::new();
        let mut seen: HashMap<([usize; 2], Vec<Vec<Rgba>>), usize> = HashMap::new();
        let mut which = Vec::with_capacity(faces.len());
        let one = |i: usize| -> Vec<Vec<Rgba>> { (0..frames.max(1)).map(|f| draw(faces[i].0, faces[i].1, f as f32 / frames.max(1) as f32)).collect() };
        // Un solo dibujo sale antes sin repartirlo.
        let arts = if frames > 1 { crate::spread(faces.len(), one) } else { (0..faces.len()).map(one).collect() };
        for ((_, size), art) in faces.iter().zip(arts) {
            let i = *seen.entry((*size, art.clone())).or_insert_with(|| {
                unique.push((*size, art));
                unique.len() - 1
            });
            which.push(i);
        }
        // Estanterías: las más altas primero.
        let mut order: Vec<usize> = (0..unique.len()).collect();
        order.sort_by_key(|i| (std::cmp::Reverse(unique[*i].0[1]), std::cmp::Reverse(unique[*i].0[0])));
        let area: usize = unique.iter().map(|u| u.0[0] * u.0[1]).sum();
        let widest = unique.iter().map(|u| u.0[0]).max().unwrap_or(1);
        let width = ((area as f32).sqrt() * 1.1).max(widest as f32).max(16.0) as usize;
        let width = width.next_multiple_of(16);
        let (mut x, mut y, mut tall) = (0, 0, 0);
        let mut spots = vec![[0usize; 4]; unique.len()];
        for i in order {
            let [w, h] = unique[i].0;
            if x + w > width {
                (x, y, tall) = (0, y + tall, 0);
            }
            spots[i] = [x, y, w, h];
            x += w;
            tall = tall.max(h);
        }
        let size = [width, (y + tall).next_multiple_of(16).max(16)];
        let pictures = (0..frames.max(1))
            .map(|f| {
                let mut p = Picture::new(size[0], size[1]);
                for (i, (_, art)) in unique.iter().enumerate() {
                    let [x, y, w, h] = spots[i];
                    for row in 0..h {
                        let from = (y + row) * size[0] + x;
                        p.px[from..from + w].copy_from_slice(&art[f][row * w..(row + 1) * w]);
                    }
                }
                p
            })
            .collect();
        Sheet { size, places: faces.iter().zip(which).map(|((k, _), i)| (*k, spots[i])).collect(), frames: pictures, density }
    }

    /// El modelo en el formato del juego.
    pub fn geometry(&self, id: &str, sheet: &Sheet) -> Value {
        // Por un solo número roto el juego descarta el archivo entero y, sin sus modelos,
        // deja de dibujar al jugador: ese cubo se queda fuera.
        let cubes = |i: usize| -> Vec<Value> {
            let sound = self.bones[i].cubes.iter().enumerate().filter(|(_, c)| c.sound());
            sound
                .map(|(j, c)| {
                    let uv: serde_json::Map<String, Value> = Face::ALL
                        .iter()
                        .filter_map(|f| sheet.places.get(&(i, j, *f)).map(|[x, y, w, h]| (f.name().to_string(), json!({ "uv": [x, y], "uv_size": [w, h] }))))
                        .collect();
                    let mut cube = json!({ "origin": c.origin.map(tidy), "size": c.size.map(tidy), "uv": uv });
                    if c.inflate != 0.0 {
                        cube["inflate"] = json!(tidy(c.inflate));
                    }
                    if c.rotation != [0.0; 3] {
                        (cube["pivot"], cube["rotation"]) = (json!(c.pivot.map(tidy)), json!(c.rotation.map(tidy)));
                    }
                    cube
                })
                .collect()
        };
        Model::shape(id, sheet.size, &self.bones.iter().collect::<Vec<_>>(), cubes)
    }

    /// Unos huesos con sus cubos, y los del jugador de los que cuelgan, como los quiere el
    /// juego.
    pub(crate) fn shape(id: &str, size: [usize; 2], own: &[&Bone], cubes: impl Fn(usize) -> Vec<Value>) -> Value {
        let mut needed: Vec<&str> = Vec::new();
        for bone in own {
            let mut at = bone.parent.as_str();
            while let Some((name, up, _)) = SKELETON.iter().find(|s| s.0 == at) {
                if !needed.contains(name) {
                    needed.push(name);
                }
                at = up;
            }
        }
        let mut bones: Vec<Value> = Vec::new();
        for (name, up, pivot) in SKELETON.iter().filter(|s| needed.contains(&s.0)) {
            let mut b = json!({ "name": name, "pivot": pivot });
            if !up.is_empty() {
                b["parent"] = json!(up);
            }
            bones.push(b);
        }
        for (i, bone) in own.iter().enumerate() {
            let mut b = json!({ "name": bone.name, "pivot": bone.pivot.map(tidy) });
            // Sin padre: va por libre, como las mascotas.
            if !bone.parent.is_empty() {
                b["parent"] = json!(bone.parent);
            }
            if bone.rotation != [0.0; 3] {
                b["rotation"] = json!(bone.rotation.map(tidy));
            }
            let all = cubes(i);
            if !all.is_empty() {
                b["cubes"] = json!(all);
            }
            bones.push(b);
        }
        json!({
            "description": { "identifier": id, "texture_width": size[0], "texture_height": size[1], "visible_bounds_width": 8, "visible_bounds_height": 7, "visible_bounds_offset": [0, 1.5, 0] },
            "bones": bones,
        })
    }

    /// Los movimientos de sus huesos, para el archivo de animaciones.
    pub fn motions(&self) -> serde_json::Map<String, Value> {
        let part = |texts: &[String; 3], empty: f32| -> Value {
            texts.iter().map(|t| if t.is_empty() { json!(empty) } else { t.parse::<f32>().map_or_else(|_| json!(t), |n| json!(n)) }).collect()
        };
        let mut out = serde_json::Map::new();
        for bone in self.bones.iter().filter(|b| !b.motion.is_still()) {
            let mut m = serde_json::Map::new();
            for (key, texts, empty) in [("rotation", &bone.motion.rotation, 0.0), ("position", &bone.motion.position, 0.0), ("scale", &bone.motion.scale, 1.0)] {
                if texts.iter().any(|t| !t.is_empty()) {
                    m.insert(key.into(), part(texts, empty));
                }
            }
            out.insert(bone.name.clone(), Value::Object(m));
        }
        out
    }
}

/// Números cortos en los archivos.
pub(crate) fn tidy(v: f32) -> f64 {
    (f64::from(v) * 1000.0).round() / 1000.0
}

/// Los movimientos de un modelo, ya leídos, para la vista previa.
#[derive(Default)]
pub struct Moves {
    bones: Vec<Option<[[Option<Script>; 3]; 3]>>,
    before: Vec<Script>,
    /// De cada dibujo de luz: lo que se corre, lo que alumbra y su color.
    lights: Vec<[Option<Script>; 6]>,
}

impl Moves {
    pub fn new(model: &Model, names: &mut Names) -> Result<Moves, String> {
        let mut bones = Vec::new();
        for b in &model.bones {
            if b.motion.is_still() {
                bones.push(None);
                continue;
            }
            let mut read = |texts: &[String; 3]| -> Result<[Option<Script>; 3], String> {
                let mut out = [None, None, None];
                for (o, t) in out.iter_mut().zip(texts) {
                    if !t.is_empty() {
                        *o = Some(Script::new(t, names).map_err(|e| format!("{}: {e}", b.name))?);
                    }
                }
                Ok(out)
            };
            bones.push(Some([read(&b.motion.rotation)?, read(&b.motion.position)?, read(&b.motion.scale)?]));
        }
        let before = model.before.iter().map(|t| Script::new(t, names)).collect::<Result<_, _>>()?;
        let mut lights = Vec::new();
        for g in &model.lights {
            let mut all: [Option<Script>; 6] = Default::default();
            for (o, t) in all.iter_mut().zip(g.slide.iter().chain([&g.power]).chain(&g.hue)).filter(|(_, t)| !t.is_empty()) {
                *o = Some(Script::new(t, names).map_err(|e| format!("luz: {e}"))?);
            }
            lights.push(all);
        }
        Ok(Moves { bones, before, lights })
    }

    /// Cuánto se corre ahora un dibujo de luz, y su color y lo que alumbra.
    pub fn light(&self, i: usize, values: &Values) -> ([f32; 2], [f32; 4]) {
        let Some(all) = self.lights.get(i) else { return ([0.0; 2], [1.0; 4]) };
        let at = |k: usize, or: f32| all[k].as_ref().map_or(or, |s| s.value(values));
        ([at(0, 0.0), at(1, 0.0)], [at(3, 1.0), at(4, 1.0), at(5, 1.0), at(2, 1.0)])
    }

    /// Ese hueso no se mueve por su cuenta.
    pub fn is_still(&self, bone: usize) -> bool {
        !matches!(self.bones.get(bone), Some(Some(_)))
    }

    /// Las cuentas propias de este fotograma.
    pub fn prepare(&self, values: &mut Values) {
        for s in &self.before {
            s.run(values);
        }
    }

    /// Giro, desplazamiento y escala de un hueso ahora.
    pub fn of(&self, bone: usize, values: &Values) -> [V3; 3] {
        let mut out = [[0.0; 3], [0.0; 3], [1.0; 3]];
        if let Some(Some(all)) = self.bones.get(bone) {
            for (o, scripts) in out.iter_mut().zip(all) {
                for (v, s) in o.iter_mut().zip(scripts) {
                    if let Some(s) = s {
                        *v = s.value(values);
                    }
                }
            }
        }
        out
    }
}
