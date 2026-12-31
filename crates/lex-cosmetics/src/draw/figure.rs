//! Un modelo preparado para verlo moverse: lo que no cambia de una imagen a otra
//! ya está hecho.

use std::collections::HashMap;
use std::ops::Range;

use super::{Four, Look, Mix, Pose, Quad, Sprite, Stance, flip};
use crate::model::{ACROSS, Face, Model, Moves, SKELETON, Sheet, V3};
use crate::molang::Values;

/// De quién cuelga un hueso.
#[derive(Clone, Copy)]
enum Parent {
    Home,
    /// Del cuerpo del jugador.
    Body(usize),
    /// De otro del mismo modelo.
    Part(usize),
}

struct Part {
    parent: Parent,
    pivot: V3,
    turn: V3,
    /// Su sitio, si no se mueve por su cuenta.
    still: Option<Pose>,
    glow: bool,
    sides: Range<usize>,
    rays: Range<usize>,
}

/// Una cara, respecto a su hueso.
struct Side {
    at: Four,
    uv: [f32; 4],
    look: Look,
    /// Es de algo cerrado: 1, o -1 la de abajo, que tiene las esquinas al revés.
    closed: i8,
}

/// Una cara de luz, respecto a su hueso.
struct Ray {
    at: Four,
    light: usize,
    /// Qué parte de su dibujo lleva, de 0 a 1.
    uv: [f32; 4],
}

/// Un dibujo de luz: cuánto mide y si se suma a lo de detrás.
struct Lamp {
    size: [f32; 2],
    mix: Mix,
}

pub struct Figure {
    parts: Vec<Part>,
    sides: Vec<Side>,
    rays: Vec<Ray>,
    lamps: Vec<Lamp>,
    moves: Moves,
}

/// Las esquinas de una cara de una caja: arriba a la izquierda, arriba a la derecha, abajo a
/// la derecha y abajo a la izquierda.
fn corners(face: Face, [x0, y0, z0]: V3, [x1, y1, z1]: V3) -> [V3; 4] {
    match face {
        Face::North => [[x0, y1, z0], [x1, y1, z0], [x1, y0, z0], [x0, y0, z0]],
        Face::South => [[x1, y1, z1], [x0, y1, z1], [x0, y0, z1], [x1, y0, z1]],
        Face::East => [[x1, y1, z0], [x1, y1, z1], [x1, y0, z1], [x1, y0, z0]],
        Face::West => [[x0, y1, z1], [x0, y1, z0], [x0, y0, z0], [x0, y0, z1]],
        Face::Up => [[x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0]],
        Face::Down => [[x0, y0, z1], [x1, y0, z1], [x1, y0, z0], [x0, y0, z0]],
    }
}

impl Figure {
    pub fn new(model: &Model, sheet: &Sheet, moves: Moves) -> Figure {
        // Muchas caras comparten dibujo.
        let mut looks: HashMap<[usize; 4], Look> = HashMap::new();
        let (mut parts, mut sides, mut rays) = (Vec::with_capacity(model.bones.len()), Vec::new(), Vec::new());
        for (i, bone) in model.bones.iter().enumerate() {
            let own = |name: &str| model.bones[..i].iter().position(|b| b.name == name).map(Parent::Part);
            let body = |name: &str| SKELETON.iter().position(|b| b.0 == name).map(Parent::Body);
            let from = sides.len();
            for (c, cube) in bone.cubes.iter().enumerate() {
                let turn = (cube.rotation != [0.0; 3]).then(|| Pose::around(flip(cube.pivot), Pose::turned(cube.rotation)));
                let (low, high): (V3, V3) = (cube.origin.map(|v| v - cube.inflate), std::array::from_fn(|k| cube.origin[k] + cube.size[k] + cube.inflate));
                let first = sides.len();
                for face in Face::ALL {
                    let Some(&place) = sheet.places.get(&(i, c, face)) else { continue };
                    let corners = corners(face, low, high).map(|p| turn.map_or(flip(p), |t| t.at(flip(p))));
                    let [x, y, w, h] = place;
                    sides.push(Side { at: Quad::sides(corners), uv: [x, y, x + w, y + h].map(|v| v as f32), look: *looks.entry(place).or_insert_with(|| look(sheet, place)), closed: if face == Face::Down { -1 } else { 1 } });
                }
                // Con sus seis caras y sin agujeros, por dentro no se ve nada.
                let all = &mut sides[first..];
                if all.len() != Face::ALL.len() || all.iter().any(|s: &Side| s.look != Look::Full) {
                    all.iter_mut().for_each(|s| s.closed = 0);
                }
            }
            let before = rays.len();
            for p in &bone.panes {
                let turn = Pose::around(flip(p.pivot), Pose::turned(p.rotation));
                let mut c = corners(p.face, p.origin, std::array::from_fn(|k| p.origin[k] + p.size[k])).map(|p| turn.at(flip(p)));
                // Al revés, como en un espejo: se cambian las esquinas y no el dibujo.
                let [mut u0, mut v0, mut u1, mut v1] = p.uv;
                if u0 > u1 {
                    (u0, u1, c) = (u1, u0, [c[1], c[0], c[3], c[2]]);
                }
                if v0 > v1 {
                    (v0, v1, c) = (v1, v0, [c[3], c[2], c[1], c[0]]);
                }
                rays.push(Ray { at: Quad::sides(c), light: p.light, uv: [u0, v0, u1, v1] });
            }
            parts.push(Part {
                parent: own(&bone.parent).or_else(|| body(&bone.parent)).unwrap_or(Parent::Home),
                pivot: flip(bone.pivot),
                turn: bone.rotation,
                still: moves.is_still(i).then(|| Pose::around(flip(bone.pivot), Pose::turned(bone.rotation))),
                glow: bone.glow,
                sides: from..sides.len(),
                rays: before..rays.len(),
            });
        }
        let lamps = model.lights.iter().map(|g| Lamp { size: g.size.map(|v| v as f32), mix: if g.adds { Mix::Glow } else { Mix::Soft } }).collect();
        Figure { parts, sides, rays, lamps, moves }
    }

