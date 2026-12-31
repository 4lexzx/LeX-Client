//! Si estás a algo o no haces nada. Tu mascota solo se luce, y solo te pasa por delante,
//! cuando no haces nada; y con alguien a quien no perder de vista, o recién salido de una
//! pelea, hay que estar quieto bastante más rato.

use lex_cosmetics::pets::brain::Mood;

/// Lo que se mira de ti en cada fotograma.
#[derive(Clone, Copy, Debug)]
pub struct Sign {
    pub pos: [f32; 3],
    /// Hacia dónde miras: hacia abajo y hacia el lado, en grados.
    pub look: [f32; 2],
    /// Agachado, tensando el arco, comiendo o cubriéndote.
    pub hands: bool,
    /// El último golpe que has dado o te han dado.
    pub fight: f64,
    /// Hay alguien cerca, o delante de ti.
    pub company: bool,
}

/// Lo que hay que estar quieto: a solas, y con la cámara sin mover.
const ALONE: [f64; 2] = [4.0, 1.5];
/// Y para que solo sea una pausa: a lo mejor la estás mirando.
const PAUSE: f64 = 0.6;
/// Con alguien ahí, o en este tiempo tras una pelea.
const WATCHED: f64 = 12.0;
const HEATED: f64 = 15.0;
/// Quien se asoma y se va sigue contando un rato.
const LINGERS: f64 = 3.0;

#[derive(Debug, Default)]
pub struct Calm {
    /// Dónde estabas y hacia dónde mirabas la última vez que te moviste.
    at: Option<([f32; 3], [f32; 2])>,
    /// Desde cuándo no haces nada con el cuerpo, y desde cuándo no mueves la cámara.
    hands: f64,
    eyes: f64,
    company: Option<f64>,
    free: bool,
}

impl Calm {
    /// Has tocado algo.
    pub fn stir(&mut self, now: f64) {
        self.hands = now;
    }

