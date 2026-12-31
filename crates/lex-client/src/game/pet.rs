//! Tu mascota. Piensa aquí, una vez por fotograma, y el pack solo pregunta su
//! postura para dibujarla.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

use lex_core::channel::{self, flag};
use lex_cosmetics::catalog::{self, Slot};
use lex_cosmetics::model::V3;
use lex_cosmetics::pets::brain::{Mood, Sight};
use lex_cosmetics::pets::rig::{COUNT, PIXELS, Puppet, SIZE};

use super::wardrobe;

/// Su postura y, detrás, lo que hace falta para verla con tus ojos.
static POSE: [AtomicU32; COUNT + 3] = [const { AtomicU32::new(0) }; COUNT + 3];
const _: () = assert!(channel::POSE_TILT == COUNT && channel::POSE_DROP == COUNT + 1 && channel::POSE_LENS == COUNT + 2);
/// Más cerca que esto de tus ojos taparía la vista, y se quita de en medio: del todo y nada.
const CLOSE: [f32; 2] = [0.5, 0.72];
static KEEPER: Mutex<Option<Keeper>> = Mutex::new(None);

/// Un valor de su postura.
pub fn pose(i: usize) -> f32 {
    POSE.get(i).map_or(0.0, |v| f32::from_bits(v.load(Ordering::Relaxed)))
}
fn set(i: usize, v: f32) {
    POSE[i].store(v.to_bits(), Ordering::Relaxed);
}
/// Lo que se encoge lo que se dibuja con tu mano (0, nada) para que case con el mundo.
pub fn shrink(much: f32) {
    set(channel::POSE_LENS, if much.is_finite() { much.clamp(-4.0, 0.95) } else { 0.0 });
}

/// Por dónde se te ve pasar: el juego te mueve veinte veces por segundo y te
/// dibuja a medio camino entre los dos últimos sitios.
#[derive(Default)]
struct Glide {
    old: V3,
    new: V3,
    shown: V3,
    /// Tic en el que llegó el último sitio, y en qué punto del reloj cae cada tic.
    at: f32,
    phase: f32,
    before: f32,
}

impl Glide {
    fn new(pos: V3, clock: f32) -> Glide {
        Glide { old: pos, new: pos, shown: pos, at: clock - 1.0, phase: clock.rem_euclid(1.0), before: clock }
    }
    /// Cuánto te has movido desde el fotograma anterior. `clock` va en tics.
    fn step(&mut self, pos: V3, clock: f32) -> V3 {
        if pos != self.new {
            // El tic ha caído entre el fotograma anterior y este.
            let near = |v: f32| (v + 0.5).rem_euclid(1.0) - 0.5;
            let late = near(clock - self.phase);
            if late < 0.0 {
                self.phase += late;
            }
            let early = near(self.before - self.phase);
            if early > 0.0 {
                self.phase += early;
            }
            self.phase = self.phase.rem_euclid(1.0);
            self.at = clock - (clock - self.phase).rem_euclid(1.0);
            self.old = std::mem::replace(&mut self.new, pos);
        }
        let k = (clock - self.at).clamp(0.0, 1.0);
        let shown: V3 = std::array::from_fn(|i| self.old[i] + (self.new[i] - self.old[i]) * k);
        let step = std::array::from_fn(|i| shown[i] - self.shown[i]);
        (self.shown, self.before) = (shown, clock);
        step
    }
}

struct Keeper {
    actor: usize,
    which: Option<usize>,
    puppet: Option<Puppet>,
    glide: Glide,
    kills: u32,
    hurt: f32,
}

/// Lo que hace falta saber de ti, además de por dónde andas.
#[derive(Clone, Copy, Default, Debug)]
pub struct You {
    /// Tus bajas, y lo que te queda de estar rojo por un golpe.
    pub kills: u32,
    pub hurt: f32,
    /// Hacia dónde miras, si se sabe: cuánto hacia abajo y hacia qué lado.
    pub view: Option<[f32; 2]>,
    pub mood: Mood,
}