    /// Sus caras en este momento, con el cuerpo en esa postura, y las de luz aparte. Lleva
    /// dos números: su textura y la hoja de su primer dibujo de luz.
    pub fn pose(&self, values: &Values, stance: Stance, [texture, art]: [usize; 2], out: &mut Vec<Quad>, lit: &mut Vec<Sprite>) {
        let now: Vec<([f32; 2], [f32; 4])> = (0..self.lamps.len()).map(|i| self.moves.light(i, values)).collect();
        let mut body = [Pose::HOME; SKELETON.len()];
        for (i, (name, up, pivot)) in SKELETON.iter().enumerate() {
            let parent = SKELETON[..i].iter().position(|b| b.0 == *up).map_or(Pose::HOME, |j| body[j]);
            let [turn, shift] = stance(name);
            body[i] = parent.then(Pose::moved(flip(shift))).then(Pose::around(flip(*pivot), Pose::turned(turn)));
        }
        let mut poses: Vec<Pose> = Vec::with_capacity(self.parts.len());
        for (i, part) in self.parts.iter().enumerate() {
            let parent = match part.parent {
                Parent::Home => Pose::HOME,
                Parent::Body(j) => body[j],
                Parent::Part(j) => poses[j],
            };
            let (own, seen) = match part.still {
                Some(own) => (own, true),
                None => {
                    let [turn, shift, scale] = self.moves.of(i, values);
                    let turn = std::array::from_fn(|k| part.turn[k] + turn[k]);
                    let own = Pose::moved([-shift[0] * ACROSS, shift[1], shift[2]]).then(Pose::around(part.pivot, Pose::turned(turn).then(Pose::scaled(scale))));
                    (own, scale.iter().all(|s| s.abs() >= 0.001))
                }
            };
            let pose = parent.then(own);
            poses.push(pose);
            if !seen {
                continue;
            }
            let side = if pose.mirrored() { -1 } else { 1 };
            out.extend(self.sides[part.sides.clone()].iter().map(|s| Quad {
                at: pose.four(&s.at),
                uv: s.uv,
                texture,
                glow: part.glow,
                look: s.look,
                closed: s.closed * side,
            }));
            for r in &self.rays[part.rays.clone()] {
                let (at, Lamp { size: [w, h], mix }, (slide, tint)) = (pose.four(&r.at), &self.lamps[r.light], now[r.light]);
                let [u, v] = slide.map(|s| s.rem_euclid(1.0));
                let [u0, v0, u1, v1] = r.uv;
                // También ocupa sitio: así la cámara lo tiene en cuenta.
                let quad = Quad { at, uv: [0.0; 4], texture, glow: true, look: Look::Empty, closed: 0 };
                lit.push(Sprite { corners: quad.corners(), art: art + r.light, uv: [(u0 + u) * w, (v0 + v) * h, (u1 + u) * w, (v1 + v) * h], tint, mix: *mix });
                out.push(quad);
            }
        }
    }
}

/// Cómo es de opaco un trozo de la textura, en todos sus dibujos.
fn look(sheet: &Sheet, [x, y, w, h]: [usize; 4]) -> Look {
    let (mut some, mut holes) = (false, false);
    for f in &sheet.frames {
        for row in y..y + h {
            for px in f.px.get(row * f.w + x..row * f.w + x + w).unwrap_or(&[]) {
                match px[3] {
                    255 => some = true,
                    0 => holes = true,
                    _ => return Look::Lit,
                }
            }
        }
    }
    match (some, holes) {
        (true, false) => Look::Full,
        (true, true) => Look::Cut,
        _ => Look::Empty,
    }
}
