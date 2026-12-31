//! El esqueleto: convierte lo que hace la mascota en giros de cada hueso, en
//! cada fotograma. Los pies se apoyan de verdad (se calcula la rodilla), el
//! cuello y la cola son cadenas con peso que siguen al cuerpo con retraso, y al
//! cambiar de una cosa a otra se pasa de una postura a la siguiente sin saltos.

use std::f32::consts::TAU;

use super::air;
use super::brain::{Act, Brain, Nature, Sight, Spring, Star, Temper, ease, turn};
use super::ground;
use crate::draw::Pose as Place;
use crate::model::{ACROSS, V3};

// --- lo que se manda al modelo, en este orden ---

/// Sitio respecto a tus pies, en píxeles y con tus ejes; giro y tamaño.
pub const X: usize = 0;
pub const Y: usize = 1;
pub const Z: usize = 2;
pub const YAW: usize = 3;
pub const SIZE: usize = 4;
/// Cuerpo: altura, cabeceo, inclinación y giro.
pub const BODY_Y: usize = 5;
pub const BODY_P: usize = 6;
pub const BODY_R: usize = 7;
pub const BODY_W: usize = 8;
/// Cuarto trasero (en las que laten: cuánto se estiran y se aplastan).
pub const REAR_P: usize = 9;
pub const REAR_W: usize = 10;
/// Tres trozos de cuello: cabeceo y giro.
pub const NECK: usize = 11;
pub const HEAD_P: usize = 17;
pub const HEAD_W: usize = 18;
pub const HEAD_R: usize = 19;
pub const JAW: usize = 20;
pub const EAR: usize = 21;
pub const LIDS: usize = 23;
/// Abierta (1) o plegada (0); llama de la boca, y vuelta continua de lo que gire.
pub const OPEN: usize = 24;
pub const FIRE: usize = 25;
pub const TURN: usize = 26;
/// Ala: sube, va hacia atrás, se tuerce, codo, abanico, muñeca, punta y vuelta.
pub const WING: usize = 27;
/// Cuatro patas de muslo, caña, pie y dedos: delante izquierda y derecha, y
/// detrás igual. En los cuerpos largos, aquí van sus trozos.
pub const LEG: usize = 35;
/// Ocho trozos de cola: sube y gira.
pub const TAIL: usize = 51;
/// Lo propio de cada clase.
pub const MORE: usize = 67;
pub const COUNT: usize = 96;

pub const LINKS: usize = 8;
pub type Pose = [f32; COUNT];

/// Brazos: hombro que sube, que se abre, y codo; izquierdo y derecho.
pub const ARM: usize = MORE;
/// La Muerte: su pozo, quién mira desde dentro, la guadaña y su tajo, y las
/// calaveras que la rondan (vuelta y lo lejos que van).
pub const HOLE: usize = MORE + 6;
pub const PEEP: usize = MORE + 7;
pub const SCYTHE: usize = MORE + 8;
pub const SLASH: usize = MORE + 11;
pub const ORBIT: usize = MORE + 12;
/// Un pájaro: abanico de la cola, cuánta cadena cuelga y si va posado en ti.
pub const FAN: usize = MORE;
pub const REEL: usize = MORE + 1;
pub const SEAT: usize = MORE + 2;
/// Bigotes largos: cinco trozos a cada lado, de subida y giro.
pub const WHISKER: usize = MORE;
pub const WHISKERS: usize = 5;
/// Ocho patas de giro, subida y rodilla; y las pinzas, donde las otras llevan las
/// alas.
pub const CRAWL: usize = MORE;
pub const CLAW: usize = WING;
/// Lo que sale con la animación propia de cada una: tres valores suyos.
pub const STAR: usize = MORE + 26;
/// La capa del gato, en los valores de las alas: cuatro caídas, cuánto rodean los
/// paños de los lados y sus vueltas, el vaivén, y lo desplegadas que van. Aquí,
/// de dónde cuelga (hacia delante y altura) y lo que mide cada trozo.
pub const CAPE: V3 = [2.2, 7.0, 2.5];

/// Píxeles del modelo que hay en un bloque: el jugador se dibuja al 93,75 %.
pub const PIXELS: f32 = 16.0 / 0.9375;

pub(super) type P2 = [f32; 2];

/// Medidas de un animal, en píxeles: hacia delante y altura.
#[derive(Clone, Copy, Debug)]
pub struct Beast {
    pub core: P2,
    pub front: P2,
    pub hind: P2,
    pub waist: P2,
    /// Mitad de lo que separa las patas de delante y las de atrás.
    pub wide: P2,
    /// Muslo y caña, hasta el tobillo.
    pub fore: P2,
    pub back: P2,
    /// Del tobillo al suelo. Con `meta`, del dedo al suelo.
    pub ankle: f32,
    /// Lo que mide el pie levantado de los que andan de puntillas.
    pub meta: f32,
    /// Del centro del cuerpo a la barriga.
    pub belly: f32,
    /// La mitad de lo gorda que es una pata, y lo que sale el pie por delante
    /// del tobillo.
    pub stout: f32,
    pub sole: f32,
    /// Dónde empieza cada trozo del cuello, y la cabeza.
    pub neck: [P2; 4],
    pub jaw: P2,
    /// La barbilla: lo más bajo de la cabeza por delante y la mitad de su ancho;
    /// nunca atraviesa el suelo. Con ancho 0 no se mira.
    pub chin: V3,
    /// Las cabezas de los lados: cuánto se abren, en grados, y cuánto bajan.
    pub heads: P2,
    /// Dónde empieza la cola y cuánto mide cada trozo.
    pub tail: P2,
    pub link: f32,
    /// Cómo la lleva: grados hacia arriba al salir, por el medio y en la punta.
    pub rise: [f32; 3],
    /// Cuánto la mueve de lado a lado.
    pub wag: f32,
    /// Tamaño con el que se dibuja.
    pub size: f32,
    /// Cuánto se yergue al flotar, en grados, y cuánto se hunde en el suelo.
    pub tilt: f32,
    pub deep: f32,
    /// Hacia dónde dobla la pata de delante: −1, la rodilla hacia delante; 1, el
    /// codo hacia atrás.
    pub elbow: f32,
    /// Cuánto baja la cabeza y se agazapa al andar, como quien acecha (0 a 1).
    pub prowl: f32,
    /// Lo que le sobresalen los pinchos de codos y ancas: al tumbarse descansa
    /// en ellos, no se le clavan en el suelo.
    pub spur: f32,
    /// Las que reptan: cuánto se curva en S y se le enrosca la cola al parar.
    pub coil: f32,
}
/// De donde parten todas: cada una dice solo lo suyo.
pub const PLAIN: Beast = Beast {
    core: [0.0, 7.0],
    front: [4.0, 6.0],
    hind: [-4.0, 6.0],
    waist: [-0.6, 7.0],
    wide: [2.0, 2.0],
    fore: [0.0; 2],
    back: [0.0; 2],
    ankle: 1.0,
    meta: 0.0,
    belly: 2.4,
    stout: 1.0,
    sole: 2.0,
    neck: [[4.0, 8.0], [4.6, 8.6], [5.2, 9.2], [5.8, 9.8]],
    jaw: [7.0, 9.0],
    chin: [0.0; 3],
    heads: [0.0; 2],
    tail: [-5.0, 7.0],
    link: 0.0,
    rise: [0.0; 3],
    wag: 1.0,
    size: 1.0,
    tilt: 60.0,
    deep: 0.0,
    elbow: -1.0,
    prowl: 0.0,
    spur: 0.0,
    coil: 0.0,
};

