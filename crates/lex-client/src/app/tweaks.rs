//! Lo que los módulos cambian del propio juego: opciones, zoom, perspectiva
//! libre y prioridad del proceso.

use std::collections::HashMap;
use std::path::PathBuf;

use lex_core::module::Tweak;
use lex_core::{Config, GameKeys};
use windows::Win32::System::Threading::{ABOVE_NORMAL_PRIORITY_CLASS, GetCurrentProcess, NORMAL_PRIORITY_CLASS, SetPriorityClass};

use crate::game::crowd;
use crate::game::options::{self, Keeper};
use crate::info;
use crate::input::{Input, gameinput};

const FOV: &str = "gfx_field_of_view";
/// Desde dónde te ves: 0 con tus ojos, 1 por detrás, 2 de frente.
pub const VIEW: &str = "game_thirdperson";

/// Una muesca de la rueda.
const NOTCH: f32 = 120.0;

struct Zoom {
    /// Aumento de ahora y al que va.
    amount: f32,
    target: f32,
    /// Campo de visión normal, sin zoom.
    base: f32,
    held: bool,
    last_down: f64,
    written: f32,
}

impl Default for Zoom {
    fn default() -> Self {
        Zoom { amount: 1.0, target: 1.0, base: 70.0, held: false, last_down: -9.0, written: 0.0 }
    }
}

/// El ángulo que hace que todo se vea `by` veces más grande.
fn narrowed(base: f32, by: f32) -> f32 {
    2.0 * ((base.to_radians() / 2.0).tan() / by).atan().to_degrees()
}

impl Zoom {
    fn active(&self) -> bool {
        self.held || self.amount > 1.0
    }

    /// Devuelve el campo de visión que toca escribir, si cambia.
    fn step(&mut self, down: bool, by: f32, smooth: bool, wheel: f32, now: f64, dt: f32, read: impl Fn() -> Option<f32>) -> Option<f32> {
        if down {
            self.last_down = now;
        }
        // Un hueco de un par de fotogramas no es soltar la tecla.
        let held = down || (self.held && now - self.last_down < 0.05);
        if held && !self.held {
            if self.amount <= 1.0 {
                self.base = read().filter(|v| (20.0..170.0).contains(v))?;
                self.written = self.base;
            }
            self.target = by;
        }
        self.held = held;
        if held {
            self.target = (self.target * 1.25f32.powf(wheel)).clamp(1.1, 50.0);
        } else {
            self.target = 1.0;
        }
        if !self.active() {
            return None;
        }
        self.amount = if smooth { self.amount + (self.target - self.amount) * (1.0 - (-14.0 * dt).exp()) } else { self.target };
        if (self.amount / self.target - 1.0).abs() < 0.004 || (!held && self.amount < 1.02) {
            self.amount = self.target;
        }
        let fov = if self.amount <= 1.0 { self.base } else { narrowed(self.base, self.amount) };
        ((fov - self.written).abs() > 0.02 || self.amount <= 1.0).then(|| {
            self.written = fov;
            fov
        })
    }
}

/// A dónde vuelve una opción al apagar su módulo: a como la tenías o, si ya la
/// tenías como la pone el módulo, a como viene en el juego. Apagarlo siempre se
/// tiene que notar.
fn back(tag: &str, own: f32, now: f32) -> f32 {
    if !options::alike(tag, own, now) {
        return own;
    }
    // El contorno clásico es el que ya viene puesto: apagarlo es ver el otro.
    if tag == "gfx_classic_box_selection" { 0.0 } else { options::factory(tag).unwrap_or(own) }
}

/// Lo que hace un módulo ya está puesto en el juego, y no porque venga así.
fn already(tweaks: &[Tweak], get: impl Fn(&str) -> Option<f32>, factory: impl Fn(&str) -> Option<f32>) -> bool {
    let same = |t: &Tweak, from: &dyn Fn(&str) -> Option<f32>| match *t {
        Tweak::Fixed(tag, v) => from(tag).map(|now| now == v),
        _ => None,
    };
    tweaks.iter().all(|t| same(t, &get) == Some(true)) && tweaks.iter().any(|t| same(t, &factory) == Some(false))
}

