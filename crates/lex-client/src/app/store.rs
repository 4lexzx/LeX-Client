//! La configuración en disco: se guarda sin parar el juego y se vuelve a leer
//! si la cambia el launcher.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use lex_core::Config;
use lex_core::config::write_atomic;
use serde_json::Value as Json;

use crate::warning;

pub struct Store {
    jobs: Sender<(PathBuf, Vec<u8>)>,
    fresh: Arc<Mutex<Option<Config>>>,
}

fn stamp(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

impl Store {
    pub fn start(path: PathBuf) -> Store {
        let (jobs, inbox) = channel::<(PathBuf, Vec<u8>)>();
        let fresh = Arc::new(Mutex::new(None));
        let out = fresh.clone();
        std::thread::spawn(move || {
            let mut seen = stamp(&path);
            loop {
                match inbox.recv_timeout(Duration::from_secs(1)) {
                    Ok((to, bytes)) => {
                        if let Err(e) = write_atomic(&to, &bytes) {
                            warning!("no se pudo guardar {}: {e}", to.display());
                        }
                        if to == path {
                            seen = stamp(&path);
                        }
                    }
                    Err(RecvTimeoutError::Timeout) if crate::active() => {
                        crate::game::wardrobe::refresh();
                        let now = stamp(&path);
                        if now.is_some() && now != seen {
                            seen = now;
                            *out.lock().unwrap_or_else(|e| e.into_inner()) = Some(Config::load(&path));
                        }
                    }
                    Err(_) => return,
                }
            }
        });
        Store { jobs, fresh }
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
}
