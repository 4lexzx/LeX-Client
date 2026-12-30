//! El personaje con lo que lleva puesto, moviéndose: dónde está cada hueso en cada momento, para
//! que lo pinte la tarjeta gráfica. Se mueve igual que el de los menús (`lex_cosmetics::stage`),
//! que se pinta con el procesador; una prueba vigila que siga siendo así.

use lex_cosmetics::catalog::{self, Slot};
use lex_cosmetics::draw::Quad;
use lex_cosmetics::model::{Moves, Picture, Sheet, V3};
use lex_cosmetics::molang::{Names, Script, Values};
use lex_cosmetics::pets::brain::Sight;
use lex_cosmetics::pets::rig::{COUNT, Puppet, X, Y, Z};
use lex_cosmetics::stage::{Doing, Skin};
use lex_cosmetics::{body, capes, motion};

use crate::rig::{self, MOST, Now, Rig};

/// Lo que se puede llevar puesto sin hacer nada.
pub const SLOTS: [Slot; 6] = [Slot::Cape, Slot::Wings, Slot::Pet, Slot::Head, Slot::Body, Slot::Aura];

/// El cuerpo, o algo puesto.
struct Piece {
    rig: Rig,
    sheet: Sheet,
    fps: f32,
    before: Vec<Script>,
}

/// Lo que se cuenta en cada paso a quien se mueve, por orden.
const TOLD: [&str; 17] = [
    "query.delta_time",
    "query.life_time",
    "query.time_of_day",
    "query.ground_speed",
    "query.vertical_speed",
    "query.yaw_speed",
    "query.is_sneaking",
    "query.is_on_ground",
    "query.modified_distance_moved",
    "query.is_swimming",
    "query.is_crawling",
    "query.is_sleeping",
    "query.is_riding",
    "query.target_x_rotation",
    "query.target_y_rotation",
    "query.body_y_rotation",
    "variable.attack_time",
];

pub struct Actor {
    values: Values,
    script: Vec<Script>,
    told: [usize; TOLD.len()],
    /// Dónde se dice desde dónde se le mira.
    eye: [usize; 2],
    pieces: Vec<Piece>,
    /// La mascota y dónde va cada valor de su postura.
    friend: Option<(Puppet, Vec<usize>)>,
    time: f32,
    moved: f32,
    /// Cuánto corre: se empieza y se acaba con suavidad.
    go: f32,
    height: f32,
    /// Hacia dónde mira la cabeza, en grados: abajo y a un lado.
    pub look: [f32; 2],
    /// Acaba de pasar algo que celebrar.
    pub cheer: bool,
    /// Los huesos en la última postura: sitio para `MOST` por pieza.
    pub bones: Vec<Now>,
}

impl Actor {
    pub fn new(skin: &Skin, worn: &[(Slot, usize)]) -> Actor {
        let (mut names, mut values) = (Names::default(), Values::default());
        for line in motion::start().iter().chain(&capes::start()).chain(&Slot::ALL.into_iter().flat_map(catalog::start).collect::<Vec<_>>()) {
            if let Ok(s) = Script::new(line, &mut names) {
                s.run(&mut values);
            }
        }
        // La tela solo hace falta si la hay.
        let cloth = if worn.iter().any(|w| w.0 == Slot::Cape) { capes::physics() } else { Default::default() };
        let script = motion::each_frame().iter().chain(&cloth).filter_map(|l| Script::new(l, &mut names).ok()).collect();
        let (model, sheet) = body::player(&skin.picture, skin.slim);
        let mut pieces = vec![Piece { rig: Rig::new(&model, &sheet, Moves::default()), sheet, fps: 0.0, before: Vec::new() }];
        let mut friend = None;
        for slot in SLOTS {
            let item = worn.iter().find(|w| w.0 == slot).and_then(|w| catalog::of(slot).get(w.1));
            let on = names.place(&format!("variable.lex_i{}", slot.index()));
            values.set(on, f32::from(item.is_some()));
            let Some(built) = item.map(|i| i.build()) else { continue };
            if let Some(p) = built.pet {
                friend = Some((Puppet::new(p.temper, p.rig, 77), (0..COUNT).map(|i| names.place(&format!("variable.lex_q{i}"))).collect()));
            }
            let before = catalog::each_frame(slot).iter().chain(&built.model.before).filter_map(|l| Script::new(l, &mut names).ok()).collect();
            let rig = Rig::new(&built.model, &built.sheet, Moves::new(&built.model, &mut names).unwrap_or_default());
            pieces.push(Piece { rig, sheet: built.sheet, fps: built.fps, before });
        }
        for slot in Slot::ALL.into_iter().filter(|s| !SLOTS.contains(s)) {
            let off = names.place(&format!("variable.lex_i{}", slot.index()));
            values.set(off, 0.0);
        }
        // Lo recién puesto enseña pronto lo suyo.
        let soon = names.place("variable.lex_st");
        if worn.iter().any(|w| w.0 == Slot::Wings) {
            values.set(soon, -1.2);
        }
        let hurt = names.place("variable.lex_hu");
        values.set(hurt, 0.0);
        let told = TOLD.map(|n| names.place(n));
        let eye = ["variable.lex_mx", "variable.lex_my"].map(|n| names.place(n));
        let bones = vec![[[0.0; 4]; 3]; pieces.len() * MOST];
        Actor { values, script, told, eye, pieces, friend, time: 0.0, moved: 0.0, go: 0.0, height: 0.0, look: [0.0; 2], cheer: false, bones }
    }

