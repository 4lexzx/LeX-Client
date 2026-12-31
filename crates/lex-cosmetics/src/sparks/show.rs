//! Las mueve y las coloca para dibujarlas, con las mismas fórmulas que el juego.

use super::{Emit, Facing, Play, Rate, SPOT, Spark, When};
use crate::draw::{Sprite, View};
use crate::formula::M;
use crate::model::V3;
use crate::molang::{Names, Script, Values};
use crate::pets::rig::PIXELS;
use crate::stage::Doing;

/// Las fórmulas de un puñado, listas para calcularse.
struct Part {
    emit: Emit,
    life: Script,
    from: [Script; 3],
    way: [Script; 3],
    speed: Script,
    pull: Script,
    drag: Script,
    spin: [Script; 2],
    size: [Script; 2],
    tint: [Script; 4],
    path: Option<[Script; 3]>,
    frame: Option<Script>,
    /// Las que debe, y si ya ha salido.
    owed: f32,
    done: bool,
    /// Lo que comparten las que salen juntas.
    shared: [f32; 4],
}

/// Una partícula, en bloques desde los pies.
struct Bit {
    part: usize,
    age: f32,
    life: f32,
    at: V3,
    going: V3,
    turn: f32,
    whirl: f32,
    own: [f32; 4],
    shared: [f32; 4],
}

/// Un efecto en marcha.
pub struct Show {
    pub spark: &'static Spark,
    parts: Vec<Part>,
    bits: Vec<Bit>,
    values: Values,
    /// Dónde van la edad, la vida, lo suyo al azar, lo de su puñado y lo que
    /// llevan saliendo.
    places: [usize; 11],
    seed: u32,
    ground: bool,
    /// Segundos desde que ha pasado.
    pub clock: f32,
}

fn next(seed: &mut u32) -> f32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    (*seed >> 8) as f32 / (1 << 24) as f32
}

