//! La cabeza de una mascota. Vive en el mundo, no pegada a ti: si echas a
//! correr se queda atrás y te alcanza; si te paras, da una vuelta, se sienta,
//! juega, se duerme o se te sube al hombro, y si ganas una pelea lo celebra.
//!
//! Los ejes son los del mundo y las distancias, bloques desde tus pies. Los
//! ángulos son los de Minecraft: 0 mira al sur y crecen hacia la derecha.

use crate::model::V3;

/// Lo que ve de ti en un fotograma.
#[derive(Clone, Copy, Default, Debug)]
pub struct Sight {
    pub dt: f32,
    /// Cuánto te has movido desde el anterior, en bloques.
    pub step: V3,
    /// Hacia dónde está tu cuerpo.
    pub body: f32,
    pub ground: bool,
    pub sneak: bool,
    /// Acabas de ganar una pelea, o de recibir un golpe.
    pub cheer: bool,
    pub hurt: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Act {
    /// De pie, o yendo contigo.
    Stand,
    /// Se va a otro sitio cerca de ti.
    Stroll,
    Sit,
    Lie,
    Sleep,
    Scratch,
    Stretch,
    Shake,
    /// Se persigue la cola.
    Chase,
    Pounce,
    Howl,
    Roar,
    Fire,
    Dig,
    /// Abre las alas, se atusa, picotea.
    Flutter,
    Preen,
    Peck,
    /// En el aire: una vuelta a tu alrededor y un rizo.
    Circle,
    Loop,
    Cheer,
    /// Olfatea el suelo, da un pisotón.
    Sniff,
    Stomp,
    /// El gólem: golpea el suelo, y se deshace y se rehace.
    Smash,
    Burst,
    /// La Muerte: siega, se hunde y sale por otro lado, y se asoma.
    Reap,
    Hide,
    Peek,
    /// Clava la cola.
    Strike,
    /// El cuervo: saca su reloj y mira la hora.
    Clock,
    /// Lo que hace ella y ninguna más: véase [`Star`].
    Star,
}

/// La animación propia de cada una, que sale cada cierto tiempo.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Star {
    None,
    /// Da una vuelta volando y se te posa en la cabeza.
    Perch,
    /// Tuerce la cabeza de golpe y se te queda mirando.
    Tilt,
    /// Se yergue, abre la boca y sisea.
    Hiss,
    /// Escarba con la zarpa y sacude las alas.
    Rake,
    /// Te rodea y dibuja con fuego un emblema sobre tu cabeza.
    Emblem,
    /// Sube en espiral a tu alrededor, de los pies a la cabeza.
    Spiral,
    /// Se tapa con la capa y la abre de golpe.
    Cloak,
    /// Baja en picado y se enrosca a dormir a tus pies.
    Curl,
    /// Se hunde en su pozo y sale por el otro lado segando.
    Hide,
    /// Se envuelve en las alas, se deshace en humo y sale por el otro lado.
    Shroud,
    /// Se lo traga todo y revienta.
    Burst,
    /// Vueltas rápidas y anchas, dejando un rastro de fuego.
    Orbit,
    /// Baja de tu hombro, embiste y vuelve a subirse.
    Charge,
    /// Levita sobre un círculo de runas.
    Ritual,
    /// Un pisotón y una llamarada hacia delante.
    Blaze,
    /// Escupe veneno hacia delante.
    Venom,
    /// Aúllan las tres cabezas, una tras otra.
    Chorus,
    /// Se cuelga boca abajo, envuelto en sus alas.
    Hang,
    /// Baila erguida, como con una flauta.
    Dance,
    /// Baja por su hilo hasta tu cara.
    Thread,
}
impl Star {
    /// Cuánto dura.
    pub const fn long(self) -> f32 {
        match self {
            Star::None => 0.0,
            Star::Perch => 9.0,
            Star::Tilt => 3.1,
            Star::Hiss => 2.6,
            Star::Rake => 4.4,
            Star::Emblem => 10.4,
            Star::Spiral => 5.8,
            Star::Cloak => 4.6,
            Star::Curl => 15.0,
            Star::Hide => 5.4,
            Star::Shroud => 5.6,
            Star::Burst => 4.2,
            Star::Orbit => 6.4,
            Star::Charge => 5.6,
            Star::Ritual => 6.6,
            Star::Blaze => 3.6,
            Star::Venom => 2.6,
            Star::Chorus => 5.4,
            Star::Hang => 8.4,
            Star::Dance => 6.8,
            Star::Thread => 8.6,
        }
    }
    /// También la hace mientras andas: no la mueve del sitio.
    pub const fn walking(self) -> bool {
        matches!(self, Star::Tilt | Star::Hiss | Star::Venom | Star::Blaze | Star::Emblem | Star::Spiral | Star::Orbit | Star::Shroud)
    }
    /// Lo que hace en su lugar yendo contigo, si la suya pide que te pares.
    pub const fn on_foot(self) -> Act {
        match self {
            Star::Perch | Star::Cloak | Star::Curl | Star::Hang | Star::Burst => Act::Loop,
            Star::Hide => Act::Reap,
            Star::Ritual => Act::Strike,
            s if s.walking() => Act::Star,
            _ => Act::Roar,
        }
    }
}

impl Act {
    pub const ALL: [Act; 30] = [Act::Stand, Act::Stroll, Act::Sit, Act::Lie, Act::Sleep, Act::Scratch, Act::Stretch, Act::Shake, Act::Chase, Act::Pounce, Act::Howl, Act::Roar, Act::Fire, Act::Dig, Act::Flutter, Act::Preen, Act::Peck, Act::Circle, Act::Loop, Act::Cheer, Act::Sniff, Act::Stomp, Act::Smash, Act::Burst, Act::Reap, Act::Hide, Act::Peek, Act::Strike, Act::Clock, Act::Star];
}

/// Cómo se mueve por el mundo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Nature {
    /// Por el suelo.
    Walker,
    /// Por el suelo, y vuela cuando corres.
    Winged,
    /// Corre a tu lado por el suelo; vuela si estás en el aire o lejos.
    Runner,
    /// No se posa nunca.
    Flyer,
    /// Vuela, y de vez en cuando se te posa en la cabeza.
    Percher,
    /// Va subida a tu hombro; si nadas o vuelas, a tu lado.
    Rider,
    /// Vuela contigo, y cuando te paras baja al suelo.
    Lander,
    /// Nada por el aire a tu alrededor, sin parar.
    Swimmer,
    /// Se desliza a ras de suelo, y puede hundirse en él.
    Ghost,
}

#[derive(Clone, Copy, Debug)]
pub struct Temper {
    pub nature: Nature,
    /// Lo que hace cuando te quedas quieto, y con cuántas ganas.
    pub acts: &'static [(Act, f32)],
    /// A qué distancia de ti va y a qué altura vuela.
    pub room: f32,
    pub height: f32,
    /// Altura de sus ojos, para saber hacia dónde mirarte.
    pub eyes: f32,
    /// Lo deprisa que aletea: 1 es lo normal.
    pub beat: f32,
    /// Su animación propia, y cada cuántos segundos más o menos.
    pub star: Star,
    pub every: f32,
}

/// Un muelle: `pull` es lo rápido que llega y `damp` lo que se frena (1 = sin
/// pasarse).
#[derive(Clone, Copy, Default, Debug)]
pub struct Spring {
    pub x: f32,
    pub v: f32,
}
impl Spring {
    pub fn at(x: f32) -> Spring {
        Spring { x, v: 0.0 }
    }
    pub fn to(&mut self, goal: f32, pull: f32, damp: f32, dt: f32) -> f32 {
        self.v += ((goal - self.x) * pull * pull - self.v * 2.0 * damp * pull) * dt;
        self.x += self.v * dt;
        self.x
    }
}

