//! Las partículas del pack: lo que dejas al pasar, tus golpes, tus bajas y tu
//! muerte. Van aparte de lo que se lleva puesto: se ven también en primera
//! persona, y nunca en los muñecos de la interfaz, donde una partícula cierra el
//! juego.
//!
//! Qué toca es siempre un número, que se calcula una vez por fotograma: cambiar
//! de cosmético es cambiar de número, sin recargar nada. Lo que pasa una vez
//! tiene dos estados gemelos, y se va de uno a otro: así la segunda baja seguida
//! también se ve.
//!
//! Variables (n es la ranura): `lex_fx` si toca; `lex_fw` qué haces y con qué
//! estela, y `lex_fa` los segundos que llevas en el aire; `lex_fn` el último
//! número visto, `lex_fp` cuál de los dos gemelos va, `lex_ft` segundos desde que
//! pasó y `lex_fc` lo que hay que lanzar; `lex_fl` si estabas vivo.

use lex_core::channel::{self, DOLL, ask};
use lex_cosmetics::catalog::{self, Slot};
use lex_cosmetics::sparks::{EYES, NEAR, SHEET, SPOT, When, art::ATLAS};
use serde_json::{Map, Value as Json, json};

use crate::build::{Files, Wearing, list, table, text};
use crate::image::Image;

/// Cuánto tiempo se puede lanzar algo desde que pasa: de sobra para que le
/// llegue el turno, y si no, ya es tarde.
const FRESH: f32 = 0.3;

/// Lo que se lanza con un número: los efectos y cuánto duran.
struct Case {
    number: usize,
    effects: Vec<Json>,
    lasts: f32,
}

/// El número de cada cosa que haces.
fn doing(when: When) -> usize {
    When::WALKS.iter().position(|w| *w == when).map_or(0, |i| i + 1)
}

/// Cuántos se ven a la vez cuando vienen seguidos, sin que uno corte a otro: cada uno
/// sale por su carril.
const fn lanes(slot: Slot) -> usize {
    match slot {
        Slot::Hit => 8,
        Slot::Kill => 3,
        _ => 1,
    }
}

/// Pasa algo: le toca al carril siguiente (y a su otro gemelo cada vez que se da la
/// vuelta) y pone el reloj a cero.
fn pulse(slot: Slot, test: &str, number: &str) -> String {
    let (n, turns) = (slot.index(), lanes(slot) * 2);
    format!(
        "temp.lex_b = {test}; \
         variable.lex_fp{n} = temp.lex_b ? math.mod(variable.lex_fp{n} + 1, {turns}) : variable.lex_fp{n}; \
         variable.lex_ft{n} = temp.lex_b ? 0 : math.min(variable.lex_ft{n} + query.delta_time, 99); \
         variable.lex_fc{n} = variable.lex_ft{n} < {FRESH} ? ({number}) * {turns} + variable.lex_fp{n} : 0;"
    )
}

/// Dónde ha pasado, contado desde tus ojos como lo quiere el juego: hacia tu
/// derecha, arriba y atrás, según mira tu cuerpo. En primera persona lo tiene a
/// cero, en la consulta y también al colocarlo: las dos cosas van a la par. Se
/// calcula al lanzarlo y solo con consultas: ahí no hay nada nuestro. De un golpe,
/// también a qué tamaño: tu rival está en tu cara.
fn place(channel: u32) -> String {
    let [x, y, z] = ["1", "2", "3"].map(|i| ask(channel, &[i]));
    let [kx, ky, kz] = SPOT;
    let size = if channel == channel::HIT { format!(" {NEAR} = {};", ask(channel, &["4"])) } else { String::new() };
    format!(
        "variable.lex_ka = {x}; variable.lex_kb = {z}; \
         {kx} = 0 - variable.lex_ka * math.cos(query.body_y_rotation) - variable.lex_kb * math.sin(query.body_y_rotation); \
         {ky} = {y}; \
         {kz} = variable.lex_ka * math.sin(query.body_y_rotation) - variable.lex_kb * math.cos(query.body_y_rotation);{size}"
    )
}
/// Tu muerte: con tus ojos, delante de donde miras; desde fuera, donde estás. Con tus
/// ojos el giro del cuerpo unas veces es cero y otras no: se cuenta desde el que haya.
fn here(inside: bool) -> String {
    let [kx, ky, kz] = SPOT;
    if !inside {
        return format!("{kx} = 0; {ky} = {}; {kz} = 0;", -EYES);
    }
    let yaw = ask(channel::KILL, &["5"]);
    format!("variable.lex_ka = {yaw} - query.body_y_rotation; {kx} = {AHEAD} * math.sin(variable.lex_ka); {ky} = {}; {kz} = 0 - {AHEAD} * math.cos(variable.lex_ka);", -EYES)
}
/// A cuántos bloques.
const AHEAD: f32 = 2.6;

