//! Las que pisan: las de cuatro patas, el tirano de dos, la cobra y las de ocho.

use std::f32::consts::{PI, TAU};

use super::brain::{Act, Brain, Nature, Sight, Star, ease};
use super::rig::*;
use crate::draw::Pose as Place;
use crate::model::V3;

/// Giro de un punto: positivo, la parte de arriba hacia delante.
fn rotate(p: P2, angle: f32) -> P2 {
    let (s, c) = angle.to_radians().sin_cos();
    [p[0] * c + p[1] * s, p[1] * c - p[0] * s]
}

/// Postura a medio hacer.
#[derive(Clone, Copy)]
struct Draft {
    y: f32,
    pitch: f32,
    roll: f32,
    yaw: f32,
    rear: P2,
    neck: P2,
    arch: f32,
    head: [f32; 3],
    jaw: f32,
    /// Dónde va cada pie (hacia delante, altura) y cuánto cae la punta.
    feet: [[f32; 3]; 4],
    /// Las que no pisan: giros del mundo de muslo, caña y pie.
    loose: [Option<[f32; 3]>; 4],
    /// Echada: las que no pisan descansan en el suelo.
    flat: bool,
    /// Sentada: las rodillas de atrás suben por delante.
    fold: bool,
    tail: Sway,
    ears: P2,
    lids: f32,
    wing: [f32; 8],
    open: f32,
    fire: f32,
}

impl Draft {
    /// Un rugido a la carrera: cabeza, cola y alas; las patas siguen a lo suyo.
    /// Devuelve cuánto.
    fn shout(&mut self, m: &Brain) -> f32 {
        if !matches!(m.act, Act::Roar | Act::Fire | Act::Howl) {
            return 0.0;
        }
        let on = during(m.since, 0.12, m.long - 0.1, 0.2);
        let shake = (m.since * 70.0).sin() * on;
        self.neck[0] -= 15.0 * on;
        self.head[0] += shake - 5.0 * on;
        self.head[2] += shake * 1.4;
        self.jaw = self.jaw.max(40.0 * on);
        self.tail.wave += 7.0 * on;
        on
    }
    /// Lo que sale por la boca va hacia delante, mire donde mire y se incline lo
    /// que se incline: cabeceo y giro del mundo, y cuánto.
    fn aim(&mut self, tip: f32, turn: f32, on: f32) {
        self.head[0] += (tip - self.pitch - self.neck[0] - self.head[0]) * on;
        self.neck[1] += (turn * 0.6 - self.neck[1]) * on;
        self.head[1] += (turn * 0.4 - self.yaw - self.head[1]) * on;
    }
}

/// `v` sin pasar de `most`, frenando antes de llegar: al toparse no da un tirón.
fn cap(v: f32, most: f32) -> f32 {
    let left = most - v;
    (v + (left - (left * left + 0.4).sqrt()) * 0.5).max(0.0)
}

/// El chorro de fuego, o el escupitajo, de los rex: solo cuello y cabeza, que el
/// resto puede ir corriendo o volando. Devuelve lo que mueve los huesos de más.
fn blast(d: &mut Draft, m: &Brain) -> [f32; 3] {
    let t = m.since;
    if m.doing(Star::Blaze) {
        let pull = during(t, 0.0, 0.92, 0.3);
        let on = during(t, 0.86, m.long - 0.2, 0.16);
        let shake = (t * 68.0).sin() * on;
        d.neck[0] += -30.0 * pull + 10.0 * on;
        d.arch += 12.0 * pull - 8.0 * on;
        d.head[0] += 14.0 * pull - 10.0 * on + shake;
        d.head[2] += shake * 1.4;
        d.jaw = d.jaw.max(14.0 * pull).max(46.0 * on);
        d.fire = on;
        d.aim(5.0, 13.0 * ((t - 0.9) * 2.7).sin(), on);
        [on, pull, 0.0]
    } else if m.doing(Star::Venom) {
        // Se le hincha en la boca, sale volando y, si estáis quietos, deja un charco.
        let pull = during(t, 0.0, 0.66, 0.26);
        let hit = during(t, 0.58, 1.05, 0.11);
        d.neck[0] += -34.0 * pull + 24.0 * hit;
        d.arch += 14.0 * pull - 10.0 * hit;
        d.head[0] += 20.0 * pull - 14.0 * hit;
        d.jaw = d.jaw.max(10.0 * pull).max(46.0 * hit);
        d.aim(-4.0, 0.0, hit.max(pull * 0.5));
        let away = ((t - 0.66) / 0.6).clamp(0.0, 1.0);
        let pool = ease(1.24, 1.46, t) * (1.0 - ease(2.15, m.long, t)) * f32::from(!m.air && !m.on_the_move());
        [ease(0.15, 0.6, t) * (1.0 - ease(1.22, 1.3, t)), away, pool]
    } else {
        [0.0; 3]
    }
}

/// Dos huesos que llegan de un sitio a otro, con la rodilla hacia donde diga `k`.
fn limb(from: P2, to: P2, [a, b]: P2, k: f32) -> P2 {
    let v = [to[0] - from[0], to[1] - from[1]];
    // Nunca del todo estirada, y frenando antes de llegar: con la pata casi recta
    // un pelo más de distancia sería un latigazo de la rodilla.
    let (soft, most) = ((a + b) * 0.86, (a + b) * 0.985);
    let far = v[0].hypot(v[1]);
    let far = if far > soft { soft + (most - soft) * (1.0 - (-(far - soft) / (most - soft)).exp()) } else { far };
    let far = far.max((a - b).abs() + 0.4);
    let line = (-v[0]).atan2(-v[1]);
    let bend = ((a * a + far * far - b * b) / (2.0 * a * far)).clamp(-1.0, 1.0).acos();
    let rest = ((b * b + far * far - a * a) / (2.0 * b * far)).clamp(-1.0, 1.0).acos();
    [(line + k * bend).to_degrees(), (line - k * rest).to_degrees()]
}

impl Beast {
    /// Dónde cae un punto del cuerpo con esta postura.
    fn place(&self, d: &Draft, p: P2, hind: bool) -> P2 {
        let p = if hind {
            let q = rotate([p[0] - self.waist[0], p[1] - self.waist[1]], d.rear[0]);
            [self.waist[0] + q[0], self.waist[1] + q[1]]
        } else {
            p
        };
        let q = rotate([p[0] - self.core[0], p[1] - self.core[1]], d.pitch);
        [self.core[0] + q[0], self.core[1] + d.y + q[1]]
    }

    /// Giros de muslo, caña, pie y dedos para que el pie llegue a su sitio.
    fn leg(&self, d: &Draft, i: usize) -> [f32; 4] {
        let hind = i > 1;
        let tiptoe = hind && self.meta > 0.0;
        let base = d.pitch + if hind { d.rear[0] } else { 0.0 };
        let hip = self.place(d, if hind { self.hind } else { self.front }, hind);
        let [upper, lower] = if hind { self.back } else { self.fore };
        if let Some([mut a, mut b, c]) = d.loose[i] {
            // Los bracitos del tirano no llegan al suelo.
            if d.flat && (hind || upper + lower > (self.back[0] + self.back[1]) * 0.6) {
                // La rodilla no lo atraviesa, y la caña cae justo lo que falta.
                let fall = |v: f32, least: f32, sign: f32| v.clamp(least, 0.985).acos().to_degrees().copysign(sign);
                let knee = self.stout + self.spur;
                if upper * a.to_radians().cos() > hip[1] - knee {
                    a = fall((hip[1] - knee) / upper, -0.3, a);
                }
                let foot = self.ankle + if tiptoe { self.meta * c.to_radians().cos() + 0.2 } else { 0.0 };
                b = fall((hip[1] - upper * a.to_radians().cos() - foot) / lower, -0.9, b);
            }
            return [a - base, b - a, c - b, if tiptoe { 34.0 } else { 12.0 }];
        }
        let [f, y, toe] = d.feet[i];
        // De puntillas, el talón queda alto y por detrás de los dedos.
        let heel = |toe: f32| -37.0 + toe * 1.7;
        let up = |toe: f32| if tiptoe { rotate([0.0, self.meta], heel(toe)) } else { [0.0; 2] };
        // Por alto que levante el pie, no llega a la cadera: la pata se daría la vuelta.
        let y = cap(y, (hip[1] - (upper + lower) * 0.42 - self.ankle - up(toe)[1]).max(0.0));
        // La punta no se clava: cae lo que deje lo que ha levantado, y si aun así
        // toca, lo que sube es el talón.
        let (long, more) = (self.sole * 1.42, if tiptoe { 0.9 } else { 1.2 });
        let toe = toe.min(((y + 0.7) / long).clamp(0.0, 1.0).asin().to_degrees() / more);
        let y = y.max(long * (toe * more).to_radians().sin() - 0.3);
        if tiptoe {
            let (heel, up) = (heel(toe), up(toe));
            let foot = y + self.ankle;
            let [a, b] = limb(hip, [f + up[0], foot + up[1]], self.back, -1.0);
            return [a - base, b - a, heel - b, toe * 0.9 - heel];
        }
        let foot = [f, y + self.ankle];
        let long = if hind { self.back } else { self.fore };
        // Delante la rodilla va hacia delante; detrás, el corvejón hacia atrás.
        let [a, b] = limb(hip, foot, long, if !hind { self.elbow } else if d.fold { -1.0 } else { 1.0 });
        // Al despegar el talón los dedos siguen planos; en el aire, caen.
        let hangs = (y / 1.2).clamp(0.0, 1.0);
        [a - base, b - a, toe - b, toe * (hangs * 0.95 - 0.6)]
    }

    fn finish(&self, d: &Draft, m: &Brain) -> Pose {
        let mut out = [0.0; COUNT];
        (out[BODY_Y], out[BODY_P], out[BODY_R], out[BODY_W]) = (d.y, d.pitch, d.roll, d.yaw);
        (out[REAR_P], out[REAR_W]) = (d.rear[0], d.rear[1]);
        bend(&mut out, d.neck[0], d.neck[1], d.arch);
        (out[HEAD_P], out[HEAD_W], out[HEAD_R], out[JAW]) = (d.head[0], d.head[1], d.head[2], d.jaw);
        for i in 0..4 {
            out[LEG + i * 4..LEG + i * 4 + 4].copy_from_slice(&self.leg(d, i));
        }
        d.tail.put(self, &mut out);
        (out[EAR], out[EAR + 1], out[LIDS]) = (d.ears[0], d.ears[1], d.lids);
        out[WING..WING + 8].copy_from_slice(&d.wing);
        (out[OPEN], out[FIRE], out[TURN]) = (d.open, d.fire, spun(m.clock * 160.0));
        out
    }

    /// La postura con los pies en el suelo, sin que la barbilla lo atraviese.
    fn landed(&self, d: &Draft, m: &Brain) -> Pose {
        let mut out = self.finish(d, m);
        if self.chin[2] <= 0.0 {
            return out;
        }
        let least = 0.2 + if self.heads[0] > 0.0 { 0.5 } else { 0.0 };
        let raise = |o: &mut Pose, by: f32| {
            o[NECK] -= by;
            o[HEAD_P] += by * 0.35;
        };
        for _ in 0..3 {
            let now = self.chin_at(&out);
            if now >= least {
                break;
            }
            let mut tried = out;
            raise(&mut tried, 2.0);
            let gain = ((self.chin_at(&tried) - now) / 2.0).max(0.02);
            raise(&mut out, ((least - now) / gain).min(30.0));
        }
        out
    }
    /// A qué altura queda lo más bajo de la cabeza, o de las cabezas.
    fn chin_at(&self, o: &Pose) -> f32 {
        let joint = |p: P2, turn: V3| Place::around([0.0, p[1], -p[0]], Place::turned(turn));
        let body = Place::moved([0.0, o[BODY_Y], 0.0]).then(joint(self.core, [o[BODY_P], o[BODY_W], o[BODY_R]]));
        let ([far, low, wide], [apart, down]) = (self.chin, self.heads);
        let mut least = f32::MAX;
        for side in if apart > 0.0 { &[0.0, 1.0, -1.0][..] } else { &[0.0][..] } {
            let (by, own) = (if *side == 0.0 { 1.0 } else { 0.5 }, side * apart);
            let mut at = body;
            for i in 0..3 {
                let yaw = o[NECK + i * 2 + 1] * by - if i < 2 { own * 0.5 } else { 0.0 };
                at = at.then(joint(self.neck[i], [o[NECK + i * 2], yaw, 0.0]));
            }
            at = at.then(joint(self.neck[3], [o[HEAD_P], o[HEAD_W] * by + own * 0.35, o[HEAD_R]]));
            let jaw = at.then(joint(self.jaw, [o[JAW], 0.0, 0.0]));
            for x in [wide, -wide] {
                for z in [far, self.jaw[0]] {
                    least = least.min(jaw.at([x, low, -z])[1] - down * side.abs());
                }
            }
        }
        least
    }

    /// Lo que mide la pata de delante, y la de detrás.
    fn legs(&self) -> f32 {
        (self.back[0] + self.back[1] + self.meta).min(if self.meta > 0.0 { 99.0 } else { self.fore[0] + self.fore[1] })
    }
}

impl Brain {
    /// Está yendo a algún sitio o en mitad de un salto: manda el movimiento.
    pub(super) fn on_the_move(&self) -> bool {
        matches!(self.act, Act::Stand | Act::Stroll | Act::Circle | Act::Loop | Act::Preen | Act::Peck) || self.following() && !self.perched && self.act != Act::Cheer
    }
}

