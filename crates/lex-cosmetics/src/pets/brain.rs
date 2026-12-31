//! La cabeza de una mascota. Vive en el mundo, no pegada a ti: si echas a
//! correr se queda atrás y te alcanza. Su sitio es tu costado, nunca delante: ahí se
//! queda, y ahí hace lo suyo cuando llevas un rato sin hacer nada. Si te giras a mirarla,
//! está donde la dejaste; si lo que has cambiado es de dirección, se va otra vez a tu lado.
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
    /// Hacia dónde está tu cuerpo, lo que tienes la cabeza girada respecto a él y los grados
    /// que miras hacia abajo.
    pub body: f32,
    pub turned: f32,
    pub nod: f32,
    /// Lo ves con tus ojos, no desde fuera: ni en tu cabeza ni rodeándote la verías.
    pub first: bool,
    pub ground: bool,
    pub sneak: bool,
    pub mood: Mood,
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
}

/// A qué estás tú, que es de lo que depende cuánto puede llamar la atención.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Mood {
    /// Con alguien a quien no perder de vista, o recién salido de una pelea.
    Alert,
    /// A lo tuyo: andando, picando, construyendo.
    #[default]
    Busy,
    /// Un momento quieto: a lo mejor la estás mirando.
    Easy,
    /// No haces nada: puede lucirse, y hasta pasarte por delante.
    Free,
}

impl Act {
    pub const ALL: [Act; 30] = [Act::Stand, Act::Stroll, Act::Sit, Act::Lie, Act::Sleep, Act::Scratch, Act::Stretch, Act::Shake, Act::Chase, Act::Pounce, Act::Howl, Act::Roar, Act::Fire, Act::Dig, Act::Flutter, Act::Preen, Act::Peck, Act::Circle, Act::Loop, Act::Cheer, Act::Sniff, Act::Stomp, Act::Smash, Act::Burst, Act::Reap, Act::Hide, Act::Peek, Act::Strike, Act::Clock, Act::Star];
    /// Lo hace en su sitio y sin abultar: vale también si estás pendiente de otra cosa.
    pub const fn quiet(self) -> bool {
        matches!(self, Act::Stand | Act::Sit | Act::Lie | Act::Sleep | Act::Scratch | Act::Stretch | Act::Shake | Act::Preen | Act::Peck | Act::Sniff)
    }
}

/// Una voltereta: coge impulso, da la vuelta entera por un aro y se asienta. Lo que
/// dura cada parte.
const FLIP: [f32; 3] = [0.34, 1.0, 0.5];
/// En qué punto va.
#[derive(Clone, Copy, Default, Debug)]
pub struct Flip {
    /// Lo que lleva girado hacia atrás, en grados: el cuerpo entero, de una pieza.
    pub turned: f32,
    /// Lo que se adelanta y lo que sube, en bloques.
    pub out: [f32; 2],
    /// Encogida en mitad de la vuelta, y abierta de golpe al salir de ella.
    pub tuck: f32,
    pub open: f32,
    /// Tumbada en el aire, como quien entra en un rizo.
    pub level: f32,
    /// Segundos desde que empezó a girar.
    since: f32,
}
impl Flip {
    /// Lo deprisa que gira (0–1), visto con ese retraso: así ondean detrás las telas.
    pub fn rush(&self, late: f32) -> f32 {
        let x = ((self.since - late) / FLIP[1]).clamp(0.0, 1.0);
        4.0 * x * (1.0 - x)
    }
}

/// Cómo se mueve por el mundo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Nature {
    /// Por el suelo.
    Walker,
    /// Por el suelo, y vuela cuando corres.
    Winged,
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

