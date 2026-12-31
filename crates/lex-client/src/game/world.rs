//! El mundo visto por el pack: dónde está cada jugador, su vida y sus golpes.
//!
//! El pack informa de cada jugador en cada fotograma. Con eso se sabe a quién
//! has golpeado, desde qué distancia, cuándo cae y cuánta vida le queda aunque
//! el servidor no la diga. No depende de nada que el servidor pueda cambiar.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

use lex_core::channel::{self, flag};
use lex_cosmetics::arms::Tool;
use lex_cosmetics::catalog::{self, Slot};
use lex_cosmetics::sparks::CHEST;
use lex_ui::hud::{MATERIALS, Piece};

use super::parts::{self, Look, PLAYING, Who};
use super::arrows::Arrows;
use super::calm::{Calm, Sign};
use super::pet::You;
use super::tags::{self, Tag};
use super::{hands, sounds, weapons};

#[derive(Clone, Debug)]
pub struct Player {
    pub actor: usize,
    /// Cómo lo tiene apuntado el juego.
    who: Option<Who>,
    /// Su nombre en la lista del juego, cuando se sabe.
    pub name: Option<String>,
    pub seen: f64,
    pub pos: [f32; 3],
    pub health: f32,
    pub max_health: f32,
    hurt: f32,
    pub armor: [Option<u8>; 4],
    invisible: bool,
    alive: bool,
    /// Cálculo de la vida cuando el servidor no la manda.
    estimate: f32,
    hurt_at: f64,
    /// Le bajó la vida de verdad alguna vez: el servidor la manda.
    real: bool,
    /// Recibió un golpe y su vida no se movió: el servidor no la manda.
    fake: bool,
    /// Tu último golpe a este jugador.
    mine: f64,
    /// Tu último ataque a este jugador, a qué distancia, y cuándo se ha enseñado uno.
    attacked: f64,
    reached: f32,
    shown: f64,
    /// Desde cuándo no se dibuja estando a la vista.
    missing: Option<f64>,
    /// Lo lejos que está de la cámara.
    far: f32,
    /// Líneas de su nombre y del marcador que va debajo, la vida que el servidor
    /// escribe ahí y cuándo se miró.
    lines: u8,
    below: u8,
    written: Option<f32>,
    read_at: f64,
    /// Su modo de juego, y cuándo se miró lo que el juego sabe de él.
    mode: Option<i32>,
    looked: f64,
    /// Desde cuándo no está en el mundo.
    gone: Option<f64>,
    /// Cuándo ha aparecido de golpe en otro sitio, y dónde estaba.
    jumped: Option<(f64, [f32; 3])>,
}
impl Player {
    /// Lo acaban de sacar de la partida.
    fn outed(&mut self, mode: Option<i32>) -> bool {
        let before = self.mode;
        self.mode = mode.or(before);
        before == Some(PLAYING) && mode.is_some_and(|m| m != PLAYING)
    }
    /// Aquel salto fue con una perla: hace daño al llegar. Quien reaparece llega
    /// entero; si el servidor no dice su vida, tu golpe tuvo que ser justo antes.
    fn pearl(&self, at: f64, told: bool) -> bool {
        self.hurt_at >= at - 0.1 && if told { self.health < self.max_health - 0.01 } else { self.mine < at - 0.1 }
    }
}

#[derive(Clone, Debug)]
pub struct Me {
    pub actor: usize,
    pub seen: f64,
    /// Desde cuándo estás en este mundo.
    pub since: f64,
    pub pos: [f32; 3],
    pub health: f32,
    pub max_health: f32,
    pub alive: bool,
    pub first_person: bool,
    pub sneaking: bool,
    /// De la cámara a ti.
    pub distance: f32,
    pub armor: [Option<Piece>; 4],
    /// Hacia dónde miras, y la última vez que lo ha dicho el juego.
    pub pitch: f32,
    pub yaw: f32,
    turned: Option<f64>,
    pub speed: f32,
    pub day: f32,
    pub time: f32,
    /// Lleva algo en la otra mano.
    pub offhand: bool,
    /// Tensa el arco, come, se cubre…
    busy: bool,
    hurt: f32,
    /// Tu último daño.
    hurt_at: f64,
    materials: [Option<u8>; 4],
    jumped_at: f64,
    mode: Option<i32>,
    /// La altura desde la que caes, y la última vez que llevabas cayendo un rato.
    top: f32,
    falling_at: f64,
    /// Cuándo te han sacado de la partida.
    out_at: f64,
    /// Cuándo has pasado de caer al vacío a estar arriba.
    saved: Option<f64>,
    /// Has muerto sin que el juego lo cuente: falta decirlo.
    dying: Option<f64>,
}
impl Me {
    /// Desde dónde miras: con tus ojos y agachado, la cámara baja.
    fn eyes(&self) -> [f32; 3] {
        let low = if self.first_person && self.sneaking { 0.31 } else { 0.0 };
        [self.pos[0], self.pos[1] + EYES - low, self.pos[2]]
    }
}

/// Alguien de tu partida.
#[derive(Clone, Copy, Debug, Default)]
struct Somebody {
    /// Ha muerto o se ha ido.
    out: bool,
    /// Desde cuándo se le ve en pie, o solo mirando la partida.
    up: Option<f64>,
    watches: Option<f64>,
    /// Dónde estaba y cuándo, la última vez que estaba en el mundo.
    there: Option<([f32; 3], f64)>,
}

/// Un jugador que está en tu mundo, lo estés viendo o no.
#[derive(Clone, Debug)]
pub struct Present {
    pub name: String,
    mode: Option<i32>,
    pos: [f32; 3],
}

/// Los demás jugadores de tu mundo; `None` si no hay manera de saberlo.
pub fn present(me: usize) -> Option<Vec<Present>> {
    let all = parts::players(Who::of(me)?)?;
    // Si ni siquiera sales tú, es que no se está leyendo bien.
    all.iter().any(|(actor, _)| *actor == me).then_some(())?;
    let known = |(actor, who): (usize, Who)| {
        let (look, name) = (parts::look(who)?, super::players::called(actor)?);
        let [x, y, z] = look.eyes?;
        Some(Present { name, mode: look.mode, pos: [x, y - EYES, z] })
    };
    Some(all.into_iter().filter(|(actor, _)| *actor != me).filter_map(known).collect())
}

/// Cosas que acaban de pasar, para sonidos y avisos.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// Se ve un golpe tuyo.
    Strike,
    /// Le has hecho daño a alguien.
    Hit,
    Hurt,
    Kill,
    Died,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Kill {
    pub serial: u32,
    pub at: f64,
    pub pos: [f32; 3],
}

/// Un golpe tuyo, donde se ve: el suelo de su efecto y su tamaño.
#[derive(Clone, Copy, Debug, Default)]
pub struct Strike {
    pub serial: u32,
    pub pos: [f32; 3],
    pub size: f32,
    /// El del arma con la que ha sido, si lleva el suyo: su número entre los golpes.
    pub look: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct Combat {
    pub combo: u32,
    pub reach: Option<(f32, f64)>,
    pub hit_at: f64,
    /// Principio y último golpe de la pelea.
    pub fight: Option<(f64, f64)>,
    pub kills: u32,
    pub best: u32,
    pub kill: Kill,
    /// Tu último golpe que se ha enseñado, y cuándo.
    pub strike: Strike,
    pub strike_at: f64,
    /// El juego dice a quién atacas y cuándo: no hay que adivinarlo por los clics.
    exact: bool,
    /// Muertes que el juego no cuenta: muchos servidores no te matan, te quitan de
    /// en medio con la vida llena.
    pub fell: u32,
    pub target: Option<usize>,
    hits: u64,
    clicks_before: u64,
    clicks: u64,
    click_at: f64,
}

pub struct World {
    pub players: Vec<Player>,
    pub me: Option<Me>,
    pub combat: Combat,
    pub events: Vec<Event>,
    /// Enseñar la vida de los demás, y calcularla si no llega.
    pub plates: bool,
    /// También sobre ti, en tercera persona.
    pub own_plate: bool,
    pub estimate: bool,
    /// Hubo otros jugadores en este mundo.
    pub company: bool,
    /// Alguien de este servidor mostró su vida de verdad.
    sends_health: bool,
    /// La vida más alta que se ha visto escrita: así se sabe si cuenta corazones
    /// enteros o medios.
    most: f32,
    /// La lista del juego en esta partida, para saber cuándo empieza otra.
    roster: HashSet<String>,
    /// A quién has visto en esta partida.
    people: HashMap<String, Somebody>,
    /// Pantalla de carga o viaje largo: puede ser otra partida.
    moved: Option<f64>,
    died: f64,
    /// El juego informa también de quien queda a tu espalda.
    pub sees_all: bool,
    pub arrows: Arrows,
    calm: Calm,
}

/// Un golpe cuenta como tuyo si acababas de hacer clic, con margen para el ping.
const CLICK: f64 = 0.7;
/// Y si el juego dice que lo has atacado, con el que tarde el servidor en contarlo.
const ANSWER: f64 = 0.8;
/// Si desaparece así de pronto tras atacarlo, no ha dado tiempo ni a contar el golpe.
const SURE: f64 = 1.5;
/// Lo menos que pasa entre dos golpes enseñados sobre el mismo: con un autoclick se
/// taparían unos a otros.
const EVERY: f64 = 0.095;
/// Alcance máximo razonable: con lag, el rival se ve más lejos de lo que está.
const NEAR: f32 = 7.0;
/// Una lista así de corta es la de tu partida, no la de todo el servidor.
const SHORT: usize = 24;
/// Si cae en este tiempo tras tu golpe, la baja es tuya: hasta el fondo del vacío
/// se tarda unos segundos.
const CREDIT: f64 = 10.0;
/// Cuando solo lo parece: ha dejado de dibujarse o ha saltado a otro sitio.
const DOUBT: f64 = 3.0;
/// Lo que se espera desde que alguien deja de estar, por si se van todos.
const LATE: f64 = 0.15;
pub(crate) const EYES: f32 = 1.62;
/// Con alguien así de cerca, o delante a esta distancia, estás pendiente de él.
const NEAR_YOU: f32 = 12.0;
const IN_SIGHT: f32 = 64.0;
/// Cuánto tienen que durar los ceros de [`World::turned`] para creérselos.
const BLANK: f64 = 0.1;
/// El juego enseña el marcador que va bajo el nombre desde más cerca que esto.
const BELOW_FROM: f32 = 9.95;

pub(super) fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub(super) fn length(v: [f32; 3]) -> f32 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

/// Dirección de la vista. En el juego 0° es el sur (+Z) y 90° el oeste (−X).
fn direction(pitch: f32, yaw: f32) -> [f32; 3] {
    let (p, y) = (pitch.to_radians(), yaw.to_radians());
    [-y.sin() * p.cos(), -p.sin(), y.cos() * p.cos()]
}

/// A qué distancia entra una línea en la caja de un jugador, si pasa por ella.
pub(super) fn enters(eyes: [f32; 3], way: [f32; 3], feet: [f32; 3]) -> Option<f32> {
    let [low, high] = body(feet);
    let (mut near, mut far) = (0.0f32, f32::MAX);
    for i in 0..3 {
        let inv = 1.0 / if way[i].abs() < 1e-6 { 1e-6 } else { way[i] };
        let (a, b) = ((low[i] - eyes[i]) * inv, (high[i] - eyes[i]) * inv);
        near = near.max(a.min(b));
        far = far.min(a.max(b));
    }
    (near <= far && far < 1e6).then_some(near)
}
pub(super) fn body(feet: [f32; 3]) -> [[f32; 3]; 2] {
    [[feet[0] - 0.3, feet[1], feet[2] - 0.3], [feet[0] + 0.3, feet[1] + 1.8, feet[2] + 0.3]]
}

/// Distancia desde los ojos hasta la caja de un jugador: por donde pasa la
/// mira o, si pasa al lado, el punto más cercano.
pub fn reach(eyes: [f32; 3], look: [f32; 3], feet: [f32; 3]) -> f32 {
    enters(eyes, look, feet).unwrap_or_else(|| {
        let [low, high] = body(feet);
        let closest: [f32; 3] = std::array::from_fn(|i| eyes[i].clamp(low[i], high[i]));
        length(sub(closest, eyes))
    })
}

/// Hacia dónde y a qué distancia está el punto de su cuerpo por el que entra la mira.
fn aimed(m: &Me, feet: [f32; 3]) -> ([f32; 3], f32) {
    let (eyes, look) = (m.eyes(), direction(m.pitch, m.yaw));
    enters(eyes, look, feet).map_or_else(
        || {
            // La mira pasa al lado: en su cuerpo, a la altura a la que apuntas.
            let flat = f32::hypot(feet[0] - eyes[0], feet[2] - eyes[2]);
            let high = eyes[1] + look[1] / f32::hypot(look[0], look[2]).max(0.2) * flat;
            let to = sub([feet[0], high.clamp(feet[1] + 0.5, feet[1] + 1.5), feet[2]], eyes);
            let way = to.map(|v| v / length(to).max(0.01));
            (way, enters(eyes, way, feet).unwrap_or(0.0))
        },
        |near| (look, near),
    )
}

/// Dónde se ve un golpe, contando el suelo de su efecto, y a qué tamaño: ese punto,
/// un poco hacia ti para que no quede dentro del cuerpo. Pegado a alguien, el efecto
/// entero no cabría en la pantalla: de cerca es más pequeño.
fn seen_at(m: &Me, (way, near): ([f32; 3], f32)) -> ([f32; 3], f32) {
    let eyes = m.eyes();
    let (far, size) = if m.first_person { ((near - 0.2).max(0.35), ((near - 0.2).max(0.35) / 2.4).min(1.0)) } else { (near, 1.0) };
    (std::array::from_fn(|i| eyes[i] + way[i] * far - if i == 1 { CHEST * size } else { 0.0 }), size)
}

/// Daño que hace un golpe normal a quien lleva esta armadura.
fn damage(armor: &[Option<u8>; 4]) -> f32 {
    let weight = [0.08, 0.24, 0.20, 0.08];
    let kept: f32 = armor.iter().zip(weight).filter_map(|(m, w)| m.map(|m| if matches!(MATERIALS.get(m as usize), Some(&"diamante" | &"netherita")) { w * 1.33 } else { w })).sum();
    7.0 * (1.0 - kept)
}

impl Default for Combat {
    fn default() -> Self {
        Combat { combo: 0, reach: None, hit_at: -99.0, fight: None, kills: 0, best: 0, kill: Kill::default(), strike: Strike::default(), strike_at: -99.0, exact: false, fell: 0, target: None, hits: 0, clicks_before: 0, clicks: 0, click_at: -99.0 }
    }
}

impl Default for World {
    fn default() -> Self {
        World { players: Vec::new(), me: None, combat: Combat::default(), events: Vec::new(), plates: true, own_plate: false, estimate: true, company: false, sends_health: false, most: 0.0, roster: HashSet::new(), people: HashMap::new(), moved: None, died: -99.0, sees_all: false, arrows: Arrows::default(), calm: Calm::default() }
    }
}

impl World {
    /// Otra partida: las bajas empiezan de cero. El récord se queda.
    fn new_match(&mut self) {
        let c = &self.combat;
        // Los números de serie siguen: si volvieran atrás saltarían efectos solos.
        let (kill, strike) = (Kill { serial: c.kill.serial, ..Kill::default() }, Strike { serial: c.strike.serial, ..Strike::default() });
        self.combat = Combat { best: c.best, clicks: c.clicks, exact: c.exact, kill, strike, fell: c.fell, ..Combat::default() };
        self.players.clear();
        self.people.clear();
        self.moved = None;
        self.company = false;
        self.sends_health = false;
        self.most = 0.0;
    }

