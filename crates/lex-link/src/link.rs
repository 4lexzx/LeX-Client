//! La parte de cada cliente: sabe qué hay que contarle al servicio y guarda lo que cuenta él.
//!
//! No abre conexiones: dice qué texto toca mandar y se le da lo que llega. Los cambios se
//! juntan, porque en un servidor grande entra y sale gente sin parar.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::Key;
use crate::wire::{Act, Down, Look, MOST_ME, MOST_SEEN, Up, VERSION};

/// Lo que se espera entre un aviso y el siguiente, en segundos: de quién llega (hasta `BUSY`
/// si no para de llegar gente, y `REST` por cada aviso para olvidarlo), de quién se va y de lo
/// que te pones.
const ARRIVALS: f64 = 2.0;
const BUSY: f64 = 8.0;
const REST: f64 = 20.0;
const DEPARTURES: f64 = 12.0;
const CHANGES: f64 = 0.6;
/// Lo que se guarda lo de los demás mientras no hay conexión.
const MEMORY: f64 = 90.0;

/// Lo que ya sabe el servicio en esta conexión.
struct Told {
    me: Vec<Key>,
    look: Look,
    see: HashSet<Key>,
    seen_at: f64,
    look_at: f64,
    /// Cuántos avisos seguidos van, de quién hay delante.
    rush: f64,
}

#[derive(Default)]
pub struct Link {
    secret: String,
    me: Vec<Key>,
    look: Look,
    see: HashSet<Key>,
    told: Option<Told>,
    acts: Vec<Act>,
    who: HashMap<Key, u32>,
    looks: HashMap<u32, Arc<Look>>,
    /// Lo que se sabía antes de cortarse, y hasta cuándo vale.
    before: HashMap<Key, Arc<Look>>,
    until: f64,
    people: u32,
}

/// Lo que ha traído un mensaje.
#[derive(Default, PartialEq, Debug)]
pub struct Heard {
    /// Ha cambiado lo que lleva alguien.
    pub changed: bool,
    /// Alguien hace algo: por qué claves se le conoce.
    pub act: Option<(Vec<Key>, Act)>,
    /// El servicio no quiere seguir: por qué.
    pub bye: Option<String>,
}

impl Link {
    pub fn new(secret: String) -> Link {
        Link { secret, ..Link::default() }
    }

    /// Cómo sales en las listas de los demás.
    pub fn set_me(&mut self, mut keys: Vec<Key>) {
        keys.sort();
        keys.dedup();
        keys.truncate(MOST_ME);
        self.me = keys;
    }
    pub fn set_look(&mut self, look: Look) {
        self.look = look;
    }
    /// Todos los que tienes delante. Uno mismo no cuenta.
    pub fn set_people(&mut self, keys: impl IntoIterator<Item = Key>) {
        self.see = keys.into_iter().filter(|k| !self.me.contains(k)).take(MOST_SEEN).collect();
    }
    pub fn act(&mut self, act: Act) {
        if self.told.is_some() && self.acts.len() < 4 {
            self.acts.push(act);
        }
    }

    /// Hay alguien delante a quien preguntar.
    pub fn wanted(&self) -> bool {
        !self.see.is_empty()
    }
    pub fn connected(&self) -> bool {
        self.told.is_some()
    }
    /// Cuántos LeX hay conectados en todo el mundo, si se sabe.
    pub fn people(&self) -> Option<u32> {
        self.told.as_ref().map(|_| self.people).filter(|n| *n > 0)
    }

    /// Se acaba de conectar: lo primero que hay que mandar.
    pub fn opened(&mut self, now: f64) -> Vec<String> {
        let hello = Up::Hello { version: VERSION, secret: self.secret.clone(), me: self.me.clone(), look: self.look.clone() };
        self.told = Some(Told { me: self.me.clone(), look: self.look.clone(), see: HashSet::new(), seen_at: f64::MIN, look_at: now, rush: 0.0 });
        self.acts.clear();
        std::iter::once(hello.text()).chain(self.due(now)).collect()
    }

    pub fn closed(&mut self, now: f64) {
        if self.told.take().is_some() {
            self.before = std::mem::take(&mut self.who).into_iter().filter_map(|(k, id)| Some((k, self.looks.get(&id)?.clone()))).collect();
            self.until = now + MEMORY;
            self.looks.clear();
        }
    }

