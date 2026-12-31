//! Las flechas: cuáles son tuyas, con qué arco las has tirado, lo rápido que van y a quién
//! le dan.
//!
//! El paquete avisa de cada una que se dibuja. De quién es lo suele decir el servidor; si
//! no, es tuya la que aparece delante de tus ojos recién soltado el arco.

use super::world::{body, enters, length, sub};

/// Lo que hay que tensar un arco para que salga algo de él.
const LEAST: f64 = 0.1;
/// Lo que tarda como mucho en aparecer la flecha desde que lo sueltas.
const LATE: f64 = 1.5;
/// Cada cuánto se mide lo rápido que va: el juego la mueve a pasos.
const STEP: f64 = 0.06;
/// Los bloques por segundo con los que la estela mide todo lo suyo.
const FULL: f32 = 40.0;
/// Lo cerca de alguien que tiene que pasar para haberle dado, y los segundos de vuelo que
/// pueden faltar desde que se dejó de ver.
const NEAR: f32 = 1.2;
const LEFT: f32 = 0.3;

#[derive(Clone, Copy, Debug)]
struct Arrow {
    actor: usize,
    seen: f64,
    pos: [f32; 3],
    /// Dónde estaba la última vez que se midió, y cuándo.
    from: ([f32; 3], f64),
    /// Hacia dónde va, en bloques por segundo.
    way: [f32; 3],
    /// Lo larga que lleva la estela, de 0 a 1.
    tail: f32,
    /// El diseño de su arco, desde 1 (0, ninguno); `None` si no es tuya.
    bow: Option<usize>,
    /// Ya le ha dado a alguien.
    spent: bool,
}

/// Un disparo: cuándo, desde dónde, hacia dónde y con qué arco.
#[derive(Clone, Copy, Debug)]
struct Shot {
    at: f64,
    eyes: [f32; 3],
    look: [f32; 3],
    bow: usize,
}
impl Shot {
    /// Lo que se aparta un punto de la línea del disparo, y lo lejos que queda.
    fn aside(&self, pos: [f32; 3]) -> (f32, f32) {
        let to = sub(pos, self.eyes);
        let ahead = (0..3).map(|i| to[i] * self.look[i]).sum::<f32>();
        (length(sub(to, self.look.map(|v| v * ahead))), ahead)
    }
    /// Una flecha que aparece ahí puede ser la suya.
    fn fits(&self, pos: [f32; 3]) -> bool {
        let (aside, ahead) = self.aside(pos);
        (-1.0..16.0).contains(&ahead) && aside < 1.2 + ahead.max(0.0) * 0.1
    }
}

#[derive(Debug, Default)]
pub struct Arrows {
    all: Vec<Arrow>,
    /// Desde cuándo tensas.
    pulling: Option<f64>,
    /// Los disparos cuya flecha no se ha visto todavía.
    shots: Vec<Shot>,
    /// El diseño del arco que llevas en la mano; 0 si no llevas.
    held: usize,
}

impl Arrows {
    /// Lo que haces con lo que llevas en la mano. `bow`: el diseño, si es un arco.
    pub fn pull(&mut self, now: f64, pulling: bool, bow: Option<usize>, eyes: [f32; 3], look: [f32; 3]) {
        if let Some(bow) = bow {
            if pulling {
                self.pulling.get_or_insert(now);
            } else if self.pulling.take().is_some_and(|since| now - since >= LEAST) {
                self.shots.retain(|s| now - s.at < LATE);
                self.shots.push(Shot { at: now, eyes, look, bow });
            }
        } else {
            self.pulling = None;
        }
        self.held = bow.unwrap_or(0);
    }