impl Show {
    pub fn new(spark: &'static Spark) -> Show {
        let mut names = Names::default();
        let places = ["age", "lifetime", "random_1", "random_2", "random_3", "random_4"].map(|n| names.place(&format!("variable.particle_{n}")));
        let shared = [1, 2, 3, 4].map(|i| names.place(&format!("variable.emitter_random_{i}")));
        let since = names.place("variable.emitter_age");
        let places = std::array::from_fn(|i| if i < 6 { places[i] } else if i < 10 { shared[i - 6] } else { since });
        let mut values = Values::default();
        for s in SPOT {
            values.set(names.place(s), 0.0);
        }
        let parts = spark
            .parts()
            .into_iter()
            .map(|emit| {
                let mut read = |m: &M| Script::new(&m.to_string(), &mut names).unwrap_or_else(|e| panic!("{}: {e}", spark.id));
                Part {
                    life: read(&emit.life),
                    from: emit.from.each_ref().map(&mut read),
                    way: emit.way.each_ref().map(&mut read),
                    speed: read(&emit.speed),
                    pull: read(&emit.pull),
                    drag: read(&emit.drag),
                    spin: emit.spin.each_ref().map(&mut read),
                    size: emit.size.each_ref().map(&mut read),
                    tint: emit.tint.each_ref().map(&mut read),
                    path: emit.path.as_ref().map(|p| p.each_ref().map(&mut read)),
                    frame: if let Play::Fixed(m) = &emit.play { Some(read(m)) } else { None },
                    owed: 0.0,
                    done: false,
                    shared: [0.5; 4],
                    emit,
                }
            })
            .collect();
        Show { spark, parts, bits: Vec::new(), values, places, seed: 0x9E37_79B9, ground: true, clock: 0.0 }
    }
    /// Vuelve a empezar, dentro de `wait` segundos.
    pub fn again(&mut self, wait: f32) {
        self.clock = -wait;
        self.bits.clear();
        for p in &mut self.parts {
            (p.owed, p.done) = (0.0, false);
        }
    }
    /// Una estela: sale según lo que haces, y lo que ya ha salido se queda atrás.
    pub fn walk(&mut self, dt: f32, d: Doing, height: f32) {
        let ground = !d.air && !d.swim;
        let leap = ground != self.ground && !d.swim;
        self.ground = ground;
        let now = if d.swim {
            When::Swim
        } else if !ground {
            When::Air
        } else if d.sneak {
            When::Low
        } else if d.speed > 0.6 {
            When::Run
        } else {
            When::Still
        };
        self.pass(dt, d.speed * dt, height);
        for i in 0..self.parts.len() {
            let (when, rate) = (self.parts[i].emit.when, self.parts[i].emit.rate);
            match rate {
                Rate::Steady(each) if when == now => self.owe(i, each * dt, height),
                Rate::Burst(n) if when == When::Leap && leap => self.throw(i, n, height),
                _ => {}
            }
        }
    }
    /// Algo que pasa una vez.
    pub fn once(&mut self, dt: f32) {
        self.pass(dt, 0.0, 0.0);
        self.clock += dt;
        for i in 0..self.parts.len() {
            let (wait, rate, done) = (self.parts[i].emit.wait, self.parts[i].emit.rate, self.parts[i].done);
            if self.clock < wait || done {
                continue;
            }
            match rate {
                Rate::Burst(n) => {
                    self.parts[i].done = true;
                    self.throw(i, n, 0.0);
                }
                Rate::During(seconds, each) if self.clock < wait + seconds => self.owe(i, each * dt, 0.0),
                _ => self.parts[i].done = true,
            }
        }
    }
    fn owe(&mut self, i: usize, some: f32, height: f32) {
        self.parts[i].owed += some;
        while self.parts[i].owed >= 1.0 {
            self.parts[i].owed -= 1.0;
            self.born(i, height);
        }
    }
    fn throw(&mut self, i: usize, n: u32, height: f32) {
        self.parts[i].shared = std::array::from_fn(|_| next(&mut self.seed));
        for _ in 0..n {
            self.born(i, height);
        }
    }
    fn born(&mut self, i: usize, height: f32) {
        let own = std::array::from_fn(|_| next(&mut self.seed));
        let mut b = Bit { part: i, age: 0.0, life: 1.0, at: [0.0; 3], going: [0.0; 3], turn: 0.0, whirl: 0.0, own, shared: self.parts[i].shared };
        self.load(&b);
        let since = if self.spark.lasts > 0.0 { self.clock - self.parts[i].emit.wait } else { 0.0 };
        self.values.set(self.places[10], since.max(0.0));
        let (p, v) = (&self.parts[i], &self.values);
        b.life = p.life.value(v).max(0.02);
        b.at = p.from.each_ref().map(|s| s.value(v));
        b.at[1] += height;
        let way = p.way.each_ref().map(|s| s.value(v));
        let (long, speed) = (way.iter().map(|w| w * w).sum::<f32>().sqrt().max(1e-6), p.speed.value(v));
        b.going = way.map(|w| w / long * speed);
        (b.turn, b.whirl) = (p.spin[0].value(v), p.spin[1].value(v));
        self.bits.push(b);
    }
    fn load(&mut self, b: &Bit) {
        for (i, v) in [b.age, b.life].into_iter().chain(b.own).chain(b.shared).enumerate() {
            self.values.set(self.places[i], v);
        }
    }
    /// Pasa el tiempo para las que hay.
    fn pass(&mut self, dt: f32, behind: f32, height: f32) {
        let mut bits = std::mem::take(&mut self.bits);
        bits.retain_mut(|b| {
            b.age += dt;
            if b.age >= b.life {
                return false;
            }
            self.load(b);
            let (p, v) = (&self.parts[b.part], &self.values);
            if let Some(path) = &p.path {
                b.at = path.each_ref().map(|s| s.value(v));
                b.at[1] += height;
                b.turn = p.spin[0].value(v) + b.whirl * b.age;
                return true;
            }
            let (pull, drag) = (p.pull.value(v), p.drag.value(v));
            for (i, g) in b.going.iter_mut().enumerate() {
                *g += (if i == 1 { pull } else { 0.0 } - *g * drag) * dt;
            }
            b.at = std::array::from_fn(|i| b.at[i] + b.going[i] * dt);
            b.at[0] -= behind;
            b.turn += b.whirl * dt;
            if let Some([bounce, rub]) = p.emit.lands
                && b.at[1] < 0.05
            {
                b.at[1] = 0.05;
                b.going[1] = b.going[1].abs() * bounce;
                let slow = (1.0 - rub * dt).max(0.0);
                (b.going[0], b.going[2]) = (b.going[0] * slow, b.going[2] * slow);
            }
            true
        });
        self.bits = bits;
    }

