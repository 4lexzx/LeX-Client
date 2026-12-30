//! Desde dónde se le mira: con los pies en el suelo que hay pintado detrás, a la derecha de los
//! botones, y girándolo con el dedo.

use lex_cosmetics::model::V3;

/// La cámara está lejos: poca perspectiva, como en los menús del juego.
const FAR: f32 = 160.0;
/// Altura a la que mira, en unidades del modelo: el personaje mide 32.
const MIDDLE: f32 = 17.0;
/// De la pantalla, dónde empieza su sitio y a qué altura está el suelo.
const LEFT: f32 = 0.46;
const FLOOR: f32 = 0.87;
/// Las unidades del modelo que caben de alto, de cerca y de lejos.
const TALL: [f32; 2] = [42.0, 56.0];
/// Por dónde se ve mejor, y un poco desde arriba.
pub const HOME: f32 = 24.0;
pub const OVER: f32 = -6.0;

/// Hacia dónde queda un punto visto así, sin contar la distancia: a la izquierda, arriba y al
/// fondo.
fn turned(p: V3, yaw: f32, pitch: f32) -> V3 {
    let ([sy, sp], [cy, cp]) = ([yaw, pitch].map(|a| a.to_radians().sin()), [yaw, pitch].map(|a| a.to_radians().cos()));
    let (x, y, z) = (p[0], p[1] - MIDDLE, p[2]);
    let (x, z) = (x * cy + z * sy, z * cy - x * sy);
    [x, y * cp - z * sp, z * cp + y * sp]
}

/// Dónde se ve un punto con una unidad por píxel: hacia la derecha y hacia abajo.
fn flat(p: V3, yaw: f32, pitch: f32) -> [f32; 2] {
    let [x, y, z] = turned(p, yaw, pitch);
    let near = FAR / (FAR + z).max(1.0);
    [-x * near, -y * near]
}

/// Cuánto ocupa todo lo que se mueve, visto desde su sitio.
#[derive(Clone, Copy, Debug)]
pub struct Room {
    low: [f32; 2],
    high: [f32; 2],
}

impl Default for Room {
    fn default() -> Room {
        Room { low: [f32::MAX; 2], high: [f32::MIN; 2] }
    }
}

impl Room {
    pub fn add(&mut self, p: V3) {
        let at = flat(p, HOME, OVER);
        for i in 0..2 {
            (self.low[i], self.high[i]) = (self.low[i].min(at[i]), self.high[i].max(at[i]));
        }
    }
}

/// Lo grande que se le ve y dónde está, para una pantalla.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    size: [f32; 2],
    /// Píxeles por unidad del modelo.
    zoom: f32,
    /// En qué columna está.
    x: f32,
}

impl Camera {
    pub fn new(room: &Room, [w, h]: [f32; 2]) -> Camera {
        let wide = w * (1.0 - LEFT);
        let feet = flat([0.0; 3], HOME, OVER);
        let far = (h / TALL[1]).min(wide / TALL[1]);
        if room.low[0] >= room.high[0] {
            return Camera { size: [w, h], zoom: h / TALL[0], x: w - wide / 2.0 };
        }
        let fit = (wide * 0.97 / (room.high[0] - room.low[0])).min(h * (FLOOR - 0.03) / (feet[1] - room.low[1]).max(1.0));
        let zoom = fit.clamp(far, far.max(h / TALL[0]));
        // Si lo que lleva sobresale más por un lado, se le aparta un poco hacia el otro.
        let lean = ((room.low[0] + room.high[0]) / 2.0 * zoom).clamp(-wide * 0.16, wide * 0.16);
        Camera { size: [w, h], zoom, x: w - wide / 2.0 - lean }
    }

    /// Lo que lleva cada punto del modelo a su sitio en la pantalla, por columnas. Gira
    /// alrededor de sus pies, que no se mueven del suelo.
    pub fn matrix(&self, yaw: f32, pitch: f32) -> [[f32; 4]; 4] {
        let [w, h] = self.size;
        let feet = flat([0.0; 3], yaw, pitch)[1] * self.zoom;
        let shift = [self.x * 2.0 / w - 1.0, 1.0 - (FLOOR * h - feet) * 2.0 / h];
        // Todo es lineal: basta con ver a dónde van el origen y los tres ejes.
        let to = |p: V3, one: f32| {
            let [x, y, z] = turned(p, yaw, pitch);
            let away = (one * FAR + z) / FAR;
            // De cerca y de lejos, los límites de la profundidad.
            [-x * self.zoom * 2.0 / w + shift[0] * away, y * self.zoom * 2.0 / h + shift[1] * away, away * 1.5 - one, away]
        };
        let home = to([0.0; 3], 1.0);
        let axis = |i: usize| {
            let mut p = [0.0; 3];
            p[i] = 1.0;
            let end = to(p, 1.0);
            std::array::from_fn(|k| end[k] - home[k])
        };
        [axis(0), axis(1), axis(2), home]
    }

    /// Lo que mide una unidad del modelo, en píxeles.
    pub fn zoom(&self) -> f32 {
        self.zoom
    }
    pub fn x(&self) -> f32 {
        self.x
    }
}

/// Cuánto se ha girado: se arrastra, sigue un poco al soltarlo y al rato vuelve a su sitio.
#[derive(Clone, Copy, Debug)]
pub struct Turn {
    yaw: f32,
    pitch: f32,
    spin: f32,
    held: bool,
    /// Lo que se ha arrastrado desde el último paso.
    by: f32,
    /// Desde cuándo nadie lo toca, y cuánto lleva en marcha.
    alone: f32,
    time: f32,
}

