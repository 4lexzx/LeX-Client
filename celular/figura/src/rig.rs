//! Un modelo como lo quiere la tarjeta gráfica: sus caras, quietas y cada una respecto a su
//! hueso, se le dan una sola vez, y en cada imagen solo dónde está cada hueso. Es lo mismo que
//! hace `lex_cosmetics::draw::Figure`, que mueve cara por cara; una prueba vigila que dé igual.

use lex_cosmetics::draw::{Figure, Look, Pose, Quad};
use lex_cosmetics::model::{ACROSS, Model, Moves, SKELETON, Sheet, V3};
use lex_cosmetics::molang::Values;

/// Un hueso en este momento: las tres filas de su matriz.
pub type Now = [[f32; 4]; 3];

/// Huesos que caben en cada modelo.
pub const MOST: usize = 128;

/// De quién cuelga un hueso.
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
}

pub struct Rig {
    parts: Vec<Part>,
    moves: Moves,
    /// Sus caras, respecto a su hueso, y cuál es.
    pub faces: Vec<(Quad, usize)>,
}

/// El juego mira los modelos con la X al revés.
fn flip(p: V3) -> V3 {
    [-p[0], p[1], p[2]]
}

/// El cuerpo del jugador con cada hueso girado y desplazado así.
pub fn body(stance: impl Fn(&str) -> [V3; 2]) -> [Pose; SKELETON.len()] {
    let mut body = [Pose::HOME; SKELETON.len()];
    for (i, (name, up, pivot)) in SKELETON.iter().enumerate() {
        let parent = SKELETON[..i].iter().position(|b| b.0 == *up).map_or(Pose::HOME, |j| body[j]);
        let [turn, shift] = stance(name);
        body[i] = parent.then(Pose::moved(flip(shift))).then(Pose::around(flip(*pivot), Pose::turned(turn)));
    }
    body
}

fn rows(pose: Pose) -> Now {
    let home = pose.at([0.0; 3]);
    let [x, y, z] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(|to| pose.at(to));
    std::array::from_fn(|k| [x[k] - home[k], y[k] - home[k], z[k] - home[k], home[k]])
}

impl Rig {
    pub fn new(model: &Model, sheet: &Sheet, moves: Moves) -> Rig {
        // Con cada hueso suelto y en su sitio, las caras salen respecto a él, por orden.
        let mut loose = model.clone();
        for b in &mut loose.bones {
            (b.parent, b.pivot, b.rotation) = (String::new(), [0.0; 3], [0.0; 3]);
        }
        let mut faces = Vec::with_capacity(sheet.places.len());
        Figure::new(&loose, sheet, Moves::default()).pose(&Values::default(), &|_| [[0.0; 3]; 2], 0, &mut faces);
        let mut each = vec![0; model.bones.len()];
        for (bone, ..) in sheet.places.keys() {
            each[*bone] += 1;
        }
        let whose = each.iter().enumerate().flat_map(|(bone, n)| std::iter::repeat_n(bone, *n));
        let faces = faces.into_iter().zip(whose).filter(|(q, _)| q.look != Look::Empty).collect();
        let part = |(i, bone): (usize, &lex_cosmetics::model::Bone)| {
            let own = model.bones[..i].iter().position(|b| b.name == bone.parent).map(Parent::Part);
            let pivot = flip(bone.pivot);
            Part {
                parent: own.or_else(|| SKELETON.iter().position(|b| b.0 == bone.parent).map(Parent::Body)).unwrap_or(Parent::Home),
                pivot,
                turn: bone.rotation,
                still: moves.is_still(i).then(|| Pose::around(pivot, Pose::turned(bone.rotation))),
            }
        };
        Rig { parts: model.bones.iter().enumerate().take(MOST).map(part).collect(), moves, faces }
    }

    /// Dónde está cada hueso ahora.
    pub fn pose(&self, values: &Values, body: &[Pose], out: &mut [Now]) {
        let mut poses: Vec<Pose> = Vec::with_capacity(self.parts.len());
        for (i, part) in self.parts.iter().enumerate() {
            let parent = match part.parent {
                Parent::Home => Pose::HOME,
                Parent::Body(j) => body[j],
                Parent::Part(j) => poses[j],
            };
            let (own, seen) = part.still.map_or_else(
                || {
                    let [turn, shift, scale] = self.moves.of(i, values);
                    let turn = std::array::from_fn(|k| part.turn[k] + turn[k]);
                    let own = Pose::moved([-shift[0] * ACROSS, shift[1], shift[2]]).then(Pose::around(part.pivot, Pose::turned(turn).then(Pose::scaled(scale))));
                    (own, scale.iter().all(|s| s.abs() >= 0.001))
                },
                |own| (own, true),
            );
            let pose = parent.then(own);
            poses.push(pose);
            // Todo en un punto: no se pinta nada.
            out[i] = if seen { rows(pose) } else { [[0.0; 4]; 3] };
        }
    }
}

/// Dónde queda ahora algo de ese hueso.
pub fn put(bone: &Now, p: V3) -> V3 {
    bone.map(|r| r[0] * p[0] + r[1] * p[1] + r[2] * p[2] + r[3])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actor::SLOTS;
    use lex_cosmetics::catalog;
    use lex_cosmetics::molang::{Names, Script};

    /// Con cualquier cosa puesta y en cualquier postura, cada cara está donde la pone el otro.
    #[test]
    fn every_face_is_where_the_other_puts_it() {
        let stance = |bone: &str| -> [V3; 2] {
            let n = bone.len() as f32;
            [[n * 7.0, n * -3.0, n], [n * 0.3, n, 0.0]]
        };
        for item in SLOTS.into_iter().flat_map(catalog::of) {
            let built = item.build();
            assert!(built.model.bones.len() <= MOST, "{} tiene {} huesos", item.id, built.model.bones.len());
            let (mut names, mut values) = (Names::default(), Values::default());
            let [one, two] = [(); 2].map(|()| Moves::new(&built.model, &mut names).unwrap());
            // Algo distinto de cero en todo lo que se use.
            for (i, n) in ["query.life_time", "query.modified_distance_moved", "query.ground_speed", "variable.lex_t", "variable.lex_g"].into_iter().enumerate() {
                Script::new(&format!("{n} = {}", 0.37 + i as f32 * 1.3), &mut names).unwrap().run(&mut values);
            }
            let (rig, figure) = (Rig::new(&built.model, &built.sheet, one), Figure::new(&built.model, &built.sheet, two));
            let mut now = vec![[[f32::NAN; 4]; 3]; MOST];
            rig.pose(&values, &body(stance), &mut now);
            let mut all = Vec::new();
            figure.pose(&values, &stance, 0, &mut all);
            all.retain(|q| q.look != Look::Empty);
            let mut others = all.iter().peekable();
            for (q, bone) in &rig.faces {
                let same = |other: &&Quad| {
                    let near = q.corners().iter().zip(other.corners()).all(|(p, o)| put(&now[*bone], *p).iter().zip(o).all(|(a, b)| (a - b).abs() < 0.004 + b.abs() * 1e-4));
                    near && q.uv == other.uv && q.look == other.look && q.glow == other.glow
                };
                // Lo que ahora no se ve, el otro ni lo da.
                assert!(others.next_if(same).is_some() || now[*bone] == [[0.0; 4]; 3], "{}: {q:?} {:?}", item.id, others.peek());
            }
            assert_eq!(others.count(), 0, "{}", item.id);
        }
    }
}
