//! Cómo se mueve cada ala. De normal aletea: de pie, andando y corriendo, cada
//! una con su ritmo y su recorrido. Y cada cierto tiempo hace lo suyo, según lo
//! que es: el fénix se consume y renace, las espadas salen lanzadas, el dragón
//! del End aparece en otro sitio… En el aire, agachado y nadando toma su propia
//! postura, y cada una tiene su manera de saltar.
//!
//! Los números son grados. Hombro: `close` cuánto se cierra hacia atrás (0 = a
//! los lados, 90 = hacia atrás), `raise` cuánto sube y `pitch` cuánto se inclina.
//! Codo: `fold` cuánto se dobla hacia arriba y `back` cuánto va hacia atrás (con
//! menos de 0, hacia delante). Piezas: `fan` −1 recogidas, 0 en su sitio, 1
//! abiertas del todo; `bend` se curvan hacia atrás; `twist` giran sobre sí mismas.

use crate::formula::*;

/// Una pluma, un dedo, una hoja…: cuál es de cuántas, de fuera (0) a dentro.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub i: usize,
    pub n: usize,
    /// 1 el ala izquierda, −1 la derecha.
    pub k: f32,
}
impl Piece {
    /// Su sitio, de 0 (fuera) a 1 (dentro).
    pub fn t(&self) -> f32 {
        if self.n > 1 { self.i as f32 / (self.n - 1) as f32 } else { 0.0 }
    }
    fn f(&self) -> f32 {
        self.i as f32
    }
    /// Un número distinto para cada una, siempre el mismo.
    fn odd(&self) -> f32 {
        ((self.i * 137 + if self.k > 0.0 { 41 } else { 0 }) % 360) as f32
    }
}

type Each = std::rc::Rc<dyn Fn(Piece) -> M>;
fn each(f: impl Fn(Piece) -> M + 'static) -> Each {
    std::rc::Rc::new(f)
}
fn none() -> Each {
    each(|_| M::N(0.0))
}

#[derive(Clone)]
pub struct Dance {
    /// Cuánto dura lo suyo, en segundos.
    pub lasts: f32,
    /// Cuentas que se hacen antes, una vez por fotograma.
    pub before: Vec<(usize, M)>,
    pub pitch: M,
    pub close: M,
    pub raise: M,
    pub fold: M,
    pub back: M,
    pub fan: Each,
    /// 1: plegadas del todo, una encima de otra.
    pub shut: Each,
    pub bend: Each,
    pub twist: Each,
    /// Grados de más sobre su sitio.
    pub swing: Each,
    /// Se separa hacia donde apunta, sube y se va hacia atrás.
    pub out: Each,
    pub lift: Each,
    pub depth: Each,
    pub size: Each,
    /// El ala entera: se desplaza (hacia fuera, arriba, atrás) y crece.
    pub shift: [M; 3],
    pub whole: M,
    /// Cuánto le afectan el paso, la caída y los giros, y cuánto se sacude.
    pub bounce: f32,
    pub shake: f32,
}

// --- el aleteo de siempre ---

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// Huesos con piel u hojas: la ola va del hombro a cada dedo.
    Arm,
    /// Plumas: las de fuera llegan más tarde.
    Plume,
    /// Suelto en el aire: además se separa y vuelve.
    Loose,
}
/// Aletear: cuántas veces (1 = una cada dos segundos de pie, el doble de deprisa
/// corriendo), cuánto se cierra y sube el hombro, se dobla el codo, se junta el
/// abanico y se curvan las puntas, y cuánto tarda en llegar de una a otra.
#[derive(Clone, Copy)]
struct Flap {
    kind: Kind,
    pace: f32,
    /// Cerrada de pie, en grados.
    rest: f32,
    close: f32,
    raise: f32,
    fold: f32,
    fan: f32,
    curl: f32,
    lag: f32,
    /// Más de 0: se queda abierta y se cierra de golpe. Menos: al revés.
    skew: f32,
    from: f32,
}
/// Dragón: grande, como quien se mantiene en el aire.
const DRAKE: Flap = Flap { kind: Kind::Arm, pace: 1.0, rest: 39.5, close: 24.0, raise: 12.0, fold: 13.0, fan: 17.0, curl: 11.0, lag: 34.0, skew: 24.0, from: 0.0 };
/// Demonio: se recoge y se abre hacia arriba.
const FIEND: Flap = Flap { pace: 1.12, close: 19.0, raise: 15.0, fold: 17.0, fan: 24.0, curl: 9.0, lag: 28.0, skew: -20.0, ..DRAKE };
/// Pluma: la ola pasa de una pluma a otra.
const PLUME: Flap = Flap { kind: Kind::Plume, pace: 0.74, rest: 38.0, close: 17.0, raise: 8.0, fold: 8.0, fan: 13.0, curl: 9.0, lag: 40.0, skew: 12.0, from: 0.0 };
/// Lo que flota: respira y se separa por turnos.
const FLOAT: Flap = Flap { kind: Kind::Loose, pace: 0.72, rest: 37.0, close: 15.0, raise: 9.0, fold: 0.0, fan: 18.0, curl: 13.0, lag: 40.0, skew: 0.0, from: 0.0 };

impl Flap {
    /// De −1 a 1, con la fuerza de cada momento.
    fn wave(&self, lag: f32) -> M {
        var("e") * wave(self.pace, lag - self.from, self.skew)
    }
    /// Le pone a un ala su aleteo, que es lo que hace casi siempre.
    fn on(self, d: Dance) -> Dance {
        let f = self;
        let usual = |level: u8, m: M| var(&format!("wn{level}")) * m;
        let late = move |p: Piece| match f.kind {
            Kind::Arm => f.lag * (1.6 + p.f() * 0.5),
            Kind::Plume => f.lag * (1.6 + (1.0 - p.t()) * 2.2),
            Kind::Loose => f.lag * p.f(),
        };
        let (fan, bend, twist, out, depth) = (d.fan.clone(), d.bend.clone(), d.twist.clone(), d.out.clone(), d.depth.clone());
        let loose = f.kind == Kind::Loose;
        Dance {
            pitch: d.pitch + usual(1, 4.0 + var("v") * 9.0),
            close: d.close + usual(1, f.rest - var("v") * 6.0 + f.wave(0.0) * f.close),
            raise: d.raise + usual(1, var("v") * 2.6 + f.wave(-65.0) * f.raise),
            fold: d.fold + usual(2, f.wave(f.lag * 0.7) * -f.fold - var("v") * 3.9),
            back: d.back + usual(2, f.wave(f.lag) * (f.curl * 0.6)),
            fan: each(move |p| fan(p) + usual(3, var("v") * 0.13 - f.wave(late(p) - f.lag * 0.6) * (f.fan * if loose { 0.038 } else { 0.026 }))),
            bend: each(move |p| bend(p) + usual(3, f.wave(late(p) + if loose { 30.0 } else { 0.0 }) * (f.curl * 1.35) - var("v") * 2.1)),
            twist: each(move |p| if loose { twist(p) + usual(3, f.wave(late(p) + 50.0) * (f.curl * 0.8)) } else { twist(p) }),
            out: each(move |p| if loose { out(p) + usual(3, f.wave(late(p)) * 1.5 + 0.8 + var("v") * 0.6) } else { out(p) }),
            depth: each(move |p| if loose { depth(p) + usual(3, f.wave(late(p) + 100.0) * 0.7 + var("v") * 0.9) } else { depth(p) }),
            ..d
        }
    }
}

fn calm(lasts: f32) -> Dance {
    let n = || M::N(0.0);
    Dance {
        lasts,
        before: Vec::new(),
        pitch: at(1, [4.0, 4.0, 10.0, 0.0]),
        close: n(),
        raise: n(),
        fold: n(),
        back: n(),
        fan: none(),
        shut: none(),
        bend: none(),
        twist: none(),
        swing: none(),
        out: none(),
        lift: none(),
        depth: none(),
        size: each(|_| M::N(1.0)),
        shift: [n(), n(), n()],
        whole: M::N(1.0),
        bounce: 1.0,
        shake: 1.0,
    }
}
/// De plumas: recogidas se apilan de verdad, como las de un pájaro.
fn plumed(lasts: f32) -> Dance {
    Dance { shut: each(|_| at(3, [0.0, 0.0, 0.9, 0.8])), ..calm(lasts) }
}

// --- con qué se escriben ---