#[derive(Clone, Copy, Debug)]
pub enum Rig {
    Beast(Beast),
    /// Dos patas grandes y dos bracitos.
    Rex(Beast),
    /// Dragón de dos patas: siempre erguido en el aire.
    Wyvern(Beast),
    /// Dragón largo: la cabeza va delante y el cuerpo sigue su camino.
    Serpent(Snake),
    /// Medio cuerpo erguido y la cola barriendo el suelo.
    Cobra(Beast),
    Bird(Beast),
    /// Cuatro patas y capa: vuela erguido y se sienta.
    Caped(Beast),
    Spirit(Beast),
    /// Con túnica: flota a ras de suelo y se hunde en él.
    Reaper(Beast),
    /// Ocho patas.
    Crawler(Beast),
}

/// Un cuerpo largo: lo que mide cada trozo y a qué altura va su eje.
#[derive(Clone, Copy, Debug)]
pub struct Snake {
    pub piece: f32,
    pub axis: f32,
    pub size: f32,
    /// De dónde salen los bigotes (a un lado, altura y hacia delante) y cuánto
    /// mide cada trozo; 0 si no tiene.
    pub whisker: [f32; 4],
    /// Cuánto ondula hacia los lados y de arriba abajo.
    pub wave: P2,
}
pub const PIECES: usize = 14;
/// Dónde va el cabeceo de cada trozo del cuerpo largo; el giro, al lado.
pub const fn piece(i: usize) -> usize {
    LEG + i * 2
}
/// Los trozos erguidos de una cobra: cabeceo y hacia un lado.
pub const RAISED: usize = 5;

// --- sitios y giros ---

/// Un sitio con sus ejes, en el mundo y en píxeles.
#[derive(Clone, Copy, Debug)]
pub(super) struct Frame {
    pub o: V3,
    pub ax: [V3; 3],
}
impl Frame {
    /// Los ejes del modelo: su −z mira hacia `yaw` y su −x es la derecha.
    pub fn facing(o: V3, yaw: f32) -> Frame {
        let (s, c) = yaw.to_radians().sin_cos();
        Frame { o, ax: [[c, 0.0, s], [0.0, 1.0, 0.0], [s, 0.0, -c]] }
    }
    pub fn dir(&self, v: V3) -> V3 {
        std::array::from_fn(|k| v[0] * self.ax[0][k] + v[1] * self.ax[1][k] + v[2] * self.ax[2][k])
    }
    pub fn at(&self, p: V3) -> V3 {
        add(self.o, self.dir(p))
    }
    /// Una dirección del mundo, con estos ejes.
    pub fn local(&self, w: V3) -> V3 {
        self.ax.map(|a| a[0] * w[0] + a[1] * w[1] + a[2] * w[2])
    }
    /// Después de cabecear y girar, y puesto en otro sitio.
    pub fn turned(&self, tip: f32, turn: f32, o: V3) -> Frame {
        let ((sx, cx), (sy, cy)) = (tip.to_radians().sin_cos(), turn.to_radians().sin_cos());
        Frame { o, ax: [self.dir([cy, 0.0, -sy]), self.dir([-sy * sx, cx, -cy * sx]), self.dir([sy * cx, sx, cy * cx])] }
    }
    /// Un punto de un hueso ya colocado en el modelo.
    pub fn on(&self, bone: Place, p: V3) -> Frame {
        let put = |p: V3| {
            let [x, y, z] = bone.at([-p[0], p[1], p[2]]);
            [-x, y, z]
        };
        let o = put(p);
        let ax = std::array::from_fn(|i| {
            let mut e = p;
            e[i] += 1.0;
            self.dir(minus(put(e), o))
        });
        Frame { o: self.at(o), ax }
    }
}
pub(super) fn add(a: V3, b: V3) -> V3 {
    std::array::from_fn(|k| a[k] + b[k])
}
pub(super) fn minus(a: V3, b: V3) -> V3 {
    std::array::from_fn(|k| a[k] - b[k])
}
pub(super) fn times(a: V3, by: f32) -> V3 {
    a.map(|v| v * by)
}
pub(super) fn size(a: V3) -> f32 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}
/// Hacia dónde apunta algo dibujado hacia atrás (+z) con este cabeceo y giro.
pub(super) fn aim([tip, turn]: P2) -> V3 {
    let ((sx, cx), (sy, cy)) = (tip.to_radians().sin_cos(), turn.to_radians().sin_cos());
    [sy * cx, sx, cy * cx]
}
pub(super) fn bearing(l: V3) -> P2 {
    [(l[1] / size(l).max(1e-5)).clamp(-1.0, 1.0).asin().to_degrees(), l[0].atan2(l[2]).to_degrees()]
}