/// Lo que todas hacen a la vez que otra cosa: respirar, cambiar el peso de lado,
/// mecer el cuello y la cola.
fn alive(b: &Beast, m: &Brain, go: f32, run: f32) -> Draft {
    let c = m.clock;
    let calm = 1.0 - go;
    let (breath, shift) = ((c * 2.3).sin(), (c * 0.61).sin() + (c * 0.27).sin() * 0.5);
    let lead = (m.spin * 0.055).clamp(-24.0, 24.0);
    let ear = |i: usize| flick(m.ears[i]) * 26.0 * (c * 40.0).sin() - run * 24.0;
    Draft {
        y: breath * 0.16 * calm - shift.abs() * 0.14 * calm - m.thud * 2.2,
        pitch: (-m.lean[0].x * 0.75).clamp(-11.0, 11.0) + (c * 0.7).sin() * 0.9,
        roll: (-m.lean[1].x * 0.9).clamp(-13.0, 13.0) + shift * 1.9 * calm,
        yaw: shift * 2.2 * calm,
        rear: [breath * 0.8 * calm, -lead * 0.6 - shift * 5.0 * calm],
        neck: [(c * 0.93).sin() * 4.5 * calm, (c * 0.74 + 0.6).sin() * 9.0 * calm - shift * 2.0 * calm],
        arch: (c * 1.13).sin() * 6.5 * calm + 2.0,
        head: [0.0; 3],
        jaw: run * 6.0 + 1.0 + ((c * 0.37).sin() - 0.75).max(0.0) * 24.0 * calm,
        feet: [[0.0; 3]; 4],
        loose: [None; 4],
        flat: false,
        fold: false,
        tail: Sway { beat: m.wag, late: 0.7, wave: b.wag * (10.5 + (c * 0.31).sin() * 3.0), ripple: 4.0 + 2.0 * calm, ..Default::default() },
        ears: [ear(0), ear(1)],
        lids: m.lids,
        wing: [0.0; 8],
        open: 0.0,
        fire: 0.0,
    }
}
/// Mirar: el cuello empieza el giro y la cabeza lo acaba, a nivel aunque el
/// cuerpo cabecee.
fn look(d: &mut Draft, m: &Brain, share: f32, go: f32) {
    let c = m.clock;
    let gaze = [m.gaze[0].x, m.gaze[1].x];
    let lead = (m.spin * 0.055).clamp(-24.0, 24.0);
    let (own, sway) = (d.neck, [d.neck[0], d.neck[1]]);
    let level = -d.pitch;
    d.neck = [own[0] + level * 0.55 + gaze[1] * 0.35 * share, own[1] + gaze[0] * 0.42 * share + lead * 0.5 - d.yaw * 0.5];
    d.head[0] += level * 0.45 + gaze[1] * 0.65 * share - sway[0] * 0.85;
    d.head[1] += gaze[0] * 0.58 * share + lead * 0.5 - sway[1] * 0.75 - d.yaw * 0.5;
    d.head[2] += (c * 0.53).sin() * 3.0 * (1.0 - go) - gaze[0] * 0.06 - d.roll * 0.6;
}
/// Dónde está un pie en su ciclo: hacia delante (−0,5 a 0,5), altura y caída.
fn cycle(at: f32, duty: f32) -> [f32; 3] {
    let at = at.rem_euclid(1.0);
    if at < duty {
        // Al final del apoyo levanta el talón.
        let u = at / duty;
        [0.5 - u, 0.0, ease(0.72, 1.0, u) * 9.0]
    } else {
        let s = (at - duty) / (1.0 - duty);
        [ease(0.0, 1.0, s) - 0.5, (s * PI).sin(), 9.0 * (1.0 - s) + (s * PI).sin() * 36.0]
    }
}

// --- cuatro patas ---

