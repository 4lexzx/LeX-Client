//! Tu personaje con lo que lleves puesto, moviéndose: es lo que se ve en el
//! menú, en el launcher y en las láminas de prueba.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, PoisonError, Weak};

use crate::arms::Tool;
use crate::body;
use crate::catalog::{self, Built, Slot};
use crate::draw::{Canvas, Figure, Quad, Scene, Sprite, View};
use crate::model::{Face, Model, Moves, Picture, Rgba, Sheet, V3};
use crate::molang::{Names, Script, Values};
use crate::paint::{brush, rgb};
use crate::pets::brain::{self, Mood, Sight};
use crate::paint;
use crate::pets::rig::{COUNT, PIXELS, Puppet, X, Y, YAW, Z};
use crate::sparks::{art::ATLAS, show::Show};
use crate::{capes, motion};

/// Cómo se mueve en un momento: velocidad (bloques por segundo), subida y giro
/// (grados por segundo), y lo que hace.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Doing {
    pub speed: f32,
    pub up: f32,
    pub yaw: f32,
    pub sneak: bool,
    pub air: bool,
    pub swim: bool,
    /// Pegando.
    pub hit: bool,
}

/// Lo que lleva en la mano derecha y lo que hace con ello.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Hold {
    pub tool: Option<Tool>,
    /// Por dónde va el golpe, de 0 a 1.
    pub swing: f32,
    /// Lo tensado que tiene el arco, de 0 a 1, y los segundos desde que disparó.
    pub pull: f32,
    pub loose: f32,
}
impl Hold {
    /// Con esa herramienta y sin hacer nada.
    pub fn of(tool: Tool) -> Hold {
        Hold { tool: Some(tool), loose: 9.0, ..Hold::default() }
    }
    /// Tiene el arco levantado: también un momento después de disparar.
    fn aims(&self) -> bool {
        self.tool == Some(Tool::Bow) && (self.pull > 0.0 || self.loose < 0.35)
    }
    /// Enseñándola, cuando lleva `t` segundos: da un golpe cada poco; o tensa el arco como
    /// en Java, aguanta un momento y dispara.
    fn shown(tool: Tool, t: f32) -> Hold {
        let hold = Hold::of(tool);
        let t = t.rem_euclid(ROUND);
        if tool == Tool::Bow {
            let f = ((t - 0.5) / 1.0).clamp(0.0, 1.0);
            return if t < LANDS - FLIGHT { Hold { pull: (f * f + f * 2.0) / 3.0, ..hold } } else { Hold { loose: t - (LANDS - FLIGHT), ..hold } };
        }
        Hold { swing: ((t - LANDS + 0.12) / 0.3).clamp(0.0, 1.0) % 1.0, ..hold }
    }
}
/// Cada cuánto lo repite, en qué momento acierta y lo que tarda la flecha en llegar.
const ROUND: f32 = 3.0;
const LANDS: f32 = 2.1;
const FLIGHT: f32 = 0.16;
/// A cuántos bloques tiene a quien pega.
const TARGET: f32 = 1.75;

/// Lo que se le puede pedir en la vista previa.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Act {
    #[default]
    Still,
    Run,
    Jump,
    Sneak,
    Swim,
}

/// Un salto como los del juego: cuánto dura y con qué velocidad empieza.
const JUMP: f32 = 0.56;
const UP: f32 = 8.4;

impl Act {
    pub const ALL: [Act; 5] = [Act::Still, Act::Run, Act::Jump, Act::Sneak, Act::Swim];
    pub fn name(self) -> &'static str {
        match self {
            Act::Still => "Quieto",
            Act::Run => "Corriendo",
            Act::Jump => "Saltando",
            Act::Sneak => "Agachado",
            Act::Swim => "Nadando",
        }
    }
    /// Cómo está tras `t` segundos haciéndolo, y a cuántos bloques del suelo.
    pub fn at(self, t: f32) -> (Doing, f32) {
        let still = Doing::default();
        match self {
            Act::Still => (still, 0.0),
            Act::Run => (Doing { speed: 5.6, ..still }, 0.0),
            Act::Sneak => (Doing { sneak: true, ..still }, 0.0),
            Act::Swim => (Doing { speed: 4.0, swim: true, ..still }, 0.0),
            Act::Jump => {
                // Salta, cae y espera un poco antes de volver a saltar.
                let t = (t + 1.0) % 1.75 - 0.2;
                if (0.0..JUMP).contains(&t) {
                    let fall = 2.0 * UP / JUMP;
                    (Doing { up: UP - fall * t, air: true, ..still }, UP * t - fall * t * t / 2.0)
                } else {
                    (still, 0.0)
                }
            }
        }
    }
}

/// Una skin, si tiene los brazos finos y a qué altura tiene los ojos.
#[derive(Clone, PartialEq, Debug)]
pub struct Skin {
    pub picture: Picture,
    pub slim: bool,
    /// Lo que se apartan de donde los tiene casi todo el mundo: con menos de 0, más abajo.
    pub eyes: f32,
}

impl Skin {
    /// Los brazos finos dejan sin pintar la cuarta columna del brazo.
    pub fn new(picture: Picture) -> Skin {
        let k = (picture.w / 64).max(1);
        let slim = picture.h == picture.w && (20..32).all(|y| picture.at(54 * k, y * k)[3] == 0);
        let picture = whole(picture);
        let eyes = eyes(&picture);
        Skin { picture, slim, eyes }
    }
}
impl Default for Skin {
    /// Un maniquí gris, hasta que se sepa cuál es la tuya.
    fn default() -> Skin {
        let mut p = Picture::new(64, 64);
        for (i, c) in p.px.iter_mut().enumerate() {
            let (x, y) = (i % 64, i / 64);
            let base = y < 16 && x < 32 || (16..32).contains(&y) || y >= 48 && (16..48).contains(&x);
            if base {
                let v = 142 + (x * 7 + y * 13) as u8 % 9;
                *c = [v, v + 4, v + 12, 255];
            }
        }
        Skin { picture: p, slim: false, eyes: 0.0 }
    }
}
/// Lo diferentes que son dos colores, de 0 a 1.
fn apart(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|i| (a[i] - b[i]).abs()).fold(0.0, f32::max) / 255.0
}
/// La altura de los ojos de una skin respecto a la normal, que es la quinta fila de la cara.
/// Un ojo tiene un color que no es de piel ni de pelo, o blanco junto a algo oscuro; no se
/// parece al entrecejo ni a lo que tiene debajo, y hay uno a cada lado.
fn eyes(p: &Picture) -> f32 {
    let k = (p.w / 64).max(1);
    if p.h < 16 * k {
        return 0.0;
    }
    // Lo que se ve: la capa de fuera donde la hay.
    let at = |x: usize, y: usize| -> [f32; 3] {
        let get = |x: usize| p.at(x * k + k / 2, (8 + y) * k + k / 2);
        let c = Some(get(40 + x)).filter(|c| c[3] > 127).unwrap_or_else(|| get(8 + x));
        [c[0], c[1], c[2]].map(f32::from)
    };
    let one = |y: usize, columns: [usize; 2]| -> f32 {
        let (l, r) = (at(3, y), at(4, y));
        let brow = [0, 1, 2].map(|i| (l[i] + r[i]) / 2.0);
        let two = columns.map(|x| at(x, y));
        let mut best = 0.0f32;
        for (x, c) in columns.into_iter().zip(two) {
            if apart(c, brow) < 0.14 || y < 7 && apart(c, at(x, y + 1)) < 0.1 {
                continue;
            }
            let (high, low) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
            let (much, [r, g, b]) = ((high - low) / 255.0, c);
            let hue = if high == low { 0.0 } else if high == r { (60.0 * (g - b) / (high - low)).rem_euclid(360.0) } else if high == g { 60.0 * (b - r) / (high - low) + 120.0 } else { 60.0 * (r - g) / (high - low) + 240.0 };
            best = best.max(if (70.0..325.0).contains(&hue) && much > 0.16 { 1.2 + much } else if much > 0.55 && !(15.0..325.0).contains(&hue) { 1.2 } else { 0.5 });
        }
        let light = two.map(|c| c[0] + c[1] + c[2]);
        let white = two.iter().any(|c| c.iter().all(|v| *v > 195.0));
        if white && (light[0] - light[1]).abs() > 230.0 { best.max(1.5) } else { best }
    };
    let rows: Vec<f32> = (2..8).map(|y| { let (a, b) = (one(y, [1, 2]), one(y, [6, 5])); if a.min(b) > 0.0 { a + b } else { 0.0 } }).collect();
    let best = rows.iter().copied().fold(0.0, f32::max);
    let Some(top) = rows.iter().rposition(|r| *r == best).filter(|_| best >= 1.0) else { return 0.0 };
    // Unos ojos de dos filas de alto se miran por el medio.
    let good = |r: &f32| *r >= best * 0.75;
    let up = rows[..top].iter().rev().take_while(|r| good(r)).count() as f32;
    let down = rows[top + 1..].iter().take_while(|r| good(r)).count() as f32;
    (2.0 - top as f32 + (up - down) / 2.0).clamp(-2.0, 1.0)
}
/// Las skins antiguas solo traen un brazo y una pierna: se copian al otro lado.
fn whole(p: Picture) -> Picture {
    if p.h * 2 != p.w {
        return p;
    }
    let k = p.w / 64;
    let mut out = Picture::new(p.w, p.w);
    out.px[..p.px.len()].copy_from_slice(&p.px);
    for (from, to) in [([0, 16], [16, 48]), ([40, 16], [32, 48])] {
        for y in 0..16 * k {
            for x in 0..16 * k {
                out.px[(to[1] * k + y) * p.w + to[0] * k + x] = p.at(from[0] * k + x, from[1] * k + y);
            }
        }
    }
    out
}

