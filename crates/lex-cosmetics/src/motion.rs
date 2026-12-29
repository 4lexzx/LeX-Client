//! Lo que haces, contado a lo que llevas puesto: quieto, corriendo, en el aire,
//! agachado o nadando. De una cosa a otra se pasa con muelles, y del hombro a la
//! punta con retraso: nada va a tirones.
//!
//! Variables: `lex_wn1`–`lex_we3` cuánto de cada estado (n aleteando, a haciendo
//! lo suyo, c en el aire, d agachado, e nadando; juntos suman 1) y con cuánto
//! retraso (1 el hombro, 3 las puntas), y `lex_wb1` cuánto se corre; `lex_st`
//! segundos que lleva haciendo lo suyo (con menos de 0, los que faltan), `lex_sl`
//! cuánto dura, `lex_sc` por dónde va (0–1) y `lex_sp` con cuánta fuerza;
//! `lex_tj` y `lex_tl` segundos desde el último salto y el último aterrizaje,
//! `lex_ja`–`jd` y `lex_la`–`lc` sus golpes, por turnos; `lex_t` el golpe que das;
//! `lex_x` volar; `lex_b` por dónde va el aleteo (grados), `lex_e` con cuánta
//! fuerza y `lex_z` cuánto se sacude. Y las del
//! cuerpo: `lex_v` correr (1 = esprint), `lex_a` en el aire, `lex_f` caída en
//! bloques por segundo, `lex_y` giro, `lex_s` agachado, `lex_n` nadar, `lex_p`
//! fase del viento, `lex_k` paso, `lex_j` salto y `lex_l` aterrizaje (de golpe, y
//! se apagan), `lex_h1`–`3` lo que suben las alas al pisar y al caer, `lex_r1`–`3`
//! el vaivén al girar y `lex_o0`–`o9` las cuentas propias de cada cosa.

/// Un muelle: sigue a `goal` pasándose un poco, según fuerza y freno.
fn spring(x: &str, v: &str, goal: &str, force: f32, brake: f32) -> [String; 2] {
    [
        format!("variable.lex_{v} = variable.lex_{v} + (({goal} - variable.lex_{x}) * {force:.0} - variable.lex_{v} * {brake:.1}) * variable.lex_dt;"),
        format!("variable.lex_{x} = variable.lex_{x} + variable.lex_{v} * variable.lex_dt;"),
    ]
}
/// Se acerca a un valor sin pasarse.
fn follow(x: &str, goal: &str, speed: f32) -> String {
    format!("variable.lex_{x} = variable.lex_{x} + ({goal} - variable.lex_{x}) * math.min(variable.lex_dt * {speed:.1}, 1);")
}
/// Un golpe que sube en `peak` segundos y se apaga despacio.
fn pulse(name: &str, clock: &str, late: f32, peak: f32, force: &str) -> String {
    let t = format!("math.max(variable.lex_{clock} - {late:.2}, 0)");
    format!("variable.lex_{name} = {t} * {:.2} * math.exp({t} * {:.2}){force};", std::f32::consts::E / peak, -1.0 / peak)
}

const STATES: [char; 5] = ['n', 'a', 'c', 'd', 'e'];
/// Cuántas cuentas propias puede llevar cada cosa.
pub const OWN: usize = 10;

/// Lo que valen al principio.
pub fn start() -> Vec<String> {
    let zero = ["dt", "v", "a", "f", "y", "s", "n", "x", "t", "p", "k", "j", "l", "lf", "g", "u", "b", "e", "z", "h1", "h2", "h3", "r1", "r2", "r3", "ha", "hb", "hc", "ra", "rb", "rc", "ja", "jb", "jc", "jd", "la", "lb", "lc", "wb1", "qb", "sp", "sc"];
    let mut out: Vec<String> = zero.iter().map(|v| format!("variable.lex_{v} = 0;")).collect();
    out.extend((0..OWN).map(|i| format!("variable.lex_o{i} = 0;")));
    for s in STATES {
        let v = i32::from(s == 'n');
        out.push(format!("variable.lex_w{s}1 = {v}; variable.lex_w{s}2 = {v}; variable.lex_w{s}3 = {v}; variable.lex_q{s} = 0;"));
    }
    // El tamaño de las alas se puede elegir.
    out.push("variable.lex_wz = 1; variable.lex_tj = 9; variable.lex_tl = 9; variable.lex_st = -3; variable.lex_sl = 5;".into());
    // Y los de la cabeza y el cuerpo, con su propio reloj.
    out.extend(crate::rite::start());
    out
}

