//! Cómo suenan tus golpes: el sonido que elijas, al atacar, y el del juego callado.
//!
//! Los mods de Java que cambian el sonido de golpe ponen el suyo en lugar del normal y
//! suena al atacar, sin esperar al servidor. Aquí igual: todos los sonidos del juego
//! pasan por una función, con su nombre y su sitio, y a los de tus golpes se les baja el
//! volumen a cero; el juego ya sabe qué hacer con uno así. Lo demás de la pelea (lo que
//! te duele a ti, los golpes que te dan) se oye como siempre.

use std::sync::{Mutex, MutexGuard};

use crate::hook::{Original, inline};
use crate::{info, warning};

use super::memory;

/// El motor de sonido y lo que se le pide.
type Play = unsafe extern "system" fn(usize, usize) -> usize;
/// En lo que se le pide: el nombre va primero; después, dónde y con qué volumen.
const PLACE: usize = 0x20;
const VOLUME: usize = 0x2C;

/// Lo que tarda como mucho el servidor en contar un golpe.
const ANSWER: f64 = 0.8;
/// A cuánto de alguien suena lo suyo, en bloques: sale de su cuerpo, que ya se ha movido.
const NEAR: f32 = 4.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Blow {
    at: f64,
    me: [f32; 3],
    rival: [f32; 3],
}

#[derive(Default)]
struct State {
    /// El que has elegido y su volumen.
    own: Option<(&'static str, f32)>,
    /// Sin el del juego.
    alone: bool,
    /// El juego está sin sonido.
    mute: bool,
    last: Option<Blow>,
}

static STATE: Mutex<State> = Mutex::new(State { own: None, alone: false, mute: false, last: None });
static REAL: Original = Original::new();
/// Lo último que ha sonado en el juego, para las pruebas.
#[cfg(feature = "dev")]
pub static HEARD: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Qué suena al golpear (`None`, lo del juego y ya está) y si se quita el del juego.
pub fn configure(own: Option<(&'static str, f32)>, alone: bool) {
    let new = {
        let mut s = state();
        let new = own.map(|o| o.0) != s.own.map(|o| o.0);
        (s.own, s.alone) = (own, alone);
        new
    };
    if let Some((name, _)) = own.filter(|_| new) {
        lex_sound::prepare(name);
    }
}

/// Si el volumen del juego está a cero, los de LeX tampoco suenan.
pub fn mute(on: bool) {
    state().mute = on;
}
/// Hace sonar uno, si el juego no está sin sonido.
pub fn play(name: &str, volume: f32) {
    if !state().mute {
        lex_sound::play(name, volume);
    }
}

/// Acabas de atacar a un jugador: lo que el juego haga sonar por eso ya está cubierto.
pub fn blow(now: f64, me: [f32; 3], rival: [f32; 3]) {
    state().last = Some(Blow { at: now, me, rival });
}
/// Dónde estáis ahora: el golpe lo ha movido.
pub fn follow(me: [f32; 3], rival: [f32; 3]) {
    if let Some(b) = &mut state().last {
        (b.me, b.rival) = (me, rival);
    }
}
/// Y suena el tuyo.
pub fn strike() {
    let own = state().own;
    if let Some((name, volume)) = own {
        play(name, volume);
    }
}

fn far(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt()
}

/// Si ese sonido es de tu último golpe: el de atacar, que sale de ti, o la queja de quien
/// lo recibe. Tu propia queja es la misma, pero sale de donde estás tú.
fn yours(name: &str, at: [f32; 3], blow: &Blow, now: f64) -> bool {
    let (me, rival) = (far(at, blow.me), far(at, blow.rival));
    now - blow.at < ANSWER
        && match name {
            "game.player.attack.strong" | "game.player.attack.nodamage" | "game.player.attack.critical" => me.min(rival) < NEAR,
            "game.player.hurt" => rival < NEAR && rival < me,
            _ => false,
        }
}

unsafe extern "system" fn sound(engine: usize, what: usize) -> usize {
    unsafe {
        if crate::active() {
            crate::log::guard("sonidos", || listen(what));
        }
        REAL.get::<Play>()(engine, what)
    }
}

/// Lo que va a sonar: si es de un golpe tuyo y ya suena el de LeX, se calla.
unsafe fn listen(what: usize) {
    let (own, alone, last) = {
        let s = state();
        (s.own.is_some(), s.alone, s.last)
    };
    let recent = last.filter(|b| own && alone && crate::now() - b.at < ANSWER);
    if recent.is_none() && !cfg!(feature = "dev") {
        return;
    }
    let (Some(name), Some(at)) = (memory::text(what, 64), memory::read::<[f32; 3]>(what + PLACE)) else { return };
    let hush = recent.is_some_and(|b| yours(&name, at, &b, crate::now()));
    #[cfg(feature = "dev")]
    {
        let mut heard = HEARD.lock().unwrap_or_else(|e| e.into_inner());
        if heard.len() > 200 {
            heard.drain(..100);
        }
        let from = last.map_or(String::new(), |b| format!(" a {:.0} ms del golpe, a {:.1} de mí y {:.1} del rival", (crate::now() - b.at) * 1000.0, far(at, b.me), far(at, b.rival)));
        heard.push(format!("{:.3} {name} {at:.1?} vol {:?}{from}{}", crate::now(), memory::read::<f32>(what + VOLUME), if hush { " CALLADO" } else { "" }));
    }
    if hush {
        unsafe { *((what + VOLUME) as *mut f32) = 0.0 };
    }
}

pub fn install(base: usize, at: u32) {
    match unsafe { inline::install((base + at as usize) as *const u8, sound as *const (), &REAL) } {
        Ok(()) => info!("sonidos del juego: listos"),
        Err(e) => warning!("sonidos del juego: {e:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_sounds_of_your_own_blow_are_silenced() {
        let b = Blow { at: 10.0, me: [0.0, 64.0, 0.0], rival: [0.0, 64.0, 3.0] };
        let (mine, his) = ([0.0, 65.6, 0.0], [0.2, 65.6, 3.4]);
        // El de atacar y la queja del rival, también cuando el servidor tarda.
        assert!(yours("game.player.attack.strong", mine, &b, 10.0));
        assert!(yours("game.player.hurt", his, &b, 10.25));
        // Tu queja es la misma, pero sale de ti: esa se oye.
        assert!(!yours("game.player.hurt", mine, &b, 10.1));
        // Otra pelea, otro momento u otra cosa.
        assert!(!yours("game.player.hurt", [12.0, 64.0, 3.0], &b, 10.1));
        assert!(!yours("game.player.attack.strong", [12.0, 64.0, 3.0], &b, 10.1));
        assert!(!yours("game.player.hurt", his, &b, 11.0));
        assert!(!yours("game.player.die", his, &b, 10.1));
        assert!(!yours("random.click", mine, &b, 10.1));
    }

    /// Todos los que se pueden elegir existen; el primero es «Ninguno».
    #[test]
    fn every_sound_you_can_choose_exists() {
        for name in lex_core::catalog::HIT_SOUNDS.iter().skip(1) {
            assert!(lex_sound::exists(name), "{name}");
        }
    }
}