pub(super) fn beast(b: &Beast, m: &Brain) -> Pose {
    let (t, c) = (m.since, m.clock);
    let v = m.style;
    let fly = m.fly.x.clamp(0.0, 1.0);
    let feet_v = m.gait[0].max(m.gait[1]);
    let (go, trot, run) = (ease(0.1, 0.8, feet_v), ease(1.3, 2.7, v), ease(4.0, 6.0, v));
    let beat = m.stride * TAU;
    let breath = (c * 2.3).sin();
    let lead = (m.spin * 0.055).clamp(-24.0, 24.0);

    let mut d = alive(b, m, go, run);
    let low = m.crouch.x.clamp(0.0, 1.0);
    d.y -= low * b.legs() * 0.24;
    d.neck[0] += low * 13.0;
    d.head[0] -= low * 9.0;
    d.y += go * (trot * (1.0 - run) * 0.42 * (beat * 2.0).cos() + run * 1.35 * (beat + 0.9).sin());
    d.pitch += go * run * 7.5 * (beat + 2.5).sin();
    d.rear[0] -= go * run * 15.0 * (beat + 2.2).sin();
    // Andando, los hombros y las caderas se mecen con cada paso.
    d.roll += go * (1.0 - run) * 2.4 * beat.sin();
    d.yaw += go * (1.0 - run) * 3.0 * (beat + 0.6).cos();
    d.rear[1] -= go * (1.0 - run) * 7.0 * (beat + 0.6).cos();
    d.neck[0] += go * (4.0 * (beat * 2.0 + 0.8).sin() * (1.0 - run) - run * 9.0 * (beat + 1.7).sin());
    // El que acecha anda con la cabeza por debajo de los hombros.
    let stalk = b.prowl * go * (1.0 - run * 0.6);
    d.neck[0] += stalk * 15.0;
    d.head[0] -= stalk * 11.0;
    d.y -= stalk * 0.5;
    d.tail.lift = run * 13.0 - low * 12.0;
    d.tail.side = go * 9.0 * beat.sin();
    d.ears = d.ears.map(|e| e - low * 22.0);

    // Los pies, según el paso: andar, trotar o galopar.
    let duty = 0.62 - trot * 0.12 - run * 0.13;
    let reach = b.legs() * 0.85;
    let long = (feet_v * duty / m.steps(feet_v) * PIXELS / b.size).min(reach * 2.0);
    // Las de patas cortas las levantan menos.
    let lift = (0.9 + trot * 1.3 + run * 0.9) * go * (b.legs() / 7.5).clamp(0.5, 1.0);
    // Con la zancada abierta las caderas bajan: si no, los pies no llegan al suelo.
    let arm = (b.fore[0] + b.fore[1]) * 0.975;
    let need = b.front[1] - b.ankle - (arm * arm - (long * 0.36).powi(2)).max(0.0).sqrt();
    d.y -= go * need.clamp(0.0, arm * 0.2);
    let mixed = |walk: f32, trots: f32, gallop: f32| walk + (trots - walk) * trot + (gallop - trots) * run;
    let when = [mixed(0.25, 0.5, 0.52), mixed(0.75, 1.0, 0.68), mixed(0.0, 0.0, 0.0), mixed(0.5, 0.5, 0.16)];
    let rest = [b.front[0] + 0.2, b.front[0] + 0.2, b.hind[0] - 0.5, b.hind[0] - 0.5];
    for i in 0..4 {
        let [f, y, toe] = cycle(m.stride + when[i], duty);
        d.feet[i] = [rest[i] + f * long, y * lift, toe * go];
    }
    // De un salto: las de delante buscan el suelo y las de atrás empujan.
    let leap = m.leap.x.clamp(0.0, 1.0);
    if leap > 0.01 {
        let up = (m.climb / 6.0).clamp(-1.0, 1.0) * leap;
        d.pitch -= up * 17.0;
        let hung = [
            [b.front[0] + 3.6 + up, 2.6, 26.0 - up * 30.0],
            [b.front[0] + 2.6 + up, 2.0, 26.0 - up * 30.0],
            [b.hind[0] - 3.4 - up * 1.5, 1.4 + (1.0 - up) * 0.6, 55.0],
            [b.hind[0] - 2.4 - up * 1.5, 1.8 + (1.0 - up) * 0.6, 55.0],
        ];
        for (foot, to) in d.feet.iter_mut().zip(hung) {
            *foot = std::array::from_fn(|k| foot[k] + (to[k] - foot[k]) * leap);
        }
    }
    // Por mucho que baje, las caderas no llegan a los tobillos: con la pata tan
    // doblada, un pelo más la pondría del revés.
    let short = (0..4).map(|i| {
        let hind = i > 1;
        let [upper, lower] = if hind { b.back } else { b.fore };
        let heel = if hind { b.meta * 0.82 } else { 0.0 };
        b.ankle + (upper + lower) * 0.52 + heel - b.place(&d, if hind { b.hind } else { b.front }, hind)[1]
    });
    let short = short.fold(f32::MIN, f32::max);
    d.y += (short + (short * short + 0.2).sqrt()) * 0.5;
    let see = |d: &mut Draft, share: f32| look(d, m, share, go);

    // Sentada: las patas de delante rectas y las de atrás recogidas.
    let sit = |d: &mut Draft| {
        let near = if b.meta > 0.0 { 2.4 } else { 1.2 };
        // El de las alas de piedra, menos tieso: barrería el suelo con ellas.
        let mut lean = if b.belly > 3.0 { 20.0f32 } else { 34.0 };
        loop {
            (d.pitch, d.rear, d.y) = (-lean, [-lean * 0.38, (c * 0.6).sin() * 3.0], 0.0);
            d.y = (b.fore[0] + b.fore[1]) * 0.97 + b.ankle - b.place(d, b.front, false)[1];
            // Cuanto más corta de patas, más tiesa: la grupa no atraviesa el suelo.
            let rump = b.place(d, [b.tail[0] + 1.0, b.core[1] - b.belly * 0.9], true)[1];
            if rump.min(b.place(d, b.hind, true)[1] - b.stout * 1.2) > 0.0 || lean <= 8.0 {
                break;
            }
            lean -= 2.0;
        }
        d.pitch += breath * 0.9;
        d.fold = true;
        let hip = b.place(d, b.hind, true)[0];
        let front = b.place(d, b.front, false)[0];
        let toe = if b.meta > 0.0 { -24.0 } else { 0.0 };
        d.feet = [[front + 0.4, 0.0, 0.0], [front + 0.1, 0.0, 0.0], [hip + near, 0.0, toe], [hip + near - 0.2, 0.0, toe]];
        d.tail = Sway { lift: 10.0 + lean, side: 26.0, wind: 70.0 + (c * 0.5).sin() * 20.0, wave: 8.0 * b.wag, beat: m.wag, late: 0.8, ripple: 5.0, curl: 10.0 };
    };
    let lie = |d: &mut Draft| {
        d.pitch = -3.0;
        d.roll = 0.0;
        d.yaw = 0.0;
        d.rear = [2.0, 0.0];
        d.y = (b.belly + 0.25 - b.core[1]).max(b.stout * 1.35 - b.hind[1].min(b.front[1])) + b.spur * 0.7 + breath * 0.18;
        let back = if b.meta > 0.0 { [-64.0, 58.0, -80.0] } else { [-74.0, 70.0, 0.0] };
        d.loose = [Some([42.0, -86.0, -4.0]), Some([40.0, -86.0, -4.0]), Some(back), Some(back)];
        d.flat = true;
        d.tail = Sway { lift: 4.0, side: 16.0, wind: 88.0 + (c * 0.43).sin() * 26.0, wave: 6.0 * b.wag, beat: m.wag, late: 0.8, ripple: 3.0, curl: 0.0 };
    };

    let mut show = 0.0;
    let mut shake = 0.0;
    let mut star = [0.0; 3];
    match m.act {
        _ if m.air || m.on_the_move() => {
            see(&mut d, 1.0);
            show = d.shout(m);
            if m.temper.star == Star::Chorus {
                star = [show; 3];
            }
        }
        Act::Star if m.doing(Star::Rake) => {
            // Tres zarpazos lentos en el suelo, mirando lo que hace; luego se yergue,
            // abre las alas y las sacude.
            see(&mut d, 0.15);
            let dig = during(t, 0.1, 2.4, 0.3);
            let at = ((t - 0.35) / 0.64).max(0.0);
            let (n, u) = (at.floor(), at.fract());
            let [ahead, up] = if u < 0.42 { [-1.6 + 5.0 * ease(0.0, 0.42, u), (u / 0.42 * PI).sin() * 2.6] } else { [3.4 - 5.0 * ease(0.42, 1.0, u), 0.0] };
            if n < 3.0 {
                d.feet[1] = [d.feet[1][0] + ahead * dig, up * dig, (up * 12.0).min(26.0) * dig];
                star[0] = (n + ease(0.42, 1.0, u)) / 3.0;
            } else {
                star[0] = 1.0;
            }
            star[1] = during(t, 0.5, m.long, 0.5);
            d.roll += 5.0 * dig;
            d.y -= 0.7 * dig;
            d.pitch += 5.0 * dig;
            d.neck[0] += 17.0 * dig;
            d.neck[1] += 13.0 * dig;
            d.head[0] += 9.0 * dig;
            d.head[1] += 9.0 * dig + ahead * 1.6 * dig;
            show = during(t, 2.35, m.long, 0.34);
            shake = (t * 27.0).sin() * 10.0 * during(t, 2.75, m.long - 0.45, 0.2);
            d.roll += shake * 0.4;
            d.y += 0.5 * show;
            d.pitch -= 8.0 * show;
            d.neck[0] -= 17.0 * show;
            d.head[0] += 6.0 * show;
            d.head[2] -= shake * 1.1;
            d.jaw = d.jaw.max(28.0 * during(t, 2.6, m.long - 0.3, 0.2));
            d.tail = Sway { lift: 20.0 * show, wave: d.tail.wave + 8.0 * show, ..d.tail };
        }
        Act::Star if m.doing(Star::Chorus) => {
            // Aúlla una cabeza, luego otra, y acaban las tres a la vez.
            star = [during(t, 2.0, m.long - 0.3, 0.4), during(t, 0.25, m.long - 0.4, 0.4), during(t, 1.15, m.long - 0.35, 0.4)];
            let on = star.iter().sum::<f32>() / 3.0;
            see(&mut d, 0.0);
            let shiver = (t * 36.0).sin() * 0.9;
            d.pitch = -7.0 * on;
            d.y -= 0.5 * on;
            for (i, by) in [1.2, 0.8, -1.0, -0.7].into_iter().enumerate() {
                d.feet[i][0] += by * on;
            }
            d.neck[0] -= 27.0 * star[0];
            d.head[0] -= (15.0 + shiver) * star[0];
            d.jaw = d.jaw * (1.0 - star[0]) + 28.0 * star[0];
            d.ears = [-28.0 * on; 2];
            d.lids = d.lids.max(on * 0.7);
            d.tail = Sway { lift: 26.0 * on, wave: 10.0, beat: t * 4.0, curl: 24.0 * on, ..d.tail };
        }
        Act::Star if m.doing(Star::Charge) => {
            // Escarba como un toro, embiste con los cuernos por delante, clava las
            // cuatro patas y vuelve al trote con la cabeza bien alta.
            let paw = during(t, 0.6, 1.5, 0.12);
            let low = during(t, 0.55, 2.5, 0.2);
            let skid = during(t, 2.3, 3.05, 0.14);
            let proud = during(t, 3.3, 4.7, 0.25);
            see(&mut d, 0.0);
            let at = ((t - 0.62) / 0.3).max(0.0).fract();
            if paw > 0.0 {
                let [ahead, up] = if at < 0.45 { [-1.2 + 3.0 * ease(0.0, 0.45, at), (at / 0.45 * PI).sin() * 1.5] } else { [1.8 - 3.0 * ease(0.45, 1.0, at), 0.0] };
                d.feet[1] = [d.feet[1][0] + ahead * paw, up * paw, up * 14.0 * paw];
            }
            for (i, by) in [2.0, 1.7, 1.5, 1.2].into_iter().enumerate() {
                d.feet[i][0] += by * skid;
            }
            d.pitch += 5.0 * low - 15.0 * skid - 4.0 * proud;
            d.y -= 0.5 * low + 0.7 * skid;
            d.neck[0] += 21.0 * low - 12.0 * skid - 14.0 * proud;
            d.head[0] += 15.0 * low - 8.0 * skid + 4.0 * proud;
            d.head[2] += (t * 19.0).sin() * 7.0 * paw;
            d.jaw = 4.0 + 20.0 * during(t, 2.6, 3.4, 0.15);
            d.tail.lift += 22.0 * (low + proud).min(1.0);
            star = [during(t, 2.3, 3.3, 0.25) + during(t, 0.75, 1.5, 0.2) * 0.5, ease(2.3, 3.3, t) + ease(0.75, 1.5, t) * during(t, 0.0, 1.6, 0.1) * 0.5, 0.0];
        }
        Act::Sit => {
            sit(&mut d);
            see(&mut d, 1.0);
        }
        Act::Lie => {
            lie(&mut d);
            see(&mut d, 1.0);
        }
        Act::Sleep => {
            lie(&mut d);
            let deep = ((c * 1.25).sin() + 1.0) * 0.5;
            d.y += deep * 0.65;
            d.roll = if b.belly > 3.0 { 1.0 } else { 5.0 };
            d.rear[1] = 26.0;
            (d.neck, d.arch) = ([34.0 - deep * 2.0, -62.0], -8.0);
            d.head = [14.0 + deep * 3.0, -36.0, 12.0];
            d.tail = Sway { side: 34.0, wind: 160.0 + deep * 9.0, wave: 3.0, beat: c * 1.25, late: 0.5, ..Default::default() };
            d.lids = 1.0;
            d.ears = [flick(m.ears[0]) * 20.0 * (c * 40.0).sin() - 8.0, -8.0];
        }
        Act::Scratch => {
            sit(&mut d);
            let on = during(t, 0.2, m.long, 0.35);
            let kick = (t * 44.0).sin();
            d.roll = -7.0 * on;
            d.loose[2] = Some(if b.meta > 0.0 { [-104.0 + kick * 5.0, -30.0 + kick * 16.0, -78.0 + kick * 26.0] } else { [-96.0 + kick * 6.0, -48.0 + kick * 24.0, 10.0] });
            see(&mut d, 0.0);
            d.neck[1] -= 16.0 * on;
            d.head[0] += 14.0 * on;
            d.head[2] += (26.0 + kick * 2.0) * on;
            d.lids = d.lids.max(on * 0.6);
        }
        Act::Stretch => {
            let bow = during(t, 0.0, 1.55, 0.5);
            let back = during(t, 1.35, 2.6, 0.45);
            d.pitch = 21.0 * bow - 7.0 * back;
            d.y -= 1.7 * bow + 0.5 * back;
            d.feet[0][0] += 4.4 * bow - 1.2 * back;
            d.feet[1][0] += 3.9 * bow - 1.2 * back;
            d.feet[2][0] -= 3.8 * back;
            d.feet[3][0] -= 2.6 * back;
            d.tail.lift += 40.0 * bow;
            d.tail.curl = 60.0 * bow;
            see(&mut d, 0.1);
            d.arch -= 10.0 * bow;
            d.head[0] -= 16.0 * bow + 10.0 * back;
            d.jaw = 32.0 * during(t, 0.5, 1.5, 0.35);
            d.lids = d.lids.max(during(t, 0.4, 1.6, 0.3));
            show = during(t, 0.3, 2.2, 0.5) * 0.9;
        }
        Act::Shake => {
            let on = during(t, 0.0, m.long, 0.22);
            let w = t * 46.0;
            d.roll = 15.0 * w.sin() * on;
            see(&mut d, 0.0);
            d.neck[1] += 16.0 * (w - 0.6).sin() * on;
            d.head[2] -= 26.0 * (w - 1.0).sin() * on;
            d.ears = [34.0 * (w - 1.6).sin() * on, -34.0 * (w - 1.6).sin() * on];
            d.tail = Sway { wave: 15.0 * on, beat: w - 1.4, late: 0.55, ..d.tail };
            d.lids = d.lids.max(on);
            show = 0.34 * on;
        }
        Act::Chase => {
            let on = during(t, 0.0, m.long, 0.4);
            see(&mut d, 0.0);
            d.neck[1] = 48.0 * on;
            d.head[1] = 26.0 * on;
            d.head[0] += 10.0 * on;
            d.rear[1] = -34.0 * on;
            d.tail.side = -46.0 * on;
            d.tail.wind = -90.0 * on;
            d.jaw = 8.0 + (t * 14.0).sin() * 6.0;
        }
        Act::Pounce => {
            let low = during(t, 0.0, 0.85, 0.2);
            let pin = during(t, 1.18, m.long, 0.16);
            d.y -= 2.3 * low + 1.0 * pin;
            d.pitch = 5.0 * low + 15.0 * pin;
            d.rear = [-4.0 * low, 10.0 * (t * 25.0).sin() * low];
            d.feet[0][0] += 1.6 * low + 1.5 * pin;
            d.feet[1][0] += 1.2 * low + 1.5 * pin;
            see(&mut d, 0.0);
            d.head[0] += 24.0 * pin - 4.0 * low;
            d.tail = Sway { wave: 5.0 + 13.0 * low, beat: t * 9.0, late: 0.6, lift: 12.0 * low, ..d.tail };
            d.ears = [-14.0 * low; 2];
            show = during(t, 0.8, 1.5, 0.12) * 0.8;
        }
        Act::Howl => {
            sit(&mut d);
            let on = during(t, 0.15, m.long, 0.5);
            see(&mut d, 0.0);
            let shiver = (t * 34.0).sin() * 0.9 * on;
            d.neck[0] -= 34.0 * on;
            d.head[0] -= 24.0 * on + shiver;
            d.jaw = 19.0 * on;
            d.ears = [-30.0 * on; 2];
            d.lids = d.lids.max(on * 0.8);
        }
        Act::Roar | Act::Fire => {
            let pull = during(t, 0.0, 0.5, 0.2);
            let on = during(t, 0.36, m.long - 0.1, 0.16);
            let shake = (t * 78.0).sin() * on;
            d.y -= 1.0 * on;
            d.pitch = -9.0 * pull + 3.0 * on + shake * 0.7;
            for (i, by) in [1.5, 1.1, -1.3, -0.9].into_iter().enumerate() {
                d.feet[i][0] += by * (on + pull).min(1.0);
            }
            see(&mut d, 0.0);
            d.neck[0] += -30.0 * pull + 16.0 * on;
            d.arch += 14.0 * pull - 6.0 * on;
            d.head[0] += 14.0 * pull - 12.0 * on + shake * 1.3;
            d.jaw = 38.0 * on;
            d.ears = [-32.0 * (on + pull).min(1.0); 2];
            d.tail = Sway { lift: 30.0 * on, wave: 8.0 + 9.0 * on, beat: t * 7.0, curl: 26.0 * on, ..d.tail };
            show = (on + pull).min(1.0);
            if m.act == Act::Fire {
                d.fire = during(t, 0.5, m.long - 0.15, 0.14);
                d.neck[1] += 21.0 * ((t - 0.5) * 3.4).sin() * on;
            }
        }
        Act::Dig => {
            let on = during(t, 0.0, m.long, 0.25);
            let w = t * 32.0;
            d.pitch = 13.0 * on;
            d.y -= 0.9 * on;
            see(&mut d, 0.0);
            d.neck[0] += 16.0 * on;
            d.head[0] += 21.0 * on;
            d.loose[0] = Some([-12.0 - 34.0 * w.sin() * on, 8.0 + 26.0 * (w - 0.8).sin() * on, 0.0]);
            d.loose[1] = Some([-12.0 + 34.0 * w.sin() * on, 8.0 - 26.0 * (w - 0.8).sin() * on, 0.0]);
            d.tail = Sway { wave: 14.0 * on + 4.0, beat: t * 13.0, late: 0.6, lift: 16.0 * on, ..d.tail };
        }
        Act::Sniff => {
            // El hocico a ras de suelo, de un lado a otro, a tironcitos.
            let on = during(t, 0.0, m.long, 0.45);
            let side = (t * 2.3).sin();
            d.pitch = 7.0 * on;
            see(&mut d, 0.0);
            d.neck = [58.0 * on + d.neck[0] * (1.0 - on), 24.0 * side * on];
            d.arch = 13.0 * on;
            d.head[0] += (14.0 + (t * 19.0).sin() * 3.0) * on;
            d.head[1] += 16.0 * (t * 2.3 + 0.6).sin() * on;
            d.tail.lift += 14.0 * on;
        }
        Act::Cheer => {
            see(&mut d, 0.0);
            let up = (m.climb / 5.0).clamp(0.0, 1.0);
            d.head[0] -= 14.0;
            d.jaw = 17.0;
            d.tail = Sway { wave: 17.0, beat: t * 15.0, late: 0.55, lift: 20.0, ..d.tail };
            show = up.max(0.5);
        }
        Act::Flutter => {
            see(&mut d, 0.6);
            d.y += 0.4;
            show = during(t, 0.0, m.long, 0.25);
        }
        _ => see(&mut d, 1.0),
    }

    // Las que las tienen, plegadas dedo a dedo sobre el lomo; `show` las abre.
    d.wing = wings(m, 0.0, show, m.flap);
    d.wing[0] += (beat * 2.0).sin() * 3.0 * go + shake - 20.0 * (1.0 - show);
    d.wing[1] += 12.0 * (1.0 - show);
    d.wing[5] += shake * 0.7;
    d.wing[6] += shake * 1.1;
    // En el aire.
    if fly > 0.01 {
        let hover = 1.0 - ease(1.2, 4.8, v);
        let mut up = alive(b, m, 1.0, 0.0);
        let beat = m.flap * TAU;
        up.y = -beat.cos() * 1.0 + (c * 1.7).sin() * 0.35;
        up.pitch = (-27.0 * hover + 3.0 - m.climb * 4.0 - m.lean[0].x * 0.35).clamp(-52.0, 36.0) + beat.sin() * 3.0;
        up.roll = (-m.spin * 0.12 - m.lean[1].x * 0.7).clamp(-38.0, 38.0) + (c * 1.1).sin() * 2.0;
        up.rear = [4.0 - hover * 10.0 + (beat - 0.5).sin() * 5.0, -lead * 0.5 + (c * 1.3).sin() * 3.0];
        up.neck = [-(beat - 0.3).sin() * 3.5, (c * 0.9).sin() * 6.0 * hover];
        up.arch = 5.0 * hover + (beat - 0.9).sin() * 4.0;
        look(&mut up, m, 0.9, 0.0);
        let sway = (m.lean[0].x * 1.6).clamp(-24.0, 24.0) + (c * 2.6).sin() * 4.0;
        let hang = up.pitch * 0.35;
        up.loose = if matches!(m.temper.nature, Nature::Walker) {
            // Sin alas: patalea.
            let w = c * 13.0;
            [Some([w.sin() * 38.0 - 14.0, w.sin() * 24.0 + 16.0, 30.0]), Some([-w.sin() * 38.0 - 14.0, -w.sin() * 24.0 + 16.0, 30.0]), Some([-w.cos() * 36.0 + 12.0, -w.cos() * 24.0 + 26.0, 40.0]), Some([w.cos() * 36.0 + 12.0, w.cos() * 24.0 + 26.0, 40.0])]
        } else {
            let paddle = |k: f32| (c * 2.2 + k).sin() * 7.0 + (beat - 0.8).sin() * 4.0;
            let back = |k: f32| if b.meta > 0.0 { [8.0 + sway + hang + paddle(k), 70.0 + sway + paddle(k - 0.6), 28.0 + sway + paddle(k - 1.2)] } else { [34.0 + sway + hang + paddle(k), 62.0 + sway + paddle(k - 0.6), 88.0] };
            [Some([30.0 + sway + hang + paddle(0.0), -34.0 + sway + paddle(-0.6), 40.0]), Some([24.0 + sway + hang + paddle(1.7), -38.0 + sway + paddle(1.1), 40.0]), Some(back(3.0)), Some(back(4.4))]
        };
        up.tail = Sway { lift: -up.pitch * 0.7, wave: 9.5, beat: m.wag, late: 0.68, ripple: 6.0, ..Default::default() };
        // Mezcla de las dos posturas mientras despega o aterriza.
        let (ground, air) = (b.landed(&d, m), b.finish(&up, m));
        let mut out: Pose = std::array::from_fn(|i| ground[i] + (air[i] - ground[i]) * fly);
        let open = wings(m, 1.0, 0.0, m.flap);
        for i in 0..8 {
            out[WING + i] = d.wing[i] + (open[i] - d.wing[i]) * fly;
        }
        out[STAR..STAR + 3].copy_from_slice(&star);
        out[OPEN] = fly.max(show);
        out[FIRE] = ground[FIRE].max(air[FIRE]);
        return out;
    }
    d.open = show;
    let mut out = b.landed(&d, m);
    out[STAR..STAR + 3].copy_from_slice(&star);
    out
}

// --- la que va en el hombro ---