/// Una cadena: colas, bigotes, telas y lo que cuelga. Cada trozo quiere su postura
/// detrás del anterior, pero llega tarde y arrastra la inercia de lo que se mueve.
#[derive(Clone, Debug, Default)]
pub(super) struct Rope {
    /// Hacia dónde apunta cada trozo, y lo deprisa que gira.
    dir: Vec<V3>,
    spin: Vec<V3>,
    /// Los giros que ha dado de cada uno.
    last: Vec<P2>,
    /// Dónde acaba cada uno.
    pub at: Vec<V3>,
    root: V3,
    speed: V3,
}
/// Cómo es la cadena.
#[derive(Clone, Copy)]
pub(super) struct Cord {
    pub link: f32,
    /// Lo rápido que vuelve a su postura, al empezar y en la punta.
    pub pull: P2,
    /// Por debajo de 0,7 se pasa de largo antes de parar.
    pub damp: f32,
    /// Lo que tira de cada trozo: el peso, los acelerones y el aire al avanzar.
    pub weight: f32,
    pub jerk: f32,
    pub drag: f32,
    /// Lo más que se aparta de su postura cada trozo, en grados.
    pub bend: f32,
    /// Altura del suelo, y su grosor por debajo.
    pub floor: f32,
    pub thick: P2,
    /// Sin músculo: cuelga hacia abajo mire a donde mire lo de arriba, y queda al
    /// menos así de por delante de donde se agarra.
    pub loose: Option<f32>,
    /// Se apoya en algo a esta altura hasta así de por delante, donde se acaba.
    pub ledge: Option<P2>,
    /// Lo que mide en tu cuerpo un píxel del suyo, para no metérsete dentro; 0 si
    /// da igual.
    pub you: f32,
}
/// Lo ancho que eres a cada altura, en píxeles desde tu centro: piernas, brazos y
/// cabeza. Por encima, nada.
pub(super) fn girth(y: f32) -> f32 {
    (4.5 + 3.9 * ease(10.0, 13.0, y) * (1.0 - ease(23.0, 26.0, y))) * (1.0 - ease(31.5, 34.0, y))
}
/// La misma dirección, apartada lo justo para que la punta no se te meta dentro.
fn aside(d: V3, from: V3, link: f32, px: f32, thick: f32) -> V3 {
    let p = add(from, times(d, link));
    let (far, wide) = (p[0].hypot(p[2]), girth(p[1] * px));
    let wide = wide / px + thick * (wide / 4.0).min(1.0);
    if far >= wide || far < 1e-3 {
        return d;
    }
    unit(minus([p[0] * wide / far, p[1], p[2] * wide / far], from))
}
impl Rope {
    /// `rest` son los giros que busca y salen los que tiene. `gone` es lo que te
    /// has movido tú desde el fotograma anterior, en píxeles.
    pub fn step(&mut self, base: &Frame, ahead: V3, c: &Cord, rest: &mut [f32], gone: V3, dt: f32) {
        let n = rest.len() / 2;
        let goal: Vec<P2> = (0..n).map(|i| [rest[i * 2], rest[i * 2 + 1]]).collect();
        let moved = add(minus(base.o, self.root), gone);
        self.root = base.o;
        if self.dir.len() != n || size(moved) > 40.0 {
            let mut f = *base;
            (self.dir, self.spin, self.at, self.speed) = (vec![], vec![[0.0; 3]; n], vec![base.o; n], [0.0; 3]);
            self.last = goal.clone();
            for g in &goal {
                let to = if c.loose.is_some() { [0.0, -1.0, 0.0] } else { f.dir(aim(*g)) };
                self.dir.push(to);
                f = f.turned(g[0], g[1], f.o);
            }
        }
        // Lo que se mueve de donde cuelga: la diferencia con lo de hace nada es el
        // acelerón.
        let fast = times(moved, 1.0 / dt);
        let late = minus(fast, self.speed);
        self.speed = add(self.speed, times(late, 1.0 - (-16.0 * dt).exp()));
        let much = size(late).max(1.0);
        let late = times(late, much.min(60.0) / much * 16.0);
        let mut push: V3 = std::array::from_fn(|k| -late[k] * c.jerk - self.speed[k] * c.drag);
        push[1] -= c.weight;

        let parts = (dt / 0.008).ceil().max(1.0);
        let h = dt / parts;
        for _ in 0..parts as usize {
            let mut f = *base;
            for i in 0..n {
                let t = i as f32 / (n - 1).max(1) as f32;
                let to = if c.loose.is_some() { [0.0, -1.0, 0.0] } else { f.dir(aim(goal[i])) };
                let k = c.pull[0] + (c.pull[1] - c.pull[0]) * t;
                let (old, mut v) = (self.dir[i], self.spin[i]);
                for a in 0..3 {
                    v[a] += ((to[a] - old[a]) * k * k - v[a] * 2.0 * c.damp * k + push[a]) * h;
                }
                let mut new = unit(add(old, times(v, h)));
                // Ni se parte ni atraviesa el suelo.
                if c.loose.is_none_or(|w| w <= 0.0) {
                    new = within(new, to, c.bend * 1.15);
                }
                // Cerca del suelo ya no baja a plomo: el siguiente trozo tiene que
                // poder tenderse sin partirse.
                let out = |p: V3| ahead[0] * p[0] + ahead[1] * p[1] + ahead[2] * p[2];
                let resting = c.ledge.filter(|l| out(f.o) - out(base.o) < l[1]);
                let high = if let Some([ledge, _]) = resting { (f.o[1] - ledge) / c.link } else { (f.o[1] - c.floor - c.thick[0] - (c.thick[1] - c.thick[0]) * t) / c.link };
                let steep = if high < 0.707 { high } else { 0.707 + (high - 0.707) * 0.293 };
                let mut held = above(new, f.o, c.link, [0.0, 1.0, 0.0], f.o[1] - steep * c.link);
                if let Some(front) = c.loose.filter(|w| *w > 0.0) {
                    let low = ahead[0] * base.o[0] + ahead[1] * base.o[1] + ahead[2] * base.o[2] + front.min(c.link * 0.9 * (i + 1) as f32);
                    held = above(held, f.o, c.link, ahead, low);
                }
                if c.you > 0.0 {
                    held = aside(held, f.o, c.link, c.you, c.thick[0] + (c.thick[1] - c.thick[0]) * t);
                }
                // Ni al chocar con algo se da la vuelta de golpe.
                let (gap, most) = (minus(held, old), 15.7 * h);
                if size(gap) > most {
                    held = unit(add(old, times(gap, most / size(gap))));
                }
                // Ni se dobla del todo sobre el trozo de antes.
                if i > 0 {
                    held = within(held, f.dir(aim([0.0; 2])), 80.0);
                }
                let mut angles = bearing(f.local(held));
                // La misma dirección se escribe de dos maneras: al pasar por la vertical
                // sigue por la que iba, sin girar sobre sí mismo.
                let was = self.last[i];
                let near = |a: P2| [was[0] + turn(a[0] - was[0]), was[1] + turn(a[1] - was[1])];
                let far = |a: P2| (a[0] - was[0]).abs() + (a[1] - was[1]).abs();
                let (one, two) = (near(angles), near([180.0 - angles[0], angles[1] + 180.0]));
                let to = if far(two) < far(one) { two } else { one };
                let most = 1700.0 * h;
                let by = |k: usize| was[k] + (to[k] - was[k]).clamp(-most, most);
                angles = [by(0).clamp(-128.0, 128.0), turn(by(1))];
                held = f.dir(aim(angles));
                self.last[i] = angles;
                self.spin[i] = times(minus(held, old), 1.0 / h);
                self.dir[i] = held;
                (rest[i * 2], rest[i * 2 + 1]) = (angles[0], angles[1]);
                self.at[i] = add(f.o, times(held, c.link));
                f = f.turned(angles[0], angles[1], self.at[i]);
            }
        }
    }
}
fn unit(a: V3) -> V3 {
    times(a, 1.0 / size(a).max(1e-5))
}
/// La dirección más parecida a `d` que no se aparta de `to` más de esos grados.
fn within(d: V3, to: V3, most: f32) -> V3 {
    let along = d[0] * to[0] + d[1] * to[1] + d[2] * to[2];
    let (s, c) = most.to_radians().sin_cos();
    if along >= c {
        return d;
    }
    let side = minus(d, times(to, along));
    if size(side) < 1e-3 {
        return to;
    }
    add(times(to, c), times(side, s / size(side)))
}
/// La dirección más parecida a `d` cuya punta, saliendo de `from`, no baja de
/// `low` contando hacia `n`.
fn above(d: V3, from: V3, link: f32, n: V3, low: f32) -> V3 {
    let on = |v: V3| v[0] * n[0] + v[1] * n[1] + v[2] * n[2];
    let (now, least) = (on(d), ((low - on(from)) / link).clamp(-1.0, 0.985));
    if now >= least {
        return d;
    }
    let mut flat = minus(d, times(n, now));
    if size(flat) < 1e-3 {
        flat = [n[1], n[2], n[0]];
        flat = minus(flat, times(n, on(flat)));
    }
    add(times(n, least), times(flat, (1.0 - least * least).sqrt() / size(flat)))
}

