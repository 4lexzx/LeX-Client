//! El compás de lo que va en la cabeza, la espalda, el torso y las manos. De normal se mueve
//! contigo, tranquilo; cada cierto tiempo hace lo suyo, con un reloj aparte del
//! de las alas para que no salga todo a la vez. Y lo que cuelga (cintas, plumas,
//! cadenas, rabos) tiene su propio peso: cada trozo persigue al de arriba.
//!
//! Variables, con `cab` para la cabeza, `cue` para la espalda, `tor` para el torso y `man`
//! para las manos: `_t` segundos que lleva haciendo lo suyo (con menos de 0, los que faltan), `_c` por dónde va (de
//! 0 a 1), `_w` con cuánta fuerza, `_i` quién es, `_o0`… cuentas propias, y
//! `_a0`… y `_b0`… lo que se levanta y se ladea cada trozo de lo que cuelga.

use crate::formula::*;

#[derive(Clone, Copy)]
pub struct Clock {
    tag: &'static str,
    /// Segundos entre una vez y la siguiente, de pie. Corriendo, bastantes más.
    wait: f32,
}
pub const HEAD: Clock = Clock { tag: "cab", wait: 10.0 };
pub const BODY: Clock = Clock { tag: "cue", wait: 12.0 };
pub const TORSO: Clock = Clock { tag: "tor", wait: 13.0 };
pub const HANDS: Clock = Clock { tag: "man", wait: 11.0 };

/// Trozos que puede tener lo que cuelga y cuentas propias de cada cosa.
pub const LINKS: usize = 7;
pub const OWN: usize = 8;

/// Lo que valen al principio.
pub fn start() -> Vec<String> {
    [HEAD, BODY, TORSO, HANDS]
        .iter()
        .map(|c| {
            let zero = ["c", "w", "i", "va", "vb"].into_iter().map(String::from);
            let zero = zero.chain((0..LINKS).flat_map(|i| [format!("a{i}"), format!("b{i}")])).chain((0..OWN).map(|i| format!("o{i}")));
            let all: Vec<String> = zero.map(|v| format!("variable.lex_{}_{v} = 0;", c.tag)).collect();
            format!("variable.lex_{}_t = -3; {}", c.tag, all.join(" "))
        })
        .collect()
}

/// Un número propio de cada cosa, para notar cuándo se cambia una por otra.
pub fn code(id: &str) -> u32 {
    id.bytes().fold(7, |h, b| (h * 31 + u32::from(b)) % 9973)
}

/// Cómo cuelga algo.
#[derive(Clone, Copy)]
pub struct Hang {
    pub links: usize,
    /// Grados que se separa de pie, y cuánto más se levanta corriendo (a la
    /// velocidad de esprint), cayendo (por bloque por segundo) y nadando.
    pub rest: f32,
    pub run: f32,
    pub fall: f32,
    pub swim: f32,
    /// Agachado.
    pub low: f32,
    /// El muelle del primer trozo: fuerza y freno.
    pub force: f32,
    pub brake: f32,
    /// Con qué prisa sigue cada trozo al de arriba.
    pub quick: f32,
    /// Cuánto lo ondea el aire, y cuánto se va a un lado al girar.
    pub wave: f32,
    pub aside: f32,
}
/// Una cinta de tela, ligera.
pub const RIBBON: Hang = Hang { links: 5, rest: 7.0, run: 62.0, fall: 4.2, swim: 4.0, low: 6.0, force: 70.0, brake: 8.0, quick: 15.0, wave: 1.0, aside: 1.7 };
/// Una pluma: más tiesa, vuelve sola a su sitio.
pub const QUILL: Hang = Hang { links: 4, rest: 0.0, run: 17.0, fall: -1.4, swim: 9.0, low: 5.0, force: 95.0, brake: 7.0, quick: 17.0, wave: 0.5, aside: 0.8 };

impl Clock {
    pub fn var(self, name: &str) -> M {
        var(&format!("{}_{name}", self.tag))
    }
    /// Por dónde va lo suyo, de 0 a 1.
    pub fn turn(self) -> M {
        self.var("c")
    }
    /// Con cuánta fuerza: 0 mientras no toca.
    pub fn now(self) -> M {
        self.var("w")
    }
    /// Una cuenta propia ya hecha.
    pub fn own(self, i: usize) -> M {
        self.var(&format!("o{i}"))
    }
    pub fn set(self, i: usize, sum: M) -> String {
        format!("variable.lex_{}_o{i} = {sum};", self.tag)
    }