    /// Lo que toca mandar ahora.
    pub fn due(&mut self, now: f64) -> Vec<String> {
        let mut out = Vec::new();
        let Some(told) = &mut self.told else { return out };
        if told.me != self.me {
            told.me = self.me.clone();
            out.push(Up::Me(self.me.clone()).text());
        }
        if told.look != self.look && now - told.look_at >= CHANGES {
            (told.look, told.look_at) = (self.look.clone(), now);
            out.push(Up::Look(self.look.clone()).text());
        }
        // Si casi todos son nuevos es otro sitio, y no se hace esperar.
        let wait = match self.see.difference(&told.see).count() {
            0 => DEPARTURES,
            new if new * 2 > self.see.len() => ARRIVALS,
            _ => f64::clamp(ARRIVALS * told.rush, ARRIVALS, BUSY),
        };
        if told.see != self.see && now - told.seen_at >= wait {
            let mut add: Vec<Key> = self.see.difference(&told.see).copied().collect();
            let mut gone: Vec<Key> = told.see.difference(&self.see).copied().collect();
            add.sort();
            gone.sort();
            for k in &gone {
                self.who.remove(k);
            }
            told.rush = f64::min((told.rush - (now - told.seen_at) / REST).max(0.0) + 1.0, BUSY / ARRIVALS);
            (told.see, told.seen_at) = (self.see.clone(), now);
            out.push(Up::See { all: false, add, gone }.text());
            self.tidy();
        }
        out.extend(self.acts.drain(..).map(|a| Up::Act(a).text()));
        out
    }

    /// Lo que lleva alguien que ya no está no hace falta.
    fn tidy(&mut self) {
        let used: HashSet<u32> = self.who.values().copied().collect();
        self.looks.retain(|id, _| used.contains(id));
    }

    pub fn heard(&mut self, text: &str) -> Heard {
        let mut heard = Heard::default();
        let Some(told) = &self.told else { return heard };
        match Down::parse(text) {
            Some(Down::Hello { people }) => self.people = people,
            Some(Down::Seen { who, looks }) => {
                for (key, id) in who {
                    match id.filter(|_| told.see.contains(&key)) {
                        Some(id) => _ = self.who.insert(key, id),
                        None => _ = self.who.remove(&key),
                    }
                    self.before.remove(&key);
                }
                self.looks.extend(looks.into_iter().map(|(id, look)| (id, Arc::new(look))));
                self.tidy();
                heard.changed = true;
            }
            Some(Down::Act { who, act }) => {
                let mut keys: Vec<Key> = self.who.iter().filter(|(_, id)| **id == who).map(|(k, _)| *k).collect();
                keys.sort();
                heard.act = (!keys.is_empty()).then_some((keys, act));
            }
            Some(Down::Bye(why)) => heard.bye = Some(why),
            None => {}
        }
        heard
    }

