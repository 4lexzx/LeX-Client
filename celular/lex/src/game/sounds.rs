//! Cómo suenan tus golpes: el sonido que elijas, al atacar, y el del juego callado.
//!
//! Igual que en PC: el tuyo suena en el mismo momento de atacar, sin esperar al
//! servidor, y a los que haga sonar el juego por ese golpe se les baja el volumen a
//! cero. Lo demás de la pelea se oye como siempre. Aquí el juego guarda lo que va a
//! sonar de otra forma, así que el archivo es propio.

use std::sync::{Mutex, MutexGuard};

use super::memory;
use crate::hook::{Original, vtable};
use crate::{info, warning};

/// El motor de sonido y lo que se le pide.
type Play = unsafe extern "C" fn(usize, usize) -> usize;
/// En lo que se le pide: el nombre va primero; después, dónde y con qué volumen.
const PLACE: usize = 0x18;
const VOLUME: usize = 0x24;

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

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Qué suena al golpear (`None`, lo del juego y ya está) y si se quita el del juego.
pub fn configure(own: Option<(&'static str, f32)>, alone: bool) {
    let mut s = state();
    (s.own, s.alone) = (own, alone);
}

/// Hay con quién pelear: todo listo para que tampoco tarde el primer golpe.
pub fn ready() {
    let s = state();
    if let Some((name, _)) = s.own.filter(|_| !s.mute) {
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

unsafe extern "C" fn sound(engine: usize, what: usize) -> usize {
    unsafe {
        if crate::active() {
            crate::log::guard("sonidos", || listen(what));
        }
        REAL.get::<Play>()(engine, what)
    }
}

/// Lo que va a sonar: si es de un golpe tuyo y ya suena el de LeX, se calla.
fn listen(what: usize) {
    let (own, alone, last) = {
        let s = state();
        (s.own.is_some(), s.alone, s.last)
    };
    let Some(b) = last.filter(|b| own && alone && crate::now() - b.at < ANSWER) else { return };
    let (Some(name), Some(at)) = (memory::text(what, 64), memory::read::<[f32; 3]>(what + PLACE)) else { return };
    if yours(&name, at, &b, crate::now()) && memory::read::<f32>(what + VOLUME).is_some_and(|v| (0.0..=16.0).contains(&v)) {
        memory::write(what + VOLUME, 0.0f32);
    }
}

/// `slot`: en la tabla del motor de sonido, la función por la que pasa todo.
pub fn install(base: usize, slot: u32) {
    if unsafe { vtable::replace((base + slot as usize) as *mut *const (), 0, sound as *const (), &REAL) } {
        info!("sonidos del juego: listos");
    } else {
        warning!("sonidos del juego: no se pudo enganchar");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_sounds_of_your_own_blow_are_silenced() {
        let b = Blow { at: 10.0, me: [0.0, 64.0, 0.0], rival: [0.0, 64.0, 3.0] };
        let (mine, his) = ([0.0, 65.6, 0.0], [0.2, 65.6, 3.4]);
        assert!(yours("game.player.attack.strong", mine, &b, 10.0));
        assert!(yours("game.player.hurt", his, &b, 10.25));
        // Tu queja es la misma, pero sale de ti: esa se oye.
        assert!(!yours("game.player.hurt", mine, &b, 10.1));
        // Otra pelea, otro momento u otra cosa.
        assert!(!yours("game.player.hurt", [12.0, 64.0, 3.0], &b, 10.1));
        assert!(!yours("game.player.hurt", his, &b, 11.0));
        assert!(!yours("game.player.die", his, &b, 10.1));
    }

    /// Lo que se le pide al motor, como lo guarda Android: el nombre ocupa 24 bytes.
    #[test]
    fn the_games_own_sound_goes_silent_and_the_rest_is_heard() {
        #[repr(C)]
        struct Asked {
            name: [u8; 24],
            place: [f32; 3],
            volume: f32,
        }
        let asked = |name: &str, place: [f32; 3]| {
            let mut a = Asked { name: [0; 24], place, volume: 1.0 };
            a.name[0] = (name.len() as u8) << 1;
            a.name[1..=name.len()].copy_from_slice(name.as_bytes());
            a
        };
        configure(Some(("Pop", 0.5)), true);
        blow(crate::now(), [0.0; 3], [0.0, 0.0, 3.0]);
        let (his, mine, other) = (asked("game.player.hurt", [0.0, 1.6, 3.0]), asked("game.player.hurt", [0.0, 1.6, 0.0]), asked("random.click", [0.0; 3]));
        for a in [&his, &mine, &other] {
            listen(std::ptr::from_ref(a) as usize);
        }
        let heard = |a: &Asked| unsafe { std::ptr::from_ref(&a.volume).read_volatile() };
        assert_eq!((heard(&his), heard(&mine), heard(&other)), (0.0, 1.0, 1.0));
        // Sin elegir ninguno se oye el de siempre.
        configure(None, true);
        let his = asked("game.player.hurt", [0.0, 1.6, 3.0]);
        listen(std::ptr::from_ref(&his) as usize);
        assert_eq!(heard(&his), 1.0);
    }
}