/// Un fotograma tuyo, con lo que cuenta el pack de ti. `pos` son tus pies.
pub fn see(actor: usize, a: &[f32], pos: V3, flags: u32, you: You) {
    let You { kills, hurt, .. } = you;
    let (Some(&body), Some(&life)) = (a.get(channel::BODY), a.get(channel::LIFE)) else { return };
    let clock = life * 20.0;
    let which = wardrobe::worn(Slot::Pet);
    let mut keeper = KEEPER.lock().unwrap_or_else(|e| e.into_inner());
    let k = keeper.get_or_insert_with(|| Keeper { actor: 0, which: None, puppet: None, glide: Glide::default(), kills, hurt });
    if k.actor != actor || clock < k.glide.before || clock - k.glide.before > 30.0 {
        // Otro mundo, o llevabas un rato sin salir.
        (k.actor, k.glide, k.kills, k.hurt) = (actor, Glide::new(pos, clock), kills, hurt);
    }
    if k.which != which {
        k.which = which;
        k.puppet = which.and_then(|i| catalog::of(Slot::Pet).get(i)).and_then(|i| i.pet()).map(|p| Puppet::new(p.temper, p.rig, (clock * 97.0) as u32));
    }
    let dt = (clock - k.glide.before) / 20.0;
    if dt <= 0.0 {
        return;
    }
    #[cfg(feature = "dev")]
    if WAY.swap(false, Ordering::Relaxed) {
        let turn = super::parts::Who::of(actor).and_then(super::parts::turn);
        *SEEN.lock().unwrap_or_else(|e| e.into_inner()) = format!("{turn:?} {:?}\n{}", you.view, crate::dev::callers());
    }
    let step = k.glide.step(pos, clock);
    let (cheer, ouch) = (kills != k.kills, hurt > k.hurt + 0.5);
    (k.kills, k.hurt) = (kills, hurt);
    let Some(p) = &mut k.puppet else { return };
    #[cfg(feature = "dev")]
    if let Some(act) = ACT.lock().unwrap_or_else(|e| e.into_inner()).take() {
        p.brain.play(act);
    }
    // Con tus ojos el juego te pone mirando al sur mientras te dibuja: vale hacia dónde
    // miras. Desde fuera, el cuerpo nunca se queda tan atrás de la cabeza.
    let first = flags & flag::FIRST_PERSON != 0;
    let [tilt, view] = you.view.unwrap_or([0.0, body]);
    let body = if first { view } else { body };
    let turned = ((view - body + 180.0).rem_euclid(360.0) - 180.0).clamp(-90.0, 90.0);
    let shown = p.step(&Sight { dt, step, body, turned, nod: tilt, first, ground: flags & flag::ON_GROUND != 0, sneak: flags & flag::SNEAKING != 0, mood: you.mood, cheer, hurt: ouch });
    for (i, v) in shown.iter().enumerate() {
        set(i, *v);
    }
    // Con tus ojos, lo lejos que dice el juego que estás de la cámara es lo que han bajado.
    let drop = if first { a.get(channel::FAR).map_or(0.0, |far| far.clamp(0.0, 1.5)) } else { 0.0 };
    set(channel::POSE_TILT, tilt);
    set(channel::POSE_DROP, drop * PIXELS);
    if first {
        // En tu cabeza o en tu hombro no la verías: verías solo una mancha.
        let [x, y, z] = p.brain.seen();
        let far = (x * x + z * z + (y - super::world::EYES + drop).powi(2)).sqrt();
        // Y sin saber hacia dónde miras saldría en cualquier parte.
        let room = if p.brain.perched || you.view.is_none() { 0.0 } else { ((far - CLOSE[0]) / (CLOSE[1] - CLOSE[0])).clamp(0.0, 1.0) };
        set(SIZE, pose(SIZE) * room);
    }
}

/// Lo que se le manda hacer desde fuera, para verla.
#[cfg(feature = "dev")]
pub static ACT: Mutex<Option<lex_cosmetics::pets::brain::Act>> = Mutex::new(None);

/// Quién llama cuando el pack pregunta por ella, y hacia dónde dice el juego que miras.
#[cfg(feature = "dev")]
static WAY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[cfg(feature = "dev")]
static SEEN: Mutex<String> = Mutex::new(String::new());
#[cfg(feature = "dev")]
pub fn way() -> String {
    WAY.store(true, Ordering::Relaxed);
    std::thread::sleep(std::time::Duration::from_millis(60));
    std::mem::take(&mut *SEEN.lock().unwrap_or_else(|e| e.into_inner()))
}

/// Dónde está, desde tus pies, y cómo se dibuja.
#[cfg(feature = "dev")]
pub fn describe() -> String {
    let keeper = KEEPER.lock().unwrap_or_else(|e| e.into_inner());
    let Some(p) = keeper.as_ref().and_then(|k| k.puppet.as_ref()) else { return "ninguna".into() };
    format!("sitio {:?} posada {} grados {:.1} baja {:.2} encoge {:.3} tamaño {:.3} postura {:.2?}", p.brain.seen(), p.brain.perched, pose(COUNT), pose(COUNT + 1), pose(COUNT + 2), pose(SIZE), (0..8).map(pose).collect::<Vec<_>>())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 144 imágenes por segundo y con sitio nuevo cada tic, el paso no da
    /// tirones y al final has recorrido lo mismo.
    #[test]
    fn walking_looks_smooth() {
        for shift in [0.0, 0.37, 0.93] {
            let place = |tick: f32| [0.0, 64.0, tick.floor() * 0.28];
            let (mut glide, mut far, mut clock) = (Glide::new(place(100.0), 100.0 + shift), 0.0, 100.0);
            for i in 0..2000 {
                let dt = [0.14, 0.12, 0.1, 0.16][i % 4];
                clock += dt;
                let step = glide.step(place(clock), clock + shift);
                far += step[2];
                if i > 60 {
                    assert!((step[2] / dt - 0.28).abs() < 0.02, "{i}: {} en vez de 0.28", step[2] / dt);
                }
            }
            assert!((far - (clock - 100.0) * 0.28).abs() < 0.6);
            // Al parar, se queda donde estás.
            let end = place(clock);
            for i in 0..20 {
                glide.step(end, clock + shift + 0.14 * (i + 1) as f32);
            }
            assert_eq!(glide.shown, end);
        }
    }
}