    /// Todo lo que se sabe de los demás.
    pub fn looks(&self, now: f64) -> HashMap<Key, Arc<Look>> {
        let mut all = if now < self.until { self.before.clone() } else { HashMap::new() };
        all.extend(self.who.iter().filter_map(|(k, id)| Some((*k, self.looks.get(id)?.clone()))));
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hub::{Hub, Id, Outside, Owner};
    use crate::wire::tests::wearing;
    use std::collections::BTreeMap;

    /// Un mundo entero en miniatura: el servicio y sus clientes.
    #[derive(Default)]
    struct World {
        hub: Hub,
        out: Out,
        links: BTreeMap<Id, Link>,
        next: Id,
        now: f64,
        said: usize,
    }
    #[derive(Default)]
    struct Out {
        sent: Vec<(Id, String)>,
        closed: Vec<(Id, String)>,
        owners: HashMap<Key, Owner>,
    }
    impl Outside for Out {
        fn send(&mut self, to: Id, text: String) {
            self.sent.push((to, text));
        }
        fn close(&mut self, who: Id, why: &str) {
            self.closed.push((who, why.into()));
        }
        fn owner(&mut self, key: Key) -> Option<Owner> {
            self.owners.get(&key).copied()
        }
        fn own(&mut self, key: Key, by: Owner) {
            assert!(self.owners.insert(key, by).is_none());
        }
    }

    impl World {
        fn join(&mut self, mut link: Link) -> Id {
            self.next += 1;
            let id = self.next;
            self.hub.open(id, self.now, &mut self.out);
            let first = link.opened(self.now);
            self.links.insert(id, link);
            self.up(id, first);
            id
        }
        fn new(&mut self, secret: &str, me: &[Key], look: &[(&str, &str)], see: &[Key]) -> Id {
            let mut link = Link::new(format!("{secret:-<16}"));
            link.set_me(me.to_vec());
            link.set_look(wearing(look));
            link.set_people(see.iter().copied());
            self.join(link)
        }
        fn up(&mut self, id: Id, texts: Vec<String>) {
            for t in texts {
                self.said += 1;
                self.hub.hear(id, &t, self.now, &mut self.out);
            }
            self.settle();
        }
        fn settle(&mut self) {
            for (to, text) in std::mem::take(&mut self.out.sent) {
                if let Some(l) = self.links.get_mut(&to) {
                    l.heard(&text);
                }
            }
        }
        /// Pasa el tiempo y cada uno manda lo que tenga pendiente.
        fn pass(&mut self, seconds: f64) {
            self.now += seconds;
            for id in self.links.keys().copied().collect::<Vec<_>>() {
                let due = self.links.get_mut(&id).unwrap().due(self.now);
                self.up(id, due);
            }
            self.hub.tick(self.now, &mut self.out);
            self.settle();
        }
        fn with(&mut self, id: Id, f: impl FnOnce(&mut Link)) {
            f(self.links.get_mut(&id).unwrap());
        }
        fn cut(&mut self, id: Id) -> Link {
            self.hub.close(id, self.now);
            let mut l = self.links.remove(&id).unwrap();
            l.closed(self.now);
            l
        }
        fn sees(&self, id: Id, key: Key) -> Option<String> {
            self.links[&id].looks(self.now).get(&key).map(|l| l.get("cape").unwrap_or("nada").to_string())
        }
    }

    fn name(n: &str) -> Key {
        Key::name(n).unwrap()
    }
    fn xbox(n: u64) -> Key {
        Key::xuid(n).unwrap()
    }
    fn java(n: u128) -> Key {
        Key::uuid(0x0000_0000_0000_4000_8000_0000_0000_0000 | n | 1 << 100).unwrap()
    }

    /// Un servidor con los dos juegos: cada uno sale de otra manera en la lista del otro.
    #[test]
    fn java_and_bedrock_see_each_other() {
        let mut w = World::default();
        let (ana, beto) = (xbox(7), java(9));
        // Ana juega en Bedrock y el servidor le pone un punto; Beto, en Java.
        let a = w.new("ana", &[ana, name(".Ana Maria")], &[("cape", "cape-a")], &[beto, name("Beto")]);
        assert_eq!(w.sees(a, beto), None);
        let b = w.new("beto", &[beto, name("Beto")], &[("cape", "cape-b")], &[ana, name(".Ana_Maria")]);
        assert_eq!((w.sees(a, beto), w.sees(b, ana)), (Some("cape-b".into()), Some("cape-a".into())));
        assert_eq!((w.sees(a, name("beto")), w.sees(b, name("Ana Maria"))), (Some("cape-b".into()), Some("cape-a".into())));
        // Se cambia y el otro lo ve.
        w.with(b, |l| l.set_look(wearing(&[("cape", "cape-c")])));
        w.pass(1.0);
        assert_eq!(w.sees(a, beto), Some("cape-c".into()));
        // Se va del servidor: ya no lo tiene delante.
        w.with(a, |l| l.set_people([]));
        w.pass(20.0);
        assert_eq!(w.sees(a, beto), None);
        assert_eq!(w.hub.people(), 2);
    }

    /// Dos con el mismo nombre en servidores distintos no se confunden.
    #[test]
    fn a_name_needs_both_to_be_there() {
        let mut w = World::default();
        let a = w.new("ana", &[name("Ana")], &[("cape", "cape-a")], &[name("Steve")]);
        let far = w.new("lejos", &[name("Steve")], &[("cape", "cape-lejos")], &[name("Otro")]);
        assert_eq!((w.sees(a, name("Steve")), w.sees(far, name("Ana"))), (None, None));
        let near = w.new("cerca", &[name("Steve")], &[("cape", "cape-cerca")], &[name("Ana")]);
        assert_eq!((w.sees(a, name("Steve")), w.sees(near, name("Ana"))), (Some("cape-cerca".into()), Some("cape-a".into())));
        // El de lejos entra en el mismo sitio con otro nombre, y el de cerca se va.
        w.with(near, |l| l.set_people([name("Nadie")]));
        w.pass(5.0);
        assert_eq!(w.sees(a, name("Steve")), None);
        w.with(far, |l| l.set_people([name("Ana")]));
        w.pass(5.0);
        assert_eq!(w.sees(a, name("Steve")), Some("cape-lejos".into()));
        w.with(far, |l| l.set_me(vec![name("Pedro")]));
        w.pass(5.0);
        assert_eq!(w.sees(a, name("Steve")), None);
    }

    /// Quien dice ser otro no le quita el sitio.
    #[test]
    fn nobody_takes_your_place() {
        let mut w = World::default();
        let first = w.new("de verdad", &[xbox(1)], &[("cape", "cape-buena")], &[]);
        let v = w.new("quien mira", &[xbox(2)], &[], &[xbox(1)]);
        let false_one = w.new("impostor", &[xbox(1)], &[("cape", "cape-mala")], &[]);
        assert_eq!(w.sees(v, xbox(1)), Some("cape-buena".into()));
        w.cut(first);
        w.pass(100.0);
        // Sin él, cualquiera: puede ser su otro equipo.
        assert_eq!(w.sees(v, xbox(1)), Some("cape-mala".into()));
        w.new("de verdad", &[xbox(1)], &[("cape", "cape-vuelve")], &[]);
        assert_eq!(w.sees(v, xbox(1)), Some("cape-vuelve".into()));
        w.cut(false_one);
    }

    /// Un corte de red no te deja desnudo ni a ti ni a los demás.
    #[test]
    fn a_short_cut_is_not_noticed() {
        let mut w = World::default();
        let a = w.new("ana", &[xbox(1)], &[("cape", "cape-a")], &[xbox(2)]);
        let b = w.new("beto", &[xbox(2)], &[("cape", "cape-b")], &[xbox(1)]);
        let link = w.cut(a);
        assert_eq!(link.looks(w.now + 5.0).len(), 1);
        assert_eq!(link.looks(w.now + 500.0).len(), 0);
        assert_eq!((w.hub.people(), w.sees(b, xbox(1))), (1, Some("cape-a".into())));
        w.pass(10.0);
        assert_eq!(w.sees(b, xbox(1)), Some("cape-a".into()));
        let a = w.join(link);
        assert_eq!((w.sees(a, xbox(2)), w.sees(b, xbox(1)), w.hub.people()), (Some("cape-b".into()), Some("cape-a".into()), 2));
        w.cut(a);
        w.pass(100.0);
        assert_eq!(w.sees(b, xbox(1)), None);
    }

    #[test]
    fn what_you_do_reaches_who_is_there() {
        let mut w = World::default();
        let a = w.new("ana", &[xbox(1), name("Ana")], &[], &[xbox(2)]);
        let b = w.new("beto", &[xbox(2)], &[], &[xbox(1), name("Ana")]);
        w.new("carla", &[xbox(3)], &[], &[xbox(2)]);
        let act = Act { kind: "emote".into(), what: "float".into(), on: None };
        w.with(a, |l| l.act(act.clone()));
        let due = w.links.get_mut(&a).unwrap().due(w.now);
        for t in due {
            w.hub.hear(a, &t, w.now, &mut w.out);
        }
        let sent = std::mem::take(&mut w.out.sent);
        assert_eq!(sent.iter().map(|s| s.0).collect::<Vec<_>>(), [b]);
        let mut keys = vec![xbox(1), name("Ana")];
        keys.sort();
        assert_eq!(w.links.get_mut(&b).unwrap().heard(&sent[0].1).act, Some((keys, act)));
    }

    #[test]
    fn too_much_is_cut() {
        let mut w = World::default();
        let a = w.new("ana", &[xbox(1)], &[], &[]);
        for _ in 0..200 {
            w.hub.hear(a, "{}", w.now, &mut w.out);
        }
        assert_eq!(w.out.closed, [(a, "slow down".to_string())]);
        assert_eq!(w.hub.people(), 0);
        // Lo primero es presentarse, y sin tardar; una versión vieja se despide.
        for (id, late) in [(88, 0.0), (89, 30.0)] {
            w.hub.open(id, w.now, &mut w.out);
            w.now += late;
            w.hub.tick(w.now, &mut w.out);
            w.hub.hear(id, &Up::Look(wearing(&[("cape", "x")])).text(), w.now, &mut w.out);
        }
        assert_eq!(w.out.closed[1..], [(88, "hello first".to_string()), (89, "silence".to_string())]);
        w.hub.open(90, w.now, &mut w.out);
        w.hub.hear(90, &Up::Hello { version: 0, secret: "0123456789abcdef".into(), me: vec![], look: Look::default() }.text(), w.now, &mut w.out);
        assert_eq!(w.out.sent.pop(), Some((90, Down::Bye("old".into()).text())));
        assert_eq!(w.out.closed.pop(), Some((90, "old".into())));
    }

    /// La gente entra y sale sin parar y casi no se manda nada.
    #[test]
    fn a_busy_lobby_is_quiet() {
        let mut w = World::default();
        let a = w.new("ana", &[xbox(1)], &[], &[xbox(2)]);
        let before = w.said;
        for i in 0..600 {
            w.with(a, |l| l.set_people((0..40).map(|k| xbox(1000 + i / 10 + k))));
            w.pass(0.1);
        }
        assert!(w.said - before <= 11, "{}", w.said - before);
        // Al cambiar de sitio no se hace esperar.
        let near: Vec<Key> = (0..40).map(|k| xbox(5000 + k)).collect();
        w.with(a, |l| l.set_people(near.clone()));
        w.pass(2.0);
        assert!(w.links[&a].told.as_ref().unwrap().see.contains(&near[0]));
        assert_eq!(w.links[&a].told.as_ref().unwrap().see.len(), 40);
    }

    /// Miles de cosas al azar: lo que ve cada uno es siempre lo que debería ver.
    #[test]
    fn everybody_always_knows_the_truth() {
        let mut seed = 1u64;
        let mut dice = move |n: u64| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) % n
        };
        let mut w = World::default();
        // Quién es cada uno: su cuenta y un nombre que comparten varios.
        let keys = |p: u64| vec![xbox(p + 1), name(&format!("nombre{}", p % 7))];
        let mut who: BTreeMap<Id, u64> = BTreeMap::new();
        let mut away: Vec<(u64, Link)> = Vec::new();
        for step in 0..6000 {
            let some = who.keys().nth(dice(who.len().max(1) as u64) as usize).copied();
            match (dice(9), some) {
                (0 | 1, _) if who.len() < 14 => {
                    let p = dice(12);
                    let id = w.new(&format!("secreto{p}"), &keys(p), &[("cape", &format!("cape-{step}"))], &[]);
                    who.insert(id, p);
                }
                (2, Some(id)) => away.push((who.remove(&id).unwrap(), w.cut(id))),
                (3, _) if !away.is_empty() => {
                    let (p, link) = away.swap_remove(dice(away.len() as u64) as usize);
                    who.insert(w.join(link), p);
                }
                (4 | 5, Some(id)) => {
                    let near: Vec<u64> = (0..12).filter(|_| dice(3) == 0).collect();
                    let all: Vec<Key> = near.into_iter().flat_map(keys).filter(|_| dice(4) > 0).collect();
                    w.with(id, |l| l.set_people(all));
                }
                (6, Some(id)) => w.with(id, |l| l.set_look(wearing(&[("cape", &format!("cape-{step}"))]))),
                (7, Some(id)) => {
                    let p = who[&id];
                    let all = if dice(2) == 0 { keys(p) } else { vec![xbox(p + 1), name(&format!("nombre{}", dice(7)))] };
                    w.with(id, |l| l.set_me(all));
                }
                _ => w.pass([0.3, 3.0, 13.0, 50.0][dice(4) as usize]),
            }
            if step % 20 != 0 {
                continue;
            }
            // Con todo dicho, se compara con hacerlo a mano.
            w.pass(13.0);
            w.pass(13.0);
            w.pass(46.0);
            for (v, viewer) in &w.links {
                for key in &viewer.see {
                    let right = w.links.iter().filter(|(id, l)| *id != v && l.me.contains(key) && (key.sure() || viewer.me.iter().any(|k| l.see.contains(k))));
                    let best = right.max_by_key(|(id, l)| (key.sure() && w.out.owners.get(key).is_some_and(|o| *o == owner(&l.secret)), **id));
                    let wanted = best.map(|(_, l)| l.look.get("cape").unwrap_or_default().to_string());
                    assert_eq!(viewer.who.get(key).map(|id| viewer.looks[id].get("cape").unwrap_or_default().to_string()), wanted, "paso {step}");
                }
                assert!(viewer.who.keys().all(|k| viewer.see.contains(k)) && viewer.looks.len() <= viewer.who.len());
            }
            assert_eq!(w.hub.people() as usize, w.links.len());
            assert!(w.out.closed.is_empty());
        }
    }
    fn owner(secret: &str) -> Owner {
        crate::hash::sha256(secret.as_bytes())[..16].try_into().unwrap()
    }
}