/// Haciendo lo suyo, en el aire, agachado y nadando: lo que toque, con el retraso
/// de esa parte (1 hombro, 2 codo, 3 puntas). Lo que falta es aletear.
fn mix(level: u8, v: [M; 4]) -> M {
    let mut sum = M::N(0.0);
    for (s, v) in ["a", "c", "d", "e"].into_iter().zip(v) {
        sum = sum + var(&format!("w{s}{level}")) * v;
    }
    sum
}
/// Lo mismo con poses fijas.
fn at(level: u8, v: [f32; 4]) -> M {
    mix(level, v.map(M::N))
}
macro_rules! mix {
    ($level:literal: $a:expr, $c:expr, $d:expr, $e:expr) => {
        mix($level, [M::from($a), M::from($c), M::from($d), M::from($e)])
    };
}

/// Una cuenta propia ya hecha.
fn own(i: usize) -> M {
    var(&format!("o{i}"))
}
/// Por dónde va lo suyo: de 0 a 1.
fn turn() -> M {
    var("sc")
}
/// Cuánto lo está haciendo: 0 mientras aletea.
fn now() -> M {
    var("wa1")
}
/// El vaivén: `pace` 1 es uno cada dos segundos de pie, más deprisa cuanto más te
/// mueves. `lag` grados de retraso; con `skew` va rápido y vuelve despacio.
fn wave(pace: f32, lag: f32, skew: f32) -> M {
    let x = var("b") * pace - lag;
    if skew == 0.0 { sin(x) } else { sin(&x - cos(&x) * skew) }
}
/// Vaivenes dentro de lo suyo: `n` en total.
fn beat(n: f32, lag: f32) -> M {
    sin(turn() * (n * 360.0) - lag)
}
/// Sube de 0 a 1 entre dos momentos, suave.
pub(crate) fn rise(x: &M, a: f32, b: f32) -> M {
    smooth(clamp((x - a) * (1.0 / (b - a)), 0.0, 1.0))
}
/// Sube, se queda y baja.
pub(crate) fn arc(x: &M, a: f32, b: f32, c: f32, d: f32) -> M {
    smooth(clamp(min((x - a) * (1.0 / (b - a)), (d - x) * (1.0 / (d - c))), 0.0, 1.0))
}
/// Pasa por esos valores en esos momentos.
pub(crate) fn keys(x: &M, points: &[(f32, f32)]) -> M {
    let mut sum = M::N(points[0].1);
    for w in points.windows(2) {
        if (w[1].1 - w[0].1).abs() > 1e-3 {
            sum = sum + rise(x, w[0].0, w[1].0) * (w[1].1 - w[0].1);
        }
    }
    sum
}
/// El golpe del salto, por turnos (0–3), y el del aterrizaje (0–2).
fn kick(i: usize) -> M {
    var(["ja", "jb", "jc", "jd"][i.min(3)])
}
fn thump(i: usize) -> M {
    var(["la", "lb", "lc"][i.min(2)])
}
/// Un temblor rápido, distinto para cada pieza.
fn buzz(speed: f32, from: f32) -> M {
    sin(life() * speed + from)
}
/// Va y viene sin repetirse: dos vaivenes que nunca coinciden.
pub(crate) fn drift(speed: f32, from: f32) -> M {
    sin(life() * speed + from) * 0.65 + sin(life() * (speed * 1.73) + from * 2.1) * 0.35
}
fn step(from: f32) -> M {
    sin(var("k") + from)
}
fn fly() -> M {
    var("x")
}
fn hit() -> M {
    var("t")
}
/// Segundos desde el último salto.
fn since() -> M {
    var("tj")
}

// --- dragones y demás alas de piel ---

/// Esmeralda: se yergue, abre las alas temblando como quien ruge, y da tres
/// golpes de ala enormes.
pub fn emerald(_: f32) -> Dance {
    let air = |lag: f32| wave(1.0, lag, 24.0) * fly();
    let (roar, big) = (own(0), own(1));
    let hard = |lag: f32| beat(7.0, lag);
    Flap { pace: 0.86, close: 26.0, ..DRAKE }.on(Dance {
        before: vec![(0, arc(&turn(), 0.0, 0.13, 0.46, 0.56)), (1, arc(&turn(), 0.48, 0.56, 0.93, 1.0))],
        close: mix!(1: 38.0 - &roar * 31.0 + &big * hard(0.0) * 28.0, 16.0 + air(0.0) * 28.0, 66.0, 12.0 + wave(1.0, 0.0, 24.0) * 17.0) - kick(0) * 14.0,
        raise: mix!(1: &roar * 21.0 + &big * hard(-65.0) * 20.0, 12.0 + air(-65.0) * 18.0, -48.0, -34.0) - kick(0) * 44.0 + kick(2) * 16.0,
        fold: mix!(2: &roar * -15.0 - &big * hard(24.0) * 14.0, -12.0 - air(24.0) * 9.0, 98.0, -4.0),
        back: mix!(2: &big * hard(34.0) * 8.0, air(34.0) * 4.0, 0.0, wave(1.0, 34.0, 24.0) * 14.0),
        fan: each(move |p| {
            let late = 34.0 + p.f() * 17.0;
            mix!(3: own(0) * (0.72 + buzz(1900.0, p.odd()) * 0.06) - own(1) * hard(late) * 0.5, 0.45 - air(late) * 0.35, -1.1, -0.4) + kick(1) * 0.3
        }),
        bend: each(move |p| {
            let late = 54.0 + p.f() * 17.0;
            mix!(3: own(0) * (buzz(2300.0, p.odd()) * 3.0 - 7.0) + own(1) * hard(late) * 14.0, air(late) * 8.0, 2.0, wave(1.0, late, 24.0) * 22.0)
        }),
        whole: 1.0 + now() * &roar * 0.06,
        ..calm(4.8)
    })
}

/// Dragón del End: desaparece y aparece en otra postura, dos veces, y a la
/// tercera vuelve a su sitio.
pub fn ender(k: f32) -> Dance {
    let slow = |lag: f32| wave(0.55, lag, 0.0);
    let far = own(1);
    let c = turn();
    DRAKE.on(Dance {
        before: vec![
            (1, pick(below(&c, 0.14), 0.0, pick(below(&c, 0.48), 1.0, pick(below(&c, 0.82), -1.0, 0.0)))),
            (2, max(max(arc(&c, 0.09, 0.135, 0.145, 0.19), max(arc(&c, 0.43, 0.475, 0.485, 0.53), arc(&c, 0.77, 0.815, 0.825, 0.87))) * now(), arc(&since(), -0.05, 0.05, 0.08, 0.26))),
        ],
        whole: 1.0 - own(2) * 0.97,
        shift: [own(2) * -2.0 + now() * &far * 1.5, own(2) * 1.5 + now() * &far * 1.6, own(2) * -1.5],
        close: mix!(1: 36.0 + &far * 26.0 + drift(90.0, 0.0) * 4.0, 12.0 + slow(0.0) * 12.0, 70.0, 10.0 + slow(0.0) * 13.0),
        raise: mix!(1: 4.0 + &far * 17.0 + drift(80.0, 50.0) * 4.0, 16.0 + slow(-70.0) * 12.0, -50.0, -34.0),
        fold: mix!(2: 2.0 + &far * 26.0, -14.0 - slow(40.0) * 10.0, 104.0, -4.0),
        back: mix!(2: drift(70.0, 20.0) * 7.0, slow(50.0) * 10.0, 0.0, slow(50.0) * 14.0),
        fan: each(move |p| mix!(3: own(1) * -0.45 + drift(80.0, p.f() * 80.0) * 0.2, 0.5 - slow(80.0 + p.f() * 40.0) * 0.3, -1.2, -0.4)),
        bend: each(move |p| own(2) * 30.0 + mix!(3: drift(75.0, p.f() * 70.0) * 11.0, slow(110.0 + p.f() * 40.0) * 14.0, 2.0, slow(110.0 + p.f() * 40.0) * 24.0)),
        pitch: at(1, [4.0, 4.0, 10.0, 0.0]) + now() * drift(33.0, k * 60.0) * 4.0,
        bounce: 0.6,
        ..calm(5.4)
    })
}