// --- la mascota completa ---

#[derive(Clone, Debug)]
pub struct Puppet {
    pub brain: Brain,
    rig: Rig,
    pub shown: Pose,
    moving: Pose,
    /// Lo que falta para la postura nueva, y a qué paso se gasta.
    gap: Pose,
    gap_v: Pose,
    was: (Act, [bool; 4]),
    /// Cuánto llevaba con lo que hacía: si baja, ha vuelto a empezar.
    since: f32,
    /// La postura a la que se iba, y si acaba de cambiar.
    goal: Pose,
    turned: bool,
    /// Lo que buscaba la cola, y lo que le falta para lo que busca ahora.
    sought: [f32; LINKS * 2],
    slack: [f32; LINKS * 2],
    slack_v: [f32; LINKS * 2],
    rope: Rope,
    neck: [[Spring; 2]; 3],
    /// Por dónde va cada trozo del cuerpo largo, en bloques desde tus pies.
    trail: [V3; PIECES + 1],
    whiskers: [Rope; 2],
    pub(super) crawl: ground::Feet,
    fresh: bool,
}

impl Puppet {
    pub fn new(temper: Temper, rig: Rig, seed: u32) -> Puppet {
        Puppet {
            brain: Brain::new(temper, seed),
            rig,
            shown: [0.0; COUNT],
            moving: [0.0; COUNT],
            gap: [0.0; COUNT],
            gap_v: [0.0; COUNT],
            was: (Act::Stand, [false; 4]),
            since: 0.0,
            goal: [0.0; COUNT],
            turned: false,
            sought: [0.0; LINKS * 2],
            slack: [0.0; LINKS * 2],
            slack_v: [0.0; LINKS * 2],
            rope: Rope::default(),
            neck: Default::default(),
            trail: [[0.0; 3]; PIECES + 1],
            whiskers: Default::default(),
            crawl: ground::Feet::default(),
            fresh: true,
        }
    }