impl Default for Turn {
    fn default() -> Turn {
        Turn { yaw: HOME, pitch: OVER, spin: 0.0, held: false, by: 0.0, alone: 0.0, time: 0.0 }
    }
}

/// Lo que se espera antes de devolverlo a su sitio.
const PATIENCE: f32 = 3.5;

impl Turn {
    pub fn hold(&mut self, held: bool) {
        self.held = held;
        self.alone = 0.0;
        if held {
            self.spin = 0.0;
        }
    }
    /// Arrastrado eso, en dp: hacia la derecha la cara va a la derecha.
    pub fn drag(&mut self, x: f32, y: f32) {
        self.by += x * 0.55;
        self.yaw += x * 0.55;
        self.pitch = (self.pitch - y * 0.22).clamp(-32.0, 10.0);
    }
    pub fn step(&mut self, dt: f32) {
        self.time += dt;
        let by = std::mem::take(&mut self.by);
        if self.held {
            self.spin = (self.spin * 0.7 + by / dt.max(1e-3) * 0.3).clamp(-900.0, 900.0);
            return;
        }
        self.yaw += self.spin * dt;
        self.spin *= (1.0 - dt * 4.0).max(0.0);
        self.alone += dt;
        let back = (self.alone - PATIENCE).clamp(0.0, 1.0) * dt * 2.4;
        let far = (HOME - self.yaw + 180.0).rem_euclid(360.0) - 180.0;
        self.yaw += far * back.min(1.0);
        self.pitch += (OVER - self.pitch) * back.min(1.0);
    }
    /// Desde dónde se le ve ahora: nunca quieto del todo.
    pub fn now(&self) -> [f32; 2] {
        [self.yaw + (self.time * 0.42).sin() * 5.0, self.pitch + (self.time * 0.31).cos() * 0.8]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(m: [[f32; 4]; 4], p: V3) -> [f32; 3] {
        let v: [f32; 4] = std::array::from_fn(|k| m[0][k] * p[0] + m[1][k] * p[1] + m[2][k] * p[2] + m[3][k]);
        [v[0] / v[3], v[1] / v[3], v[2] / v[3]]
    }
    fn room(w: f32) -> Room {
        let mut r = Room::default();
        for p in [[-w, 34.0, 4.0], [w, 34.0, 4.0], [-w, 0.0, 4.0], [w, 0.0, 4.0], [0.0; 3]] {
            r.add(p);
        }
        r
    }

    #[test]
    fn the_feet_stay_on_the_floor() {
        for size in [[2408.0, 1080.0], [1280.0, 720.0], [2000.0, 1500.0], [3200.0, 1440.0]] {
            for wide in [6.0, 24.0, 40.0] {
                let c = Camera::new(&room(wide), size);
                let mut last = None;
                for (yaw, pitch) in [(HOME, OVER), (HOME + 100.0, OVER), (-160.0, -32.0), (3.0, 10.0)] {
                    let [x, y, _] = put(c.matrix(yaw, pitch), [0.0; 3]);
                    assert!((y - (1.0 - 2.0 * FLOOR)).abs() < 0.001, "{size:?} {wide}: {y}");
                    // Ni tapa los botones ni se sale.
                    assert!(((LEFT * 2.0 - 1.0)..1.0).contains(&x) && last.is_none_or(|l: f32| (l - x).abs() < 0.001));
                    last = Some(x);
                    // Y todo cabe en la profundidad.
                    for p in [[60.0, 50.0, 60.0], [-60.0, 0.0, -60.0], [60.0, 0.0, -60.0], [-60.0, 50.0, 60.0]] {
                        assert!(put(c.matrix(yaw, pitch), p)[2].abs() < 1.0);
                    }
                }
                // La cabeza no se sale por arriba, y lo de más cerca tapa lo de más lejos.
                let m = c.matrix(0.0, 0.0);
                assert!((0.0..0.99).contains(&put(m, [0.0, 32.0, 0.0])[1]), "{size:?} {wide}");
                assert!(put(m, [0.0, 10.0, -8.0])[2] < put(m, [0.0, 10.0, 8.0])[2]);
            }
        }
    }

    #[test]
    fn it_turns_with_the_finger_and_goes_back_alone() {
        let mut t = Turn::default();
        let far = |t: &Turn| ((HOME - t.now()[0] + 180.0).rem_euclid(360.0) - 180.0).abs();
        t.hold(true);
        for _ in 0..20 {
            t.drag(6.0, 0.0);
            t.step(1.0 / 60.0);
        }
        assert!(far(&t) > 50.0);
        t.hold(false);
        let before = far(&t);
        for _ in 0..30 {
            t.step(1.0 / 60.0);
        }
        // Al soltarlo sigue un poco.
        assert!(far(&t) > before + 20.0, "{before} {}", far(&t));
        for _ in 0..600 {
            t.step(1.0 / 60.0);
        }
        assert!(far(&t) < 7.0, "{}", far(&t));
        // La cara va hacia donde se arrastra.
        let nose = |yaw: f32| flat([0.0, 28.0, -4.0], yaw, 0.0)[0];
        let mut t = Turn::default();
        t.drag(40.0, 0.0);
        assert!(nose(t.yaw) > nose(HOME) + 0.5);
    }
}