/// Dragón carmesí: dos golpes de ala y una amenaza, abierto y temblando.
pub fn crimson(_: f32) -> Dance {
    let (flaps, threat) = (own(1), own(2));
    let hard = |lag: f32| beat(5.6, lag);
    let air = |lag: f32| wave(1.0, lag, 20.0) * fly();
    Flap { pace: 1.14, raise: 15.0, ..DRAKE }.on(Dance {
        before: vec![(1, arc(&turn(), 0.0, 0.05, 0.32, 0.4)), (2, arc(&turn(), 0.42, 0.49, 0.85, 0.96))],
        close: mix!(1: 44.0 + &flaps * hard(0.0) * 28.0 - &threat * 37.0, 6.0 + air(0.0) * 26.0, 38.0 + drift(90.0, 0.0) * 3.0, 14.0 + wave(1.4, 0.0, 0.0) * 12.0),
        raise: mix!(1: 1.0 + &flaps * hard(-65.0) * 18.0 + &threat * 18.0, 18.0 + air(-65.0) * 18.0, -22.0 + drift(90.0, 40.0) * 3.0, -44.0) - kick(0) * 24.0 + kick(1) * 22.0,
        fold: mix!(2: 4.0 - &flaps * hard(30.0) * 15.0 - &threat * 18.0, -14.0, 66.0, -6.0),
        fan: each(move |p| mix!(3: own(2) * 0.65 - own(1) * hard(60.0 + p.f() * 25.0) * 0.45, 0.55, -0.95 + drift(80.0, p.f() * 60.0) * 0.1, -0.5) + kick(1) * 0.35),
        bend: each(move |p| mix!(3: own(2) * buzz(2300.0, p.odd()) * 4.0 + own(1) * hard(70.0 + p.f() * 25.0) * 9.0, 0.0, 6.0, wave(1.0, 60.0 + p.f() * 30.0, 0.0) * 16.0)),
        ..calm(4.8)
    })
}

/// Dragón de lava: coge aire, se encoge temblando y entra en erupción. También
/// cada vez que saltas.
pub fn lava(_: f32) -> Dance {
    let (tense, burst) = (own(1), own(2));
    let air = |lag: f32| wave(0.8, lag, 26.0) * fly();
    let c = turn();
    Flap { pace: 0.8, fold: 16.0, curl: 14.0, ..DRAKE }.on(Dance {
        before: vec![
            (1, arc(&c, 0.04, 0.36, 0.4, 0.43)),
            (2, max((rise(&c, 0.41, 0.45) - rise(&c, 0.58, 0.98)) * now(), arc(&since(), 0.0, 0.1, 0.35, 1.0))),
        ],
        close: mix!(1: 42.0 + &tense * 26.0, 24.0 + air(0.0) * 24.0, 70.0, 16.0 + wave(0.7, 0.0, 0.0) * 13.0) - &burst * 34.0,
        raise: mix!(1: &tense * -13.0, 8.0 + air(-65.0) * 16.0, -46.0, -36.0) + &burst * 19.0,
        fold: mix!(2: 3.0 + &tense * 30.0, -6.0, 96.0, 0.0) - &burst * 20.0,
        fan: each(move |p| {
            // Revienta de dentro hacia fuera.
            let go = 0.41 + (2.0 - p.f()) * 0.018;
            let mine = max((rise(&turn(), go, go + 0.03) - rise(&turn(), 0.6, 0.98)) * now(), arc(&since(), (2.0 - p.f()) * 0.05, 0.1 + (2.0 - p.f()) * 0.05, 0.35, 1.0));
            mix!(3: own(1) * -0.6, 0.2, -1.1, -0.4) + mine * 0.7
        }),
        bend: each(move |p| (own(2) * 5.0 + own(1) * now() * 4.0) * buzz(2600.0, p.odd()) + at(3, [0.0, 2.0, 2.0, 10.0])),
        whole: 1.0 + &burst * 0.08 - &tense * now() * 0.07,
        bounce: 1.25,
        shake: 1.4,
        ..calm(5.0)
    })
}

/// Dragón de hielo: se congela. Se mueve a golpes secos, crujiendo, y al saltar
/// se queda vibrando como un cristal.
pub fn frost(_: f32) -> Dance {
    let (a, b, crack) = (own(1), own(2), own(3));
    let air = |lag: f32| wave(0.9, lag, 24.0) * fly();
    let ring = |from: f32| exp(since() * -4.5) * buzz(2900.0, from);
    Flap { pace: 0.94, fan: 22.0, ..DRAKE }.on(Dance {
        before: vec![
            // Diez pasos: un quinto moviéndose, el resto helado.
            (0, turn() * 10.0),
            (4, (floor(own(0)) + smooth(clamp(rest(own(0), 1.0) * 6.0, 0.0, 1.0))) * 72.0),
            (1, sin(own(4))),
            (2, cos(own(4))),
            (3, exp(rest(own(0), 1.0) * -8.0) * buzz(3000.0, 0.0) * now()),
        ],
        close: mix!(1: 36.0 + &a * 27.0, 10.0 + air(0.0) * 20.0, 78.0, 6.0 + wave(0.7, 0.0, 0.0) * 6.0) + &crack * 1.4 + ring(0.0) * 2.0,
        raise: mix!(1: 2.0 + &b * 14.0, 16.0 + air(-65.0) * 14.0, -52.0, -40.0) - kick(0) * 20.0,
        fold: mix!(2: &a * -16.0, -14.0, 108.0, -6.0) + &crack * 1.8,
        fan: each(move |p| mix!(3: own(if p.i % 2 == 0 { 1 } else { 2 }) * -0.5, 0.6, -1.2, -0.5) + own(3) * 0.05),
        bend: each(move |p| mix!(3: own(2) * 10.0, 4.0, 0.0, wave(0.7, 60.0 + p.f() * 30.0, 0.0) * 12.0) + own(3) * 2.5 + ring(p.odd()) * 7.0),
        bounce: 0.6,
        shake: 0.7,
        ..calm(5.0)
    })
}

/// Dragón estelar: se queda sin gravedad. Las alas se sueltan de la espalda y
/// flotan a cámara lenta, cada trozo por su lado.
pub fn stellar(k: f32) -> Dance {
    // Al saltar se abre despacio y tarda en volver.
    let open = own(0);
    let pump = own(1);
    Flap { pace: 0.78, skew: 10.0, ..DRAKE }.on(Dance {
        before: vec![(0, own(0) + (max(var("a"), arc(&since(), 0.0, 0.1, 0.9, 1.2)) - own(0)) * min(var("dt") * 2.2, 1.0)), (1, smooth(abs(sin(life() * 52.0))))],
        shift: [now() * (1.4 + drift(37.0, k * 30.0) * 1.2), now() * (1.2 + drift(29.0, 40.0 + k * 20.0) * 2.0), now() * (1.6 + drift(41.0, k * 50.0))],
        pitch: at(1, [2.0, 2.0, 8.0, 0.0]) + now() * drift(55.0, k * 60.0) * 14.0,
        close: mix!(1: 26.0 + drift(62.0, k * 25.0) * 20.0, 30.0 + drift(47.0, k * 25.0) * 8.0, 50.0 + drift(33.0, k * 20.0) * 4.0, 10.0 + &pump * 34.0) - &open * 14.0,
        raise: mix!(1: 5.0 + drift(52.0, 70.0 + k * 40.0) * 12.0, 6.0, -34.0 + drift(30.0, k * 40.0) * 4.0, -26.0 - &pump * 12.0) + &open * 12.0,
        fold: mix!(2: drift(57.0, 20.0 + k * 35.0) * 17.0 - 6.0, -6.0, 80.0 + drift(36.0, k * 40.0) * 5.0, &pump * 20.0) - &open * 8.0,
        back: mix!(2: drift(44.0, k * 80.0) * 12.0, 0.0, 0.0, &pump * 20.0),
        fan: each(move |p| mix!(3: 0.2 + drift(48.0, p.f() * 120.0 + k * 30.0) * 0.45, 0.05, -0.8 + drift(35.0, p.f() * 90.0) * 0.12, 0.1 - own(1) * 0.5) + own(0) * 0.35),
        bend: each(move |p| mix!(3: drift(56.0, p.f() * 95.0 + k * 45.0) * 20.0, drift(41.0, p.f() * 95.0) * 12.0, 14.0, own(1) * 24.0)),
        bounce: 0.5,
        shake: 0.6,
        ..calm(7.0)
    })
}