/// En cada fotograma.
pub fn each_frame() -> Vec<String> {
    let mut out = vec![
        // Con un tirón del juego, los muelles no se disparan.
        "variable.lex_dt = math.min(query.delta_time, 0.045);".to_string(),
        follow("v", "math.min(query.ground_speed / 5.6, 1.4)", 6.0),
        follow("f", "math.clamp(query.vertical_speed * -1, -10, 32)", 9.0),
        follow("y", "math.clamp(query.yaw_speed * 0.09, -24, 24)", 7.0),
        follow("s", "((query.is_sneaking || query.is_sleeping) ? 1 : 0)", 11.0),
        follow("n", "((query.is_swimming || query.is_crawling) ? 1 : 0)", 7.0),
        // Despegar y aterrizar.
        "variable.lex_tj = (variable.lex_g && !query.is_on_ground && query.vertical_speed > 0.05) ? 0 : math.min(variable.lex_tj + variable.lex_dt, 9);".to_string(),
        "variable.lex_j = variable.lex_tj == 0 ? 1 : variable.lex_j * (1 - math.min(variable.lex_dt * 3.4, 1));".to_string(),
        "variable.lex_lf = (!variable.lex_g && query.is_on_ground) ? math.clamp(variable.lex_f / 9, 0.3, 1.5) : variable.lex_lf;".to_string(),
        "variable.lex_tl = (!variable.lex_g && query.is_on_ground) ? 0 : math.min(variable.lex_tl + variable.lex_dt, 9);".to_string(),
        "variable.lex_l = variable.lex_tl == 0 ? variable.lex_lf : variable.lex_l * (1 - math.min(variable.lex_dt * 4.5, 1));".to_string(),
        "variable.lex_g = query.is_on_ground;".to_string(),
    ];
    for (i, n) in ["ja", "jb", "jc", "jd"].into_iter().enumerate() {
        out.push(pulse(n, "tj", i as f32 * 0.07, 0.12, ""));
    }
    for (i, n) in ["la", "lb", "lc"].into_iter().enumerate() {
        out.push(pulse(n, "tl", i as f32 * 0.06, 0.08, " * variable.lex_lf"));
    }
    out.extend([
        // A caballo o en barca vas sentado, no volando.
        follow("a", "((query.is_on_ground || query.is_riding) ? 0 : 1)", 9.0),
        "variable.lex_u = query.is_on_ground ? 0 : variable.lex_u + variable.lex_dt;".to_string(),
        // Volar: más de un segundo en el aire y sin caer deprisa.
        follow("x", "(math.clamp((variable.lex_u - 0.9) * 2, 0, 1) * math.clamp(1 - variable.lex_f / 9, 0, 1))", 6.0),
        follow("t", "math.sin(math.clamp((variable.attack_time ?? 0), 0, 1) * 180)", 22.0),
        "variable.lex_p = math.mod(variable.lex_p + variable.lex_dt * (110 + variable.lex_v * 430 + variable.lex_a * 160), 36000);".to_string(),
        "variable.lex_k = query.modified_distance_moved * 38.17;".to_string(),
    ]);
    // Cuánto hay de cada estado: el agua manda sobre agacharse, y eso sobre el
    // aire y sobre correr.
    let dry = "(1 - variable.lex_n)";
    let up = "(1 - variable.lex_s)";
    let goals = [
        ('b', format!("(math.min(variable.lex_v, 1) * {dry} * {up} * (1 - variable.lex_a))")),
        ('c', format!("(variable.lex_a * {dry} * {up})")),
        ('d', format!("(variable.lex_s * {dry})")),
        ('e', "variable.lex_n".to_string()),
    ];
    for (s, goal) in &goals {
        out.extend(spring(&format!("w{s}1"), &format!("q{s}"), goal, 130.0, 15.0));
    }
    // De normal, aletear; y cada cierto tiempo, lo suyo: de pie cada ocho segundos
    // y en marcha cada quince. En el aire, agachado o nadando, espera.
    out.extend([
        "variable.lex_st = variable.lex_st + variable.lex_dt * (variable.lex_st >= 0 ? 1 : (1 - variable.lex_wc1 - variable.lex_wd1 - variable.lex_we1) * (1 - math.min(variable.lex_v * 1.6, 1) * 0.47));".to_string(),
        "variable.lex_st = variable.lex_st > variable.lex_sl ? -7 - math.mod(query.life_time * 1.7, 2) : variable.lex_st;".to_string(),
        "variable.lex_sc = math.clamp(variable.lex_st / variable.lex_sl, 0, 1);".to_string(),
        "variable.lex_sp = math.hermite_blend(math.clamp(variable.lex_st * 2.6, 0, 1)) * math.hermite_blend(math.clamp((variable.lex_sl - variable.lex_st) * 2.6, 0, 1));".to_string(),
        "variable.lex_wa1 = (1 - variable.lex_wc1 - variable.lex_wd1 - variable.lex_we1) * variable.lex_sp;".to_string(),
        "variable.lex_wn1 = 1 - variable.lex_wa1 - variable.lex_wc1 - variable.lex_wd1 - variable.lex_we1;".to_string(),
    ]);
    for level in 2..4 {
        for s in STATES {
            out.push(follow(&format!("w{s}{level}"), &format!("variable.lex_w{s}{}", level - 1), 17.0));
        }
    }
    out.extend([
        // El aleteo no para nunca: uno cada dos segundos de pie, el doble de
        // rápido al correr, y con todo en el aire.
        "variable.lex_b = math.mod(variable.lex_b + variable.lex_dt * (185 + variable.lex_v * 165 - variable.lex_s * 75 + variable.lex_a * 60 + variable.lex_x * 290), 36000);".to_string(),
        "variable.lex_e = 0.95 + math.sin(query.life_time * 37) * 0.15 + math.min(variable.lex_v, 1.2) * 0.12;".to_string(),
        // Sacudidas: al correr y al caer por el aire, al aterrizar, al pegar, y
        // de vez en cuando porque sí.
        follow(
            "z",
            "math.min(variable.lex_v, 1.2) * (0.55 + math.sin(query.life_time * 173) * math.sin(query.life_time * 97 + 40) * 0.4) * (1 - variable.lex_a) + (1 - math.min(variable.lex_v * 3, 1)) * math.clamp(math.sin(query.life_time * 43) * 12 - 10.9, 0, 1) * (1 - variable.lex_s) + variable.lex_a * math.clamp(variable.lex_f / 14, 0, 1) + variable.lex_l * 0.6 + variable.lex_t * 0.5",
            11.0,
        ),
    ]);
    // Suben y bajan con el paso, con el aire al caer y de golpe al aterrizar.
    let lift = "math.sin(variable.lex_k * 2) * variable.lex_wb1 * 4 + variable.lex_wc1 * math.clamp(variable.lex_f, 0, 16) * 1.4 - variable.lex_l * 20";
    for (n, goal, k, (force, brake)) in [('h', lift, ["ha", "hb", "hc"], (150.0, 14.0)), ('r', "variable.lex_y", ["ra", "rb", "rc"], (80.0, 9.0))] {
        for (i, v) in k.into_iter().enumerate() {
            let goal = if i == 0 { format!("({goal})") } else { format!("variable.lex_{n}{i}") };
            out.extend(spring(&format!("{n}{}", i + 1), v, &goal, force, brake));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::molang::{Names, Script, Values};

    struct Lab {
        names: Names,
        values: Values,
        all: Vec<Script>,
    }
    impl Lab {
        fn new() -> Lab {
            let (mut names, mut values) = (Names::default(), Values::default());
            for l in start() {
                Script::new(&l, &mut names).unwrap().run(&mut values);
            }
            let all = each_frame().iter().map(|l| Script::new(l, &mut names).unwrap()).collect();
            Lab { names, values, all }
        }
        fn step(&mut self, dt: f32, life: f32, [speed, ground, sneak, swim]: [f32; 4]) {
            for (n, v) in [("delta_time", dt), ("life_time", life), ("ground_speed", speed), ("vertical_speed", 0.0), ("yaw_speed", 0.0), ("is_sneaking", sneak), ("is_sleeping", 0.0), ("is_swimming", swim), ("is_crawling", 0.0), ("is_on_ground", ground), ("is_riding", 0.0), ("modified_distance_moved", 0.0)] {
                self.values.set(self.names.place(&format!("query.{n}")), v);
            }
            for s in &self.all {
                s.run(&mut self.values);
            }
        }
        fn get(&mut self, name: &str) -> f32 {
            self.values.get(self.names.place(&format!("variable.lex_{name}"))).unwrap()
        }
    }

    /// Los estados suman siempre 1 y cada uno llega cuando toca.
    #[test]
    fn what_you_do_always_adds_up() {
        let mut lab = Lab::new();
        let still = [0.0, 1.0, 0.0, 0.0];
        let mut life = 0.0;
        for (state, doing, seconds) in [('n', still, 2.0), ('a', still, 3.0), ('c', [3.0, 0.0, 0.0, 0.0], 2.0), ('d', [0.0, 1.0, 1.0, 0.0], 2.0), ('e', [5.0, 0.0, 0.0, 1.0], 2.0), ('n', [5.6, 1.0, 0.0, 0.0], 5.0)] {
            for i in 0..(seconds * 120.0) as usize {
                life += 1.0 / 120.0;
                lab.step(1.0 / 120.0, life, doing);
                let sum: f32 = STATES.iter().map(|s| lab.get(&format!("w{s}3"))).sum();
                assert!((sum - 1.0).abs() < 0.02, "{state} {i}: {sum}");
            }
            let got = lab.get(&format!("w{state}3"));
            assert!(got > 0.95, "{state}: {got}");
        }
    }

    /// Lo suyo sale cada cierto tiempo, también en marcha; entre medias se aletea.
    #[test]
    fn the_special_comes_every_so_often() {
        for (speed, from, to) in [(0.0, 6.5, 9.5), (4.3, 11.0, 18.0), (5.6, 11.0, 18.0)] {
            let mut lab = Lab::new();
            let (mut life, mut on, mut ended, mut times) = (0.0, false, None, 0);
            while life < 90.0 {
                life += 1.0 / 100.0;
                lab.step(1.0 / 100.0, life, [speed, 1.0, 0.0, 0.0]);
                let special = lab.get("st") >= 0.0;
                match (on, special) {
                    (false, true) => {
                        if let Some(at) = ended {
                            let wait: f32 = life - at;
                            assert!((from..to).contains(&wait), "a {speed} bloques/s tarda {wait} s");
                            times += 1;
                        }
                    }
                    (true, false) => ended = Some(life),
                    _ => {}
                }
                // Medio segundo después de acabar, vuelve a aletear como siempre.
                if !special && ended.is_some_and(|at| life - at > 0.5) {
                    assert!(lab.get("wn1") > 0.95, "a {speed} bloques/s no aletea");
                }
                on = special;
            }
            assert!(times >= 3, "a {speed} bloques/s solo sale {times} veces");
        }
    }
}
