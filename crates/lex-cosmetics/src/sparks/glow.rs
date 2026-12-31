//! Estelas de luz de verdad. No son partículas: son cintas que se quedan en el sitio por el
//! que has pasado, doblan contigo, se pierden por la punta y te alcanzan cuando paras.

use crate::formula::*;
use crate::light::art::{Levels, bell, burnt, ease, patches};
use crate::model::{Face, Model, Rgba};
use crate::path::{Path, TRAIL};
use crate::rite::sea;

/// Tantos niveles como tramos.
const FILM: Levels = Levels { lit: TRAIL.links, dark: TRAIL.links };
/// Cada cuántos tramos se repite el dibujo.
const EVERY: u32 = 8;

/// Los huesos de una cinta que se queda atrás, uno por tramo.
fn ribbon(m: &mut Model, path: &Path) {
    m.before.extend(path.each_frame());
    for i in 0..path.links {
        let parent = if i == 0 { "root".to_string() } else { format!("esTramo{}", i - 1) };
        let [up, aside] = path.link(i);
        m.bone(&format!("esTramo{i}"), &parent, [0.0, 0.0, i as f32 * path.step]).rotates(up, aside, "");
    }
}
/// Hasta dónde alumbra: nadando no se ve.
fn reach(path: &Path) -> M {
    FILM.fades(path.run() * (1.0 - sea()))
}

const CYAN: u32 = 0x14E4FF;
const PINK: u32 = 0xFF2CB4;
/// A cuánto del centro va cada raíl, y lo ancha que es la cinta del suelo.
const RAIL: f32 = 2.4;
const WIDE: f32 = 9.0;
/// Lo que levanta la luz de cada raíl.
const TALL: f32 = 5.2;

/// Lo que cambia la luz a lo largo: casi igual siempre, con algún tramo más vivo.
fn flow(u: f32) -> f32 {
    0.7 + patches(u, 9, 3) * 0.2 + patches(u, 31, 8).powi(3) * 0.3
}
/// El suelo, de lado a lado: dos raíles, blancos por dentro, y entre ellos un velo que pasa de
/// un color al otro.
fn rails(u: f32, v: f32) -> Rgba {
    let (y, much) = FILM.at(v);
    let x = (0.5 - y) * WIDE;
    let d = x.abs() - RAIL;
    let hot = bell(d, 0.15);
    let veil = if d < 0.0 { 0.1 + 0.05 * patches(u, 21, 5) } else { 0.0 };
    let c = crate::paint::mix(crate::paint::rgb(PINK), crate::paint::rgb(CYAN), ease(x / RAIL * 0.5 + 0.5));
    let color = u32::from_be_bytes([0, c[0], c[1], c[2]]);
    let light = hot + bell(d, 0.42) * 0.42 + bell(d, 1.05) * 0.2 + veil;
    burnt(color, hot * 0.92, light * flow(u) * much * ease((WIDE * 0.5 - x.abs()) * 2.0))
}
/// La luz que sube de cada raíl: arriba la mitad cian y abajo la rosa, con las suyas apagadas.
fn walls(u: f32, v: f32) -> Rgba {
    let (color, v) = if v < 0.5 { (CYAN, v * 2.0) } else { (PINK, v * 2.0 - 1.0) };
    let (y, much) = FILM.at(v);
    let thread = patches(u, 5, 12) * 0.5 + 0.3;
    let light = (-y * 4.2).exp() * 0.62 + bell(y - thread, 0.03) * 0.16;
    burnt(color, (-y * 16.0).exp() * 0.7, light * flow(u) * much * ease((1.0 - y) * 3.0))
}

/// Moto de neón: dos raíles de luz, uno por pie, y el resplandor que levantan.
pub(super) fn neon() -> Model {
    let mut m = Model::new();
    ribbon(&mut m, &TRAIL);
    let ground = m.light([256, 40 * FILM.rows()], true, rails);
    let wall = m.light([256, 2 * 24 * FILM.rows()], true, walls);
    let stays = TRAIL.stays(EVERY);
    let breath = 0.9 + sin(life() * 130.0) * 0.1;
    m.lights[ground].slides(&stays, reach(&TRAIL)).burns(&breath);
    m.lights[wall].slides(&stays, reach(&TRAIL) * 0.5).burns(&breath);
    for i in 0..TRAIL.links {
        let (z, long) = (i as f32 * TRAIL.step, TRAIL.step);
        let (u, much) = ((i % EVERY as usize) as f32 / EVERY as f32, 1.0 - i as f32 / TRAIL.links as f32);
        let [u0, v0, u1, v1] = FILM.strip(u, u + 1.0 / EVERY as f32, much);
        let b = crate::forge::of(&mut m, &format!("esTramo{i}"));
        // La del suelo se dibuja de lado y se tumba a lo largo.
        let at = [0.0, 0.3, z];
        b.pane(ground, [0.0, 0.3, z - WIDE / 2.0], [long, 0.0, WIDE], Face::Up, [u0, v0, u1, v1]).leant(at, [0.0, -90.0, 0.0]);
        for (k, half) in [(1.0, 0.0), (-1.0, 0.5)] {
            b.pane(wall, [k * RAIL, 0.3, z], [0.0, TALL, long], Face::East, [u0, v0 * 0.5 + half, u1, v1 * 0.5 + half]);
        }
    }
    m
}