/// Demonio: las esconde en la espalda y las abre de golpe hacia arriba, dos veces.
pub fn demon(_: f32) -> Dance {
    let c = own(0);
    let air = |lag: f32| wave(1.2, lag, -20.0) * fly();
    FIEND.on(Dance {
        before: vec![(0, rest(turn() * 1.999, 1.0))],
        close: mix!(1: keys(&c, &[(0.0, 44.0), (0.2, 72.0), (0.32, 72.0), (0.42, 4.0), (0.7, 12.0), (1.0, 44.0)]), 12.0 + air(0.0) * 28.0, 72.0, 14.0 + wave(1.2, 0.0, 0.0) * 14.0) - kick(0) * 12.0,
        raise: mix!(1: keys(&c, &[(0.0, 0.0), (0.2, -20.0), (0.32, -20.0), (0.42, 30.0), (0.7, 20.0), (1.0, 0.0)]), 18.0 + air(-65.0) * 20.0, -54.0, -38.0) + kick(0) * 16.0 - kick(2) * 20.0,
        fold: mix!(2: keys(&c, &[(0.0, 0.0), (0.2, 58.0), (0.33, 58.0), (0.45, -16.0), (0.72, -8.0), (1.0, 0.0)]), -14.0, 112.0, -4.0),
        fan: each(move |p| {
            let late = p.f() * 0.03;
            mix!(3: keys(&own(0), &[(0.0, 0.0), (0.2, -1.0), (0.34 + late, -1.0), (0.44 + late, 0.75), (0.74, 0.35), (1.0, 0.0)]), 0.6, -1.4, -0.5)
        }),
        bend: each(move |p| mix!(3: keys(&own(0), &[(0.0, 0.0), (0.2, 14.0), (0.44, -10.0), (1.0, 0.0)]) + buzz(2100.0, p.odd()) * arc(&own(0), 0.42, 0.46, 0.55, 0.7) * 4.0, air(60.0) * 8.0, 6.0, wave(1.0, 60.0 + p.f() * 30.0, 0.0) * 14.0)),
        whole: 1.0 - now() * arc(&c, 0.02, 0.2, 0.33, 0.42) * 0.34 + now() * arc(&c, 0.36, 0.44, 0.6, 0.95) * 0.07,
        shake: 1.2,
        ..calm(5.4)
    })
}

/// Vampiro: revolotea como un murciélago, se envuelve en ellas y las abre de
/// repente. Al agacharte se tapa entero.
pub fn vampire(_: f32) -> Dance {
    let (bat, wrap, wide) = (own(1), own(2), own(3));
    let quick = |lag: f32| buzz(830.0, -lag);
    let c = turn();
    Flap { pace: 1.4, close: 15.0, raise: 10.0, ..FIEND }.on(Dance {
        before: vec![
            (1, max((1.0 - rise(&c, 0.26, 0.34)) * now(), var("wc1"))),
            (2, max(arc(&c, 0.3, 0.42, 0.68, 0.71) * now(), var("wd1"))),
            (3, arc(&c, 0.68, 0.72, 0.84, 0.98) * now()),
        ],
        close: at(1, [40.0, 20.0, 42.0, 12.0]) + var("we1") * wave(1.0, 0.0, 0.0) * 12.0 + &bat * quick(0.0) * 18.0 - &wrap * 32.0 - &wide * 34.0,
        raise: at(1, [2.0, 12.0, -6.0, -40.0]) + &bat * quick(-70.0) * 14.0 - &wrap * 4.0 + &wide * 16.0 - kick(0) * 20.0,
        // Los codos van hacia delante: la capa del vampiro.
        back: &wrap * -84.0 + &bat * quick(30.0) * 7.0,
        fold: at(2, [4.0, -6.0, 6.0, -2.0]) - &bat * quick(30.0) * 10.0 - &wide * 18.0 - &wrap * 4.0,
        fan: each(move |p| at(3, [0.0, 0.35, -0.1, -0.5]) - own(1) * buzz(830.0, -60.0 - p.f() * 22.0) * 0.28 + own(3) * 0.65 - own(2) * 0.25),
        bend: each(move |p| own(1) * buzz(830.0, -85.0 - p.f() * 22.0) * 10.0 - own(2) * (26.0 - p.f() * 8.0) + var("we3") * wave(1.0, 60.0 + p.f() * 30.0, 0.0) * 14.0),
        shake: 1.3,
        ..calm(5.8)
    })
}

/// Huesos: una marioneta. Se desploma, la levantan de los hilos, coloca los dedos
/// uno a uno con un chasquido y castañetea; al saltar se desmonta.
pub fn bones(_: f32) -> Dance {
    let up = own(1);
    // Llega, se pasa y se asienta.
    let click = |a: f32| {
        let t = max(turn() - a, 0.0) * 7.0;
        1.0 - exp(&t * -9.0) * cos(&t * 900.0)
    };
    let c = turn();
    Flap { pace: 0.84, lag: 44.0, ..FIEND }.on(Dance {
        before: vec![
            // 0 desplomada, con dos rebotes, y 1 colgando de los hilos.
            (1, 1.0 - rise(&c, 0.0, 0.08) + arc(&c, 0.08, 0.1, 0.1, 0.13) * 0.22 + arc(&c, 0.13, 0.145, 0.145, 0.165) * 0.08 + rise(&c, 0.24, 0.34)),
            (2, arc(&c, 0.7, 0.72, 0.84, 0.88) * now() + var("wb1") * abs(step(0.0)) * 0.6 + thump(0) * 0.8),
        ],
        close: mix!(1: 52.0 - &up * 14.0, 26.0 + wave(1.0, 0.0, 0.0) * fly() * 24.0, 48.0, 14.0 + wave(1.0, 0.0, 0.0) * 13.0),
        raise: mix!(1: -34.0 + &up * 40.0, 14.0, -64.0, -38.0) - kick(0) * 22.0,
        fold: mix!(2: 26.0 - &up * 26.0, -8.0 - wave(1.0, 40.0, 0.0) * fly() * 10.0, 38.0, -2.0),
        fan: each(move |p| mix!(3: rise(&turn(), 0.0, 0.06) * -0.65 + click(0.36 + p.f() * 0.09) * 0.95 - rise(&turn(), 0.9, 1.0) * 0.3, 0.35, -0.9, -0.4)),
        bend: each(move |p| own(2) * buzz(3300.0, p.odd()) * 7.0 + mix!(3: 0.0, wave(1.0, p.f() * 60.0, 0.0) * 8.0, 10.0, wave(1.0, 50.0 + p.f() * 40.0, 0.0) * 15.0)),
        // En el aire los huesos se sueltan, y al caer encajan de golpe.
        out: each(move |p| mix!(3: 0.0, 2.6 + drift(130.0, p.odd()) * 0.8, 0.0, 0.0) + thump(p.i) * 1.4),
        depth: each(move |p| var("wc3") * drift(110.0, p.odd()) * 1.4),
        bounce: 1.3,
        shake: 1.7,
        ..calm(6.0)
    })
}

// --- plumas ---

/// Ángel: las abre del todo, sereno, y una ola recorre las plumas de punta a punta.
pub fn angel(_: f32) -> Dance {
    let air = |lag: f32| wave(0.66, lag, 12.0) * fly();
    let proud = own(1);
    Flap { pace: 0.66, fan: 18.0, ..PLUME }.on(Dance {
        before: vec![(1, arc(&turn(), 0.02, 0.24, 0.78, 1.0))],
        close: mix!(1: 38.0 - &proud * 29.0, 12.0 + air(0.0) * 24.0, 64.0, 9.0 + wave(0.66, 0.0, 12.0) * 9.0),
        raise: mix!(1: &proud * 13.0, 13.0 + air(-65.0) * 16.0, -66.0, -62.0) - kick(0) * 30.0 + kick(2) * 14.0,
        fold: mix!(2: &proud * -11.0, -10.0, 46.0, -6.0),
        fan: each(move |p| mix!(3: own(1) * (0.62 + sin(turn() * 1080.0 - (1.0 - p.t()) * 200.0) * 0.16), 0.42 - air(90.0) * 0.3, 0.0, 0.0) + kick(1) * 0.25),
        bend: each(move |p| mix!(3: own(1) * sin(turn() * 1080.0 - 40.0 - (1.0 - p.t()) * 200.0) * 13.0, var("f") * -0.9, 0.0, 6.0)),
        ..plumed(5.6)
    })
}