    /// Los carteles, ya colocados para quien mira. En el dibujo, delante es −Z y
    /// la derecha +X.
    pub fn sprites(&mut self, view: View, out: &mut Vec<Sprite>) {
        let [right, up, deep] = view.axes();
        // Lo que se ve en la cara, por delante del muñeco.
        let front = deep.map(|v| if self.spark.near { v * -0.45 * PIXELS } else { 0.0 });
        let bits = std::mem::take(&mut self.bits);
        for b in &bits {
            self.load(b);
            let (p, v) = (&self.parts[b.part], &self.values);
            let [w, h] = p.size.each_ref().map(|s| s.value(v) * PIXELS / 2.0);
            let tint = p.tint.each_ref().map(|s| s.value(v).clamp(0.0, 1.0));
            if w <= 0.0 || h <= 0.0 || tint[3] <= 0.004 {
                continue;
            }
            let (right, up) = match p.emit.facing {
                Facing::You => (right, up),
                Facing::Upright => (right, [0.0, 1.0, 0.0]),
                Facing::Flat => ([1.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
            };
            let (sin, cos) = b.turn.to_radians().sin_cos();
            let center = [front[0] + b.at[2] * PIXELS, front[1] + b.at[1] * PIXELS, front[2] - b.at[0] * PIXELS];
            let corner = |x: f32, y: f32| {
                let (x, y) = (x * cos - y * sin, x * sin + y * cos);
                std::array::from_fn(|i| center[i] + right[i] * x + up[i] * y)
            };
            let art = p.emit.art;
            let n = art.frames;
            let frame = match &p.emit.play {
                Play::Once => ((b.age / b.life * n as f32) as usize).min(n - 1),
                Play::Loop(each) => (b.age * each) as usize % n,
                Play::Fixed(_) => (p.frame.as_ref().map_or(0.0, |f| f.value(v)).max(0.0) as usize).min(n - 1),
            };
            let [x, y] = art.at(frame).map(|v| v as f32);
            out.push(Sprite { corners: [corner(-w, h), corner(w, h), corner(w, -h), corner(-w, -h)], art: 0, uv: [x, y, x + art.w as f32, y + art.h as f32], tint, mix: p.emit.mix });
        }
        self.bits = bits;
    }
    pub fn alive(&self) -> usize {
        self.bits.len()
    }
}

/// Entre qué valores se mueve una fórmula de las que solo dependen del azar.
pub(super) fn range(m: &M) -> [f32; 2] {
    if let M::N(v) = m {
        return [*v; 2];
    }
    let mut names = Names::default();
    let Ok(s) = Script::new(&m.to_string(), &mut names) else { return [0.0, 1.0] };
    let places = [1, 2, 3, 4].map(|i| names.place(&format!("variable.particle_random_{i}")));
    let mut seed = 77;
    let (mut low, mut high) = (f32::MAX, f32::MIN);
    for k in 0..200 {
        let mut v = Values::default();
        for (i, p) in places.iter().enumerate() {
            v.set(*p, if k < 16 { f32::from(k as u8 >> i & 1) * 0.9999 } else { next(&mut seed) });
        }
        let x = s.value(&v);
        (low, high) = (low.min(x), high.max(x));
    }
    [low, high]
}