    /// Para lo que hace dos cosas distintas, una cada vez: `other` vale 0 y, a la
    /// siguiente, 1. Gasta las dos últimas cuentas propias. Va detrás del reloj.
    pub fn by_turns(self) -> [String; 2] {
        let [c, last, who] = ["c", "o6", "o7"].map(|v| format!("variable.lex_{}_{v}", self.tag));
        [format!("{who} = ({last} > 0.5 && {c} < 0.5) ? 1 - {who} : {who};"), format!("{last} = {c};")]
    }
    pub fn other(self) -> M {
        self.own(OWN - 1)
    }

    /// Las cuentas del reloj en cada fotograma. `lasts`: cuánto dura lo suyo.
    pub fn each_frame(self, id: &str, lasts: f32) -> Vec<String> {
        let [t, c, w, i] = ["t", "c", "w", "i"].map(|v| format!("variable.lex_{}_{v}", self.tag));
        let (who, wait) = (code(id), self.wait);
        // En el aire, agachado o nadando, espera.
        let calm = "(1 - variable.lex_wc1 - variable.lex_wd1 - variable.lex_we1)";
        vec![
            // Recién puesto, lo enseña enseguida.
            format!("{t} = {i} == {who} ? {t} + variable.lex_dt * ({t} >= 0 ? 1 : {calm} * (1 - math.min(variable.lex_v * 1.6, 1) * 0.42)) : -2;"),
            format!("{i} = {who};"),
            format!("{t} = {t} > {lasts:.1} ? -{wait:.1} - math.mod(query.life_time * 1.3, 4) : {t};"),
            format!("{c} = math.clamp({t} / {lasts:.1}, 0, 1);"),
            format!("{w} = math.hermite_blend(math.clamp({t} * 2.6, 0, 1)) * math.hermite_blend(math.clamp(({lasts:.1} - {t}) * 2.6, 0, 1)) * math.clamp({calm}, 0, 1);"),
        ]
    }

    /// Lo que mueve lo que cuelga. `more`: grados de más hacia atrás y a un lado.
    pub fn hang(self, h: Hang, more: [M; 2]) -> Vec<String> {
        let v = |n: &str| format!("variable.lex_{}_{n}", self.tag);
        let dry = 1.0 - var("n");
        let [lift, aside] = more;
        let goals = [
            h.rest + sin(life() * 47.0) * (2.6 * h.wave) + min(var("v"), 1.25) * h.run * &dry + clamp(var("f") * h.fall, -14.0, 132.0) * &dry + var("n") * h.swim + var("s") * h.low + var("t") * 9.0 - var("l") * 13.0 + lift,
            var("r1") * h.aside + sin(life() * 61.0) * (3.0 * h.wave) + aside,
        ];
        let mut out = Vec::new();
        for (axis, goal) in ["a", "b"].into_iter().zip(goals) {
            let (x, speed) = (v(&format!("{axis}0")), v(&format!("v{axis}")));
            out.push(format!("{speed} = {speed} + (({goal} - {x}) * {:.0} - {speed} * {:.1}) * variable.lex_dt;", h.force, h.brake));
            out.push(format!("{x} = {x} + {speed} * variable.lex_dt;"));
            for i in 1..h.links {
                let quick = h.quick - i as f32 * 0.9;
                // El aire: una onda que baja, más ancha hacia la punta.
                let wind = if axis == "a" { sin(var("p") - i as f32 * 52.0) * ((1.0 + i as f32 * 0.8) * h.wave) * (0.8 + var("v") * 2.2) } else { sin(var("p") * 0.62 - i as f32 * 60.0) * ((0.8 + i as f32 * 0.7) * h.wave) * (0.7 + var("v") * 1.3) };
                let me = v(&format!("{axis}{i}"));
                out.push(format!("{me} = {me} + ({} + {wind} - {me}) * math.min(variable.lex_dt * {quick:.1}, 1);", v(&format!("{axis}{}", i - 1))));
            }
        }
        out
    }
    /// Lo que gira un trozo respecto al de arriba: hacia atrás y a un lado.
    pub fn link(self, i: usize) -> [M; 2] {
        ["a", "b"].map(|axis| if i == 0 { self.var(&format!("{axis}0")) } else { self.var(&format!("{axis}{i}")) - self.var(&format!("{axis}{}", i - 1)) })
    }
}