/// Algo puesto.
struct Worn {
    built: Arc<Built>,
    figure: Figure,
    before: Vec<Script>,
}

/// Tu mascota, a tu lado.
struct Friend {
    puppet: Puppet,
    /// Dónde va cada valor de su postura.
    places: Vec<usize>,
    /// Siempre en el centro, como en su tarjeta.
    alone: bool,
    /// Desde cuánto de cerca se la empezó a mirar en su tarjeta.
    near: Option<f32>,
}

/// Puntos de una imagen, en píxeles desde su centro.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Marks {
    /// El suelo entre los pies.
    pub feet: [f32; 2],
    /// Lo más alto de la cabeza.
    pub head: [f32; 2],
    /// Cuánto sube por encima lo que lleve en ella, en unidades del modelo.
    pub hat: f32,
    /// El suelo bajo la mascota, y a qué altura está ella.
    pub friend: Option<([f32; 2], f32)>,
    /// Lo más lejos del centro, hacia los lados, en unidades del modelo.
    pub wide: f32,
}

pub struct Stage {
    names: Names,
    values: Values,
    script: Vec<Script>,
    body: (Model, Sheet, Figure),
    worn: Vec<(Slot, Worn)>,
    friend: Option<Friend>,
    /// Estelas, golpes, bajas y muerte.
    shows: Vec<(Slot, Show)>,
    /// El cuerpo cuando le pegan.
    red: Picture,
    now: Doing,
    time: f32,
    moved: f32,
    /// Cuánto corre, se agacha y nada: de una cosa a otra se pasa con suavidad.
    go: f32,
    lean: f32,
    lie: f32,
    height: f32,
    /// Hacia dónde mira el cuerpo, y el punto medio entre los dos.
    facing: f32,
    middle: V3,
    /// Luz de más, de 0 (como en el juego) a 1 (sin sombras).
    pub light: f32,
    /// Hacia dónde mira la cabeza, en grados: abajo y a un lado.
    pub look: [f32; 2],
    /// De los golpes, las bajas y la muerte, cuál se está enseñando: los demás
    /// esperan, para que el personaje no se muera solo mientras miras otra cosa.
    pub focus: Option<Slot>,
    /// Hacia dónde mira la cabeza: cabeceo y giro.
    pub nod: [f32; 2],
    /// Por dónde va de una respiración, de 0 a 1, en vez de seguir el reloj.
    breath: Option<f32>,
    pub hold: Hold,
    /// Los segundos que lleva usando lo que tiene en la mano, mientras se mira.
    busy: Option<f32>,
    /// Lo que salta donde pega cada arma.
    blows: Vec<(Slot, Show)>,
    canvas: Canvas,
    quads: Vec<Quad>,
    sprites: Vec<Sprite>,
    /// Las caras de luz de lo que lleva.
    lit: Vec<Sprite>,
}

/// Si los brazos son de los finos: lo que se lleva en ellos se estrecha.
const SLIM: &str = "variable.lex_slim";
/// La altura de tus ojos: lo que va en ellos se pone donde estén.
const SIGHT: &str = "variable.lex_ey";
/// Lo que se espera antes de que pase algo, y lo que se deja después, para
/// volver a verlo.
const BEFORE: f32 = 0.55;
const AFTER: f32 = 0.35;

impl Stage {
    pub fn new(skin: &Skin) -> Stage {
        let (mut names, mut values) = (Names::default(), Values::default());
        for line in motion::start().iter().chain(&capes::start()).chain(&Slot::ALL.into_iter().flat_map(catalog::start).collect::<Vec<_>>()) {
            if let Ok(s) = Script::new(line, &mut names) {
                s.run(&mut values);
            }
        }
        let script = motion::each_frame().iter().chain(&capes::physics()).filter_map(|l| Script::new(l, &mut names).ok()).collect();
        let body = Stage::person(skin);
        let red = red(&body.1);
        values.set(names.place(SLIM), f32::from(skin.slim));
        values.set(names.place(SIGHT), skin.eyes);
        Stage { names, values, script, body, worn: Vec::new(), friend: None, shows: Vec::new(), red, now: Doing::default(), time: 0.0, moved: 0.0, go: 0.0, lean: 0.0, lie: 0.0, height: 0.0, facing: 0.0, middle: [0.0; 3], light: 0.2, look: [0.0; 2], focus: None, nod: [0.0; 2], breath: None, hold: Hold::default(), busy: None, blows: Vec::new(), canvas: Canvas::default(), quads: Vec::new(), sprites: Vec::new(), lit: Vec::new() }
    }
    fn person(skin: &Skin) -> (Model, Sheet, Figure) {
        let (model, sheet) = body::player(&skin.picture, skin.slim);
        let figure = Figure::new(&model, &sheet, Moves::default());
        (model, sheet, figure)
    }
    pub fn dress(&mut self, skin: &Skin) {
        self.body = Stage::person(skin);
        self.red = red(&self.body.1);
        self.set(SLIM, f32::from(skin.slim));
        self.set(SIGHT, skin.eyes);
    }
    /// Sin personaje: solo lo que lleva.
    pub fn nobody(&mut self) {
        let model = Model::new();
        let sheet = model.paint(1.0, 1);
        let figure = Figure::new(&model, &sheet, Moves::default());
        self.body = (model, sheet, figure);
    }
    /// Del personaje, solo esas partes: un busto donde probarse las cosas.
    fn bust(&mut self, parts: &[&str]) {
        for b in self.body.0.bones.iter_mut().filter(|b| !parts.contains(&b.parent.as_str())) {
            b.cubes.clear();
        }
        self.body.2 = Figure::new(&self.body.0, &self.body.1, Moves::default());
    }

    /// Un suelo a cuadros que pasa por debajo al andar: así se ve si algo pisa
    /// bien, si flota o si se hunde.
    pub fn floor(&mut self) {
        let mut model = Model::new();
        let bone = model.bone("lexSuelo", "", [0.0; 3]).moves("", "", "math.mod(query.modified_distance_moved * 17.067, 32)");
        for i in 0..64 {
            let (x, z) = (i % 8, i / 8);
            let tile = brush(move |_| rgb(if (x + z) % 2 == 0 { 0x6E8A63 } else { 0x7D9B70 }));
            bone.cube([x as f32 * 16.0 - 64.0, -0.1, z as f32 * 16.0 - 64.0], [16.0, 0.1, 16.0], &tile).only(&[Face::Up]);
        }
        let sheet = model.paint(0.25, 1);
        let figure = Figure::new(&model, &sheet, Moves::new(&model, &mut self.names).unwrap_or_default());
        self.worn.push((Slot::Cape, Worn { built: Arc::new(Built::new(model, sheet, 0.0)), figure, before: Vec::new() }));
    }

    pub fn set(&mut self, name: &str, value: f32) {
        self.values.set(self.names.place(name), value);
    }
    pub fn get(&mut self, name: &str) -> f32 {
        self.values.get(self.names.place(name)).unwrap_or(0.0)
    }