pub struct Tweaks {
    keeper: Keeper,
    /// Veces que se ha repasado, y si ya se miró qué venía puesto.
    rounds: u32,
    adopted: bool,
    dir: PathBuf,
    next: f64,
    zoom: Zoom,
    /// Vista que tenías antes de mirar alrededor.
    looking: Option<f32>,
    boosted: bool,
}

impl Tweaks {
    pub fn new(dir: PathBuf) -> Tweaks {
        Tweaks { keeper: Keeper::load(&dir), rounds: 0, adopted: false, dir, next: 0.0, zoom: Zoom::default(), looking: None, boosted: false }
    }

    pub fn tick(&mut self, config: &Config, keys: &GameKeys, input: &Input, playing: bool, now: f64, dt: f32) {
        self.zoom(config, input, playing, now, dt);
        self.look(config, keys, input, playing);
        // Mientras dura el zoom, el campo de visión es suyo.
        if now < self.next || self.zoom.active() || self.looking.is_some() {
            return;
        }
        self.next = now + 0.25;
        let faster = config.module("Optimizador");
        self.boost(faster.enabled && faster.on("Prioridad al juego"));
        crowd::enable(faster.enabled && faster.on("Multitudes ligeras"));
        if options::ready() {
            let wanted: HashMap<&str, f32> = config.modules.iter().filter(|m| m.enabled).flat_map(|m| m.wants()).collect();
            self.keeper.apply(&wanted, options::get, options::change, back);
            self.keeper.save(&self.dir);
            self.rounds += 1;
        }
    }

    /// Lo que ya tenías puesto en el juego sale encendido en el menú: lo que se
    /// lee es lo que hay, y así también se puede apagar.
    pub fn adopt(&mut self, config: &mut Config) -> bool {
        if self.adopted || self.rounds == 0 {
            return false;
        }
        self.adopted = true;
        let mut any = false;
        for m in config.modules.iter_mut().filter(|m| !m.enabled && already(m.tweaks, options::get, options::factory)) {
            info!("«{}» ya estaba puesto en el juego", m.label);
            m.enabled = true;
            any = true;
        }
        any
    }

    /// Los cambios se aplican ya, sin esperar al siguiente repaso.
    pub fn hurry(&mut self) {
        self.next = 0.0;
    }

    fn zoom(&mut self, config: &Config, input: &Input, playing: bool, now: f64, dt: f32) {
        let m = config.module("Zoom");
        let down = m.enabled && playing && super::down(input, m.key("Tecla de zoom")) && options::ready();
        let wheel = m.on("Rueda del ratón");
        let turned = if self.zoom.held && wheel { gameinput::take_wheel() as f32 / NOTCH } else { 0.0 };
        let was = self.zoom.active();
        if let Some(fov) = self.zoom.step(down, m.float("Aumento"), m.on("Suave"), turned, now, dt, || options::get(FOV)) {
            options::set(FOV, fov);
        }
        if was || self.zoom.active() {
            gameinput::capture_wheel(self.zoom.held && wheel);
            gameinput::set_sensitivity(if m.on("Sensibilidad reducida") { 1.0 / self.zoom.amount } else { 1.0 });
        }
    }

    fn look(&mut self, config: &Config, keys: &GameKeys, input: &Input, playing: bool) {
        let m = config.module("Perspectiva libre");
        let key = m.key("Tecla");
        // La tecla de cambiar la vista es del juego: un toque la cambia y ya está.
        let held = m.enabled && playing && !keys.turns_view(key) && super::down(input, key) && options::ready();
        match self.looking {
            None if held => {
                let before = options::get(VIEW).unwrap_or(1.0);
                if before < 0.5 {
                    options::set(VIEW, 1.0);
                }
                self.looking = Some(before);
                gameinput::set_freelook(true);
            }
            Some(before) if !held => {
                gameinput::set_freelook(false);
                if before < 0.5 {
                    options::set(VIEW, before);
                }
                self.looking = None;
            }
            _ => {}
        }
    }

