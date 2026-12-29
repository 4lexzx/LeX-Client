//! El mundo visto por el pack: dónde está cada jugador, su vida y sus golpes.
//!
//! El pack informa de cada jugador en cada fotograma. Con eso se sabe a quién
//! has golpeado, desde qué distancia, cuándo cae y cuánta vida le queda aunque
//! el servidor no la diga. No depende de nada que el servidor pueda cambiar.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

use lex_core::channel::{self, flag};
use lex_cosmetics::catalog::{self, Slot};
use lex_ui::hud::{MATERIALS, Piece};

use super::tags::Tag;

#[derive(Clone, Debug)]
pub struct Player {
    pub actor: usize,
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
    pub pitch: f32,
    pub yaw: f32,
    pub speed: f32,
    pub day: f32,
    pub time: f32,
    /// Lleva algo en la otra mano.
    pub offhand: bool,
    hurt: f32,
    /// Tu último daño.
    hurt_at: f64,
    materials: [Option<u8>; 4],
    jumped_at: f64,
}

/// Alguien de tu partida.
#[derive(Clone, Copy, Debug, Default)]
struct Somebody {
    /// Ha muerto o se ha ido.
    out: bool,
    /// Desde cuándo se le ve en pie.
    up: Option<f64>,
}

/// Cosas que acaban de pasar, para sonidos y avisos.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// Le has dado a alguien.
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
    /// Tu último golpe que ha hecho daño.
    pub strike: Kill,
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
}

/// Un golpe cuenta como tuyo si acababas de hacer clic, con margen para el ping.
const CLICK: f64 = 0.7;
/// Alcance máximo razonable: con lag, el rival se ve más lejos de lo que está.
const NEAR: f32 = 7.0;
/// Una lista así de corta es la de tu partida, no la de todo el servidor.
const SHORT: usize = 24;
/// Si muere en este tiempo tras tu golpe, la baja es tuya.
const CREDIT: f64 = 5.0;
const EYES: f32 = 1.62;
/// El juego enseña el marcador que va bajo el nombre desde más cerca que esto.
const BELOW_FROM: f32 = 9.95;

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn length(v: [f32; 3]) -> f32 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

/// Dirección de la vista. En el juego 0° es el sur (+Z) y 90° el oeste (−X).
fn direction(pitch: f32, yaw: f32) -> [f32; 3] {
    let (p, y) = (pitch.to_radians(), yaw.to_radians());
    [-y.sin() * p.cos(), -p.sin(), y.cos() * p.cos()]
}

/// Distancia desde los ojos hasta la caja de un jugador: por donde pasa la
/// mira o, si pasa al lado, el punto más cercano.
pub fn reach(eyes: [f32; 3], look: [f32; 3], feet: [f32; 3]) -> f32 {
    let (low, high) = ([feet[0] - 0.3, feet[1], feet[2] - 0.3], [feet[0] + 0.3, feet[1] + 1.8, feet[2] + 0.3]);
    let (mut near, mut far) = (0.0f32, f32::MAX);
    for i in 0..3 {
        let inv = 1.0 / if look[i].abs() < 1e-6 { 1e-6 } else { look[i] };
        let (a, b) = ((low[i] - eyes[i]) * inv, (high[i] - eyes[i]) * inv);
        near = near.max(a.min(b));
        far = far.min(a.max(b));
    }
    if near <= far && far < 1e6 {
        return near;
    }
    let closest: [f32; 3] = std::array::from_fn(|i| eyes[i].clamp(low[i], high[i]));
    length(sub(closest, eyes))
}

/// Daño que hace un golpe normal a quien lleva esta armadura.
fn damage(armor: &[Option<u8>; 4]) -> f32 {
    let weight = [0.08, 0.24, 0.20, 0.08];
    let kept: f32 = armor.iter().zip(weight).filter_map(|(m, w)| m.map(|m| if matches!(MATERIALS.get(m as usize), Some(&"diamante" | &"netherita")) { w * 1.33 } else { w })).sum();
    7.0 * (1.0 - kept)
}

impl Default for Combat {
    fn default() -> Self {
        Combat { combo: 0, reach: None, hit_at: -99.0, fight: None, kills: 0, best: 0, kill: Kill::default(), strike: Kill::default(), fell: 0, target: None, hits: 0, clicks_before: 0, clicks: 0, click_at: -99.0 }
    }
}