/// Tu costado: entre estos ángulos desde hacia donde miras, a cada lado, y en cuál se pone.
const BESIDE: [f32; 2] = [80.0, 144.0];
const ASIDE: f32 = 104.0;
/// A cuántos grados del centro de tu vista se cuenta que la estás mirando, y cuántos
/// segundos aguanta ahí la que vuela a la altura de tus ojos.
const LOOKED: f32 = 23.0;
const STARED: f32 = 8.0;
/// Dónde se posa, respecto a tu cuerpo: en el hombro derecho o en la cabeza.
const SHOULDER: V3 = [0.49, 1.45, 0.02];
const CROWN: V3 = [-0.1, 1.885, -0.03];
/// Al agacharte, ese sitio baja y se adelanta.
fn lower(at: V3, crouch: f32, [down, on]: [f32; 2]) -> V3 {
    [at[0], at[1] - crouch * down, at[2] + crouch * on]
}
/// Lo que tarda en llegar a tu cabeza, dando la vuelta por detrás, y lo que se queda.
const LAP: f32 = 1.5;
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
    /// Si ese salto es el de bajar.
    down: bool,
    /// Cuánto ha crecido flotando sobre ti (0–1).
    pub swell: f32,
    /// Lo que sube o baja y lo deprisa que va, sin tirones: para inclinarse.
    pub climb: f32,
    pub drift: f32,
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
    /// Puede lucirse, y cuánto lleva delante de tus ojos o a tu espalda, que no es su sitio.
    free: bool,
    front: f32,
    rear: f32,
    /// Lo que llevas mirándola.
    pub watched: f32,
    /// Hacia dónde mirabas cuando empezó con lo que hace: lo acaba donde lo empezó.
    stage: f32,
    /// Aún no se sabe hacia dónde miras: falta ponerla a tu lado.
    lost: bool,
    /// Lo que le dura la alegría de que hayas ganado: la enseña cuando paras.
    joy: f32,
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
            down: false,
            from: [0.0; 3],
            swell: 0.0,
            climb: 0.0,
            drift: 0.0,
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
            free: false,
            front: 0.0,
            rear: 0.0,
            watched: 0.0,
            stage: 0.0,
            lost: true,
            joy: 0.0,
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
            Act::Loop => FLIP[0] + FLIP[1] + FLIP[2],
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
        (self.act, self.since, self.stage) = (act, 0.0, self.head);
    }

    /// Qué hacer ahora que no pasa nada.
    fn bored(&mut self) {
        // Pendiente de otra cosa, se está quieta: solo lo que no abulta, y a ratos.
        let free = self.free;
        if !free && self.dice() < 0.5 {
            self.play(Act::Stand);
            self.long += 1.5;
            return;
        }
        // Lleva mucho rato aburrida: a dormir.
        let acts = self.temper.acts;
        let sleepy = acts.iter().any(|a| a.0 == Act::Sleep);
        if sleepy && self.still > 24.0 && self.dice() < 0.4 {
            return self.play(Act::Sleep);
        }
        // Mientras la miras no se va de paseo.
        let looked = self.watched > 0.0;
        let fits = |a: &&(Act, f32)| a.0 != Act::Sleep && (free || a.0.quiet()) && !(looked && a.0 == Act::Stroll);
        let all: f32 = acts.iter().filter(fits).map(|a| a.1).sum();
        let mut left = self.dice() * all;
        for &(act, how) in acts.iter().filter(fits) {
            left -= how;
            if left <= 0.0 {
                if act == Act::Stroll {
                    // Por tu costado, sin cruzarse por delante.
                    let (angle, far) = (self.head + self.side * self.between(BESIDE[0] + 8.0, BESIDE[1]), self.between(self.temper.room * 0.95, self.temper.room * 1.6));
                    let f = axes(angle).0;
                    self.spot = [f[0] * far, f[1] * far];
                }
                return self.play(act);
            }
        }
        self.play(Act::Stand);
    }

    /// La voltereta que está dando.
    pub fn flip(&self) -> Option<Flip> {
        if self.act != Act::Loop {
            return None;
        }
        let [gather, spin, rest] = FLIP;
        let t = self.since;
        let (x, y) = (((t - gather) / spin).clamp(0.0, 1.0), ((t - gather - spin) / rest).clamp(0.0, 1.0));
        let round = ease(0.0, 1.0, x);
        // Se echa hacia delante para coger impulso; al acabar se pasa un pelo y vuelve.
        let lean = ease(0.0, gather, t) * (1.0 - ease(gather, gather + 0.3, t));
        let turned = 360.0 * (round * 1.036 - ease(0.0, 1.0, y) * 0.036) - 15.0 * lean;
        // El aro: el que vuela tumbado lo hace grande; el que va de pie, sobre sí mismo.
        let wide = self.temper.room * if self.temper.nature == Nature::Lander { 0.2 } else { 0.36 };
        let (sin, cos) = (round * std::f32::consts::TAU).sin_cos();
        Some(Flip {
            turned,
            out: [wide * sin, wide * (1.0 - cos) - 0.09 * lean],
            tuck: ease(0.02, 0.3, x) * (1.0 - ease(0.62, 0.92, x)),
            open: ease(0.72, 1.0, x) * (1.0 - ease(0.3, 1.0, y)),
            level: ease(0.0, gather, t) * (1.0 - ease(0.1, 0.9, y)),
            since: t - gather,
        })
    }
    /// Dónde se la ve: en mitad de una voltereta, algo apartada de su sitio.
    pub fn seen(&self) -> V3 {
        let Some(f) = self.flip() else { return self.at };
        let on = axes(self.yaw).0;
        [self.at[0] + on[0] * f.out[0], self.at[1] + f.out[1], self.at[2] + on[1] * f.out[0]]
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
        // La voltereta no empieza hasta que está en el aire.
        if self.act != Act::Loop || self.since > 0.0 || self.fly.x > 0.94 && self.at[1] > self.floor + 0.7 {
            self.since += dt;
        }
        // Cinco vueltas: lo que tardan en coincidir las dos olas de la cola.
        self.wag = (self.wag + (1.9 + self.speed() * 1.25) * dt).rem_euclid(5.0 * std::f32::consts::TAU);
        self.orbit = (self.orbit + (74.0 + self.pace * 16.0) * dt).rem_euclid(360.0);
        if self.doing(Star::Burst) {
            let turned = |t: f32| 1440.0 * ease(0.1, 4.0, t);
            self.whirl = (self.whirl + turned(self.since) - turned(self.since - dt)).rem_euclid(1440.0);
        }
        self.size.to(1.0, 9.0, 0.55, dt);
        if self.lost {
            // Aparece ya en su sitio.
            (self.lost, self.head) = (false, turn(s.body + s.turned));
            self.stage = self.head;
            let out = axes(self.head + ASIDE * self.side).0.map(|v| v * self.temper.room);
            (self.at[0], self.at[2], self.spot, self.yaw) = (out[0], out[1], out, s.body);
        }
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
        // Su sitio va con tus ojos, no con tus pasos: aunque andes de lado o hacia atrás,
        // no se te pone delante.
        self.head = turn(self.head + turn(s.body + s.turned - self.head) * (dt * if self.pace > 0.7 { 7.0 } else { 3.0 }).min(1.0));

        // ¿Va contigo o a lo suyo?
        let far = self.at[0].hypot(self.at[2]);
        let before = self.follow;
        self.follow = if self.follow { self.pace > 0.45 || far > self.temper.room * 2.0 } else { self.pace > 0.8 || far > self.temper.room * 2.6 };
        // Una voltereta ya empezada la acaba, que es a tu lado; lo demás lo deja.
        let whole = self.act == Act::Loop && self.since > 0.0;
        if self.follow && !before {
            let right = axes(self.head).1;
            self.side = if self.at[0] * right[0] + self.at[2] * right[1] < -0.1 { -1.0 } else { 1.0 };
            if !whole {
                self.play(Act::Stand);
            }
        }
        if self.follow {
            // Si das media vuelta se queda en el lado en el que está: no te cruza.
            let right = axes(self.head).1;
            if (self.at[0] * right[0] + self.at[2] * right[1]) * self.side < -0.3 * self.temper.room {
                self.side = -self.side;
            }
        }
        if before && !self.follow {
            // Llega y se queda por donde estaba.
            let far = far.max(0.01);
            let near = far.clamp(self.temper.room * 0.8, self.temper.room * 1.35) / far;
            self.spot = [self.at[0] * near, self.at[2] * near];
            if !whole {
                self.play(Act::Stand);
                self.long = 1.2;
            }
        }
        let free = s.mood == Mood::Free;
        if free && !self.free && self.since_star > self.temper.every * 0.6 {
            // Ya no estás a nada: lo primero, lo suyo, si hace rato que no. El agujero,
            // cuando ya ha crecido.
            self.due = self.due.min(if self.temper.star == Star::Burst { 10.0 } else { 0.7 });
        }
        self.free = free;
        if !self.free && !self.act.quiet() && self.act != Act::Cheer && !whole {
            // Has vuelto, o hay alguien: lo deja todo y se va a su sitio.
            self.play(Act::Stand);
        }
        self.keep_beside(s);
        self.stars(s);
        // Has ganado: lo celebra en cuanto paras. En plena pelea estorbaría.
        self.joy = if s.cheer { 4.0 } else { (self.joy - dt).max(0.0) };
        if self.joy > 0.0 && !self.follow && self.still > 0.35 && self.front <= 0.0 {
            self.joy = 0.0;
            self.play(Act::Cheer);
        }
        // Te han dado: se levanta, se le quitan las ganas de siesta.
        if s.hurt && !matches!(self.act, Act::Stand | Act::Cheer) && !whole {
            self.play(Act::Stand);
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
        self.drift += (self.speed() - self.drift) * (dt * 16.0).min(1.0);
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
    /// Los grados que hay del centro de tu vista a ella.
    fn off_view(&self, s: &Sight) -> f32 {
        let (f, (down, on)) = (axes(s.body + s.turned).0, s.nod.to_radians().sin_cos());
        let [x, z] = [self.at[0], self.at[2]];
        let up = self.at[1] + self.temper.eyes * 0.6 - 1.62 + self.crouch.x * 0.35;
        let along = (x * f[0] + z * f[1]) * on - up * down;
        (along / (x * x + z * z + up * up).sqrt().max(0.05)).clamp(-1.0, 1.0).acos().to_degrees()
    }
    /// Da vueltas a tu alrededor, o va a posarse en ti: pasa por donde sea.
    fn rounds(&self) -> bool {
        self.act == Act::Circle || self.act == Act::Star && matches!(self.temper.star, Star::Orbit | Star::Spiral | Star::Emblem | Star::Perch)
    }
    /// Su sitio es tu costado. Si has cambiado de dirección y se ha quedado delante, o a tu
    /// espalda, se vuelve a tu lado por donde le pille más cerca. Si la estás mirando se queda.
    fn keep_beside(&mut self, s: &Sight) {
        let (dt, view, flies) = (s.dt, s.body + s.turned, self.fly.x > 0.5);
        // La que nada en círculos cuenta por el centro de sus vueltas, que va algo más atrás.
        let swims = self.temper.nature == Nature::Swimmer && !self.follow;
        let own = turn(heading([self.at[0], self.at[2]]) - view);
        let off = if swims { turn(heading(self.goal()) - view) } else { own };
        let ahead = if swims { off.abs() < BESIDE[0] + 14.0 || own.abs() < 58.0 } else { off.abs() < BESIDE[0] };
        let set = self.perched || self.jump >= 0.0 || self.at[1] > 1.95 || self.rounds() && !s.first;
        // Con prisa o con alguien delante, ni mirándola.
        let calm = matches!(s.mood, Mood::Easy | Mood::Free);
        let seen = calm && !set && !self.follow && self.off_view(s) < LOOKED * if self.watched > 0.0 { 1.35 } else { 1.0 };
        self.watched = if seen { self.watched + dt } else { 0.0 };
        if seen && self.act == Act::Stroll {
            self.spot = [self.at[0], self.at[2]];
            self.play(Act::Stand);
        }
        let busy = !matches!(self.act, Act::Stand | Act::Stroll);
        // A la altura de tus ojos estorba: la ves un rato, y a su sitio.
        let stays = seen && (busy || !flies || self.watched < STARED);
        self.front = if !set && !stays && ahead { self.front + dt } else { 0.0 };
        self.rear = if !set && off.abs() > BESIDE[1] { self.rear + dt } else { 0.0 };
        let wait = match (s.mood, flies) {
            (Mood::Alert, true) => 0.08,
            (Mood::Alert, false) => 0.35,
            (Mood::Busy, true) => 0.4,
            (Mood::Busy, false) => 0.9,
            (_, true) => 0.6,
            (_, false) => 1.2,
        };
        if self.follow || self.front < wait && (busy || self.rear < 1.6) {
            return;
        }
        if (12.0..168.0).contains(&off.abs()) {
            self.side = off.signum();
        }
        let to = view + (ASIDE + if swims { 12.0 } else { 0.0 }) * self.side;
        (self.spot, self.rear) = (axes(to).0.map(|v| v * self.temper.room * 1.05), 0.0);
        if busy {
            self.play(Act::Stand);
        }
    }
    /// Hacia dónde se pone cuando no va a ningún sitio: casi como tú, algo hacia fuera. Si la
    /// miras, se vuelve hacia ti. Y el fuego, con tus ojos, hacia fuera: que no te cruce.
    fn faces(&self, s: &Sight) -> f32 {
        if s.first && self.spits() {
            self.stage + self.side * 74.0
        } else if self.watched > 0.35 {
            heading([-self.at[0], -self.at[2]]) + self.side * 24.0
        } else {
            s.body + self.side * 8.0
        }
    }
    /// Está echando algo por la boca.
    fn spits(&self) -> bool {
        self.act == Act::Fire || self.act == Act::Star && matches!(self.temper.star, Star::Blaze | Star::Venom | Star::Hiss)
    }

    /// Te tapa: se quita de ahí a la carrera.
    fn hurried(&self) -> bool {
        self.front > 0.35 || self.front > 0.08 && self.fly.x > 0.5
    }

    /// Su animación propia: en cuanto puede lucirse, y luego cada cierto tiempo.
    fn stars(&mut self, s: &Sight) {
        let (star, dt) = (self.temper.star, s.dt);
        self.since_star = if self.act == Act::Star { 0.0 } else { self.since_star + dt };
        let seated = self.perched && star != Star::Charge || self.temper.nature == Nature::Lander && self.fly.x > 0.1 || s.first && star == Star::Perch;
        if star == Star::None || self.act == Act::Star || self.follow || !self.free || seated {
            return;
        }
        self.due -= dt;
        let calm = matches!(self.act, Act::Stand | Act::Stroll | Act::Sit | Act::Lie | Act::Preen | Act::Sniff) && self.jump < 0.0;
        if self.due < 0.0 && calm && self.still > 1.4 {
            self.due = self.temper.every * self.between(0.85, 1.25);
            self.play(Act::Star);
        }
    }

    /// Dónde quiere estar, y hacia dónde mirar si no se mueve.
    fn goal(&self) -> [f32; 2] {
        if self.follow {
            let (f, r) = axes(self.head);
            let back = 0.34 + self.pace.min(6.0) * 0.05;
            let out = self.temper.room * self.side;
            return [r[0] * out - f[0] * back, r[1] * out - f[1] * back];
        }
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
        let goal = self.goal();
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
            if self.since < 0.6 {
                // Salta hacia fuera, no por delante de ti.
                face = Some(self.stage + 76.0 * self.side);
            }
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
                // De paseo, sin prisa; si te estorba, a la carrera.
                let (fast, most) = if self.hurried() { (4.2, 26.0) } else { (1.5, 9.0) };
                let k = (dist * 2.6).min(fast) / d[0].hypot(d[1]).max(1e-4);
                (d.map(|v| v * k), most)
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
            let to = self.faces(s);
            let off = turn(to - self.yaw).abs();
            let calm = match self.act {
                Act::Stand if self.watched > 0.35 => off > 12.0,
                Act::Stand => self.since < 1.0 && off > 50.0,
                _ => s.first && self.spits() && self.since < 0.9,
            };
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
        // Lo mismo, desde hacia donde mirabas al empezar: ahí lo acaba aunque te gires.
        let (sf, sr) = axes(self.stage);
        let there = |p: V3| [sr[0] * p[0] + sf[0] * p[2], sr[1] * p[0] + sf[1] * p[2]];
        let crown = lower(CROWN, self.crouch.x, [0.25, 0.05]);
        // En tu cabeza: va contigo hasta que te muevas, se canse o quieras verla.
        if self.perched {
            let [x, z] = on(crown);
            self.at = [x, crown[1], z];
            self.vel = [0.0; 3];
            self.spin = 0.0;
            self.yaw = s.body;
            self.fly.to(0.0, 12.0, 1.0, dt);
            self.rest -= dt;
            if matches!(self.act, Act::Flutter | Act::Cheer) {
                self.flap = (self.flap + dt * 4.1).rem_euclid(1.0);
            }
            if self.pace > 1.0 || self.aloft > 0.25 || self.act == Act::Cheer || s.first || (self.rest <= 0.0 && self.act == Act::Stand) {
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
            Nature::Lander if self.air => self.follow || !s.ground || self.still < 1.3 || tricks,
            Nature::Lander => self.follow || left,
            _ => true,
        };
        let lands = matches!(nature, Nature::Winged | Nature::Lander);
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

        let mut goal = self.goal();
        let mut height = self.temper.height + (self.clock * 1.9).sin() * 0.07 - self.crouch.x * 0.35;
        let (mut quick, mut top) = (3.3, 5.0f32);
        let mut face = None;
        let (t, room) = (self.since, self.temper.room);
        // Un punto más adelante de su vuelta a tu alrededor, a tantos grados y a esa
        // distancia de ti: va por el círculo, sin acortar por dentro. Con tus ojos no te
        // rodea: da la vuelta ahí, a tu lado.
        let hub = if s.first { there([self.side * (room + 0.8), 0.0, -0.55]) } else { [0.0; 2] };
        let ahead = |b: &Brain, angle: f32, wide: f32| {
            let wide = if s.first { wide * 0.6 } else { wide };
            let at = [b.at[0] - hub[0], b.at[2] - hub[1]];
            let far = at[0].hypot(at[1]).max(0.05);
            let (on, go) = (axes(heading(at) + 90.0 * b.side).0, wide * angle.to_radians().sin());
            std::array::from_fn(|k| hub[k] + at[k] * wide / far + on[k] * go)
        };
        // Si va a ponerse encima de ti, o pegada.
        let mut close = false;
        if self.act == Act::Circle && !self.follow {
            goal = ahead(self, 48.0, room * 1.15);
            height += 0.25 + (self.clock * 1.3).sin() * 0.4;
            quick = 3.0;
        }
        if nature == Nature::Swimmer && !self.follow && self.act != Act::Circle {
            // Nunca para: da vueltas pequeñas en su sitio.
            let on = axes(self.clock * 128.0 * self.side).0.map(|v| v * 0.56);
            goal = [goal[0] * 1.12 + on[0], goal[1] * 1.12 + on[1]];
            height = self.temper.height - 0.1 + (self.clock * 1.4).sin() * 0.26;
            quick = 3.0;
        } else if nature == Nature::Swimmer && !self.follow {
            // Te rodea subiendo y bajando.
            goal = ahead(self, 58.0, room * 1.25);
            height = self.temper.height + (self.clock * 0.8).sin() * 0.3;
            quick = 2.4;
        }
        if self.temper.star == Star::Burst {
            // Si no haces nada sube sobre tu cabeza y va creciendo; si vuelves, encoge.
            let over = self.free && !self.follow && self.still > 1.6 && !s.first;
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
        if self.act == Act::Star {
            match self.temper.star {
                Star::Perch if t < LAP => {
                    goal = ahead(self, 52.0, 1.25 - 0.2 * ease(0.5, LAP, t));
                    height = 1.6 + 0.8 * ease(0.0, LAP, t);
                    quick = 3.2;
                }
                Star::Perch => {
                    goal = on(crown);
                    close = true;
                    let gap = (goal[0] - self.at[0]).hypot(goal[1] - self.at[2]);
                    let seat = crown[1];
                    height = seat + 0.02 + (gap * 2.0 - 0.1).clamp(0.0, 0.6);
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
                    let own = axes(s.body).1;
                    self.hand = if goal[0] * own[0] + goal[1] * own[1] < 0.0 { 1.0 } else { -1.0 };
                }
                Star::Emblem if t < 2.7 => {
                    goal = ahead(self, 62.0, 1.35);
                    height = 1.5 + 1.0 * ease(0.2, 2.6, t);
                    quick = 3.6;
                }
                Star::Emblem if t < 3.7 => {
                    // Pasa por encima, dejando el fuego.
                    goal = there([-0.5, 0.0, 0.2]);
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
                    goal = self.around(there([1.14 * self.side, 0.0, -0.1]), 1.0);
                    height = 1.72;
                    (quick, face) = (3.6, Some(self.stage));
                    close = true;
                }
                Star::Curl if curled => {
                    // Aterriza a un lado, y se arrima según recoge las alas.
                    goal = there([0.6 + 1.0 * self.fly.x.clamp(0.0, 1.0), 0.0, 0.0]);
                    let gap = (goal[0] - self.at[0]).hypot(goal[1] - self.at[2]);
                    height = self.floor + 0.02 + (gap * 1.6 - 0.12).clamp(0.0, 1.2);
                    goal = self.around(goal, 0.9);
                    (quick, face) = (3.4, Some(self.stage));
                    close = true;
                }
                Star::Shroud if t - dt < 2.05 && t >= 2.05 => {
                    // Reaparece en tu otro costado.
                    self.side = -self.side;
                    self.spot = axes(self.head + ASIDE * self.side).0.map(|v| v * far.clamp(room * 0.9, room * 1.3));
                    (self.at[0], self.at[2]) = (self.spot[0], self.spot[1]);
                    self.vel = [0.0; 3];
                    goal = self.spot;
                }
                _ => {}
            }
        }
        if lands && !self.air {
            height = self.floor;
            face = Some(self.faces(s));
        }
        if self.hurried() {
            // Se quita de delante por abajo, y deprisa.
            height = (height - 0.6 * ease(0.0, 0.15, self.front)).max(self.floor + 0.3);
            (quick, top) = (5.4, 8.5);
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
        let to = face.unwrap_or(if self.speed() > 1.3 { heading([self.vel[0], self.vel[2]]) } else { self.faces(s) });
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
        let charge = self.doing(Star::Charge);
        // En tu hombro no la verías con tus ojos: va andando a tu lado.
        let off = charge || self.aloft > 0.9 || s.first;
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
            // Va en el hombro derecho: baja por ese lado.
            (self.side, self.head) = (1.0, turn(s.body + s.turned));
            self.spot = axes(self.head + ASIDE).0.map(|v| v * 1.2);
            let hops = charge || s.first && self.aloft <= 0.9;
            (self.jump, self.down) = (if hops { 0.0 } else { -1.0 }, hops);
        }
        if self.jump >= 0.0 && self.down && !off {
            // La interrumpes bajando: desde donde vaya, vuelve a subir.
            (self.jump, self.from, self.down) = (0.0, self.at, false);
        }
        // Los saltos: una parábola entre los dos sitios, vayas donde vayas.
        if self.jump >= 0.0 {
            let up = !self.down;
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
                (self.jump, self.bump, self.vel, self.down) = (-1.0, 0.9, [0.0; 3], false);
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
            // Hacia fuera, que por delante estorbaría.
            let (v, way) = (along(t), self.stage + 98.0 * self.side);
            let out = axes(way).0;
            let to = [self.spot[0] + out[0] * v, self.floor, self.spot[1] + out[1] * v];
            put(self, to);
            self.vel[1] = 0.0;
            self.bumps(dt);
            self.fly.to(0.0, 12.0, 1.0, dt);
            let back = (2.85..4.35).contains(&t);
            self.face(way + if back { 178.0 } else { 0.0 }, 9.0, dt);
            self.pace_stride(dt);
            if t > 4.75 {
                (self.jump, self.from) = (0.0, self.at);
                self.play(Act::Stand);
            }
            return;
        }
        // Sube por el lado de su hombro: si está al otro, primero te rodea.
        let own = self.at[0] * r[0] + self.at[2] * r[1] > 0.2;
        if !off {
            self.side = 1.0;
            if !own {
                self.spot = r.map(|v| v * self.temper.room);
            }
        }
        self.walk(s);
        let far = self.at[0].hypot(self.at[2]);
        if !off && own && !self.air && far < 1.7 && self.at[1] <= self.floor + 0.06 && self.act != Act::Cheer && self.since > 0.25 {
            (self.jump, self.from) = (0.0, self.at);
        }
    }

    /// Por su hilo: sale disparada hacia arriba, baja a tu lado hasta la altura de tu cara,
    /// te mira y vuelve a subir para caer donde estaba.
    fn descend(&mut self, s: &Sight) {
        let (dt, t) = (s.dt, self.since);
        let hung = axes(self.stage + 94.0 * self.side).0.map(|v| v * 1.3);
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
            // En tu otro costado, más o menos.
            self.side = -self.side;
            let (angle, far) = (self.head + self.side * self.between(BESIDE[0] + 8.0, 132.0), self.temper.room * self.between(1.0, 1.45));
            let f = axes(angle).0;
            self.spot = [f[0] * far, f[1] * far];
        }
        let goal = self.around(self.goal(), self.clear());
        let d = [goal[0] - self.at[0], goal[1] - self.at[2]];
        let stays = !self.follow && !hiding && !matches!(self.act, Act::Stand | Act::Stroll);
        let hurry = self.follow || self.hurried();
        let quick = if hiding && self.sunk.x > 0.8 { 3.4 } else if stays { 0.0 } else if hurry { 3.4 } else { 1.9 };
        let w = [self.you[0] + d[0] * quick, self.you[1] + d[1] * quick];
        let size = w[0].hypot(w[1]).max(1e-4);
        let k = ((self.pace * 1.7).max(if hurry { 5.0 } else { 2.8 }) / size).min(1.0);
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
            self.faces(s)
        };
        self.face(to, 6.0, dt);
        self.flap = (self.flap + dt * 0.5 * self.temper.beat).rem_euclid(1.0);
    }

    /// Mirar, parpadear y mover las orejas.
    fn senses(&mut self, s: &Sight) {
        let dt = s.dt;
        self.look_for -= dt;
        if self.watched > 0.15 {
            // Si la miras, te mira.
            (self.look, self.look_for) = (Look::You, 0.6);
        }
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
            _ if matches!(self.act, Act::Sleep | Act::Loop) => [0.0, 0.0],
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
    /// Zancadas por segundo a una velocidad: las de patas cortas dan más.
    pub fn steps(&self, v: f32) -> f32 {
        (1.35 + v * 0.42) * self.temper.beat
    }
    /// A qué altura está el suelo respecto a tus pies.
    pub fn ground(&self) -> f32 {
        self.floor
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
            b.step(&Sight { dt, step: [f[0] * speed * dt, 0.0, f[1] * speed * dt], body, ground: true, mood: if speed == 0.0 { Mood::Free } else { Mood::Busy }, ..Default::default() });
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
        // Te dan un golpe mientras dormía: se levanta, pero no hace nada más.
        b.play(Act::Sleep);
        b.step(&Sight { dt: 0.0125, ground: true, hurt: true, ..Default::default() });
        assert_eq!(b.act, Act::Stand);
        go(&mut b, 1.0, 0.0, 0.0);
        assert!(b.crouch.x < 0.1);
    }

    /// Has ganado: lo celebra, pero cuando paras.
    #[test]
    fn it_cheers_when_you_stop() {
        let mut b = Brain::new(DOG, 4);
        go(&mut b, 2.0, 5.6, 0.0);
        b.step(&Sight { dt: 0.0125, step: [0.0, 0.0, 0.07], ground: true, cheer: true, ..Default::default() });
        for _ in 0..60 {
            go(&mut b, 0.025, 5.6, 0.0);
            assert_eq!(b.act, Act::Stand);
        }
        let mut seen = false;
        for _ in 0..60 {
            go(&mut b, 0.025, 0.0, 0.0);
            seen |= b.act == Act::Cheer;
        }
        assert!(seen);
    }

    /// Qué puede hacer cada manera de moverse.
    const EVERY: [(Star, Nature); 13] = [(Star::Perch, Nature::Percher), (Star::Tilt, Nature::Flyer), (Star::Hiss, Nature::Walker), (Star::Emblem, Nature::Swimmer), (Star::Spiral, Nature::Swimmer), (Star::Orbit, Nature::Flyer), (Star::Curl, Nature::Flyer), (Star::Hide, Nature::Ghost), (Star::Shroud, Nature::Flyer), (Star::Burst, Nature::Flyer), (Star::Charge, Nature::Rider), (Star::Cloak, Nature::Lander), (Star::Thread, Nature::Walker)];
    const SHOWY: &[(Act, f32)] = &[(Act::Circle, 1.0), (Act::Roar, 1.0), (Act::Loop, 1.0), (Act::Shake, 1.0), (Act::Stroll, 1.0)];

    /// Andando, de lado, quieto mirando a alguien o girando la cámara: va contigo y nada
    /// más, y por delante de tus ojos no se queda.
    #[test]
    fn it_only_keeps_you_company_unless_you_are_idle() {
        for (star, nature) in EVERY {
            let mut b = Brain::new(Temper { nature, star, acts: SHOWY, every: 9.0, height: 1.2, ..DOG }, 11);
            go(&mut b, 20.0, 0.0, 30.0);
            let (mut ahead, mut most, mut lately) = (0.0f32, 0.0f32, 0.0f32);
            for i in 0..90 * 90 {
                let (t, dt) = (i as f32 / 90.0, 1.0 / 90.0);
                // Cada pocos segundos, otra cosa.
                let (speed, way, turning) = [(5.6, 0.0, 30.0), (4.3, 90.0, 12.0), (0.0, 0.0, 0.0), (0.0, 0.0, 95.0), (4.3, -90.0, -20.0), (3.0, 180.0, 0.0), (0.0, 0.0, -150.0), (5.6, 45.0, -60.0)][(t / 3.0) as usize % 8];
                let view = if i == 0 { 30.0 } else { b.head + turn(lately - b.head) } + turning * dt;
                lately = view;
                let f = axes(view + way).0;
                b.step(&Sight { dt, step: [f[0] * speed * dt, 0.0, f[1] * speed * dt], body: view, ground: true, mood: Mood::Alert, ..Default::default() });
                // Una voltereta ya empezada la acaba.
                assert!(b.act.quiet() || i < 2 || b.act == Act::Loop && t < 3.0, "{star:?}: {:?} a los {t:.1} s", b.act);
                let off = turn(heading([b.at[0], b.at[2]]) - view).abs();
                let seen = !b.perched && off < 50.0 && b.at[0].hypot(b.at[2]) > 0.35 && b.at[1] > 0.6;
                ahead = if seen { ahead + dt } else { 0.0 };
                most = most.max(ahead);
            }
            assert!(most < 0.75, "{star:?} se te queda delante {most:.2} s");
        }
    }

    /// Quieto y con tus ojos, haga lo que haga lo hace a tu costado. Si cambias de dirección y
    /// se queda delante, enseguida se va a tu lado.
    #[test]
    fn its_place_is_beside_you() {
        for (star, nature) in EVERY {
            for mood in [Mood::Easy, Mood::Free] {
                let mut b = Brain::new(Temper { nature, star, acts: SHOWY, every: 9.0, height: 1.2, ..DOG }, 7);
                let (mut view, mut lately, mut ahead, mut most, mut beside, mut n) = (30.0f32, 0.0f32, 0.0f32, 0.0f32, 0, 0);
                for i in 0..90 * 160 {
                    let (t, dt) = (i as f32 / 90.0, 1.0 / 90.0);
                    let turn_of = (t / 16.0) as usize;
                    if turn_of > 0 && t % 16.0 < 0.4 {
                        view += [60.0, -100.0, 150.0, 35.0, -70.0, 180.0, 90.0][turn_of % 7] / 0.4 * dt;
                    }
                    b.step(&Sight { dt, body: view, nod: 6.0, first: true, ground: true, mood, ..Default::default() });
                    let off = turn(heading([b.at[0], b.at[2]]) - view).abs();
                    ahead = if off < 64.0 && b.at[1] < 1.95 && b.watched <= 0.0 { ahead + dt } else { 0.0 };
                    (most, lately) = if ahead > most { (ahead, t) } else { (most, lately) };
                    if t % 16.0 > 5.0 {
                        n += 1;
                        beside += i32::from((60.0..160.0).contains(&off) || b.sunk.x > 0.5);
                    }
                }
                let part = beside as f32 / n as f32;
                // El segador va de un lado a otro por debajo del suelo, y la viuda acaba en su hilo.
                assert!(most < 2.4 && part > if matches!(star, Star::Hide | Star::Thread) { 0.86 } else { 0.93 }, "{star:?} {mood:?}: delante {most:.2} s a los {lately:.1}; a tu lado, {:.0} %", part * 100.0);
            }
        }
    }

    /// Te giras a mirarla, y ahí está: no se te escapa, y te mira.
    #[test]
    fn if_you_look_at_it_it_stays_and_looks_back() {
        for (star, nature) in EVERY.into_iter().filter(|e| e.1 != Nature::Swimmer) {
            let mut b = Brain::new(Temper { nature, star: Star::None, acts: SHOWY, height: 1.2, ..DOG }, 7);
            let look = |b: &mut Brain, seconds: f32, body: f32, nod: f32| {
                for _ in 0..(seconds * 90.0) as usize {
                    b.step(&Sight { dt: 1.0 / 90.0, body, nod, first: true, ground: true, mood: Mood::Easy, ..Default::default() });
                }
            };
            look(&mut b, 6.0, 30.0, 6.0);
            let (at, to) = (b.at, heading([b.at[0], b.at[2]]));
            let nod = (1.62 - b.at[1] - DOG.eyes * 0.6).atan2(at[0].hypot(at[2])).to_degrees();
            assert!((80.0..140.0).contains(&turn(to - 30.0).abs()), "{star:?} {nature:?}: {:.0}°", turn(to - 30.0));
            look(&mut b, 3.4, to, nod);
            let gone = (b.at[0] - at[0]).hypot(b.at[2] - at[2]);
            assert!(gone < 0.4 && b.watched > 3.0, "{star:?} {nature:?}: se ha ido {gone:.2}");
            assert!(turn(heading([-b.at[0], -b.at[2]]) - b.yaw).abs() < 62.0, "{star:?} {nature:?}: te da la espalda");
            // Y al volver a lo tuyo la tienes otra vez al lado.
            look(&mut b, 4.0, 30.0, 6.0);
            assert!((70.0..150.0).contains(&turn(heading([b.at[0], b.at[2]]) - 30.0).abs()));
        }
    }

    /// Lo deja a medias en cuanto vuelves, y con permiso vuelve a lucirse.
    #[test]
    fn tricks_stop_at_once_and_come_back() {
        for (star, nature) in EVERY {
            let mut b = Brain::new(Temper { nature, star, acts: SHOWY, every: 9.0, height: 1.2, ..DOG }, 5);
            let mut stars = 0;
            for _ in 0..4 {
                let mut spent = 0.0;
                while b.act != Act::Star && !b.perched && spent < 45.0 {
                    go(&mut b, 0.1, 0.0, 30.0);
                    spent += 0.1;
                }
                stars += i32::from(b.act == Act::Star || b.perched);
                go(&mut b, 1.0, 0.0, 30.0);
                // Mueves la cámara: ni un truco más.
                for i in 0..90 * 6 {
                    b.step(&Sight { dt: 1.0 / 90.0, body: 30.0, ground: true, mood: Mood::Easy, ..Default::default() });
                    assert!(b.act.quiet() || i < 2, "{star:?}: {:?}", b.act);
                }
                assert!(b.at[0].hypot(b.at[2]) < 2.6 && b.sunk.x < 1.01, "{star:?}: {:?}", b.at);
            }
            assert!(stars >= 3, "{star:?}: {stars} de 4");
        }
    }

    /// La voltereta da la vuelta entera, sin tirones, y sale por donde entró.
    #[test]
    fn a_flip_goes_all_the_way_round() {
        for nature in [Nature::Flyer, Nature::Lander, Nature::Winged] {
            let mut b = Brain::new(Temper { nature, height: 1.2, ..DOG }, 3);
            go(&mut b, 4.0, 0.0, 0.0);
            b.play(Act::Loop);
            let (mut last, mut before, mut top, mut n) = (0.0f32, b.seen(), 0.0f32, 0);
            while b.act == Act::Loop && n < 2000 {
                b.step(&Sight { dt: 1.0 / 144.0, ground: true, mood: Mood::Free, ..Default::default() });
                n += 1;
                let Some(f) = b.flip() else { break };
                let at = b.seen();
                assert!((f.turned - last).abs() < 4.6, "{nature:?}: {last} → {}", f.turned);
                assert!((0..3).all(|k| (at[k] - before[k]).abs() < 0.05), "{nature:?}: {before:?} → {at:?}");
                (last, before, top) = (f.turned, at, top.max(f.turned));
            }
            assert!((last - 360.0).abs() < 1.0 && (360.0..380.0).contains(&top), "{nature:?}: {last} {top}");
            assert!((0..3).all(|k| (b.seen()[k] - before[k]).abs() < 0.05));
        }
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