    /// Se pone algo en una ranura, o se lo quita.
    pub fn wear(&mut self, slot: Slot, item: Option<usize>) {
        self.put(slot, item.and_then(|i| catalog::of(slot).get(i)).map(|i| Arc::new(i.build())));
    }
    pub fn put(&mut self, slot: Slot, built: Option<Arc<Built>>) {
        self.worn.retain(|w| w.0 != slot);
        if slot == Slot::Pet {
            self.friend = built.as_ref().and_then(|b| b.pet).map(|p| Friend { puppet: Puppet::new(p.temper, p.rig, 77), places: (0..COUNT).map(|i| self.names.place(&format!("variable.lex_q{i}"))).collect(), alone: false, near: None });
        }
        self.shows.retain(|s| s.0 != slot);
        if slot.tool().is_some() {
            self.blows.retain(|s| s.0 != slot);
            self.blows.extend(built.as_ref().and_then(|b| b.hit).map(|s| (slot, Show::new(s))));
            // Con otra en la mano, vuelve a empezar.
            self.busy = self.busy.map(|_| 0.0);
        }
        let spark = built.as_ref().and_then(|b| b.model.sparks);
        if let Some(spark) = spark {
            let mut show = Show::new(spark);
            show.again(BEFORE);
            self.shows.push((slot, show));
        }
        // Las partículas no llevan modelo, salvo las que además dejan una cinta de luz.
        if let Some(built) = built.filter(|b| spark.is_none() || !b.lights.is_empty()) {
            let before = catalog::each_frame(slot).iter().chain(&built.model.before).filter_map(|l| Script::new(l, &mut self.names).ok()).collect();
            let figure = Figure::new(&built.model, &built.sheet, Moves::new(&built.model, &mut self.names).unwrap_or_default());
            self.worn.push((slot, Worn { built, figure, before }));
            self.worn.sort_by_key(|w| w.0.index());
        }
        // Unas cosas miran si hay otras; y lo recién puesto enseña pronto lo suyo.
        for s in Slot::ALL {
            let on = self.worn.iter().any(|w| w.0 == s);
            self.set(&format!("variable.lex_i{}", s.index()), f32::from(on));
        }
        if slot == Slot::Wings {
            self.set("variable.lex_st", -1.2);
        }
    }

    /// Mientras se mira un arma, la usa: pega, o tensa y dispara, y donde acierta salta lo
    /// suyo.
    fn wield(&mut self, dt: f32) {
        let Some(tool) = self.focus.and_then(Slot::tool).filter(|t| self.worn.iter().any(|w| w.0 == Slot::Arm(*t))) else {
            if self.busy.take().is_some() {
                self.hold = Hold::default();
            }
            return;
        };
        let from = if self.hold.tool == Some(tool) { self.busy.unwrap_or(0.0) } else { 0.0 };
        let now = from + dt;
        (self.busy, self.hold) = (Some(now), Hold::shown(tool, now));
        for (slot, s) in &mut self.blows {
            if *slot != Slot::Arm(tool) || from == 0.0 {
                // Que no quede a medias al cambiar.
                s.again(1e6);
            } else if ((from - LANDS) / ROUND).floor() < ((now - LANDS) / ROUND).floor() {
                s.again(0.0);
            }
            s.once(dt);
        }
    }
    /// Los carteles de lo que pasa: lo del personaje, lo de donde pega y la luz de lo que lleva.
    fn signs(&mut self, view: View) {
        self.sprites.clear();
        for (_, s) in &mut self.shows {
            s.sprites(view, &mut self.sprites);
        }
        let own = self.sprites.len();
        for (_, s) in &mut self.blows {
            s.sprites(view, &mut self.sprites);
        }
        for p in self.sprites[own..].iter_mut().flat_map(|s| &mut s.corners) {
            p[2] -= TARGET * PIXELS;
        }
        self.sprites.append(&mut self.lit);
    }

    /// Un paso de `dt` segundos.
    pub fn step(&mut self, dt: f32, d: Doing, height: f32) {
        (self.now, self.height) = (d, height);
        self.time += dt;
        self.wield(dt);
        self.moved += d.speed * dt;
        let near = |x: &mut f32, to: f32, speed: f32| *x += (to - *x) * (dt * speed).min(1.0);
        near(&mut self.go, if d.swim { 0.0 } else { (d.speed / 5.6).min(1.2) }, 9.0);
        near(&mut self.lean, f32::from(d.sneak), 14.0);
        near(&mut self.lie, f32::from(d.swim), 7.0);
        for (n, v) in [
            ("query.delta_time", dt),
            ("query.life_time", self.time),
            // Un día del juego dura veinte minutos.
            ("query.time_of_day", (0.42 + self.time / 1200.0).fract()),
            ("query.ground_speed", d.speed),
            ("query.vertical_speed", d.up),
            ("query.yaw_speed", d.yaw),
            ("query.is_sneaking", f32::from(d.sneak)),
            ("query.is_on_ground", f32::from(!d.air && !d.swim)),
            ("query.modified_distance_moved", self.moved),
            ("query.is_swimming", f32::from(d.swim)),
            ("query.is_crawling", 0.0),
            ("query.is_sleeping", 0.0),
            ("query.is_riding", 0.0),
            ("query.target_x_rotation", self.look[0] + self.nod[0]),
            ("query.target_y_rotation", self.look[1] + self.nod[1]),
            ("query.body_y_rotation", 0.0),
            ("variable.lex_hu", 0.0),
            // Lo que el juego balancea los brazos al andar.
            ("variable.tcos0", -(self.moved * 38.17_f32.to_radians()).cos() * self.go * 62.0 * (1.0 - self.lie)),
            ("variable.attack_time", if self.hold.swing > 0.0 { self.hold.swing } else if d.hit { (self.time * 2.5).fract() } else { 0.0 }),
            ("variable.lex_swing", self.hold.swing),
            ("variable.lex_pull", self.hold.pull),
            ("variable.lex_loose", self.hold.loose),
            ("variable.lex_aim", f32::from(u8::from(self.hold.aims()))),
        ] {
            self.values.set(self.names.place(n), v);
        }
        for s in self.script.iter().chain(self.worn.iter().flat_map(|w| &w.1.before)) {
            s.run(&mut self.values);
        }
        self.facing += d.yaw * dt;
        let (sin, cos) = self.facing.to_radians().sin_cos();
        let mut middle = [0.0; 3];
        if let Some(f) = &mut self.friend {
            f.puppet.step(&Sight { dt, step: [-sin * d.speed * dt, 0.0, cos * d.speed * dt], body: self.facing, ground: !d.air && !d.swim, sneak: d.sneak, mood: if d == Doing::default() { Mood::Free } else { Mood::Busy }, ..Default::default() });
            for (i, at) in f.places.iter().enumerate() {
                let still = f.alone && matches!(i, X | Y | Z | YAW);
                self.values.set(*at, if still { 0.0 } else { f.puppet.shown[i] });
            }
            // Eligiendo otra cosa se te ve a ti; con ella, a los dos.
            if self.focus.is_none_or(|s| s == Slot::Pet) {
                middle = [f.puppet.shown[X] * 0.5, 0.0, f.puppet.shown[Z] * 0.35];
            }
        }
        if self.busy.is_some() {
            // Se ve también dónde pega.
            middle = [0.0, 0.0, TARGET * PIXELS * -0.42];
        }
        for (m, to) in self.middle.iter_mut().zip(middle) {
            near(m, to, 2.2);
        }
        for (slot, s) in &mut self.shows {
            if s.spark.lasts <= 0.0 {
                s.walk(dt, d, height);
            } else if Some(*slot) != self.focus {
                s.again(BEFORE);
            } else {
                s.once(dt);
                if s.clock > s.spark.lasts + AFTER {
                    s.again(BEFORE);
                }
            }
        }
    }
    /// Los segundos que hace de lo que le ha pasado, y si es mortal.
    fn fate(&self) -> Option<(f32, bool)> {
        self.shows.iter().filter(|s| s.1.spark.lasts > 0.0 && s.1.clock > 0.0).map(|s| (s.1.clock, s.0 != Slot::Hit)).next()
    }
    /// Lo que está haciendo tu mascota, si tienes.
    pub fn friend(&mut self) -> Option<&mut Puppet> {
        self.friend.as_mut().map(|f| &mut f.puppet)
    }
    /// Muchos pasos seguidos, sin dibujar.
    pub fn run(&mut self, seconds: f32, d: Doing) {
        for _ in 0..(seconds * 60.0).round() as usize {
            self.step(1.0 / 60.0, d, 0.0);
        }
    }