/// Serafín: con dos se cubre, con dos se inclina y con dos vuela; cada par tiene
/// su momento.
pub fn seraph(pair: usize) -> impl Fn(f32) -> Dance {
    move |_| {
        let air = move |lag: f32| wave(0.7, lag, 12.0) * fly();
        let mine = own(pair + 1);
        let spots = [(0.0, 0.14, 0.62, 0.78), (0.14, 0.3, 0.72, 0.88), (0.28, 0.44, 0.82, 0.98)][pair];
        let before = vec![(pair + 1, arc(&turn(), spots.0, spots.1, spots.2, spots.3))];
        let feathers = move |p: Piece| mix!(3: own(pair + 1) * (0.55 + sin(turn() * 1260.0 - (1.0 - p.t()) * 150.0) * 0.12), 0.5, 0.0, 0.0) + kick(1 + pair.min(2)) * 0.3;
        let gust = move |p: Piece| mix!(3: own(pair + 1) * sin(turn() * 1260.0 - 40.0 - (1.0 - p.t()) * 150.0) * 9.0, var("f") * -0.8, 0.0, 5.0);
        let plain = Flap { pace: 0.72, ..PLUME };
        match pair {
            // Las de arriba se juntan en arco sobre la cabeza.
            0 => Flap { from: 120.0, raise: 7.0, close: 10.0, ..plain }.on(Dance {
                before,
                close: mix!(1: 40.0 - &mine * 22.0, 14.0 + air(0.0) * 14.0, 34.0, 12.0),
                raise: mix!(1: &mine * 34.0, 14.0, -40.0, -96.0) - kick(0) * 16.0,
                fold: mix!(2: &mine * 22.0, -6.0, 30.0, 0.0),
                fan: each(feathers),
                bend: each(gust),
                ..plumed(7.0)
            }),
            // Las de en medio son las que vuelan.
            1 => plain.on(Dance {
                before,
                close: mix!(1: 38.0 - &mine * 28.0, 12.0 + air(0.0) * 26.0, 64.0, 9.0 + wave(0.7, 0.0, 12.0) * 9.0),
                raise: mix!(1: &mine * 9.0, 12.0 + air(-65.0) * 16.0, -62.0, -60.0) - kick(0) * 32.0,
                fold: mix!(2: 0.0, -10.0, 46.0, -6.0),
                fan: each(feathers),
                bend: each(gust),
                ..plumed(7.0)
            }),
            // Las de abajo se cruzan sobre las piernas.
            _ => Flap { from: -110.0, raise: 6.0, close: 10.0, ..plain }.on(Dance {
                before,
                close: mix!(1: 44.0 - &mine * 32.0, 20.0 + air(120.0) * 16.0, 40.0, 14.0),
                raise: mix!(1: &mine * -15.0, -8.0, -20.0, -26.0) - kick(0) * 18.0,
                fold: mix!(2: 0.0, -8.0, 10.0, 4.0),
                back: now() * &mine * -14.0,
                fan: each(feathers),
                bend: each(gust),
                ..plumed(7.0)
            }),
        }
    }
}

/// Arcángel dorado: amanece. Las plumas se abren una a una como rayos de sol; al
/// agacharte son un escudo.
pub fn gold(_: f32) -> Dance {
    let day = own(1);
    let air = |lag: f32| wave(0.7, lag, 12.0) * fly();
    let c = turn();
    // Rayo a rayo: de dentro hacia fuera al abrir, y al revés al cerrar.
    let ray = |p: Piece| {
        let (a, b) = ((1.0 - p.t()) * 0.3 + 0.1, p.t() * 0.12 + 0.78);
        rise(&turn(), a, a + 0.1) - rise(&turn(), b, b + 0.1)
    };
    PLUME.on(Dance {
        before: vec![(1, rise(&c, 0.06, 0.48) - rise(&c, 0.76, 0.98))],
        close: mix!(1: 56.0 - &day * 45.0, 8.0 + air(0.0) * 24.0, 6.0, 8.0 + wave(0.9, 0.0, 0.0) * 5.0),
        raise: mix!(1: -10.0 + &day * 23.0, 15.0 + air(-65.0) * 16.0, -20.0, -64.0) - kick(0) * 22.0,
        fold: mix!(2: 16.0 - &day * 24.0, -10.0, 18.0, -8.0),
        back: at(2, [0.0, 0.0, -70.0, 0.0]),
        fan: each(move |p| {
            let jump = rise(&since(), (1.0 - p.t()) * 0.14, (1.0 - p.t()) * 0.14 + 0.1);
            mix!(3: ray(p) * 0.38, jump * 0.5, 0.0, 0.0)
        }),
        shut: each(move |p| {
            let late = (1.0 - p.t()) * 0.14;
            mix!(3: 0.86 - ray(p) * 0.92, 0.8 - rise(&since(), late, late + 0.1) * 0.85, 0.45, 0.85)
        }),
        bend: each(move |p| mix!(3: own(1) * drift(120.0, p.odd()) * 3.0, var("f") * -0.6, -6.0, 4.0)),
        ..plumed(6.4)
    })
}

/// Ángel caído: le pesan. Las dos se cierran sobre él, tiemblan, y las abre de un
/// tirón con las plumas erizadas. Siempre a la par.
pub fn fallen(_: f32) -> Dance {
    let (grief, wrath) = (own(1), own(2));
    let air = |lag: f32| wave(1.0, lag, 12.0) * fly();
    let c = turn();
    Flap { pace: 0.86, close: 19.0, ..PLUME }.on(Dance {
        before: vec![(1, arc(&c, 0.0, 0.28, 0.46, 0.5)), (2, rise(&c, 0.47, 0.52) - rise(&c, 0.8, 1.0))],
        close: mix!(1: 38.0 + &grief * 14.0 - &wrath * 32.0, 14.0 + air(0.0) * 28.0, 64.0, 10.0 + wave(1.0, 0.0, 0.0) * 14.0),
        raise: mix!(1: &grief * -15.0 + &wrath * 17.0, 14.0 + air(-65.0) * 18.0, -62.0, -60.0) - kick(0) * 34.0,
        fold: mix!(2: &grief * 22.0 - &wrath * 14.0 + &grief * buzz(1900.0, 0.0) * 1.5, -10.0, 46.0, -6.0),
        back: now() * &grief * -26.0,
        fan: each(move |p| {
            // Al abrirlas se erizan: una sí y otra no.
            let way = if p.i % 2 == 0 { 0.78 } else { 0.3 };
            mix!(3: own(1) * -0.35 + own(2) * (way + buzz(2100.0, p.odd()) * 0.06), 0.45, 0.0, 0.0) + kick(1) * 0.25
        }),
        bend: each(move |p| mix!(3: own(1) * (buzz(2300.0, p.odd()) * 3.0 - 8.0) - own(2) * 6.0, var("f") * -0.8, 0.0, 6.0)),
        shake: 1.4,
        ..plumed(5.2)
    })
}

/// Cuervo: inquieto. Da tirones, se recoloca una y otra y da dos aletazos.
pub fn raven(k: f32) -> Dance {
    let (flick, flaps) = (own(1), own(2));
    let side = if k > 0.0 { 0.3 } else { 0.42 };
    let mine = if k > 0.0 { 3 } else { 4 };
    let pull = own(mine);
    let c = turn();
    let hard = |lag: f32| beat(10.0, lag);
    let air = |lag: f32| wave(2.4, lag, 14.0);
    Flap { pace: 1.12, close: 18.0, ..PLUME }.on(Dance {
        before: vec![
            (1, arc(&c, 0.05, 0.075, 0.085, 0.13) + arc(&c, 0.16, 0.185, 0.195, 0.24) * 0.7),
            (2, arc(&c, 0.62, 0.66, 0.92, 0.99)),
            (mine, arc(&c, side, side + 0.04, side + 0.07, side + 0.13)),
        ],
        close: mix!(1: 58.0 - &flick * 24.0 - &pull * 18.0 - &flaps * (22.0 - hard(0.0) * 24.0), 18.0 + air(0.0) * 20.0, 74.0, 10.0 + wave(1.8, 0.0, 0.0) * 9.0),
        raise: mix!(1: &flick * 22.0 + &pull * 28.0 + &flaps * (6.0 + hard(-65.0) * 18.0) - 6.0, 12.0 + air(-65.0) * 16.0, -70.0, -66.0) - kick(0) * 18.0,
        fold: mix!(2: 24.0 - &flick * 16.0 - &pull * 12.0 - &flaps * 24.0, -6.0 - air(30.0) * 10.0, 56.0, -6.0),
        fan: each(move |p| mix!(3: own(1) * 0.2 + own(2) * (0.2 - beat(10.0, 60.0) * 0.35), 0.35 - air(70.0 + (1.0 - p.t()) * 40.0) * 0.3, 0.0, 0.0)),
        shut: each(move |_| mix!(3: 0.62 - own(1) * 0.3 - own(2) * 0.6, 0.0, 0.95, 0.88)),
        bend: each(move |p| mix!(3: (own(1) + own(mine)) * buzz(1700.0, p.odd()) * 6.0, air(90.0) * 9.0, 0.0, 4.0)),
        shake: 1.5,
        ..plumed(4.6)
    })
}