    /// Un fotograma. `body` es hacia dónde está tu cuerpo ahora mismo.
    pub fn step(&mut self, s: &Sight) -> &Pose {
        self.brain.step(s);
        let dt = s.dt.clamp(0.0005, 0.05);
        let m = &self.brain;
        let (b, mut to) = match self.rig {
            Rig::Beast(b) => (b, if m.temper.nature == Nature::Rider { ground::rider(&b, m) } else { ground::beast(&b, m) }),
            Rig::Rex(b) => (b, ground::rex(&b, m)),
            Rig::Cobra(b) => (b, ground::cobra(&b, m)),
            Rig::Crawler(b) => (b, ground::crawler(&b, m, &mut self.crawl)),
            Rig::Caped(b) => (b, ground::caped(&b, m)),
            Rig::Wyvern(b) => (b, air::wyvern(&b, m)),
            Rig::Bird(b) => (b, air::bird(&b, m)),
            Rig::Spirit(b) => (b, air::spirit(&b, m)),
            Rig::Reaper(b) => (b, air::reaper(&b, m)),
            Rig::Serpent(b) => {
                self.swim(&b, s, dt);
                return &self.shown;
            }
        };
        if let Some(f) = m.flip() {
            // El cuerpo entero, con su cabeza, sus patas y lo que lleve puesto.
            to[BODY_P] -= f.turned;
        }
        self.neck(&mut to, dt);
        self.settle(&to, dt);
        if let Rig::Crawler(b) = self.rig {
            self.crawl.walk(&b, &self.brain, &mut self.shown, s, dt);
        }
        if b.link > 0.0 {
            self.tail(&b, &to, s, dt);
        }
        self.place(s.body, self.brain.seen());
        self.fresh = false;
        &self.shown
    }

    /// El cuello: cada trozo llega un poco más tarde que el anterior, y la cabeza
    /// lo compensa para seguir mirando a su sitio.
    fn neck(&mut self, to: &mut Pose, dt: f32) {
        let mut left = [0.0; 2];
        for i in 0..3 {
            for k in 0..2 {
                let goal = to[NECK + i * 2 + k];
                let spring = &mut self.neck[i][k];
                if self.fresh {
                    *spring = Spring::at(goal);
                }
                let now = spring.to(goal, 15.0 - i as f32 * 2.5, 0.62, dt.min(0.03));
                left[k] += goal - now;
                to[NECK + i * 2 + k] = now;
            }
        }
        to[HEAD_P] += left[0] * 0.85;
        to[HEAD_W] += left[1] * 0.85;
    }

    /// Al cambiar de postura se guarda lo que falta para la nueva, y se va
    /// gastando.
    fn settle(&mut self, to: &Pose, dt: f32) {
        let now = (self.brain.act, [self.brain.air, self.brain.perched, self.brain.leaping(), self.brain.following()]);
        let (eight, robed) = (matches!(self.rig, Rig::Crawler(_)), matches!(self.rig, Rig::Reaper(_) | Rig::Spirit(_)));
        let skip = |i: usize| i == TURN || (NECK..HEAD_P).contains(&i) || (TAIL..TAIL + LINKS * 2).contains(&i) || (eight && (CRAWL..CRAWL + 24).contains(&i)) || (robed && i == ORBIT);
        if self.turned {
            // Ya se sabe a qué paso va la postura nueva: lo que falta es alcanzarlo.
            for i in BODY_Y..COUNT {
                self.gap_v[i] = self.moving[i] - ((to[i] - self.goal[i]) / dt).clamp(-900.0, 900.0);
            }
        }
        self.turned = (now != self.was || self.brain.since < self.since) && !self.fresh;
        (self.was, self.since, self.goal) = (now, self.brain.since, *to);
        if self.turned {
            // Un fotograma más, por inercia, con la postura de antes.
            for i in BODY_Y..COUNT {
                if skip(i) {
                    (self.gap[i], self.shown[i]) = (0.0, to[i]);
                    continue;
                }
                self.gap[i] = self.shown[i] + self.moving[i] * dt - to[i];
                if (BODY_P..=BODY_W).contains(&i) {
                    // Una voltereta entera no se deshace.
                    self.gap[i] = turn(self.gap[i]);
                }
                self.shown[i] = to[i] + self.gap[i];
            }
            return;
        }
        for i in BODY_Y..COUNT {
            if skip(i) {
                (self.gap[i], self.shown[i]) = (0.0, to[i]);
                continue;
            }
            let pull = 11.0;
            self.gap_v[i] += (-self.gap[i] * pull * pull - self.gap_v[i] * 2.0 * pull) * dt;
            self.gap[i] += self.gap_v[i] * dt;
            let shown = to[i] + self.gap[i];
            self.moving[i] = if self.fresh { 0.0 } else { ((shown - self.shown[i]) / dt).clamp(-900.0, 900.0) };
            self.shown[i] = shown;
        }
    }

    /// Los ejes de la raíz, en píxeles del modelo.
    fn home(&self, size: f32) -> Frame {
        Frame::facing(times(self.brain.seen(), PIXELS / size), self.brain.yaw)
    }