    /// Cuánto gira y se desplaza cada parte del cuerpo.
    fn pose(&self) -> impl Fn(&str) -> [V3; 2] + use<> {
        let (go, lean, lie, nod) = (self.go, self.lean, self.lie, self.nod);
        let swing = (self.moved * 38.17_f32.to_radians()).cos() * go * 62.0;
        // De pie los brazos respiran.
        let (calm, rock) = match self.breath.map(|t| (t * std::f32::consts::PI).cos()) {
            Some(c) => (1.6 - c * 1.6, c * -2.2),
            None => ((self.time * 1.8).sin() * 1.6 + 1.6, (self.time * 1.34).sin() * 2.2),
        };
        // Nadando a crol: cada brazo da la vuelta entera, uno tras otro.
        let stroke = (self.moved * 95.0) % 360.0;
        let kick = (self.moved * 5.5).sin() * 24.0;
        let up = self.height * 16.0;
        // Al morir cae de lado, como en el juego; con un golpe da un respingo.
        let (fall, jolt) = match self.fate() {
            Some((t, true)) => ((t * 2.6).clamp(0.0, 1.0).sqrt() * 90.0, 0.0),
            Some((t, false)) => (0.0, (t / 0.3).clamp(0.0, 1.0)),
            None => (0.0, 0.0),
        };
        let jolt = (jolt * std::f32::consts::PI).sin();
        let look = self.look.map(|v| v * (1.0 - lie));
        // Con algo en la mano el brazo va medio levantado y se mece la mitad; y pega, o tensa
        // el arco, como en el juego.
        let Hold { tool, swing: t, .. } = self.hold;
        let (half, lift) = if tool.is_some() { (0.5, 18.0 * (1.0 - lie)) } else { (1.0, 0.0) };
        let snap = ((1.0 - (1.0 - t).powi(4)) * std::f32::consts::PI).sin();
        let blow = snap * 1.2 + (t * std::f32::consts::PI).sin();
        let twist = (t.sqrt() * std::f32::consts::TAU).sin() * 5.0;
        let aims = self.hold.aims();
        move |bone| match bone {
            "rightArm" if aims => [[-90.0 + look[0], -5.0 + look[1], 0.0], [0.0; 3]],
            "leftArm" if aims => [[-90.0 + look[0], 27.5 + look[1], 0.0], [0.0; 3]],
            // Agachado se inclina todo desde los pies y las piernas lo deshacen.
            "root" => [[lie * 90.0 + lean * 28.0 - jolt * 9.0, 0.0, fall], [0.0, up + lie * 3.0 + lean * 1.25 + jolt * 1.6, lie * 14.0 + lean * 9.0 + jolt * 1.5]],
            "body" => [[0.0, twist, 0.0], [0.0, lean * -2.0, 0.0]],
            "head" => [[lean * -28.0 - lie * 46.0 + look[0] + nod[0], look[1] + nod[1], 0.0], [0.0, -lean, 0.0]],
            "rightArm" => [[(swing * half + rock) * (1.0 - lie) - lift - blow * 30.0 - lean * 5.7 - stroke * lie, if t > 0.0 { snap * 90.0 - 30.0 } else { 0.0 }, calm], [0.0; 3]],
            "leftArm" => [[-(swing + rock) * (1.0 - lie) - blow * 10.0 - lean * 5.7 - (stroke + 180.0) % 360.0 * lie, 0.0, -calm], [0.0; 3]],
            "rightLeg" => [[-swing + kick * lie - lean * 28.0, 0.0, 0.0], [0.0; 3]],
            "leftLeg" => [[swing - kick * lie - lean * 28.0, 0.0, 0.0], [0.0; 3]],
            _ => [[0.0; 3]; 2],
        }
    }
    /// Todo lo que se ve ahora, y las texturas que usa cada cosa.
    fn build(&mut self) {
        let pose = self.pose();
        self.quads.clear();
        self.lit.clear();
        if self.fate().is_some_and(|f| f.1 && f.0 > GONE) {
            return;
        }
        self.body.2.pose(&self.values, &pose, [0, 0], &mut self.quads, &mut self.lit);
        // La primera hoja es la de las partículas; detrás, las de luz de cada cosa.
        let mut art = 1;
        for (i, (slot, w)) in self.worn.iter().enumerate() {
            // De las armas, solo se ve la que lleva en la mano.
            if slot.tool().is_none_or(|t| self.hold.tool == Some(t)) {
                w.figure.pose(&self.values, &pose, [i + 1, art], &mut self.quads, &mut self.lit);
            }
            art += w.built.lights.len();
        }
    }
    pub fn draw(&mut self, view: View, w: usize, h: usize, soft: usize) -> Picture {
        let mut out = Picture::new(w, h);
        self.draw_to(view, [w, h], soft, false, &mut out.px, |c| c);
        out
    }
    /// Lo mismo en `out`, que tiene un sitio por píxel. `over`: los colores salen ya
    /// multiplicados por lo que tapan. `make`: lo que se guarda de cada uno.
    pub fn draw_to<T: Copy + Send>(&mut self, view: View, size: [usize; 2], soft: usize, over: bool, out: &mut [T], make: impl Fn(Rgba) -> T + Sync) {
        self.look(view.yaw, view.pitch);
        self.build();
        self.signs(view);
        self.canvas.over = over;
        self.paint(view, size, soft, out, make);
    }
    /// Dónde está cada cartel de lo que se ha dibujado, y lo que se ve de él.
    pub fn shown(&self) -> impl Iterator<Item = ([V3; 4], f32)> + '_ {
        self.sprites.iter().map(|s| (s.corners, s.tint[3]))
    }
    /// Pasa ya: sin esperar.
    pub fn strike(&mut self) {
        for (_, s) in self.shows.iter_mut().filter(|s| s.1.spark.lasts > 0.0) {
            s.again(0.0);
        }
    }
    /// Desde dónde se mira: hay cosas que siempre te dan la cara.
    fn look(&mut self, yaw: f32, pitch: f32) {
        let yaw = (yaw + 900.0).rem_euclid(360.0) - 180.0;
        for (n, v) in [("variable.lex_mx", pitch), ("variable.lex_my", yaw)] {
            self.set(n, v);
        }
    }
    /// Como se ve jugando en tercera persona, con la cámara a cuatro bloques:
    /// de cerca, con toda su perspectiva. `front`: de frente.
    pub fn f5(&mut self, front: bool, w: usize, h: usize) -> Picture {
        const FAR: f32 = 160.0;
        // La cabeza, desde la que se mide todo (nadando, a ras de suelo).
        let eyes = [0.0, 27.6 - self.lean * 5.9 - self.lie * 20.8 + self.height * 16.0, self.lie * -19.0];
        let k = FAR / (4.0 * PIXELS);
        let yaw = if front { 0.0 } else { 180.0 };
        self.look(yaw, 0.0);
        self.build();
        self.signs(View { yaw, pitch: 0.0, center: [0.0; 3], zoom: 1.0 });
        for v in self.quads.iter_mut().flat_map(|q| q.at.as_flattened_mut()).chain(self.sprites.iter_mut().flat_map(|q| q.corners.as_flattened_mut())) {
            *v *= k;
        }
        // Se ven setenta grados de alto.
        let zoom = h as f32 / 2.0 / (35.0_f32.to_radians().tan() * FAR);
        let mut out = Picture::new(w, h);
        self.canvas.over = false;
        self.paint(View { yaw, pitch: 0.0, center: eyes.map(|v| v * k), zoom }, [w, h], 2, &mut out.px, |c| c);
        out
    }
    /// Dónde está cada esquina de todo lo que se ve.
    pub fn corners(&mut self) -> Vec<V3> {
        self.build();
        self.quads.iter().flat_map(Quad::corners).collect()
    }
    fn paint<T: Copy + Send>(&mut self, view: View, size: [usize; 2], soft: usize, out: &mut [T], make: impl Fn(Rgba) -> T + Sync) {
        let hurt = self.fate().is_some_and(|f| f.1 || f.0 < 0.34);
        let mut textures = vec![if hurt { &self.red } else { &self.body.1.frames[0] }];
        for (_, w) in &self.worn {
            let frames = &w.built.sheet.frames;
            textures.push(&frames[(self.time * w.built.fps) as usize % frames.len()]);
        }
        let sheets: Vec<&Picture> = std::iter::once(&ATLAS.picture).chain(self.worn.iter().flat_map(|w| &w.1.built.lights)).collect();
        self.canvas.light = self.light;
        self.canvas.render_to(&Scene { quads: &self.quads, textures: &textures, sprites: &self.sprites, sheets: &sheets, view, size, soft }, out, make);
    }
    /// Dónde quedan en la última imagen los pies, la coronilla y la mascota.
    pub fn marks(&self, view: View) -> Marks {
        let eye = view.eye();
        let at = |p: V3| {
            let e = eye(p);
            [e[0], e[1]]
        };
        let top = self.quads.iter().filter(|q| q.texture == 0).flat_map(Quad::corners).fold(f32::MIN, |m, p| m.max(p[1]));
        // Lo más alto del cuerpo, de pie, es la cabeza.
        let (mut sum, mut n) = ([0.0; 2], 0.0f32);
        for p in self.quads.iter().filter(|q| q.texture == 0).flat_map(Quad::corners).filter(|p| p[1] > top - 0.7) {
            (sum, n) = ([sum[0] + p[0], sum[1] + p[2]], n + 1.0);
        }
        let head = if n > 0.0 { [sum[0] / n, top, sum[1] / n] } else { [0.0, 32.0, 0.0] };
        let friend = self.worn.iter().position(|w| w.0 == Slot::Pet).and_then(|i| {
            let (low, high) = self.quads.iter().filter(|q| q.texture == i + 1).flat_map(Quad::corners).fold(([f32::MAX; 3], [f32::MIN; 3]), |(l, h), p| (std::array::from_fn(|i| l[i].min(p[i])), std::array::from_fn(|i| h[i].max(p[i]))));
            (low[0] <= high[0]).then(|| (at([(low[0] + high[0]) / 2.0, 0.0, (low[2] + high[2]) / 2.0]), low[1].max(0.0)))
        });
        let hat = self.over(head[1]);
        Marks { feet: at([0.0; 3]), head: at(head), hat, friend, wide: self.canvas.wide }
    }
    /// Cuánto sube lo que lleve en la cabeza por encima de `top`, sin contar las
    /// chispas y lo que salte por los aires.
    fn over(&self, top: f32) -> f32 {
        let Some(i) = self.worn.iter().position(|w| w.0 == Slot::Head) else { return 0.0 };
        let big = |q: &&Quad| (0..3).map(|k| q.at[k].iter().fold(f32::MIN, |m, v| m.max(*v)) - q.at[k].iter().fold(f32::MAX, |m, v| m.min(*v))).fold(0.0, f32::max) > 0.9;
        self.quads.iter().filter(|q| q.texture == i + 1).filter(big).flat_map(Quad::corners).map(|p| p[1] - top).filter(|h| *h < 15.0).fold(0.0, f32::max)
    }
    /// Sus caras y sus texturas, para dibujarlo de otra manera.
    #[cfg(test)]
    pub(crate) fn scene(&mut self) -> (Vec<Quad>, Vec<Picture>) {
        self.build();
        (self.quads.clone(), std::iter::once(&self.body.1).chain(self.worn.iter().map(|w| &w.1.built.sheet)).map(|s| s.frames[0].clone()).collect())
    }
    #[cfg(test)]
    pub(crate) fn hat(&mut self) -> f32 {
        self.build();
        self.over(self.quads.iter().filter(|q| q.texture == 0).flat_map(Quad::corners).fold(f32::MIN, |m, p| m.max(p[1])))
    }
    /// Dónde mirar para tener al personaje en el centro, con su mascota.
    pub fn center(&self) -> V3 {
        [self.middle[0], 17.0 - self.lie * 12.0 - self.lean, self.lie * -2.0 + self.middle[2]]
    }
}