    fn boost(&mut self, on: bool) {
        if on != self.boosted {
            self.boosted = on;
            _ = unsafe { SetPriorityClass(GetCurrentProcess(), if on { ABOVE_NORMAL_PRIORITY_CLASS } else { NORMAL_PRIORITY_CLASS }) };
        }
    }

    /// Todo vuelve a como lo tenía el juego.
    pub fn leave(&mut self) {
        if self.zoom.active() {
            options::set(FOV, self.zoom.base);
        }
        if let Some(before) = self.looking.take() {
            options::set(VIEW, before);
        }
        gameinput::set_freelook(false);
        gameinput::capture_wheel(false);
        gameinput::set_sensitivity(1.0);
        self.boost(false);
        self.keeper.apply(&HashMap::new(), options::get, options::change, |_, own, _| own);
        self.keeper.save(&self.dir);
        options::restore_ranges();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lo que ya tenía quitado el jugador sale encendido, pero no lo que viene
    /// así de fábrica ni lo que está a medias.
    #[test]
    fn what_the_player_already_had_shows_as_on() {
        let now = |tag: &str| Some(if tag == "a" { 1.0 } else { 0.0 });
        let factory = |tag: &str| Some(if tag == "c" { 1.0 } else { 0.0 });
        assert!(already(&[Tweak::Fixed("a", 1.0)], now, factory));
        assert!(already(&[Tweak::Fixed("a", 1.0), Tweak::Fixed("b", 0.0)], now, factory));
        assert!(!already(&[Tweak::Fixed("b", 0.0)], now, factory));
        assert!(!already(&[Tweak::Fixed("a", 1.0), Tweak::Fixed("b", 1.0)], now, factory));
        assert!(!already(&[Tweak::From("a", "Ajuste", 1.0)], now, factory));
        assert!(!already(&[], now, factory) && !already(&[Tweak::Fixed("a", 1.0)], |_| None, factory));
    }

    #[test]
    fn zooming_makes_things_that_much_bigger() {
        let seen = |fov: f32| 1.0 / (fov.to_radians() / 2.0).tan();
        for by in [1.5, 4.0, 12.0] {
            assert!((seen(narrowed(90.0, by)) / seen(90.0) - by).abs() < 0.001);
        }
    }

    #[test]
    fn zoom_goes_in_and_comes_back_exactly() {
        let mut z = Zoom::default();
        let (mut now, mut fov) = (10.0, 90.5f32);
        let mut run = |z: &mut Zoom, down: bool, wheel: f32, frames: usize| {
            for i in 0..frames {
                now += 1.0 / 144.0;
                let read = fov;
                if let Some(v) = z.step(down, 4.0, true, if i == 0 { wheel } else { 0.0 }, now, 1.0 / 144.0, || Some(read)) {
                    fov = v;
                }
            }
            fov
        };
        assert_eq!(run(&mut z, false, 0.0, 20), 90.5);
        let near = run(&mut z, true, 0.0, 144);
        assert!((near - narrowed(90.5, 4.0)).abs() < 0.1, "{near}");
        // La rueda acerca más.
        let nearer = run(&mut z, true, 2.0, 144);
        assert!((nearer - narrowed(90.5, 4.0 * 1.25 * 1.25)).abs() < 0.1, "{nearer}");
        // Al soltar a medias y volver a pulsar no se pierde el original.
        run(&mut z, false, 0.0, 12);
        run(&mut z, true, 0.0, 30);
        assert_eq!(run(&mut z, false, 0.0, 200), 90.5);
        assert!(!z.active());
    }
}
