//! Todo junto y en marcha: se le dice quién eres, qué llevas y a quién tienes delante, y
//! responde lo que llevan los demás. Trabaja en su propio hilo, que casi siempre duerme.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use crate::Key;
use crate::hash::hex;
use crate::lan::Lan;
use crate::link::Link;
use crate::socket;
use crate::wire::{Act, Look};

/// Una conversación abierta. La usan dos hilos a la vez: uno escucha y el otro habla.
pub trait Line: Send + Sync {
    /// Falso si ya no hay nadie.
    fn say(&self, text: &str) -> bool;
    /// Espera a lo siguiente que llegue. `None` es que se ha acabado.
    fn listen(&self) -> Option<String>;
    fn hang_up(&self);
}

/// Cómo se llama al servicio en cada sistema.
pub type Dial = fn(&str) -> Result<Arc<dyn Line>, String>;

/// El que toca según la dirección.
pub fn dial(address: &str) -> Result<Arc<dyn Line>, String> {
    #[cfg(windows)]
    return crate::windows::dial(address);
    #[cfg(not(windows))]
    socket::dial(address)
}

/// Lo que se espera para volver a llamar: la primera vez, como mucho, y si piden calma.
const FIRST_WAIT: f64 = 2.0;
const LONGEST_WAIT: f64 = 120.0;
const CALM: f64 = 300.0;
/// Sin nadie delante, lo que se tarda en colgar.
const ALONE: f64 = 90.0;

pub struct Options {
    /// Dónde está el servicio. Sin él, solo se hablan los de la misma red.
    pub address: Option<String>,
    /// El de esta instalación: `secret_in`.
    pub secret: String,
    /// Hablarse también con los de la misma red.
    pub lan: bool,
    pub dial: Dial,
    /// Para dejar dicho lo que pasa.
    pub log: fn(&str),
}

/// El secreto de esta instalación: con él sabe el servicio que sigues siendo tú. Se hace la
/// primera vez y no sale de aquí más que para presentarse.
pub fn secret_in(file: &Path) -> String {
    let good = |t: &String| t.len() == 64 && t.bytes().all(|b| b.is_ascii_hexdigit());
    if let Some(old) = std::fs::read_to_string(file).ok().map(|t| t.trim().to_string()).filter(good) {
        return old;
    }
    let new = hex(&socket::secret());
    let temporary: PathBuf = file.with_extension("nuevo");
    if std::fs::write(&temporary, &new).is_ok() {
        _ = std::fs::rename(&temporary, file);
    }
    new
}

struct State {
    link: Link,
    lan: Lan,
    me: Vec<Key>,
    look: Look,
    line: Option<Arc<dyn Line>>,
    /// Se está llamando o hay conversación.
    busy: bool,
    retry: f64,
    wait: f64,
    alone: f64,
    looks: Arc<HashMap<Key, Arc<Look>>>,
    serial: u64,
    acts: Vec<(Vec<Key>, Act)>,
    old: bool,
    stop: bool,
}

struct Shared {
    state: Mutex<State>,
    wake: Condvar,
    options: Options,
    start: Instant,
}

pub struct Party(Arc<Shared>);

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn now(&self) -> f64 {
        self.start.elapsed().as_secs_f64()
    }
}

impl State {
    /// Vuelve a juntar lo de internet con lo de la red: manda lo de más cerca.
    fn gather(&mut self, now: f64) {
        let mut all = self.link.looks(now);
        all.extend(self.lan.looks());
        if all != *self.looks {
            self.looks = Arc::new(all);
            self.serial += 1;
        }
    }
}

impl Party {
    pub fn start(options: Options) -> Party {
        let state = State {
            link: Link::new(options.secret.clone()),
            lan: Lan::default(),
            me: Vec::new(),
            look: Look::default(),
            line: None,
            busy: false,
            retry: 0.0,
            wait: FIRST_WAIT,
            alone: 0.0,
            looks: Arc::default(),
            serial: 0,
            acts: Vec::new(),
            old: false,
            stop: false,
        };
        let shared = Arc::new(Shared { state: Mutex::new(state), wake: Condvar::new(), options, start: Instant::now() });
        let s = shared.clone();
        _ = std::thread::Builder::new().name("lex-link".into()).spawn(move || work(&s));
        Party(shared)
    }

    /// Con qué claves te ven los demás. Vacío: nadie.
    pub fn me(&self, keys: Vec<Key>) {
        let mut s = self.0.lock();
        if s.me != keys {
            s.me = keys.clone();
            s.link.set_me(keys);
            self.0.wake.notify_all();
        }
    }
    pub fn wear(&self, look: Look) {
        let mut s = self.0.lock();
        if s.look != look {
            s.look = look.clone();
            s.link.set_look(look);
            self.0.wake.notify_all();
        }
    }
    /// Las claves de todos los que tienes delante. Sin nadie, no se habla con el servicio.
    pub fn people(&self, keys: impl IntoIterator<Item = Key>) {
        let mut s = self.0.lock();
        s.link.set_people(keys);
        self.0.wake.notify_all();
    }
    pub fn act(&self, act: Act) {
        self.0.lock().link.act(act);
        self.0.wake.notify_all();
    }