/// Muerte: un manto de humo. Las plumas largas se levantan y se retuercen como
/// tentáculos; suben con el aire y bajan más despacio que tú.
pub fn death(k: f32) -> Dance {
    let (puff, smoke) = (own(0), own(1));
    Flap { pace: 0.66, raise: 8.0, curl: 13.0, lag: 48.0, ..PLUME }.on(Dance {
        // Se hincha al caer y tarda en bajar.
        before: vec![(0, own(0) + (max(var("wc1"), arc(&since(), 0.0, 0.1, 0.4, 0.5)) - own(0)) * min(var("dt") * 3.0, 1.0)), (1, arc(&turn(), 0.0, 0.3, 0.72, 1.0))],
        close: mix!(1: 40.0 - &smoke * 20.0, 30.0, 26.0, 12.0 + wave(0.5, 0.0, 0.0) * 8.0) - &puff * 14.0,
        raise: mix!(1: &smoke * 30.0 + drift(60.0, k * 40.0) * 5.0, 6.0, -14.0, -22.0) + &puff * 20.0,
        fold: at(2, [0.0, -4.0, 2.0, -8.0]) - now() * &smoke * 8.0,
        fan: each(move |p| drift(70.0, p.odd()) * at(3, [0.45, 0.24, 0.12, 0.14]) + at(3, [0.0, 0.0, 0.55, -0.3]) + own(0) * 0.7 + own(1) * now() * 0.4),
        shut: each(|_| at(3, [0.0, 0.0, 0.0, 0.5])),
        // Cada una por su cuenta, como tentáculos de humo.
        bend: each(move |p| buzz(150.0, k * 20.0 - p.f() * 52.0) * at(3, [30.0, 17.0, 6.0, 14.0]) + at(3, [0.0, 0.0, -10.0, 8.0]) - own(0) * 12.0),
        twist: each(move |p| now() * own(1) * drift(95.0, p.odd()) * 26.0),
        bounce: 0.8,
        shake: 0.8,
        ..plumed(6.2)
    })
}

/// Fénix: se consume hasta casi nada y renace de golpe.
pub fn phoenix(_: f32) -> Dance {
    let (ash, born) = (own(1), own(2));
    let air = |lag: f32| wave(0.96, lag, 16.0) * fly();
    let c = turn();
    let base = Flap { pace: 0.92, close: 21.0, raise: 9.0, curl: 13.0, ..PLUME }.on(Dance {
        before: vec![
            (1, arc(&c, 0.0, 0.42, 0.5, 0.535)),
            // Al renacer se pasa de grande y se asienta.
            (2, max((rise(&c, 0.505, 0.56) - rise(&c, 0.64, 0.98)) * now(), arc(&since(), 0.0, 0.1, 0.25, 0.8))),
        ],
        whole: 1.0 - &ash * now() * 0.7 + &born * 0.15 - at(1, [0.0, 0.0, 0.2, 0.12]) + buzz(610.0, 0.0) * 0.008,
        close: mix!(1: 38.0 + &ash * 28.0, 14.0 + air(0.0) * 26.0, 66.0, 10.0 + wave(0.96, 0.0, 16.0) * 8.0) - &born * 24.0,
        raise: mix!(1: &ash * -16.0, 14.0 + air(-65.0) * 18.0, -64.0, -60.0) + &born * 15.0 - kick(0) * 22.0,
        fold: mix!(2: &ash * 36.0, -10.0, 48.0, -6.0) - &born * 10.0,
        fan: each(move |_| at(3, [0.0, 0.4, 0.0, 0.0]) + own(2) * 0.55),
        shut: each(|_| at(3, [0.0, 0.0, 0.85, 0.7]) + own(1) * now() * 0.8),
        bend: each(|_| var("wc3") * var("f") * -0.6 + var("we3") * 10.0),
        ..plumed(4.8)
    });
    let (fan, bend) = (base.fan.clone(), base.bend.clone());
    Dance {
        // Lenguas de fuego: cada pluma a su aire, sin parar.
        fan: each(move |p| fan(p) + buzz(430.0 + p.f() * 37.0, p.odd()) * buzz(270.0 + p.f() * 23.0, p.odd() * 2.0) * (0.14 + own(2) * 0.12)),
        bend: each(move |p| bend(p) + buzz(510.0 + p.f() * 41.0, p.odd()) * (4.0 + own(2) * 4.0)),
        ..base
    }
}

/// Águila: planea. Dos golpes de ala y se queda abierta, corrigiendo el rumbo con
/// las puntas; agachado, las echa por encima como con una presa.
pub fn eagle(k: f32) -> Dance {
    let (flaps, tilt, glide) = (own(1), own(2), own(3));
    let hard = |lag: f32| beat(8.0, lag);
    let air = |lag: f32| wave(1.0, lag, 14.0) * fly();
    let c = turn();
    Flap { pace: 0.86, close: 21.0, raise: 9.0, ..PLUME }.on(Dance {
        before: vec![(1, arc(&c, 0.0, 0.03, 0.23, 0.28)), (2, sin(rise(&c, 0.3, 0.92) * 720.0)), (3, arc(&c, 0.22, 0.32, 0.86, 1.0))],
        close: mix!(1: 38.0 + &flaps * hard(0.0) * 26.0 - &glide * 26.0, 9.0 + air(0.0) * 24.0, 10.0, 8.0),
        // Una sube lo que baja la otra.
        raise: mix!(1: &flaps * hard(-65.0) * 16.0 + &glide * (7.0 + &tilt * (k * 13.0)), 12.0 + drift(58.0, 0.0) * (k * 6.0) + air(-65.0) * 14.0, -22.0, -68.0) - kick(0) * 40.0 + kick(2) * 10.0,
        fold: mix!(2: &flaps * hard(30.0) * -10.0 - &glide * 6.0, -9.0, 10.0, -8.0),
        back: at(2, [0.0, 0.0, -44.0, 0.0]),
        fan: each(move |p| mix!(3: own(3) * (0.34 + drift(75.0, p.odd()) * 0.1 * (1.0 - p.t())) - own(1) * beat(8.0, 60.0) * 0.35, 0.45 + drift(80.0, p.odd()) * 0.08, -0.05, 0.0)),
        shut: each(|_| at(3, [0.0, 0.0, 0.1, 0.92])),
        // Las puntas se levantan con el aire.
        bend: each(move |p| (1.0 - p.t()) * (mix!(3: own(3) * -13.0, -12.0, -16.0, 0.0) + now() * drift(140.0, p.odd()) * 6.0) + now() * own(1) * beat(8.0, 90.0) * 10.0),
        ..plumed(6.2)
    })
}