    /// Una flecha que se está dibujando: el diseño de su arco si es tuya, desde 1 (0, sin
    /// diseño). `whose` dice si lo es, cuando se sabe seguro.
    pub fn see(&mut self, now: f64, actor: usize, pos: [f32; 3], whose: impl FnOnce() -> Option<bool>) -> Option<usize> {
        if let Some(a) = self.all.iter_mut().find(|a| a.actor == actor && now - a.seen < 1.0) {
            if now - a.from.1 >= STEP {
                let t = (now - a.from.1) as f32;
                a.way = sub(pos, a.from.0).map(|v| v / t);
                a.from = (pos, now);
            }
            // La estela no aparece ni se va de golpe.
            let long = (length(a.way) / FULL).min(1.0);
            a.tail += (long - a.tail) * ((now - a.seen) as f32 * 16.0).clamp(0.0, 1.0);
            (a.seen, a.pos) = (now, pos);
            return a.bow;
        }
        self.all.retain(|a| a.actor != actor && now - a.seen < 2.0);
        self.shots.retain(|s| now - s.at < LATE);
        let sure = whose();
        let shot = match sure {
            Some(true) => Some(0).filter(|_| !self.shots.is_empty()),
            Some(false) => None,
            None => self.shots.iter().position(|s| s.fits(pos)),
        }
        .map(|i| self.shots.remove(i));
        // Sin disparo que valga solo es tuya si es seguro: la de una ballesta, por ejemplo.
        let bow = shot.map(|s| s.bow).or(sure.filter(|yours| *yours).map(|_| self.held));
        let way = shot.map_or([0.0; 3], |s| s.look.map(|v| v * FULL * 1.3));
        self.all.push(Arrow { actor, seen: now, pos, from: (pos, now), way, tail: 0.0, bow, spent: false });
        bow
    }

    /// Lo larga que lleva la estela esa flecha, de 0 a 1.
    pub fn tail(&self, actor: usize) -> f32 {
        self.all.iter().find(|a| a.actor == actor).map_or(0.0, |a| a.tail)
    }

