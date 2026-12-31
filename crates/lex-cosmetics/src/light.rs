//! Luz de verdad: caras que no tapan, sino que se suman a lo que hay detrás o lo tiñen, con
//! un dibujo suave que se desvanece antes de llegar al borde. Con ellas se hacen las
//! auroras, las estelas y los rayos: no se ve dónde acaba la imagen.

pub mod art;

use std::sync::Arc;

use serde_json::{Value, json};

use crate::model::{Bone, Face, Model, Picture, Rgba, Says, V3, tidy};

/// Un dibujo de luz y lo que hace.
#[derive(Clone)]
pub struct Glow {
    /// Píxeles a lo ancho y a lo alto, y su color en cada punto: de izquierda a derecha y de
    /// arriba abajo, de 0 a 1.
    pub size: [usize; 2],
    pub paint: Arc<dyn Fn(f32, f32) -> Rgba + Send + Sync>,
    /// Se suma a lo de detrás; si no, lo tapa a medias.
    pub adds: bool,
    /// Cuánto se corre el dibujo hacia cada lado, en vueltas.
    pub slide: [String; 2],
    /// Cuánto alumbra, de 0 a 1.
    pub power: String,
    /// Su color, si cambia solo: entonces el dibujo va en blanco.
    pub hue: [String; 3],
}

impl Glow {
    pub fn slides(&mut self, across: impl Says, down: impl Says) -> &mut Self {
        self.slide = [across.says(), down.says()];
        self
    }
    pub fn burns(&mut self, power: impl Says) -> &mut Self {
        self.power = power.says();
        self
    }
    pub fn hued(&mut self, r: impl Says, g: impl Says, b: impl Says) -> &mut Self {
        self.hue = [r.says(), g.says(), b.says()];
        self
    }
    pub fn picture(&self) -> Picture {
        let [w, h] = self.size;
        let row = |y: usize| -> Vec<Rgba> { (0..w).map(|x| (self.paint)((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32)).collect() };
        Picture { w, h, px: crate::spread(h, row).concat() }
    }
    /// Lo que se corre, por orden: a lo ancho y a lo alto.
    fn runs(&self) -> [bool; 2] {
        self.slide.each_ref().map(|s| !s.is_empty())
    }
}

/// Una cara de luz: un cubo sin grosor del que solo se ve un lado, por delante y por detrás.
#[derive(Clone, Debug)]
pub struct Pane {
    /// Cuál de los dibujos de su modelo.
    pub light: usize,
    pub origin: V3,
    pub size: V3,
    pub face: Face,
    pub pivot: V3,
    pub rotation: V3,
    /// Qué parte del dibujo lleva: por dónde empieza y por dónde acaba, de 0 a 1. Al revés,
    /// como en un espejo.
    pub uv: [f32; 4],
}

impl Bone {
    pub fn pane(&mut self, light: usize, origin: V3, size: V3, face: Face, uv: [f32; 4]) -> &mut Self {
        self.panes.push(Pane { light, origin, size, face, pivot: [0.0; 3], rotation: [0.0; 3], uv });
        self
    }
    /// Gira la última cara de luz sobre un punto.
    pub fn leant(&mut self, pivot: V3, rotation: V3) -> &mut Self {
        if let Some(p) = self.panes.last_mut() {
            (p.pivot, p.rotation) = (pivot, rotation);
        }
        self
    }
}

impl Model {
    /// Añade un dibujo de luz y dice cuál es, para las caras que lo lleven.
    pub fn light(&mut self, size: [usize; 2], adds: bool, paint: impl Fn(f32, f32) -> Rgba + Send + Sync + 'static) -> usize {
        self.lights.push(Glow { size, paint: Arc::new(paint), adds, slide: Default::default(), power: String::new(), hue: Default::default() });
        self.lights.len() - 1
    }

