//! Lo que se lee y se escribe en el disco, sin parar el juego: la configuración, que
//! se vuelve a leer si alguien cambia el archivo, y los ajustes del propio juego.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use lex_core::{Config, GameKeys};
use lex_core::config::write_atomic;
use serde_json::Value as Json;

use crate::warning;

/// Lo que interesa de los ajustes del juego.
pub struct Chosen {
    /// Las teclas que ya usa, con un teclado.
    pub keys: GameKeys,
    pub guiscale: Option<i32>,
}

pub struct Store {
    jobs: Sender<(PathBuf, Vec<u8>)>,
    fresh: Arc<Mutex<Option<Config>>>,
    chosen: Arc<Mutex<Option<Chosen>>>,
}

fn stamp(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// La carpeta de tu juego y cuándo cambiaron por última vez sus ajustes.
#[derive(Default)]
struct Account {
    home: Option<PathBuf>,
    seen: Option<SystemTime>,
}

impl Account {
    /// Los ajustes, si han cambiado.
    fn look(&mut self) -> Option<Chosen> {
        if self.home.is_none() {
            self.home = crate::pack::home();
        }
        let home = self.home.as_ref()?;
        let at = stamp(&home.join("minecraftpe").join("options.txt")).filter(|at| self.seen != Some(*at))?;
        self.seen = Some(at);
        let options = lex_pack::Game::options(home);
        Some(Chosen { keys: GameKeys::read(&options), guiscale: options.get("gfx_guiscale_offset").and_then(|v| v.parse().ok()) })
    }
}

impl Store {
    pub fn start(path: PathBuf) -> Store {
        let (jobs, inbox) = channel::<(PathBuf, Vec<u8>)>();
        let (fresh, chosen) = (Arc::new(Mutex::new(None)), Arc::new(Mutex::new(None)));
        let (out, found) = (fresh.clone(), chosen.clone());
        std::thread::spawn(move || {
            let (mut seen, mut account, mut wait) = (stamp(&path), Account::default(), Duration::ZERO);
            loop {
                match inbox.recv_timeout(std::mem::replace(&mut wait, Duration::from_secs(1))) {
                    Ok((to, bytes)) => {
                        if let Err(e) = write_atomic(&to, &bytes) {
                            warning!("no se pudo guardar {}: {e}", to.display());
                        }
                        if to == path {
                            seen = stamp(&path);
                        }
                    }
                    Err(RecvTimeoutError::Timeout) if crate::active() => {
                        if let Some(new) = account.look() {
                            *found.lock().unwrap_or_else(|e| e.into_inner()) = Some(new);
                        }
                        crate::game::wardrobe::refresh();
                        if let Some(now) = crate::sys::plugged() {
                            crate::input::connected(now);
                        }
                        let now = stamp(&path);
                        if now.is_some() && now != seen {
                            seen = now;
                            *out.lock().unwrap_or_else(|e| e.into_inner()) = Some(crate::phone::load(&path));
                        }
                    }
                    Err(_) => return,
                }
            }
        });
        Store { jobs, fresh, chosen }
    }

    pub fn save(&self, path: PathBuf, json: &Json) {
        if let Ok(bytes) = serde_json::to_vec_pretty(json) {
            _ = self.jobs.send((path, bytes));
        }
    }

    /// La configuración nueva, si alguien ha cambiado el archivo.
    pub fn take(&self) -> Option<Config> {
        self.fresh.try_lock().ok()?.take()
    }

    /// Los ajustes del juego, al empezar y cuando los cambias.
    pub fn chosen(&self) -> Option<Chosen> {
        self.chosen.try_lock().ok()?.take()
    }
}
