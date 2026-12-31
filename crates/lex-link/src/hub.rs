//! El servicio por dentro: quién está conectado, qué lleva y a quién tiene delante.
//!
//! No sabe de sockets ni de discos. Le llegan textos y contesta con textos, así que hace lo
//! mismo publicado en internet, en un equipo de casa y en las pruebas.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use crate::Key;
use crate::hash::sha256;
use crate::wire::{Act, Down, LONGEST, Look, MOST_SEEN, Up, VERSION};

/// El número de una conexión, que no se repite.
pub type Id = u32;
/// De quién es una clave: el resumen del secreto de su instalación.
pub type Owner = [u8; 16];

/// Lo que el servicio necesita de donde esté funcionando.
pub trait Outside {
    fn send(&mut self, to: Id, text: String);
    fn close(&mut self, who: Id, why: &str);
    /// La base de datos: quién usó primero una clave.
    fn owner(&mut self, key: Key) -> Option<Owner>;
    fn own(&mut self, key: Key, by: Owner);
}

/// Cuántos caben a la vez.
const MOST: usize = 8000;
/// Lo que sigue viéndose alguien al que se le ha cortado la conexión, en segundos.
const PATIENCE: f64 = 45.0;
/// Lo que se espera a que alguien diga quién es, en segundos.
const SILENCE: f64 = 20.0;
/// Mensajes seguidos que se admiten, y cuántos se recuperan por segundo.
const BURST: f64 = 60.0;
const PACE: f64 = 4.0;

#[derive(Default)]
struct Conn {
    owner: Owner,
    greeted: bool,
    /// Sus claves, y si es quien las usó primero.
    me: Vec<(Key, bool)>,
    look: Look,
    /// Las claves de quienes tiene delante, y quién es cada una de las que ya se le han dicho.
    see: HashSet<Key>,
    known: HashMap<Key, Id>,
    left: Option<f64>,
    room: f64,
    at: f64,
}

impl Conn {
    fn is(&self, key: Key) -> Option<bool> {
        self.me.iter().find(|m| m.0 == key).map(|m| m.1)
    }
}

/// Lo que hay que contarle a cada uno al acabar de atender un mensaje.
#[derive(Default)]
struct News(BTreeMap<Id, (BTreeMap<Key, Option<Id>>, BTreeSet<Id>)>);

#[derive(Default)]
pub struct Hub {
    conns: HashMap<Id, Conn>,
    /// Quién dice ser cada clave, y quién la tiene delante.
    wearers: HashMap<Key, Vec<Id>>,
    watchers: HashMap<Key, HashSet<Id>>,
    /// Los que están ahora mismo.
    people: u32,
}

impl Hub {
    pub fn people(&self) -> u32 {
        self.people
    }

    pub fn open(&mut self, id: Id, now: f64, out: &mut impl Outside) {
        if self.conns.len() >= MOST {
            return out.close(id, "full");
        }
        self.conns.insert(id, Conn { room: BURST, at: now, ..Conn::default() });
    }

    /// Se ha cortado. Lo suyo se sigue viendo un rato, por si vuelve.
    pub fn close(&mut self, id: Id, now: f64) {
        let Some(c) = self.conns.get_mut(&id).filter(|c| c.left.is_none()) else { return };
        if !c.greeted {
            self.conns.remove(&id);
            return;
        }
        c.left = Some(now);
        c.known.clear();
        self.people -= 1;
        for key in &c.see {
            drop_from(&mut self.watchers, *key, id);
        }
    }

    /// De vez en cuando: se corta a los que no dicen quiénes son y se olvida a los que no han vuelto.
    pub fn tick(&mut self, now: f64, out: &mut impl Outside) {
        let mute: Vec<Id> = self.conns.iter().filter(|(_, c)| !c.greeted && now - c.at > SILENCE).map(|(id, _)| *id).collect();
        for id in mute {
            self.conns.remove(&id);
            out.close(id, "silence");
        }
        let lost: Vec<Id> = self.conns.iter().filter(|(_, c)| c.left.is_some_and(|at| now - at > PATIENCE)).map(|(id, _)| *id).collect();
        let mut news = News::default();
        for id in lost {
            self.forget(id, &mut news);
        }
        self.tell(news, out);
    }