    /// Sus dibujos de luz para la vista previa. El que se corre va dos veces seguidas: así
    /// nunca hay que partirlo.
    pub fn shine(&self) -> Vec<Picture> {
        let twice = |g: &Glow| {
            let (Picture { w, h, px }, [across, down]) = (g.picture(), g.runs());
            let wide = if across { px.chunks(w).flat_map(|r| [r, r].concat()).collect() } else { px };
            Picture { w: if across { w * 2 } else { w }, h: if down { h * 2 } else { h }, px: if down { [&wide[..], &wide[..]].concat() } else { wide } }
        };
        self.lights.iter().map(twice).collect()
    }

    /// Las caras de uno de sus dibujos de luz, en el formato del juego.
    pub fn panes(&self, id: &str, light: usize) -> Value {
        let has = |b: &Bone| b.panes.iter().any(|p| p.light == light);
        // Los huesos que llevan alguna, y de los que cuelgan.
        let mut keep: Vec<bool> = self.bones.iter().map(has).collect();
        for i in (0..self.bones.len()).rev().filter(|i| self.bones[*i].parent != "") {
            if keep[i] && let Some(up) = self.bones[..i].iter().position(|b| b.name == self.bones[i].parent) {
                keep[up] = true;
            }
        }
        let bones: Vec<&Bone> = self.bones.iter().zip(&keep).filter(|b| *b.1).map(|b| b.0).collect();
        let [w, h] = self.lights[light].size.map(|v| v as f32);
        let faces = |b: &Bone| -> Vec<Value> {
            b.panes
                .iter()
                .filter(|p| p.light == light && p.origin.iter().chain(&p.size).chain(&p.pivot).chain(&p.rotation).chain(&p.uv).all(|v| v.is_finite()))
                .map(|p| {
                    let [u0, v0, u1, v1] = p.uv;
                    let uv = json!({ p.face.name(): { "uv": [tidy(u0 * w), tidy(v0 * h)], "uv_size": [tidy((u1 - u0) * w), tidy((v1 - v0) * h)] } });
                    let mut cube = json!({ "origin": p.origin.map(tidy), "size": p.size.map(tidy), "uv": uv });
                    if p.rotation != [0.0; 3] {
                        (cube["pivot"], cube["rotation"]) = (json!(p.pivot.map(tidy)), json!(p.rotation.map(tidy)));
                    }
                    cube
                })
                .collect()
        };
        Model::shape(id, [w as usize, h as usize], &bones, |i| faces(bones[i]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lamp() -> Model {
        let mut m = Model::new();
        let light = m.light([8, 4], true, |u, v| [(u * 255.0) as u8, (v * 255.0) as u8, 0, 255]);
        m.lights[light].slides("query.life_time", "").burns("0.5");
        m.bone("a", "body", [0.0; 3]);
        m.bone("b", "a", [0.0; 3]).pane(light, [0.0, 1.0, 2.0], [3.0, 4.0, 0.0], Face::North, [1.0, 0.0, 0.5, 0.5]);
        m.bone("c", "a", [0.0; 3]);
        m
    }

    #[test]
    fn only_the_bones_that_carry_light_go_in() {
        let j = lamp().panes("x", 0);
        let names: Vec<&str> = j["bones"].as_array().unwrap().iter().map(|b| b["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["root", "waist", "body", "a", "b"]);
        // Del revés: empieza por el final.
        assert_eq!(j["bones"][4]["cubes"][0]["uv"], json!({ "north": { "uv": [8.0, 0.0], "uv_size": [-4.0, 2.0] } }));
        assert_eq!((&j["description"]["texture_width"], &j["description"]["texture_height"]), (&json!(8), &json!(4)));
    }

    #[test]
    fn what_slides_is_drawn_twice() {
        let p = &lamp().shine()[0];
        assert_eq!((p.w, p.h, p.px.len()), (16, 4, 64));
        assert_eq!(p.at(1, 2), p.at(9, 2));
        assert_ne!(p.at(1, 2), p.at(2, 2));
    }
}