    /// Los demás jugadores de la lista del juego. Al entrar en otra partida
    /// cambian casi todos; al morir y reaparecer siguen siendo los mismos.
    pub fn listed(&mut self, others: HashSet<String>) {
        if others.is_empty() {
            return;
        }
        let known = others.iter().filter(|n| self.roster.contains(*n)).count();
        if self.roster.is_empty() || self.roster.len() > 3000 {
            self.roster = others;
        } else if known * 2 < others.len() {
            self.roster = others;
            self.new_match();
        } else {
            self.roster.extend(others);
        }
    }

    /// Una vez por segundo: a quién se ve ahora. Hay servidores que mandan la
    /// lista de todos sus jugadores y no la cambian de una partida a otra; ahí
    /// solo cuenta la gente que tienes alrededor después de viajar. `present` son
    /// todos los del mundo, si el juego deja mirarlo: también los que no ves.
    pub fn around(&mut self, now: f64, present: Option<&[Present]>) {
        let mut watching = HashSet::new();
        let mut near: Vec<(String, bool)> = self.players.iter().filter(|p| now - p.seen < 0.5).filter_map(|p| Some((p.name.clone()?, p.alive && !p.invisible && p.health > 0.0))).collect();
        if let Some(all) = present {
            // Donde unos juegan y otros no, los que no juegan son los que han caído.
            let playing = all.iter().map(|p| p.mode).chain([self.me.as_ref().and_then(|m| m.mode)]).any(|m| m == Some(PLAYING));
            watching.extend(all.iter().filter(|p| p.mode.is_some_and(|m| matches!(m, 3 | 6) || (playing && m == 2))).map(|p| p.name.as_str()));
            let drawn: HashMap<String, bool> = near.drain(..).collect();
            near.extend(all.iter().map(|p| (p.name.clone(), !watching.contains(p.name.as_str()) && drawn.get(&p.name).is_none_or(|up| *up))));
        }
        if let Some(at) = self.moved
            && now - at > 2.0
            && !near.is_empty()
        {
            let known = near.iter().filter(|(n, _)| self.people.contains_key(n)).count();
            if !self.people.is_empty() && known * 2 < near.len() {
                let players = std::mem::take(&mut self.players);
                self.new_match();
                self.players = players;
                self.company = true;
            }
            self.moved = None;
        } else if self.moved.is_some_and(|at| now - at > 30.0) {
            self.moved = None;
        }
        // Recién llegado aún no se sabe si es otra partida.
        if self.moved.is_none() {
            for (name, up) in near {
                let watches = watching.contains(name.as_str());
                let p = self.people.entry(name).or_default();
                p.up = up.then(|| p.up.unwrap_or(now));
                // Al empezar la partida no pasan todos a jugar a la vez.
                p.watches = watches.then(|| p.watches.unwrap_or(now));
                p.out |= p.watches.is_some_and(|t| now - t > 1.5);
                // Quien vuelve a estar en pie un rato sigue en la partida.
                p.out &= !p.up.is_some_and(|t| now - t > 2.5);
            }
            if let Some(all) = present {
                self.missed(now, all);
            }
        }
    }

    /// Quién ya no está en el mundo, aunque nadie lo haya visto caer: muchos
    /// servidores quitan de en medio al que muere. También se deja de saber de quien
    /// se aleja demasiado, pero entonces nadie más está tan lejos.
    fn missed(&mut self, now: f64, all: &[Present]) {
        let Some(here) = self.me.as_ref().map(|m| m.pos) else { return };
        let far = |at: [f32; 3]| f32::hypot(at[0] - here[0], at[2] - here[2]);
        let reach = all.iter().map(|p| far(p.pos) * 0.85).fold(40.0, f32::max);
        let still = self.still(now);
        for (name, p) in &mut self.people {
            if let Some(q) = all.iter().find(|q| q.name == *name) {
                p.there = Some((q.pos, now));
            } else if let Some((at, _)) = p.there.take_if(|(_, t)| now - *t > 0.5) {
                p.out |= still && far(at) < reach;
                p.up = None;
            }
        }
    }

    /// Los nombres de los que se están viendo.
    pub fn in_sight(&self, now: f64) -> Vec<String> {
        self.players.iter().filter(|p| now - p.seen < 3.0 && p.alive).filter_map(|p| p.name.clone()).collect()
    }

    /// Los de la lista que siguen en tu partida o en tu misma sala.
    pub fn in_match<T>(&self, listed: Vec<T>, name: impl Fn(&T) -> &str, me: impl Fn(&T) -> bool) -> Vec<T> {
        let ours = listed.len() <= SHORT || listed.len() <= self.people.len() * 2;
        listed.into_iter().filter(|p| me(p) || self.people.get(name(p)).map_or(ours, |s| !s.out)).collect()
    }

    /// Alguien deja la partida: ha muerto o ya no está. Si tu último golpe fue hace
    /// menos de `credit` segundos, la baja es tuya.
    fn falls(&mut self, now: f64, i: usize, pos: [f32; 3], credit: f64) {
        if let Some(name) = &self.players[i].name {
            self.people.insert(name.clone(), Somebody { out: true, ..Somebody::default() });
        }
        let p = &self.players[i];
        if now - p.mine < credit || now - p.attacked < SURE {
            self.killed(now, pos, i);
        }
    }

    /// Sigues en el mismo sitio: si alguien deja de estar, no es que te hayan
    /// llevado a ti a otra parte.
    fn still(&self, now: f64) -> bool {
        self.me.as_ref().is_some_and(|m| now - m.jumped_at > 2.0 && m.alive)
    }

    /// La partida se está dibujando ahora mismo: ni el menú, ni una pantalla de
    /// carga, ni la descarga de paquetes de un servidor. De espectador no hay
    /// cuerpo propio, pero sí el de los demás.
    pub fn on_screen(&self, now: f64) -> bool {
        let limit = 0.6;
        self.me.as_ref().is_some_and(|m| now - m.seen < limit) || self.players.iter().any(|p| now - p.seen < limit)
    }

    /// Hay un mundo en pantalla y el pack de LeX habla.
    pub fn inside(&self, now: f64) -> bool {
        self.me.as_ref().is_some_and(|m| now - m.seen < 1.5)
    }

    /// Tienes las manos en algo: un clic, una tecla, el botón de picar pulsado.
    pub fn stir(&mut self, now: f64) {
        self.calm.stir(now);
    }

    /// Lo que la mascota necesita saber de ti ahora.
    fn idle(&mut self, now: f64) -> You {
        let Some(m) = &self.me else { return You::default() };
        let (eyes, look) = (m.eyes(), direction(0.0, m.yaw));
        let watched = |p: &Player| {
            let to = sub(p.pos, eyes);
            let far = length(to);
            let ahead = (to[0] * look[0] + to[2] * look[2]) / f32::hypot(to[0], to[2]).max(0.01);
            let there = p.alive && !p.invisible && p.health > 0.0 && now - p.seen < 1.5 && !p.mode.is_some_and(|m| matches!(m, 3 | 6));
            there && (far < NEAR_YOU || far < IN_SIGHT && ahead > 0.8)
        };
        let c = &self.combat;
        let sign = Sign {
            pos: m.pos,
            look: [m.pitch, m.yaw],
            hands: m.sneaking || m.busy,
            fight: c.fight.map_or(-99.0, |f| f.1).max(c.strike_at).max(c.kill.at),
            company: self.players.iter().any(watched),
        };
        You { kills: c.kill.serial, hurt: m.hurt, view: m.turned.map(|_| [m.pitch, m.yaw]), mood: self.calm.see(now, &sign) }
    }

