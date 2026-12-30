//! Tu personaje en la portada de la app de LeX, vivo: respira, mira a los lados, aletea, y la
//! mascota va a lo suyo. Lo dibuja la tarjeta gráfica con la skin y los cosméticos que LeX deja
//! dichos desde dentro del juego.

pub mod actor;
pub mod camera;
#[cfg(target_os = "android")]
mod gl;
#[cfg(target_os = "android")]
mod java;
pub mod paint;
pub mod rig;
pub mod sample;
pub mod sky;

use lex_cosmetics::catalog::{self, Slot};
use lex_cosmetics::stage::{Act, Doing, Skin};

use actor::{Actor, SLOTS};
use camera::{Camera, Room, Turn};

/// Lo que salta aquí, de lo que salta en el juego.
const LEAP: f32 = 0.5;

/// Un personaje listo para salir.
pub struct Show {
    pub actor: Actor,
    pub turn: Turn,
    room: Room,
    /// Cuánto lleva saltando, y si está corriendo.
    jump: Option<f32>,
    pub run: bool,
    time: f32,
    /// Hacia dónde mira, y hasta cuándo.
    gaze: [f32; 2],
    until: f32,
    looks: u32,
}

impl Show {
    pub fn new(skin: &Skin, worn: &[(Slot, usize)]) -> Show {
        let mut actor = Actor::new(skin, worn);
        // Cada cosa en su sitio, y cuánto llega a ocupar.
        let (dt, still) = (1.0 / 45.0, Doing::default());
        let mut room = Room::default();
        for n in 0..340 {
            actor.step(dt, still, 0.0);
            if n > 100 && n % 12 == 0 {
                actor.pose(camera::HOME, camera::OVER);
                actor.quads().flat_map(|q| q.corners()).for_each(|p| room.add(p));
            }
        }
        Show { actor, turn: Turn::default(), room, jump: None, run: false, time: 0.0, gaze: [0.0; 2], until: 2.0, looks: 0 }
    }

    pub fn camera(&self, size: [f32; 2]) -> Camera {
        Camera::new(&self.room, size)
    }

    /// Un toque: salta, y la mascota lo celebra.
    pub fn poke(&mut self) {
        if self.jump.is_none() {
            (self.jump, self.actor.cheer) = (Some(0.0), true);
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.turn.step(dt);
        self.time += dt;
        if self.time > self.until {
            // Casi siempre hacia ti; a ratos, a un lado.
            self.looks += 1;
            let pick = |k: u32| ((self.looks * 7 + k * 13) % 11) as f32 / 10.0;
            let away = self.looks % 3 == 1;
            self.gaze = if away { [pick(1) * 10.0 - 4.0, pick(2) * 70.0 - 35.0] } else { [pick(1) * 6.0 - 3.0, camera::HOME * 0.8 + pick(2) * 8.0 - 4.0] };
            self.until = self.time + if away { 1.4 + pick(3) } else { 3.0 + pick(3) * 3.0 };
        }
        for (now, to) in self.actor.look.iter_mut().zip(self.gaze) {
            *now += (to - *now) * (dt * 5.0).min(1.0);
        }
        // A pasos cortos: los muelles van más suaves.
        let n = (dt / 0.0125).ceil().clamp(1.0, 8.0);
        for _ in 0..n as usize {
            let (mut d, mut height) = if self.run { Act::Run.at(0.0) } else { (Doing::default(), 0.0) };
            if let Some(t) = &mut self.jump {
                // Donde empieza el salto de los menús.
                let (up, high) = Act::Jump.at(0.95 + *t);
                *t += dt / n;
                if up.air || *t < 0.1 {
                    // Más bajo que en el juego: la cabeza no se tiene que salir de la pantalla.
                    (d.air, d.up, height) = (up.air, up.up, high * LEAP);
                } else {
                    self.jump = None;
                }
            }
            self.actor.step(dt / n, d, height);
        }
    }

    /// Las sombras en el suelo: la suya y la de la mascota.
    pub fn shades(&self) -> impl Iterator<Item = [f32; 4]> {
        let high = self.jump.map_or(0.0, |t| Act::Jump.at(0.95 + t).1 * LEAP);
        let own = [0.0, 0.0, 12.0 / (1.0 + high * 0.5), 0.5 / (1.0 + high)];
        let friend = self.actor.friend().map(|([x, z], y)| [x, z, 9.0 / (1.0 + y * 0.01), 0.42 / (1.0 + y * 0.12)]);
        std::iter::once(own).chain(friend)
    }
}

/// Los cosméticos que se dicen por su nombre, separados por comas. Lo que no se conozca se deja.
pub fn worn(ids: &str) -> Vec<(Slot, usize)> {
    SLOTS.into_iter().filter_map(|s| ids.split(',').filter(|id| id.starts_with(s.key())).find_map(|id| Some((s, catalog::find(s, id)?)))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_jump_goes_up_and_comes_back() {
        let mut s = Show::new(&Skin::default(), &worn("wings-frost,pet-icedragon"));
        let height = |s: &mut Show| {
            s.actor.pose(0.0, 0.0);
            s.actor.quads().filter(|q| q.texture == 0).flat_map(|q| q.corners()).map(|p| p[1]).fold(f32::MAX, f32::min)
        };
        assert!(height(&mut s).abs() < 1.0);
        s.poke();
        let all: Vec<f32> = (0..60).map(|_| { s.step(1.0 / 60.0); height(&mut s) }).collect();
        assert!(all.iter().fold(0.0f32, |m, v| m.max(*v)) > 7.0 && all[59].abs() < 1.0 && s.jump.is_none(), "{all:?}");
        // Y no da saltos de una imagen a otra.
        assert!(all.windows(2).all(|w| (w[0] - w[1]).abs() < 3.0), "{all:?}");
    }

    #[test]
    fn clothes_come_by_name() {
        assert_eq!(worn(""), []);
        let some = worn("wings-frost,no-existe,pet-icedragon,cape-lynx,trail-blood");
        assert_eq!(some.iter().map(|(s, i)| catalog::of(*s)[*i].id).collect::<Vec<_>>(), ["cape-lynx", "wings-frost", "pet-icedragon"]);
        // Todas las que se pueden llevar se entienden.
        for s in SLOTS {
            for (i, item) in catalog::of(s).iter().enumerate() {
                assert_eq!(worn(item.id), [(s, i)], "{}", item.id);
            }
        }
    }
}