/// La vuelta más corta entre dos ángulos.
pub fn turn(a: f32) -> f32 {
    (a + 180.0).rem_euclid(360.0) - 180.0
}
/// De 0 a 1 entre dos valores, suave por los dos lados.
pub fn ease(from: f32, to: f32, v: f32) -> f32 {
    let t = ((v - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Hacia dónde apunta un ángulo: delante y a la derecha.
fn axes(yaw: f32) -> ([f32; 2], [f32; 2]) {
    let (s, c) = yaw.to_radians().sin_cos();
    ([-s, c], [-c, -s])
}
fn heading(v: [f32; 2]) -> f32 {
    (-v[0]).atan2(v[1]).to_degrees()
}

/// Dónde se posa, respecto a tu cuerpo: en el hombro derecho o en la cabeza.
const SHOULDER: V3 = [0.49, 1.45, 0.02];
const CROWN: V3 = [-0.1, 1.885, -0.03];
/// Al agacharte, ese sitio baja y se adelanta.
fn lower(at: V3, crouch: f32, [down, on]: [f32; 2]) -> V3 {
    [at[0], at[1] - crouch * down, at[2] + crouch * on]
}
/// Lo que tarda en llegar a tu cabeza, dando su vuelta, y lo que se queda.
const LAP: f32 = 2.5;
const REST: f32 = 15.0;
const GRAVITY: f32 = 24.0;

#[derive(Clone, Debug)]
pub struct Brain {
    pub temper: Temper,
    pub at: V3,
    pub vel: V3,
    pub yaw: f32,
    /// Grados por segundo a los que gira.
    pub spin: f32,
    pub act: Act,
    /// Segundos que lleva con esto y cuánto le dura.
    pub since: f32,
    pub long: f32,
    /// 0 en el suelo, 1 volando.
    pub fly: Spring,
    /// En mitad de un salto (1) o con los pies en el suelo (0).
    pub leap: Spring,
    /// Agachada, si tú lo estás.
    pub crouch: Spring,
    /// A qué paso van las patas, por avanzar y por girar: arrancan y paran con
    /// suavidad aunque el empujón sea seco.
    pub gait: [f32; 2],
    /// Y a cuál anda, trota o galopa: de un paso a otro se pasa sin prisa.
    pub style: f32,
    pub air: bool,
    pub perched: bool,
    /// Posada, lo que le queda para irse; y lo que falta para su próxima estrella.
    rest: f32,
    due: f32,
    /// Lo que hace que terminó la última.
    since_star: f32,
    /// Un salto calculado hasta tu hombro o desde él: por dónde va (0–1), y de
    /// dónde sale.
    pub jump: f32,
    from: V3,
    /// Cuánto ha crecido flotando sobre ti (0–1).
    pub swell: f32,
    /// Lo que sube o baja, sin tirones: para inclinarse.
    pub climb: f32,
    /// Tamaño: aparece y desaparece con un botecito.
    pub size: Spring,
    /// Golpe al aterrizar, que se va apagando.
    pub thud: f32,
    bump: f32,
    /// Reloj propio y vuelta de la zancada (0–2).
    pub clock: f32,
    pub stride: f32,
    /// Vuelta del aleteo.
    pub flap: f32,
    /// Vaivén de la cola: más vivo cuanto más deprisa va.
    pub wag: f32,
    /// Vuelta alrededor de ti, en grados.
    pub orbit: f32,
    /// Lo que lleva girado de más el agujero: cuatro vueltas cada vez que se lo
    /// traga todo.
    pub whirl: f32,
    /// Cuánto está metida en el suelo.
    pub sunk: Spring,
    /// Hacia dónde mira, respecto a su cuerpo: giro y cabeceo.
    pub gaze: [Spring; 2],
    look: Look,
    look_for: f32,
    /// Parpadeo, y sacudida de una oreja.
    pub lids: f32,
    blink: f32,
    pub ears: [f32; 2],
    /// Aceleración suavizada, para inclinarse.
    pub lean: [Spring; 2],
    floor: f32,
    spot: [f32; 2],
    side: f32,
    /// A qué lado le toca esta vez hacer lo que haga: 1 o −1.
    pub hand: f32,
    going: bool,
    follow: bool,
    /// Tu velocidad, como la nota ella: con retraso.
    you: [f32; 2],
    pub pace: f32,
    head: f32,
    still: f32,
    aloft: f32,
    was_ground: bool,
    hop_in: f32,
    /// Lo que falta para que vuelva a salir en tu defensa.
    calm: f32,
    seed: u32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Look {
    You,
    Ahead,
    Around(f32, f32),
}

impl Brain {
    pub fn new(temper: Temper, seed: u32) -> Brain {
        let up = matches!(temper.nature, Nature::Flyer | Nature::Percher | Nature::Swimmer | Nature::Ghost);
        Brain {
            temper,
            at: [-temper.room, if up { temper.height } else { 0.0 }, 0.0],
            vel: [0.0; 3],
            yaw: 0.0,
            spin: 0.0,
            act: Act::Stand,
            since: 0.0,
            long: 1.5,
            fly: Spring::at(f32::from(up)),
            leap: Spring::default(),
            crouch: Spring::default(),
            gait: [0.0; 2],
            style: 0.0,
            air: up,
            perched: false,
            rest: 0.0,
            due: 4.0,
            since_star: 99.0,
            jump: -1.0,
            from: [0.0; 3],
            swell: 0.0,
            climb: 0.0,
            size: Spring::default(),
            thud: 0.0,
            bump: 0.0,
            clock: seed as f32 % 7.0,
            stride: 0.0,
            flap: 0.0,
            wag: seed as f32 % 5.0,
            orbit: seed as f32 % 360.0,
            whirl: 0.0,
            sunk: Spring::at(f32::from(temper.nature == Nature::Ghost)),
            gaze: Default::default(),
            look: Look::Ahead,
            look_for: 1.0,
            lids: 0.0,
            blink: 2.0,
            ears: [0.0; 2],
            lean: Default::default(),
            floor: 0.0,
            spot: [-temper.room, 0.0],
            side: 1.0,
            hand: 1.0,
            going: false,
            follow: false,
            you: [0.0; 2],
            pace: 0.0,
            head: 0.0,
            still: 0.0,
            aloft: 0.0,
            was_ground: true,
            hop_in: -1.0,
            calm: 0.0,
            seed: seed | 1,
        }
    }

    fn dice(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / 16_777_216.0
    }
    fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.dice()
    }

    /// Velocidad por el suelo, en bloques por segundo.
    pub fn speed(&self) -> f32 {
        self.vel[0].hypot(self.vel[2])
    }
    /// Cuánto lleva hecho de lo que hace, de 0 a 1.
    pub fn part(&self) -> f32 {
        (self.since / self.long).clamp(0.0, 1.0)
    }

    /// Para su retrato: de pie y mirando hacia ahí todo ese rato.
    pub fn pose(&mut self, [turn, nod]: [f32; 2], seconds: f32) {
        self.play(Act::Stand);
        (self.long, self.look, self.look_for) = (seconds, Look::Around(turn, nod), seconds);
    }

    pub fn play(&mut self, act: Act) {
        self.long = match act {
            Act::Stand => self.between(0.8, 2.4),
            Act::Stroll => 3.4,
            Act::Sit => self.between(3.5, 7.0),
            Act::Lie => self.between(4.5, 8.5),
            Act::Sleep => self.between(11.0, 20.0),
            Act::Scratch => 2.2,
            Act::Stretch => 2.6,
            Act::Shake => 0.95,
            Act::Chase => 2.8,
            Act::Pounce => 1.9,
            Act::Howl => 3.4,
            Act::Roar => 1.9,
            Act::Fire => 2.6,
            Act::Dig => 2.6,
            Act::Flutter => 1.3,
            Act::Preen => 2.8,
            Act::Peck => 1.5,
            Act::Circle => 5.2,
            Act::Loop => 1.15,
            Act::Cheer => 1.7,
            Act::Sniff => 2.8,
            Act::Stomp => 1.7,
            Act::Smash => 2.1,
            Act::Burst => 3.4,
            Act::Reap => 1.9,
            Act::Hide => 4.6,
            Act::Peek => 4.2,
            Act::Strike => 1.6,
            Act::Clock => 3.8,
            Act::Star => self.temper.star.long(),
        };
        if act == Act::Star {
            self.hand = if self.dice() < 0.5 { 1.0 } else { -1.0 };
        }
        (self.act, self.since) = (act, 0.0);
    }

    /// Qué hacer ahora que no pasa nada.
    fn bored(&mut self) {
        // Lleva mucho rato aburrida: a dormir.
        let sleepy = self.temper.acts.iter().any(|a| a.0 == Act::Sleep);
        if sleepy && self.still > 24.0 && self.dice() < 0.4 {
            return self.play(Act::Sleep);
        }
        let all: f32 = self.temper.acts.iter().filter(|a| a.0 != Act::Sleep).map(|a| a.1).sum();
        let mut left = self.dice() * all;
        for &(act, how) in self.temper.acts.iter().filter(|a| a.0 != Act::Sleep) {
            left -= how;
            if left <= 0.0 {
                if act == Act::Stroll {
                    let (angle, far) = (self.between(0.0, 360.0), self.between(self.temper.room * 0.95, self.temper.room * 1.6));
                    let f = axes(angle).0;
                    self.spot = [f[0] * far, f[1] * far];
                }
                return self.play(act);
            }
        }
    }

    pub fn step(&mut self, s: &Sight) {
        // Con un tirón del juego se calcula en trozos: nada sale disparado.
        let dt = s.dt.clamp(0.0, 0.2);
        if dt <= 0.0 {
            return;
        }
        let n = (dt / 0.0125).ceil();
        let mut part = Sight { dt: dt / n, step: s.step.map(|v| v / n), ..*s };
        for _ in 0..n as usize {
            self.tick(&part);
            (part.cheer, part.hurt) = (false, false);
        }
    }

    fn tick(&mut self, s: &Sight) {
        let dt = s.dt;
        self.clock += dt;
        self.since += dt;
        // Cinco vueltas: lo que tardan en coincidir las dos olas de la cola.
        self.wag = (self.wag + (1.9 + self.speed() * 1.25) * dt).rem_euclid(5.0 * std::f32::consts::TAU);
        self.orbit = (self.orbit + (74.0 + self.pace * 16.0) * dt).rem_euclid(360.0);
        if self.doing(Star::Burst) {
            let turned = |t: f32| 1440.0 * ease(0.1, 4.0, t);
            self.whirl = (self.whirl + turned(self.since) - turned(self.since - dt)).rem_euclid(1440.0);
        }
        self.size.to(1.0, 9.0, 0.55, dt);
        let v = [s.step[0] / dt, s.step[2] / dt];
        let yours = v[0].hypot(v[1]);
        if yours > 60.0 || s.step[1].abs() / dt > 90.0 {
            // Te has teletransportado: aparece a tu lado.
            let keep = self.act;
            *self = Brain { seed: self.seed, clock: self.clock, yaw: self.yaw, flap: self.flap, ..Brain::new(self.temper, self.seed) };
            self.act = if matches!(keep, Act::Sleep | Act::Star) { Act::Stand } else { keep };
            return;
        }
        for k in 0..3 {
            self.at[k] -= s.step[k];
        }
        for k in 0..2 {
            self.you[k] += (v[k] - self.you[k]) * (dt * 6.5).min(1.0);
            self.spot[k] -= [s.step[0], s.step[2]][k];
        }
        self.pace += (yours - self.pace) * (dt * 9.0).min(1.0);
        self.floor -= s.step[1];
        self.aloft = if s.ground { 0.0 } else { self.aloft + dt };
        if s.ground {
            self.floor = 0.0;
        } else {
            // Si caes desde lejos, te sigue de cerca.
            self.floor = self.floor.min(0.9);
        }
        self.still = if self.pace < 0.35 && s.ground { self.still + dt } else { 0.0 };
        if self.pace > 0.7 {
            self.head += turn(heading(self.you) - self.head) * (dt * 5.0).min(1.0);
        } else {
            self.head += turn(s.body - self.head) * (dt * 2.0).min(1.0);
        }

        // ¿Va contigo o a lo suyo?
        let far = self.at[0].hypot(self.at[2]);
        let before = self.follow;
        self.follow = if self.follow { self.pace > 0.45 || far > self.temper.room * 2.0 } else { self.pace > 0.8 || far > self.temper.room * 2.6 };
        if self.follow && !before {
            let right = axes(self.head).1;
            self.side = if self.at[0] * right[0] + self.at[2] * right[1] < -0.35 { -1.0 } else { 1.0 };
            if self.act != Act::Cheer && !(self.act == Act::Star && self.temper.star.walking()) {
                self.play(Act::Stand);
            }
        }
        if self.follow {
            // Si das media vuelta se queda en el lado en el que está: no te cruza.
            let right = axes(self.head).1;
            if (self.at[0] * right[0] + self.at[2] * right[1]) * self.side < -0.5 * self.temper.room {
                self.side = -self.side;
            }
        }
        if before && !self.follow {
            // Llega y se queda por donde estaba.
            let far = far.max(0.01);
            let near = far.clamp(self.temper.room * 0.8, self.temper.room * 1.35) / far;
            self.spot = [self.at[0] * near, self.at[2] * near];
            // Si iba haciendo lo suyo, lo acaba.
            if self.act != Act::Star {
                self.play(Act::Stand);
                self.long = 1.2;
            }
            // Al poco de pararte te enseña lo suyo, si hace rato que no.
            if self.since_star > self.temper.every * 0.6 {
                // El agujero, cuando ya ha crecido.
                self.due = self.due.min(if self.temper.star == Star::Burst { 10.0 } else { 2.4 });
            }
        }
        self.stars(dt);
        if s.cheer {
            self.play(Act::Cheer);
        }
        // Te han dado: ruge en tu defensa, aunque no a cada golpe.
        self.calm -= dt;
        if s.hurt && (self.calm < 0.0 || matches!(self.act, Act::Sit | Act::Lie | Act::Sleep | Act::Scratch)) {
            self.calm = 7.0;
            self.play(Act::Roar);
        }
        self.crouch.to(f32::from(s.sneak), 11.0, 0.8, dt);
        if !self.follow && self.since > self.long {
            if self.act == Act::Stand { self.bored() } else { self.play(Act::Stand) }
        } else if self.follow && self.act != Act::Stand && self.since > self.long {
            self.play(Act::Stand);
        }
        // Si te das un salto, a menudo te imita.
        if self.was_ground && !s.ground && s.step[1] > 0.0 && self.follow && self.dice() < 0.7 {
            self.hop_in = 0.1;
        }
        self.was_ground = s.ground;

        match self.temper.nature {
            _ if self.doing(Star::Thread) => self.descend(s),
            Nature::Walker => self.walk(s),
            Nature::Ghost => self.glide(s),
            Nature::Rider => self.ride(s),
            _ => self.wing(s),
        }
        self.climb += (self.vel[1].clamp(-14.0, 12.0) - self.climb) * (dt * 20.0).min(1.0);
        self.senses(s);
    }

    /// Va contigo: la postura la manda el camino.
    pub fn following(&self) -> bool {
        self.follow
    }
    /// Está con su animación propia, y es esta.
    pub fn doing(&self, star: Star) -> bool {
        self.act == Act::Star && self.temper.star == star
    }
    /// Su animación propia: al poco de pararte, y luego cada cierto tiempo.
    fn stars(&mut self, dt: f32) {
        let star = self.temper.star;
        self.since_star = if self.act == Act::Star { 0.0 } else { self.since_star + dt };
        let seated = self.perched && star != Star::Charge || self.temper.nature == Nature::Lander && self.fly.x > 0.1 && !self.follow;
        if star == Star::None || self.act == Act::Star || seated {
            return;
        }
        self.due -= dt * if self.follow { 0.7 } else { 1.0 };
        let calm = matches!(self.act, Act::Stand | Act::Stroll | Act::Sit | Act::Lie | Act::Preen | Act::Sniff) && self.jump < 0.0;
        let ready = self.follow || self.still > 1.4;
        if self.due < 0.0 && calm && ready {
            self.due = self.temper.every * self.between(0.85, 1.25);
            self.play(if self.follow { star.on_foot() } else { Act::Star });
        }
    }

    /// Dónde quiere estar, y hacia dónde mirar si no se mueve.
    fn goal(&self, s: &Sight) -> [f32; 2] {
        if self.follow {
            let (f, r) = axes(self.head);
            let back = 0.2 + self.pace.min(6.0) * 0.07;
            let out = self.temper.room * self.side;
            return [r[0] * out - f[0] * back, r[1] * out - f[1] * back];
        }
        _ = s;
        // Ni encima de ti ni demasiado lejos.
        let far = self.spot[0].hypot(self.spot[1]).max(0.01);
        let near = far.clamp(self.temper.room * 0.75, self.temper.room * 1.7) / far;
        self.spot.map(|v| v * near)
    }

    /// Lo más cerca de ti que pasa: de ahí para dentro, te rodea.
    fn clear(&self) -> f32 {
        self.temper.room * 0.72
    }
    /// El camino hasta `goal` sin atravesarte: si la recta te roza, va por un lado.
    fn around(&self, goal: [f32; 2], clear: f32) -> [f32; 2] {
        let me = [self.at[0], self.at[2]];
        let d = [goal[0] - me[0], goal[1] - me[1]];
        let u = (-(me[0] * d[0] + me[1] * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-5)).clamp(0.0, 1.0);
        let near = (me[0] + d[0] * u).hypot(me[1] + d[1] * u);
        if u <= 0.0 || near >= clear.min(goal[0].hypot(goal[1]) * 0.97) {
            return goal;
        }
        // Por el lado por el que la meta queda más cerca.
        let cross = me[0] * goal[1] - me[1] * goal[0];
        let side = if cross.abs() > 0.02 { cross.signum() } else { self.side };
        let far = me[0].hypot(me[1]);
        axes(heading(me) + 58.0 * side).0.map(|v| v * far.clamp(clear * 1.05, clear * 1.6))
    }
    /// Si te echas encima de ella, se aparta.
    fn make_way(&mut self, clear: f32, dt: f32) {
        let far = self.at[0].hypot(self.at[2]);
        if far >= clear || self.at[1] > 1.95 {
            return;
        }
        let out = if far > 0.02 { [self.at[0] / far, self.at[2] / far] } else { axes(self.yaw).1 };
        let by = (clear - far) * (dt * 7.0).min(1.0);
        self.at[0] += out[0] * by;
        self.at[2] += out[1] * by;
    }

    fn face(&mut self, goal: f32, quick: f32, dt: f32) {
        let gap = turn(goal - self.yaw);
        let want = (gap * quick).clamp(-620.0, 620.0);
        // Ni el que va más deprisa se pone a girar de golpe.
        let most = 2600.0 * dt;
        self.spin += ((want - self.spin) * (dt * 16.0).min(1.0)).clamp(-most, most);
        self.yaw = turn(self.yaw + self.spin * dt);
    }

    /// Acelera hacia una velocidad sin pasar de `most`.
    fn push(&mut self, want: [f32; 2], most: f32, dt: f32) {
        let old = [self.vel[0], self.vel[2]];
        let d = [want[0] - old[0], want[1] - old[1]];
        let size = d[0].hypot(d[1]).max(1e-5);
        let k = (most * dt / size).min(1.0);
        (self.vel[0], self.vel[2]) = (old[0] + d[0] * k, old[1] + d[1] * k);
        // Hacia delante y hacia el lado, en bloques por segundo cada segundo.
        let (f, r) = axes(self.yaw);
        let a = [(self.vel[0] - old[0]) / dt, (self.vel[2] - old[1]) / dt];
        self.lean[0].to(a[0] * f[0] + a[1] * f[1], 9.0, 0.8, dt);
        self.lean[1].to(a[0] * r[0] + a[1] * r[1], 9.0, 0.8, dt);
    }

    fn walk(&mut self, s: &Sight) {
        let dt = s.dt;
        // Si vuelas, va contigo por el aire, pataleando.
        self.air = if self.air { !s.ground } else { self.aloft > 0.75 && (self.floor < -1.5 || s.step[1].abs() / dt < 3.0) };
        self.fly.to(f32::from(self.air), 7.0, 0.9, dt);
        let goal = self.goal(s);
        let dist = (goal[0] - self.at[0]).hypot(goal[1] - self.at[2]);
        let via = self.around(goal, self.clear());
        let d = [via[0] - self.at[0], via[1] - self.at[2]];
        let moves = matches!(self.act, Act::Stand | Act::Stroll);
        self.going = if self.follow || self.air { true } else if self.going { dist > 0.1 && moves } else { dist > 0.5 && moves };
        let mut face = None;
        if self.act == Act::Chase && !self.air {
            let (f, r) = axes(self.yaw);
            let k = ease(0.0, 0.4, self.since) * ease(0.0, 0.5, self.long - self.since);
            self.push([(f[0] + r[0] * 0.25) * 1.5 * k, (f[1] + r[1] * 0.25) * 1.5 * k], 20.0, dt);
            face = Some(self.yaw + 34.0 * k);
        } else if self.act == Act::Pounce && !self.air {
            let f = axes(self.yaw).0;
            let k = if (0.85..1.3).contains(&self.since) { 2.7 } else { 0.0 };
            if self.since - dt < 0.85 && self.since >= 0.85 {
                self.vel[1] = 4.3;
            }
            self.push([f[0] * k, f[1] * k], if k > 0.0 { 40.0 } else { 14.0 }, dt);
        } else if self.act == Act::Cheer && !self.air {
            let beat = (self.since / 0.55).fract();
            if beat * 0.55 < dt && self.since < 1.4 {
                self.vel[1] = 4.2;
            }
            self.push([0.0; 2], 14.0, dt);
            face = Some(self.yaw + if (0.5..1.1).contains(&self.since) { 70.0 } else { 0.0 });
        } else if self.going {
            let (want, most) = if self.follow || self.air {
                let top = (self.pace * 1.5).max(4.2);
                let w = [self.you[0] + d[0] * 2.7, self.you[1] + d[1] * 2.7];
                let size = w[0].hypot(w[1]).max(1e-4);
                let k = (top / size).min(1.0);
                (w.map(|v| v * k), 24.0)
            } else {
                // De paseo, sin prisa.
                let k = (dist * 2.6).min(1.5) / d[0].hypot(d[1]).max(1e-4);
                (d.map(|v| v * k), 9.0)
            };
            self.push(want, most, dt);
        } else {
            self.push([0.0; 2], 12.0, dt);
        }
        if self.speed() > 0.35 && face.is_none() {
            let to = heading([self.vel[0], self.vel[2]]);
            self.face(to, if self.follow { 9.0 } else { 6.0 }, dt);
        } else if let Some(to) = face {
            self.face(to, 9.0, dt);
        } else {
            // Al pararse se coloca mirando casi como tú; tumbada ya no se gira.
            let to = s.body + self.side * -14.0;
            let calm = matches!(self.act, Act::Stand) && self.since < 1.0 && turn(to - self.yaw).abs() > 50.0;
            self.face(if calm { to } else { self.yaw }, 5.0, dt);
        }
        self.at[0] += self.vel[0] * dt;
        self.at[2] += self.vel[2] * dt;
        self.make_way(self.clear(), dt);
        self.fall(dt);
        self.pace_stride(dt);
    }

    /// Suelo, saltos y aterrizajes.
    fn fall(&mut self, dt: f32) {
        self.bumps(dt);
        if self.air {
            let to = 0.25 + (self.clock * 2.1).sin() * 0.08;
            self.vel[1] += ((to - self.at[1]) * 30.0 - self.vel[1] * 8.0) * dt;
            self.at[1] += self.vel[1] * dt;
            return;
        }
        if self.hop_in > 0.0 {
            self.hop_in -= dt;
            if self.hop_in <= 0.0 && self.at[1] < self.floor + 0.05 {
                self.vel[1] = 5.4;
            }
        }
        let gap = self.floor - self.at[1];
        if self.vel[1] > 0.0 || gap < -0.12 {
            self.vel[1] = (self.vel[1] - GRAVITY * dt).max(-26.0);
            self.at[1] += self.vel[1] * dt;
            if self.vel[1] <= 0.0 && self.at[1] <= self.floor {
                self.bump = (-self.vel[1] / 7.0).clamp(0.25, 1.2);
                (self.at[1], self.vel[1]) = (self.floor, 0.0);
            }
        } else if gap > 0.55 {
            // Un escalón: lo salta.
            self.vel[1] = (2.0 * GRAVITY * (gap + 0.22)).sqrt();
        } else {
            self.at[1] += gap * (dt * 15.0).min(1.0);
            self.vel[1] = 0.0;
        }
    }

    /// El golpe al caer: se nota en un par de fotogramas, y se va más despacio.
    fn bumps(&mut self, dt: f32) {
        self.thud += (self.bump * 1.4 - self.thud) * (dt * 30.0).min(1.0);
        self.bump *= 1.0 - (dt * 7.0).min(1.0);
    }
    /// La zancada va con lo que avanza de verdad: los pies no patinan.
    fn pace_stride(&mut self, dt: f32) {
        let v = self.speed().max(self.spin.abs() * 0.0045);
        if v > 0.06 {
            self.stride = (self.stride + self.steps(v) * dt) % 2.0;
        }
    }

    fn wing(&mut self, s: &Sight) {
        let dt = s.dt;
        self.bumps(dt);
        let nature = self.temper.nature;
        let (f, r) = axes(s.body);
        let on = |p: V3| [r[0] * p[0] + f[0] * p[2], r[1] * p[0] + f[1] * p[2]];
        let crown = lower(CROWN, self.crouch.x, [0.25, 0.05]);
        // En tu cabeza: va contigo hasta que te muevas o se canse.
        if self.perched {
            let [x, z] = on(crown);
            self.at = [x, crown[1], z];
            self.vel = [0.0; 3];
            self.spin = 0.0;
            self.yaw = s.body;
            self.fly.to(0.0, 12.0, 1.0, dt);
            self.rest -= dt;
            if self.pace > 1.0 || self.aloft > 0.25 || self.act == Act::Cheer || (self.rest <= 0.0 && self.act == Act::Stand) {
                self.perched = false;
                self.vel = [r[0] * 1.6, 2.4, r[1] * 1.6];
                self.spot = on([self.temper.room, 0.0, 0.1]);
                self.due = self.temper.every * self.between(0.85, 1.25);
            }
            return;
        }
        // Cuándo despega y cuándo baja.
        let far = self.at[0].hypot(self.at[2]);
        let tricks = matches!(self.act, Act::Circle | Act::Loop);
        let left = self.aloft > 0.45 || far > 4.2 || self.floor - self.at[1] > 1.6 || tricks;
        self.air = match nature {
            Nature::Winged if self.air => !(self.pace < 4.4 && s.ground && self.since > 0.8) || tricks,
            Nature::Winged => self.pace > 4.9 || left,
            Nature::Runner if self.air => !(far < 3.0 && s.ground && self.since > 0.7) || tricks,
            Nature::Runner => self.aloft > 0.6 || far > 6.5 || self.floor - self.at[1] > 1.6 || tricks,
            Nature::Lander if self.air => self.follow || !s.ground || self.still < 1.3 || tricks,
            Nature::Lander => self.follow || left,
            _ => true,
        };
        let lands = matches!(nature, Nature::Winged | Nature::Runner | Nature::Lander);
        let on_ground = lands && !self.air && self.at[1] <= self.floor + 0.04;
        let curled = self.doing(Star::Curl) && self.since < self.long - 0.9;
        let down = on_ground || (curled && self.at[1] < self.floor + 0.35);
        self.fly.to(f32::from(!down), if curled { 5.0 } else { 9.0 }, 0.95, dt);
        if on_ground {
            // Por el suelo anda como las demás.
            let floor = self.floor;
            self.walk(s);
            self.air = false;
            self.at[1] = self.at[1].max(floor);
            return;
        }

        let mut goal = self.goal(s);
        let mut height = self.temper.height + (self.clock * 1.9).sin() * 0.07 - self.crouch.x * 0.35;
        let (mut quick, mut top) = (3.3, 5.0f32);
        let mut face = None;
        // Un punto más adelante de su vuelta a tu alrededor, a tantos grados y a esa
        // distancia de ti: va por el círculo, sin acortar por dentro.
        let ahead = |b: &Brain, angle: f32, wide: f32| {
            let at = [b.at[0], b.at[2]];
            let far = at[0].hypot(at[1]).max(0.05);
            let (on, go) = (axes(heading(at) + 90.0 * b.side).0, wide * angle.to_radians().sin());
            std::array::from_fn(|k| at[k] * wide / far + on[k] * go)
        };
        let (t, room) = (self.since, self.temper.room);
        // Si va a ponerse encima de ti, o pegada.
        let mut close = false;
        if self.act == Act::Circle && !self.follow {
            goal = ahead(self, 48.0, room * 1.15);
            height += 0.25 + (self.clock * 1.3).sin() * 0.4;
            quick = 3.0;
        }
        if nature == Nature::Swimmer && !self.follow {
            // Te rodea subiendo y bajando, sin parar nunca.
            goal = ahead(self, 58.0, room * if self.act == Act::Circle { 1.25 } else { 1.0 });
            height = self.temper.height + (self.clock * 0.8).sin() * 0.3;
            quick = if self.act == Act::Circle { 2.4 } else { 1.8 };
        }
        if self.temper.star == Star::Burst {
            // Quieto tú, sube sobre tu cabeza y va creciendo; si andas, encoge.
            let over = !self.follow && self.still > 1.6;
            // Al tragárselo todo se encoge, y vuelve a empezar.
            let rate = if self.act == Act::Star { -0.6 } else if over { 0.045 } else { -1.1 };
            self.swell = (self.swell + dt * rate).clamp(0.0, 1.0);
            if over {
                // Sube a tu lado, y solo arriba se te pone encima.
                let wide = self.clear() * (1.0 - ease(1.75, 2.15, self.at[1])) / far.max(0.05);
                goal = [self.at[0] * wide, self.at[2] * wide];
                height = 2.36 + self.swell * 0.3 + (self.clock * 1.4).sin() * 0.05 - self.crouch.x * 0.3;
                (quick, face) = (2.6, Some(s.body));
                close = true;
            }
        }
        if self.act == Act::Star && (!self.follow || self.temper.star.walking()) {
            match self.temper.star {
                Star::Perch if t < LAP => {
                    goal = ahead(self, 62.0, 1.3 - 0.35 * ease(1.4, LAP, t));
                    height = 1.6 + 0.9 * ease(0.0, LAP * 0.8, t);
                    quick = 3.3;
                }
                Star::Perch => {
                    goal = on(crown);
                    close = true;
                    let gap = (goal[0] - self.at[0]).hypot(goal[1] - self.at[2]);
                    let seat = crown[1];
                    height = seat + 0.02 + (gap * 1.1 - 0.05).clamp(0.0, 0.55);
                    (quick, face) = (4.6, Some(s.body));
                    if gap < 0.09 && (self.at[1] - seat).abs() < 0.12 && self.speed() < 1.2 {
                        self.perched = true;
                        self.rest = REST * self.between(0.85, 1.3);
                        self.bump = 0.6;
                        self.play(Act::Stand);
                        return;
                    }
                }
                Star::Tilt if t < 0.2 => {
                    // El cuerno que baja va hacia fuera: no te lo clava.
                    let own = axes(if self.follow { self.head } else { s.body }).1;
                    self.hand = if goal[0] * own[0] + goal[1] * own[1] < 0.0 { 1.0 } else { -1.0 };
                }
                Star::Emblem if t < 2.7 => {
                    goal = ahead(self, 62.0, 1.35);
                    height = 1.5 + 1.0 * ease(0.2, 2.6, t);
                    quick = 3.6;
                }
                Star::Emblem if t < 3.7 => {
                    // Pasa por encima, dejando el fuego.
                    goal = on([-0.5, 0.0, 0.2]);
                    (height, quick) = (2.75, 3.4);
                    close = true;
                }
                Star::Spiral => {
                    let up = ease(0.7, 4.4, t);
                    goal = if t < 0.7 { ahead(self, 50.0, 1.2) } else { ahead(self, 66.0, 1.15 + 0.15 * up) };
                    height = 0.55 + 2.0 * up - ease(4.7, 5.8, t) * (2.55 - self.temper.height);
                    quick = 3.9;
                }
                Star::Orbit => {
                    let wide = 1.58 * ease(0.0, 0.8, t) + room * (1.0 - ease(0.0, 0.8, t));
                    goal = ahead(self, 58.0, wide);
                    height = 1.35 + (t * 2.1).sin() * 0.6;
                    (quick, top) = (4.4, 9.0);
                }
                Star::Hang => {
                    goal = self.around(on([1.12, 0.0, 0.0]), 1.0);
                    height = 1.72;
                    (quick, face) = (3.6, Some(s.body));
                    close = true;
                }
                Star::Curl if curled => {
                    // Aterriza a un lado, y se arrima según recoge las alas.
                    goal = on([0.6 + 1.0 * self.fly.x.clamp(0.0, 1.0), 0.0, 0.14]);
                    let gap = (goal[0] - self.at[0]).hypot(goal[1] - self.at[2]);
                    height = self.floor + 0.02 + (gap * 1.6 - 0.12).clamp(0.0, 1.2);
                    goal = self.around(goal, 0.9);
                    (quick, face) = (3.4, Some(s.body));
                    close = true;
                }
                Star::Shroud if t - dt < 2.05 && t >= 2.05 => {
                    // Reaparece al otro lado.
                    self.side = -self.side;
                    self.spot = self.spot.map(|v| -v);
                    (self.at[0], self.at[2]) = (-self.at[0], -self.at[2]);
                    self.vel = [0.0; 3];
                    goal = self.spot;
                }
                _ => {}
            }
        }
        if lands && !self.air {
            height = self.floor;
            face = Some(s.body - self.side * 14.0);
        }
        let clear = self.clear();
        if !close {
            if self.at[1] > 1.75 && far < clear * 0.92 {
                // Encima de ti no baja: primero sale.
                height = height.max(2.35);
            } else if self.at[1] < 2.15 || height < 2.15 {
                goal = self.around(goal, clear);
            }
        }
        let d = [goal[0] - self.at[0], goal[1] - self.at[2]];
        let w = [self.you[0] + d[0] * quick, self.you[1] + d[1] * quick];
        let size = w[0].hypot(w[1]).max(1e-4);
        let k = ((self.pace * 1.7).max(top) / size).min(1.0);
        self.push(w.map(|v| v * k), if top > 6.0 { 40.0 } else { 26.0 }, dt);
        // Sube y baja con algo de inercia, como si pesara.
        let up = height - self.at[1];
        self.vel[1] += (up * 34.0 - self.vel[1] * 9.5) * dt;
        // El que baja a sentarse planea.
        let fall = if nature == Nature::Lander && !self.air { -1.5 } else { -14.0 };
        self.vel[1] = self.vel[1].max(fall);
        self.at[0] += self.vel[0] * dt;
        self.at[1] += self.vel[1].clamp(-14.0, 12.0) * dt;
        self.at[2] += self.vel[2] * dt;
        if !close {
            self.make_way(clear * 0.96, dt);
        }
        if lands && !self.air && self.at[1] <= self.floor + 0.05 {
            self.bump = (-self.vel[1] / 3.0).clamp(0.3, 0.9);
            (self.at[1], self.vel[1]) = (self.floor, 0.0);
            if nature == Nature::Lander {
                // Ahí se queda: ni un paso más.
                self.spot = [self.at[0], self.at[2]];
                self.play(Act::Sit);
            }
        }
        let to = face.unwrap_or(if self.speed() > 1.3 { heading([self.vel[0], self.vel[2]]) } else { s.body });
        self.face(to, if top > 6.0 { 9.0 } else { 6.0 }, dt);
        // Aletea más deprisa para subir; a mucha velocidad, planea a ratos.
        let glide = ease(5.5, 7.5, self.speed()) * ease(-0.2, 0.5, (self.clock * 1.1).sin());
        let beat = (2.3 + self.vel[1].clamp(-1.5, 3.0) * 0.55 + self.speed() * 0.05) * (1.0 - glide * 0.85) * self.temper.beat;
        self.flap = (self.flap + beat * dt).rem_euclid(1.0);
        self.stride = (self.stride + dt * 1.2) % 2.0;
    }

    /// Subida a tu hombro. Baja de un salto para embestir, o si te quedas en el
    /// aire o nadando, y vuelve a subirse en cuanto puede.
    fn ride(&mut self, s: &Sight) {
        let dt = s.dt;
        let (f, r) = axes(s.body);
        let at = lower(SHOULDER, self.crouch.x, [0.2, 0.08]);
        let seat = [r[0] * at[0] + f[0] * at[2], at[1], r[1] * at[0] + f[1] * at[2]];
        let charge = self.doing(Star::Charge) && !self.follow;
        let off = charge || self.aloft > 0.9;
        let put = |b: &mut Brain, to: V3| {
            b.vel = std::array::from_fn(|k| (to[k] - b.at[k]) / dt);
            b.at = to;
        };
        if self.perched && !off {
            self.bumps(dt);
            self.at = seat;
            self.vel = [0.0; 3];
            self.fly.to(0.0, 12.0, 1.0, dt);
            // Va mirando adonde tú, y se mece con tus pasos.
            self.stride = (self.stride + self.pace * 0.4 * dt) % 2.0;
            self.face(s.body, 14.0, dt);
            self.yaw = s.body + turn(self.yaw - s.body).clamp(-16.0, 16.0);
            return;
        }
        if self.perched {
            self.perched = false;
            self.from = self.at;
            self.spot = [f[0] * 0.95 + r[0] * 0.95, f[1] * 0.95 + r[1] * 0.95];
            self.jump = if charge { 0.0 } else { -1.0 };
        }
        // Los saltos: una parábola entre los dos sitios, vayas donde vayas.
        if self.jump >= 0.0 {
            let up = !charge;
            let old = self.jump;
            self.jump += dt / if up { 0.52 } else { 0.5 };
            let u = self.jump.min(1.0);
            let end = if up { seat } else { [self.spot[0], self.floor, self.spot[1]] };
            let high = if up { 0.55 } else { 0.35 };
            let to = [self.from[0] + (end[0] - self.from[0]) * u, self.from[1] + (end[1] - self.from[1]) * u + high * 4.0 * u * (1.0 - u), self.from[2] + (end[2] - self.from[2]) * u];
            put(self, to);
            self.air = false;
            self.face(s.body, 9.0, dt);
            if self.jump >= 1.0 && old < 1.0 {
                (self.jump, self.bump, self.vel) = (-1.0, 0.9, [0.0; 3]);
                if up {
                    self.perched = true;
                    self.play(Act::Stand);
                }
            }
            return;
        }
        if charge {
            // Escarba, embiste, frena derrapando, da la vuelta y vuelve.
            let t = self.since;
            let run = [(1.45, 0.0), (2.35, 3.4), (2.75, 3.75), (3.35, 3.75), (4.45, 0.0)];
            let along = |t: f32| {
                let mut v = 0.0;
                for w in run.windows(2) {
                    let ((a, x), (b, y)) = (w[0], w[1]);
                    if t >= b {
                        v = y;
                    } else if t > a {
                        let u = (t - a) / (b - a);
                        // Arranca con fuerza, y al frenar se va parando.
                        v = x + (y - x) * if y > x && x == 0.0 { u * u * (1.6 - 0.6 * u) } else if y > x { u * (2.0 - u) } else { ease(0.0, 1.0, u) };
                    }
                }
                v
            };
            let v = along(t);
            let to = [self.spot[0] + f[0] * v, self.floor, self.spot[1] + f[1] * v];
            put(self, to);
            self.vel[1] = 0.0;
            self.bumps(dt);
            self.fly.to(0.0, 12.0, 1.0, dt);
            let back = (2.85..4.35).contains(&t);
            self.face(s.body + if back { 178.0 } else { 0.0 }, 9.0, dt);
            self.pace_stride(dt);
            if t > 4.75 {
                (self.jump, self.from) = (0.0, self.at);
                self.play(Act::Stand);
            }
            return;
        }
        self.walk(s);
        let far = self.at[0].hypot(self.at[2]);
        if !off && !self.air && far < 1.7 && self.at[1] <= self.floor + 0.06 && self.act != Act::Cheer && self.since > 0.25 {
            (self.jump, self.from) = (0.0, self.at);
        }
    }

    /// Por su hilo: sale disparada hacia arriba, baja hasta tu cara, te mira y
    /// vuelve a subir para caer donde estaba.
    fn descend(&mut self, s: &Sight) {
        let (dt, t) = (s.dt, self.since);
        let (f, r) = axes(s.body);
        let hung = [f[0] * 1.25 + r[0] * 0.5, f[1] * 1.25 + r[1] * 0.5];
        self.air = true;
        self.bumps(dt);
        self.fly.to(1.0, 9.0, 0.95, dt);
        let end = self.long;
        let leave = t > end - 1.0;
        let to = if leave { self.spot } else { hung };
        let high = if t < 0.9 { 2.7 } else if t < 3.4 { 2.7 - 1.35 * ease(0.9, 3.4, t) } else if t < end - 2.0 { 1.35 + (self.clock * 1.1).sin() * 0.04 } else if leave { self.floor } else { 1.35 + 1.1 * ease(end - 2.0, end - 1.1, t) };
        let d = [to[0] - self.at[0], to[1] - self.at[2]];
        self.push(d.map(|v| (v * 6.0).clamp(-5.0, 5.0)), 40.0, dt);
        self.vel[1] += ((high - self.at[1]) * 60.0 - self.vel[1] * 13.0) * dt;
        self.at[0] += self.vel[0] * dt;
        self.at[1] = (self.at[1] + self.vel[1] * dt).max(self.floor);
        self.at[2] += self.vel[2] * dt;
        // De cara a ti.
        self.face(heading([-self.at[0], -self.at[2]]), 5.0, dt);
        self.stride = (self.stride + dt * 1.1) % 2.0;
        if t + dt >= end - 0.02 && self.at[1] < self.floor + 0.1 {
            self.air = false;
            self.bump = 0.7;
        }
    }

    /// A ras de suelo, sin pasos. Si se hunde, viaja por debajo y sale por otro
    /// lado.
    fn glide(&mut self, s: &Sight) {
        let (dt, t) = (s.dt, self.since);
        self.bumps(dt);
        self.air = true;
        self.fly.to(1.0, 9.0, 0.9, dt);
        // Si te agachas, acecha a tu lado con medio cuerpo dentro del suelo.
        let low = self.crouch.x.clamp(0.0, 1.0) * 0.4;
        let deep = match self.act {
            _ if self.follow => low,
            Act::Hide => ease(0.15, 0.95, t) * (1.0 - ease(2.55, 2.75, t)),
            // Se asoma hasta los ojos, mira a los lados y sale de golpe.
            Act::Star if self.temper.star == Star::Hide => ease(0.35, 1.25, t) * (1.0 - ease(2.95, 3.15, t)),
            Act::Peek => ease(0.1, 0.8, t) * (1.0 - 0.36 * ease(1.0, 1.4, t) * (1.0 - ease(3.0, 3.15, t))) * (1.0 - ease(3.2, 3.35, t)),
            _ => low,
        };
        let up = deep < self.sunk.x;
        self.sunk.to(deep, if up { 13.0 } else { 8.0 }, if up { 0.5 } else { 0.95 }, dt);
        let buried = self.doing(Star::Hide);
        let (hiding, gone) = ((self.act == Act::Hide || buried) && !self.follow, if buried { 1.35 } else { 1.0 });
        if hiding && t - dt < gone && t >= gone {
            // Al otro lado de ti, más o menos.
            let (angle, far) = (heading([self.at[0], self.at[2]]) + self.between(120.0, 240.0), self.temper.room * self.between(1.0, 1.45));
            let f = axes(angle).0;
            self.spot = [f[0] * far, f[1] * far];
            self.side = -self.side;
        }
        let goal = self.around(self.goal(s), self.clear());
        let d = [goal[0] - self.at[0], goal[1] - self.at[2]];
        let stays = !self.follow && !hiding && !matches!(self.act, Act::Stand | Act::Stroll);
        let quick = if hiding && self.sunk.x > 0.8 { 3.4 } else if stays { 0.0 } else if self.follow { 3.4 } else { 1.9 };
        let w = [self.you[0] + d[0] * quick, self.you[1] + d[1] * quick];
        let size = w[0].hypot(w[1]).max(1e-4);
        let k = ((self.pace * 1.7).max(if self.follow { 5.0 } else { 2.8 }) / size).min(1.0);
        self.push(w.map(|v| v * k), 22.0, dt);
        self.at[0] += self.vel[0] * dt;
        self.at[2] += self.vel[2] * dt;
        self.make_way(self.clear(), dt);
        let floor = if self.floor < -1.5 { -0.4 } else { self.floor };
        let old = self.at[1];
        self.at[1] += (floor - self.at[1]) * (dt * 9.0).min(1.0);
        self.vel[1] = (self.at[1] - old) / dt;
        let to = if self.speed() > 1.0 {
            heading([self.vel[0], self.vel[2]])
        } else if hiding || matches!(self.act, Act::Peek | Act::Cheer) {
            heading([-self.at[0], -self.at[2]])
        } else {
            s.body - self.side * 18.0
        };
        self.face(to, 6.0, dt);
        self.flap = (self.flap + dt * 0.5 * self.temper.beat).rem_euclid(1.0);
    }

    /// Mirar, parpadear y mover las orejas.
    fn senses(&mut self, s: &Sight) {
        let dt = s.dt;
        self.look_for -= dt;
        if self.look_for <= 0.0 {
            let pick = self.dice();
            self.look = if self.follow {
                if pick < 0.3 { Look::You } else { Look::Ahead }
            } else if pick < 0.42 {
                Look::You
            } else if pick < 0.55 {
                Look::Ahead
            } else {
                Look::Around(self.between(-62.0, 62.0), self.between(-22.0, 14.0))
            };
            self.look_for = self.between(0.7, 2.8);
        }
        let to = match self.look {
            _ if self.act == Act::Sleep => [0.0, 0.0],
            Look::Ahead => [0.0, 0.0],
            Look::Around(y, p) => [y, p],
            Look::You => {
                let away = self.at[0].hypot(self.at[2]).max(0.2);
                let to = heading([-self.at[0], -self.at[2]]);
                let up = 1.55 - (self.at[1] + self.temper.eyes);
                if self.perched && self.temper.nature == Nature::Percher { [16.0, 34.0] } else if self.perched { [-58.0, -8.0] } else { [turn(to - self.yaw).clamp(-72.0, 72.0), -up.atan2(away).to_degrees().clamp(-30.0, 38.0)] }
            }
        };
        let quick = if self.act == Act::Sleep { 3.0 } else { 10.0 };
        self.gaze[0].to(to[0], quick, 0.95, dt);
        self.gaze[1].to(to[1], quick, 0.95, dt);
        self.blink -= dt;
        if self.blink < 0.0 {
            self.blink = self.between(1.8, 5.5);
        }
        let shut = self.act == Act::Sleep || self.blink < 0.13;
        self.lids += (f32::from(shut) - self.lids) * (dt * if self.act == Act::Sleep { 6.0 } else { 40.0 }).min(1.0);
        self.leap.to(f32::from(self.leaping()), 20.0, 1.0, dt);
        // Al abalanzarse salta: no da pasos.
        let steps = f32::from(self.act != Act::Pounce || self.air);
        for (gait, to) in self.gait.iter_mut().zip([self.vel[0].hypot(self.vel[2]) * steps, self.spin.abs() * 0.0045 * steps]) {
            *gait += (to - *gait) * (dt * 14.0).min(1.0);
        }
        self.style += (self.gait[0] - self.style).clamp(-7.0 * dt, 7.0 * dt);
        for i in 0..2 {
            self.ears[i] *= 1.0 - (dt * 9.0).min(1.0);
            if self.dice() < dt * 0.35 && self.ears[i] < 0.02 {
                self.ears[i] = 1.0;
            }
        }
    }
}

impl Brain {
    /// En mitad de un salto, sin pisar ni volar.
    pub fn leaping(&self) -> bool {
        !self.air && !self.perched && (self.vel[1] > 0.4 || self.at[1] > self.floor + 0.04)
    }
}

impl Brain {
    /// Zancadas por segundo a una velocidad: las grandes las dan más largas.
    pub fn steps(&self, v: f32) -> f32 {
        (1.35 + v * 0.42) * if self.temper.nature == Nature::Runner { 0.74 } else { 1.0 }
    }
    /// A qué altura está el suelo respecto a tus pies.
    pub fn ground(&self) -> f32 {
        self.floor
    }
    /// Hacia dónde vas.
    pub fn course(&self) -> f32 {
        self.head
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOG: Temper = Temper { nature: Nature::Walker, acts: &[(Act::Sit, 1.0), (Act::Stroll, 1.0), (Act::Chase, 1.0), (Act::Sleep, 1.0)], room: 1.2, height: 0.0, eyes: 0.6, beat: 1.0, star: Star::None, every: 20.0 };
    const CROW: Temper = Temper { nature: Nature::Percher, acts: &[(Act::Preen, 1.0), (Act::Flutter, 1.0)], room: 1.1, height: 1.5, eyes: 0.3, beat: 1.0, star: Star::Perch, every: 12.0 };

    fn go(b: &mut Brain, seconds: f32, speed: f32, body: f32) {
        let f = axes(body).0;
        for _ in 0..(seconds * 144.0) as usize {
            let dt = 1.0 / 144.0;
            b.step(&Sight { dt, step: [f[0] * speed * dt, 0.0, f[1] * speed * dt], body, ground: true, ..Default::default() });
        }
    }

    #[test]
    fn stays_behind_and_catches_up() {
        let mut b = Brain::new(DOG, 5);
        go(&mut b, 2.0, 0.0, 0.0);
        let start = b.at;
        // Un instante después de arrancar sigue donde estaba: tú te alejas.
        go(&mut b, 0.15, 5.6, 0.0);
        assert!(b.at[2] < start[2] - 0.5, "{:?}", b.at);
        go(&mut b, 3.0, 5.6, 0.0);
        assert!(b.at[2].abs() < 1.6 && (b.speed() - 5.6).abs() < 0.8, "{:?} a {}", b.at, b.speed());
        go(&mut b, 3.0, 0.0, 0.0);
        assert!(b.speed() < 1.6 && b.at[0].hypot(b.at[2]) < 2.6);
    }

    #[test]
    fn does_things_when_you_stop_and_leaves_them_when_you_go() {
        let mut b = Brain::new(DOG, 9);
        let mut seen = std::collections::HashSet::new();
        for _ in 0..400 {
            go(&mut b, 0.25, 0.0, 40.0);
            seen.insert(format!("{:?}", b.act));
            assert!(b.at.iter().all(|v| v.is_finite()) && b.at[0].hypot(b.at[2]) < 3.4);
        }
        assert!(["Sit", "Stroll", "Chase", "Sleep", "Stand"].iter().all(|a| seen.contains(*a)), "{seen:?}");
        go(&mut b, 0.6, 4.3, 40.0);
        assert_eq!(b.act, Act::Stand);
    }

    #[test]
    fn crouches_with_you_and_stands_up_for_you() {
        let mut b = Brain::new(DOG, 4);
        go(&mut b, 1.0, 0.0, 0.0);
        for _ in 0..80 {
            b.step(&Sight { dt: 0.0125, ground: true, sneak: true, ..Default::default() });
        }
        assert!(b.crouch.x > 0.9);
        b.step(&Sight { dt: 0.0125, ground: true, hurt: true, ..Default::default() });
        assert_eq!(b.act, Act::Roar);
        // Con otro golpe seguido no vuelve a empezar.
        go(&mut b, 1.0, 0.0, 0.0);
        let since = b.since;
        b.step(&Sight { dt: 0.0125, ground: true, hurt: true, ..Default::default() });
        assert!(b.since > since && b.crouch.x < 0.1);
    }

    #[test]
    fn a_bird_lands_on_your_head_and_takes_off() {
        let mut b = Brain::new(CROW, 3);
        go(&mut b, 12.0, 0.0, 90.0);
        assert!(b.perched, "{:?} {:?}", b.act, b.at);
        // Encima de la cabeza, ni dentro ni flotando ni con los pies por fuera.
        assert!(b.at[0].hypot(b.at[2]) < 0.14 && (b.at[1] - CROWN[1]).abs() < 0.02, "{:?}", b.at);
        // Al rato se va ella sola, y vuelve.
        let (mut away, mut back) = (false, false);
        for _ in 0..240 {
            go(&mut b, 0.25, 0.0, 90.0);
            away |= !b.perched;
            back |= away && b.perched;
        }
        assert!(away && back);
        while !b.perched {
            go(&mut b, 0.25, 0.0, 90.0);
        }
        go(&mut b, 0.5, 5.0, 90.0);
        assert!(!b.perched);
    }

    #[test]
    fn every_star_comes_out_by_itself_now_and_then() {
        for (star, nature) in [(Star::Tilt, Nature::Ghost), (Star::Hiss, Nature::Walker), (Star::Emblem, Nature::Swimmer), (Star::Curl, Nature::Flyer), (Star::Hide, Nature::Ghost), (Star::Orbit, Nature::Flyer), (Star::Charge, Nature::Rider), (Star::Cloak, Nature::Lander), (Star::Thread, Nature::Walker)] {
            let mut b = Brain::new(Temper { nature, star, every: 14.0, height: 1.2, ..DOG }, 11);
            let (mut times, mut last, mut spent) = (0, false, 0.0);
            for _ in 0..(90 * 8) {
                go(&mut b, 0.125, 0.0, 30.0);
                let on = b.act == Act::Star;
                times += i32::from(on && !last);
                spent += if on { 0.125 } else { 0.0 };
                last = on;
                assert!(b.at.iter().all(|v| v.is_finite()) && b.at[0].hypot(b.at[2]) < 5.2 && b.at[1] > -0.1, "{star:?}: {:?}", b.at);
            }
            assert!((2..=7).contains(&times), "{star:?}: {times}");
            assert!(spent < 60.0, "{star:?} no para: {spent} s de 90");
        }
    }

    /// Yendo contigo también enseña algo de vez en cuando, sin parar ni perderse.
    #[test]
    fn it_shows_off_on_the_way_too() {
        for (star, nature) in [(Star::Perch, Nature::Percher), (Star::Tilt, Nature::Flyer), (Star::Hiss, Nature::Walker), (Star::Emblem, Nature::Swimmer), (Star::Spiral, Nature::Swimmer), (Star::Orbit, Nature::Flyer), (Star::Curl, Nature::Flyer), (Star::Hide, Nature::Ghost), (Star::Shroud, Nature::Flyer), (Star::Blaze, Nature::Runner), (Star::Charge, Nature::Rider), (Star::Cloak, Nature::Lander), (Star::Thread, Nature::Walker)] {
            for speed in [4.3, 5.6] {
                let mut b = Brain::new(Temper { nature, star, every: 14.0, height: 1.2, ..DOG }, 11);
                go(&mut b, 3.0, speed, 30.0);
                let (mut times, mut last, mut spent) = (0, false, 0.0);
                for _ in 0..(120 * 8) {
                    go(&mut b, 0.125, speed, 30.0);
                    let on = b.act == star.on_foot();
                    times += i32::from(on && !last);
                    spent += if on { 0.125 } else { 0.0 };
                    last = on;
                    assert!(b.follow && b.at.iter().all(|v| v.is_finite()) && b.at[0].hypot(b.at[2]) < 5.2, "{star:?}: {:?}", b.at);
                }
                assert!((3..=8).contains(&times), "{star:?} a {speed}: {times}");
                assert!(spent < 66.0, "{star:?} no para: {spent} s de 120");
            }
        }
    }

    /// La Muerte se hunde del todo en su pozo y sale por otro lado.
    #[test]
    fn the_reaper_goes_under_and_comes_back() {
        let mut b = Brain::new(Temper { nature: Nature::Ghost, star: Star::Hide, every: 9.0, ..DOG }, 3);
        go(&mut b, 2.0, 0.0, 0.0);
        let (mut trips, mut under, mut from) = (0, false, [0.0f32; 3]);
        for _ in 0..60 * 20 {
            let old = b.at;
            go(&mut b, 0.05, 0.0, 0.0);
            if !under && b.sunk.x > 0.95 {
                (under, from) = (true, old);
            } else if under && b.sunk.x < 0.05 {
                under = false;
                trips += 1;
                assert!((b.at[0] - from[0]).hypot(b.at[2] - from[2]) > 0.8, "sale por el mismo sitio: {from:?} {:?}", b.at);
            }
        }
        assert!(trips >= 3, "{trips}");
    }

    #[test]
    fn a_teleport_or_a_long_frame_does_not_throw_it() {
        for temper in [DOG, CROW, Temper { nature: Nature::Winged, height: 1.3, ..DOG }] {
            let mut b = Brain::new(temper, 7);
            go(&mut b, 1.0, 5.6, 0.0);
            b.step(&Sight { dt: 0.007, step: [900.0, 40.0, -300.0], ground: true, ..Default::default() });
            b.step(&Sight { dt: 1.7, step: [2.0, 0.0, 0.0], ground: true, ..Default::default() });
            go(&mut b, 1.0, 0.0, 0.0);
            assert!(b.at.iter().all(|v| v.abs() < 5.0), "{:?} {:?}", temper.nature, b.at);
        }
    }
}