    /// A quien está ahí le acaban de hacer daño: si ha sido una flecha tuya, el diseño de su
    /// arco y dónde le ha dado.
    pub fn hits(&mut self, now: f64, feet: [f32; 3]) -> Option<(usize, [f32; 3])> {
        let [low, high] = body(feet);
        // El punto de su cuerpo más cercano a uno de fuera, y a cuánto queda.
        let onto = |p: [f32; 3]| {
            let at: [f32; 3] = std::array::from_fn(|i| p[i].clamp(low[i], high[i]));
            (length(sub(p, at)), at)
        };
        // Lo último que se vio de ella puede ser de unos pasos antes de llegar.
        let lands = |a: &Arrow| {
            let on = |t: f32| std::array::from_fn(|i| a.pos[i] + a.way[i] * t);
            let straight = enters(a.pos, a.way, feet).filter(|t| *t < LEFT).map(|t| (0.0, on(t)));
            straight.or_else(|| (0..=20).map(|k| onto(on(LEFT * k as f32 / 20.0))).min_by(|a, b| a.0.total_cmp(&b.0)).filter(|h| h.0 < NEAR))
        };
        let flying = |a: &Arrow| a.bow.is_some() && !a.spent && now - a.seen < 0.6 && length(a.way) > 4.0;
        let near = self.all.iter().enumerate().filter(|(_, a)| flying(a)).filter_map(|(i, a)| Some((i, lands(a)?))).min_by(|a, b| a.1.0.total_cmp(&b.1.0));
        if let Some((i, (_, at))) = near {
            self.all[i].spent = true;
            return self.all[i].bow.map(|bow| (bow, at));
        }
        // De cerca llega antes de que dé tiempo a dibujarla.
        let middle = [feet[0], feet[1] + 1.0, feet[2]];
        let i = self.shots.iter().position(|s| {
            let (aside, ahead) = s.aside(middle);
            now - s.at < 0.8 && (0.0..14.0).contains(&ahead) && aside < 1.3
        })?;
        let s = self.shots.remove(i);
        let ahead = enters(s.eyes, s.look, feet).unwrap_or_else(|| s.aside(middle).1);
        Some((s.bow, onto(std::array::from_fn(|i| s.eyes[i] + s.look[i] * ahead)).1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EYES: [f32; 3] = [0.0, 65.6, 0.0];
    const LOOK: [f32; 3] = [0.0, 0.0, 1.0];

    /// Tensa un segundo y suelta.
    fn shot(a: &mut Arrows, t: &mut f64, bow: usize) {
        for _ in 0..60 {
            *t += 1.0 / 60.0;
            a.pull(*t, true, Some(bow), EYES, LOOK);
        }
        *t += 1.0 / 60.0;
        a.pull(*t, false, Some(bow), EYES, LOOK);
    }
    /// La flecha 7 vuela `seconds` desde `z`; devuelve lo último que se contestó.
    fn fly(a: &mut Arrows, t: &mut f64, z: &mut f32, seconds: f32, whose: Option<bool>) -> Option<usize> {
        let mut last = None;
        for _ in 0..(seconds * 60.0) as usize {
            *t += 1.0 / 60.0;
            *z += 50.0 / 60.0;
            last = a.see(*t, 7, [0.0, 65.5, *z], || whose);
        }
        last
    }

    #[test]
    fn yours_is_the_one_that_leaves_your_bow() {
        let (mut a, mut t) = (Arrows::default(), 10.0);
        // Sin haber tirado nada, no es tuya.
        assert_eq!(a.see(t, 3, [0.0, 65.5, 1.0], || None), None);
        shot(&mut a, &mut t, 4);
        // La de otro que pasa a la vez, tampoco.
        assert_eq!(a.see(t, 4, [6.0, 65.0, 9.0], || None), None);
        let mut z = 0.5;
        assert_eq!(fly(&mut a, &mut t, &mut z, 0.5, None), Some(4));
        assert!(a.tail(7) > 0.95, "{}", a.tail(7));
        // Cada disparo es una flecha: la siguiente que pasa por ahí ya no lo es.
        assert_eq!(a.see(t, 8, [0.0, 65.5, 1.0], || None), None);
        // Clavada ya no deja estela, y sigue siendo tuya.
        for _ in 0..40 {
            t += 1.0 / 60.0;
            assert_eq!(a.see(t, 7, [0.0, 65.5, z], || None), Some(4));
        }
        assert!(a.tail(7) < 0.02, "{}", a.tail(7));
    }

    /// Si el servidor dice de quién es, no hay nada que adivinar.
    #[test]
    fn the_server_knows_best() {
        let (mut a, mut t) = (Arrows::default(), 10.0);
        shot(&mut a, &mut t, 2);
        assert_eq!(a.see(t, 5, [0.0, 65.5, 1.0], || Some(false)), None);
        assert_eq!(a.see(t, 6, [3.0, 65.5, 20.0], || Some(true)), Some(2));
    }

    /// Un toque sin tensar no tira nada, ni cambiar de objeto a medias.
    #[test]
    fn letting_go_is_not_always_a_shot() {
        let (mut a, mut t) = (Arrows::default(), 10.0);
        a.pull(t, true, Some(1), EYES, LOOK);
        t += 0.05;
        a.pull(t, false, Some(1), EYES, LOOK);
        assert!(a.shots.is_empty());
        a.pull(t, true, Some(1), EYES, LOOK);
        t += 0.6;
        a.pull(t, false, None, EYES, LOOK);
        a.pull(t + 0.1, false, Some(1), EYES, LOOK);
        assert!(a.shots.is_empty());
    }

    #[test]
    fn it_knows_who_your_arrow_has_hit() {
        let (mut a, mut t) = (Arrows::default(), 10.0);
        shot(&mut a, &mut t, 3);
        let mut z = 0.5;
        fly(&mut a, &mut t, &mut z, 0.3, None);
        // Deja de dibujarse un poco antes de llegar; al de al lado no le ha dado.
        t += 0.1;
        let feet = [0.2, 64.0, z + 5.0];
        assert_eq!(a.hits(t, [4.0, 64.0, z + 5.0]), None);
        let (bow, at) = a.hits(t, feet).unwrap();
        assert_eq!(bow, 3);
        assert!(length(sub(at, [0.2, 65.5, z + 4.7])) < 0.5, "{at:?}");
        // Una flecha, un golpe.
        assert_eq!(a.hits(t, feet), None);
    }

    /// Pegado a ti, la flecha llega antes de que se vea.
    #[test]
    fn point_blank_counts_too() {
        let (mut a, mut t) = (Arrows::default(), 10.0);
        shot(&mut a, &mut t, 0);
        t += 0.1;
        assert_eq!(a.hits(t, [0.0, 64.0, -3.0]), None);
        assert_eq!(a.hits(t, [0.3, 64.0, 3.0]).map(|h| h.0), Some(0));
        assert_eq!(a.hits(t, [0.3, 64.0, 3.0]), None);
        // Una clavada junto a él no le ha hecho nada.
        shot(&mut a, &mut t, 1);
        for _ in 0..60 {
            t += 1.0 / 60.0;
            a.see(t, 9, [0.0, 64.1, 2.0], || Some(true));
        }
        assert_eq!(a.hits(t, [0.0, 64.0, 2.2]), None);
    }
}
