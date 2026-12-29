//! Lo que tarda: abrir el juego, ponerle LeX y cambiar sus gráficos. Va en su
//! propio hilo para que la ventana no se pare nunca.

use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime};

use eframe::egui::Context;
use lex_core::GameKeys;
use lex_pack::{Game, install, speed};
use lex_ui::home::Stage;
use lex_ui::menu::Check;

use crate::data::{self, Own};
use crate::inject::{self, Failure, Running};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Job {
    Play,
    Speed(usize),
    /// Los gráficos de antes de LeX.
    Restore,
    /// Quitar LeX del juego.
    Remove,
}

/// Lo que la ventana enseña.
#[derive(Clone, Debug)]
pub struct Status {
    pub stage: Stage,
    pub note: Option<(bool, String)>,
    pub version: Option<String>,
    pub speed: Option<usize>,
    pub pending: Option<Option<usize>>,
    pub can_restore: bool,
    pub facts: Vec<(&'static str, String, bool)>,
    pub checks: Vec<Check>,
    /// Las teclas que tienes puestas en el juego.
    pub keys: GameKeys,
    /// Cuántas veces se ha entrado en el juego desde aquí.
    pub entered: u32,
}

pub struct Work {
    jobs: Sender<Job>,
    status: Arc<Mutex<Status>>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Work {
    pub fn start(ctx: Context) -> Work {
        let status = Arc::new(Mutex::new(Status { stage: Stage::Missing, note: None, version: None, speed: None, pending: Own::load().pending, can_restore: false, facts: Vec::new(), checks: Vec::new(), keys: GameKeys::default(), entered: 0 }));
        let (jobs, inbox) = channel();
        let shared = status.clone();
        let mut w = Worker { status: shared, ctx, game: None, looked: None, running: None, seen: None, opened: None };
        // Lo primero que se ve ya es lo de verdad.
        w.find();
        w.look();
        _ = std::thread::Builder::new().name("lex-juego".into()).spawn(move || w.serve(&inbox));
        Work { jobs, status }
    }
    pub fn ask(&self, job: Job) {
        _ = self.jobs.send(job);
    }
    pub fn status(&self) -> Status {
        lock(&self.status).clone()
    }
}

struct Worker {
    status: Arc<Mutex<Status>>,
    ctx: Context,
    game: Option<Game>,
    looked: Option<Instant>,
    /// El juego abierto. Mientras no se cierre no hay que volver a buscarlo.
    running: Option<Running>,
    /// Cuándo cambiaron por última vez los gráficos del juego.
    seen: Option<(Option<SystemTime>, bool)>,
    /// Cuándo se abrió el juego desde aquí, hasta comprobar que sigue con sus paquetes.
    opened: Option<Instant>,
}

impl Worker {
    fn serve(&mut self, inbox: &Receiver<Job>) {
        loop {
            match inbox.recv_timeout(Duration::from_secs(1)) {
                Ok(job) => {
                    match job {
                        Job::Play => self.play(),
                        Job::Speed(i) => self.speed(Some(i)),
                        Job::Restore => self.speed(None),
                        Job::Remove => self.remove(),
                    }
                    self.look();
                }
                Err(RecvTimeoutError::Timeout) => self.look(),
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    fn change(&self, f: impl FnOnce(&mut Status)) {
        f(&mut lock(&self.status));
        self.ctx.request_repaint();
    }
    fn say(&self, good: bool, what: impl Into<String>) {
        let what = what.into();
        self.change(|s| s.note = Some((good, what)));
    }
    fn busy(&self, what: &'static str, done: f32) {
        self.change(|s| (s.stage, s.note) = (Stage::Busy(what, done), None));
    }

    fn find(&mut self) {
        if self.game.is_none() && self.looked.is_none_or(|t| t.elapsed() > Duration::from_secs(4)) {
            self.looked = Some(Instant::now());
            self.game = Game::find();
            let version = self.game.as_ref().and_then(Game::version);
            self.change(|s| s.version = version);
        }
    }

    /// Cómo está todo ahora. Se llama cada segundo: solo mira lo que cambia.
    fn look(&mut self) {
        self.find();
        if self.running.as_ref().is_none_or(|r| !r.alive()) {
            self.running = inject::game_process().and_then(Running::new);
        }
        let stage = match (&self.running, &self.game) {
            (Some(r), _) if inject::inside(r.pid) => Stage::Active,
            (Some(_), _) => Stage::Open,
            (None, None) => Stage::Missing,
            (None, Some(_)) => Stage::Ready,
        };
        let was = lock(&self.status).stage;
        if stage == Stage::Ready && lock(&self.status).pending.is_some() {
            // El juego se cerró: ya se pueden cambiar sus gráficos.
            self.settle();
        }
        if stage != was {
            self.change(|s| {
                // Lo que se dijo de la partida anterior ya no vale.
                if was == Stage::Active || stage == Stage::Active {
                    s.note = None;
                }
                s.stage = stage;
            });
        }
        let Some(game) = &self.game else { return };
        if stage == Stage::Active && self.opened.is_some_and(|t| t.elapsed() > Duration::from_secs(12)) {
            self.opened = None;
            if !install::is_first(game) {
                self.say(false, "Minecraft se quitó los paquetes al abrirse: le pasa si la vez anterior se cerró mientras cargaba. Ciérralo y pulsa JUGAR otra vez.");
            }
        }
        let options = game.current().map(|h| h.join("minecraftpe").join("options.txt"));
        let now = (options.and_then(|o| std::fs::metadata(o).ok()?.modified().ok()), stage == Stage::Active);
        if self.seen.is_none() || self.seen != Some(now) {
            self.seen = Some(now);
            self.read();
        }
    }

    /// Los gráficos puestos y las comprobaciones de «Estado».
    fn read(&self) {
        let Some(game) = &self.game else { return };
        let values = game.current().map(|h| Game::options(&h)).unwrap_or_default();
        let (first, client) = (install::is_first(game), data::has_client());
        let checks = vec![
            Check { name: "Minecraft", ok: Some(true), detail: game.version().map_or("Encontrado".into(), |v| format!("Versión {v}")) },
            Check { name: "Cliente", ok: Some(client), detail: if client { format!("LeX {}", env!("CARGO_PKG_VERSION")) } else { "Falta LeXClient.dll".into() } },
            Check { name: "Por encima de los servidores", ok: first.then_some(true), detail: if first { "LeX es el primero de tus paquetes" } else { "Se pone al pulsar Jugar" }.into() },
        ];
        self.change(|s| {
            s.speed = speed::current(&values);
            s.facts = speed::facts(&values).into_iter().map(|f| (f.name, f.value, f.good)).collect();
            s.can_restore = speed::can_restore(game);
            s.checks = checks;
            s.keys = GameKeys::read(&values);
        });
    }

    fn play(&mut self) {
        self.looked = None;
        self.find();
        if let Some(r) = self.running.as_ref().filter(|r| r.alive())
            && inject::inside(r.pid)
        {
            inject::to_front(r.pid);
            return;
        }
        let Some(game) = &self.game else { return self.say(false, "No se encuentra Minecraft. Instala Minecraft for Windows desde Microsoft Store.") };
        self.busy("Preparando el cliente", 0.06);
        let dll = match data::client() {
            Ok(p) => p,
            Err(e) => return self.say(false, e),
        };
        let mut restart = false;
        match inject::game_process().and_then(Running::new) {
            // Con el juego abierto, sus paquetes ya están leídos.
            Some(_) => restart = !install::is_first(game),
            None => {
                self.settle();
                self.busy("Preparando tus cosméticos", 0.16);
                if let Err(e) = install::run_if_needed(game, &data::wearing(), &data::start(game), &data::who()) {
                    return self.say(false, format!("No se pudieron poner los cosméticos: {e}"));
                }
                self.busy("Abriendo Minecraft", 0.42);
                if !inject::open_game() {
                    return self.say(false, "Windows no pudo abrir Minecraft. Ábrelo tú y pulsa otra vez.");
                }
            }
        }
        let begin = Instant::now();
        let pid = loop {
            match inject::game_process() {
                Some(pid) if inject::has_window(pid) => break pid,
                _ if begin.elapsed() > Duration::from_secs(150) => return self.say(false, "Minecraft no llegó a abrirse a tiempo. Inténtalo otra vez."),
                _ => {}
            }
            // Mientras carga se avanza cada vez más despacio.
            self.busy("Abriendo Minecraft", 0.42 + 0.40 * (1.0 - (-begin.elapsed().as_secs_f32() / 9.0).exp()));
            std::thread::sleep(Duration::from_millis(250));
        };
        self.busy("Poniendo LeX", 0.88);
        match inject::wait_and_load(&dll, Duration::from_secs(20)) {
            Ok(_) => {}
            Err(Failure::NotFound) => return self.say(false, "Minecraft se cerró antes de tiempo. Inténtalo otra vez."),
            Err(Failure::Denied) => return self.say(false, "Windows no permitió entrar en el juego. Ciérralo y ábrelo desde aquí."),
            Err(Failure::NotLoaded) => return self.say(false, "No se pudo cargar LeX. Revisa si tu antivirus lo bloqueó."),
        }
        // El cliente avisa él mismo de que está en marcha.
        let begin = Instant::now();
        while !inject::inside(pid) {
            if begin.elapsed() > Duration::from_secs(10) {
                return self.say(false, "LeX entró en el juego, pero no arrancó. Cierra Minecraft y vuelve a intentarlo.");
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        self.busy("Listo", 1.0);
        self.running = Running::new(pid);
        self.opened = Some(Instant::now());
        self.change(|s| {
            s.stage = Stage::Active;
            s.entered += 1;
        });
        if restart {
            self.say(true, "LeX está activo. Para ver los cosméticos, cierra Minecraft y ábrelo desde aquí.");
        }
    }

    /// Pone los gráficos que estaban esperando a que se cerrara el juego.
    fn settle(&self) {
        let Some(game) = &self.game else { return };
        let Some(wanted) = lock(&self.status).pending else { return };
        let done = match wanted {
            Some(i) => speed::apply(game, &speed::PRESETS[i]).map(|()| true),
            None => speed::restore(game),
        };
        if let Err(e) = done {
            self.say(false, format!("No se pudieron cambiar los gráficos: {e}"));
        }
        self.wait_for(None);
    }
    fn wait_for(&self, what: Option<Option<usize>>) {
        self.change(|s| s.pending = what);
        Own { pending: what, ..Own::load() }.save();
    }

    fn speed(&mut self, which: Option<usize>) {
        if self.game.is_none() {
            return self.say(false, "No se encuentra Minecraft.");
        }
        self.wait_for(Some(which));
        if inject::game_process().is_none() {
            self.settle();
            self.seen = None;
        }
    }

    fn remove(&mut self) {
        let Some(game) = &self.game else { return self.say(false, "No se encuentra Minecraft.") };
        if inject::game_process().is_some() {
            return self.say(false, "Cierra Minecraft y vuelve a pulsar Quitar.");
        }
        let done = install::remove(game).and_then(|()| speed::restore(game).map_err(|e| e.to_string()));
        match done {
            Ok(_) => self.say(true, "Minecraft quedó como estaba antes de LeX."),
            Err(e) => self.say(false, format!("No se pudo quitar: {e}")),
        }
        self.wait_for(None);
        self.seen = None;
    }
}