/// Un carril: lanza lo suyo cada vez que le toca. Para lanzar algo siempre tiene que
/// tocar (`lex_fx`): en un muñeco de la interfaz cerraría el juego.
fn once(slot: Slot, lane: usize, cases: &[Case]) -> Json {
    let (n, all) = (slot.index(), lanes(slot));
    let name = |c: &Case, side: usize| c.number * all * 2 + side * all + lane;
    let go = |side: usize| cases.iter().map(move |c| name(c, side)).map(|m| json!({ format!("s{m}"): format!("variable.lex_fx && variable.lex_fc{n} == {m}") }));
    let mut states = Map::new();
    states.insert("off".into(), json!({ "transitions": go(0).chain(go(1)).collect::<Vec<_>>() }));
    for c in cases {
        for side in 0..2 {
            // De vuelta cuando ya ha acabado, para no cortarlo.
            let mut out: Vec<Json> = go(1 - side).collect();
            out.push(json!({ "off": format!("variable.lex_ft{n} > {:.1}", c.lasts + 1.0) }));
            states.insert(format!("s{}", name(c, side)), json!({ "particle_effects": c.effects, "transitions": out }));
        }
    }
    json!({ "initial_state": "off", "states": states })
}

/// Uno que sigue lo que haces: cada cosa suelta lo suyo mientras dura.
fn while_doing(cases: &[Case]) -> Json {
    let mut states = Map::new();
    states.insert("off".into(), json!({ "transitions": cases.iter().map(|c| json!({ format!("w{}", c.number): format!("variable.lex_fx && variable.lex_fw == {}", c.number) })).collect::<Vec<_>>() }));
    for c in cases {
        states.insert(format!("w{}", c.number), json!({ "particle_effects": c.effects, "transitions": [{ "off": format!("variable.lex_fw != {}", c.number) }] }));
    }
    json!({ "initial_state": "off", "states": states })
}