    pub fn click(&mut self, now: f64, total: u64) {
        self.combat.click_at = now;
        self.combat.clicks = total;
    }

    fn unpack(v: f32) -> [Option<u8>; 4] {
        let v = v.max(0.0) as u32;
        std::array::from_fn(|i| ((v >> (4 * i)) & 15).checked_sub(1).map(|m| m as u8).filter(|m| (*m as usize) < MATERIALS.len()))
    }

    /// Un jugador se está dibujando. `look` es lo que el juego sabe de él, las veces
    /// que se mira. Devuelve qué vida enseñar encima.
    pub fn player(&mut self, now: f64, actor: usize, a: &[f32], who: Option<Who>, look: Option<Look>) -> f32 {
        let [local, x, y, z, health, max_health, flags, _yaw, distance, armor, ..] = *a else { return 0.0 };
        let (flags, looked) = (flags as u32, if look.is_some() { now } else { -99.0 });
        let look = look.unwrap_or_default();
        // El muñeco del inventario y la cara de los mapas no son jugadores.
        if actor == 0 || flags & (flag::UI | flag::DOLL | flag::MAP) != 0 || !(x + y + z).is_finite() {
            return 0.0;
        }
        // El juego da la posición de los ojos; aquí todo se cuenta desde los pies.
        let (pos, armor, alive) = ([x, y - EYES, z], Self::unpack(armor), flags & flag::ALIVE != 0);
        if local != 0.0 {
            self.myself(now, actor, pos, health, max_health, flags, armor, look);
            if let Some(m) = &mut self.me {
                (m.first_person, m.sneaking, m.distance) = (flags & flag::FIRST_PERSON != 0, flags & flag::SNEAKING != 0, distance);
            }
            let seen = alive && flags & (flag::FIRST_PERSON | flag::INVISIBLE) == 0;
            return if self.own_plate && seen { channel::plate(health, false, 1) } else { 0.0 };
        }
        self.company = true;
        let invisible = flags & flag::INVISIBLE != 0;
        let mut known = self.players.iter().position(|p| p.actor == actor);
        // El juego vuelve a usar el sitio de quien se ha ido: este es otro.
        if let Some(i) = known.filter(|i| who.is_some() && self.players[*i].who != who) {
            if self.players[i].who.is_some() && self.still(now) {
                self.falls(now, i, self.players[i].pos, CREDIT);
            }
            self.players.remove(i);
            known = None;
        }
        // Lo escrito manda: quien lo escribe suele no mandar la vida de verdad.
        let written = known.and_then(|i| self.players[i].written).map(|h| if self.most <= 10.0 { h * 2.0 } else { h });
        let health = written.unwrap_or(health);
        let Some(i) = known else {
            if self.players.len() < 200 {
                let estimate = if health > 0.0 { health } else { 20.0 };
                self.players.push(Player {
                    actor,
                    who,
                    name: None,
                    seen: now,
                    pos,
                    health,
                    max_health,
                    hurt: look.hurt.unwrap_or(0.0),
                    armor,
                    invisible,
                    alive,
                    estimate,
                    hurt_at: -99.0,
                    real: false,
                    fake: false,
                    mine: -99.0,
                    attacked: -99.0,
                    reached: 0.0,
                    shown: -99.0,
                    missing: None,
                    lines: 1,
                    below: 0,
                    far: distance,
                    written: None,
                    read_at: -99.0,
                    mode: look.mode,
                    looked,
                    gone: None,
                    jumped: None,
                });
            }
            return self.plate_of(self.players.len() - 1);
        };
        let p = &mut self.players[i];
        p.far = distance;
        let gap = now - p.seen;
        let fresh = gap < 1.0;
        let (hurt, dropped) = (look.hurt.unwrap_or(p.hurt), health < p.health - 0.01);
        // El golpe se nota porque se pone rojo o por la vida, según qué llegue antes.
        let struck = fresh && (hurt > p.hurt + 0.5 || dropped) && now - p.hurt_at > 0.25;
        let teleported = fresh && length(sub(pos, p.pos)) > 8.0;
        let dead = (p.alive && !alive) || (p.health > 0.0 && health <= 0.0) || (!p.invisible && invisible && now - p.mine < 1.5);
        let fell = p.outed(look.mode) || (fresh && dead);
        if teleported {
            p.jumped = Some((now, p.pos));
        }
        if (health - p.health).abs() > 0.01 && fresh {
            p.real = true;
            self.sends_health = true;
        }
        // Medio segundo después de un golpe la vida sigue igual: no la manda.
        if !p.real && now - p.hurt_at > 0.5 && now - p.hurt_at < 2.0 {
            p.fake = true;
        }
        if !alive || health <= 0.0 || (p.estimate <= 0.0 && now - p.hurt_at > 4.0) || teleported {
            p.estimate = max_health.max(1.0);
        } else if struck {
            p.estimate = (p.estimate - damage(&armor)).max(1.0);
        } else if now - p.hurt_at > 3.0 {
            p.estimate = (p.estimate + 0.5 * gap.min(0.5) as f32).min(max_health.max(1.0));
        }
        if struck {
            p.hurt_at = now;
        }
        let old = std::mem::replace(&mut p.pos, pos);
        (p.seen, p.health, p.max_health, p.hurt, p.armor, p.invisible, p.alive) = (now, health, max_health, hurt, armor, invisible, alive);
        (p.missing, p.gone, p.looked) = (None, None, p.looked.max(looked));
        if struck {
            self.struck(now, i);
        }
        if fell {
            self.falls(now, i, old, CREDIT);
        }
        self.sees_all |= !self.sees_all && self.behind(i);
        self.plate_of(i)
    }

    /// Los que no se están dibujando, porque no los miras o porque ya no están: el
    /// juego sabe cuál de las dos cosas es.
    pub fn unseen(&mut self, now: f64, look: impl Fn(Who) -> Option<Look>) {
        let mut out = Vec::new();
        // A quien acabas de pegar, siempre; a los demás basta con mirarlos a ratos.
        let wait = |p: &Player| if now - p.mine < CREDIT || now - p.seen < 1.0 { 0.05 } else { 0.25 };
        for (i, p) in self.players.iter_mut().enumerate().filter(|(_, p)| now - p.seen > 0.05 && now - p.looked > wait(p) && p.gone.is_none()) {
            let Some(l) = p.who.and_then(&look) else { continue };
            p.looked = now;
            if !l.here {
                p.gone = Some(now);
                continue;
            }
            if let Some([x, y, z]) = l.eyes {
                let old = std::mem::replace(&mut p.pos, [x, y - EYES, z]);
                if length(sub(p.pos, old)) > 8.0 {
                    p.jumped = Some((now, old));
                }
            }
            let hurt = l.hurt.unwrap_or(p.hurt);
            if hurt > p.hurt + 0.5 {
                p.hurt_at = now;
            }
            p.hurt = hurt;
            if p.outed(l.mode) {
                out.push((i, p.pos));
            }
        }
        for (i, pos) in out {
            self.falls(now, i, pos, CREDIT);
        }
    }

    /// Toca mirar lo que el juego sabe de ese jugador: de cerca siempre, que es donde
    /// se pelea; de lejos basta de vez en cuando.
    fn due(&self, now: f64, actor: usize, far: f32) -> bool {
        far < 9.0 || self.players.iter().find(|p| p.actor == actor).is_none_or(|p| now - p.looked > 0.1)
    }

    /// Toca mirar otra vez lo que pone sobre ese jugador.
    fn unread(&self, now: f64, actor: usize) -> bool {
        self.players.iter().any(|p| p.actor == actor && now - p.read_at > 0.15)
    }

    fn tagged(&mut self, now: f64, actor: usize, tag: Tag) {
        if let Some(p) = self.players.iter_mut().find(|p| p.actor == actor) {
            (p.lines, p.below, p.written, p.read_at) = (tag.lines.max(1), tag.below, tag.health, now);
            self.most = self.most.max(tag.health.unwrap_or(0.0));
        }
    }

    /// Está claramente a tu espalda.
    fn behind(&self, i: usize) -> bool {
        let Some(m) = self.me.as_ref().filter(|m| m.first_person) else { return false };
        let to = sub(self.players[i].pos, m.pos);
        let (look, far) = (direction(m.pitch, m.yaw), length(to));
        far > 4.0 && (to[0] * look[0] + to[1] * look[1] + to[2] * look[2]) / far < -0.5
    }

    fn plate_of(&self, i: usize) -> f32 {
        let p = &self.players[i];
        if !self.plates || !p.alive || p.invisible {
            return 0.0;
        }
        let lines = p.lines + if p.far < BELOW_FROM { p.below } else { 0 };
        if self.told(p) {
            channel::plate(p.health, false, lines)
        } else if self.estimate {
            channel::plate(p.estimate, true, lines)
        } else {
            0.0
        }
    }

    /// Vida que se enseña de un jugador y si es calculada.
    pub fn health_of(&self, p: &Player) -> (f32, bool) {
        if self.told(p) { (p.health, false) } else { (p.estimate, true) }
    }

    /// El servidor dice la vida de ese jugador, o aún no se sabe que no lo haga.
    fn told(&self, p: &Player) -> bool {
        p.written.is_some() || p.real || self.sends_health || !p.fake
    }