/// Para lo que cuelga de la cabeza: lo que hay que girarlo para que caiga a
/// plomo mires donde mires.
pub fn plumb() -> M {
    raw("variable.lex_n * 45 - query.target_x_rotation * (1 - variable.lex_n)")
}

/// Para lo que va en la mano `k` (1 la izquierda, −1 la derecha): lo que hay que
/// girarlo para que siga derecho aunque el brazo se balancee al andar. Con algo en
/// la mano, el juego lo balancea la mitad y lo adelanta un poco.
pub fn level(k: f32) -> M {
    let held = if k > 0.0 { "variable.is_holding_left" } else { "variable.is_holding_right" };
    raw(&format!("((({held} ?? 0) ? 18 - (variable.tcos0 ?? 0) * {:.1} : (variable.tcos0 ?? 0) * {:.1}) * (1 - variable.lex_n))", k * 0.5, -k))
}

// --- lo que haces ---

/// En el aire, agachado, nadando y corriendo por el suelo: de 0 a 1.
pub fn air() -> M {
    var("wc1")
}
pub fn low() -> M {
    var("wd1")
}
pub fn sea() -> M {
    var("we1")
}
pub fn go() -> M {
    var("wb1")
}
/// A qué velocidad: 1 es el esprint.
pub fn pace() -> M {
    var("v")
}
/// El golpe del salto, por turnos (0–3), y el del aterrizaje (0–2).
pub fn kick(i: usize) -> M {
    var(["ja", "jb", "jc", "jd"][i.min(3)])
}
pub fn thump(i: usize) -> M {
    var(["la", "lb", "lc"][i.min(2)])
}
/// Al pegar.
pub fn hit() -> M {
    var("t")
}
/// Lo que se rezaga al girar, con más retraso cuanto mayor `i` (1–3).
pub fn trail(i: usize) -> M {
    var(["r1", "r1", "r2", "r3"][i.min(3)])
}
/// El vaivén de los pasos.
pub fn step(from: f32) -> M {
    sin(var("k") + from)
}

// --- con qué se escriben ---