/// Cuándo desaparece el que muere.
const GONE: f32 = 0.5;

/// El mismo cuerpo, en rojo.
fn red(sheet: &Sheet) -> Picture {
    let mut p = sheet.frames[0].clone();
    for c in p.px.iter_mut().filter(|c| c[3] > 0) {
        let a = c[3];
        *c = paint::mix(*c, paint::rgb(0xE02A20), 0.42);
        c[3] = a;
    }
    p
}

/// El retrato de un cosmético para su tarjeta: él solo, en su mejor postura. A
/// partir de ahí puede seguir moviéndose.
pub struct Portrait {
    stage: Stage,
    view: View,
    size: [usize; 2],
    doing: Doing,
    /// Puede salirse de la tarjeta: hacia el borde se va borrando.
    loose: bool,
}

/// Hacia dónde mira una mascota en su tarjeta: a quien la mira.
const EYES: [f32; 2] = [-20.0, 1.0];

impl Stage {
    /// Tu mascota, en su mejor momento: ya en su sitio y, si vuela, con las alas
    /// en alto.
    fn settle(&mut self, d: Doing) {
        use crate::pets::rig::WING;
        self.run(0.35, d);
        let mut before = 0.0;
        for _ in 0..110 {
            let wing = self.friend().filter(|f| f.shown[Y] > 6.0).map_or(0.0, |f| f.shown[WING]);
            if wing == 0.0 || (wing > 20.0 && wing < before) {
                break;
            }
            before = wing;
            self.run(1.0 / 60.0, d);
        }
    }
}