/// Tormenta: la recorren descargas que erizan las plumas de dentro afuera;
/// agachado acumula y tiembla cada vez más.
pub fn storm(k: f32) -> Dance {
    // Las descargas no caen a la vez en las dos alas.
    let s = if k > 0.0 { 0 } else { 5 };
    let charge = own(s + 2);
    // Entra de golpe cuando le llega, y se apaga.
    let jolt = move |late: f32| {
        let one = |i: usize, force: M| pick(below(own(i), late), 0.0, exp((own(i) - late) * -6.5) * force);
        one(s, now()) + one(s + 1, M::N(0.8))
    };
    let air = |lag: f32| wave(1.0, lag, 12.0) * fly();
    Flap { pace: 0.98, close: 18.0, ..PLUME }.on(Dance {
        before: vec![
            // Cuatro seguidas en lo suyo, y una al saltar.
            (s, rest(max(var("st"), 0.0) + 0.02 - k * 0.09 + 0.09, 1.05)),
            (s + 1, since()),
            // Lo que lleva acumulado agachado.
            (s + 2, min((own(s + 2) + var("dt") * 0.5) * var("wd1"), 1.0)),
        ],
        close: mix!(1: 40.0, 14.0 + air(0.0) * 24.0, 66.0, 10.0 + wave(1.2, 0.0, 0.0) * 8.0) - jolt(0.0) * 16.0 + &charge * buzz(2900.0, 0.0) * 2.0,
        raise: mix!(1: 0.0, 14.0 + air(-65.0) * 16.0, -62.0, -62.0) + jolt(0.0) * 13.0 - kick(0) * 18.0 + &charge * buzz(2500.0, 90.0) * 2.0,
        fold: mix!(2: 2.0, -10.0, 46.0, -6.0) - jolt(0.03) * 13.0,
        fan: each(move |p| {
            let me = jolt(0.04 + (1.0 - p.t()) * 0.16);
            // Alternas: una se eriza hacia arriba y la siguiente hacia abajo.
            let way = if p.i % 2 == 0 { 0.85 } else { -0.38 };
            mix!(3: 0.0, 0.35, 0.0, 0.0) + &me * way + (&me + own(s + 2) * 0.7) * buzz(3400.0, p.odd()) * 0.13
        }),
        bend: each(move |p| buzz(2700.0, p.odd()) * (jolt(0.04 + (1.0 - p.t()) * 0.16) * 5.0 + own(s + 2) * 4.0) + mix!(3: 0.0, var("f") * -0.5, 0.0, 6.0)),
        shake: 2.0,
        whole: 1.0 + jolt(0.0) * 0.06,
        ..plumed(4.2)
    })
}

/// Arcoíris: un ecualizador. Cada pluma crece y mengua con su propia música.
pub fn rgb(_: f32) -> Dance {
    let show = own(1);
    Flap { fan: 20.0, curl: 12.0, lag: 48.0, ..PLUME }.on(Dance {
        before: vec![(1, arc(&turn(), 0.0, 0.1, 0.9, 1.0))],
        close: mix!(1: 38.0 - &show * 22.0, 10.0 + wave(0.8, 0.0, 0.0) * fly() * 22.0, 62.0, 10.0 + wave(0.8, 0.0, 0.0) * 6.0),
        raise: mix!(1: &show * (6.0 + abs(beat(6.0, 0.0)) * 7.0), 14.0, -60.0, -60.0) - kick(0) * 14.0,
        fold: at(2, [0.0, -8.0, 42.0, -6.0]),
        fan: each(move |_| mix!(3: own(1) * 0.3, 0.45, 0.0, 0.0)),
        bend: each(move |p| mix!(3: own(1) * beat(6.0, p.f() * 45.0) * 7.0, var("f") * -0.5, 0.0, 5.0)),
        size: each(move |p| {
            // Graves dentro, agudos fuera; el salto las pone todas al máximo y
            // bajan una detrás de otra.
            let speed = 330.0 - p.t() * 170.0;
            let level = abs(buzz(speed, p.odd())) * 0.7 + abs(buzz(speed * 0.37, p.f() * 50.0)) * 0.3;
            let top = 1.0 - rise(&since(), 0.2 + p.t() * 0.45, 0.65 + p.t() * 0.45);
            1.0 + mix!(3: own(1) * (level * 0.62 - 0.4), 0.0, -0.36, -0.24) + top * 0.2
        }),
        ..plumed(6.4)
    })
}

// --- lo que flota: cristales, espadas, hojas, rayos y código ---

/// Amatista: los cristales se sueltan, giran sobre sí mismos en órbita y vuelven
/// a encajar; agachado se cierran como una geoda.
pub fn amethyst(k: f32) -> Dance {
    let spread = own(1);
    let mine = |p: Piece| {
        let late = p.f() * 0.026;
        max((rise(&turn(), 0.02 + late, 0.16 + late) - rise(&turn(), 0.76 + late * 0.6, 0.86 + late * 0.6)) * now(), arc(&since(), 0.0, 0.14, 0.4, 0.95))
    };
    let c = turn();
    FLOAT.on(Dance {
        before: vec![(1, rise(&c, 0.02, 0.2) - rise(&c, 0.76, 0.94))],
        pitch: at(1, [4.0, 4.0, 10.0, 0.0]),
        close: at(1, [36.0, 24.0, 58.0, 8.0]) - now() * &spread * 14.0,
        raise: at(1, [0.0, 8.0, -16.0, -52.0]) + now() * &spread * sin(turn() * 900.0) * (15.0 * k),
        out: each(move |p| mine(p) * 5.0 + at(3, [0.4, 1.6, -1.8, 0.0]) + kick(p.i % 4) * 2.0),
        lift: each(move |p| mine(p) * drift(80.0, p.odd()) * 1.8),
        depth: each(move |p| at(3, [0.0, 0.0, 0.6, 0.0]) + mine(p) * (1.0 + drift(70.0, p.odd()))),
        // Vueltas enteras: empieza y acaba en el mismo sitio.
        twist: each(move |p| rise(&turn(), 0.04 + p.f() * 0.026, 0.84 + p.f() * 0.016) * now() * 720.0 + rise(&since(), 0.0, 0.9) * var("wc1") * 360.0),
        fan: each(move |p| at(3, [0.0, 0.25, 0.0, 0.0]) + mine(p) * 0.4),
        shut: each(|_| at(3, [0.0, 0.0, 0.78, 0.7])),
        bend: each(|_| at(3, [0.0, 0.0, 10.0, 0.0])),
        size: each(move |p| 1.0 + kick(p.i % 4) * 0.12 + at(3, [0.0, 0.0, -0.12, -0.1])),
        bounce: 0.6,
        ..calm(5.4)
    })
}

/// Tierra viva: placas que tiemblan, se separan de golpe y vuelven a chocar. Son
/// piedra: al saltar se quedan abajo, y al caer se amontonan.
pub fn earth(_: f32) -> Dance {
    let (quake, apart) = (own(1), own(2));
    let c = turn();
    Flap { pace: 0.8, skew: -26.0, fan: 16.0, ..FLOAT }.on(Dance {
        before: vec![
            (1, arc(&c, 0.02, 0.26, 0.28, 0.32) * now() + arc(&c, 0.74, 0.76, 0.77, 0.94) * now() + var("wb1") * abs(step(0.0)) * 0.3 + thump(0)),
            // Se separan de golpe, aguantan y encajan con un porrazo.
            (2, (rise(&c, 0.3, 0.35) - rise(&c, 0.7, 0.75)) * now()),
        ],
        close: at(1, [36.0, 26.0, 70.0, 8.0]) - &apart * 14.0,
        raise: at(1, [0.0, 6.0, -44.0, -50.0]) + &quake * buzz(2600.0, 0.0) * 1.8,
        out: each(move |p| own(2) * (4.2 + (p.i % 2) as f32 * 1.8) + own(1) * buzz(2900.0, p.odd()) * 0.4 + at(3, [0.2, 1.4, -0.8, 0.0]) + thump(p.i % 3) * -1.2),
        // Pesan: se retrasan al subir y te alcanzan al bajar.
        lift: each(move |p| kick(p.i % 4) * -4.5 + own(2) * drift(90.0, p.odd()) * 1.6 + var("wc3") * var("f") * 0.28),
        depth: each(move |p| var("wd3") * (p.f() * 0.5) + own(2) * ((p.i % 2) as f32 * 1.4)),
        fan: each(move |p| own(2) * 0.36 + at(3, [0.0, 0.2, 0.0, 0.0]) + own(1) * buzz(2300.0, p.odd()) * 0.05),
        shut: each(|_| at(3, [0.0, 0.0, 0.0, 0.7])),
        // Agachado levanta un muro a tu espalda.
        swing: each(move |p| at(3, [0.0, 0.0, 18.0 + p.f() * 17.0, 0.0])),
        twist: each(move |p| own(2) * if p.i % 2 == 0 { 45.0 } else { -45.0 }),
        bounce: 1.3,
        shake: 1.2,
        ..calm(4.6)
    })
}