    /// La cola, colgada de la grupa ya colocada. En las de túnica es la tela, que
    /// cuelga; en los pájaros, lo que llevan en la pata.
    fn tail(&mut self, b: &Beast, to: &Pose, s: &Sight, dt: f32) {
        let o = &self.shown;
        let joint = |x: f32, p: P2, turn: V3| Place::around([-x, p[1], -p[0]], Place::turned(turn));
        let mut at = Place::moved([0.0, o[BODY_Y], 0.0]).then(joint(0.0, b.core, [o[BODY_P], o[BODY_W], o[BODY_R]]));
        let mut from = [0.0, b.tail[1], -b.tail[0]];
        let (mut n, mut hangs) = (LINKS, false);
        let mut cord = Cord { link: b.link, pull: [20.0, 12.0], damp: 0.6, weight: 10.0, jerk: 0.1, drag: 0.06, bend: 24.0, floor: self.brain.ground() * PIXELS / b.size, thick: [b.belly * 0.42; 2], loose: None, ledge: None, you: if self.brain.perched || self.brain.jump >= 0.0 { 0.0 } else { b.size } };
        match self.rig {
            Rig::Bird(_) => {
                // Del pie izquierdo, esté donde esté.
                let v = LEG + 8;
                let hip = b.hind;
                at = at.then(joint(0.0, b.waist, [o[REAR_P], o[REAR_W], 0.0]));
                for (turn, down) in [(o[v], 0.0), (o[v + 1], b.back[0]), (o[v + 2], b.back[0] + b.back[1])] {
                    at = at.then(joint(b.wide[1], [hip[0], hip[1] - down], [turn, 0.0, 0.0]));
                }
                from[0] = b.wide[1];
                // El grillete deshace lo que se inclina la pata: así cuelga siempre
                // hacia abajo y no da la vuelta al levantar el pie.
                let tipped = o[BODY_P] + o[REAR_P] + o[v] + o[v + 1] + o[v + 2];
                at = at.then(joint(b.wide[1], b.tail, [-tipped, 0.0, 0.0]));
                // De lado: así puede mecerse adelante y atrás cuanto quiera sin que
                // el reloj dé la vuelta sobre sí mismo. Posado, al revés: lo que
                // necesita es cruzar tu cabeza hacia un lado.
                at = at.then(joint(b.wide[1], b.tail, [0.0, 90.0 - o[SEAT] * 90.0, 0.0]));
                (n, hangs) = (WHISKERS, true);
                // Posado en tu cabeza, la cadena cruza hasta el borde y cae por un
                // lado, junto a la oreja.
                let seat = if o[SEAT] > 0.03 { o[SEAT] } else { 0.0 };
                let ledge = self.brain.perched.then(|| [self.brain.at[1] * PIXELS / b.size + 0.35, 1.94 / b.size]);
                cord = Cord { pull: [5.6, 4.6], damp: 0.2, weight: 0.0, jerk: 0.05, drag: 0.1, bend: 56.0, thick: [0.5, 2.4], loose: Some(3.4 / b.size * seat), ledge, you: 0.0, ..cord };
            }
            Rig::Reaper(_) => {
                (n, hangs) = (LINKS / 2, true);
                cord = Cord { pull: [12.0, 7.5], damp: 0.55, weight: 40.0, jerk: 0.16, drag: 0.34, bend: 46.0, floor: -999.0, you: 0.0, ..cord };
            }
            Rig::Cobra(_) => {
                cord = Cord { pull: [15.0, 9.0], damp: 0.66, weight: 40.0, bend: 34.0, thick: [b.belly, b.belly * 0.4], ..cord };
            }
            _ => at = at.then(joint(0.0, b.waist, [o[REAR_P], o[REAR_W], 0.0])),
        }
        let mut base = self.home(b.size).on(at, from);
        if hangs {
            base = base.turned(-90.0, 0.0, base.o);
        }
        let px = PIXELS / b.size;
        let mut rest = [0.0; LINKS * 2];
        rest.copy_from_slice(&to[TAIL..TAIL + LINKS * 2]);
        // Al cambiar de cosa no busca lo nuevo de golpe.
        for i in 0..LINKS * 2 {
            if self.turned {
                (self.slack[i], self.slack_v[i]) = (self.sought[i] - rest[i], 0.0);
            }
            if hangs {
                self.slack[i] *= (-9.0 * dt).exp();
            } else {
                self.slack_v[i] -= (self.slack[i] * 169.0 + self.slack_v[i] * 26.0) * dt;
                self.slack[i] += self.slack_v[i] * dt;
            }
            rest[i] += self.slack[i];
        }
        self.sought = rest;
        let ahead = if matches!(self.rig, Rig::Bird(_)) { self.home(b.size).ax[0] } else { times(self.home(b.size).ax[2], -1.0) };
        self.rope.step(&base, ahead, &cord, &mut rest[..n * 2], times(s.step, px), dt);
        self.shown[TAIL..TAIL + LINKS * 2].copy_from_slice(&rest);
    }

    /// Sitio, con tus ejes: a la derecha, arriba y hacia atrás.
    fn place(&mut self, body: f32, at: V3) {
        [self.shown[X], self.shown[Y], self.shown[Z]] = yours(body, at);
        self.shown[YAW] = turn(self.brain.yaw - body);
        self.shown[SIZE] = self.brain.size.x.max(0.0) * (1.0 + self.brain.swell * 1.15);
    }