/// Agarrada a tu hombro; cuando embiste baja al suelo, y al volver sube de un salto.
pub(super) fn rider(b: &Beast, m: &Brain) -> Pose {
    let low = beast(b, m);
    let hold = if m.perched {
        1.0
    } else if m.jump < 0.0 {
        0.0
    } else if m.doing(Star::Charge) {
        1.0 - ease(0.0, 0.75, m.jump)
    } else {
        ease(0.3, 1.0, m.jump)
    };
    if hold <= 0.0 {
        return low;
    }
    let high = clinging(b, m);
    std::array::from_fn(|i| if i == TURN { low[i] } else { low[i] + (high[i] - low[i]) * hold })
}
/// Las de delante arriba del hombro y las de atrás agarradas por detrás; las de
/// fuera, un poco más abajo.
fn clinging(b: &Beast, m: &Brain) -> Pose {
    let (t, c) = (m.since, m.clock);
    let (go, beat) = (ease(0.5, 3.5, m.pace), m.stride * TAU);
    let mut d = alive(b, m, 0.0, 0.0);
    // Con cada paso tuyo se mece y se agarra.
    d.pitch = -25.0 + 3.5 * go * (beat * 2.0).sin() + (c * 1.9).sin() * 0.8 - m.lean[0].x * 0.25;
    d.roll = -8.0 + 3.5 * go * beat.sin() - m.lean[1].x * 0.3;
    (d.yaw, d.rear) = (0.0, [-5.0 - 2.5 * go * (beat * 2.0 - 0.8).sin(), (c * 0.8).sin() * 3.0]);
    d.y = 0.0;
    d.y = 3.75 - b.place(&d, b.front, false)[1] + (c * 2.3).sin() * 0.1 - 0.35 * go * (beat * 2.0 + 0.6).cos() - m.thud * 0.8;
    d.feet = [[2.8, 0.0, 0.0], [2.5, -1.5, 0.0], [-2.8, -0.3, 0.0], [-3.0, -3.1, 0.0]];
    d.tail = Sway { lift: 8.0, wave: 13.0, beat: m.wag, late: 0.6, ripple: 5.0, ..Default::default() };
    // Cabecea sin parar, como quien va contento.
    let nod = c * TAU / 1.6;
    let mut share = 1.0;
    let mut calm = 1.0;
    match m.act {
        Act::Roar => {
            let on = during(t, 0.3, m.long - 0.1, 0.16);
            let shake = (t * 74.0).sin() * on;
            (calm, share) = (1.0 - on, 0.0);
            d.pitch -= 9.0 * on;
            d.neck[0] -= 16.0 * on;
            d.head[0] -= 12.0 * on - shake * 1.5;
            d.jaw = 34.0 * on;
            d.tail.lift = 8.0 + 30.0 * on;
        }
        Act::Shake => {
            let on = during(t, 0.0, m.long, 0.2);
            let w = t * 44.0;
            (calm, share) = (1.0 - on, 0.0);
            d.roll += 9.0 * w.sin() * on;
            d.neck[1] += 12.0 * (w - 0.7).sin() * on;
            d.head[2] -= 24.0 * (w - 1.1).sin() * on;
            d.lids = d.lids.max(on);
        }
        Act::Sniff => {
            // Te olisquea la cara y te da con el hocico.
            let on = during(t, 0.0, m.long, 0.4);
            (calm, share) = (1.0 - on, 0.0);
            d.neck[1] -= 26.0 * on;
            d.head[1] -= (34.0 + (t * 2.2).sin() * 7.0) * on;
            d.head[0] += (6.0 + (t * 17.0).sin() * 4.0) * on;
            d.head[2] += 9.0 * (t * 1.7).sin() * on;
            d.jaw = 5.0 * on;
        }
        Act::Sleep => {
            // Se le cae la cabeza, despacio.
            let deep = ((c * 1.25).sin() + 1.0) * 0.5;
            let on = during(t, 0.0, m.long, 0.8);
            (calm, share) = (1.0 - on, 1.0 - on);
            d.y -= 0.9 * on - deep * 0.3 * on;
            d.neck[0] += (30.0 - deep * 4.0) * on;
            d.head[0] += (14.0 + deep * 4.0) * on;
            d.head[2] -= 11.0 * on;
            d.lids = d.lids.max(on);
        }
        _ => {}
    }
    d.neck[0] += 4.5 * nod.sin() * calm;
    look(&mut d, m, share, 0.0);
    d.head[0] += 4.5 * (nod - 0.8).sin() * calm;
    b.finish(&d, m)
}

/// Enroscada a dormir a tus pies: ella a tu derecha, la cabeza por delante de tus
/// pies y la cola por detrás.
pub(super) fn curled(b: &Beast, m: &Brain) -> Pose {
    let (t, c) = (m.since, m.clock);
    let deep = ((c * 1.15).sin() + 1.0) * 0.5;
    let mut d = alive(b, m, 0.0, 0.0);
    (d.pitch, d.roll, d.yaw, d.rear) = (-3.0, 0.0, 0.0, [2.0, 24.0]);
    d.y = b.belly + 0.3 - b.core[1] + deep * 0.45;
    d.loose = [Some([66.0, -88.0, -84.0]), Some([60.0, -88.0, -84.0]), Some([-84.0, 82.0, 78.0]), Some([-84.0, 82.0, 78.0])];
    d.flat = true;
    // Se acomoda: mira a un lado, y se le van cerrando los ojos.
    let nod = ease(2.6, 4.6, t);
    let fuss = (t * 2.4).sin() * during(t, 1.2, 3.4, 0.4);
    (d.neck, d.arch) = ([26.0 + 8.0 * nod - deep * 2.0, -84.0 + fuss * 12.0], -4.0);
    d.head = [-12.0 + 6.0 * nod + deep * 3.0, -42.0 + fuss * 8.0, 8.0 * nod];
    d.lids = d.lids.max(ease(2.8, 4.2, t));
    d.jaw = 2.0 + deep * 4.0 * nod;
    d.tail = Sway { side: 30.0, wind: 158.0 + deep * 7.0, wave: 2.5, beat: c * 1.3, late: 0.5, ..Default::default() };
    d.wing = [38.0 + deep * 4.0, 74.0, 6.0, 118.0, 0.0, 6.0 + deep * 3.0, 10.0, 0.0];
    d.open = 0.0;
    b.landed(&d, m)
}

// --- el gato de la capa: sentado, o volando erguido ---

/// Cuánto gira cada trozo de la capa para caer con estas inclinaciones (grados
/// sobre la horizontal, hacia atrás), sin atravesar el suelo.
fn drapes(b: &Beast, d: &Draft, mut want: [f32; 4], floor: bool) -> [f32; 4] {
    let mut at = b.place(d, [CAPE[0], CAPE[1]], false);
    let mut before = d.pitch;
    for w in &mut want {
        let mut down = *w;
        if floor {
            // Cerca del suelo se va tendiendo, no se quiebra.
            let least = ((0.45 - at[1]) / CAPE[2]).clamp(-1.0, 0.6).asin().to_degrees();
            down = if down < least + 12.0 { least + 12.0 * (-(least + 12.0 - down) / 24.0).exp() } else { down };
        }
        let (s, c) = down.to_radians().sin_cos();
        at = [at[0] - c * CAPE[2], at[1] + s * CAPE[2]];
        (*w, before) = (down - before, down);
    }
    want
}

/// La cola puesta donde se quiera: cada trozo apunta a una altura y hacia un lado
/// (0 = recto hacia atrás, 90 = a su izquierda, 180 = delante) por mucho que se
/// incline el cuerpo.
fn coil(out: &mut Pose, d: &Draft, want: [P2; LINKS]) {
    let mut f = Frame { o: [0.0; 3], ax: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] }.turned(d.pitch, d.yaw, [0.0; 3]).turned(d.rear[0], d.rear[1], [0.0; 3]);
    for (i, to) in want.into_iter().enumerate() {
        let [tip, turn] = bearing(f.local(aim(to)));
        (out[TAIL + i * 2], out[TAIL + i * 2 + 1]) = (tip, turn);
        f = f.turned(tip, turn, [0.0; 3]);
    }
}