    /// Lo que dice uno de los conectados.
    pub fn hear(&mut self, id: Id, text: &str, now: f64, out: &mut impl Outside) {
        let Some(c) = self.conns.get_mut(&id).filter(|c| c.left.is_none()) else { return };
        c.room = f64::min(c.room + (now - c.at).max(0.0) * PACE, BURST) - 1.0;
        c.at = now;
        if c.room < 0.0 || text.len() > LONGEST {
            self.close(id, now);
            return out.close(id, "slow down");
        }
        let greeted = c.greeted;
        let mut news = News::default();
        match Up::parse(text) {
            Some(Up::Hello { version, .. }) if version < VERSION => {
                out.send(id, Down::Bye("old".into()).text());
                self.close(id, now);
                return out.close(id, "old");
            }
            Some(Up::Hello { secret, me, look, .. }) if !greeted => {
                let mut owner = Owner::default();
                owner.copy_from_slice(&sha256(secret.as_bytes())[..16]);
                (c.owner, c.greeted, c.look) = (owner, true, look);
                self.people += 1;
                // Si es alguien que vuelve, ya no hace falta lo que se guardaba de él.
                let before: Vec<Id> = me.iter().filter_map(|k| self.wearers.get(k)).flatten().copied().filter(|w| self.conns.get(w).is_some_and(|c| c.left.is_some() && c.owner == owner)).collect();
                self.identify(id, &me, &mut news, out);
                for old in before {
                    self.forget(old, &mut news);
                }
                out.send(id, Down::Hello { people: self.people }.text());
            }
            // Lo primero es presentarse.
            _ if !greeted => {
                self.close(id, now);
                return out.close(id, "hello first");
            }
            Some(Up::Me(me)) => self.identify(id, &me, &mut news, out),
            Some(Up::Look(look)) => {
                if c.look != look {
                    c.look = look;
                    for v in self.viewers(id) {
                        news.0.entry(v).or_default().1.insert(id);
                    }
                }
            }
            Some(Up::See { all, add, gone }) => self.see(id, all, &add, &gone, &mut news),
            Some(Up::Act(act)) => self.act(id, act, out),
            _ => {}
        }
        self.tell(news, out);
    }

    /// Los que saben ahora mismo que alguna de sus claves es suya.
    fn viewers(&self, id: Id) -> BTreeSet<Id> {
        let mine = |key: Key, v: &Id| self.conns.get(v).is_some_and(|c| c.known.get(&key) == Some(&id));
        let me = self.conns.get(&id).map(|c| c.me.as_slice()).unwrap_or_default();
        me.iter().flat_map(|(k, _)| self.watchers.get(k).into_iter().flatten().filter(|v| mine(*k, v))).copied().collect()
    }

    fn act(&self, id: Id, act: Act, out: &mut impl Outside) {
        let text = Down::Act { who: id, act }.text();
        for v in self.viewers(id) {
            out.send(v, text.clone());
        }
    }

    /// Cómo sale en las listas de los demás.
    fn identify(&mut self, id: Id, keys: &[Key], news: &mut News, out: &mut impl Outside) {
        let Some(c) = self.conns.get_mut(&id) else { return };
        let owner = c.owner;
        let me = keys.iter().map(|k| (*k, k.sure() && *out.owner(*k).get_or_insert_with(|| { out.own(*k, owner); owner }) == owner)).collect();
        let before = std::mem::replace(&mut c.me, me);
        let mut changed: Vec<Key> = Vec::new();
        for (key, _) in before {
            if !keys.contains(&key) {
                changed.push(key);
                if let Some(all) = self.wearers.get_mut(&key) {
                    all.retain(|w| *w != id);
                    if all.is_empty() {
                        self.wearers.remove(&key);
                    }
                }
            }
        }
        for key in keys {
            let all = self.wearers.entry(*key).or_default();
            if !all.contains(&id) {
                all.push(id);
                changed.push(*key);
            }
        }
        if changed.is_empty() {
            return;
        }
        for key in changed {
            for v in self.watchers.get(&key).map(|w| w.iter().copied().collect::<Vec<_>>()).unwrap_or_default() {
                self.refresh(v, key, news);
            }
        }
        // Quien salga de otra manera puede tener o dejar de tener delante a los de antes.
        let unsure: Vec<Key> = self.conns.get(&id).map(|c| c.see.iter().filter(|k| !k.sure()).copied().collect()).unwrap_or_default();
        for key in unsure {
            self.refresh(id, key, news);
        }
    }