/// Añade las cuatro ranuras. Va después del movimiento: usa sus cuentas.
pub fn add(files: &mut Files, d: &mut Json, wearing: &Wearing) {
    files.insert(format!("{SHEET}.png"), Image { w: ATLAS.picture.w, h: ATLAS.picture.h, px: ATLAS.picture.px.clone() }.png());
    // Cada efecto, en su archivo; los que lanza el jugador, también en su ficha.
    let mut launch = |slot: Slot, when: When, item: usize, script: Option<&str>| -> Vec<Json> {
        let Some(spark) = catalog::of(slot)[item].spark() else { return Vec::new() };
        let mut out = Vec::new();
        for f in spark.files() {
            let short = f.name.replace(':', "_");
            files.insert(format!("particles/{short}.json"), text(&f.json));
            if f.yours {
                table(d, "particle_effects").insert(short.clone(), json!(f.name));
            }
            if f.yours && f.when == when {
                out.push(script.map_or_else(|| json!({ "effect": short }), |s| json!({ "effect": short, "pre_effect_script": s })));
            }
        }
        out
    };

    let (trail, hit, kill, death) = (Slot::Trail.index(), Slot::Hit.index(), Slot::Kill.index(), Slot::Death.index());
    let mut walk = Vec::new();
    for when in When::WALKS.into_iter().filter(|w| *w != When::Leap) {
        for i in 0..catalog::of(Slot::Trail).len() {
            walk.push(Case { number: doing(when) * 100 + i + 1, effects: launch(Slot::Trail, when, i, None), lasts: 0.0 });
        }
    }
    let mut cases = |slot: Slot, when: When, from: usize, script: Option<&str>| -> Vec<Case> {
        let all = catalog::of(slot);
        let case = |i: usize| {
            let spark = all[i].spark()?;
            Some(Case { number: from + i + 1, effects: launch(slot, when, i, script), lasts: spark.lasts })
        };
        (0..all.len()).filter_map(case).filter(|c| !c.effects.is_empty()).collect()
    };
    let leaps = cases(Slot::Trail, When::Leap, 0, None);
    let hits = cases(Slot::Hit, When::Once, 0, Some(&place(channel::HIT)));
    let kills = cases(Slot::Kill, When::Once, 0, Some(&place(channel::KILL)));
    let mut deaths = cases(Slot::Death, When::Once, 0, Some(&here(true)));
    deaths.extend(cases(Slot::Death, When::Once, deaths.len(), Some(&here(false))));
    walk.retain(|c| !c.effects.is_empty());

    let mut controllers = vec![("walk".to_string(), while_doing(&walk))];
    for (name, slot, cases) in [("leap", Slot::Trail, &leaps), ("hit", Slot::Hit, &hits), ("kill", Slot::Kill, &kills), ("death", Slot::Death, &deaths)] {
        controllers.extend((0..lanes(slot)).map(|lane| (format!("{name}{lane}"), once(slot, lane, cases))));
    }
    let names: Vec<String> = controllers.iter().map(|c| format!("lex_f_{}", c.0)).collect();
    let mut all = Map::new();
    all.insert("controller.animation.lex.fx".into(), json!({ "initial_state": "on", "states": { "on": { "animations": names } } }));
    for (name, controller) in controllers {
        all.insert(format!("controller.animation.lex.fx.{name}"), controller);
        table(d, "animations").insert(format!("lex_f_{name}"), json!(format!("controller.animation.lex.fx.{name}")));
    }
    table(d, "animations").insert("lex_fx".into(), json!("controller.animation.lex.fx"));
    files.insert("animation_controllers/lex_fx.animation_controllers.json".into(), text(&json!({ "format_version": "1.10.0", "animation_controllers": all })));

    let mut start = "variable.lex_fx = 0; variable.lex_fw = 0; variable.lex_fa = 0; variable.lex_fl = 0;".to_string();
    for n in [Slot::Trail, Slot::Hit, Slot::Kill, Slot::Death].map(Slot::index) {
        start += &format!(" variable.lex_i{n} = 0; variable.lex_fn{n} = -1; variable.lex_fp{n} = 0; variable.lex_ft{n} = 99; variable.lex_fc{n} = 0;");
    }
    // Qué hay puesto: lo dice el cliente; sin él, lo que se eligió al jugar.
    let worn = |slot: Slot| {
        let n = slot.index();
        let own = wearing.get(slot.key()).and_then(|w| w.as_deref()).and_then(|w| catalog::find(slot, w)).map_or(0, |i| i + 1);
        format!("temp.lex_a = {}; variable.lex_i{n} = temp.lex_a > 0 ? temp.lex_a - 1 : {own};", ask(channel::EQUIPPED, &[&n.to_string(), "0"]))
    };
    let mut frame: Vec<String> = [Slot::Trail, Slot::Kill, Slot::Death].map(worn).into();
    let code = |w: When| doing(w) * 100;
    // Lo que cuenta el cliente: la primera vez solo se apunta por dónde va.
    let counted = |n: usize, channel: u32, which: &str| format!("temp.lex_a = {}; temp.lex_c = variable.lex_fn{n} >= 0 && temp.lex_a > 0 && temp.lex_a != variable.lex_fn{n}; variable.lex_fn{n} = temp.lex_a;", ask(channel, &[which]));
    frame.extend([
        pulse(Slot::Trail, &format!("variable.lex_n < 0.5 && variable.lex_ft{trail} > 0.1 && (variable.lex_tj == 0 || (variable.lex_tl == 0 && variable.lex_fa > 0.15))"), &format!("variable.lex_i{trail}")),
        "variable.lex_fa = (query.is_on_ground || query.is_riding) ? 0 : math.min(variable.lex_fa + query.delta_time, 9);".into(),
        // Nadando con tus ojos la estela saldría delante de ellos: solo desde fuera.
        format!(
            "variable.lex_fw = (variable.lex_i{trail} == 0 || !query.is_alive || query.is_invisible || (variable.lex_n > 0.5 && (variable.is_first_person ?? 0))) ? 0 : \
             variable.lex_i{trail} + (variable.lex_n > 0.5 ? {} : (variable.lex_fa > 0.08 ? {} : (query.is_sneaking ? {} : (variable.lex_v > 0.11 ? {} : {}))));",
            code(When::Swim),
            code(When::Air),
            code(When::Low),
            code(When::Run),
            code(When::Still)
        ),
        counted(hit, channel::HIT, "0"),
        // Cuál es depende del arma con la que ha sido: se pregunta después del golpe.
        worn(Slot::Hit),
        pulse(Slot::Hit, "temp.lex_c", &format!("variable.lex_i{hit}")),
        counted(kill, channel::KILL, "0"),
        pulse(Slot::Kill, "temp.lex_c", &format!("variable.lex_i{kill}")),
        // La tuya la sabe el juego, o el cliente donde nadie se muere de verdad.
        counted(death, channel::KILL, "4"),
        pulse(
            Slot::Death,
            &format!("(temp.lex_c || (variable.lex_fl && !query.is_alive)) && variable.lex_ft{death} > 1.5"),
            &format!("variable.lex_i{death} == 0 ? 0 : variable.lex_i{death} + ((variable.is_first_person ?? 0) ? 0 : {})", catalog::of(Slot::Death).len()),
        ),
        "variable.lex_fl = query.is_alive;".into(),
    ]);
    list(&mut d["scripts"], "initialize").push(json!(start));
    let scripts = list(&mut d["scripts"], "pre_animation");
    scripts.push(json!(format!("variable.lex_fx = !{DOLL} && variable.lex_me && !(variable.map_face_icon ?? 0);")));
    scripts.push(json!(format!("variable.lex_fx ? {{ {} }};", frame.join(" "))));
    list(&mut d["scripts"], "animate").push(json!({ "lex_fx": "variable.lex_fx" }));
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use lex_cosmetics::molang::{Names, Script, Values};
    use lex_cosmetics::motion;

    use super::*;

    fn pack() -> (Files, Json) {
        let (mut files, mut d) = (Files::new(), json!({ "scripts": {} }));
        add(&mut files, &mut d, &Wearing::new());
        (files, d)
    }
    fn read(files: &Files, name: &str) -> Json {
        serde_json::from_slice(&files[name]).unwrap()
    }
    fn controllers(files: &Files) -> Map<String, Json> {
        read(files, "animation_controllers/lex_fx.animation_controllers.json")["animation_controllers"].as_object().unwrap().clone()
    }

    /// Una máquina de estados: qué lanza cada uno y adónde va.
    type Machine = BTreeMap<String, (Vec<String>, Vec<(Script, String)>)>;

    /// El juego en pequeño: hace las cuentas y pasa de un estado a otro.
    struct Toy {
        names: Names,
        values: Values,
        lines: Vec<(Option<Script>, Script)>,
        machines: Vec<(String, Machine)>,
    }
    impl Toy {
        fn new() -> Toy {
            let (files, d) = pack();
            let (mut names, mut values) = (Names::default(), Values::default());
            let text = |j: &Json| j.as_str().unwrap().to_string();
            for l in motion::start().into_iter().chain(d["scripts"]["initialize"].as_array().unwrap().iter().map(text)) {
                Script::new(&l, &mut names).unwrap().run(&mut values);
            }
            let lines = motion::each_frame().into_iter().chain(d["scripts"]["pre_animation"].as_array().unwrap().iter().map(text));
            let lines = lines
                .map(|l| match l.split_once(" ? { ") {
                    Some((test, body)) => (Some(Script::new(test, &mut names).unwrap()), Script::new(body.strip_suffix(" };").unwrap(), &mut names).unwrap()),
                    None => (None, Script::new(&l, &mut names).unwrap()),
                })
                .collect();
            let all = controllers(&files);
            let list = all["controller.animation.lex.fx"]["states"]["on"]["animations"].as_array().unwrap().clone();
            let machines = list
                .iter()
                .map(|short| {
                    let c = &all[d["animations"][short.as_str().unwrap()].as_str().unwrap()];
                    let states: Machine = c["states"]
                        .as_object()
                        .unwrap()
                        .iter()
                        .map(|(name, s)| {
                            let effects = s["particle_effects"].as_array().into_iter().flatten().map(|e| text(&e["effect"])).collect();
                            let out = s["transitions"].as_array().unwrap().iter().flat_map(|t| t.as_object().unwrap().iter()).map(|(to, test)| (Script::new(test.as_str().unwrap(), &mut names).unwrap(), to.clone())).collect();
                            (name.clone(), (effects, out))
                        })
                        .collect();
                    (text(&c["initial_state"]), states)
                })
                .collect();
            let mut toy = Toy { names, values, lines, machines };
            toy.set("variable.lex_me", 1.0);
            toy.set("query.is_alive", 1.0);
            toy.set("query.is_on_ground", 1.0);
            toy
        }
        fn set(&mut self, name: &str, value: f32) {
            let place = self.names.place(&name.replace(' ', ""));
            self.values.set(place, value);
        }
        fn answer(&mut self, channel: u32, args: &[&str], value: f32) {
            self.set(&ask(channel, args), value);
        }
        fn wear(&mut self, slot: Slot, id: &str) {
            let worn = catalog::find(slot, id).map_or(1, |i| i + 2);
            self.answer(channel::EQUIPPED, &[&slot.index().to_string(), "0"], worn as f32);
        }
        /// Deja pasar el tiempo; devuelve lo que se ha lanzado, en orden.
        fn run(&mut self, seconds: f32) -> Vec<String> {
            let mut out = Vec::new();
            self.set("query.delta_time", 1.0 / 60.0);
            for _ in 0..(seconds * 60.0) as usize {
                for (test, body) in &self.lines {
                    if test.as_ref().is_none_or(|t| t.value(&self.values) != 0.0) {
                        body.run(&mut self.values);
                    }
                }
                let on = self.names.place("variable.lex_fx");
                if self.values.get(on) != Some(1.0) {
                    continue;
                }
                for (now, states) in &mut self.machines {
                    if let Some((_, to)) = states[now].1.iter().find(|(test, _)| test.value(&self.values) != 0.0) {
                        out.extend(states[to].0.iter().cloned());
                        *now = to.clone();
                    }
                }
            }
            out
        }
    }
    /// Lo que lanza el jugador de ese efecto.
    fn of(slot: Slot, id: &str, when: When) -> Vec<String> {
        let spark = catalog::of(slot)[catalog::find(slot, id).unwrap()].spark().unwrap();
        let out: Vec<String> = spark.files().into_iter().filter(|f| f.yours && f.when == when).map(|f| f.name.replace(':', "_")).collect();
        assert!(!out.is_empty(), "{id} {when:?}");
        out
    }

    /// Lo que se nombra, existe; y todo lo que hay se usa.
    #[test]
    fn everything_it_names_exists() {
        let (files, d) = pack();
        let mut ids = BTreeMap::new();
        for name in files.keys().filter(|n| n.starts_with("particles/")) {
            let j = read(&files, name);
            let of = &j["particle_effect"]["description"];
            assert!(files.contains_key(&format!("{}.png", of["basic_render_parameters"]["texture"].as_str().unwrap())));
            assert!(ids.insert(of["identifier"].as_str().unwrap().to_string(), j).is_none(), "{name}: repetido");
        }
        let known = d["particle_effects"].as_object().unwrap();
        let mut used = BTreeSet::new();
        for (name, c) in controllers(&files) {
            let states = c["states"].as_object().unwrap();
            assert!(states.contains_key(c["initial_state"].as_str().unwrap()), "{name}");
            for (state, s) in states {
                for (to, _) in s["transitions"].as_array().into_iter().flatten().flat_map(|t| t.as_object().unwrap()) {
                    assert!(states.contains_key(to) && to != state, "{name}: de {state} a {to}");
                }
                for e in s["particle_effects"].as_array().into_iter().flatten() {
                    used.insert(known[e["effect"].as_str().unwrap()].as_str().unwrap().to_string());
                }
                for a in s["animations"].as_array().into_iter().flatten() {
                    assert!(d["animations"][a.as_str().unwrap()].is_string(), "{name}: {a}");
                }
            }
        }
        assert_eq!(used.len(), known.len(), "hay efectos en la ficha que nadie lanza");
        for id in used.clone() {
            for e in ids[&id]["particle_effect"]["events"].as_object().into_iter().flatten() {
                used.insert(e.1["particle_effect"]["effect"].as_str().unwrap().to_string());
            }
        }
        assert_eq!(used, ids.keys().cloned().collect(), "hay archivos que nadie usa, o que faltan");
    }

    /// Cada cosa que haces suelta lo suyo, y cambiar de estela es al instante.
    #[test]
    fn trails_follow_what_you_do() {
        let mut toy = Toy::new();
        assert!(toy.run(1.0).is_empty());
        for id in ["trail-fire", "trail-bolt"] {
            toy.wear(Slot::Trail, id);
            assert_eq!(toy.run(0.05), of(Slot::Trail, id, When::Still));
            assert!(toy.run(1.0).is_empty());
            toy.set("query.ground_speed", 5.6);
            assert_eq!(toy.run(1.0), of(Slot::Trail, id, When::Run));
            // Un salto: lo de saltar, lo del aire y lo de caer.
            toy.set("query.is_on_ground", 0.0);
            toy.set("query.vertical_speed", 6.0);
            let [leap, air, run, swim] = [When::Leap, When::Air, When::Run, When::Swim].map(|w| of(Slot::Trail, id, w));
            assert_eq!(toy.run(0.5), [leap.clone(), air].concat());
            toy.set("query.is_on_ground", 1.0);
            toy.set("query.vertical_speed", 0.0);
            assert_eq!(toy.run(0.5).into_iter().collect::<BTreeSet<_>>(), [leap, run].concat().into_iter().collect());
            toy.set("query.is_sneaking", 1.0);
            assert_eq!(toy.run(0.5), of(Slot::Trail, id, When::Low));
            toy.set("query.is_sneaking", 0.0);
            toy.run(0.2);
            toy.set("query.is_swimming", 1.0);
            toy.set("query.is_on_ground", 0.0);
            assert_eq!(toy.run(1.0), swim);
            // Con tus ojos la tendrías en la cara.
            toy.set("variable.is_first_person", 1.0);
            assert!(toy.run(1.0).is_empty());
            toy.set("variable.is_first_person", 0.0);
            assert_eq!(toy.run(1.0), swim);
            toy.set("query.is_swimming", 0.0);
            toy.set("query.is_on_ground", 1.0);
            toy.set("query.ground_speed", 0.0);
            toy.run(1.5);
        }
        toy.wear(Slot::Trail, "");
        toy.set("query.ground_speed", 5.6);
        assert!(toy.run(1.0).is_empty());
    }

    /// Cada golpe y cada baja lanza lo suyo una vez, aunque vengan seguidas.
    #[test]
    fn every_kill_and_hit_is_seen_once() {
        for (slot, channel, id, other) in [(Slot::Kill, channel::KILL, "kill-blackhole", "kill-grave"), (Slot::Hit, channel::HIT, "hit-slash", "hit-claws")] {
            let mut toy = Toy::new();
            // Las de antes de entrar no cuentan.
            toy.answer(channel, &["0"], 5.0);
            toy.wear(slot, id);
            assert!(toy.run(1.0).is_empty());
            let mut serial = 5.0;
            for wait in [0.4, 0.1, 6.0, 0.5] {
                serial += 1.0;
                toy.answer(channel, &["0"], serial);
                assert_eq!(toy.run(wait), of(slot, id, When::Once), "{id}, tras {wait}");
            }
            toy.wear(slot, other);
            assert!(toy.run(1.0).is_empty());
            toy.answer(channel, &["0"], serial + 1.0);
            assert_eq!(toy.run(1.0), of(slot, other, When::Once));
            // Sin nada puesto, nada; y al volver a ponerlo no sale lo de antes.
            toy.wear(slot, "");
            toy.answer(channel, &["0"], serial + 2.0);
            assert!(toy.run(1.0).is_empty());
            toy.wear(slot, id);
            assert!(toy.run(5.0).is_empty());
        }
    }

    /// Pegando sin parar salen todos, y ninguno corta al anterior antes de tiempo.
    #[test]
    fn a_flurry_of_hits_is_seen_whole() {
        for item in 0..catalog::of(Slot::Hit).len() {
            let id = catalog::of(Slot::Hit)[item].id;
            let mut toy = Toy::new();
            toy.answer(channel::HIT, &["0"], 1.0);
            toy.wear(Slot::Hit, id);
            toy.run(1.0);
            let first = toy.machines.iter().position(|(_, m)| m.keys().any(|s| *s == format!("s{}", (item + 1) * lanes(Slot::Hit) * 2)) && m.len() == catalog::of(Slot::Hit).len() * 2 + 1).unwrap();
            let states = |toy: &Toy| toy.machines[first..first + lanes(Slot::Hit)].iter().map(|m| m.0.clone()).collect::<Vec<_>>();
            let mut since = vec![0.0f32; lanes(Slot::Hit)];
            let mut before = states(&toy);
            for n in 0..40 {
                toy.answer(channel::HIT, &["0"], 2.0 + n as f32);
                assert_eq!(toy.run(0.1), of(Slot::Hit, id, When::Once), "{id}: el {n}");
                let now = states(&toy);
                let changed: Vec<usize> = (0..now.len()).filter(|i| now[*i] != before[*i]).collect();
                assert_eq!(changed.len(), 1, "{id}: {changed:?}");
                since.iter_mut().for_each(|t| *t += 0.1);
                assert!(n < now.len() || since[changed[0]] > 0.75, "{id}: cortado a los {}", since[changed[0]]);
                since[changed[0]] = 0.0;
                before = now;
            }
        }
    }

    #[test]
    fn your_death_is_seen_from_inside_and_from_outside() {
        let mut toy = Toy::new();
        toy.wear(Slot::Death, "death-reaper");
        toy.wear(Slot::Trail, "trail-fire");
        toy.run(1.0);
        for (first, fake) in [(1.0, false), (0.0, false), (1.0, true)] {
            toy.set("variable.is_first_person", first);
            if fake { toy.answer(channel::KILL, &["4"], 1.0) } else { toy.set("query.is_alive", 0.0) }
            assert_eq!(toy.run(3.0), of(Slot::Death, "death-reaper", When::Once));
            let state = &toy.machines.last().unwrap().0;
            let n = catalog::find(Slot::Death, "death-reaper").unwrap() + 1 + if first > 0.0 { 0 } else { catalog::of(Slot::Death).len() };
            assert!([n * 2, n * 2 + 1].map(|m| format!("s{m}")).contains(state), "{state}");
            toy.set("query.is_alive", 1.0);
            let back = toy.run(3.0);
            assert!(fake || back == of(Slot::Trail, "trail-fire", When::Still), "{back:?}");
        }
    }

    /// En los muñecos de la interfaz, ni una partícula: cierran el juego.
    #[test]
    fn dolls_and_others_get_nothing() {
        for (name, value) in [("query.is_in_ui", 1.0), ("variable.is_paperdoll", 1.0), ("variable.map_face_icon", 1.0), ("variable.lex_me", 0.0)] {
            let mut toy = Toy::new();
            toy.set(name, value);
            toy.wear(Slot::Trail, "trail-fire");
            toy.wear(Slot::Death, "death-reaper");
            toy.set("query.ground_speed", 5.6);
            assert!(toy.run(1.0).is_empty());
            toy.set("query.is_alive", 0.0);
            assert!(toy.run(1.0).is_empty(), "{name}");
        }
    }

    /// Tu muerte, con tus ojos, sale delante de donde miras.
    #[test]
    fn your_death_is_in_front_of_you() {
        for (yaw, body, want) in [(0.0, 0.0, [0.0, -AHEAD]), (90.0, 0.0, [AHEAD, 0.0]), (180.0, 0.0, [0.0, AHEAD]), (40.0, 40.0, [0.0, -AHEAD]), (-130.0, -130.0, [0.0, -AHEAD])] {
            let (mut names, mut values) = (Names::default(), Values::default());
            let s = Script::new(&here(true), &mut names).unwrap();
            values.set(names.place(&ask(channel::KILL, &["5"]).replace(' ', "")), yaw);
            values.set(names.place("query.body_y_rotation"), body);
            s.run(&mut values);
            let got = SPOT.map(|n| values.get(names.place(n)).unwrap());
            assert!((got[0] - want[0]).abs() < 1e-3 && got[1] == -EYES && (got[2] - want[1]).abs() < 1e-3, "{yaw}: {got:?}");
        }
    }

    /// El sitio se cuenta desde ti y girado contigo: a la derecha y hacia atrás.
    #[test]
    fn the_spot_turns_with_you() {
        for (yaw, [x, y, z], want) in [(0.0, [0.0, -1.6, 3.0], [0.0, -3.0]), (90.0, [-3.0, -1.6, 0.0], [0.0, -3.0]), (0.0, [-2.0, 0.5, 0.0], [2.0, 0.0]), (180.0, [2.0, 0.5, -4.0], [2.0, -4.0])] {
            for (channel, size) in [(channel::HIT, Some(0.4)), (channel::KILL, None)] {
                let (mut names, mut values) = (Names::default(), Values::default());
                let s = Script::new(&place(channel), &mut names).unwrap();
                for (i, v) in [x, y, z, 0.4].into_iter().enumerate() {
                    values.set(names.place(&ask(channel, &[&(i + 1).to_string()]).replace(' ', "")), v);
                }
                values.set(names.place("query.body_y_rotation"), yaw);
                s.run(&mut values);
                let got = SPOT.map(|n| values.get(names.place(n)).unwrap());
                assert!((got[0] - want[0]).abs() < 1e-3 && (got[1] - y).abs() < 1e-3 && (got[2] - want[1]).abs() < 1e-3, "{yaw}: {got:?}");
                // De un golpe se dice además el tamaño.
                assert_eq!(values.get(names.place(NEAR)), size);
            }
        }
    }
}