    #[allow(clippy::too_many_arguments)]
    fn myself(&mut self, now: f64, actor: usize, pos: [f32; 3], health: f32, max_health: f32, flags: u32, materials: [Option<u8>; 4], look: Look) {
        let alive = flags & flag::ALIVE != 0;
        let fresh = self.me.as_ref().is_some_and(|m| now - m.seen < 2.0);
        // Al conectarse a otro sitio el juego crea tu jugador de nuevo.
        let same = self.me.as_ref().is_some_and(|m| m.actor == actor);
        if !fresh || !same {
            if !same {
                self.new_match();
            }
            self.moved = Some(now);
            self.players.clear();
            self.me = Some(Me {
                actor,
                seen: now,
                since: now,
                pos,
                health,
                max_health,
                alive,
                first_person: false,
                sneaking: false,
                distance: 0.0,
                armor: [None; 4],
                pitch: 0.0,
                yaw: 0.0,
                turned: None,
                speed: 0.0,
                day: 0.0,
                time: 0.0,
                offhand: false,
                busy: false,
                hurt: look.hurt.unwrap_or(0.0),
                hurt_at: -99.0,
                materials,
                jumped_at: -99.0,
                mode: look.mode,
                top: pos[1],
                falling_at: -99.0,
                out_at: -99.0,
                saved: None,
                dying: None,
            });
            return;
        }
        let Some(m) = &mut self.me else { return };
        let hurt = look.hurt.unwrap_or(m.hurt);
        let struck = hurt > m.hurt + 0.5 || health < m.health - 0.01;
        if struck {
            m.hurt_at = now;
        }
        let jump = length(sub(pos, m.pos));
        if jump > 8.0 {
            m.jumped_at = now;
        }
        // Cuánto llevas cayendo sin parar.
        if m.top - m.pos[1] > 8.0 {
            m.falling_at = now;
        }
        if flags & flag::ON_GROUND != 0 || pos[1] > m.pos[1] + 0.01 || jump > 8.0 {
            m.top = pos[1];
        }
        let playing = m.mode.is_none_or(|v| v == PLAYING);
        if playing && look.mode.is_some_and(|v| v != PLAYING) && m.mode.is_some() {
            m.out_at = now;
        }
        m.mode = look.mode.or(m.mode);
        // Muchos servidores no matan a nadie: lo curan y lo dejan de espectador, o lo
        // devuelven a su isla. Se nota de tres maneras. Una: de casi muerto a la vida
        // entera de golpe, y justo después de un daño.
        let whole = alive && health >= max_health - 0.01;
        let cured = m.alive && m.health > 0.0 && m.health <= max_health * 0.55 && whole && now - m.hurt_at < 1.2;
        // Dos: te sacan de la partida al recibir un golpe o al vacío. Al ganar también
        // te sacan, pero acabas de conseguir la última baja.
        let out = now - m.out_at < 0.3 && (now - m.hurt_at < 0.35 || now - m.falling_at < 0.5) && now - self.combat.kill.at > 1.0;
        // Tres: caías al vacío y estás arriba, entero. Una perla hace daño al llegar.
        if playing && jump > 8.0 && pos[1] > m.pos[1] + 4.0 && now - m.falling_at < 0.5 {
            m.saved = Some(now);
        }
        let back = m.saved.is_some_and(|at| now - at > 0.35);
        if back {
            m.saved = None;
        }
        let fell = (cured || out || (back && whole)) && now - self.died > 2.0;
        let died = fell || (m.alive && !alive) || (m.health > 0.0 && health <= 0.0);
        if fell {
            m.dying = Some(now);
        }
        // Se dice cuando ya te han dejado donde te vayan a dejar: si no, el efecto se
        // queda en el fondo del vacío.
        if m.dying.is_some_and(|at| now - at > 0.25) {
            m.dying = None;
            self.combat.fell += 1;
        }
        if died {
            self.died = now;
            self.moved = self.moved.filter(|at| now - at > 1.0);
        }
        // Reaparecer tras morir también es un viaje, pero en la misma partida.
        if jump > 60.0 && now - self.died > 15.0 {
            self.moved = Some(now);
        }
        m.actor = actor;
        (m.seen, m.pos, m.health, m.max_health, m.hurt, m.alive, m.materials) = (now, pos, health, max_health, hurt, alive, materials);
        for (piece, material) in m.armor.iter_mut().zip(materials) {
            *piece = material.map(|material| Piece { material, damage: piece.map_or(0, |p| p.damage) });
        }
        if struck {
            self.combat.combo = 0;
            self.fight(now);
            self.events.push(Event::Hurt);
        }
        if died {
            self.combat.combo = 0;
            self.events.push(Event::Died);
            // Lo que les pase a partir de ahora ya no es cosa tuya.
            for p in &mut self.players {
                p.mine = p.mine.min(now - (CREDIT - 2.0));
            }
        }
    }

    /// Hacia dónde miras, ahora y en el paso anterior. En primera persona el juego lo
    /// pone todo a cero mientras te dibuja, un milisegundo de cada fotograma: los ceros
    /// solo valen si duran, que es cuando de verdad miras justo al sur.
    fn turned(&mut self, now: f64, turn: [f32; 4]) {
        let Some(m) = &mut self.me else { return };
        if turn == [0.0; 4] {
            if now - *m.turned.get_or_insert(-99.0) < BLANK {
                return;
            }
        } else {
            m.turned = Some(now);
        }
        [m.pitch, m.yaw, ..] = turn;
    }

    /// Lo que solo se sabe de ti.
    pub fn local(&mut self, now: f64, a: &[f32]) {
        let [pitch, yaw, first, second, ground, _vertical, day, time, offhand, ..] = *a else { return };
        let Some(m) = self.me.as_mut().filter(|m| now - m.seen < 2.0) else { return };
        if m.turned.is_none() {
            (m.pitch, m.yaw) = (pitch, yaw);
        }
        (m.speed, m.day, m.time) = (ground, day, time);
        m.offhand = offhand > 0.0;
        m.busy = a.get(9).is_some_and(|left| *left > 0.0);
        let (first, second) = (first.max(0.0) as u32, second.max(0.0) as u32);
        let worn = [first % 1024, first / 1024, second % 1024, second / 1024];
        for ((piece, material), damage) in m.armor.iter_mut().zip(m.materials).zip(worn) {
            *piece = material.map(|material| Piece { material, damage: damage as u16 });
        }
    }

    fn fight(&mut self, now: f64) {
        let start = self.combat.fight.filter(|f| now - f.1 < 8.0).map_or(now, |f| f.0);
        self.combat.fight = Some((start, now));
    }

    /// A qué distancia le has dado, si ese golpe es tuyo.
    fn mine(&self, now: f64, i: usize) -> Option<f32> {
        if self.combat.exact {
            let p = &self.players[i];
            return (now - p.attacked <= ANSWER).then_some(p.reached);
        }
        let m = self.me.as_ref().filter(|_| now - self.combat.click_at <= CLICK)?;
        let (eyes, look, p) = (m.eyes(), direction(m.pitch, m.yaw), &self.players[i]);
        let distance = reach(eyes, look, p.pos);
        // Mirando hacia él: con lag puede haberse movido, así que el margen es amplio.
        let to = sub([p.pos[0], p.pos[1] + 1.0, p.pos[2]], eyes);
        let ahead = (to[0] * look[0] + to[1] * look[1] + to[2] * look[2]) / length(to).max(0.1);
        let away = distance > NEAR || (m.first_person && ahead < 0.55 && distance > 1.0);
        (!away).then_some(distance)
    }

    /// Alguien acaba de recibir un golpe.
    fn struck(&mut self, now: f64, i: usize) {
        let Some(distance) = self.mine(now, i) else {
            if let Some((bow, at)) = self.arrows.hits(now, self.players[i].pos) {
                return self.pierced(now, i, bow, at);
            }
            // Se lo ha dado otro después que tú: si cae pronto, aún es de los dos.
            let near = |o: &Player| o.actor != self.players[i].actor && o.alive && now - o.seen < 0.5 && length(sub(o.pos, self.players[i].pos)) < 4.5;
            if self.players.iter().any(near) {
                let p = &mut self.players[i];
                p.mine = p.mine.min(now - (CREDIT - 2.5));
            }
            return;
        };
        let c = &mut self.combat;
        if now - c.hit_at > 8.0 {
            c.hits = 0;
            c.clicks_before = c.clicks.saturating_sub(1);
        }
        c.combo = if now - c.hit_at > 3.0 { 1 } else { c.combo + 1 };
        c.hits += 1;
        c.hit_at = now;
        c.target = Some(self.players[i].actor);
        self.players[i].mine = now;
        // Si el juego cuenta los ataques, este ya se ha visto.
        if !c.exact {
            c.reach = Some((distance, now));
            if let Some(at) = self.me.as_ref().map(|m| seen_at(m, aimed(m, self.players[i].pos))) {
                self.strike(now, i, at);
            }
        }
        self.fight(now);
        self.events.push(Event::Hit);
    }

    /// `by` acaba de atacar a `actor` y le da en `at`: lo dice el juego. Si eres tú, se
    /// ve ya, sin esperar a que el servidor lo cuente.
    pub fn attacked(&mut self, now: f64, by: usize, actor: usize, at: Option<[f32; 3]>) {
        // En un mundo tuyo el servidor está en el mismo juego y también ataca por ti.
        let Some(m) = self.me.as_ref().filter(|m| m.actor == by) else { return };
        self.combat.exact = true;
        let Some(i) = self.players.iter().position(|p| p.actor == actor) else { return };
        let to = at.map(|at| sub(at, m.eyes())).filter(|to| (0.01..8.0).contains(&length(*to)));
        let (way, near) = to.map_or_else(|| aimed(m, self.players[i].pos), |to| (to.map(|v| v / length(to)), length(to)));
        let seen = seen_at(m, (way, near));
        let p = &mut self.players[i];
        (p.attacked, p.reached) = (now, near);
        (self.combat.target, self.combat.reach) = (Some(actor), Some((near, now)));
        self.strike(now, i, seen);
    }

    /// Le ha dado ahí una flecha tuya, de un arco con ese diseño. Se ve como un golpe, pero
    /// ni suma al combo ni suena igual: el juego ya tiene su sonido para eso.
    fn pierced(&mut self, now: f64, i: usize, bow: usize, at: [f32; 3]) {
        self.players[i].mine = now;
        self.combat.target = Some(self.players[i].actor);
        self.show(now, i, ([at[0], at[1] - CHEST, at[2]], 1.0), weapons::hit(Tool::Bow, bow));
        self.fight(now);
        self.events.push(Event::Hit);
    }

    /// El arco que llevas en la mano, por su diseño, y si lo estás tensando.
    pub fn bow(&mut self, now: f64, pulling: bool, bow: Option<usize>) {
        if let Some(m) = self.me.as_ref().filter(|m| now - m.seen < 2.0) {
            self.arrows.pull(now, pulling, bow, m.eyes(), direction(m.pitch, m.yaw));
        }
    }

    /// Un golpe tuyo a ese jugador, con lo que llevas en la mano.
    fn strike(&mut self, now: f64, i: usize, place: ([f32; 3], f32)) {
        if let Some(m) = &self.me {
            sounds::blow(now, m.pos, self.players[i].pos);
        }
        if self.show(now, i, place, weapons::in_hand()) {
            sounds::strike();
        }
    }

    /// Lo enseña, si no acaba de enseñarse otro sobre él.
    fn show(&mut self, now: f64, i: usize, (pos, size): ([f32; 3], f32), look: Option<usize>) -> bool {
        if now - self.players[i].shown < EVERY {
            return false;
        }
        self.players[i].shown = now;
        let c = &mut self.combat;
        (c.strike, c.strike_at) = (Strike { serial: c.strike.serial + 1, pos, size, look }, now);
        self.events.push(Event::Strike);
        true
    }

    fn killed(&mut self, now: f64, mut pos: [f32; 3], i: usize) {
        (self.players[i].mine, self.players[i].attacked) = (-99.0, -99.0);
        // Quien cae al vacío muere muy abajo: se ve por donde cayó, no en el fondo.
        if let Some(m) = &self.me {
            pos[1] = pos[1].max(m.pos[1] - 5.0);
        }
        let c = &mut self.combat;
        c.kills += 1;
        c.best = c.best.max(c.kills);
        c.kill = Kill { serial: c.kill.serial + 1, at: now, pos };
        self.events.push(Event::Kill);
    }

    /// Hace como si hubiera caído un rival en ese punto (para probar efectos).
    pub fn pretend_kill(&mut self, now: f64, offset: [f32; 3]) {
        if let Some(m) = &self.me {
            let pos = std::array::from_fn(|i| m.pos[i] + offset[i]);
            self.combat.kill = Kill { serial: self.combat.kill.serial + 1, at: now, pos };
            self.events.push(Event::Kill);
        }
    }

    /// Y como si hubieras dado un golpe ahí.
    #[cfg(feature = "dev")]
    pub fn pretend_hit(&mut self, offset: [f32; 3]) {
        if let Some(m) = &self.me {
            let pos = std::array::from_fn(|i| m.pos[i] + offset[i]);
            self.combat.strike = Strike { serial: self.combat.strike.serial + 1, pos, size: 1.0, look: weapons::in_hand() };
        }
    }