/// Cuchillas: una navaja. Se cierran todas a la vez, se despliegan una a una con
/// un chasquido y se cruzan como tijeras; agachado quedan envainadas.
pub fn knives(_: f32) -> Dance {
    let (cut, shut) = (own(1), own(2));
    let c = turn();
    Flap { pace: 0.84, rest: 36.0, close: 19.0, raise: 6.0, fold: 6.0, fan: 30.0, curl: 4.0, lag: 30.0, skew: 30.0, ..DRAKE }.on(Dance {
        before: vec![(1, arc(&c, 0.7, 0.73, 0.88, 0.92) * sin((&c - 0.7) * 6200.0)), (2, arc(&c, 0.0, 0.05, 0.11, 0.2))],
        close: mix!(1: 38.0 - &cut * 4.0 + &shut * 14.0, 14.0 + wave(1.0, 0.0, 0.0) * fly() * 20.0, 70.0, 8.0 + wave(1.0, 0.0, 0.0) * 6.0) - hit() * 26.0,
        raise: mix!(1: 2.0 - &shut * 9.0, 14.0, -56.0, -58.0) - kick(0) * 14.0,
        fold: mix!(2: &shut * 12.0 + &cut * 5.0, -8.0, 66.0, -10.0),
        fan: each(move |p| now() * own(1) * if p.i % 2 == 0 { 0.34 } else { -0.34 }),
        shut: each(move |p| {
            // El chasquido: se pasa un poco y se queda clavada.
            let click = |t: M| 1.0 - exp(&t * -11.0) * cos(&t * 1000.0);
            let open = click(max(turn() - 0.13 - p.f() * 0.08, 0.0) * 5.4);
            mix!(3: rise(&turn(), 0.0, 0.05) * (1.0 - open), 1.0 - click(max(since() - p.f() * 0.045, 0.0)) * 1.06, 1.0, 0.85)
        }),
        // Cerradas, asoman una detrás de otra.
        swing: each(move |p| at(3, [0.0, 0.0, p.f() * -3.0, p.f() * -2.0])),
        bend: each(move |p| var("we3") * wave(1.0, p.f() * 40.0, 0.0) * 5.0),
        out: each(move |p| hit() * (3.5 - p.f() * 0.4) + kick(p.i % 4) * 0.8),
        bounce: 0.8,
        shake: 0.7,
        ..calm(5.4)
    })
}

/// Espadas: por turnos, una sale lanzada girando y vuelve; luego giran todas en
/// rueda. Al pegar se lanzan contigo, al saltar salen disparadas y agachado se
/// envainan.
pub fn swords(k: f32) -> Dance {
    let wheel = own(1);
    let from = if k > 0.0 { 0.02 } else { 0.1 };
    let thrown = move |p: Piece| {
        let a = from + p.f() * 0.15;
        arc(&turn(), a, a + 0.06, a + 0.08, a + 0.16) * now()
    };
    let c = turn();
    Flap { pace: 0.74, close: 12.0, raise: 7.0, fan: 15.0, lag: 62.0, ..FLOAT }.on(Dance {
        before: vec![(1, rise(&c, 0.62, 0.95))],
        pitch: at(1, [4.0, 4.0, 8.0, 0.0]),
        close: at(1, [37.0, 22.0, 44.0, 8.0]) - now() * arc(&c, 0.58, 0.66, 0.9, 1.0) * 27.0 - hit() * 44.0,
        raise: at(1, [0.0, 10.0, -58.0, -62.0]) + now() * &wheel * 360.0,
        lift: each(move |p| wave(0.9, p.f() * 110.0 + k * 40.0, 0.0) * (at(3, [0.8, 0.6, 0.15, 0.3]) + var("wn3") * 0.8)),
        out: each(move |p| thrown(p) * 9.5 + arc(&since(), p.f() * 0.05, 0.16 + p.f() * 0.05, 0.3, 0.75) * 7.0 + hit() * (7.0 - p.f() * 2.0) + at(3, [0.0, 0.5, -1.0, 0.5])),
        depth: each(move |p| thrown(p) * 2.0),
        // Giran sobre su centro mientras están fuera.
        twist: each(move |p| {
            let a = from + p.f() * 0.15;
            rise(&turn(), a, a + 0.16) * now() * 720.0 + rise(&since(), p.f() * 0.05, 0.7) * pick(below(since(), 1.0), 360.0, 0.0)
        }),
        fan: each(|_| at(3, [0.0, 0.25, 0.0, 0.0])),
        shut: each(|_| at(3, [0.0, 0.0, 0.8, 0.8])),
        bounce: 0.7,
        shake: 0.7,
        ..calm(6.6)
    })
}

/// Rayo: se apaga, cae uno enorme y se queda chisporroteando, dos veces; al
/// agacharte se encierra en una bola.
pub fn bolt(k: f32) -> Dance {
    let s = if k > 0.0 { 0 } else { 5 };
    let (strike, dark, at_random) = (own(s + 1), own(s + 2), own(s + 3));
    let jump = |much: f32, from: f32| sin(&at_random * from) * much;
    let air = |lag: f32| wave(1.2, lag, 0.0) * fly();
    Flap { pace: 1.1, rest: 35.0, close: 20.0, raise: 10.0, ..FLOAT }.on(Dance {
        before: vec![
            (s, rest(turn() * 1.999, 1.0)),
            (s + 2, arc(&own(s), 0.02, 0.26, 0.3, 0.33) * now()),
            (s + 1, max(pick(below(own(s), 0.31), 0.0, exp((own(s) - 0.31) * -7.0)) * now(), exp(since() * -4.5))),
            (s + 3, floor(life() * 13.0) + k),
        ],
        whole: 1.0 + &strike * 0.34 - &dark * 0.66 - at(1, [0.0, 0.0, 0.55, 0.3]),
        close: mix!(1: 38.0, 16.0 + air(0.0) * 22.0, 56.0, 12.0) + jump(6.0, 151.0) - &strike * 18.0 + &dark * 14.0,
        raise: mix!(1: 0.0, 12.0 + air(-65.0) * 18.0, 2.0, -46.0) + jump(4.0, 97.0) + &strike * 13.0 - kick(0) * 30.0,
        size: each(move |p| 1.0 + var("z") * 0.1 + sin(own(s + 3) * 47.0 + p.f() * 120.0) * 0.05),
        bounce: 0.7,
        ..calm(4.4)
    })
}

/// Matrix: el código se borra a trozos y vuelve a caer en cascada, panel a panel,
/// que luego se ladean como persianas; agachado se apilan.
pub fn matrix(k: f32) -> Dance {
    let shown = |p: Piece| {
        let (a, b) = (p.f() * 0.02, 0.24 + p.f() * 0.055);
        1.0 - (rise(&turn(), a, a + 0.04) - rise(&turn(), b, b + 0.05)) * now()
    };
    let glitch = own(2);
    Flap { pace: 0.8, rest: 36.0, close: 16.0, raise: 8.0, fold: 9.0, fan: 26.0, curl: 7.0, lag: 40.0, skew: 0.0, ..DRAKE }.on(Dance {
        before: vec![
            // Interferencias: a saltos, doce por segundo, y solo a ratos.
            (1, floor(life() * 12.0)),
            (2, pick(below(0.55, sin(own(1) * 37.0)), 1.0, 0.0) * now() + pick(below(since(), 0.34), 1.0, 0.0)),
        ],
        shift: [&glitch * sin(own(1) * 113.0 + k * 50.0) * 0.9, &glitch * sin(own(1) * 71.0) * 0.6, M::N(0.0)],
        close: mix!(1: 36.0, 12.0 + wave(0.9, 0.0, 0.0) * fly() * 22.0, 70.0, 8.0 + wave(0.9, 0.0, 0.0) * 6.0),
        raise: at(1, [2.0, 14.0, -52.0, -58.0]) - kick(0) * 12.0,
        fold: at(2, [0.0, -8.0, 56.0, -8.0]),
        // Caen de arriba y encajan en su sitio.
        lift: each(move |p| (1.0 - shown(p)) * 9.0 + own(2) * sin(own(1) * 53.0 + p.odd()) * 1.3),
        out: each(move |p| (1.0 - shown(p)) * -3.0 + own(2) * sin(own(1) * 89.0 + p.odd()) * 1.6 + at(3, [0.0, 1.0, -1.5, 0.0])),
        size: each(move |p| 0.02 + shown(p) * 0.98),
        fan: each(|_| at(3, [0.0, 0.45, 0.0, 0.0])),
        shut: each(|_| at(3, [0.0, 0.0, 0.94, 0.85])),
        // Persianas: giran sobre sí mismas, una detrás de otra.
        twist: each(move |p| rise(&turn(), 0.62 + p.f() * 0.025, 0.76 + p.f() * 0.025) * now() * 360.0 + var("we3") * wave(1.0, p.f() * 45.0, 0.0) * 18.0),
        bounce: 0.6,
        shake: 0.7,
        ..calm(6.0)
    })
}

pub mod small;