    /// El cuerpo largo: la cabeza ondula al avanzar y cada trozo va detrás del
    /// anterior, por donde pasó.
    fn swim(&mut self, b: &Snake, s: &Sight, dt: f32) {
        let m = &self.brain;
        let (v, c) = (m.speed(), m.clock);
        let f = Frame::facing([0.0; 3], m.yaw);
        let beat = m.stride * TAU;
        let sway = (0.13 + (v * 0.022).min(0.1)) * beat.sin() * b.wave[0];
        let mut head = m.at;
        for k in 0..3 {
            head[k] -= f.ax[0][k] * sway;
        }
        head[1] += (beat * 0.5 + 0.8).sin() * 0.12 * b.wave[1];
        let k = if self.fresh { 1.0 } else { (dt * 26.0).min(1.0) };
        let (mut turns, trail) = ([0.0; PIECES * 2], &mut self.trail);
        turns.copy_from_slice(&self.shown[LEG..LEG + PIECES * 2]);
        follow(trail, &mut turns, head, &f, b.piece * b.size / PIXELS, s.step, beat, b.wave, k, self.fresh);
        self.shown[LEG..LEG + PIECES * 2].copy_from_slice(&turns);

        // La cabeza mira por su cuenta; al rugir la echa atrás y abre la boca.
        let t = m.since;
        let lead = (m.spin * 0.09).clamp(-30.0, 30.0);
        let climb = (-m.climb * 9.0).clamp(-34.0, 34.0);
        let mut out = self.shown;
        // Al subir levanta el morro, y al bajar lo hunde.
        out[HEAD_P] = climb + m.gaze[1].x * 0.7 - (beat * 0.5 + 0.8).cos() * 5.0 * b.wave[1];
        out[HEAD_W] = m.gaze[0].x * 0.75 + lead - beat.cos() * 8.0 * b.wave[0];
        // Se ladea en las curvas; mirando a un lado eso sería clavar el morro.
        out[HEAD_R] = (-m.spin * 0.1 - m.lean[1].x).clamp(-32.0, 32.0) * out[HEAD_W].to_radians().cos().max(0.0).powi(2);
        out[JAW] = 4.0 + (c * 0.9).sin().max(0.0) * 7.0;
        out[LIDS] = m.lids;
        (out[FIRE], out[OPEN], out[TURN]) = (0.0, ease(0.5, 5.5, v), spun(c * 160.0));
        if matches!(m.act, Act::Roar | Act::Fire | Act::Cheer | Act::Howl) {
            let pull = during(t, 0.0, 0.5, 0.2);
            let on = during(t, 0.36, m.long - 0.1, 0.16);
            out[HEAD_P] += -20.0 * pull + 12.0 * on + (t * 74.0).sin() * on;
            out[JAW] = 42.0 * on;
            if m.act == Act::Fire {
                out[FIRE] = during(t, 0.5, m.long - 0.15, 0.14);
                out[HEAD_W] += 20.0 * ((t - 0.5) * 3.2).sin() * on;
            }
        }
        // Lo suyo: el negro echa fuego hacia arriba y se queda mirando lo que ha
        // dibujado; el de hielo va dejando sus aros.
        if m.doing(Star::Emblem) {
            let (fire, on) = (during(t, 2.0, 3.8, 0.2), during(t, 2.95, m.long - 0.3, 0.34));
            out[FIRE] = fire;
            out[JAW] += 34.0 * fire;
            out[HEAD_P] -= 34.0 * during(t, 2.0, m.long - 0.7, 0.5);
            out[STAR] = on * (1.0 + 0.2 * (on * std::f32::consts::PI).sin());
        } else if m.doing(Star::Spiral) {
            out[STAR] = m.part();
            out[JAW] += 30.0 * during(t, 4.3, 5.4, 0.2);
        }
        if m.temper.star == Star::Spiral {
            // Si la interrumpen, los aros acaban deprisa; no se deshacen al revés.
            let was = self.shown[STAR];
            let left = if was > 0.0 && was < 1.0 { (was + dt * 2.6).min(1.0) } else { 0.0 };
            out[STAR] = if m.doing(Star::Spiral) { m.part() } else { left };
            self.shown[STAR] = out[STAR];
        } else if !m.doing(Star::Emblem) {
            out[STAR] = 0.0;
        }
        let k = if self.fresh { 1.0 } else { (dt * 15.0).min(1.0) };
        for i in [HEAD_P, HEAD_W, HEAD_R, JAW, OPEN, FIRE, STAR] {
            self.shown[i] += (out[i] - self.shown[i]) * k;
        }
        (self.shown[LIDS], self.shown[TURN]) = (out[LIDS], out[TURN]);
        let y = head[1] - b.axis * b.size / PIXELS;
        if b.whisker[3] > 0.0 {
            self.lash(b, [head[0], y, head[2]], s, dt);
        }
        self.place(s.body, [head[0], y, head[2]]);
        self.fresh = false;
    }

    /// Los bigotes: salen hacia los lados y restallan con cada giro de cabeza.
    fn lash(&mut self, b: &Snake, root: V3, s: &Sight, dt: f32) {
        let px = PIXELS / b.size;
        let o = &self.shown;
        let head = Place::around([0.0, b.axis, 0.0], Place::turned([o[HEAD_P], o[HEAD_W], o[HEAD_R]]));
        let home = Frame::facing(times(root, px), self.brain.yaw);
        let cord = Cord { link: b.whisker[3], pull: [13.0, 6.0], damp: 0.6, weight: 3.0, jerk: 0.05, drag: 0.05, bend: 50.0, floor: -999.0, thick: [0.4, 0.3], loose: None, ledge: None, you: b.size };
        let c = self.brain.clock;
        let mut shown = [0.0; WHISKERS * 4];
        for (n, k) in [1.0, -1.0].into_iter().enumerate() {
            let base = home.on(head, [b.whisker[0] * k, b.whisker[1], -b.whisker[2]]);
            let rest = &mut shown[n * WHISKERS * 2..(n + 1) * WHISKERS * 2];
            for i in 0..WHISKERS {
                // Salen hacia los lados, caen y vuelven a subir hacia la punta.
                let late = c * 2.6 - i as f32 * 0.85 + n as f32 * 0.5;
                rest[i * 2] = [-16.0, -5.0, 5.0, 10.0, 12.0][i] + late.sin() * (3.5 + i as f32 * 2.2);
                rest[i * 2 + 1] = ([64.0, -17.0, -13.0, -8.0, 6.0][i] + (late * 0.8 + 1.0).cos() * (4.0 + i as f32 * 2.2)) * k;
            }
            self.whiskers[n].step(&base, [0.0; 3], &cord, rest, times(s.step, px), dt);
        }
        self.shown[WHISKER..WHISKER + WHISKERS * 4].copy_from_slice(&shown);
    }
}

/// Un sitio del mundo con tus ejes: a tu derecha, arriba y hacia atrás.
fn yours(body: f32, [x, y, z]: V3) -> V3 {
    let (sin, cos) = body.to_radians().sin_cos();
    // La derecha del modelo es su −x.
    [(-x * cos - z * sin) * -ACROSS * PIXELS, y * PIXELS, (x * sin - z * cos) * PIXELS]
}