    /// Un paso de `dt` segundos, a `height` bloques del suelo.
    pub fn step(&mut self, dt: f32, d: Doing, height: f32) {
        self.height = height;
        self.time += dt;
        self.moved += d.speed * dt;
        self.go += ((d.speed / 5.6).min(1.2) - self.go) * (dt * 9.0).min(1.0);
        let day = (0.42 + self.time / 1200.0).fract();
        let ground = f32::from(!d.air);
        for (at, v) in self.told.iter().zip([dt, self.time, day, d.speed, d.up, 0.0, 0.0, ground, self.moved, 0.0, 0.0, 0.0, 0.0, self.look[0], self.look[1], 0.0, 0.0]) {
            self.values.set(*at, v);
        }
        for s in self.script.iter().chain(self.pieces.iter().flat_map(|p| &p.before)) {
            s.run(&mut self.values);
        }
        if let Some((puppet, places)) = &mut self.friend {
            puppet.step(&Sight { dt, step: [0.0, 0.0, d.speed * dt], ground: !d.air, cheer: std::mem::take(&mut self.cheer), ..Default::default() });
            for (at, v) in places.iter().zip(puppet.shown) {
                self.values.set(*at, v);
            }
        }
    }

    /// La postura de ahora, si se le mira desde ahí: hay cosas que siempre te dan la cara.
    pub fn pose(&mut self, yaw: f32, pitch: f32) {
        let yaw = (yaw + 900.0).rem_euclid(360.0) - 180.0;
        for (at, v) in self.eye.into_iter().zip([pitch, yaw]) {
            self.values.set(at, v);
        }
        let swing = (self.moved * 38.17_f32.to_radians()).cos() * self.go * 62.0;
        // De pie los brazos respiran.
        let (calm, rock) = ((self.time * 1.8).sin() * 1.6 + 1.6, (self.time * 1.34).sin() * 2.2);
        let (up, look) = (self.height * 16.0, self.look);
        let body = rig::body(|bone| -> [V3; 2] {
            match bone {
                "root" => [[0.0; 3], [0.0, up, 0.0]],
                "head" => [[look[0], look[1], 0.0], [0.0; 3]],
                "rightArm" => [[swing + rock, 0.0, calm], [0.0; 3]],
                "leftArm" => [[-(swing + rock), 0.0, -calm], [0.0; 3]],
                "rightLeg" => [[-swing, 0.0, 0.0], [0.0; 3]],
                "leftLeg" => [[swing, 0.0, 0.0], [0.0; 3]],
                _ => [[0.0; 3]; 2],
            }
        });
        for (p, out) in self.pieces.iter().zip(self.bones.chunks_mut(MOST)) {
            p.rig.pose(&self.values, &body, out);
        }
    }

    /// Las caras de cada pieza, respecto a su hueso, y cuál es.
    pub fn faces(&self) -> impl Iterator<Item = &[(Quad, usize)]> {
        self.pieces.iter().map(|p| p.rig.faces.as_slice())
    }
    /// Todas en su sitio, como están en la última postura.
    pub fn quads(&self) -> impl Iterator<Item = Quad> {
        self.faces().zip(self.bones.chunks(MOST)).enumerate().flat_map(|(texture, (faces, bones))| {
            faces.iter().map(move |(q, bone)| {
                let c = q.corners().map(|p| rig::put(&bones[*bone], p));
                Quad { at: std::array::from_fn(|k| c.map(|p| p[k])), texture, ..q.clone() }
            })
        })
    }