impl Default for World {
    fn default() -> Self {
        World { players: Vec::new(), me: None, combat: Combat::default(), events: Vec::new(), plates: true, own_plate: false, estimate: true, company: false, sends_health: false, most: 0.0, roster: HashSet::new(), people: HashMap::new(), moved: None, died: -99.0, sees_all: false }
    }
}

impl World {
    /// Otra partida: las bajas empiezan de cero. El récord se queda.
    fn new_match(&mut self) {
        let c = &self.combat;
        // Los números de serie siguen: si volvieran atrás saltarían efectos solos.
        let kept = |k: Kill| Kill { serial: k.serial, ..Kill::default() };
        self.combat = Combat { best: c.best, clicks: c.clicks, kill: kept(c.kill), strike: kept(c.strike), fell: c.fell, ..Combat::default() };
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
    /// solo cuenta la gente que tienes alrededor después de viajar.
    pub fn around(&mut self, now: f64) {
        let near: Vec<(String, bool)> = self.players.iter().filter(|p| now - p.seen < 0.5).filter_map(|p| Some((p.name.clone()?, p.alive && !p.invisible && p.health > 0.0))).collect();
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
                let p = self.people.entry(name).or_default();
                p.up = up.then(|| p.up.unwrap_or(now));
                // Quien vuelve a estar en pie un rato sigue en la partida.
                p.out &= !p.up.is_some_and(|t| now - t > 2.5);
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

    /// Alguien deja la partida: ha muerto o ya no está.
    fn leaves(&mut self, i: usize) {
        if let Some(name) = &self.players[i].name {
            self.people.insert(name.clone(), Somebody { out: true, up: None });
        }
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

    pub fn click(&mut self, now: f64, total: u64) {
        self.combat.click_at = now;
        self.combat.clicks = total;
    }

    fn unpack(v: f32) -> [Option<u8>; 4] {
        let v = v.max(0.0) as u32;
        std::array::from_fn(|i| ((v >> (4 * i)) & 15).checked_sub(1).map(|m| m as u8).filter(|m| (*m as usize) < MATERIALS.len()))
    }

    /// Un jugador se está dibujando. Devuelve qué vida enseñar sobre él.
    pub fn player(&mut self, now: f64, actor: usize, a: &[f32]) -> f32 {
        let [local, x, y, z, health, max_health, hurt, flags, _yaw, distance, armor, ..] = *a else { return 0.0 };
        let flags = flags as u32;
        // El muñeco del inventario y la cara de los mapas no son jugadores.
        if actor == 0 || flags & (flag::UI | flag::DOLL | flag::MAP) != 0 || !(x + y + z).is_finite() {
            return 0.0;
        }
        // El juego da la posición de los ojos; aquí todo se cuenta desde los pies.
        let (pos, armor, alive) = ([x, y - EYES, z], Self::unpack(armor), flags & flag::ALIVE != 0);
        if local != 0.0 {
            self.myself(now, actor, pos, health, max_health, hurt, alive, armor);
            if let Some(m) = &mut self.me {
                (m.first_person, m.sneaking, m.distance) = (flags & flag::FIRST_PERSON != 0, flags & flag::SNEAKING != 0, distance);
            }
            let seen = alive && flags & (flag::FIRST_PERSON | flag::INVISIBLE) == 0;
            return if self.own_plate && seen { channel::plate(health, false, 1) } else { 0.0 };
        }
        self.company = true;
        let invisible = flags & flag::INVISIBLE != 0;
        let known = self.players.iter().position(|p| p.actor == actor);
        // Lo escrito manda: quien lo escribe suele no mandar la vida de verdad.
        let written = known.and_then(|i| self.players[i].written).map(|h| if self.most <= 10.0 { h * 2.0 } else { h });
        let health = written.unwrap_or(health);
        let Some(i) = known else {
            if self.players.len() < 200 {
                let estimate = if health > 0.0 { health } else { 20.0 };
                self.players.push(Player { actor, name: None, seen: now, pos, health, max_health, hurt, armor, invisible, alive, estimate, hurt_at: -99.0, real: false, fake: false, mine: -99.0, missing: None, lines: 1, below: 0, far: distance, written: None, read_at: -99.0 });
            }
            return self.plate_of(self.players.len() - 1);
        };
        let p = &mut self.players[i];
        p.far = distance;
        let gap = now - p.seen;
        let fresh = gap < 1.0;
        let dropped = health < p.health - 0.01;
        // El golpe se nota por el brillo o por la vida, según qué llegue antes.
        let struck = fresh && (hurt > p.hurt + 0.5 || dropped) && now - p.hurt_at > 0.25;
        let teleported = fresh && length(sub(pos, p.pos)) > 8.0;
        let fell = fresh && ((p.alive && !alive) || (p.health > 0.0 && health <= 0.0) || (!p.invisible && invisible && now - p.mine < 1.5) || (teleported && now - p.mine < 2.5));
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
        (p.seen, p.health, p.max_health, p.hurt, p.armor, p.invisible, p.alive, p.missing) = (now, health, max_health, hurt, armor, invisible, alive, None);
        if struck {
            self.struck(now, i);
        }
        if fell {
            self.leaves(i);
            if now - self.players[i].mine < CREDIT {
                self.killed(now, old, i);
            }
        }
        self.sees_all |= !self.sees_all && self.behind(i);
        self.plate_of(i)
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
    fn myself(&mut self, now: f64, actor: usize, pos: [f32; 3], health: f32, max_health: f32, hurt: f32, alive: bool, materials: [Option<u8>; 4]) {
        let fresh = self.me.as_ref().is_some_and(|m| now - m.seen < 2.0);
        // Al conectarse a otro sitio el juego crea tu jugador de nuevo.
        let same = self.me.as_ref().is_some_and(|m| m.actor == actor);
        if !fresh || !same {
            if !same {
                self.new_match();
            }
            self.moved = Some(now);
            self.players.clear();
            self.me = Some(Me { actor, seen: now, since: now, pos, health, max_health, alive, first_person: false, sneaking: false, distance: 0.0, armor: [None; 4], pitch: 0.0, yaw: 0.0, speed: 0.0, day: 0.0, time: 0.0, offhand: false, hurt, hurt_at: -99.0, materials, jumped_at: -99.0 });
            return;
        }
        let Some(m) = &mut self.me else { return };
        let struck = hurt > m.hurt + 0.5 || health < m.health - 0.01;
        if struck {
            m.hurt_at = now;
        }
        // De casi muerto a la vida entera de golpe y justo después de un daño.
        let fell = alive && m.alive && m.health > 0.0 && m.health <= max_health * 0.55 && health >= max_health - 0.01 && now - m.hurt_at < 1.2;
        let died = fell || (m.alive && !alive) || (m.health > 0.0 && health <= 0.0);
        let jump = length(sub(pos, m.pos));
        if jump > 8.0 {
            m.jumped_at = now;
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
        if fell {
            self.combat.fell += 1;
        }
        if died {
            self.died = now;
            self.combat.combo = 0;
            self.events.push(Event::Died);
        }
    }

    /// Lo que solo se sabe de ti.
    pub fn local(&mut self, now: f64, a: &[f32]) {
        let [pitch, yaw, first, second, ground, _vertical, day, time, offhand, ..] = *a else { return };
        let Some(m) = self.me.as_mut().filter(|m| now - m.seen < 2.0) else { return };
        (m.pitch, m.yaw, m.speed, m.day, m.time) = (pitch, yaw, ground, day, time);
        m.offhand = offhand > 0.0;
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

    /// Alguien acaba de recibir un golpe: ¿ha sido tuyo?
    fn struck(&mut self, now: f64, i: usize) {
        let Some(m) = &self.me else { return };
        if now - self.combat.click_at > CLICK {
            return;
        }
        let eyes = [m.pos[0], m.pos[1] + EYES, m.pos[2]];
        let look = direction(m.pitch, m.yaw);
        let p = &self.players[i];
        let distance = reach(eyes, look, p.pos);
        if distance > NEAR {
            return;
        }
        // Mirando hacia él: con lag puede haberse movido, así que el margen es amplio.
        let to = sub([p.pos[0], p.pos[1] + 1.0, p.pos[2]], eyes);
        let ahead = (to[0] * look[0] + to[1] * look[1] + to[2] * look[2]) / length(to).max(0.1);
        if m.first_person && ahead < 0.55 && distance > 1.0 {
            return;
        }
        let c = &mut self.combat;
        if now - c.hit_at > 8.0 {
            c.hits = 0;
            c.clicks_before = c.clicks.saturating_sub(1);
        }
        c.combo = if now - c.hit_at > 3.0 { 1 } else { c.combo + 1 };
        c.hits += 1;
        c.hit_at = now;
        c.reach = Some((distance, now));
        c.target = Some(p.actor);
        self.players[i].mine = now;
        self.combat.strike = Kill { serial: self.combat.strike.serial + 1, at: now, pos: self.players[i].pos };
        self.fight(now);
        self.events.push(Event::Hit);
    }

    fn killed(&mut self, now: f64, pos: [f32; 3], i: usize) {
        self.players[i].mine = -99.0;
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

    /// Una vez por fotograma: quién ha desaparecido.
    pub fn tick(&mut self, now: f64) {
        if self.combat.combo > 0 && now - self.combat.hit_at > 3.0 {
            self.combat.combo = 0;
        }
        let Some(m) = self.me.as_ref().filter(|m| now - m.seen < 0.3) else {
            self.players.retain(|p| now - p.seen < 10.0);
            return;
        };
        let (eyes, look) = ([m.pos[0], m.pos[1] + EYES, m.pos[2]], direction(m.pitch, m.yaw));
        // Si tú también has saltado de sitio, es un cambio de mapa y no una baja.
        let still = now - m.jumped_at > 2.0 && m.alive;
        let (mut fallen, sees_all) = (Vec::new(), self.sees_all);
        for (i, p) in self.players.iter_mut().enumerate() {
            if now - p.seen < 0.12 {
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
                fallen.push((i, p.pos));
            }
        }
        for (i, pos) in fallen {
            self.leaves(i);
            if now - self.players[i].mine < CREDIT {
                self.killed(now, pos, i);
            }
        }
        self.players.retain(|p| now - p.seen < 10.0 && p.missing.is_none_or(|t| now - t < 0.3));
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
        self.me.as_ref().map_or(0.0, |m| reach([m.pos[0], m.pos[1] + EYES, m.pos[2]], direction(m.pitch, m.yaw), p.pos))
    }
}

static WORLD: Mutex<Option<World>> = Mutex::new(None);
/// Cosmético puesto en cada ranura: 0 lo que traiga el pack, 1 ninguno, y desde
/// ahí el número del suyo más dos.
pub static EQUIPPED: [AtomicU32; 16] = [const { AtomicU32::new(0) }; 16];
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
            let plate = with(|w| {
                let now = crate::now();
                let plate = w.player(now, actor, a);
                if w.unread(now, actor) {
                    w.tagged(now, actor, super::tags::of(actor).unwrap_or_default());
                }
                (plate, w.combat.kill.serial)
            });
            if let [local, x, y, z, .., ] = *a
                && local != 0.0
            {
                let flags = a.get(7).map_or(0, |f| *f as u32);
                if flags & (flag::UI | flag::DOLL | flag::MAP) == 0 {
                    super::pet::see(actor, a, [x, y - EYES, z], flags, plate.1);
                }
            }
            plate.0
        }
        channel::LOCAL => {
            // Es tu jugador, y estamos en el hilo del juego que lo prepara.
            unsafe { super::hands::see(actor) };
            super::effects::see(actor);
            super::crowd::me(actor);
            with(|w| w.local(crate::now(), a));
            0.0
        }
        channel::EQUIPPED => {
            let on = EQUIPPED.get(index(0)).map_or(0, |v| v.load(Ordering::Relaxed));
            // Con otra lista los números no serían los mismos cosméticos.
            if !super::molang::same_list() {
                return 0.0;
            }
            match (index(1), on, Slot::ALL.get(index(0))) {
                (0, _, _) => on as f32,
                (1, 2.., Some(slot)) => catalog::picture(*slot, on as usize - 2, a.get(2).copied().unwrap_or(0.0)) as f32,
                _ => 0.0,
            }
        }
        channel::VALUE => VALUES.get(index(0)).and_then(|v| v.get(index(1))).map_or(0.0, |v| f32::from_bits(v.load(Ordering::Relaxed))),
        channel::POSE => super::pet::pose(index(0)),
        channel::KILL | channel::HIT => with(|w| {
            let k = if which == channel::KILL { w.combat.kill } else { w.combat.strike };
            let Some(m) = &w.me else { return 0.0 };
            match index(0) {
                // Después de la primera nunca vuelve a 0.
                0 => looped(k.serial),
                // Los pies del rival desde tus ojos, con los ejes del mundo.
                i @ 1..=3 => k.pos[i - 1] - m.pos[i - 1] - if i == 2 { EYES } else { 0.0 },
                4 if which == channel::KILL => looped(w.combat.fell),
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
    }

    #[derive(Clone)]
    struct Peer {
        actor: usize,
        pos: [f32; 3],
        health: f32,
        hurt: f32,
        flags: u32,
    }

    fn peer(actor: usize, z: f32) -> Peer {
        Peer { actor, pos: [0.0, 64.0, z], health: 20.0, hurt: 0.0, flags: flag::ALIVE }
    }

    impl Stage {
        fn new() -> Self {
            Stage { w: World::default(), t: 100.0, clicks: 0 }
        }

        fn frame_at(&mut self, yaw: f32, me: &Peer, peers: &[Peer]) -> Vec<f32> {
            self.t += DT;
            let send = |local: f32, p: &Peer| [local, p.pos[0], p.pos[1] + EYES, p.pos[2], p.health, 20.0, p.hurt, p.flags as f32, 0.0, length(sub(p.pos, me.pos)), 0.0, 0.0];
            self.w.player(self.t, me.actor, &send(1.0, me));
            self.w.local(self.t, &[0.0, yaw, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
            let out = peers.iter().map(|p| self.w.player(self.t, p.actor, &send(0.0, p))).collect();
            self.w.tick(self.t);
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
        assert_eq!(s.w.events, [Event::Hit]);
        assert_eq!((s.w.combat.strike.serial, s.w.combat.strike.pos), (1, [0.0, 64.0, 3.0]));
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
        s.frames(2, &me(), &[p.clone()]);
        p.hurt = 0.0;
        s.frames(12, &me(), &[p.clone()]);
    }

    #[test]
    fn every_way_of_dying_on_a_server_counts_once() {
        // Muere de verdad.
        let mut s = Stage::new();
        let mut p = peer(2, 3.0);
        s.frames(5, &me(), &[p.clone()]);
        hit(&mut s, &mut p);
        p.health = 0.0;
        p.flags = 0;
        s.frames(80, &me(), &[p.clone()]);
        s.frames(80, &me(), &[]);
        assert_eq!((s.w.combat.kills, s.w.combat.kill.serial), (1, 1));
        assert_eq!(s.w.combat.kill.pos, [0.0, 64.0, 3.0]);
        // El servidor lo borra.
        let mut s = Stage::new();
        let mut p = peer(2, 3.0);
        s.frames(5, &me(), &[p.clone()]);
        hit(&mut s, &mut p);
        s.frames(60, &me(), &[]);
        assert_eq!(s.w.combat.kills, 1);
        // Lo manda lejos (reaparece o pasa a espectador).
        let mut s = Stage::new();
        let mut p = peer(2, 3.0);
        s.frames(5, &me(), &[p.clone()]);
        hit(&mut s, &mut p);
        p.pos = [300.0, 90.0, 10.0];
        s.frames(60, &me(), &[p]);
        assert_eq!(s.w.combat.kills, 1);
        // La baja se recuerda donde estaba, no donde aparece.
        assert_eq!(s.w.combat.kill.pos, [0.0, 64.0, 3.0]);
    }

    #[test]
    fn a_server_that_makes_you_a_spectator_has_killed_you() {
        let low = Peer { health: 6.0, ..me() };
        let mut s = Stage::new();
        s.frames(5, &me(), &[]);
        s.frames(10, &Peer { hurt: 10.0, ..low.clone() }, &[]);
        assert_eq!(s.w.combat.fell, 0);
        s.frames(5, &me(), &[]);
        assert_eq!((s.w.combat.fell, s.w.events.iter().filter(|e| **e == Event::Died).count()), (1, 1));
        // Ganar un duelo y volver curado a la sala no es morir.
        let mut s = Stage::new();
        s.frames(5, &me(), &[]);
        s.frames(10, &Peer { hurt: 10.0, ..low.clone() }, &[]);
        s.frames(180, &low, &[]);
        s.frames(5, &me(), &[]);
        assert_eq!(s.w.combat.fell, 0);
    }

    #[test]
    fn a_serial_never_goes_back_to_nothing() {
        assert_eq!([0, 1, 4095, 4096].map(looped), [0.0, 1.0, 4095.0, 1.0]);
    }

    #[test]
    fn losing_sight_or_changing_map_is_not_a_kill() {
        // Te giras: deja de dibujarse, pero sigue vivo.
        let mut s = Stage::new();
        let mut p = peer(2, 3.0);
        s.frames(5, &me(), &[p.clone()]);
        hit(&mut s, &mut p);
        for _ in 0..60 {
            s.frame_at(180.0, &me(), &[]);
        }
        assert_eq!(s.w.combat.kills, 0);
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
                s.w.around(s.t);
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
                s.w.around(s.t);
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
        w.player(1.0, 1, &[1.0, 0.0, 0.0, 0.0, 20.0, 20.0, 0.0, flag::ALIVE as f32, 0.0, 0.0, armor, 0.0]);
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