/// Sube de 0 a 1 entre dos momentos, suave.
pub fn rise(x: &M, a: f32, b: f32) -> M {
    smooth(clamp((x - a) * (1.0 / (b - a)), 0.0, 1.0))
}
/// Sube, se queda y baja.
pub fn arc(x: &M, a: f32, b: f32, c: f32, d: f32) -> M {
    smooth(clamp(min((x - a) * (1.0 / (b - a)), (d - x) * (1.0 / (d - c))), 0.0, 1.0))
}
/// Pasa por esos valores en esos momentos.
pub fn keys(x: &M, points: &[(f32, f32)]) -> M {
    let mut sum = M::N(points[0].1);
    for w in points.windows(2) {
        if (w[1].1 - w[0].1).abs() > 1e-3 {
            sum = sum + rise(x, w[0].0, w[1].0) * (w[1].1 - w[0].1);
        }
    }
    sum
}
/// Un temblor rápido, distinto para cada pieza.
pub fn buzz(speed: f32, from: f32) -> M {
    sin(life() * speed + from)
}
/// Va y viene sin repetirse: dos vaivenes que nunca coinciden.
pub fn drift(speed: f32, from: f32) -> M {
    sin(life() * speed + from) * 0.65 + sin(life() * (speed * 1.73) + from * 2.1) * 0.35
}
/// Las dos cosas a la vez.
pub fn both(a: M, b: M) -> M {
    M::E(format!("({a} && {b})"), 2)
}
/// Se ve o no se ve: el tamaño de lo que solo sale a ratos.
pub fn shown(when: M) -> M {
    pick(when, 1.0, 0.001)
}
/// Crece de nada a su tamaño, sin llegar nunca a cero justo.
pub fn grown(x: M) -> M {
    max(x, 0.001)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::molang::{Names, Script, Values};
    use crate::motion;

    /// Lo suyo sale cada cierto tiempo, no a cada rato; y al cambiarse, enseguida.
    #[test]
    fn the_clock_waits_between_turns() {
        for clock in [HEAD, BODY, TORSO, HANDS] {
            let (mut names, mut values) = (Names::default(), Values::default());
            for l in motion::start() {
                Script::new(&l, &mut names).unwrap().run(&mut values);
            }
            let mut lines: Vec<Script> = clock.each_frame("uno", 4.0).iter().map(|l| Script::new(l, &mut names).unwrap()).collect();
            let other: Vec<Script> = clock.each_frame("dos", 4.0).iter().map(|l| Script::new(l, &mut names).unwrap()).collect();
            let (dt, life, w) = (names.place("variable.lex_dt"), names.place("query.life_time"), names.place(&format!("variable.lex_{}_w", clock.tag)));
            let (mut on, mut seen) = (false, Vec::new());
            for i in 0..9000 {
                let time = i as f32 / 100.0;
                values.set(dt, 0.01);
                values.set(life, time);
                if i == 8000 {
                    lines = other.clone();
                }
                for s in &lines {
                    s.run(&mut values);
                }
                let now = values.get(w).unwrap() > 0.5;
                if now && !on {
                    seen.push(time);
                }
                on = now;
            }
            assert!(seen[0] < 2.5, "tarda en enseñarlo: {seen:?}");
            let gaps: Vec<f32> = seen.windows(2).map(|w| w[1] - w[0]).collect();
            assert!(gaps.len() >= 4 && gaps[..gaps.len() - 1].iter().all(|g| (13.5..21.0).contains(g)), "{gaps:?}");
            assert!(seen.iter().any(|t| (81.9..82.6).contains(t)), "al cambiarse: {seen:?}");
        }
    }

    /// Lo que cuelga se levanta al correr y vuelve a su sitio, sin pasarse nunca.
    #[test]
    fn what_hangs_follows_you() {
        let (mut names, mut values) = (Names::default(), Values::default());
        for l in motion::start() {
            Script::new(&l, &mut names).unwrap().run(&mut values);
        }
        let all: Vec<Script> = motion::each_frame().into_iter().chain(HEAD.hang(RIBBON, [M::N(0.0), M::N(0.0)])).map(|l| Script::new(&l, &mut names).unwrap()).collect();
        let tip = names.place("variable.lex_cab_a4");
        let mut time = 0.0;
        let mut go = |seconds: f32, speed: f32, values: &mut Values, names: &mut Names| -> [f32; 2] {
            let (mut low, mut high) = (f32::MAX, f32::MIN);
            for _ in 0..(seconds * 30.0) as usize {
                time += 1.0 / 30.0;
                for (n, v) in [("delta_time", 1.0 / 30.0), ("life_time", time), ("ground_speed", speed), ("vertical_speed", 0.0), ("yaw_speed", 0.0), ("is_sneaking", 0.0), ("is_sleeping", 0.0), ("is_swimming", 0.0), ("is_crawling", 0.0), ("is_on_ground", 1.0), ("is_riding", 0.0), ("modified_distance_moved", 0.0)] {
                    values.set(names.place(&format!("query.{n}")), v);
                }
                for s in &all {
                    s.run(values);
                }
                let v = values.get(tip).unwrap();
                (low, high) = (low.min(v), high.max(v));
            }
            [low, high]
        };
        go(4.0, 0.0, &mut values, &mut names);
        let still = go(3.0, 0.0, &mut values, &mut names);
        go(2.0, 5.6, &mut values, &mut names);
        let fast = go(3.0, 5.6, &mut values, &mut names);
        go(3.0, 0.0, &mut values, &mut names);
        let again = go(3.0, 0.0, &mut values, &mut names);
        assert!(still[0] > -12.0 && still[1] < 26.0, "de pie: {still:?}");
        assert!(fast[0] > 40.0 && fast[1] < 105.0, "corriendo: {fast:?}");
        assert!(again[1] < 26.0, "al parar: {again:?}");
    }
}