    /// Una vez por fotograma: quién ha desaparecido.
    pub fn tick(&mut self, now: f64) {
        if self.combat.combo > 0 && now - self.combat.hit_at > 3.0 {
            self.combat.combo = 0;
        }
        let Some(m) = self.me.as_ref().filter(|m| now - m.seen < 0.3) else {
            self.players.retain(|p| now - p.seen < 10.0);
            return;
        };
        let (eyes, look, here) = (m.eyes(), direction(m.pitch, m.yaw), m.pos);
        if let Some(rival) = self.target() {
            sounds::follow(here, rival.pos);
        }
        let (still, sees_all, told, all) = (self.still(now), self.sees_all, self.sends_health, self.players.len());
        // Si se van todos a la vez no es que hayan caído: ha acabado la partida.
        let left: Vec<f64> = self.players.iter().filter_map(|p| p.gone).collect();
        let together = |at: f64| (left.iter().filter(|t| (*t - at).abs() < 0.3).count(), all);
        let mut fallen = Vec::new();
        for (i, p) in self.players.iter_mut().enumerate() {
            if let Some((at, from)) = p.jumped.filter(|j| now - j.0 > 0.35) {
                p.jumped = None;
                if still && !p.pearl(at, told || p.real || p.written.is_some()) {
                    fallen.push((i, from, DOUBT));
                    continue;
                }
            }
            if let Some(at) = p.gone {
                // Quien se aleja mucho también deja de estar.
                let near = f32::hypot(p.pos[0] - here[0], p.pos[2] - here[2]) < 40.0;
                if still && near && now - at > LATE && !matches!(together(at), (3.., _) | (2, 2)) {
                    fallen.push((i, p.pos, CREDIT));
                }
                continue;
            }
            if now - p.seen < 0.12 {
                continue;
            }
            // Si el juego dice que sigue ahí, sigue: no lo miras o lo tapa algo.
            if now - p.looked < 0.3 {
                p.missing = None;
                continue;
            }
            // Detrás de la cámara no se dibuja a nadie: ahí no se sabe nada.
            let to = sub([p.pos[0], p.pos[1] + 0.9, p.pos[2]], eyes);
            let ahead = (to[0] * look[0] + to[1] * look[1] + to[2] * look[2]) / length(to).max(0.1);
            if (ahead < 0.72 && !sees_all) || length(to) > 40.0 {
                p.missing = None;
                continue;
            }
            let since = *p.missing.get_or_insert(now);
            if now - since > 0.25 && still {
                fallen.push((i, p.pos, DOUBT));
            }
        }
        for (i, pos, credit) in fallen {
            self.falls(now, i, pos, credit);
        }
        self.players.retain(|p| (now - p.seen < 10.0 || now - p.looked < 1.0) && p.gone.is_none_or(|t| now - t <= LATE) && p.missing.is_none_or(|t| now - t < 0.3));
    }

    /// Parte de tus clics que han acertado en esta pelea.
    pub fn accuracy(&self, now: f64) -> Option<f32> {
        let c = &self.combat;
        (c.hits > 0 && now - c.hit_at < 8.0).then(|| c.hits as f32 / c.hits.max(c.clicks.saturating_sub(c.clicks_before)) as f32)
    }

    pub fn target(&self) -> Option<&Player> {
        self.combat.target.and_then(|t| self.players.iter().find(|p| p.actor == t))
    }