    /// Un fotograma: a qué estás.
    pub fn see(&mut self, now: f64, s: &Sign) -> Mood {
        let (pos, look) = *self.at.get_or_insert_with(|| {
            (self.hands, self.eyes) = (now, now);
            (s.pos, s.look)
        });
        let moved = (0..3).any(|i| (s.pos[i] - pos[i]).abs() > 0.02);
        // La mano que roza el ratón no cuenta.
        let turn = (s.look[1] - look[1] + 180.0).rem_euclid(360.0) - 180.0;
        let looked = turn.abs() > 1.0 || (s.look[0] - look[0]).abs() > 1.0;
        if moved || s.hands {
            self.hands = now;
        }
        if looked {
            self.eyes = now;
        }
        if moved || looked {
            self.at = Some((s.pos, s.look));
        }
        let before = self.company.is_some_and(|at| now - at < LINGERS);
        if s.company {
            if !before {
                // Acaba de aparecer alguien.
                self.eyes = now;
            }
            self.company = Some(now);
        }
        let (hands, eyes) = (now - self.hands, now - self.eyes);
        let alert = s.company || before || now - s.fight < HEATED;
        self.free = if alert {
            hands > WATCHED && eyes > WATCHED
        } else {
            // A solas y quieto puedes girar la cámara para verla.
            hands > ALONE[0] && (self.free || eyes > ALONE[1])
        };
        match (self.free, alert) {
            (true, _) => Mood::Free,
            (_, true) => Mood::Alert,
            _ if hands > PAUSE => Mood::Easy,
            _ => Mood::Busy,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    struct You {
        c: Calm,
        t: f64,
        s: Sign,
    }
    impl You {
        fn new() -> You {
            You { c: Calm::default(), t: 100.0, s: Sign { pos: [0.0, 64.0, 0.0], look: [0.0; 2], hands: false, fight: -99.0, company: false } }
        }
        /// Pasa ese rato, cambiando algo en cada fotograma, y dice cuánto ha estado libre.
        fn go(&mut self, seconds: f64, mut change: impl FnMut(&mut Sign, f64)) -> f64 {
            let (end, mut free) = (self.t + seconds, 0.0);
            while self.t < end {
                self.t += DT;
                change(&mut self.s, self.t);
                free += if self.c.see(self.t, &self.s) == Mood::Free { DT } else { 0.0 };
            }
            free
        }
    }

    #[test]
    fn a_few_seconds_doing_nothing() {
        let mut y = You::new();
        assert_eq!(y.go(3.9, |_, _| {}), 0.0);
        assert!(y.go(2.0, |_, _| {}) > 1.8);
        // Echas a andar: ni un truco.
        assert_eq!(y.go(5.0, |s, _| s.pos[0] += 0.07), 0.0);
        assert_eq!(y.go(3.9, |_, _| {}), 0.0);
        assert!(y.go(1.0, |_, _| {}) > 0.8);
        // Un clic o agacharte también cuentan.
        y.c.stir(y.t);
        assert_eq!(y.go(3.9, |_, _| {}), 0.0);
        y.go(1.0, |_, _| {});
        assert_eq!(y.go(1.0, |s, _| s.hands = true), 0.0);
    }

    #[test]
    fn it_knows_what_you_are_up_to() {
        let mut y = You::new();
        y.go(1.0, |_, _| {});
        assert_eq!(y.c.see(y.t, &y.s), Mood::Easy);
        y.c.stir(y.t);
        assert_eq!(y.c.see(y.t, &y.s), Mood::Busy);
        y.s.company = true;
        assert_eq!(y.c.see(y.t, &y.s), Mood::Alert);
        y.go(2.0, |s, _| s.company = false);
        assert_eq!(y.c.see(y.t, &y.s), Mood::Alert);
        y.go(1.5, |_, _| {});
        assert_eq!(y.c.see(y.t, &y.s), Mood::Easy);
        y.go(1.0, |_, _| {});
        assert_eq!(y.c.see(y.t, &y.s), Mood::Free);
    }

    /// A solas la miras girando la cámara y sigue a lo suyo; el ratón que tiembla no cuenta.
    #[test]
    fn you_can_look_at_it() {
        let mut y = You::new();
        y.go(6.0, |s, t| s.look[1] = (t * 9.0).sin() as f32 * 0.3);
        assert!(y.go(5.0, |s, _| s.look[1] += 0.8) > 4.9);
        // Pero andando mirando a todas partes no empieza.
        y.go(1.0, |s, _| s.pos[2] += 0.1);
        assert_eq!(y.go(8.0, |s, _| s.look[1] += 0.8), 0.0);
        // Dar la vuelta entera es quedarse mirando a otro lado, no a 360 grados.
        y.s.look[1] = 179.9;
        y.go(3.0, |_, _| {});
        assert!(y.go(2.0, |s, _| s.look[1] = -179.9) > 1.9);
    }

    /// Quieto, pero mirando a alguien.
    #[test]
    fn with_somebody_ahead_it_waits() {
        let mut y = You::new();
        y.go(8.0, |_, _| {});
        // Aparece alguien: para enseguida.
        assert_eq!(y.go(11.9, |s, _| s.company = true), 0.0);
        // Ni moviendo la cámara de vez en cuando para seguirlo.
        assert_eq!(y.go(60.0, |s, t| s.look[1] = ((t / 7.0).floor() * 5.0) as f32), 0.0);
        // Un buen rato sin tocar nada: no estás.
        assert!(y.go(20.0, |_, _| {}) > 6.0);
        // Se ha ido hace un momento, y vuelve a asomarse.
        assert_eq!(y.go(10.0, |s, t| (s.company, s.look[1]) = ((t / 2.0) as i64 % 2 == 0, ((t / 4.0).floor() * 5.0) as f32)), 0.0);
    }

    #[test]
    fn after_a_fight_it_waits_too() {
        let mut y = You::new();
        y.go(8.0, |_, _| {});
        y.s.fight = y.t;
        y.c.stir(y.t);
        assert_eq!(y.go(11.9, |_, _| {}), 0.0);
        assert!(y.go(6.0, |_, _| {}) > 5.0);
    }
}
