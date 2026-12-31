//! Comprobaciones con los huesos de verdad: lo que se ve tiene que coincidir con
//! lo que calculan las cuerdas y las patas, sin saltos ni quietud.

use super::super::brain::{Mood, Nature, Star};
use super::super::{Pet, all};
use super::*;
use crate::model::{Model, Moves};
use crate::molang::{Names, Script, Values};

/// Una mascota con su esqueleto, sin dibujarla.
struct Doll {
    pet: &'static Pet,
    model: Model,
    moves: Moves,
    names: Names,
    values: Values,
    p: Puppet,
    time: f32,
    /// Hacia dónde está tu cuerpo: gira deprisa, pero gira.
    body: f32,
}
/// Lo que haces tú en un momento dado.
#[derive(Clone, Copy, Default)]
struct You {
    speed: f32,
    body: f32,
    air: bool,
    sneak: bool,
    /// A qué estás; si no se dice, quieto no estás a nada.
    mood: Option<Mood>,
    /// Con tus ojos.
    first: bool,
}

impl Doll {
    fn new(pet: &'static Pet) -> Doll {
        let model = (pet.model)();
        let mut names = Names::default();
        let moves = Moves::new(&model, &mut names).unwrap_or_else(|e| panic!("{}: {e}", pet.id));
        assert!(model.before.iter().all(|l| Script::new(l, &mut names).is_ok()), "{}", pet.id);
        Doll { pet, model, moves, names, values: Values::default(), p: Puppet::new(pet.temper, pet.rig, 9), time: 0.0, body: 20.0 }
    }
    fn step(&mut self, dt: f32, y: You) {
        self.time += dt;
        self.body = turn(self.body + turn(y.body - self.body).clamp(-900.0 * dt, 900.0 * dt));
        let (s, c) = self.body.to_radians().sin_cos();
        let mood = y.mood.unwrap_or(if y.air || y.sneak || y.speed > 0.0 { Mood::Busy } else { Mood::Free });
        self.p.step(&Sight { dt, step: [-s * y.speed * dt, 0.0, c * y.speed * dt], body: self.body, ground: !y.air, sneak: y.sneak, mood, first: y.first, ..Default::default() });
        assert!(self.p.shown.iter().all(|v| v.is_finite()), "{} {:?}", self.pet.id, self.p.brain.act);
    }
    fn run(&mut self, seconds: f32, y: You) {
        for _ in 0..(seconds * 90.0) as usize {
            self.step(1.0 / 90.0, y);
        }
    }
    /// Dónde está cada hueso. Sin raíz, se queda en el sitio y sin girar.
    fn bones(&mut self, rooted: bool) -> Vec<Place> {
        for (n, v) in [("query.life_time", self.time), ("query.delta_time", 0.011), ("query.time_of_day", (self.time / 1200.0).fract()), ("query.target_x_rotation", 0.0), ("query.target_y_rotation", 0.0)] {
            self.values.set(self.names.place(n), v);
        }
        for i in 0..COUNT {
            let v = if rooted { self.p.shown[i] } else { [0.0, 0.0, 0.0, 0.0, 1.0].get(i).copied().unwrap_or(self.p.shown[i]) };
            self.values.set(self.names.place(&format!("variable.lex_q{i}")), v);
        }
        let mut out: Vec<Place> = Vec::new();
        for (i, b) in self.model.bones.iter().enumerate() {
            let parent = self.model.bones[..i].iter().position(|o| o.name == b.parent).map_or(Place::HOME, |j| out[j]);
            let [r, t, s] = self.moves.of(i, &self.values);
            let turn = std::array::from_fn(|k| b.rotation[k] + r[k]);
            let pivot = [-b.pivot[0], b.pivot[1], b.pivot[2]];
            out.push(parent.then(Place::moved([-t[0] * ACROSS, t[1], t[2]]).then(Place::around(pivot, Place::turned(turn).then(Place::scaled(s))))));
        }
        out
    }
    fn index(&self, name: &str) -> Option<usize> {
        self.model.bones.iter().position(|b| b.name == name)
    }
    /// Las ocho esquinas de cada pieza de los huesos que se pidan.
    fn corners(&self, at: &[Place], which: impl Fn(&str) -> bool) -> Vec<V3> {
        let mut out = Vec::new();
        for (b, place) in self.model.bones.iter().zip(at).filter(|(b, _)| which(&b.name)) {
            for c in &b.cubes {
                let own = if c.rotation == [0.0; 3] { *place } else { place.then(Place::around([-c.pivot[0], c.pivot[1], c.pivot[2]], Place::turned(c.rotation))) };
                for n in 0..8 {
                    let p: V3 = std::array::from_fn(|k| c.origin[k] + if n >> k & 1 == 1 { c.size[k] } else { 0.0 });
                    out.push(own.at([-p[0], p[1], p[2]]));
                }
            }
        }
        out
    }
    fn grounded(&self) -> bool {
        let m = &self.p.brain;
        !m.air && !m.perched && m.fly.x < 0.01 && !m.leaping() && m.leap.x < 0.01 && m.size.x > 0.99
    }
}
/// Un punto del modelo dentro de un hueso ya colocado, sin la X del revés.
fn within(place: Place, p: V3) -> V3 {
    let [x, y, z] = place.at([-p[0], p[1], p[2]]);
    [-x, y, z]
}
/// Lo mismo con todas las que hagan falta, unas cuantas a la vez.
fn each<T: Send>(which: impl Fn(&Pet) -> bool, work: impl Fn(&'static Pet) -> T + Sync) -> Vec<T> {
    let pets: Vec<&'static Pet> = all().filter(|p| which(p)).collect();
    crate::spread(pets.len(), |i| work(pets[i]))
}
/// Si alguna vez hace esto: estar de pie, lo que tenga en su lista o lo suyo.
fn does(pet: &Pet, act: Act) -> bool {
    act == Act::Stand || act == Act::Star && pet.temper.star != Star::None || pet.temper.acts.iter().any(|a| a.0 == act)
}
/// Medio minuto tuyo: quieto, andando, corriendo, dando vueltas, saltando,
/// agachado y nadando.
fn day(t: f32) -> You {
    let body = 70.0 * (t * 0.31).sin() + t * 9.0;
    match t as i32 % 30 {
        0..=8 => You { body: 20.0, ..Default::default() },
        9..=12 => You { speed: 4.3, body, ..Default::default() },
        13 => You { speed: 4.3, body, air: t.fract() < 0.55, ..Default::default() },
        14..=18 => You { speed: 5.6, body, ..Default::default() },
        19 => You { speed: 1.3, body, sneak: true, ..Default::default() },
        20..=22 => You { body: 20.0, sneak: t.fract() < 0.2, ..Default::default() },
        // Nadando.
        23..=25 => You { speed: 2.2, body, air: true, ..Default::default() },
        _ => You { speed: 7.0, body, ..Default::default() },
    }
}

#[test]
fn the_catalog_is_full_and_light() {
    let mut names = std::collections::HashSet::new();
    let mut n = 0;
    for pet in all() {
        n += 1;
        assert!(names.insert(pet.name) && !pet.temper.acts.is_empty());
        let m = (pet.model)();
        let sheet = m.paint(super::super::DENSITY, pet.frames);
        let (w, h) = (sheet.frames[0].w, sheet.frames[0].h);
        println!("{} huesos {} piezas {} textura {w}x{h}x{}", pet.id, m.bones.len(), m.cubes(), pet.frames);
        assert!(m.cubes() <= 700, "{}: {} piezas", pet.id, m.cubes());
        assert!(m.bones.len() <= 90, "{}: {} huesos", pet.id, m.bones.len());
        assert!(w.max(h) <= 640, "{}: {w}x{h}", pet.id);
        // Todo hueso cuelga de otro que ya existe.
        for (i, b) in m.bones.iter().enumerate().skip(1) {
            assert!(m.bones[..i].iter().any(|o| o.name == b.parent), "{}: {} cuelga de {}", pet.id, b.name, b.parent);
        }
    }
    assert!(n >= 20, "{n}");
}

/// Ninguna se queda como una estatua, haga lo que haga.
#[test]
fn none_is_ever_still() {
    let mut bad = Vec::new();
    for pet in all() {
        let mut d = Doll::new(pet);
        d.run(6.0, You::default());
        for act in Act::ALL {
            if !does(pet, act) {
                continue;
            }
            d.p.brain.play(act);
            if matches!(act, Act::Stand | Act::Sit | Act::Lie | Act::Sleep) {
                d.p.brain.long = 99.0;
            }
            d.run(0.9, You::default());
            // Lo que más se mueve en medio segundo.
            let mut low: Vec<V3> = Vec::new();
            let mut high: Vec<V3> = Vec::new();
            for i in 0..45 {
                d.step(1.0 / 90.0, You::default());
                if i % 5 > 0 {
                    continue;
                }
                let at = d.bones(false);
                let all = d.corners(&at, |n| n.starts_with("pet") && !n.starts_with("petFuego"));
                if low.is_empty() {
                    (low, high) = (all.clone(), all);
                } else {
                    for ((l, h), p) in low.iter_mut().zip(&mut high).zip(all) {
                        for k in 0..3 {
                            (l[k], h[k]) = (l[k].min(p[k]), h[k].max(p[k]));
                        }
                    }
                }
            }
            let most = low.iter().zip(&high).map(|(l, h)| super::size(minus(*h, *l))).fold(0.0, f32::max);
            let hidden = matches!(pet.rig, Rig::Reaper(_)) && d.p.shown[REAR_P] < 0.2;
            if !hidden && most < 0.4 {
                bad.push(format!("{} {act:?}: {most:.2}", pet.id));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Ni al cambiar de cosa ni al echar a correr pega nada un salto de golpe.
#[test]
fn nothing_jumps() {
    let mut worst = each(|_| true, |pet| {
        let mut d = Doll::new(pet);
        let mut before: Option<[Vec<V3>; 2]> = None;
        let mut turn_of = 0;
        let (mut poses, mut fresh) = ([d.p.shown; 2], 0);
        let mut most = (0.0f32, String::new());
        // Cada postura, un rato; y después un día entero a su aire.
        let acts: Vec<Act> = Act::ALL.into_iter().filter(|a| does(pet, *a)).collect();
        d.run(5.0, You::default());
        // De una a otra salteando, para probar cambios distintos.
        let skip = (2..).find(|n| (1..=acts.len()).filter(|k| acts.len() % k == 0 && n % k == 0).count() == 1).unwrap();
        for i in 0..14_400 {
            let t = i as f32 / 180.0;
            let you = if t < 40.0 { You::default() } else { day(t - 40.0) };
            if t < 40.0 && i % 306 == 0 {
                turn_of += skip;
                let act = acts[turn_of % acts.len()];
                // En el juego nunca empieza lo suyo sin acabar lo suyo.
                if act != d.p.brain.act {
                    d.p.brain.play(act);
                }
            }
            let (perched, act) = (d.p.brain.perched, d.p.brain.act);
            d.step(1.0 / 180.0, you);
            if matches!(pet.rig, Rig::Reaper(_)) && (d.p.brain.sunk.x > 0.8 || d.p.shown[REAR_P] < 0.08) {
                // Hundida en su pozo, o deshecha en humo, no se ve: sale por otro lado.
                before = None;
                continue;
            }
            let at = d.bones(false);
            // Un punto por hueso, a un paso de donde gira: así cuenta también lo que gira.
            let now: Vec<V3> = d.model.bones.iter().zip(&at).map(|(b, p)| within(*p, [b.pivot[0] + 3.0, b.pivot[1] + 3.0, b.pivot[2] + 3.0])).collect();
            fresh = usize::saturating_sub(fresh, 1);
            if let Some([a, b]) = before.as_ref().filter(|_| fresh == 0) {
                for (n, bone) in d.model.bones.iter().enumerate() {
                    // Gotas que caen y vuelven a empezar; y lo escondido no cuenta.
                    if bone.name == "petGotas" || bone.name.starts_with("petFuego") {
                        continue;
                    }
                    let jump = super::size(std::array::from_fn(|k| now[n][k] - 2.0 * b[n][k] + a[n][k]));
                    // Al galope, una zarpa va y viene al doble de velocidad que el cuerpo.
                    let paw = ["petMuslo", "petPata", "petPie", "petDedos"].iter().any(|p| bone.name.starts_with(p));
                    let jump = if paw && d.p.brain.speed() > 5.0 { jump / 1.25 } else { jump };
                    if jump > most.0 {
                        // Qué valores de la postura han pegado el tirón.
                        let mut why: Vec<(f32, usize)> = (BODY_Y..COUNT).map(|i| ((d.p.shown[i] - 2.0 * poses[1][i] + poses[0][i]).abs(), i)).collect();
                        why.sort_by(|a, b| b.0.total_cmp(&a.0));
                        let why: Vec<String> = why[..4].iter().map(|(v, i)| format!("q{i} {v:.1} ({:.1} {:.1} {:.1})", poses[0][*i], poses[1][*i], d.p.shown[*i])).collect();
                        let m = &d.p.brain;
                        most = (jump, format!("{} {} {act:?}→{:?} {t:.2} posada {perched}→{} vuela {:.2} salta {:.2} lleva {:.2} | {}", pet.id, bone.name, m.act, m.perched, m.fly.x, m.leap.x, m.since, why.join(", ")));
                    }
                }
            }
            poses = [poses[1], d.p.shown];
            // Al reaparecer hacen falta tres para saber si hay salto.
            before = Some(match before {
                Some([_, b]) => [b, now],
                None => {
                    let still = now.clone();
                    fresh = 2;
                    [still, now]
                }
            });
        }
        println!("{:.2} {}", most.0, most.1);
        most
    });
    worst.retain(|w| w.0 > 1.6);
    assert!(worst.is_empty(), "{} con saltos", worst.len());
}

/// Cada una hace lo suyo: no hay dos con el mismo repertorio, y dar volteretas o
/// girar a tu alrededor es cosa de unas pocas.
#[test]
fn each_has_its_own_ways() {
    let mut sets = std::collections::HashSet::new();
    let mut stars = std::collections::HashSet::new();
    let (mut flips, mut rounds) = (0, 0);
    for pet in all() {
        let mut acts: Vec<String> = pet.temper.acts.iter().map(|a| format!("{:?}", a.0)).collect();
        acts.sort();
        assert!(sets.insert(acts), "{}: hace lo mismo que otra", pet.id);
        assert!(pet.temper.star != Star::None && stars.insert(pet.temper.star), "{}: su animación propia la tiene otra", pet.id);
        let does = |a: Act| pet.temper.acts.iter().any(|x| x.0 == a);
        let rolls = does(Act::Flutter) && matches!(pet.rig, Rig::Wyvern(_));
        flips += usize::from(does(Act::Loop) || rolls);
        rounds += usize::from(does(Act::Circle) || matches!(pet.temper.star, Star::Orbit | Star::Spiral | Star::Emblem));
    }
    assert!(flips <= 3 && rounds <= 3, "{flips} dan volteretas y {rounds} te rodean");
}

/// Y tampoco su sitio: la interrumpas cuando la interrumpas, va desde donde está.
#[test]
fn none_teleports_when_you_interrupt_it() {
    let mut worst = each(|_| true, |pet| {
        let mut most = (0.0f32, String::new());
        for act in Act::ALL.into_iter().filter(|a| does(pet, *a) && !a.quiet()) {
            for cut in 1..=12 {
                let mut d = Doll::new(pet);
                d.run(6.0, You::default());
                d.p.brain.play(act);
                let cut = d.p.brain.long.min(9.0) * cut as f32 / 12.5;
                let (mut seen, mut you) = (Vec::<V3>::new(), [0.0; 3]);
                for i in 0..((cut + 1.6) * 180.0) as usize {
                    let t = i as f32 / 180.0;
                    let now = if t < cut { You::default() } else { You { speed: 5.6, body: 60.0, ..Default::default() } };
                    d.step(1.0 / 180.0, now);
                    let (s, c) = d.body.to_radians().sin_cos();
                    you = add(you, [-s * now.speed / 180.0, 0.0, c * now.speed / 180.0]);
                    let m = &d.p.brain;
                    if m.sunk.x > 0.8 || d.p.shown[SIZE] < 0.08 || matches!(pet.rig, Rig::Reaper(_)) && d.p.shown[REAR_P] < 0.08 {
                        // Escondida no se ve: sale por otro lado.
                        seen.clear();
                        continue;
                    }
                    seen.push(add(m.seen(), you));
                    if let [.., a, b, c] = seen[..] {
                        let jump = super::size(std::array::from_fn(|k| c[k] - 2.0 * b[k] + a[k])) * PIXELS;
                        if jump > most.0 {
                            most = (jump, format!("{} {act:?} cortado a los {cut:.2}: en {t:.3} {:?} salta {:.2} posada {} | {a:.2?} {b:.2?} {c:.2?}", pet.id, m.act, m.jump, m.perched));
                        }
                    }
                }
            }
        }
        println!("{:.2} {}", most.0, most.1);
        most
    });
    worst.retain(|w| w.0 > 1.6);
    assert!(worst.is_empty(), "{worst:#?}");
}

/// Los pies de las que andan pisan: ni flotan ni se hunden, y nada más atraviesa
/// el suelo.
#[test]
fn feet_are_on_the_floor() {
    let mut bad: Vec<String> = Vec::new();
    for pet in all() {
        if !matches!(pet.rig, Rig::Beast(_) | Rig::Rex(_) | Rig::Crawler(_) | Rig::Cobra(_)) {
            continue;
        }
        let mut d = Doll::new(pet);
        let feet = |n: &str| n.starts_with("petPie") || n.starts_with("petDedos") || n.starts_with("petPataCana") || n == "petCuerpo" && matches!(pet.rig, Rig::Cobra(_));
        d.run(5.0, You::default());
        // La que va en tu hombro solo pisa cuando baja a embestir.
        let rides = pet.temper.nature == Nature::Rider;
        let mut seen = 0;
        // De cada postura, lo peor.
        let mut worst: Vec<(Act, f32, String)> = Vec::new();
        let mut note = |act: Act, off: f32, what: String| match worst.iter_mut().find(|w| w.0 == act) {
            Some(w) if w.1 >= off => {}
            Some(w) => *w = (act, off, what),
            None => worst.push((act, off, what)),
        };
        for i in 0..3600 {
            let t = i as f32 / 60.0;
            if rides && i % 420 == 0 {
                d.p.brain.play(Act::Star);
            } else if !rides && t < 30.0 && i % 120 == 0 {
                d.p.brain.play([Act::Stand, Act::Sit, Act::Lie, Act::Sleep, Act::Roar][(i / 120) % 5]);
            }
            let you = if rides || t < 30.0 { You::default() } else { You { speed: [2.2, 4.3, 5.6][(t as usize / 4) % 3], body: 20.0, ..Default::default() } };
            d.step(1.0 / 60.0, you);
            // Que haya terminado de cambiar de postura.
            if !d.grounded() || d.p.brain.jump >= 0.0 || d.p.brain.since < 0.7 || i % 3 > 0 {
                continue;
            }
            seen += 1;
            let at = d.bones(true);
            let floor = d.p.brain.ground() * PIXELS;
            let low = |v: Vec<V3>| v.iter().map(|p| p[1]).fold(f32::MAX, f32::min) - floor;
            // Las gotas caen y se pierden en el suelo.
            let (sole, all) = (low(d.corners(&at, feet)), low(d.corners(&at, |n| n.starts_with("pet") && !n.starts_with("petFuego") && n != "petGotas")));
            let act = d.p.brain.act;
            if !(-1.0..1.0).contains(&sole) {
                note(act, sole.abs(), format!("{} {act:?} {t:.2}: el pie más bajo a {sole:.2}", pet.id));
            }
            if all <= -1.6 {
                let mut which = String::new();
                for b in &d.model.bones {
                    let h = low(d.corners(&at, |n| n == b.name));
                    if h < -1.2 {
                        which += &format!(" {} {h:.1}", b.name);
                    }
                }
                note(act, -all, format!("{} {act:?} {t:.2}: algo a {all:.2}:{which}", pet.id));
            }
        }
        bad.extend(worst.into_iter().map(|w| w.2));
        assert!(seen > if rides { 40 } else { 200 }, "{} apenas pisa: {seen}", pet.id);
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Las colas, la tela, la cadena y los bigotes se ven donde la cuerda dice.
#[test]
fn ropes_match_the_bones() {
    for pet in all() {
        let (b, name, n) = match pet.rig {
            Rig::Reaper(b) => (b, "petFalda", LINKS / 2),
            Rig::Bird(b) => (b, "petCadena", WHISKERS),
            Rig::Beast(b) | Rig::Rex(b) | Rig::Wyvern(b) | Rig::Cobra(b) | Rig::Crawler(b) | Rig::Caped(b) if b.link > 0.0 => (b, "petCola", LINKS),
            _ => continue,
        };
        let mut d = Doll::new(pet);
        d.run(3.0, You::default());
        for i in 0..2700 {
            d.step(1.0 / 90.0, day(i as f32 / 90.0));
            let hidden = match pet.rig {
                Rig::Reaper(_) => d.p.shown[REAR_P] < 0.995,
                Rig::Crawler(_) => d.p.shown[STAR + 2] > 0.0,
                // Al mirar la hora la cadena se encoge.
                Rig::Bird(_) => d.p.shown[REEL] < 0.999,
                _ => false,
            };
            if i % 10 > 0 || hidden {
                continue;
            }
            let at = d.bones(false);
            let home = d.p.home(b.size);
            for j in 0..n {
                let (k, long) = if j + 1 < n { (d.index(&format!("{name}{}", j + 1)).unwrap(), 0.0) } else { (d.index(&format!("{name}{j}")).unwrap(), b.link) };
                let pivot = d.model.bones[k].pivot;
                let end = if long == 0.0 { pivot } else if name == "petCola" { [pivot[0], pivot[1], pivot[2] + long] } else { [pivot[0], pivot[1] - long, pivot[2]] };
                // La raíz agranda; aquí se mide sin ella.
                let seen = within(at[k], end).map(|v| v / root_scale(pet));
                let there = home.local(minus(d.p.rope.at[j], home.o));
                let off = super::size(minus(seen, there));
                assert!(off < 0.25, "{} {name}{j} {:?}: {off} {seen:?} {there:?}", pet.id, d.p.brain.act);
            }
        }
    }
}
fn root_scale(pet: &Pet) -> f32 {
    match pet.rig {
        Rig::Beast(b) | Rig::Rex(b) | Rig::Wyvern(b) | Rig::Cobra(b) | Rig::Bird(b) | Rig::Spirit(b) | Rig::Reaper(b) | Rig::Crawler(b) | Rig::Caped(b) => b.size,
        Rig::Serpent(b) => b.size,
    }
}

/// El cuerpo largo pasa por donde pasó la cabeza.
#[test]
fn a_long_body_follows_its_head() {
    for pet in all() {
        let Rig::Serpent(b) = pet.rig else { continue };
        let mut d = Doll::new(pet);
        d.run(4.0, You::default());
        for i in 0..2700 {
            let you = day(i as f32 / 90.0);
            d.step(1.0 / 90.0, you);
            if i % 10 > 0 {
                continue;
            }
            let at = d.bones(true);
            let world = Frame::facing([0.0; 3], d.body);
            for j in 0..PIECES {
                let k = d.index(&format!("petTrozo{j}")).unwrap();
                let p = world.at(within(at[k], d.model.bones[k].pivot)).map(|v| v / PIXELS);
                let off = super::size(minus(p, d.p.trail[j]));
                assert!(off < 0.12, "{} trozo {j}: {off} {p:?} {:?}", pet.id, d.p.trail[j]);
            }
            let gap = super::size(minus(d.p.trail[0], d.p.trail[1])) * PIXELS / b.size;
            assert!((gap - b.piece).abs() < 0.4, "{gap}");
        }
    }
}

/// La punta de cada pata de la araña está donde pisa.
#[test]
fn eight_legs_end_where_they_step() {
    for pet in all() {
        let Rig::Crawler(b) = pet.rig else { continue };
        let mut d = Doll::new(pet);
        d.run(4.0, You::default());
        let mut most = (0.0f32, String::new());
        for i in 0..2700 {
            d.step(1.0 / 90.0, day(i as f32 / 90.0));
            let m = &d.p.brain;
            if i % 10 > 0 || !d.grounded() || m.since < 0.8 || matches!(m.act, Act::Roar | Act::Fire | Act::Flutter | Act::Cheer | Act::Peck | Act::Sniff | Act::Dig) {
                continue;
            }
            let at = d.bones(false);
            let home = d.p.home(b.size);
            for j in 0..8 {
                let k = d.index(&format!("petPataCana{j}")).unwrap();
                let (p, side) = (d.model.bones[k].pivot, if j % 2 == 0 { 1.0 } else { -1.0 });
                let tip = within(at[k], [p[0] + b.fore[1] * side, p[1], p[2]]).map(|v| v / b.size);
                let there = home.local(minus(d.p.crawl.at[j], home.o));
                let off = super::size(minus(tip, there));
                if off * b.size > most.0 {
                    most = (off * b.size, format!("pata {j} {:?} {:.2}: {tip:?} {there:?}", d.p.brain.act, i as f32 / 90.0));
                }
            }
        }
        println!("{} {most:?}", pet.id);
        assert!(most.0 < 0.78, "{} {most:?}", pet.id);
    }
}

/// Un rato largo con cada una: se queda cerca y nunca se pierde.
#[test]
fn they_never_lose_you() {
    for pet in all() {
        let mut d = Doll::new(pet);
        let mut acts = std::collections::HashSet::new();
        for i in 0..90 * 150 {
            d.step(1.0 / 90.0, day(i as f32 / 90.0));
            acts.insert(d.p.brain.act);
            let far = super::size(d.p.brain.at);
            assert!(far < 9.0, "{} {:?} a {far}", pet.id, d.p.brain.act);
        }
        let least = if matches!(pet.temper.nature, Nature::Swimmer) { 2 } else { 4 };
        assert!(acts.len() >= least, "{} solo hace {acts:?}", pet.id);
    }
}

/// Los puntos de una mascota, en los ejes de tu cuerpo: x a los lados, y hacia
/// arriba y z hacia atrás, en los píxeles de tu modelo.
fn cloud(d: &mut Doll, gap: f32, mut each: impl FnMut(&str, V3)) {
    let at = d.bones(true);
    let scale = root_scale(d.pet);
    for (b, place) in d.model.bones.iter().zip(&at).filter(|(b, _)| b.name.starts_with("pet") && !b.name.starts_with("petFuego") && !b.name.starts_with("petHumo") && !b.name.starts_with("petAro") && b.name != "petGotas") {
        // Lo que está encogido del todo no se ve.
        let o = place.at([0.0; 3]);
        if (0..3).any(|k| super::size(minus(place.at(std::array::from_fn(|n| f32::from(n == k))), o)) < 0.06) {
            continue;
        }
        for c in &b.cubes {
            let own = if c.rotation == [0.0; 3] { *place } else { place.then(Place::around([-c.pivot[0], c.pivot[1], c.pivot[2]], Place::turned(c.rotation))) };
            let n: [usize; 3] = std::array::from_fn(|k| ((c.size[k] * scale / gap).ceil() as usize).clamp(1, 40));
            for i in 0..=n[0] {
                for j in 0..=n[1] {
                    for k in 0..=n[2] {
                        // Solo la cáscara.
                        if i % n[0] > 0 && j % n[1] > 0 && k % n[2] > 0 {
                            continue;
                        }
                        let p = [c.origin[0] + c.size[0] * i as f32 / n[0] as f32, c.origin[1] + c.size[1] * j as f32 / n[1] as f32, c.origin[2] + c.size[2] * k as f32 / n[2] as f32];
                        each(&b.name, own.at([-p[0], p[1], p[2]]));
                    }
                }
            }
        }
    }
}
/// Dentro de ti: cabeza, tronco, brazos o piernas, sin contar lo que solo roza.
fn within_you([x, y, z]: V3) -> bool {
    let (x, z) = (x.abs(), z.abs());
    (x < 3.4 && z < 3.4 && y > 24.6 && y < 31.4) || (x < 3.4 && z < 1.4 && y > 1.0 && y < 24.0) || ((4.6..7.4).contains(&x) && z < 1.4 && y > 12.6 && y < 23.4)
}

/// Ni posada, ni haciendo lo suyo, ni a tu lado te atraviesa.
#[test]
fn none_goes_through_you() {
    let mut bad = Vec::new();
    for pet in all() {
        let mut d = Doll::new(pet);
        d.run(4.0, You::default());
        // Posada, con su animación propia, y todo lo demás.
        let (mut seen, mut hit, mut what) = ([0.0f32; 3], [0.0f32; 3], [const { String::new() }; 3]);
        let mut often: [std::collections::HashMap<String, (u32, V3, f32, Act)>; 3] = Default::default();
        for i in 0..30 * 90 {
            let t = i as f32 / 30.0;
            if t < 45.0 && i % 450 == 200 && !d.p.brain.perched {
                d.p.brain.play(Act::Star);
            }
            d.step(1.0 / 30.0, if t < 45.0 { You { body: 20.0, ..Default::default() } } else { day(t - 45.0) });
            if i % 6 > 0 {
                continue;
            }
            let k = if d.p.brain.perched { 0 } else if d.p.brain.act == Act::Star { 1 } else { 2 };
            let (mut n, mut who) = (0, Vec::<(String, V3)>::new());
            let low = d.p.brain.crouch.x.clamp(0.0, 1.0) * 0.26 * PIXELS;
            cloud(&mut d, 1.6, |bone, p| {
                // Agachado, el tronco y la cabeza bajan.
                if within_you([p[0], p[1] + low * (p[1] / 12.0).clamp(0.0, 1.0), p[2]]) {
                    n += 1;
                    if !who.iter().any(|w| w.0 == bone) {
                        who.push((bone.to_string(), p));
                    }
                }
            });
            seen[k] += 1.0;
            if n > 2 {
                hit[k] += 1.0;
                for (bone, p) in who {
                    let n = often[k].get(&bone).map_or(0, |o| o.0);
                    often[k].insert(bone, (n + 1, p, t, d.p.brain.act));
                }
            }
        }
        // De cada caso, los huesos que más se meten: cuántas veces, dónde y cuándo.
        for (k, w) in what.iter_mut().enumerate() {
            let mut list: Vec<_> = often[k].iter().collect();
            list.sort_by(|a, b| b.1.0.cmp(&a.1.0).then(a.0.cmp(b.0)));
            *w = list.iter().take(7).map(|(b, (n, p, t, act))| format!("{b}×{n} ({:.0} {:.0} {:.0}) {act:?} {t:.1}", p[0], p[1], p[2])).collect::<Vec<_>>().join(", ");
        }
        // Una vez suelta, al posarse, no cuenta.
        let part: [f32; 3] = std::array::from_fn(|k| hit[k] / seen[k].max(36.0) * 100.0);
        println!("{} posada {:.1} % suya {:.1} % resto {:.1} % | {}", pet.id, part[0], part[1], part[2], what.join(" / "));
        if part[0] > 1.5 || part[1] > 4.0 || part[2] > 3.0 {
            bad.push(format!("{} {part:.1?} {what:?}", pet.id));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Lo que ocupa en la pantalla, de cien, y si toca el punto de mira. La cámara está ahí,
/// mirando hacia delante, y ve esos grados de arriba abajo.
fn covers(d: &mut Doll, eye: V3, tall: f32, mut near: impl FnMut(f32)) -> (f32, bool) {
    let mut cells = [false; 48 * 27];
    cloud(d, 1.2, |_, p| {
        let v = minus(p, eye);
        near(super::size(v) / PIXELS);
        let deep = -v[2];
        if deep > 0.5 {
            // Una pantalla de 16:9.
            let k = 13.5 / ((tall / 2.0).to_radians().tan() * deep);
            let (x, y) = (24.0 + v[0] * k, 13.5 - v[1] * k);
            if (0.0..48.0).contains(&x) && (0.0..27.0).contains(&y) {
                cells[y as usize * 48 + x as usize] = true;
            }
        }
    });
    let all = cells.iter().filter(|c| **c).count() as f32 / cells.len() as f32 * 100.0;
    // Con algo de aire alrededor.
    (all, [12, 13, 14].iter().any(|y| [23, 24].iter().any(|x| cells[y * 48 + x])))
}

/// Con tus ojos, andando, corriendo o quieto mirando a alguien, no te tapa nada: solo se ve
/// un momento si ya estaba delante. Si solo estás a lo tuyo, algo más.
#[test]
fn you_can_see_what_is_ahead_while_you_are_busy() {
    let bad = each(|_| true, |pet| [(Mood::Alert, 1.0), (Mood::Busy, 2.3)].map(|(mood, limit)| {
        let mut d = Doll::new(pet);
        // A lo suyo un buen rato, y de pronto hay alguien.
        let (mut most, mut spent) = (0.0f32, 0.0f32);
        for i in 0..30 * 72 {
            let t = i as f32 / 30.0;
            let (turn_of, part) = ((t / 12.0) as usize, t % 12.0);
            let body = 20.0 + 100.0 * turn_of as f32;
            let you = match part {
                0.0..6.0 => You { body, first: true, ..Default::default() },
                6.0..9.0 => You { body, first: true, mood: Some(mood), ..Default::default() },
                _ => You { body: body + 14.0 * (part - 9.0), first: true, speed: [4.3, 5.6][turn_of % 2], mood: Some(mood), ..Default::default() },
            };
            d.step(1.0 / 30.0, you);
            if i % 3 > 0 || part < 6.0 || d.p.brain.perched {
                continue;
            }
            let (all, middle) = covers(&mut d, [0.0, 1.62 * PIXELS, 0.0], 90.0, |_| {});
            spent = if all > 1.5 || middle { spent + 0.1 } else { 0.0 };
            most = most.max(spent);
        }
        println!("{} {mood:?}: delante {most:.1} s", pet.id);
        (most > limit).then(|| format!("{} {mood:?} {most:.1} s delante", pet.id))
    }));
    let bad: Vec<String> = bad.into_iter().flatten().flatten().collect();
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Y quieto tampoco: haga lo que haga, lo hace a tu lado. Si te giras y se queda delante sin
/// que la mires a ella, se quita enseguida.
#[test]
fn with_your_eyes_it_is_never_in_front() {
    let bad = each(|_| true, |pet| {
        let mut d = Doll::new(pet);
        let (mut most, mut spent, mut seen, mut n) = ((0.0f32, String::new()), 0.0f32, 0, 0);
        for i in 0..30 * 120 {
            let t = i as f32 / 30.0;
            // De golpe, hacia un lado o hacia el otro, sin apuntarle.
            let body = [20.0, 80.0, 30.0, 180.0, 0.0, -60.0][(t / 20.0) as usize % 6];
            d.step(1.0 / 30.0, You { body, first: true, ..Default::default() });
            if i % 3 > 0 {
                continue;
            }
            let (all, middle) = covers(&mut d, [0.0, 1.62 * PIXELS, 0.0], 90.0, |_| {});
            let on = all > 1.5 || middle;
            spent = if on { spent + 0.1 } else { 0.0 };
            if spent > most.0 {
                most = (spent, format!("{:?} a los {t:.1}, {all:.0} %", d.p.brain.act));
            }
            (seen, n) = (seen + i32::from(on), n + 1);
        }
        let part = seen as f32 * 100.0 / n as f32;
        println!("{}: delante {:.1} s seguidos ({}), {part:.0} % del rato", pet.id, most.0, most.1);
        (most.0 > 2.6 || part > 12.0).then(|| format!("{} {most:?} {part:.0} %", pet.id))
    });
    let bad: Vec<String> = bad.into_iter().flatten().collect();
    assert!(bad.is_empty(), "{bad:#?}");
}

/// En una voltereta gira todo a la vez: la cabeza, las patas, las alas y la capa van con el
/// cuerpo en vez de quedarse mirando al suelo.
#[test]
fn a_flip_turns_everything_together() {
    let bad = each(|p| does(p, Act::Loop), |pet| {
        let mut d = Doll::new(pet);
        d.run(5.0, You::default());
        d.p.brain.play(Act::Loop);
        let body = d.index("petCuerpo").unwrap();
        // Lo que cuelga de él; la cola va suelta, como una cuerda.
        let bones = &d.model.bones;
        let mut on = vec![false; bones.len()];
        on[body] = true;
        for i in 0..bones.len() {
            on[i] |= bones[..i].iter().zip(&on[..i]).any(|(b, on)| *on && b.name == bones[i].parent) && !["petCola", "petFuego", "petAro", "petHumo", "petDisco", "petGotas"].iter().any(|p| bones[i].name.starts_with(p));
        }
        // Hacia dónde apunta cada hueso, visto desde el cuerpo.
        let aims = |d: &mut Doll| -> Vec<V3> {
            let at = d.bones(false);
            let own = |p: V3| {
                let o = at[body].at([0.0; 3]);
                let axes: [V3; 3] = std::array::from_fn(|k| minus(at[body].at(std::array::from_fn(|n| f32::from(n == k))), o));
                std::array::from_fn(|k| (0..3).map(|n| p[n] * axes[k][n]).sum())
            };
            at.iter().map(|p| own(minus(p.at([0.0, 1.0, 0.0]), p.at([0.0; 3])))).collect()
        };
        let (mut first, mut most, mut spun) = (None, (0.0f32, String::new()), 0.0f32);
        for _ in 0..90 * 6 {
            d.step(1.0 / 90.0, You::default());
            let Some(f) = d.p.brain.flip() else { continue };
            spun = spun.max(f.turned);
            let now = aims(&mut d);
            let first = first.get_or_insert_with(|| now.clone());
            for (((bone, a), b), _) in d.model.bones.iter().zip(first).zip(&now).zip(&on).filter(|((_, b), on)| **on && super::size(**b) > 0.1) {
                let along = (0..3).map(|k| a[k] * b[k]).sum::<f32>() / (super::size(*a) * super::size(*b)).max(1e-6);
                let off = along.clamp(-1.0, 1.0).acos().to_degrees();
                if off > most.0 {
                    most = (off, format!("{} a los {:.0}°", bone.name, f.turned));
                }
            }
        }
        println!("{} gira {spun:.0}°; lo que más se separa del cuerpo, {:.0}°: {}", pet.id, most.0, most.1);
        (spun < 360.0 || most.0 > 150.0).then(|| format!("{} {spun:.0}° {most:?}", pet.id))
    });
    let bad: Vec<String> = bad.into_iter().flatten().collect();
    assert!(bad.is_empty(), "{bad:#?}");
}

/// En la vista de F5 no tapa la pantalla ni se mete en la cámara.
#[test]
fn it_does_not_get_in_the_way_of_the_camera() {
    let mut bad = Vec::new();
    for pet in all() {
        let mut d = Doll::new(pet);
        d.run(4.0, You::default());
        let (mut all, mut middle, mut near) = (Vec::new(), 0.0, f32::MAX);
        for i in 0..30 * 70 {
            let t = i as f32 / 30.0;
            if t < 40.0 && i % 450 == 200 && !d.p.brain.perched {
                d.p.brain.play(Act::Star);
            }
            d.step(1.0 / 30.0, if t < 40.0 { You { body: 20.0, ..Default::default() } } else { day(t - 40.0) });
            if i % 10 > 0 {
                continue;
            }
            // Cuatro bloques detrás de tus ojos.
            let (n, aim) = covers(&mut d, [0.0, 1.62 * PIXELS, 4.0 * PIXELS], 70.0, |far| near = near.min(far));
            middle += f32::from(aim);
            all.push(n);
        }
        let mean = all.iter().sum::<f32>() / all.len() as f32;
        middle *= 100.0 / all.len() as f32;
        all.sort_by(f32::total_cmp);
        let most = all[all.len() - 1];
        println!("{} tapa de media {mean:.1} %, casi nunca más de {:.1} %, lo más {most:.1} %; el centro {middle:.0} % del rato; lo más cerca de la cámara {near:.1} bloques", pet.id, all[all.len() * 95 / 100]);
        if mean > 9.0 || most > 30.0 || near < 0.9 {
            bad.push(format!("{} {mean:.1} {most:.1} {near:.2}", pet.id));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