pub(super) fn caped(b: &Beast, m: &Brain) -> Pose {
    let (t, c) = (m.since, m.clock);
    let v = m.speed();
    let fly = m.fly.x.clamp(0.0, 1.0);
    let breath = (c * 2.1).sin();
    let low = m.crouch.x.clamp(0.0, 1.0);

    // Sentado, más o menos tieso; `rise` lo levanta sobre las patas de atrás.
    let mut d = alive(b, m, 0.0, 0.0);
    let sit = |d: &mut Draft, lean: f32, rise: f32| {
        (d.pitch, d.rear, d.y) = (-lean, [0.0, (c * 0.6).sin() * 3.0], 0.0);
        let under = |up: f32| b.place(d, [b.tail[0] - 0.1, b.core[1] + up], true)[1];
        d.y = 0.1 - under(b.belly).min(under(-b.belly)) + rise + breath * 0.1 - m.thud * 0.9;
        d.pitch += breath * 0.8 + m.thud * 6.0;
        d.roll *= 0.6;
        d.fold = true;
        let (front, hip) = (b.place(d, b.front, false)[0], b.place(d, b.hind, true)[0]);
        d.feet = [[front + 0.5, 0.0, 0.0], [front + 0.2, 0.0, 0.0], [hip + 1.5, 0.0, 0.0], [hip + 1.3, 0.0, 0.0]];
        d.tail = Sway { lift: 6.0 + lean, side: 30.0, wind: 96.0 + (c * 0.5).sin() * 22.0, wave: 7.0 * b.wag, beat: m.wag, late: 0.8, ripple: 4.0, curl: 16.0 + (c * 0.7).sin() * 12.0 };
    };
    let see = |d: &mut Draft, share: f32| look(d, m, share, 0.0);
    let ripple = |i: usize, by: f32| (c * 1.9 - i as f32 * 0.9).sin() * by * (0.4 + i as f32 * 0.3);
    // La capa cae por la espalda, enmarca los costados y arrastra por el suelo.
    let mut fall: [f32; 4] = std::array::from_fn(|i| [-54.0, -58.0, -76.0, -80.0][i] + ripple(i, 2.0));
    let (mut wrap, mut fold, mut spread) = (46.0 + breath * 2.0, 26.0, 0.34);
    let mut star = 0.0;
    // Sentado, la cola le rodea los pies y la punta da coletazos; de pie, sube por
    // detrás de la capa.
    let mut tall = 0.0;
    match m.act {
        Act::Preen => {
            // Se lame la pata y se la pasa por la cara.
            sit(&mut d, 52.0, 0.0);
            let on = during(t, 0.0, m.long, 0.35);
            let lick = (t * 11.0).sin();
            see(&mut d, 1.0 - on);
            d.loose[0] = Some([-62.0 * on - lick * 3.0, -146.0 * on - lick * 9.0, -168.0 * on]);
            d.head[0] += (16.0 + lick * 7.0) * on;
            d.head[1] += 7.0 * on;
            d.head[2] += 13.0 * on;
            d.jaw = (7.0 + lick * 6.0) * on;
            d.lids = d.lids.max(0.55 * on);
        }
        Act::Roar | Act::Howl | Act::Fire | Act::Cheer => {
            // Bufa: arquea el lomo, orejas atrás y colmillos.
            let pull = during(t, 0.0, 0.5, 0.2);
            let on = during(t, 0.34, m.long - 0.1, 0.14);
            let shake = (t * 74.0).sin() * on;
            sit(&mut d, 58.0 + 10.0 * on, 0.7 * on);
            see(&mut d, 0.0);
            d.neck[0] += -12.0 * pull + 10.0 * on;
            d.head[0] += 12.0 * pull - 14.0 * on + shake;
            d.jaw = 42.0 * on;
            d.ears = [-38.0 * (on + pull).min(1.0); 2];
            d.loose[0] = Some([-74.0 * on - 10.0, -96.0 * on + shake * 3.0 - 6.0, -60.0 * on]);
            d.tail = Sway { lift: 70.0, curl: 60.0 * on, wave: 12.0, beat: t * 9.0, ..d.tail };
            (wrap, fold, spread) = (wrap - 26.0 * on, fold - 14.0 * on, spread + 0.4 * on);
        }
        Act::Shake => {
            sit(&mut d, 52.0, 0.0);
            let on = during(t, 0.0, m.long, 0.2);
            let w = t * 46.0;
            d.roll = 9.0 * w.sin() * on;
            see(&mut d, 0.0);
            d.head[2] -= 24.0 * (w - 0.9).sin() * on;
            d.ears = [32.0 * (w - 1.6).sin() * on, -32.0 * (w - 1.6).sin() * on];
            d.lids = d.lids.max(on);
            wrap += 16.0 * (w - 1.2).sin() * on;
        }
        Act::Flutter | Act::Stretch => {
            // Se ahueca la capa.
            sit(&mut d, 60.0, 0.0);
            let on = during(t, 0.0, m.long, 0.35);
            see(&mut d, 0.5);
            (wrap, fold, spread) = (wrap - 34.0 * on + 9.0 * (t * 16.0).sin() * on, fold - 16.0 * on, spread + 0.45 * on);
            fall = std::array::from_fn(|i| fall[i] + [2.0, 8.0, 16.0, 26.0][i] * on * (0.7 + 0.3 * (t * 16.0 - i as f32 * 0.8).sin()));
        }
        Act::Sleep | Act::Lie => {
            // Hecho un ovillo bajo la capa.
            let deep = ((c * 1.2).sin() + 1.0) * 0.5;
            (d.pitch, d.roll, d.yaw, d.rear) = (-6.0, 4.0, 0.0, [4.0, 24.0]);
            d.y = b.belly + 0.25 - b.core[1] + deep * 0.4;
            d.loose = [Some([46.0, -86.0, -4.0]), Some([40.0, -84.0, -4.0]), Some([-74.0, 70.0, 0.0]), Some([-74.0, 70.0, 0.0])];
            d.flat = true;
            (d.neck, d.arch) = ([24.0 - deep * 2.0, -46.0], -6.0);
            d.head = [6.0 + deep * 3.0, -30.0, 12.0];
            d.lids = 1.0;
            d.tail = Sway { side: 34.0, wind: 158.0 + deep * 9.0, wave: 3.0, beat: c * 1.2, late: 0.5, ..Default::default() };
            fall = [-3.0, -7.0, -48.0, -60.0];
            (wrap, fold) = (62.0, 20.0);
        }
        Act::Star => {
            // Se pone en pie envuelto en la capa: solo se le ven los ojos. Y la abre
            // de golpe, con los brazos en alto.
            let up = during(t, 0.0, m.long - 0.3, 0.75);
            let shut = during(t, 0.15, 2.36, 0.62);
            let shut = if t > 1.5 { 1.0 - ease(2.26, 2.4, t) } else { shut };
            let open = ease(2.28, 2.44, t) * (1.0 - ease(3.5, m.long, t));
            let shake = (t * 70.0).sin() * open * (1.0 - ease(3.1, 3.6, t));
            sit(&mut d, 54.0 + 28.0 * up, 2.5 * up + 0.5 * open);
            see(&mut d, 1.0 - up);
            d.neck[0] += 12.0 * shut - 12.0 * open;
            d.head[0] += 9.0 * shut - 15.0 * open + shake;
            d.head[2] += shake * 1.2;
            d.jaw = 40.0 * open;
            d.lids = d.lids.max(0.42 * shut);
            d.ears = [-30.0 * shut - 12.0 * open; 2];
            // Los brazos, pegados al pecho por dentro; luego, zarpas arriba.
            let arm = |k: f32| [-6.0 * up - 104.0 * open - k * 7.0 * open, -10.0 * up - 124.0 * open + shake * 4.0, -20.0 * up - 96.0 * open + shake * 6.0];
            (d.loose[0], d.loose[1]) = (Some(arm(0.0)), Some(arm(1.0)));
            d.tail = Sway { lift: 60.0, side: 20.0, wind: 60.0, wave: 8.0 + 6.0 * open, beat: t * 6.0, late: 0.7, ripple: 5.0, curl: 30.0 };
            let blow = |i: usize| [0.0, 6.0, 14.0, 24.0][i] * open * (1.0 + 0.4 * (t * 9.0 - i as f32 * 0.9).sin());
            fall = std::array::from_fn(|i| [-54.0 - 27.0 * up, -58.0 - 23.0 * up, -76.0 - 6.0 * up, -80.0][i] + ripple(i, 2.0) + blow(i));
            wrap = wrap + (77.0 - wrap) * shut - (wrap + 6.0) * open;
            fold = fold + (76.0 - fold) * shut - (fold + 6.0) * open;
            spread = spread + (1.0 - spread) * shut.max(open);
            star = ease(2.3, 4.3, t);
            tall = up;
        }
        _ => {
            sit(&mut d, 54.0 - low * 15.0, 0.0);
            see(&mut d, 1.0);
            d.ears = d.ears.map(|e| e - low * 24.0);
        }
    }
    let shut = [wrap, fold, m.lean[1].x * 0.6 + (c * 1.1).sin() * 2.0, spread];
    let finish = |d: &mut Draft, fall: [f32; 4], [a, b2, sway, wide]: [f32; 4], floor: bool| {
        let f = drapes(b, d, fall, floor);
        d.wing = [f[0], f[1], f[2], f[3], a, b2, sway * 0.4, wide.clamp(0.05, 1.0)];
        let mut out = b.finish(d, m);
        out[STAR] = star;
        out
    };
    let mut ground = finish(&mut d, fall, shut, true);
    if !matches!(m.act, Act::Sleep | Act::Lie) {
        let flick = (c * 2.3).sin() * 9.0 + (c * 0.9).sin().powi(3) * 20.0;
        let bristle = if matches!(m.act, Act::Roar | Act::Howl | Act::Fire | Act::Cheer) { during(t, 0.1, m.long, 0.3) } else { 0.0 };
        let up = tall.max(bristle);
        let low = [[-20.0, 62.0], [-8.0, 92.0], [0.0, 118.0], [0.0, 158.0], [2.0, 184.0], [5.0, 206.0], [11.0, 226.0], [20.0, 246.0]];
        let high = [[-10.0, 70.0], [0.0, 86.0], [24.0, 92.0], [50.0, 92.0], [70.0, 88.0], [82.0, 84.0], [70.0, 100.0], [46.0, 120.0]];
        let lash = (t * 9.0).sin() * 10.0 * up;
        let want = std::array::from_fn(|i| {
            let u = (i as f32 / 7.0).powi(2);
            [low[i][0] + (high[i][0] - low[i][0]) * up + (c * 1.7).sin() * 5.0 * u, low[i][1] + (high[i][1] - low[i][1]) * up + (flick + lash) * u]
        });
        coil(&mut ground, &d, want);
    }
    if fly < 0.01 {
        return ground;
    }

    // En el aire: de pie, los brazos por delante y las patas colgando; al correr se
    // tumba y la capa se le va hacia atrás. Al bajar, la capa hace de paracaídas.
    let hover = 1.0 - ease(1.2, 5.2, v);
    let drop = ease(0.35, 1.5, -m.climb);
    let mut up = alive(b, m, 1.0, 0.0);
    up.y = (c * 2.1).sin() * 0.8 + (c * 0.9).sin() * 0.5;
    up.pitch = (-76.0 * hover - 30.0 * (1.0 - hover) - m.climb.max(0.0) * 3.0 - m.lean[0].x * 0.35).clamp(-94.0, 8.0) + (c * 1.7).sin() * 3.0;
    up.roll = (-m.spin * 0.12 - m.lean[1].x * 0.7).clamp(-36.0, 36.0) + (c * 1.1).sin() * 3.0;
    up.rear = [6.0 * hover + (c * 1.7 - 0.8).sin() * 4.0, (c * 1.3).sin() * 4.0];
    up.neck = [(c * 1.7 - 0.5).sin() * 3.0, (c * 0.9).sin() * 5.0 * hover];
    up.arch = 4.0;
    look(&mut up, m, 0.9, 0.0);
    let sway = (m.lean[0].x * 1.4).clamp(-20.0, 20.0);
    let own = |k: f32| (c * 2.1 + k).sin() * 7.0 + sway * 0.4;
    up.loose = [
        Some([-70.0 + 10.0 * hover + own(0.0), -96.0 + own(-0.6) * 1.3, -84.0 + own(-1.2) * 1.5]),
        Some([-60.0 + 16.0 * hover + own(1.7), -82.0 + own(1.1) * 1.3, -70.0 + own(0.5) * 1.5]),
        Some([12.0 * hover + 52.0 * (1.0 - hover) + own(3.0), 30.0 * hover + 74.0 * (1.0 - hover) + own(2.4) * 1.3, 52.0 + 40.0 * (1.0 - hover) + own(1.8)]),
        Some([-6.0 * hover + 44.0 * (1.0 - hover) + own(4.4), 20.0 * hover + 68.0 * (1.0 - hover) + own(3.8) * 1.3, 46.0 + 40.0 * (1.0 - hover) + own(3.2)]),
    ];
    up.tail = Sway { lift: 4.0 + 14.0 * hover, wave: 11.0, beat: m.wag, late: 0.68, ripple: 7.0, curl: 26.0 * hover + (c * 0.7).sin() * 14.0, ..Default::default() };
    up.ears = up.ears.map(|e| e - 16.0 * (1.0 - hover));
    if matches!(m.act, Act::Roar | Act::Howl | Act::Cheer | Act::Fire) {
        let on = during(t, 0.3, m.long - 0.1, 0.16);
        up.jaw = 42.0 * on;
        up.head[0] -= 12.0 * on;
        up.ears = [-36.0 * on; 2];
    }
    // La voltereta: se estira, se hace una bola con las rodillas en el pecho y al salir
    // abre los brazos. El cuerpo lo gira todo de una pieza; la capa se queda atrás.
    let flip = m.flip().unwrap_or_default();
    if m.act == Act::Loop {
        let ball = [[-64.0, -142.0, -118.0], [-56.0, -134.0, -110.0], [-104.0, 26.0, -12.0], [-96.0, 32.0, -6.0]];
        let wide = [[-122.0, -146.0, -120.0], [-116.0, -140.0, -114.0], [-14.0, 16.0, 40.0], [16.0, 34.0, 54.0]];
        for (i, limb) in up.loose.iter_mut().flatten().enumerate() {
            *limb = std::array::from_fn(|k| limb[k] + (ball[i][k] - limb[k]) * flip.tuck + (wide[i][k] - limb[k]) * flip.open * (1.0 - flip.tuck));
        }
        up.neck[0] += 22.0 * flip.tuck - 8.0 * flip.open;
        up.head[0] += 10.0 * flip.tuck;
        up.tail.curl += 40.0 * flip.tuck;
        up.ears = up.ears.map(|e| e - 26.0 * flip.tuck);
        up.jaw = up.jaw.max(20.0 * flip.open);
    }
    let rush: [f32; 4] = std::array::from_fn(|i| flip.rush(0.05 * i as f32));
    let wind = 1.0 + (1.0 - hover) * 0.7;
    let wave = |i: usize| (c * 5.6 - i as f32 * 1.05).sin() * [2.0, 6.0, 9.0, 12.0][i] * wind;
    let trail: [f32; 4] = std::array::from_fn(|i| {
        let calm = [-82.0, -79.0, -73.0, -64.0][i];
        let fast = [-36.0, -20.0, -10.0, -4.0][i];
        fast + (calm - fast) * hover + [22.0, 44.0, 54.0, 48.0][i] * drop.max(flip.open * 0.6) - (m.climb.max(0.0) * 5.0).min(20.0) * (1.0 - flip.level) + wave(i) + [14.0, 30.0, 46.0, 58.0][i] * rush[i]
    });
    let loose = drop.max(rush[1]).max(flip.open * 0.7);
    let billow = [30.0 - 22.0 * loose + (c * 4.2 - 0.8).sin() * 7.0 * wind, 18.0 - 12.0 * loose + (c * 4.2 - 1.6).sin() * 9.0 * wind, m.lean[1].x * 1.2 + (c * 1.9).sin() * 5.0, 0.5 + 0.4 * loose];
    let air = finish(&mut up, trail, billow, false);
    let mut out: Pose = std::array::from_fn(|i| ground[i] + (air[i] - ground[i]) * fly);
    out[TURN] = air[TURN];
    out
}

// --- el tirano: dos patas grandes, dos bracitos y una cola de contrapeso ---