    /// Distancia desde tus ojos a un jugador.
    pub fn distance_to(&self, p: &Player) -> f32 {
        self.me.as_ref().map_or(0.0, |m| reach(m.eyes(), direction(m.pitch, m.yaw), p.pos))
    }
}

static WORLD: Mutex<Option<World>> = Mutex::new(None);
/// Cosmético puesto en cada ranura: 0 lo que traiga el pack, 1 ninguno, y desde
/// ahí el número del suyo más dos.
pub static EQUIPPED: [AtomicU32; Slot::ALL.len()] = [const { AtomicU32::new(0) }; Slot::ALL.len()];
/// Valores de los módulos para el pack (los bits de 1 + valor).
static VALUES: [[AtomicU32; 4]; channel::value::COUNT] = [const { [const { AtomicU32::new(0) }; 4] }; channel::value::COUNT];

pub fn with<R>(f: impl FnOnce(&mut World) -> R) -> R {
    f(WORLD.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_default())
}

/// Un valor para el pack; `None` = el que traiga el pack.
pub fn set_value(what: u32, v: Option<[f32; 4]>) {
    let v = v.map_or([0.0; 4], |v| v.map(|v| 1.0 + v));
    for (slot, v) in VALUES[what as usize].iter().zip(v) {
        slot.store(v.to_bits(), Ordering::Relaxed);
    }
}

/// Mira hacia dónde miras. No puede ser cuando llama el pack: es justo cuando el
/// juego te está dibujando y lo tiene a cero. Se llama antes de cada fotograma y otra vez
/// cuando el juego va a ponerse con tu mano, que es cuando ya no cambia.
pub fn glance() {
    with(|w| {
        let now = crate::now();
        let me = w.me.as_ref().filter(|m| now - m.seen < 0.5).and_then(|m| Who::of(m.actor));
        if let Some(turn) = me.and_then(parts::turn) {
            w.turned(now, turn);
        }
    });
}

pub fn answer(actor: usize, which: u32, a: &[f32]) -> f32 {
    let index = |i: usize| a.get(i).map_or(usize::MAX, |v| *v as usize);
    match which {
        channel::PLAYER => {
            #[cfg(feature = "dev")]
            if a.first() == Some(&1.0) {
                crate::dev::trace(a);
            } else if a.len() > 8 {
                crate::dev::RAW.lock().unwrap_or_else(|e| e.into_inner()).insert(actor, a.to_vec());
            }
            let flags = a.get(channel::FLAGS).map_or(0, |f| *f as u32);
            let mine = a.first().is_some_and(|l| *l != 0.0) && flags & (flag::UI | flag::DOLL | flag::MAP) == 0;
            let (plate, you) = with(|w| {
                let (now, who) = (crate::now(), Who::of(actor));
                let look = who.filter(|_| mine || w.due(now, actor, a.get(channel::FAR).copied().unwrap_or(0.0))).and_then(parts::look);
                let plate = w.player(now, actor, a, who, look);
                if w.unread(now, actor) {
                    w.tagged(now, actor, tags::of(actor).unwrap_or_default());
                }
                (plate, if mine { w.idle(now) } else { Default::default() })
            });
            if let [_, x, y, z, ..] = *a
                && mine
            {
                super::pet::see(actor, a, [x, y - EYES, z], flags, you);
                super::swirls::see(actor, flags & flag::FIRST_PERSON != 0);
            }
            plate
        }
        channel::LOCAL => {
            // Es tu jugador, y estamos en el hilo del juego que lo prepara.
            unsafe { hands::see(actor) };
            super::effects::see(actor);
            super::crowd::me(actor);
            let bow = (hands::tool() == Some(Tool::Bow)).then(|| weapons::design(Tool::Bow, true));
            with(|w| {
                let now = crate::now();
                w.local(now, a);
                w.bow(now, a.get(9).is_some_and(|left| *left > 0.0), bow);
                w.unseen(now, parts::look);
                w.me.as_ref().map_or(0.0, |m| m.hurt)
            })
        }
        channel::EQUIPPED => {
            #[cfg(feature = "dev")]
            crate::dev::doll(actor);
            // Las armas preguntan por sí mismas, y ellas dicen si están en tu mano.
            if index(1) == 2 {
                let mine = a.get(2).is_some_and(|m| *m != 0.0);
                return Slot::ALL.get(index(0)).and_then(|s| s.tool()).map_or(0.0, |t| weapons::design(t, mine) as f32);
            }
            // Un muñeco que es de otro, como el de quién te ha eliminado, va sin nada
            // tuyo. Los del menú no son de nadie: llevan lo que tienes puesto.
            if actor != 0 && with(|w| w.me.as_ref().is_some_and(|m| crate::now() - m.seen < 60.0 && m.actor != actor)) {
                return 1.0;
            }
            let on = EQUIPPED.get(index(0)).map_or(0, |v| v.load(Ordering::Relaxed));
            // Con otra lista los números no serían los mismos cosméticos.
            if !super::molang::same_list() {
                return 0.0;
            }
            match (index(1), on, Slot::ALL.get(index(0))) {
                (0, 2.., Some(Slot::Trail)) if super::swirls::no_trail() => 1.0,
                // Si el arma lleva su propio golpe, ese.
                (0, _, Some(Slot::Hit)) => with(|w| w.combat.strike.look).map_or(on as f32, |i| i as f32 + 2.0),
                (0, _, _) => on as f32,
                (1, 2.., Some(slot)) => catalog::picture(*slot, on as usize - 2, a.get(2).copied().unwrap_or(0.0)) as f32,
                _ => 0.0,
            }
        }
        channel::VALUE => VALUES.get(index(0)).and_then(|v| v.get(index(1))).map_or(0.0, |v| f32::from_bits(v.load(Ordering::Relaxed))),
        channel::POSE => super::pet::pose(index(0)),
        channel::ARROW => with(|w| match (index(0), a) {
            (0, [_, x, y, z, ..]) => {
                let me = w.me.as_ref().map_or(0, |m| m.actor);
                weapons::arrow(w.arrows.see(crate::now(), actor, [*x, *y, *z], || tags::owned(actor, me))) as f32
            }
            (1, _) => w.arrows.tail(actor),
            _ => 0.0,
        }),
        channel::KILL | channel::HIT => with(|w| {
            let (c, Some(m)) = (&w.combat, &w.me) else { return 0.0 };
            let (serial, pos) = if which == channel::KILL { (c.kill.serial, c.kill.pos) } else { (c.strike.serial, c.strike.pos) };
            match index(0) {
                // Después de la primera nunca vuelve a 0.
                0 => looped(serial),
                // Desde tus ojos, con los ejes del mundo.
                i @ 1..=3 => pos[i - 1] - m.pos[i - 1] - if i == 2 { EYES } else { 0.0 },
                4 if which == channel::KILL => looped(c.fell),
                4 => c.strike.size,
                5 => m.yaw,
                _ => 0.0,
            }
        }),
        _ => 0.0,
    }
}

/// Un número de serie que cabe en lo que pasa por el canal: 0 es que aún no hay.
fn looped(serial: u32) -> f32 {
    serial.checked_sub(1).map_or(0.0, |n| (n % 4095 + 1) as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    /// Mundo de prueba: tú en el origen mirando al sur (+Z).
    struct Stage {
        w: World,
        t: f64,
        clicks: u64,
        /// Se puede mirar lo que el juego sabe de cada uno.
        known: bool,
    }

    #[derive(Clone)]
    struct Peer {
        actor: usize,
        pos: [f32; 3],
        health: f32,
        hurt: f32,
        flags: u32,
        mode: i32,
    }
    impl Peer {
        fn who(&self) -> Who {
            parts::tests::who(self.actor as u32)
        }
        fn look(&self) -> Look {
            Look { here: true, hurt: Some(self.hurt), mode: Some(self.mode), eyes: Some([self.pos[0], self.pos[1] + EYES, self.pos[2]]) }
        }
    }

    fn peer(actor: usize, z: f32) -> Peer {
        Peer { actor, pos: [0.0, 64.0, z], health: 20.0, hurt: 0.0, flags: flag::ALIVE, mode: PLAYING }
    }

    impl Stage {
        fn new() -> Self {
            Stage { w: World::default(), t: 100.0, clicks: 0, known: true }
        }

        fn frame_at(&mut self, yaw: f32, me: &Peer, peers: &[Peer]) -> Vec<f32> {
            self.frame(yaw, me, peers, &[])
        }

        /// `hidden` están en el mundo, pero el juego no los dibuja.
        fn frame(&mut self, yaw: f32, me: &Peer, peers: &[Peer], hidden: &[Peer]) -> Vec<f32> {
            self.t += DT;
            let (t, known, w) = (self.t, self.known, &mut self.w);
            let mut send = |local: f32, p: &Peer| {
                let a = [local, p.pos[0], p.pos[1] + EYES, p.pos[2], p.health, 20.0, p.flags as f32, 0.0, length(sub(p.pos, me.pos)), 0.0, 0.0];
                w.player(t, p.actor, &a, known.then(|| p.who()), known.then(|| p.look()))
            };
            send(1.0, me);
            let out = peers.iter().map(|p| send(0.0, p)).collect();
            // Lo que dice el pack solo vale si no se puede mirar.
            w.local(t, &[0.0, if known { yaw + 180.0 } else { yaw }, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
            if known {
                w.turned(t, [0.0, yaw, 0.0, yaw]);
                // Y así está mientras te dibuja.
                w.turned(t, [0.0; 4]);
            }
            w.unseen(t, |who| Some(peers.iter().chain(hidden).find(|p| p.who() == who).map_or(Look::default(), |p| p.look())));
            w.tick(t);
            out
        }

        fn frames(&mut self, n: usize, me: &Peer, peers: &[Peer]) -> Vec<f32> {
            (0..n).map(|_| self.frame_at(0.0, me, peers)).last().unwrap()
        }

        fn click(&mut self) {
            self.clicks += 1;
            self.w.click(self.t, self.clicks);
        }
    }

    fn me() -> Peer {
        Peer { flags: flag::ALIVE | flag::FIRST_PERSON, ..peer(1, 0.0) }
    }

    #[test]
    fn my_hits_count_and_others_do_not() {
        let mut s = Stage::new();
        let (mut near, mut far) = (peer(2, 3.0), peer(3, 20.0));
        s.frames(10, &me(), &[near.clone(), far.clone()]);
        s.click();
        near.hurt = 10.0;
        far.hurt = 10.0;
        s.frames(3, &me(), &[near.clone(), far.clone()]);
        assert_eq!(s.w.combat.combo, 1);
        assert_eq!(s.w.events, [Event::Strike, Event::Hit]);
        // Se ve delante de su cuerpo, y a la altura a la que miras.
        let strike = s.w.combat.strike;
        assert_eq!((strike.serial, strike.size), (1, 1.0));
        assert!(length(sub(strike.pos, [0.0, 64.0 + EYES - CHEST, 2.5])) < 1e-3, "{strike:?}");
        let (reach, _) = s.w.combat.reach.unwrap();
        // De los ojos al borde de su caja: 3 − 0,3.
        assert!((reach - 2.7).abs() < 0.05, "{reach}");
        // Sin clic reciente, el golpe es de otro.
        near.hurt = 0.0;
        s.frames(60, &me(), &[near.clone(), far.clone()]);
        near.hurt = 10.0;
        s.frames(3, &me(), &[near, far]);
        assert_eq!(s.w.combat.combo, 1);
    }

    /// El juego dice a quién atacas: cada golpe se ve al momento, lo cuente o no el
    /// servidor, y el daño que llega después no lo repite.
    #[test]
    fn every_attack_is_seen_at_once() {
        let mut s = Stage::new();
        let (mut p, other) = (peer(2, 3.0), peer(3, 4.0));
        let at = Some([0.1, 65.0, 2.7]);
        s.frames(10, &me(), &[p.clone(), other.clone()]);
        for n in 1..=5 {
            s.w.attacked(s.t, 1, 2, at);
            assert_eq!(s.w.combat.strike.serial, n);
            // El servidor solo cuenta uno, y tarda en decirlo.
            s.frames(6, &me(), &[p.clone(), other.clone()]);
            p.hurt = if n == 1 { 10.0 } else { (p.hurt - 1.0).max(0.0) };
            s.frames(6, &me(), &[p.clone(), other.clone()]);
            assert_eq!((s.w.combat.strike.serial, s.w.combat.combo, s.w.combat.hits), (n, 1, 1));
        }
        assert_eq!(s.w.events.iter().filter(|e| **e == Event::Strike).count(), 5);
        // Donde le das, un poco hacia ti.
        let (strike, eyes) = (s.w.combat.strike, [0.0, 64.0 + EYES, 0.0]);
        let (to, want) = (sub([strike.pos[0], strike.pos[1] + CHEST * strike.size, strike.pos[2]], eyes), sub(at.unwrap(), eyes));
        assert!((length(want) - length(to) - 0.2).abs() < 1e-3 && (to[0] / to[2] - want[0] / want[2]).abs() < 1e-3, "{to:?}");
        assert!((s.w.combat.reach.unwrap().0 - length(want)).abs() < 1e-4);
        // Con un autoclick, diez por segundo.
        s.frames(60, &me(), &[p.clone(), other.clone()]);
        let before = s.w.combat.strike.serial;
        for _ in 0..60 {
            s.w.attacked(s.t, 1, 2, at);
            s.frames(1, &me(), &[p.clone(), other.clone()]);
        }
        assert!((9..=10).contains(&(s.w.combat.strike.serial - before)), "{}", s.w.combat.strike.serial - before);
        // Lo que hace otro, o a algo que no es un jugador, no se ve.
        let before = s.w.combat.strike.serial;
        s.frames(60, &me(), &[p.clone(), other.clone()]);
        s.w.attacked(s.t, 3, 2, at);
        s.w.attacked(s.t, 1, 44, at);
        s.click();
        p.hurt = 10.0;
        s.frames(5, &me(), &[p, other]);
        assert_eq!((s.w.combat.strike.serial, s.w.combat.hits), (before, 1));
    }

    /// Lo matas de un golpe y el servidor lo quita antes de contarlo.
    /// Una flecha tuya que da a alguien se ve donde le da y la baja es tuya, pero no es un
    /// golpe de los que suman combo.
    #[test]
    fn your_arrows_count_too() {
        let (mut s, me, mut p) = (Stage::new(), me(), peer(2, 12.0));
        s.frames(5, &me, &[p.clone()]);
        // La de otro no es cosa tuya.
        p.hurt = 10.0;
        s.frames(2, &me, &[p.clone()]);
        assert_eq!((s.w.combat.strike.serial, s.w.events.len()), (0, 0));
        p.hurt = 0.0;
        for i in 0..60 {
            s.frames(1, &me, &[p.clone()]);
            s.w.bow(s.t, i < 59, Some(0));
        }
        for z in [1.0, 2.0, 4.0] {
            s.frames(1, &me, &[p.clone()]);
            s.w.arrows.see(s.t, 9, [0.0, 65.4, z], || None);
        }
        p.hurt = 10.0;
        s.frames(1, &me, &[p.clone()]);
        let c = &s.w.combat;
        assert_eq!((c.strike.serial, c.combo, c.target), (1, 0, Some(2)));
        assert!((c.strike.pos[2] - 11.7).abs() < 0.1 && (c.strike.pos[1] + CHEST - 65.4).abs() < 0.2, "{:?}", c.strike);
        assert!(s.w.events.contains(&Event::Strike) && s.w.events.contains(&Event::Hit));
        // Y si cae ahora, es una baja.
        (p.hurt, p.flags, p.health) = (0.0, 0, 0.0);
        s.frames(10, &me, &[p]);
        assert_eq!(s.w.combat.kills, 1);
    }

    #[test]
    fn a_kill_that_the_server_never_counts_as_a_hit() {
        for wait in [2, 200] {
            let (mut s, p) = (Stage::new(), peer(2, 3.0));
            s.frames(10, &me(), &[p.clone()]);
            s.w.attacked(s.t, 1, 2, Some([0.0, 65.0, 2.7]));
            s.frames(wait, &me(), &[p.clone()]);
            s.frames(60, &me(), &[]);
            assert_eq!(s.w.combat.kills, u32::from(wait < 90), "{wait}");
        }
    }

    #[test]
    fn the_look_is_not_lost_while_the_game_draws_you() {
        let mut s = Stage::new();
        let look = |s: &Stage| s.w.me.as_ref().map(|m| (m.pitch, m.yaw)).unwrap();
        s.frame_at(-45.0, &me(), &[]);
        for _ in 0..30 {
            s.frame_at(-45.0, &me(), &[]);
            assert_eq!(look(&s), (0.0, -45.0));
        }
        // Te han puesto mirando justo al sur: se nota en un momento.
        s.frames(4, &me(), &[]);
        assert_eq!(look(&s), (0.0, -45.0));
        s.frames(4, &me(), &[]);
        assert_eq!(look(&s), (0.0, 0.0));
    }

    #[test]
    fn a_combo_ends_when_you_are_hit_or_stop() {
        let mut s = Stage::new();
        let mut p = peer(2, 2.5);
        s.frames(5, &me(), &[p.clone()]);
        for n in 1..=3 {
            s.click();
            p.hurt = 10.0;
            s.frames(2, &me(), &[p.clone()]);
            p.hurt = 0.0;
            s.frames(30, &me(), &[p.clone()]);
            assert_eq!(s.w.combat.combo, n);
        }
        assert_eq!(s.w.accuracy(s.t), Some(1.0));
        let hurt = Peer { hurt: 10.0, health: 17.0, ..me() };
        s.frames(2, &hurt, &[p.clone()]);
        assert_eq!(s.w.combat.combo, 0);
        s.click();
        p.hurt = 10.0;
        s.frames(2, &hurt, &[p.clone()]);
        assert_eq!(s.w.combat.combo, 1);
        s.frames(200, &hurt, &[p]);
        assert_eq!(s.w.combat.combo, 0);
    }

    fn hit(s: &mut Stage, p: &mut Peer) {
        s.click();
        p.hurt = 10.0;
        // Sin poder mirar, solo se nota por la vida.
        p.health -= f32::from(u8::from(!s.known));
        s.frames(2, &me(), &[p.clone()]);
        p.hurt = 0.0;
        s.frames(12, &me(), &[p.clone()]);
    }

    /// Has golpeado a alguien que tienes delante.
    fn fighting(known: bool) -> (Stage, Peer) {
        let (mut s, mut p) = (Stage::new(), peer(2, 3.0));
        s.known = known;
        s.frames(5, &me(), &[p.clone()]);
        hit(&mut s, &mut p);
        assert_eq!(s.w.combat.combo, 1);
        (s, p)
    }

    #[test]
    fn every_way_of_dying_on_a_server_counts_once() {
        for known in [true, false] {
            // Muere de verdad.
            let (mut s, mut p) = fighting(known);
            p.health = 0.0;
            p.flags = 0;
            s.frames(80, &me(), &[p.clone()]);
            s.frames(80, &me(), &[]);
            assert_eq!((s.w.combat.kills, s.w.combat.kill.serial), (1, 1));
            assert_eq!(s.w.combat.kill.pos, [0.0, 64.0, 3.0]);
            // El servidor lo borra.
            let (mut s, _) = fighting(known);
            s.frames(60, &me(), &[]);
            assert_eq!(s.w.combat.kills, 1);
            // Lo manda lejos (reaparece o pasa a espectador).
            let (mut s, mut p) = fighting(known);
            p.pos = [300.0, 90.0, 10.0];
            p.health = 20.0;
            s.frames(60, &me(), &[p]);
            assert_eq!(s.w.combat.kills, 1);
            // La baja se recuerda donde estaba, no donde aparece.
            assert_eq!(s.w.combat.kill.pos, [0.0, 64.0, 3.0]);
        }
        // Lo deja en la partida, pero de espectador.
        let (mut s, mut p) = fighting(true);
        p.mode = 6;
        s.frames(60, &me(), &[p]);
        assert_eq!(s.w.combat.kills, 1);
    }

    /// Lo tiras al vacío y te giras: cae durante segundos, y el juego ya no lo
    /// dibuja cuando muere.
    #[test]
    fn a_long_fall_is_yours_too() {
        let (mut s, mut p) = fighting(true);
        for _ in 0..360 {
            p.pos[1] -= 0.3;
            s.frame(180.0, &me(), &[], &[p.clone()]);
        }
        assert_eq!(s.w.combat.kills, 0);
        for _ in 0..30 {
            s.frame(180.0, &me(), &[], &[]);
        }
        assert_eq!(s.w.combat.kills, 1);
        // Se ve por donde cayó, no allí abajo.
        assert_eq!(s.w.combat.kill.pos, [0.0, 59.0, 3.0]);
    }

    #[test]
    fn a_wall_a_pearl_or_the_end_is_not_a_kill() {
        // Se aleja y se mete detrás de una pared: no se dibuja, pero ahí sigue.
        let (mut s, mut p) = fighting(true);
        for _ in 0..240 {
            p.pos[2] = (p.pos[2] + 0.1).min(12.0);
            s.frame(0.0, &me(), &[], &[p.clone()]);
        }
        s.frames(60, &me(), &[p]);
        assert_eq!(s.w.combat.kills, 0);
        // Se escapa con una perla, que le hace daño al llegar.
        let (mut s, mut p) = fighting(true);
        s.frames(20, &me(), &[p.clone()]);
        (p.pos, p.hurt, p.health) = ([0.0, 70.0, 30.0], 10.0, 15.0);
        s.frames(60, &me(), &[p]);
        assert_eq!(s.w.combat.kills, 0);
        // Acaba la partida y se van todos a la vez.
        let (mut s, p) = fighting(true);
        let all = [p, peer(3, 8.0), peer(4, 9.0)];
        s.frames(5, &me(), &all);
        s.frames(60, &me(), &[]);
        assert_eq!(s.w.combat.kills, 0);
        // Otra criatura ocupa el sitio del que se ha ido: ese sí ha caído.
        let (mut s, _) = fighting(true);
        let other = Peer { pos: [9.0, 64.0, 9.0], ..peer(2, 0.0) };
        let a = [0.0, 9.0, 64.0 + EYES, 9.0, 20.0, 20.0, other.flags as f32, 0.0, 12.0, 0.0, 0.0];
        s.w.player(s.t + DT, 2, &a, Some(parts::tests::who(99)), Some(other.look()));
        assert_eq!((s.w.combat.kills, s.w.players.len()), (1, 1));
    }

    fn fell(s: &Stage) -> (u32, usize) {
        (s.w.combat.fell, s.w.events.iter().filter(|e| **e == Event::Died).count())
    }

    #[test]
    fn a_server_that_makes_you_a_spectator_has_killed_you() {
        let low = Peer { health: 6.0, ..me() };
        let mut s = Stage::new();
        s.frames(5, &me(), &[]);
        s.frames(10, &Peer { hurt: 10.0, ..low.clone() }, &[]);
        assert_eq!(fell(&s), (0, 0));
        s.frames(30, &me(), &[]);
        assert_eq!(fell(&s), (1, 1));
        // Ganar un duelo y volver curado a la sala no es morir.
        let mut s = Stage::new();
        s.frames(5, &me(), &[]);
        s.frames(10, &Peer { hurt: 10.0, ..low.clone() }, &[]);
        s.frames(180, &low, &[]);
        s.frames(30, &me(), &[]);
        assert_eq!(fell(&s), (0, 0));
        // El último golpe te quita más de media vida: solo se nota en que te sacan.
        let mut s = Stage::new();
        s.frames(5, &me(), &[]);
        let out = Peer { hurt: 10.0, mode: 2, ..me() };
        s.frames(30, &out, &[]);
        assert_eq!(fell(&s), (1, 1));
        s.frames(300, &Peer { hurt: 0.0, ..out }, &[]);
        assert_eq!(fell(&s), (1, 1));
        // Te sacan porque has ganado: acabas de conseguir la última baja.
        let (mut s, _) = fighting(true);
        s.frames(15, &me(), &[]);
        assert_eq!(s.w.combat.kills, 1);
        s.frames(30, &Peer { hurt: 10.0, mode: 2, ..me() }, &[]);
        assert_eq!(fell(&s), (0, 0));
    }

    /// Caes de tu isla. `then` es lo que hace el servidor contigo.
    fn void(mode: i32, then: &[(usize, Peer)]) -> Stage {
        let mut s = Stage::new();
        let mut p = Peer { flags: flag::ALIVE | flag::FIRST_PERSON | flag::ON_GROUND, mode, ..me() };
        s.frames(60, &p, &[]);
        p.flags &= !flag::ON_GROUND;
        for i in 0..150 {
            // El juego te mueve veinte veces por segundo, y dibuja sesenta.
            p.pos[1] -= if i % 3 == 0 { 1.2 } else { 0.0 };
            s.frames(1, &p, &[]);
        }
        assert_eq!(fell(&s), (0, 0));
        for (n, now) in then {
            let pos = if now.pos == me().pos { p.pos } else { now.pos };
            s.frames(*n, &Peer { pos, ..now.clone() }, &[]);
        }
        s
    }

    #[test]
    fn the_void_kills_you_too() {
        let up = |health: f32, mode: i32| Peer { pos: [40.0, 90.0, 5.0], health, mode, ..me() };
        // Primero te saca y luego te sube. El efecto espera a que estés arriba.
        let s = void(PLAYING, &[(13, Peer { health: 15.0, mode: 2, ..me() })]);
        assert_eq!(fell(&s), (0, 1));
        let s = void(PLAYING, &[(13, Peer { health: 15.0, mode: 2, ..me() }), (60, up(20.0, 2))]);
        assert_eq!(fell(&s), (1, 1));
        // Todo a la vez.
        assert_eq!(fell(&void(PLAYING, &[(60, up(20.0, 2))])), (1, 1));
        // Te devuelve a tu isla y sigues jugando.
        assert_eq!(fell(&void(PLAYING, &[(60, up(20.0, PLAYING))])), (1, 1));
        // Te salvas con una perla.
        assert_eq!(fell(&void(PLAYING, &[(60, Peer { hurt: 10.0, ..up(15.0, PLAYING) })])), (0, 0));
        // En la sala de espera te suben sin más.
        assert_eq!(fell(&void(2, &[(60, up(20.0, 2))])), (0, 0));
    }

    /// De lejos o pegado a él, el golpe sale entre los dos, dentro de lo que ves y
    /// ocupando en la pantalla más o menos lo mismo.
    #[test]
    fn a_hit_is_always_in_sight() {
        for (x, z) in [(0.0, 3.0), (0.4, 2.0), (0.0, 1.0), (0.3, 0.6), (0.0, 0.2), (1.2, 2.4), (-0.7, 1.1)] {
            for sneak in [0, flag::SNEAKING] {
                let mut s = Stage::new();
                let me = Peer { flags: me().flags | sneak, ..me() };
                let mut p = Peer { pos: [x, 64.0, z], ..peer(2, 0.0) };
                s.frames(5, &me, &[p.clone()]);
                s.click();
                p.hurt = 10.0;
                s.frames(1, &me, &[p.clone()]);
                let (hit, eyes) = (s.w.combat.strike, s.w.me.as_ref().unwrap().eyes());
                assert_eq!(hit.serial, 1, "{x} {z}");
                let to = sub([hit.pos[0], hit.pos[1] + CHEST * hit.size, hit.pos[2]], eyes);
                let (far, body) = (length(to), reach(eyes, to.map(|v| v / length(to)), p.pos));
                assert!(to[2] / far > 0.75, "{x} {z}: a un lado, {to:?}");
                assert!(far < body || body < 0.5, "{x} {z}: dentro del cuerpo, {far} y {body}");
                assert!(hit.size <= 1.0 && (hit.size / far - 1.0 / 2.4).abs() < 0.09, "{x} {z}: {hit:?} a {far}");
            }
        }
    }

    #[test]
    fn a_serial_never_goes_back_to_nothing() {
        assert_eq!([0, 1, 4095, 4096].map(looped), [0.0, 1.0, 4095.0, 1.0]);
    }

    #[test]
    fn losing_sight_or_changing_map_is_not_a_kill() {
        // Te giras: deja de dibujarse, pero sigue vivo.
        for known in [true, false] {
            let (mut s, p) = fighting(known);
            for _ in 0..60 {
                s.frame(180.0, &me(), &[], &[p.clone()]);
            }
            assert_eq!(s.w.combat.kills, 0);
        }
        // Acaba la partida y te llevan a otro sitio.
        let mut s = Stage::new();
        let mut p = peer(2, 3.0);
        s.frames(5, &me(), &[p.clone()]);
        hit(&mut s, &mut p);
        let moved = Peer { pos: [500.0, 70.0, 0.0], ..me() };
        s.frames(60, &moved, &[]);
        assert_eq!(s.w.combat.kills, 0);
        // Muere alguien a quien no has tocado.
        let mut s = Stage::new();
        let mut p = peer(2, 3.0);
        s.frames(5, &me(), &[p.clone()]);
        p.health = 0.0;
        s.frames(20, &me(), &[p]);
        assert_eq!(s.w.combat.kills, 0);
    }

    fn names(all: &[&str]) -> HashSet<String> {
        all.iter().map(|n| n.to_string()).collect()
    }

    #[test]
    fn kills_belong_to_the_match() {
        let mut s = Stage::new();
        let mut p = peer(2, 3.0);
        s.w.listed(names(&["Ana", "Beto", "Caro", "Dani"]));
        s.frames(5, &me(), &[p.clone()]);
        hit(&mut s, &mut p);
        s.frames(60, &me(), &[]);
        assert_eq!((s.w.combat.kills, s.w.combat.best), (1, 1));
        // Mueres y reapareces en la misma partida (Bedwars con cama): siguen.
        s.frames(3, &Peer { health: 0.0, flags: 0, ..me() }, &[]);
        assert!(s.w.events.contains(&Event::Died));
        s.t += 6.0;
        s.w.listed(names(&["Ana", "Caro"]));
        s.frames(5, &me(), &[]);
        assert_eq!(s.w.combat.kills, 1);
        // Entra alguien a media partida.
        s.w.listed(names(&["Ana", "Caro", "Eva"]));
        assert_eq!(s.w.combat.kills, 1);
        // Mientras cambias de partida la lista se queda vacía un momento.
        s.w.listed(names(&[]));
        assert_eq!(s.w.combat.kills, 1);
        // Otra partida, con otra gente.
        s.w.listed(names(&["Eva", "Fran", "Gema"]));
        assert_eq!((s.w.combat.kills, s.w.combat.best), (0, 1));
    }

    /// A quién enseña la lista, con una lista del juego de `total` personas.
    fn shown(s: &Stage, total: usize) -> Vec<String> {
        let mut all: Vec<String> = ["Yo", "Ana", "Beto", "Caro"].iter().map(|n| n.to_string()).collect();
        all.extend((all.len()..total).map(|i| format!("otro{i}")));
        s.w.in_match(all, |n| n, |n| n == "Yo")
    }

    #[test]
    fn the_list_has_only_your_match_and_the_living() {
        let mut s = Stage::new();
        let mut all = [peer(2, 5.0), peer(3, 6.0), peer(4, 7.0)];
        all[1].pos[0] = 3.0;
        all[2].pos[0] = -3.0;
        let seconds = |s: &mut Stage, n: usize, all: &[Peer]| {
            for _ in 0..n {
                s.frames(60, &me(), all);
                for (p, name) in s.w.players.iter_mut().map(|p| (p.actor, p)).map(|(a, p)| (p, ["Ana", "Beto", "Caro"][a - 2])) {
                    p.name = Some(name.into());
                }
                s.w.around(s.t, None);
            }
        };
        seconds(&mut s, 5, &all);
        // El servidor manda a sus 300 jugadores: solo salen los que están contigo.
        assert_eq!(shown(&s, 300), ["Yo", "Ana", "Beto", "Caro"]);
        // Una lista corta es la de la partida, aunque a alguno no lo hayas visto.
        assert_eq!(shown(&s, 5).len(), 5);
        // Beto muere y deja de salir, aunque el juego lo siga listando.
        all[1].health = 0.0;
        all[1].flags = 0;
        seconds(&mut s, 2, &all);
        assert_eq!(shown(&s, 300), ["Yo", "Ana", "Caro"]);
        assert_eq!(shown(&s, 5), ["Yo", "Ana", "Caro", "otro4"]);
        // Reaparece (Bedwars con cama): vuelve a la lista.
        (all[1].health, all[1].flags) = (20.0, flag::ALIVE);
        seconds(&mut s, 4, &all);
        assert_eq!(shown(&s, 300), ["Yo", "Ana", "Beto", "Caro"]);
        // Caro se va de la partida estando a la vista.
        seconds(&mut s, 2, &all[..2]);
        assert_eq!(shown(&s, 300), ["Yo", "Ana", "Beto"]);
    }

    #[test]
    fn the_dead_leave_the_list_even_if_nobody_saw_it() {
        let mut s = Stage::new();
        let one = |name: &str, x: f32, mode: i32| Present { name: name.into(), mode: Some(mode), pos: [x, 64.0, 0.0] };
        let seconds = |s: &mut Stage, n: usize, all: &[Present]| {
            for _ in 0..n {
                s.frames(60, &me(), &[]);
                s.w.around(s.t, Some(all));
            }
        };
        // Están todos detrás de ti: no se dibuja a ninguno.
        let (ana, beto, caro) = (one("Ana", 60.0, PLAYING), one("Beto", 9.0, PLAYING), one("Caro", 48.0, PLAYING));
        seconds(&mut s, 5, &[ana.clone(), beto.clone(), caro.clone()]);
        assert_eq!(shown(&s, 4), ["Yo", "Ana", "Beto", "Caro"]);
        // A Beto lo quitan de en medio; Caro pasa a espectador.
        seconds(&mut s, 1, &[ana.clone(), one("Caro", 48.0, 2)]);
        assert_eq!(shown(&s, 4), ["Yo", "Ana", "Caro"]);
        seconds(&mut s, 2, &[ana.clone(), one("Caro", 48.0, 2)]);
        assert_eq!(shown(&s, 4), ["Yo", "Ana"]);
        // Reaparecen: vuelven a la lista al rato, no en el momento.
        seconds(&mut s, 2, &[ana.clone(), beto.clone(), caro.clone()]);
        assert_eq!(shown(&s, 4), ["Yo", "Ana"]);
        seconds(&mut s, 3, &[ana.clone(), beto.clone(), caro.clone()]);
        assert_eq!(shown(&s, 4), ["Yo", "Ana", "Beto", "Caro"]);
        // Ana era la que más lejos estaba: puede que solo se haya alejado más.
        seconds(&mut s, 2, &[beto.clone(), caro.clone()]);
        assert_eq!(shown(&s, 4), ["Yo", "Ana", "Beto", "Caro"]);
        // Tú viajas: no es que hayan caído todos.
        for _ in 0..3 {
            s.frames(60, &Peer { pos: [0.0, 300.0, 900.0], ..me() }, &[]);
            s.w.around(s.t, Some(&[]));
        }
        assert_eq!(shown(&s, 4), ["Yo", "Ana", "Beto", "Caro"]);
    }

    #[test]
    fn a_new_match_is_noticed_even_if_the_server_lists_everyone() {
        let mut s = Stage::new();
        let everyone = || (0..200).map(|i| format!("j{i}")).collect::<HashSet<_>>();
        let play = |s: &mut Stage, me: &Peer, first: usize| {
            for _ in 0..4 {
                let all: Vec<Peer> = (0..4).map(|i| Peer { pos: [me.pos[0] + i as f32, me.pos[1], me.pos[2] + 5.0], ..peer(10 + first + i, 0.0) }).collect();
                s.frames(60, me, &all);
                for p in &mut s.w.players {
                    p.name = Some(format!("j{}", p.actor));
                }
                s.w.listed(everyone());
                s.w.around(s.t, None);
            }
        };
        play(&mut s, &me(), 0);
        s.w.combat.kills = 3;
        s.w.combat.best = 3;
        // Mueres y reapareces lejos, con gente a la que aún no habías visto.
        s.frames(3, &Peer { health: 0.0, flags: 0, ..me() }, &[]);
        let far = Peer { pos: [90.0, 64.0, 0.0], ..me() };
        play(&mut s, &far, 20);
        assert_eq!(s.w.combat.kills, 3);
        // Vas a otra partida: pantalla de carga y otra gente.
        s.t += 6.0;
        play(&mut s, &me(), 40);
        assert_eq!((s.w.combat.kills, s.w.combat.best), (0, 3));
        // Pausar y volver con los mismos no la reinicia.
        s.w.combat.kills = 2;
        s.t += 20.0;
        play(&mut s, &me(), 40);
        assert_eq!(s.w.combat.kills, 2);
    }

    #[test]
    fn another_server_is_another_match() {
        let mut s = Stage::new();
        let mut p = peer(2, 3.0);
        s.frames(5, &me(), &[p.clone()]);
        hit(&mut s, &mut p);
        s.frames(60, &me(), &[]);
        assert_eq!(s.w.combat.kills, 1);
        s.frames(5, &Peer { actor: 77, ..me() }, &[]);
        assert_eq!((s.w.combat.kills, s.w.combat.best), (0, 1));
        assert!(!s.w.company);
    }

    #[test]
    fn the_health_written_under_the_name_is_the_real_one() {
        let mut s = Stage::new();
        let p = peer(2, 3.0);
        s.frames(5, &me(), &[p.clone()]);
        let write = |s: &mut Stage, health: f32, lines: u8| s.w.tagged(s.t, 2, Tag { lines: 1, below: lines - 1, health: Some(health) });
        // El juego dice siempre 20: vale lo que está escrito.
        write(&mut s, 20.0, 2);
        assert_eq!(s.frames(1, &me(), &[p.clone()]), [channel::plate(20.0, false, 2)]);
        write(&mut s, 7.0, 2);
        assert_eq!(s.frames(1, &me(), &[p.clone()]), [channel::plate(7.0, false, 2)]);
        assert!(s.w.players[0].hurt_at > 0.0, "también cuenta como golpe");
        // De lejos el juego quita esa línea, y los corazones bajan con ella.
        let far = peer(2, 14.0);
        assert_eq!(s.frames(1, &me(), &[far]), [channel::plate(7.0, false, 1)]);
        // Otro servidor los cuenta en corazones enteros.
        let mut s = Stage::new();
        s.frames(5, &me(), &[p.clone()]);
        write(&mut s, 10.0, 1);
        assert_eq!(s.frames(1, &me(), &[p.clone()]), [channel::plate(20.0, false, 1)]);
        write(&mut s, 3.0, 1);
        assert_eq!(s.frames(1, &me(), &[p.clone()]), [channel::plate(6.0, false, 1)]);
    }

    #[test]
    fn health_is_estimated_only_when_the_server_hides_it() {
        // El servidor la manda.
        let mut s = Stage::new();
        let mut p = peer(2, 3.0);
        assert_eq!(s.frames(5, &me(), &[p.clone()]), [21.0]);
        p.health = 13.0;
        p.hurt = 10.0;
        assert_eq!(s.frames(5, &me(), &[p.clone()]), [14.0]);
        // No la manda: siempre dice 20 y se calcula.
        let mut s = Stage::new();
        let mut p = peer(2, 3.0);
        s.frames(5, &me(), &[p.clone()]);
        p.hurt = 10.0;
        s.frames(2, &me(), &[p.clone()]);
        p.hurt = 0.0;
        assert_eq!(s.frames(40, &me(), &[p.clone()]), [channel::plate(13.0, true, 1)]);
        // Se recupera con el tiempo.
        let later = s.frames(60 * 20, &me(), &[p.clone()]);
        assert_eq!(later, [channel::plate(20.0, true, 1)]);
        s.w.estimate = false;
        assert_eq!(s.frames(1, &me(), &[p.clone()]), [0.0]);
        s.w.plates = false;
        assert_eq!(s.frames(1, &me(), &[p]), [0.0]);
    }

    #[test]
    fn the_inventory_doll_is_not_a_player() {
        let mut s = Stage::new();
        let doll = Peer { actor: 0, flags: flag::UI | flag::ALIVE, ..peer(0, 1.0) };
        s.frames(5, &me(), &[doll]);
        assert!(s.w.players.is_empty() && !s.w.company);
    }

    #[test]
    fn armor_and_wear_are_unpacked() {
        let mut w = World::default();
        // Casco de cuero, peto de netherita, sin pantalón, botas de cobre.
        let armor = 1.0 + 8.0 * 16.0 + 9.0 * 4096.0;
        w.player(1.0, 1, &[1.0, 0.0, 0.0, 0.0, 20.0, 20.0, flag::ALIVE as f32, 0.0, 0.0, armor, 0.0], None, None);
        w.local(1.0, &[0.0, 0.0, 12.0 + 300.0 * 1024.0, 7.0 * 1024.0, 0.0, 0.0, 0.0, 0.0, 1.0]);
        let m = w.me.unwrap();
        assert!(m.offhand);
        assert_eq!(m.armor, [Some(Piece { material: 0, damage: 12 }), Some(Piece { material: 7, damage: 300 }), None, Some(Piece { material: 8, damage: 7 })]);
    }

    #[test]
    fn reach_goes_to_the_edge_of_the_box() {
        let eyes = [0.0, 65.62, 0.0];
        assert!((reach(eyes, direction(0.0, 0.0), [0.0, 64.0, 3.5]) - 3.2).abs() < 1e-3);
        // 90° es el oeste, −X.
        assert!((reach(eyes, direction(0.0, 90.0), [-2.0, 64.0, 0.0]) - 1.7).abs() < 1e-3);
        // Mirando a otro lado, el punto más cercano.
        assert!((reach(eyes, direction(0.0, 180.0), [0.0, 64.0, 3.5]) - 3.2).abs() < 1e-3);
    }
}