    /// Las texturas de cada pieza, una por dibujo de su animación.
    pub fn sheets(&self) -> impl Iterator<Item = &[Picture]> {
        self.pieces.iter().map(|p| p.sheet.frames.as_slice())
    }
    /// Qué dibujo de su animación le toca ahora a cada una.
    pub fn frame(&self, piece: usize) -> usize {
        let p = &self.pieces[piece];
        (self.time * p.fps) as usize % p.sheet.frames.len()
    }

    /// Sobre qué punto del suelo está la mascota y a qué altura, en unidades del modelo.
    pub fn friend(&self) -> Option<([f32; 2], f32)> {
        self.friend.as_ref().map(|(p, _)| ([-p.shown[X], p.shown[Z]], p.shown[Y].max(0.0)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lex_cosmetics::draw::{Canvas, Scene, View};
    use lex_cosmetics::stage::{Act, Stage};

    /// Haga lo que haga y lleve lo que lleve, se ve como el de los menús.
    #[test]
    fn it_moves_like_the_one_in_the_menus() {
        let skin = Skin::default();
        for slot in SLOTS {
            let all = catalog::of(slot).len();
            for i in (0..all).step_by((all / 5).max(1)) {
                let (mut stage, mut actor) = (Stage::new(&skin), Actor::new(&skin, &[(slot, i)]));
                stage.wear(slot, Some(i));
                // Sin sombras: de la luz se encarga cada uno.
                stage.light = 1.0;
                let view = View { yaw: 31.0, pitch: -7.0, center: [0.0, 17.0, 0.0], zoom: 3.0 };
                for (act, seconds) in [(Act::Still, 1.5), (Act::Run, 0.7), (Act::Jump, 1.0), (Act::Still, 0.6)] {
                    for n in 0..(seconds * 60.0) as usize {
                        let (d, height) = act.at(n as f32 / 60.0);
                        stage.step(1.0 / 60.0, d, height);
                        actor.step(1.0 / 60.0, d, height);
                    }
                    let id = catalog::of(slot)[i].id;
                    let theirs = stage.draw(view, 200, 220, 1);
                    actor.pose(view.yaw, view.pitch);
                    let sheets: Vec<&Picture> = actor.sheets().enumerate().map(|(k, all)| &all[actor.frame(k)]).collect();
                    let mut canvas = Canvas::default();
                    canvas.light = 1.0;
                    let ours = canvas.render(&Scene { quads: &actor.quads().collect::<Vec<_>>(), textures: &sheets, sprites: &[], sheet: &Picture::default(), view, size: [200, 220], soft: 1 });
                    let far = ours.px.iter().zip(&theirs.px).filter(|(a, b)| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 8)).count();
                    assert!(ours.px.iter().filter(|c| c[3] > 0).count() > 2500 && far < 60, "{id}, {}: {far} distintos", act.name());
                }
            }
        }
    }

    #[test]
    fn each_piece_has_its_own_faces() {
        let find = |s: Slot, id: &str| (s, catalog::find(s, id).unwrap());
        let mut a = Actor::new(&Skin::default(), &[find(Slot::Pet, "pet-icedragon"), find(Slot::Wings, "wings-frost")]);
        a.step(0.1, Doing::default(), 0.0);
        a.pose(0.0, 0.0);
        let all: Vec<Quad> = a.quads().collect();
        let mine = |i: usize| -> Vec<V3> { all.iter().filter(|q| q.texture == i).flat_map(Quad::corners).collect() };
        assert!((0..3).all(|i| mine(i).len() == a.faces().nth(i).unwrap().len() * 4 && !mine(i).is_empty()) && a.faces().count() == 3);
        // La cabeza, arriba del todo del cuerpo.
        assert!(mine(0).iter().any(|p| p[1] > 31.0) && mine(0).iter().all(|p| p[1] > -0.1 && p[1] < 33.0));
        // La mascota está donde dice.
        let ([x, z], _) = a.friend().unwrap();
        let mine = mine(2);
        let middle = |k: usize| (mine.iter().map(|p| p[k]).fold(f32::MAX, f32::min) + mine.iter().map(|p| p[k]).fold(f32::MIN, f32::max)) / 2.0;
        assert!((middle(0) - x).abs() < 12.0 && (middle(2) - z).abs() < 12.0, "{x} {z}, y está en {} {}", middle(0), middle(2));
    }
}