pub(super) fn rex(b: &Beast, m: &Brain) -> Pose {
    let (t, c) = (m.since, m.clock);
    let v = m.gait[0];
    let fly = m.fly.x.clamp(0.0, 1.0);
    let feet_v = v.max(m.gait[1]);
    let (go, run) = (ease(0.1, 0.8, feet_v), ease(2.6, 5.4, v));
    let calm = 1.0 - go;
    let beat = m.stride * TAU;
    let twice = beat * 2.0;
    let breath = (c * 1.9).sin();
    let lead = (m.spin * 0.055).clamp(-24.0, 24.0);

    let mut d = alive(b, m, go, run);
    let low = m.crouch.x.clamp(0.0, 1.0);
    d.y -= low * b.legs() * 0.2;
    d.pitch += low * 9.0;
    d.neck[0] -= low * 6.0;
    // Todo el cuerpo gira sobre las caderas: la cola compensa a la cabeza.
    d.y += go * ((1.0 - run) * 0.45 * (twice + 0.4).cos() + run * 1.15 * (twice + 2.4).sin());
    d.pitch += go * (2.0 + run * 5.0 + 2.6 * (twice + 1.2).sin());
    d.roll += go * 4.2 * beat.cos();
    d.yaw += go * 6.5 * (beat + 0.5).sin() * (1.0 - run * 0.4);
    d.rear[1] -= lead * 0.2;
    // La cabeza va por delante de cada paso, como en las aves grandes.
    d.neck[0] += go * (6.5 * (twice + 0.6).sin() - run * 8.0);
    d.arch += go * 5.0 * (twice - 0.4).sin();
    d.jaw += go * run * (5.0 + 4.0 * twice.sin()) + breath.max(0.0) * 2.0 * calm;
    d.tail.side = -go * 24.0 * (beat + 0.5).sin();
    d.tail.lift = run * 9.0 - 2.0 * go * (twice + 0.5).sin();

    let duty = 0.6 - run * 0.2;
    let long = (feet_v * duty / m.steps(feet_v) * PIXELS / b.size).min(b.legs() * 1.35);
    let lift = (1.9 + run * 2.6) * go;
    for (i, off) in [(2, 0.0), (3, 0.5)] {
        let [f, y, toe] = cycle(m.stride + off, duty);
        // Parado, cambia el peso y da un pasito de vez en cuando.
        let own = if i == 2 { 0.7 } else { -0.7 };
        let tap = (c * 0.31 + if i == 2 { 0.0 } else { 0.5 }).fract();
        let tap = (ease(0.86, 0.9, tap) - ease(0.93, 0.97, tap)) * calm;
        d.feet[i] = [b.hind[0] + own * calm + f * long, y * lift + tap * 0.9, toe * go * 1.15 + tap * 16.0];
    }
    // Bracitos: cuelgan, se menean con el paso y los dedos dan tirones.
    let twitch = |k: f32| {
        let on = ((c * 0.7 + k).sin() - 0.72).max(0.0) * 3.4;
        (c * 23.0).sin() * 9.0 * on
    };
    let arm = |k: f32, swing: f32| Some([34.0 + swing * 12.0 * go + breath * 3.0, -58.0 + swing * 16.0 * go + twitch(k), -34.0 + twitch(k + 1.0) * 1.6 + breath * 4.0]);
    d.loose[0] = arm(0.0, (twice + 0.7).sin());
    d.loose[1] = arm(2.4, (twice + 1.5).sin());

    let leap = m.leap.x.clamp(0.0, 1.0);
    if leap > 0.01 {
        let up = (m.climb / 6.0).clamp(-1.0, 1.0) * leap;
        d.pitch -= up * 15.0;
        for (i, to) in [(2, [b.hind[0] + 2.6 + up, 2.6, 30.0]), (3, [b.hind[0] - 2.4 - up * 1.8, 1.8, 48.0])] {
            d.feet[i] = std::array::from_fn(|k| d.feet[i][k] + (to[k] - d.feet[i][k]) * leap);
        }
    }
    let see = |d: &mut Draft, share: f32| look(d, m, share, go);
    // Echado: las patas plegadas bajo el cuerpo y el pie entero en el suelo.
    let lie = |d: &mut Draft| {
        d.y = b.belly + 0.3 - b.core[1] + breath * 0.22;
        (d.pitch, d.roll, d.yaw, d.rear) = (0.0, 0.0, 0.0, [0.0, 0.0]);
        for i in [2, 3] {
            d.loose[i] = Some([-66.0, 62.0, -84.0]);
        }
        d.flat = true;
        d.loose[0] = Some([20.0, -80.0, -70.0]);
        d.loose[1] = Some([24.0, -76.0, -66.0]);
        d.tail = Sway { side: 18.0, wind: 74.0 + (c * 0.41).sin() * 24.0, wave: 6.0, beat: m.wag, late: 0.8, ripple: 3.0, ..Default::default() };
    };

    let mut star = [0.0; 3];
    match m.act {
        _ if m.air || m.on_the_move() => {
            see(&mut d, 1.0);
            star = blast(&mut d, m);
            d.shout(m);
        }
        Act::Star if m.doing(Star::Blaze) => {
            // Coge aire con una pata en vilo; la clava y suelta el chorro, de lado a
            // lado.
            let pull = during(t, 0.0, 0.92, 0.3);
            let on = during(t, 0.86, m.long - 0.2, 0.16);
            let hit = ease(0.82, 0.88, t) * (1.0 - ease(0.88, 1.6, t));
            let kick = (t * 31.0).sin() * on;
            d.feet[2] = [d.feet[2][0] + 2.8 * during(t, 0.05, m.long, 0.5), 4.4 * pull, 24.0 * pull];
            d.feet[3][0] -= 2.0 * pull.max(on);
            d.y += 0.9 * pull - 1.8 * hit - 1.0 * on;
            d.pitch = -15.0 * pull + 9.0 * on + kick * 0.7;
            see(&mut d, 0.0);
            star = blast(&mut d, m);
            let grab = pull.max(on);
            d.loose[0] = Some([10.0 - 26.0 * grab, -70.0 - 18.0 * grab + kick * 3.0, -60.0]);
            d.loose[1] = Some([14.0 - 26.0 * grab, -66.0 - 18.0 * grab - kick * 3.0, -56.0]);
            d.tail = Sway { lift: 14.0 * on - 12.0 * pull, wave: 8.0 + 8.0 * on, beat: t * 7.0, late: 0.6, ripple: 5.0, ..d.tail };
        }
        Act::Star if m.doing(Star::Venom) => {
            // Se echa atrás, escupe con todo el cuerpo y se relame viendo cómo quema.
            let (pull, hit) = (during(t, 0.0, 0.66, 0.26), during(t, 0.58, 1.05, 0.12));
            let smug = during(t, 1.3, m.long, 0.3);
            d.feet[2][0] += 2.2 * pull.max(hit);
            d.feet[3][0] -= 1.8 * pull.max(hit);
            d.y -= 1.4 * pull + 0.5 * hit;
            d.pitch = -11.0 * pull + 12.0 * hit;
            see(&mut d, 0.0);
            star = blast(&mut d, m);
            d.head[2] += 13.0 * (t * 4.2).sin() * smug;
            d.neck[0] += 9.0 * smug;
            d.jaw = d.jaw.max((9.0 + 9.0 * (t * 9.0).sin()) * smug);
            d.tail = Sway { lift: 15.0 * hit - 9.0 * pull, wave: 10.0, beat: t * 6.0, late: 0.6, ripple: 5.0, ..d.tail };
        }
        Act::Sit | Act::Lie => {
            lie(&mut d);
            see(&mut d, 1.0);
        }
        Act::Sleep => {
            lie(&mut d);
            let deep = ((c * 1.3).sin() + 1.0) * 0.5;
            d.y += deep * 0.8;
            (d.neck, d.arch) = ([40.0 - deep * 5.0, -58.0], -4.0);
            d.head = [4.0 + deep * 4.0, -40.0, 10.0];
            // La punta va cuando el pecho se para: nunca está quieto del todo.
            d.tail = Sway { side: 36.0, wind: 150.0 + deep * 8.0, wave: 4.4, beat: c * 1.3 + 1.57, late: 0.25, ..Default::default() };
            d.lids = 1.0;
        }
        Act::Roar | Act::Fire => {
            // Se planta, echa la cabeza atrás y ruge hacia delante con todo.
            let pull = during(t, 0.0, 0.55, 0.22);
            let on = during(t, 0.38, m.long - 0.1, 0.15);
            let shake = (t * 74.0).sin() * on;
            d.y -= 1.5 * on;
            d.pitch = -17.0 * pull + 10.0 * on + shake * 0.8;
            d.feet[2][0] += 2.4 * (on + pull).min(1.0);
            d.feet[3][0] -= 2.2 * (on + pull).min(1.0);
            see(&mut d, 0.0);
            d.neck[0] += -34.0 * pull + 12.0 * on;
            d.arch += 12.0 * pull - 9.0 * on;
            d.head[0] += 16.0 * pull - 13.0 * on + shake * 1.4;
            d.head[2] += shake * 1.6;
            d.jaw = 47.0 * on;
            let grab = (on + pull).min(1.0);
            d.loose[0] = Some([10.0 - 26.0 * grab, -70.0 - 18.0 * grab + shake * 3.0, -60.0]);
            d.loose[1] = Some([14.0 - 26.0 * grab, -66.0 - 18.0 * grab - shake * 3.0, -56.0]);
            d.tail = Sway { lift: 16.0 * on - 12.0 * pull, wave: 8.0 + 10.0 * on, beat: t * 8.0, late: 0.6, ripple: 5.0, ..d.tail };
            if m.act == Act::Fire {
                d.fire = during(t, 0.5, m.long - 0.15, 0.14);
                d.neck[1] += 23.0 * ((t - 0.5) * 3.2).sin() * on;
            }
        }
        Act::Stomp => {
            // Sube una pata y la clava: tiembla todo él.
            let up = during(t, 0.08, 0.74, 0.3);
            let hit = ease(0.7, 0.76, t) * (1.0 - ease(0.76, 1.5, t));
            d.feet[2] = [b.hind[0] + 2.8 * ease(0.0, 0.5, t), 4.6 * up, 26.0 * up];
            d.feet[3][0] -= 1.2;
            d.roll = -8.0 * up + 5.0 * hit * (t * 40.0).cos();
            d.y += 0.8 * up - 2.0 * hit;
            d.pitch = -8.0 * up + 9.0 * hit;
            see(&mut d, 0.0);
            d.head[0] += 12.0 * up - 6.0 * hit;
            d.jaw = 30.0 * hit + 4.0;
            d.tail.lift -= 18.0 * hit;
        }
        Act::Sniff => {
            let on = during(t, 0.0, m.long, 0.5);
            let side = (t * 2.1).sin();
            d.pitch = 20.0 * on;
            d.y -= 1.4 * on;
            see(&mut d, 0.0);
            d.neck = [34.0 * on, 24.0 * side * on];
            d.arch = 11.0 * on;
            d.head[0] = (6.0 + (t * 18.0).sin() * 3.0) * on;
            d.head[1] = 14.0 * (t * 2.1 + 0.7).sin() * on;
            d.tail.lift = 18.0 * on;
        }
        Act::Scratch => {
            // Quiere rascarse el hocico y no llega con esos bracitos.
            let on = during(t, 0.1, m.long, 0.3);
            let w = (t * 26.0).sin();
            see(&mut d, 0.0);
            d.neck[0] += 26.0 * on;
            d.head[0] += 38.0 * on;
            d.head[2] += (20.0 + w * 2.0) * on;
            d.loose[0] = Some([-44.0 * on + 20.0, -118.0 + w * 26.0 * on, -140.0 + w * 20.0 * on]);
            d.lids = d.lids.max(on * 0.6);
        }
        Act::Stretch => {
            let on = during(t, 0.0, m.long, 0.7);
            d.pitch = 9.0 * on;
            d.y -= 1.2 * on;
            d.feet[3] = [b.hind[0] - 6.0 * on, 0.3 * on, 30.0 * on];
            see(&mut d, 0.0);
            d.neck[0] += 12.0 * on;
            d.jaw = 34.0 * during(t, 0.7, 1.9, 0.4);
            d.lids = d.lids.max(on * 0.7);
            d.tail.lift = 10.0 * on;
        }
        Act::Shake => {
            let on = during(t, 0.0, m.long, 0.22);
            let w = t * 42.0;
            d.roll = 10.0 * w.sin() * on;
            see(&mut d, 0.0);
            d.neck[1] += 18.0 * (w - 0.6).sin() * on;
            d.head[2] -= 24.0 * (w - 1.0).sin() * on;
            d.tail = Sway { wave: 14.0 * on + 3.0, beat: w - 1.4, late: 0.55, ..d.tail };
            d.lids = d.lids.max(on);
        }
        Act::Pounce => {
            // Agazapado, salta y muerde.
            let low = during(t, 0.0, 0.85, 0.25);
            let bite = during(t, 0.95, m.long, 0.14);
            d.y -= 2.8 * low + 1.2 * bite;
            d.pitch = 13.0 * low + 12.0 * bite;
            see(&mut d, 0.0);
            d.neck[0] += -16.0 * low + 22.0 * bite;
            d.jaw = 40.0 * during(t, 0.82, 1.22, 0.12);
            d.head[1] += 22.0 * (t * 24.0).sin() * during(t, 1.2, m.long, 0.12);
            d.tail = Sway { wave: 6.0 + 9.0 * low, beat: t * 8.0, late: 0.6, lift: 14.0 * low, ..d.tail };
        }
        Act::Chase => {
            let on = during(t, 0.0, m.long, 0.4);
            see(&mut d, 0.0);
            d.neck[1] = 52.0 * on;
            d.head[1] = 26.0 * on;
            d.tail.side = -52.0 * on;
            d.tail.wind = -80.0 * on;
            d.jaw = 10.0 + (t * 14.0).sin() * 8.0;
        }
        Act::Cheer => {
            see(&mut d, 0.0);
            d.neck[0] -= 20.0;
            d.jaw = 26.0 + (t * 20.0).sin() * 8.0;
            d.tail = Sway { wave: 15.0, beat: t * 13.0, late: 0.55, lift: 18.0, ..d.tail };
        }
        _ => see(&mut d, 1.0),
    }

    let mut out = b.landed(&d, m);
    out[STAR..STAR + 3].copy_from_slice(&star);
    if fly < 0.01 {
        return out;
    }
    // Contigo por el aire o por el agua: tumbado, pataleando y con la cola de timón.
    let kick = c * 9.0;
    let mut up = alive(b, m, 1.0, 0.0);
    up.y = (kick * 2.0).sin() * 0.4 + (c * 1.7).sin() * 0.4;
    up.pitch = (4.0 - m.climb * 3.6 - m.lean[0].x * 0.35).clamp(-40.0, 36.0) + (kick * 2.0 + 0.8).sin() * 2.0;
    up.roll = (-m.spin * 0.1 - m.lean[1].x * 0.6).clamp(-32.0, 32.0) + kick.cos() * 3.5;
    up.yaw = kick.sin() * 4.0;
    up.neck = [-12.0 + (kick * 2.0 - 0.4).sin() * 2.5, (c * 0.9).sin() * 6.0];
    up.arch = 5.0 + (kick * 2.0 - 0.9).sin() * 2.0;
    look(&mut up, m, 0.9, 0.0);
    let shot = blast(&mut up, m);
    up.shout(m);
    let back = |k: f32| {
        let (sin, cos) = (kick + k).sin_cos();
        [8.0 + sin * 34.0, 58.0 - cos * 30.0, 22.0 + (kick + k - 0.7).sin() * 22.0]
    };
    up.loose = [arm(0.0, (kick + 0.4).sin()), arm(2.4, (kick + 1.9).sin()), Some(back(0.0)), Some(back(PI))];
    up.tail = Sway { lift: -up.pitch * 0.5 + 4.0, side: -kick.sin() * 9.0, wave: 9.0, beat: m.wag, late: 0.66, ripple: 5.0, ..Default::default() };
    let air = b.finish(&up, m);
    let fire = out[FIRE].max(air[FIRE]);
    for i in 0..COUNT {
        out[i] += (air[i] - out[i]) * fly;
    }
    out[FIRE] = fire;
    out[STAR..STAR + 3].copy_from_slice(&shot);
    out
}

// --- la cobra: medio cuerpo erguido y la cola barriendo el suelo ---