    fn see(&mut self, id: Id, all: bool, add: &[Key], gone: &[Key], news: &mut News) {
        let Some(c) = self.conns.get_mut(&id) else { return };
        let gone = if all { c.see.difference(&add.iter().copied().collect()).copied().collect() } else { gone.to_vec() };
        let mut changed = Vec::new();
        for key in gone {
            if c.see.remove(&key) {
                c.known.remove(&key);
                drop_from(&mut self.watchers, key, id);
                changed.push(key);
            }
        }
        for key in add {
            if c.see.len() < MOST_SEEN && c.see.insert(*key) {
                self.watchers.entry(*key).or_default().insert(id);
                changed.push(*key);
            }
        }
        let mine: Vec<Key> = c.me.iter().map(|m| m.0).filter(|k| !k.sure()).collect();
        for key in changed {
            self.refresh(id, key, news);
            // Al que ahora tiene delante, o ya no, se le puede enseñar por su nombre.
            for other in self.wearers.get(&key).cloned().unwrap_or_default() {
                for name in &mine {
                    self.refresh(other, *name, news);
                }
            }
        }
    }

    /// Quién es una clave para quien la tiene delante. Si varios dicen serlo, quien la usó
    /// primero, luego el que sigue conectado y luego el último en llegar.
    fn best(&self, viewer: Id, key: Key) -> Option<Id> {
        let v = self.conns.get(&viewer)?;
        let fits = |id: &Id| -> Option<(bool, bool, Id)> {
            let w = self.conns.get(id).filter(|_| *id != viewer)?;
            (key.sure() || v.me.iter().any(|(k, _)| w.see.contains(k))).then(|| (w.is(key) == Some(true), w.left.is_none(), *id))
        };
        self.wearers.get(&key)?.iter().filter_map(fits).max().map(|b| b.2)
    }

    /// Mira si para él ha cambiado quién es una clave.
    fn refresh(&mut self, viewer: Id, key: Key, news: &mut News) {
        if !self.conns.get(&viewer).is_some_and(|c| c.left.is_none() && c.see.contains(&key)) {
            return;
        }
        let best = self.best(viewer, key);
        let Some(c) = self.conns.get_mut(&viewer) else { return };
        let before = match best {
            Some(id) => c.known.insert(key, id),
            None => c.known.remove(&key),
        };
        if before != best {
            let (who, looks) = news.0.entry(viewer).or_default();
            who.insert(key, best);
            // Lo que lleva va siempre: a la vez él puede estar olvidándolo.
            looks.extend(best);
        }
    }

    fn forget(&mut self, id: Id, news: &mut News) {
        let Some(c) = self.conns.remove(&id) else { return };
        if c.left.is_none() && c.greeted {
            self.people -= 1;
        }
        for key in &c.see {
            drop_from(&mut self.watchers, *key, id);
        }
        for (key, _) in c.me {
            if let Some(all) = self.wearers.get_mut(&key) {
                all.retain(|w| *w != id);
                if all.is_empty() {
                    self.wearers.remove(&key);
                }
            }
            for v in self.watchers.get(&key).map(|w| w.iter().copied().collect::<Vec<_>>()).unwrap_or_default() {
                self.refresh(v, key, news);
            }
        }
    }

    fn tell(&self, news: News, out: &mut impl Outside) {
        for (to, (who, looks)) in news.0 {
            let looks = looks.into_iter().filter_map(|id| Some((id, self.conns.get(&id)?.look.clone()))).collect();
            out.send(to, Down::Seen { who: who.into_iter().collect(), looks }.text());
        }
    }
}

fn drop_from(all: &mut HashMap<Key, HashSet<Id>>, key: Key, id: Id) {
    if let Some(some) = all.get_mut(&key) {
        some.remove(&id);
        if some.is_empty() {
            all.remove(&key);
        }
    }
}