/// Un cuerpo largo va por donde pasó su cabeza, con una ola que lo recorre.
/// Todo en bloques; `turns` son los giros de cada trozo.
#[allow(clippy::too_many_arguments)]
fn follow(trail: &mut [V3], turns: &mut [f32], head: V3, f: &Frame, long: f32, gone: V3, beat: f32, wave: P2, k: f32, fresh: bool) {
    let n = turns.len() / 2;
    if fresh || size(minus(minus(trail[0], gone), head)) > 3.0 {
        for (i, p) in trail.iter_mut().enumerate() {
            *p = add(head, times(f.ax[2], long * i as f32));
        }
    } else {
        for p in trail.iter_mut() {
            *p = minus(*p, gone);
        }
    }
    trail[0] = head;
    let mut f = Frame { o: head, ax: f.ax };
    for i in 0..n {
        // El cuerpo tampoco te atraviesa: por donde estás tú, se aparta.
        let p = trail[i + 1];
        let (far, wide) = (p[0].hypot(p[2]), girth(p[1] * PIXELS));
        let wide = wide / PIXELS + 0.15 * (wide / 4.0).min(1.0);
        if far < wide && far > 1e-3 {
            trail[i + 1] = [p[0] * wide / far, p[1], p[2] * wide / far];
        }
        let l = bearing(f.local(minus(trail[i + 1], trail[i])));
        // Que no se doble más de la cuenta.
        let most = if i == 0 { 34.0 } else { 26.0 };
        let late = beat - i as f32 * 0.66;
        let to = [l[0].clamp(-most, most) + (late * 0.5 + 1.0).cos() * 1.6 * wave[1], l[1].clamp(-most, most) + late.cos() * 2.6 * wave[0]];
        for a in 0..2 {
            turns[i * 2 + a] += (to[a] - turns[i * 2 + a]) * k;
        }
        let o = f.at(times(aim([turns[i * 2], turns[i * 2 + 1]]), long));
        f = f.turned(turns[i * 2], turns[i * 2 + 1], o);
        trail[i + 1] = o;
    }
}
/// Lo que gira sin parar, en grados. Vuelve a empezar a las cuatro vueltas: hay
/// piezas que van a la mitad o a la cuarta parte.
pub(super) fn spun(angle: f32) -> f32 {
    angle % 1440.0
}

/// Subidón entre dos momentos, con rampas.
pub(super) fn during(t: f32, from: f32, to: f32, ramp: f32) -> f32 {
    ease(from, from + ramp, t) * (1.0 - ease(to - ramp, to, t))
}

/// Cómo lleva la cola: `lift` levanta la raíz, `curl` enrosca la punta hacia
/// arriba, `side` la aparta, `wind` la enrolla y `wave` la recorre una ola.
#[derive(Clone, Copy, Default)]
pub(super) struct Sway {
    pub lift: f32,
    pub curl: f32,
    pub side: f32,
    pub wind: f32,
    pub wave: f32,
    /// En qué punto va la ola, y cuánto se retrasa cada trozo.
    pub beat: f32,
    pub late: f32,
    pub ripple: f32,
}
impl Sway {
    pub fn put(&self, b: &Beast, out: &mut Pose) {
        for i in 0..LINKS {
            let u = i as f32 / (LINKS - 1) as f32;
            let rise = if i == 0 { b.rise[0] } else { b.rise[1] + (b.rise[2] - b.rise[1]) * u };
            let root = [0.5, 0.3, 0.2, 0.0, 0.0, 0.0, 0.0, 0.0][i];
            let late = self.beat - i as f32 * self.late;
            out[TAIL + i * 2] = rise + self.lift * root + self.curl * u * u / 2.857 + self.ripple * (0.35 + u * 0.65) * (late * 0.8 + 1.3).sin();
            out[TAIL + i * 2 + 1] = self.side * [0.3, 0.25, 0.2, 0.15, 0.1, 0.0, 0.0, 0.0][i] + self.wind / LINKS as f32 + self.wave * (0.35 + u * 0.65) * late.sin();
        }
    }
}

/// Reparte lo que gira el cuello entre sus tres trozos. `arch` lo curva en S:
/// el de abajo se levanta y el de arriba baja la cabeza.
pub(super) fn bend(out: &mut Pose, pitch: f32, yaw: f32, arch: f32) {
    for (i, (share, s)) in [(0.38, -0.9), (0.34, 0.1), (0.28, 0.8)].into_iter().enumerate() {
        out[NECK + i * 2] = pitch * share + arch * s;
        out[NECK + i * 2 + 1] = yaw * share;
    }
}

/// Las alas: recogidas sobre el lomo, o batiendo. Cada articulación va un poco
/// más tarde que la anterior: la ola corre del hombro a la punta.
pub(super) fn wings(m: &Brain, fly: f32, show: f32, phase: f32) -> [f32; 8] {
    let at = |late: f32| (phase * TAU - late).sin();
    let (up, elbow, wrist, tip) = (at(0.0), at(0.75), at(1.2), at(1.75));
    let c = m.clock;
    let power = 1.0 - ease(5.5, 7.5, m.drift) * 0.35;
    // Plegadas también respiran, y cada pocos segundos se recolocan.
    let turn = (c * 0.17).fract();
    let fuss = ease(0.8, 0.88, turn) * (1.0 - ease(0.9, 1.0, turn));
    let breath = (c * 2.1).sin();
    let folded = [34.0 + breath * 2.4 + fuss * 20.0, 62.0 - breath * 1.6 - fuss * 22.0, 8.0 + fuss * (c * 21.0).sin() * 5.0, 96.0 - fuss * 30.0, fuss * 0.22, breath * 3.0, (c * 2.1 - 0.7).sin() * 4.0, 0.0];
    let bank = (m.spin * 0.05 + m.lean[1].x * 0.35).clamp(-16.0, 16.0);
    let flying = [8.0 + up * 43.0 * power, 4.0 - up * 11.0 + m.drift * 1.4, at(0.45) * 13.0, 6.0 + (1.0 - elbow) * 16.0 * power, 1.0, -wrist * 24.0 * power, -tip * 30.0 * power, bank];
    let shiver = (c * 30.0).sin();
    let raised = [47.0 + shiver * 1.8, -8.0, -10.0 + (c * 23.0).sin() * 2.0, 8.0, 1.0, 5.0 + (c * 26.0).sin() * 3.0, 9.0 + shiver * 4.0, 0.0];
    let k = fly.max(show);
    std::array::from_fn(|i| {
        let open = flying[i] * (1.0 - show) + raised[i] * show;
        folded[i] + (open - folded[i]) * k
    })
}

/// Una oreja que da un respingo: sale de quieta, llega arriba y se calma.
pub(super) fn flick(left: f32) -> f32 {
    4.0 * left * (1.0 - left)
}

#[cfg(test)]
#[path = "checks.rs"]
mod checks;