const DRAWN_BEHIND: [&str; 5] = ["torso-wolf", "torso-dragon", "torso-biker", "torso-varsity", "torso-cyber"];
impl Portrait {
    /// Si tu mascota se estira o se tumba, la cámara la sigue y le hace sitio.
    fn follow(&mut self, dt: f32) {
        let Some(f) = &mut self.stage.friend else { return };
        let near = *f.near.get_or_insert(self.view.zoom);
        let [w, h] = self.size.map(|v| v as f32);
        let fit = View::around(&self.stage.quads, self.view.yaw, self.view.pitch, w - h * 0.15, h * 0.85);
        // Tanto más deprisa cuanto más se le va: un aleteo no la marea.
        let lost = self.view.center.iter().zip(fit.center).map(|(c, to)| (to - c).abs()).fold(0.0, f32::max) * self.view.zoom / h;
        let k = (dt * (1.2 + lost * 14.0)).min(1.0);
        self.view.zoom += (fit.zoom.clamp(near * 0.72, near) - self.view.zoom) * k;
        for (c, to) in self.view.center.iter_mut().zip(fit.center) {
            *c += (to - *c) * k;
        }
    }
    /// `live`: con toda su animación; si no, basta un dibujo.
    pub fn new(slot: Slot, index: usize, live: bool, size: [usize; 2]) -> Option<Portrait> {
        let item = catalog::of(slot).get(index)?;
        if let Some(tool) = slot.tool() {
            return Some(Portrait::weapon(item.card(live), tool, live, size));
        }
        let built = Arc::new(if live { item.build() } else { item.still() });
        let (yaw, pitch, doing) = match slot {
            // Como una bandera con algo de aire.
            Slot::Cape => (202.0, 3.0, Doing { speed: 0.9, ..Default::default() }),
            Slot::Wings => (180.0, 4.0, Doing::default()),
            // Desde algo más arriba que ella.
            Slot::Pet => (-36.0, -11.0, Doing::default()),
            // Las bandanas, con las puntas al aire: colgando quedan detrás.
            Slot::Head if item.id.starts_with("head-band") => (-46.0, 8.0, Doing { speed: 4.4, ..Default::default() }),
            Slot::Head => (-33.0, 9.0, Doing::default()),
            Slot::Body => (207.0, 9.0, Doing::default()),
            // La que lleva el dibujo a la espalda, desde atrás.
            Slot::Torso if DRAWN_BEHIND.contains(&item.id) => (207.0, 9.0, Doing::default()),
            Slot::Torso => (-26.0, 9.0, Doing::default()),
            Slot::Hands => (28.0, 8.0, Doing::default()),
            Slot::Aura => (24.0, 9.0, Doing::default()),
            Slot::Trail => (58.0, 10.0, Doing { speed: 5.6, ..Default::default() }),
            Slot::Hit => (24.0, 8.0, Doing::default()),
            // Desde los ojos de quien lo hace.
            Slot::Kill | Slot::Death => (24.0, 18.0, Doing::default()),
            Slot::Arm(_) => unreachable!("las armas van sueltas"),
        };
        if let Some(spark) = built.model.sparks {
            let mut stage = Stage::new(&Skin::default());
            (stage.light, stage.focus) = (0.55, Some(slot));
            stage.put(slot, Some(built));
            let [wide, tall] = spark.room.map(|v| v * PIXELS);
            let zoom = (size[0] as f32 / wide).min(size[1] as f32 / tall) * 0.94;
            let mut center = [0.0, tall * 0.5 - 1.6, 0.0];
            if spark.lasts > 0.0 {
                stage.run(BEFORE + if live { 0.0 } else { spark.peak }, doing);
            } else {
                // Lo interesante queda detrás.
                stage.run(1.3, doing);
                center[2] = wide * 0.27;
            }
            return Some(Portrait { stage, view: View { yaw, pitch, center, zoom }, size, doing, loose: true });
        }
        let fresh = || {
            let mut s = Stage::new(&Skin::default());
            // Lo que llevas encima, sobre un maniquí: suelto no se entiende.
            match slot {
                Slot::Head => s.bust(&["head"]),
                Slot::Body => s.bust(&["head", "body", "rightArm", "leftArm"]),
                Slot::Torso | Slot::Hands => s.bust(&["body", "rightArm", "leftArm"]),
                _ => s.nobody(),
            }
            s.light = 0.55;
            if slot == Slot::Aura {
                // Un aura sola no se entiende: rodea a alguien.
                s.dress(&Skin::default());
            }
            s.put(slot, Some(built.clone()));
            s.set("variable.lex_st", -5.0);
            if let Some(f) = &mut s.friend {
                f.alone = true;
                // En su tarjeta no se va de paseo: lo suyo se ve en el jugador.
                f.puppet.brain.temper.star = brain::Star::None;
                f.puppet.brain.pose(EYES, 99.0);
            }
            s.run(1.0, doing);
            s
        };
        let mut stage = fresh();
        if slot == Slot::Pet {
            stage.settle(doing);
            // Mientras se mira, sigue a lo suyo.
            if let Some(f) = stage.friend().filter(|_| live) {
                f.brain.pose(EYES, 1.2);
            }
        }
        if slot == Slot::Wings {
            // En qué momento del aleteo se ven más abiertas.
            let (mut best, mut far) = (0.0, 0);
            for i in 0..36 {
                stage.run(0.05, doing);
                stage.build();
                let (low, high) = stage.quads.iter().flat_map(Quad::corners).fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p[0]), h.max(p[0])));
                if high - low > best {
                    (best, far) = (high - low, i + 1);
                }
            }
            stage = fresh();
            stage.run(0.05 * far as f32, doing);
        }
        stage.look(yaw, pitch);
        stage.build();
        let mut all = stage.quads.clone();
        if slot == Slot::Aura {
            // Da vueltas: cabe entera en todo momento, menos cuando hace lo suyo.
            stage.set("variable.lex_mt", -60.0);
            for _ in 0..16 {
                stage.run(0.25, doing);
                stage.build();
                all.extend_from_slice(&stage.quads);
            }
            stage = fresh();
        }
        let margin = size[1] as f32 * 0.075;
        let view = View::around(&all, yaw, pitch, size[0] as f32 - margin * 2.0, size[1] as f32 - margin * 2.0);
        Some(Portrait { stage, view, size, doing, loose: slot == Slot::Aura })
    }
    /// Un juego de armas entero, en una tarjeta.
    pub fn set(index: usize, live: bool, size: [usize; 2]) -> Option<Portrait> {
        Some(Portrait::weapon(catalog::emblem(index, live)?, Tool::Sword, live, size))
    }
    /// Un arma sola, como en el inventario pero un poco de lado: se ve lo que tiene de bulto.
    fn weapon(built: Built, tool: Tool, live: bool, size: [usize; 2]) -> Portrait {
        let slot = Slot::Arm(tool);
        let mut stage = Stage::new(&Skin::default());
        stage.nobody();
        stage.put(slot, Some(Arc::new(built)));
        (stage.light, stage.hold) = (0.5, Hold::of(tool));
        stage.run(0.1, Doing::default());
        let (yaw, pitch) = (-24.0, 5.0);
        stage.look(yaw, pitch);
        stage.build();
        let margin = size[1] as f32 * 0.075;
        let view = View::around(&stage.quads, yaw, pitch, size[0] as f32 - margin * 2.0, size[1] as f32 - margin * 2.0);
        if live && tool == Tool::Bow {
            // El arco se tensa y dispara.
            stage.focus = Some(slot);
        }
        Portrait { stage, view, size, doing: Doing::default(), loose: live && tool == Tool::Bow }
    }
    pub fn step(&mut self, dt: f32) {
        self.stage.step(dt, self.doing, 0.0);
        self.follow(dt);
    }
    pub fn draw(&mut self) -> Picture {
        let mut p = self.stage.draw(self.view, self.size[0], self.size[1], 3);
        if self.loose {
            soften(&mut p);
        }
        p
    }
}

/// Lo que se sale de la tarjeta se va borrando hacia el borde.
fn soften(p: &mut Picture) {
    let (w, h) = (p.w, p.h);
    let soft = (w.min(h) as f32 * 0.09).max(2.0);
    for (i, c) in p.px.iter_mut().enumerate() {
        let (x, y) = (i % w, i / w);
        let near = x.min(y).min(w - 1 - x).min(h - 1 - y) as f32 / soft;
        if near < 1.0 {
            c[3] = (f32::from(c[3]) * near * near * (3.0 - 2.0 * near)) as u8;
        }
    }
}

/// Una skin sola, de pie, para su tarjeta.
pub fn mannequin(skin: &Skin, size: [usize; 2]) -> Picture {
    let mut s = Stage::new(skin);
    s.run(0.5, Doing::default());
    s.build();
    let view = View::around(&s.quads, -24.0, 7.0, size[0] as f32 * 0.84, size[1] as f32 * 0.88);
    s.draw(view, size[0], size[1], 3)
}

/// Una pieza del personaje: dónde va y sus dibujos, que se pasan del primero al último
/// y otra vez hacia atrás.
pub struct Cutout {
    pub at: [usize; 2],
    pub size: [usize; 2],
    /// Los segundos que tarda en pasarlos una vez.
    pub lasts: f32,
    pub frames: Vec<Picture>,
}

/// Las piezas de quien espera de pie, de atrás a delante, y los segundos que tarda
/// cada una en moverse de un lado a otro. Los brazos van a la par.
const STANDING: [(&[&str], f32); 4] = [(&["rightArm"], 2.0), (&["body", "rightLeg", "leftLeg"], 0.0), (&["leftArm"], 2.0), (&["head"], 3.4)];
/// Dibujos por segundo, y lo que pueden medir todos los de una pieza en fila.
const SMOOTH: f32 = 18.0;
const WIDEST: usize = 16384;

/// Una skin sola que respira y mira a los lados, para ponerla donde solo caben imágenes.
/// Va en piezas: así basta con repetir lo que se mueve. Los sitios y los tamaños son
/// múltiplos de `snap`, y `size` también tiene que serlo.
pub fn standing(skin: &Skin, size: [usize; 2], snap: usize) -> Vec<Cutout> {
    let mut whole = waiting(skin, 0.5);
    whole.build();
    let view = View::around(&whole.quads, -28.0, -9.0, size[0] as f32 * 0.9, size[1] as f32 * 0.96);
    let piece = |(parts, lasts): (&[&str], f32)| {
        let mut s = Stage::new(skin);
        // Ninguna pieza pasa de tres cuartos del ancho.
        let count = ((lasts * SMOOTH) as usize).clamp(1, WIDEST * 4 / 3 / size[0]);
        s.bust(parts);
        let all: Vec<Picture> = (0..count).map(|i| {
            wait(&mut s, if count > 1 { i as f32 / (count - 1) as f32 } else { 0.5 });
            s.draw(view, size[0], size[1], 4)
        }).collect();
        // Lo que ocupa en alguno de ellos.
        let (mut low, mut high) = (size, [0; 2]);
        for (i, _) in all.iter().flat_map(|p| p.px.iter().enumerate()).filter(|p| p.1[3] > 0) {
            for (k, v) in [i % size[0], i / size[0]].into_iter().enumerate() {
                (low[k], high[k]) = (low[k].min(v), high[k].max(v + 1));
            }
        }
        let at = low.map(|v| v / snap * snap);
        let wide: [usize; 2] = std::array::from_fn(|k| high[k].max(at[k] + 1).next_multiple_of(snap) - at[k]);
        let cut = |p: &Picture| Picture { w: wide[0], h: wide[1], px: (0..wide[1]).flat_map(|y| (0..wide[0]).map(move |x| (x, y))).map(|(x, y)| p.at(at[0] + x, at[1] + y)).collect() };
        Cutout { at, size: wide, lasts, frames: all.iter().map(cut).collect() }
    };
    STANDING.into_iter().map(piece).collect()
}
/// Por dónde va: los brazos se separan y la cabeza pasa de mirar a un lado a mirarte.
fn wait(s: &mut Stage, t: f32) {
    let ease = 0.5 - 0.5 * (t * std::f32::consts::PI).cos();
    (s.light, s.breath, s.nod) = (0.35, Some(t), [3.0 - ease * 4.0, 11.0 - ease * 24.0]);
}
fn waiting(skin: &Skin, t: f32) -> Stage {
    let mut s = Stage::new(skin);
    wait(&mut s, t);
    s
}