    /// Lo que lleva cada uno, y un número que cambia cuando cambia algo.
    pub fn looks(&self) -> (u64, Arc<HashMap<Key, Arc<Look>>>) {
        let s = self.0.lock();
        (s.serial, s.looks.clone())
    }
    /// Lo que han hecho los demás desde la última vez.
    pub fn acts(&self) -> Vec<(Vec<Key>, Act)> {
        std::mem::take(&mut self.0.lock().acts)
    }
    pub fn connected(&self) -> bool {
        self.0.lock().link.connected()
    }
    /// Este LeX es demasiado viejo para hablar con el servicio.
    pub fn too_old(&self) -> bool {
        self.0.lock().old
    }
}

impl Drop for Party {
    fn drop(&mut self) {
        let mut s = self.0.lock();
        s.stop = true;
        if let Some(line) = s.line.take() {
            line.hang_up();
        }
        self.0.wake.notify_all();
    }
}

fn work(shared: &Arc<Shared>) {
    loop {
        let mut s = shared.lock();
        if s.stop {
            return;
        }
        let now = shared.now();
        if shared.options.lan {
            let State { lan, me, look, .. } = &mut *s;
            if lan.tick(me, look, now) {
                s.gather(now);
            }
        }
        if s.link.wanted() {
            s.alone = now;
        }
        if let Some(line) = s.line.clone() {
            if now - s.alone > ALONE {
                (s.line, s.retry) = (None, 0.0);
                line.hang_up();
            } else {
                let texts = s.link.due(now);
                // Mandar puede tardar: que nadie espere por ello.
                drop(s);
                if !texts.iter().all(|t| line.say(t)) {
                    line.hang_up();
                }
                s = shared.lock();
            }
        } else if s.link.wanted() && !s.busy && !s.old && now >= s.retry && !s.me.is_empty() && shared.options.address.is_some() {
            s.busy = true;
            let shared = shared.clone();
            _ = std::thread::Builder::new().name("lex-link-line".into()).spawn(move || talk(&shared));
        }
        // Lo que se guardaba de una conexión cortada caduca.
        if s.line.is_none() && !s.looks.is_empty() {
            s.gather(now);
        }
        let quiet = if s.link.wanted() || !s.me.is_empty() { 250 } else { 1000 };
        drop(shared.wake.wait_timeout(s, Duration::from_millis(quiet)));
    }
}

/// Una llamada entera: marca, escucha hasta que se corta y deja dicho cuándo volver a llamar.
fn talk(shared: &Shared) {
    let Options { address, dial, log, .. } = &shared.options;
    let line = dial(address.as_deref().unwrap_or_default());
    let begun = shared.now();
    let mut calm = false;
    match line {
        Err(e) => log(&format!("sin conexión con los demás LeX: {e}")),
        Ok(line) => {
            let first = {
                let mut s = shared.lock();
                if s.stop {
                    line.hang_up();
                    return;
                }
                s.line = Some(line.clone());
                s.link.opened(shared.now())
            };
            let mut open = first.iter().all(|t| line.say(t));
            if open {
                log("conectado con los demás LeX");
            }
            while open && let Some(text) = line.listen() {
                let mut s = shared.lock();
                let heard = s.link.heard(&text);
                if heard.changed {
                    s.gather(shared.now());
                }
                if let Some(act) = heard.act
                    && s.acts.len() < 64
                {
                    s.acts.push(act);
                }
                if let Some(why) = heard.bye {
                    log(&format!("el servicio se despide: {why}"));
                    s.old = why == "old";
                    (calm, open) = (true, false);
                }
            }
            line.hang_up();
        }
    }
    let mut s = shared.lock();
    let now = shared.now();
    s.link.closed(now);
    (s.line, s.busy) = (None, false);
    s.gather(now);
    // Cada intento espera el doble, y no todos a la vez.
    if now - begun > 60.0 {
        s.wait = FIRST_WAIT;
    }
    let share = 0.7 + (socket::random() % 1000) as f64 / 1600.0;
    s.retry = now + if calm { CALM } else { s.wait } * share;
    s.wait = f64::min(s.wait * 2.0, LONGEST_WAIT);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_secret_stays() {
        let file = std::env::temp_dir().join(format!("lex-secreto-{}", socket::random()));
        let first = secret_in(&file);
        assert_eq!((first.len(), secret_in(&file)), (64, first.clone()));
        std::fs::write(&file, "roto").unwrap();
        assert_ne!(secret_in(&file), first);
        _ = std::fs::remove_file(&file);
    }
}