pub(super) fn cobra(b: &Beast, m: &Brain) -> Pose {
    let (t, c) = (m.since, m.clock);
    let v = m.gait[0];
    let go = ease(0.1, 0.9, v.max(m.gait[1]));
    let run = ease(2.6, 5.6, v);
    let calm = 1.0 - go;
    let lead = (m.spin * 0.06).clamp(-28.0, 28.0);
    let gaze = [m.gaze[0].x, m.gaze[1].x];
    let away = m.leap.x.max(m.fly.x).clamp(0.0, 1.0);
    let stoop = (run * 0.85 + go * 0.15).max(m.crouch.x.clamp(0.0, 1.0) * 0.8);
    let wave = m.wag * 1.6;
    let mut out = [0.0; COUNT];
    // Lo que se inclina cada trozo desde la vertical, hacia delante, y lo que se
    // dobla hacia un lado. Quieta se mece como hipnotizando; al correr se agacha.
    let (tall, low) = ([66.0, 15.0, -15.0, -10.0, 31.0], [80.0, 50.0, 20.0, 10.0, 42.0]);
    // La fina se curva más: una S de verdad, también de frente.
    let tall: [f32; RAISED] = std::array::from_fn(|i| tall[i] + ([80.0, 32.0, -32.0, -28.0, 34.0][i] - tall[i]) * b.coil);
    let bow: [f32; RAISED] = [6.0, 9.0, -8.0, -12.0, 3.0].map(|v| v * b.coil * calm);
    let mut up: [f32; RAISED] = std::array::from_fn(|i| {
        let k = i as f32;
        tall[i] + (low[i] - tall[i]) * stoop + (c * 1.13 - k * 0.7).sin() * (1.5 + k * 1.3) - m.lean[0].x * 0.5 * k
    });
    let mut side: [f32; RAISED] = std::array::from_fn(|i| {
        let k = i as f32;
        (c * 0.87 - k * 0.62).sin() * (3.0 + k * 1.6) * calm + (wave - k * 0.75).sin() * 11.0 * go - lead * 0.16 + bow[i]
    });
    let mut head = [gaze[1] * 0.8 + (c * 1.13 - 3.4).sin() * 3.0, gaze[0] * 0.75 + lead * 0.7, (c * 0.6).sin() * 5.0 * calm];
    // La lengua sale a tirones cada pocos segundos.
    let taste = ((c * 0.83).sin() * 1.6 - 0.55).clamp(0.0, 1.0);
    let mut tongue = taste * (0.72 + 0.28 * (c * 27.0).sin());
    let mut jaw = 1.0 + taste * 11.0;
    let mut hood = 0.42 + (c * 1.13).sin() * 0.1 - stoop * 0.35;
    let mut ring = false;
    let mut tail = Sway { beat: wave, late: 0.95, wave: b.wag * (17.0 + 8.0 * go + (c * 0.4).sin() * 5.0), ripple: 1.5, curl: 40.0 * b.coil * calm, ..Default::default() };
    out[BODY_Y] = -m.thud * 1.0;
    out[BODY_W] = gaze[0] * 0.14 * calm;
    match m.act {
        Act::Star if m.doing(Star::Hiss) => {
            // Se recoge, el neón le sube por el cuello y al llegar arriba suelta el
            // bufido con la boca abierta de par en par.
            let coil = during(t, 0.0, 1.05, 0.5);
            let on = during(t, 0.92, m.long - 0.1, 0.14);
            for ((u, back), out) in up.iter_mut().zip([-14.0, -20.0, -16.0, -6.0, 14.0]).zip([2.0, 9.0, 12.0, 8.0, -4.0]) {
                *u += back * coil + out * on;
            }
            side = side.map(|s| s * (1.0 - on.max(coil) * 0.6));
            let shake = (t * 62.0).sin() * on;
            head = [head[0] - 4.0 * coil - 15.0 * on + shake * 1.4, head[1] * (1.0 - on), shake * 1.6];
            jaw = 52.0 * on;
            tongue = on * (0.75 + 0.25 * (t * 33.0).sin());
            hood = 1.0;
            tail = Sway { wave: 26.0 + 8.0 * on, beat: t * 4.6 + wave, late: 0.8, ripple: 2.0, ..tail };
            out[STAR] = 8.4 * ease(0.1, 1.1, t);
            out[STAR + 1] = on;
            // Los aros se apagan antes de acabar: al volver a su postura no bajan otra vez.
            out[STAR + 2] = during(t, 0.0, 1.5, 0.08);
        }
        _ if m.air || m.on_the_move() => {
            // A la carrera también abre la capucha y bufa.
            if m.act == Act::Roar {
                let on = during(t, 0.1, m.long - 0.1, 0.2);
                up[3] -= 9.0 * on;
                (head[0], jaw, tongue) = (head[0] - 11.0 * on, 44.0 * on, on);
                hood = hood + (1.0 - hood) * on;
            }
        }
        Act::Star if m.doing(Star::Dance) => {
            // Hipnotiza: se yergue, abre la capucha y se mece despacio, sin dejar de
            // mirarte; las espirales no paran de girar.
            let on = during(t, 0.0, m.long, 0.7);
            for i in 0..RAISED {
                let k = i as f32;
                let to = [40.0, 4.0, -12.0, -10.0, 26.0][i];
                up[i] += (to - up[i]) * on * 0.8 + 6.0 * (t * 3.0 - k * 0.6).sin() * on;
                side[i] = side[i] * (1.0 - on) + [16.0, 15.0, 8.0, -6.0, -16.0][i] * (t * 2.05).sin() * on;
            }
            // La cabeza se queda derecha mientras el cuello va y viene.
            head = [head[0] * (1.0 - on) + 3.0 * (t * 4.1).cos() * on, head[1] * (1.0 - on), -17.0 * (t * 2.05).sin() * on];
            hood = hood + (1.0 - hood) * on;
            let flick = ((t * 1.02).sin() * 2.4 - 1.4).clamp(0.0, 1.0) * on;
            (tongue, jaw) = (flick * (0.7 + 0.3 * (t * 29.0).sin()), 2.0 + 12.0 * flick);
            tail = Sway { wave: 12.0, beat: t * 2.05, late: 0.7, ripple: 2.0, curl: 24.0 * on, ..tail };
            out[STAR] = during(t, 0.7, m.long - 0.5, 0.4);
        }
        Act::Roar | Act::Fire | Act::Howl => {
            // Se yergue del todo, abre la capucha y bufa.
            let on = during(t, 0.0, m.long, 0.24);
            let hiss = during(t, 0.4, m.long - 0.1, 0.12);
            let shake = (t * 66.0).sin() * hiss;
            for (u, add) in up.iter_mut().zip([-14.0, -12.0, -9.0, -6.0, 8.0]) {
                *u += add * on;
            }
            side = side.map(|s| s * (1.0 - on * 0.7));
            head = [head[0] - 8.0 * hiss + shake, head[1] * 0.5, shake];
            jaw = 52.0 * hiss;
            tongue = hiss * (0.8 + 0.2 * (t * 31.0).sin());
            hood = hood + (1.0 - hood) * on;
            tail = Sway { wave: 9.0, ripple: 4.0 * on, beat: t * 9.0, ..tail };
        }
        Act::Strike | Act::Pounce => {
            // Se echa atrás como un muelle y muerde de un latigazo.
            let when = if m.act == Act::Strike { 0.74 } else { 0.9 };
            let pull = during(t, 0.0, when + 0.04, 0.42);
            let hit = ease(when, when + 0.09, t) * (1.0 - ease(when + 0.22, m.long, t));
            for ((u, back), to) in up.iter_mut().zip([4.0, -20.0, -24.0, -12.0, 34.0]).zip([84.0, 74.0, 66.0, 62.0, 74.0]) {
                *u += back * pull;
                *u += (to - *u) * hit;
            }
            side = side.map(|s| s * (1.0 - pull.max(hit)));
            head = [-6.0 * pull + 8.0 * hit, 0.0, 0.0];
            jaw = 12.0 * pull + 62.0 * during(t, when - 0.04, when + 0.2, 0.05);
            tongue = 0.0;
            hood = 0.9;
            tail.wave = 26.0;
        }
        Act::Sniff | Act::Peck => {
            // Prueba el suelo con la lengua, de un lado a otro.
            let on = during(t, 0.0, m.long, 0.5);
            for (u, to) in up.iter_mut().zip([80.0, 69.0, 65.0, 76.0, 90.0]) {
                *u += (to - *u) * on;
            }
            for (i, s) in side.iter_mut().enumerate() {
                *s += 13.0 * (t * 2.1 - i as f32 * 0.4).sin() * on;
            }
            tongue = on * (0.6 + 0.4 * (t * 24.0).sin());
            head[0] = 6.0 * on;
            hood *= 1.0 - on;
        }
        Act::Flutter | Act::Cheer => {
            // Baila: dibuja ochos con la cabeza.
            let on = during(t, 0.0, m.long, 0.3);
            for i in 0..RAISED {
                let k = i as f32;
                side[i] += 15.0 * (t * 6.4 - k * 0.7).sin() * on;
                up[i] += 8.0 * (t * 12.8 - k * 0.7).sin() * on;
            }
            head[2] = 20.0 * (t * 6.4 - 3.4).sin() * on;
            (hood, jaw) = (1.0, 14.0 * on);
            tail.wave = 24.0;
        }
        Act::Shake => {
            // La cola en alto, tiritando.
            let on = during(t, 0.0, m.long, 0.2);
            tail = Sway { curl: 74.0 * on, wave: 11.0 * on + 5.0, beat: t * 52.0, late: 1.3, ..tail };
            hood = 1.0;
        }
        Act::Stretch => {
            let on = during(t, 0.0, m.long, 0.7);
            for (u, to) in up.iter_mut().zip([34.0, 0.0, 0.0, -4.0, 6.0]) {
                *u += (to - *u) * on;
            }
            jaw = 44.0 * during(t, 0.8, 1.9, 0.4);
        }
        Act::Sit => {
            // Enroscada y alerta: la cola hace un anillo y el cuello sale del centro.
            ring = true;
            for (i, u) in up.iter_mut().enumerate() {
                let k = i as f32;
                *u = [20.0, -8.0, -20.0, -8.0, 30.0][i] + (c * 1.13 - k * 0.7).sin() * (1.5 + k * 1.4);
            }
            hood = 0.7 + (c * 1.13).sin() * 0.15;
        }
        Act::Lie | Act::Sleep => {
            // Dormida: el cuello da otra vuelta encima del anillo y la cabeza descansa
            // arriba, mirando hacia delante.
            ring = true;
            let deep = ((c * 1.2).sin() + 1.0) * 0.5;
            up = [29.0 - deep * 2.0, 79.0 - deep, 108.0, 117.0, 125.0];
            side = [-42.0, 17.0, 51.0, 56.0, 54.0];
            out[BODY_W] = 178.0;
            let look = if m.act == Act::Sleep { 0.0 } else { gaze[0] * 0.5 };
            head = [32.0 - deep * 3.0, 4.0, 12.0 - look];
            if b.coil > 0.5 {
                // La fina cabe entera sobre su rosca, con la cabeza apoyada en el borde.
                up = [25.9 - deep * 1.6, 91.6, 96.6, 88.4, 86.7];
                side = [-45.0, 57.1, 73.7, 49.9, 89.5];
                out[BODY_W] = -65.2;
                head = [0.3 - deep * 2.0, 1.2, 46.7 - look];
            }
            hood = 0.0;
            if m.act == Act::Sleep {
                (tongue, jaw) = (0.0, 0.0);
            }
        }
        _ => {}
    }
    // En el aire va hacia delante, ondulando de arriba abajo.
    if away > 0.01 {
        let lift = m.climb.clamp(-7.0, 7.0) * 3.4;
        for (i, u) in up.iter_mut().enumerate() {
            let to = [74.0, 52.0, 34.0, 30.0, 58.0][i] - lift + (c * 5.0 - i as f32 * 0.8).sin() * 6.0;
            *u += (to - *u) * away * 0.8;
        }
        tail.ripple += 9.0 * away;
    }
    for i in 0..RAISED {
        out[LEG + i * 2] = up[i] - if i > 0 { up[i - 1] } else { 0.0 };
        out[LEG + i * 2 + 1] = side[i];
    }
    (out[HEAD_P], out[HEAD_W], out[HEAD_R]) = (head[0] - up[RAISED - 1], head[1], head[2]);
    (out[JAW], out[FIRE], out[OPEN]) = (jaw, tongue.clamp(0.0, 1.0), hood.clamp(0.0, 1.0));
    out[LIDS] = if m.act == Act::Sleep { 1.0 } else { m.lids };
    out[TURN] = spun(c * 160.0);
    tail.put(b, &mut out);
    if ring {
        for i in 0..LINKS {
            out[TAIL + i * 2] = 0.0;
            out[TAIL + i * 2 + 1] = [0.0, 95.0, 48.0, 48.0, 48.0, 48.0, 48.0, 48.0][i] + (c * 0.9 - i as f32 * 0.8).sin() * 3.0;
        }
    } else if b.coil > 0.0 {
        // Al parar, la punta de la cola se enrosca; al andar se estira.
        let hold = b.coil * (1.0 - go * 0.9) * (1.0 - away);
        for i in 0..LINKS {
            out[TAIL + i * 2 + 1] += [0.0, 6.0, 12.0, 22.0, 34.0, 46.0, 54.0, 58.0][i] * hold;
        }
    }
    out
}

// --- las de ocho patas ---

/// Dónde está clavado cada pie, en bloques desde los tuyos.
#[derive(Clone, Debug, Default)]
pub(super) struct Feet {
    pub(super) at: [V3; 8],
    from: [V3; 8],
    /// 0 si pisa; si no, cuánto lleva del paso.
    step: [f32; 8],
    /// Cuánto levanta cada pata por gusto, y cuánto quiere.
    up: [f32; 8],
    want: [f32; 8],
    ready: bool,
}
/// Hacia dónde sale cada fila de patas: grados hacia delante.
const SPLAY: [f32; 4] = [52.0, 18.0, -17.0, -50.0];

impl Beast {
    /// La cadera de una pata: fila (de delante a atrás) y lado.
    pub(super) fn hip(&self, i: usize) -> V3 {
        let (row, k) = ((i / 2) as f32 / 3.0, if i % 2 == 0 { 1.0 } else { -1.0 });
        [self.wide[0] * k, self.front[1], -(self.front[0] + (self.hind[0] - self.front[0]) * row)]
    }
}