/// Lo que alguna vista tiene puesto ahora mismo: otra que lo pida no lo rehace.
static ALIVE: LazyLock<Mutex<HashMap<(Slot, usize), Weak<Built>>>> = LazyLock::new(Mutex::default);

/// Lo ya construido, para no repetirlo al cambiar de una cosa a otra.
#[derive(Default)]
pub struct Rack {
    made: HashMap<(Slot, usize), Arc<Built>>,
    order: Vec<(Slot, usize)>,
}
impl Rack {
    pub fn get(&mut self, slot: Slot, index: usize) -> Option<Arc<Built>> {
        let item = catalog::of(slot).get(index)?;
        let key = (slot, index);
        self.order.retain(|k| *k != key);
        self.order.push(key);
        if self.order.len() > 40 {
            let old = self.order.remove(0);
            self.made.remove(&old);
        }
        Some(self.made.entry(key).or_insert_with(|| {
            let alive = || ALIVE.lock().unwrap_or_else(PoisonError::into_inner);
            let known = alive().get(&key).and_then(Weak::upgrade);
            known.unwrap_or_else(|| {
                let built = Arc::new(item.build());
                alive().insert(key, Arc::downgrade(&built));
                built
            })
        }).clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_goes_over_the_head() {
        let mut s = Stage::new(&Skin::default());
        s.wear(Slot::Pet, Some(0));
        s.run(3.0, Doing::default());
        for yaw in [0.0, 25.0, 200.0] {
            let view = View { yaw, pitch: 4.0, center: s.center(), zoom: 8.0 };
            let (w, h) = (700, 500);
            // Sin la mascota, lo que se ve arriba es la cabeza.
            let marks = {
                _ = s.draw(view, w, h, 1);
                s.marks(view)
            };
            s.wear(Slot::Pet, None);
            let p = s.draw(view, w, h, 1);
            s.wear(Slot::Pet, Some(0));
            s.run(3.0, Doing::default());
            let first = (0..h).find(|y| (0..w).any(|x| p.at(x, *y)[3] > 0)).unwrap();
            let row: Vec<usize> = (0..w).filter(|x| p.at(*x, first + 12)[3] > 0).collect();
            let middle = (row[0] + row[row.len() - 1]) as f32 / 2.0 - w as f32 / 2.0;
            assert!((marks.head[0] - middle).abs() < 4.0, "a {yaw}: {marks:?}, la cabeza está en {middle}");
            assert!((marks.head[1] - (first as f32 - h as f32 / 2.0)).abs() < 9.0, "a {yaw}: {marks:?}, empieza en {first}");
            assert!(marks.friend.is_some());
        }
    }

    #[test]
    fn everything_has_a_portrait_that_fits() {
        let fits = |id: &str, p: Picture| {
            let filled = p.px.iter().filter(|c| c[3] > 0).count();
            let edge = (0..60).flat_map(|x| [(x, 0), (x, 47)]).chain((0..48).flat_map(|y| [(0, y), (59, y)])).any(|(x, y)| p.at(x, y)[3] > 0);
            assert!(filled > 60 * 48 / 12 && !edge, "{id}: {filled} píxeles, toca el borde: {edge}");
        };
        for slot in Slot::ALL {
            for i in 0..catalog::of(slot).len() {
                fits(catalog::of(slot)[i].id, Portrait::new(slot, i, false, [60, 48]).unwrap().draw());
            }
        }
        for (i, set) in crate::arms::SETS.iter().enumerate() {
            fits(set[0].name, Portrait::set(i, false, [60, 48]).unwrap().draw());
        }
    }

    /// Las armas: cada una se ve solo cuando es la que lleva en la mano, no le tapa la cara
    /// ni se le va de ella, pega sin salir disparada, y al acertar salta lo suyo.
    #[test]
    fn it_uses_what_it_holds() {
        let mut wrong = Vec::new();
        for (tool, slot) in Tool::ALL.map(|t| (t, Slot::Arm(t))) {
            for item in catalog::of(slot) {
                let mut names = Names::default();
                let built = Arc::new(item.build());
                for l in &built.model.before {
                    assert!(Script::new(l, &mut names).is_ok(), "{}: {l}", item.id);
                }
                assert!(Moves::new(&built.model, &mut names).is_ok(), "{}: algún movimiento no se entiende", item.id);
                assert!(built.hit.is_some(), "{}", item.id);
                let mut s = Stage::new(&Skin::default());
                s.put(slot, Some(built));
                s.build();
                assert!(s.quads.iter().all(|q| q.texture == 0), "{}: se ve sin llevarla", item.id);
                s.focus = Some(slot);
                let mut splashes = 0;
                for i in 0..(ROUND * 30.0) as usize {
                    s.step(1.0 / 30.0, Doing::default(), 0.0);
                    s.draw(View { yaw: 40.0, pitch: 0.0, center: [0.0; 3], zoom: 1.0 }, 8, 8, 1);
                    splashes = splashes.max(s.shown().count());
                    let far = s.quads.iter().filter(|q| q.texture > 0).flat_map(Quad::corners).fold(0.0f32, |m, p| m.max(p[0].abs()).max((p[1] - 16.0).abs()).max(p[2].abs()));
                    if !far.is_finite() || far == 0.0 || far > 60.0 {
                        wrong.push(format!("{}: en el paso {i} llega a {far:.0}", item.id));
                    }
                }
                if splashes == 0 {
                    wrong.push(format!("{}: no salta nada al pegar con {tool:?}", item.id));
                }
                s.focus = None;
                s.step(1.0 / 30.0, Doing::default(), 0.0);
                assert_eq!(s.hold, Hold::default());
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// Todo lo que llevas encima se entiende, se queda en su sitio hagas lo que hagas y
    /// hace lo suyo sin salir disparado.
    #[test]
    fn what_you_wear_stays_with_you() {
        let run = Doing { speed: 5.6, ..Default::default() };
        let jump = Doing { air: true, ..run };
        let mut wrong = Vec::new();
        for (slot, clock, [floor, top, side]) in [(Slot::Head, "variable.lex_cab", [12.0, 47.0, 13.5]), (Slot::Body, "variable.lex_cue", [0.0, 41.5, 17.0]), (Slot::Torso, "variable.lex_tor", [-0.1, 44.0, 17.0]), (Slot::Hands, "variable.lex_man", [0.0, 34.0, 20.0])] {
            for item in catalog::of(slot) {
                let mut names = Names::default();
                let built = Arc::new(item.build());
                for l in &built.model.before {
                    assert!(Script::new(l, &mut names).is_ok(), "{}: {l}", item.id);
                }
                assert!(Moves::new(&built.model, &mut names).is_ok(), "{}: algún movimiento no se entiende", item.id);
                // Solo, con capa, y con capa y alas.
                for with in [&[][..], &[Slot::Cape], &[Slot::Cape, Slot::Wings]] {
                    if slot == Slot::Head && !with.is_empty() {
                        continue;
                    }
                    let mut s = Stage::new(&Skin::default());
                    s.put(slot, Some(built.clone()));
                    for w in with {
                        s.set(&format!("variable.lex_i{}", w.index()), 1.0);
                    }
                    // La caja en la que cabe lo que se ve.
                    let reach = |s: &mut Stage| -> [V3; 2] {
                        s.build();
                        let seen = |q: &&Quad| q.texture > 0 && q.at.iter().flatten().zip(q.at.iter().flat_map(|k| [k[0]; 4])).any(|(a, b)| (a - b).abs() > 0.02);
                        s.quads.iter().filter(seen).flat_map(Quad::corners).fold([[f32::MAX; 3], [f32::MIN; 3]], |[l, h], p| {
                            assert!(p.iter().all(|v| v.is_finite()), "{}: un punto perdido", item.id);
                            [std::array::from_fn(|k| l[k].min(p[k])), std::array::from_fn(|k| h[k].max(p[k]))]
                        })
                    };
                    s.run(0.1, Doing::default());
                    s.set(&format!("{clock}_t"), -60.0);
                    s.run(2.0, Doing::default());
                    let [low, high] = reach(&mut s);
                    if low[1] < floor || high[1] > top || low[0] < -side || high[0] > side {
                        wrong.push(format!("{} con {with:?}: de {low:.1?} a {high:.1?}", item.id));
                    }
                    // Lo suyo, entero, y luego de todo un poco.
                    s.set(&format!("{clock}_t"), 0.0);
                    let mut plan = vec![(0.2, Doing::default()); 34];
                    plan.extend([(0.3, run), (0.6, run), (0.1, Doing { up: 7.5, ..jump }), (0.3, Doing { up: -3.0, ..jump }), (0.8, Doing { up: -30.0, ..jump }), (0.05, Doing::default()), (0.3, Doing { yaw: 400.0, ..run }), (0.3, Doing { yaw: -400.0, ..run }), (0.7, Doing { sneak: true, ..Default::default() }), (0.9, Doing { speed: 4.0, swim: true, ..Default::default() }), (0.4, Doing { hit: true, ..Default::default() }), (1.0, Doing::default())]);
                    for (j, (t, d)) in plan.into_iter().enumerate() {
                        s.run(t, d);
                        let [low, high] = reach(&mut s);
                        let far = low.iter().chain(&high).fold(0.0f32, |m, v| m.max(v.abs()));
                        if far > 62.0 {
                            wrong.push(format!("{} con {with:?}: en el momento {j} llega a {far:.0}", item.id));
                        }
                    }
                    // Al acabar no lo repite enseguida. La ropa no tiene reloj: no hace nada.
                    let left = s.get(&format!("{clock}_t"));
                    if left > -4.0 && built.model.before.iter().any(|l| l.contains(&format!("{clock}_t"))) {
                        wrong.push(format!("{}: vuelve a los {left} segundos", item.id));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// Sabe a qué altura tiene los ojos cada skin: donde siempre, más abajo o en ningún sitio.
    #[test]
    fn it_finds_the_eyes() {
        for (row, want) in [(Some(4), 0.0), (Some(5), -1.0), (Some(6), -2.0), (None, 0.0)] {
            let mut p = Picture::new(64, 64);
            for y in 0..8 {
                for x in 0..8 {
                    // Pelo en la frente, y lo demás de piel.
                    p.px[(8 + y) * 64 + 8 + x] = if y < 2 { [58, 38, 26, 255] } else { [206, 158, 126, 255] };
                }
            }
            if let Some(y) = row {
                for (x, c) in [(1, [255, 255, 255, 255]), (2, [62, 70, 168, 255]), (5, [62, 70, 168, 255]), (6, [255, 255, 255, 255])] {
                    p.px[(8 + y) * 64 + 8 + x] = c;
                }
            }
            assert_eq!(eyes(&p), want, "ojos en la fila {row:?}");
        }
        assert_eq!(Skin::default().eyes, 0.0);
    }

    /// Lo que ya tenías elegido de versiones anteriores sigue puesto.
    #[test]
    fn what_you_had_on_your_head_is_still_there() {
        for id in ["head-band", "head-bandlex", "head-bandblue", "head-bandwhite", "head-bandrgb", "head-halo", "head-halodark", "head-crown", "head-crownice", "head-horns", "head-hornsend", "head-hat", "head-wizard", "head-phones", "head-goggles", "head-cat", "head-fox", "head-flowers"] {
            assert!(catalog::find(Slot::Head, id).is_some(), "{id}");
        }
        // Y cada cosa se distingue de las demás al cambiar una por otra.
        for slot in [Slot::Head, Slot::Body, Slot::Torso, Slot::Hands] {
            let codes: std::collections::HashSet<u32> = catalog::of(slot).iter().map(|i| crate::rite::code(i.id)).collect();
            assert_eq!(codes.len(), catalog::of(slot).len(), "{slot:?}");
        }
    }

    /// Llevarlo todo puesto no mata al personaje: eso solo pasa cuando se mira.
    #[test]
    fn only_what_you_look_at_happens() {
        let mut s = Stage::new(&Skin::default());
        for slot in [Slot::Hit, Slot::Kill, Slot::Death] {
            s.wear(slot, Some(0));
        }
        let mut look = |focus: Option<Slot>| {
            s.focus = focus;
            s.run(0.1, Doing::default());
            (0..50).fold([false; 2], |[some, gone], _| {
                s.run(0.1, Doing::default());
                s.draw(View { yaw: 20.0, pitch: 8.0, center: [0.0, 16.0, 0.0], zoom: 1.0 }, 40, 40, 1);
                [some | (s.shown().count() > 0), gone | s.quads.is_empty()]
            })
        };
        assert_eq!(look(None), [false, false]);
        assert_eq!(look(Some(Slot::Hit)), [true, false]);
        assert_eq!(look(Some(Slot::Kill)), [true, true]);
        assert_eq!(look(None), [false, false]);
    }

    /// Las piezas del que espera, una encima de otra, son el personaje entero; y de un
    /// dibujo al siguiente se mueven tan poco que no se nota el salto.
    #[test]
    fn the_pieces_make_the_whole() {
        let (skin, size) = (Skin::default(), [96, 176]);
        let pieces = standing(&skin, size, 4);
        assert_eq!(pieces.len(), STANDING.len());
        // También en una pantalla enorme caben todos en fila.
        for p in standing(&skin, [96 * 6, 176 * 6], 24) {
            assert!(p.size[0] * p.frames.len() <= WIDEST && (p.lasts == 0.0 || p.frames.len() > 24), "{:?} x{}", p.size, p.frames.len());
        }
        let mut whole = waiting(&skin, 0.5);
        whole.build();
        let view = View::around(&whole.quads, -28.0, -9.0, size[0] as f32 * 0.9, size[1] as f32 * 0.96);
        for t in [0.0, 1.0] {
            let mut out = Picture::new(size[0], size[1]);
            for p in &pieces {
                assert!(p.at.iter().chain(&p.size).all(|v| v % 4 == 0), "{:?} {:?}", p.at, p.size);
                assert!((0..2).all(|k| p.at[k] + p.size[k] <= size[k]), "{:?} {:?}", p.at, p.size);
                let f = &p.frames[((p.frames.len() - 1) as f32 * t) as usize];
                assert_eq!([f.w, f.h], p.size);
                for (i, c) in f.px.iter().enumerate().filter(|c| c.1[3] > 0) {
                    let to = &mut out.px[(p.at[1] + i / f.w) * size[0] + p.at[0] + i % f.w];
                    let a = c[3];
                    *to = if a == 255 || to[3] == 0 { *c } else { paint::mix(*to, *c, f32::from(a) / 255.0) };
                }
            }
            let real = waiting(&skin, t).draw(view, size[0], size[1], 4);
            let bad = out.px.iter().zip(&real.px).filter(|(a, b)| a[3] > 200 && b[3] > 200 && (0..3).any(|k| a[k].abs_diff(b[k]) > 40)).count();
            assert!(bad < 260, "{bad} puntos distintos en {t}");
            // Nada se corta por los bordes.
            assert!((0..size[1]).all(|y| real.at(0, y)[3] == 0 && real.at(size[0] - 1, y)[3] == 0));
        }
        for p in pieces.iter().filter(|p| p.frames.len() > 1) {
            // Lo que cambia el contorno, en puntos enteros.
            let moved = |a: &Picture, b: &Picture| a.px.iter().zip(&b.px).map(|(a, b)| u32::from(a[3].abs_diff(b[3]))).sum::<u32>() / 255;
            let most = p.frames.windows(2).map(|w| moved(&w[0], &w[1])).max().unwrap();
            let all = moved(&p.frames[0], p.frames.last().unwrap());
            assert!(all > 40 && most * 8 < all, "{:?}: {all} en total y {most} de una vez", p.size);
        }
    }

    #[test]
    fn old_skins_get_their_other_arm() {
        let mut p = Picture::new(64, 32);
        p.px[20 * 64 + 44] = [9, 9, 9, 255];
        let s = Skin::new(p);
        assert_eq!((s.picture.h, s.slim), (64, false));
        assert_eq!(s.picture.at(36, 52), [9, 9, 9, 255]);
    }
}