pub(super) fn crawler(b: &Beast, m: &Brain, feet: &mut Feet) -> Pose {
    let (t, c) = (m.since, m.clock);
    let go = ease(0.1, 0.8, m.gait[0].max(m.gait[1]));
    let breath = (c * 2.0).sin();
    let stings = b.link > 0.0 && b.rise[0] > 30.0;
    let mut out = [0.0; COUNT];
    let lead = (m.spin * 0.05).clamp(-22.0, 22.0);
    let hop = m.leap.x.clamp(0.0, 1.0);
    out[BODY_Y] = breath * 0.2 - m.thud * 1.7 + go * (c * 27.0).sin() * 0.14;
    out[BODY_P] = (-m.lean[0].x * 0.8).clamp(-12.0, 12.0) + (c * 0.8).sin() * 1.4 - hop * (m.climb * 3.0).clamp(-18.0, 18.0);
    out[BODY_R] = (-m.lean[1].x * 0.9).clamp(-12.0, 12.0) + (c * 0.63).sin() * 1.6;
    out[BODY_W] = (c * 0.47).sin() * 3.0 * (1.0 - go);
    out[REAR_P] = 12.0 + breath * 2.0 + (c * 0.7 + 1.0).sin() * 3.0;
    out[REAR_W] = -lead + (c * 0.9).sin() * 4.0;
    (out[HEAD_P], out[HEAD_W]) = (m.gaze[1].x * 0.35, m.gaze[0].x * 0.45 + lead);
    out[LIDS] = m.lids;
    out[TURN] = spun(c * 160.0);
    // Pinzas o palpos: suben, se abren, y muerden.
    let idle = |k: f32| (c * 1.3 + k).sin();
    let clack = ((c * 0.6).sin() - 0.6).max(0.0) * 2.5 * (c * 15.0).sin().abs();
    out[CLAW] = 6.0 + idle(0.0) * 6.0 + go * 6.0;
    out[CLAW + 1] = idle(0.9) * 6.0;
    out[CLAW + 2] = 9.0 + 16.0 * clack;
    out[CLAW + 3] = idle(2.0) * 5.0;
    let mut tail = Sway { beat: m.wag, late: 0.6, wave: 5.5, ripple: 3.5, ..Default::default() };
    // Lo que se levanta cada fila de patas del suelo por gusto.
    let mut raised = [0.0_f32; 8];
    let mut low = 0.0;
    match m.act {
        Act::Star if m.doing(Star::Thread) => {
            // Colgada de su hilo cabeza abajo, delante de tu cara: te mira, te saluda
            // con las patas de delante y vuelve a subir.
            let on = during(t, 0.1, m.long - 0.3, 0.55);
            let greet = during(t, 3.6, 6.1, 0.4);
            let swing = (c * 1.5).sin();
            out[BODY_P] = out[BODY_P] * (1.0 - on) + 80.0 * on;
            out[BODY_R] = out[BODY_R] * (1.0 - on) + swing * 5.0 * on;
            out[BODY_W] = out[BODY_W] * (1.0 - on) + (c * 0.7).sin() * 14.0 * on;
            out[REAR_P] = out[REAR_P] * (1.0 - on) + (4.0 + breath * 2.0) * on;
            out[REAR_W] *= 1.0 - on;
            out[HEAD_P] = out[HEAD_P] * (1.0 - on) - (52.0 + 5.0 * swing) * on;
            out[HEAD_W] *= 1.0 - on * 0.6;
            out[CLAW] += 18.0 * greet;
            out[CLAW + 2] += (14.0 + 12.0 * (t * 13.0).sin()) * greet;
            out[JAW] = 16.0 * greet;
            out[STAR] = during(t, 0.12, m.long - 0.25, 0.3);
            out[STAR + 1] = greet;
            out[STAR + 2] = on;
        }
        _ if m.air || m.on_the_move() => {
            if m.act == Act::Roar {
                let on = during(t, 0.1, m.long - 0.1, 0.2);
                out[BODY_P] -= 9.0 * on;
                (out[JAW], out[CLAW], out[CLAW + 1]) = (30.0 * on, 34.0 * on, 20.0 * on);
                out[CLAW + 2] = 28.0 * on * (0.55 + 0.45 * (t * 13.0).sin());
            }
        }
        Act::Roar | Act::Fire => {
            // Amenaza: se yergue y abre los brazos.
            let on = during(t, 0.0, m.long, 0.24);
            let w = (t * 30.0).sin();
            out[BODY_P] -= (if stings { 9.0 } else { 27.0 }) * on;
            out[BODY_Y] += 1.4 * on;
            for i in 0..if stings { 0 } else { 4 } {
                raised[i] = on * (0.75 + 0.1 * (t * 11.0 + i as f32 * 1.7).sin());
            }
            out[CLAW] = 34.0 * on + w * 2.0;
            out[CLAW + 1] = 20.0 * on;
            out[CLAW + 2] = 30.0 * on * (0.55 + 0.45 * (t * 13.0).sin());
            out[CLAW + 3] = 24.0 * on;
            out[JAW] = 30.0 * on;
            tail.curl = -34.0 * on + 10.0 * w * on;
        }
        Act::Strike => {
            // La cola retrocede y sale como un látigo por encima de la cabeza.
            let back = during(t, 0.0, 0.62, 0.3);
            let hit = ease(0.58, 0.68, t) * (1.0 - ease(0.95, 1.5, t));
            tail.lift = 30.0 * back - 26.0 * hit;
            tail.curl = -70.0 * back + 74.0 * hit;
            out[BODY_P] += -7.0 * back + 13.0 * hit;
            out[BODY_Y] -= 1.0 * hit;
            out[CLAW] = 24.0 * back + 6.0 * hit;
            out[CLAW + 1] = 22.0 * back;
            out[CLAW + 2] = 28.0;
        }
        Act::Flutter | Act::Cheer => {
            // Baila: sube las patas de delante por turnos.
            let on = during(t, 0.0, m.long, 0.2);
            for (i, r) in raised.iter_mut().enumerate().take(4) {
                *r = on * (0.55 + 0.45 * (t * 9.0 + if i % 2 == 0 { 0.0 } else { PI }).sin());
            }
            out[BODY_R] += 9.0 * (t * 9.0).sin() * on;
            out[CLAW] = (24.0 + 14.0 * (t * 9.0).sin()) * on;
            out[CLAW + 2] = 22.0 * on;
            tail.wave = 13.0;
        }
        Act::Peck | Act::Sniff | Act::Dig => {
            // Tantea el suelo.
            let on = during(t, 0.0, m.long, 0.25);
            for (i, r) in raised.iter_mut().enumerate().take(2) {
                *r = on * 0.55 * (t * 12.0 + i as f32 * 2.0).sin().max(0.0);
            }
            out[BODY_P] += 9.0 * on;
            out[CLAW] = -6.0 * on;
            out[CLAW + 2] = 14.0 + 12.0 * (t * 16.0).sin() * on;
        }
        Act::Pounce => low = during(t, 0.0, 0.85, 0.3) * 1.0 + during(t, 1.2, m.long, 0.2) * 0.4,
        Act::Sit | Act::Lie | Act::Sleep => {
            low = 1.0;
            out[CLAW] = -4.0;
            out[CLAW + 2] = 3.0 + clack * 6.0;
            tail.curl = 8.0;
            if m.act == Act::Sleep {
                // Respira hondo: sube y baja entera.
                out[LIDS] = 1.0;
                out[BODY_Y] += (c * 1.3).sin() * 0.42;
                out[REAR_P] += (c * 1.3 - 0.6).sin() * 4.0;
            }
        }
        Act::Shake => {
            let on = during(t, 0.0, m.long, 0.2);
            out[BODY_R] += 11.0 * (t * 46.0).sin() * on;
            tail.wave = 16.0 * on;
            tail.beat = t * 30.0;
        }
        _ => {}
    }
    low = (low * ease(0.0, 0.5, t.max(0.0))).max(m.crouch.x.clamp(0.0, 1.0) * 0.6);
    out[BODY_Y] -= low * (b.front[1] - b.belly - 1.1);
    out[HEAD_P] -= low * 15.0;
    tail.put(b, &mut out);

    feet.want = raised;
    out
}
impl Feet {
    /// Los pies se quedan clavados donde pisan; cuando el cuerpo se aleja, dan un
    /// paso por turnos. `out` trae el cuerpo ya colocado y sale con las patas.
    pub(super) fn walk(&mut self, b: &Beast, m: &Brain, out: &mut Pose, s: &Sight, dt: f32) {
        let (v, c) = (m.speed(), m.clock);
        let px = PIXELS / b.size;
        let home = Frame::facing(times(m.at, px), m.yaw);
        let floor = m.ground() * px;
        let all = b.fore[0] + b.fore[1];
        let reach = all * 0.63;
        let pace = (v / 5.6).clamp(0.0, 1.4);
        // Cuanto más pequeña, más deprisa mueve las patas para ir igual de rápido.
        let quick = (px / 17.4).max(1.0);
        let ahead = times([m.vel[0], 0.0, m.vel[2]], px * 0.055 / quick);
        let away = m.leap.x.max(m.fly.x).clamp(0.0, 1.0);
        let wide = 1.6 + pace * 4.6;
        for i in 0..8 {
            self.at[i] = minus(self.at[i], times(s.step, px));
            self.from[i] = minus(self.from[i], times(s.step, px));
            self.up[i] += (self.want[i] - self.up[i]) * (dt * 13.0).min(1.0);
        }
        // En el aire no se quedan atrás, clavados al suelo.
        let free = 1.0 - (-14.0 * dt).exp();
        let mut busy = [0, 1].map(|g| (0..8).any(|i| (i / 2 + i % 2) % 2 == g && self.step[i] > 0.0));
        for i in 0..8 {
            let k = if i % 2 == 0 { 1.0 } else { -1.0 };
            let (hip, a) = (b.hip(i), SPLAY[i / 2].to_radians());
            let over = home.at(hip);
            let mut to = add(home.at([hip[0] + a.cos() * reach * k, 0.0, hip[2] - a.sin() * reach]), ahead);
            // Donde llegue sin estirarse del todo.
            // En el aire, los pies suben con ella.
            let (off, tall) = ([to[0] - over[0], 0.0, to[2] - over[2]], (over[1] - floor).min(all * 0.7));
            let most = ((all * 0.88).powi(2) - tall * tall).max(1.0).sqrt();
            let short = (most / size(off).max(0.01)).min(1.0);
            to = [over[0] + off[0] * short, over[1] - tall, over[2] + off[2] * short];
            if !self.ready || size(minus(self.at[i], to)) > 34.0 {
                (self.at[i], self.step[i]) = (to, 0.0);
            }
            let mine = (i / 2 + i % 2) % 2;
            if away > 0.02 {
                self.at[i] = std::array::from_fn(|n| self.at[i][n] + (to[n] - self.at[i][n]) * free);
                self.step[i] = 0.0;
            } else if self.step[i] > 0.0 {
                let long = (0.15 - pace * 0.055).max(0.075) / quick;
                self.step[i] += dt / long;
                let u = self.step[i].min(1.0);
                // Va a donde caerá, no a donde está ahora: así pisa sin frenar de golpe.
                let to = add(to, times([m.vel[0], 0.0, m.vel[2]], px * long * (1.0 - u)));
                let lift = (u * PI).sin().powi(2) * (2.4 + pace * 1.5);
                self.at[i] = std::array::from_fn(|n| self.from[i][n] + (to[n] - self.from[i][n]) * ease(0.0, 1.0, u) + if n == 1 { lift } else { 0.0 });
                if self.step[i] >= 1.0 {
                    (self.at[i], self.step[i]) = (to, 0.0);
                }
            } else {
                let off = size(minus(self.at[i], to));
                let calm = v < 0.3 && m.spin.abs() < 20.0;
                // Y nunca se queda con la pata estirada del todo.
                let tight = size(minus(self.at[i], over)) > all * 0.94;
                if (off > wide && !busy[1 - mine]) || off > wide * 2.1 || tight || (calm && off > 0.9 && !busy[0] && !busy[1]) {
                    (self.from[i], self.step[i]) = (self.at[i], 0.001);
                    // Los del otro turno esperan.
                    busy[mine] = true;
                }
            }
        }
        self.ready = true;

        // De la cadera al pie, con los ejes del cuerpo ya inclinado.
        let body = Place::moved([0.0, out[BODY_Y], 0.0]).then(Place::around([0.0, b.core[1], -b.core[0]], Place::turned([out[BODY_P], out[BODY_W], out[BODY_R]])));
        for i in 0..8 {
            let k = if i % 2 == 0 { 1.0 } else { -1.0 };
            let hip = home.on(body, b.hip(i));
            let l = hip.local(minus(self.at[i], hip.o));
            let side = (l[0] * k).max(0.5);
            let (d, h) = (side.hypot(l[2]), -l[1]);
            let [p, q] = b.fore;
            let far = d.hypot(h).clamp((p - q).abs() + 0.3, all * 0.985);
            let line = h.atan2(d);
            let up = ((p * p + far * far - q * q) / (2.0 * p * far)).clamp(-1.0, 1.0).acos();
            let knee = PI - ((p * p + q * q - far * far) / (2.0 * p * q)).clamp(-1.0, 1.0).acos();
            let planted = [(-l[2]).atan2(side).to_degrees(), (up - line).to_degrees(), knee.to_degrees()];
            // En el aire, encogidas; levantadas al amenazar.
            let w = (c * 7.0 + i as f32 * 1.3).sin();
            let mut air = [SPLAY[i / 2] * 0.8 + w * 5.0, 46.0 + w * 7.0, 112.0 - w * 9.0];
            if out[STAR + 2] > 0.0 {
                // Colgada: bien abiertas, tejiendo despacio.
                let slow = (c * 2.4 + i as f32 * 0.85).sin();
                let wave = if i < 2 { out[STAR + 1] } else { 0.0 };
                let to = [SPLAY[i / 2] * 1.05 + slow * 6.0, 24.0 + slow * 12.0 + wave * (24.0 + 22.0 * (c * 9.0 + i as f32 * PI).sin()), 74.0 - slow * 14.0 - wave * 28.0];
                air = std::array::from_fn(|n| air[n] + (to[n] - air[n]) * out[STAR + 2]);
            }
            let threat = [SPLAY[i / 2] * 0.9, 66.0, 64.0 + w * 6.0];
            for n in 0..3 {
                let x = planted[n] + (threat[n] - planted[n]) * self.up[i];
                out[CRAWL + i * 3 + n] = x + (air[n] - x) * away;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::brain::{Star, Temper};
    use super::*;

    const CAT: Beast = Beast { front: [4.0, 6.6], hind: [-4.0, 6.6], fore: [2.9, 2.9], back: [3.0, 3.0], ..PLAIN };

    fn still() -> Draft {
        Draft { y: -0.6, pitch: 0.0, roll: 0.0, yaw: 0.0, rear: [-9.0, 0.0], neck: [0.0; 2], arch: 0.0, head: [0.0; 3], jaw: 0.0, feet: [[0.0; 3]; 4], loose: [None; 4], flat: false, fold: false, tail: Sway::default(), ears: [0.0; 2], lids: 0.0, wing: [0.0; 8], open: 0.0, fire: 0.0 }
    }

    /// De la cadera al pie, siguiendo los huesos: tiene que caer donde se pidió.
    #[test]
    fn feet_reach_the_ground() {
        for (b, pitch) in [(CAT, -30.0), (CAT, 0.0), (CAT, 20.0), (Beast { meta: 2.4, back: [3.4, 3.2], ..CAT }, 0.0), (Beast { meta: 2.4, back: [3.4, 3.2], ..CAT }, 12.0)] {
            let mut d = Draft { pitch, ..still() };
            for i in 0..4 {
                let hind = i > 1;
                let hip = b.place(&d, if hind { b.hind } else { b.front }, hind);
                d.feet[i] = [hip[0] + 0.8, 0.0, 0.0];
                if hip[1] - b.ankle > 5.6 {
                    continue;
                }
                let g = b.leg(&d, i);
                let base = pitch + if hind { d.rear[0] } else { 0.0 };
                let three = hind && b.meta > 0.0;
                let long = if hind { [b.back[0], b.back[1], b.meta] } else { [b.fore[0], b.fore[1], 0.0] };
                let mut at = hip;
                let mut angle = base;
                for n in 0..3 {
                    angle += g[n];
                    let v = rotate([0.0, -long[n]], angle);
                    at = [at[0] + v[0], at[1] + v[1]];
                }
                assert!((at[0] - d.feet[i][0]).abs() < 0.06 && (at[1] - b.ankle).abs() < 0.06, "{pitch} {i}: {at:?} {g:?}");
                assert!((angle + if three { g[3] } else { 0.0 }).abs() < 0.01);
            }
        }
    }

    /// Los pies de una araña pisan donde dicen, y no resbalan al andar.
    #[test]
    fn eight_feet_stay_planted() {
        let b = Beast { core: [0.0, 5.0], front: [2.0, 5.0], hind: [-2.0, 5.0], wide: [1.6, 1.6], fore: [6.0, 7.0], ..CAT };
        let temper = Temper { nature: Nature::Walker, acts: &[(Act::Stroll, 1.0)], room: 1.2, height: 0.0, eyes: 0.3, beat: 1.0, star: Star::None, every: 20.0 };
        let mut p = Puppet::new(temper, Rig::Crawler(b), 5);
        let mut slid = 0.0_f32;
        for i in 0..3000 {
            let speed = if (800..2200).contains(&i) { 4.3 } else { 0.0 };
            let before = p.crawl.clone();
            let step = [0.0, 0.0, speed * 0.007];
            p.step(&Sight { dt: 0.007, step, ground: true, ..Default::default() });
            for n in 0..8 {
                if before.ready && before.step[n] == 0.0 && p.crawl.step[n] == 0.0 {
                    slid = slid.max(size(minus(add(p.crawl.at[n], times(step, PIXELS)), before.at[n])));
                }
            }
            assert!(p.shown.iter().all(|v| v.is_finite()));
        }
        assert!(slid < 0.01, "{slid}");
    }
}
