//! El cliente visto desde un fotograma: módulos, HUD, menú y teclas.

mod frames;
pub mod icons;
pub use icons::content;
mod paint;
mod store;
mod tweaks;

use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::Ordering;

use egui::{ColorImage, Rect, TextureHandle, TextureOptions, Ui, pos2, vec2};
use lex_cosmetics::arms::Tool;
use lex_cosmetics::catalog::Slot;
use lex_core::channel::value;
use lex_core::config::Profiles;
use lex_core::{Color, Config, GameKeys, Key, Module, Value};
use lex_ui::closet::Dress;
use lex_ui::editor::{self, Editor};
use lex_ui::hud::{self, HudData, Rival};
use lex_ui::kit::{self, Kit};
use lex_ui::menu::{self, Check, Env, Menu};
use lex_ui::sheet;
use lex_ui::tab::{self, Person};
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Threading::GetCurrentProcess;

use crate::info;
use crate::game::world::{self, Event};
use crate::game::{effects, hands, held, items, molang, offsets, options, outline, packs, pet, players, sounds, swirls, view, wardrobe, weapons};
use crate::input::{ESCAPE, Input, LBUTTON, RBUTTON, RETURN, gameinput, window};
#[cfg(feature = "dev")]
use crate::warning;
use crate::{careful, gfx, net};
use frames::{Frames, Hitch, Hitches};
use icons::Icons;
use paint::Paint;
use store::Store;
use tweaks::Tweaks;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum View {
    Closed,
    Menu,
    Editor,
}

/// Por qué el juego enseña el cursor.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Why {
    Playing,
    Chat,
    Pause,
    Other,
}

struct Toast {
    text: String,
    on: bool,
    at: f64,
}

/// Lo que abarca de arriba abajo la lente con la que el juego dibuja tu mano. Medido.
const HAND_FOV: f32 = 70.0;
/// El cartel de cada jugador va a esta altura sobre sus ojos, en bloques.
const ABOVE: f32 = 0.775;
/// Lo que sube tu nombre para no caer sobre unos cuernos o un sombrero alto. El
/// cartel empieza a 0,64 bloques de los ojos y la cabeza acaba a 0,285.
fn hat() -> f32 {
    let on = wardrobe::worn(Slot::Head).and_then(|i| lex_cosmetics::catalog::of(Slot::Head).get(i));
    let tall = on.map_or(0.0, |i| i.rise());
    (0.285 + tall * 0.0586 + 0.04 - 0.64).max(0.0)
}
/// El chat, en píxeles de la interfaz del juego: ancho, distancia al borde de
/// abajo y alto cerrado y abierto. Igual que en el paquete de LeX.
const CHAT_WIDE: f32 = 272.0;
const CHAT_LOW: f32 = 42.0;
const CHAT_LINES: f32 = 96.0;
const CHAT_OPEN: f32 = 142.0;
/// Lo que dura un aviso de «encendido» o «apagado».
const TOAST: f64 = 1.8;
/// Lo que dura el recordatorio de la tecla al entrar en un mundo.
const WELCOME: f64 = 2.0;
const OPENING: f64 = 0.16;
const CLOSING: f64 = 0.10;

const ALT: u16 = 0x12;
const CONTROL: u16 = 0x11;
const SHIFT: u16 = 0x10;

/// Una captura pedida: si va sin el HUD de LeX y dónde se guarda.
pub struct Shot {
    pub clean: bool,
    pub path: PathBuf,
}

pub struct App {
    config: Config,
    path: PathBuf,
    store: Store,
    /// Cuándo cambió algo que todavía no se ha guardado.
    dirty: Option<f64>,
    profiles: Profiles,
    kit: Option<Kit>,
    icons: Icons,
    menu: Menu,
    editor: Editor,
    view: View,
    /// Cuándo se abrió o se cerró lo que hay en `view`.
    turned: f64,
    /// Lo que se está cerrando, mientras se desvanece.
    leaving: View,
    why: Why,
    /// El HUD se estaba dibujando en el fotograma anterior.
    hud_on: bool,
    /// Última tecla de las que abren algo en el juego.
    opener: (u8, f64),
    /// Tecla que cerró el menú: el juego no la ve hasta que se suelta.
    muted: Option<(u8, f64)>,
    /// Modificador pulsado mientras se elige una tecla.
    modifier: u8,
    watch: Vec<u8>,
    game_keys: GameKeys,
    data: HudData,
    frames: Frames,
    pub hitches: Hitches,
    /// Lo último que ha pasado en la partida, y cuándo.
    lately: (&'static str, f64),
    tweaks: Tweaks,
    toasts: VecDeque<Toast>,
    checks: Vec<Check>,
    dress: Dress,
    next_second: f64,
    last: f64,
    last_show: f64,
    size: [i32; 2],
    guiscale: i32,
    stopwatch: (f32, bool),
    clock: PlayTime,
    faces: Faces,
    hit_at: f64,
    alert: Option<(String, f64)>,
    worn: [bool; 4],
    shot: Option<Shot>,
    paint: Paint,
    next_paint: f64,
    welcome: Welcome,
    /// Cuándo se pulsó Intro en el chat y fotogramas desde entonces.
    sent: Option<(f64, u32)>,
    record: u32,
    /// Se están probando módulos: nada se guarda.
    #[cfg(feature = "dev")]
    trial: bool,
}

/// El recordatorio de la tecla: sale solo al entrar en un mundo.
struct Welcome {
    /// Última vez que se estaba dentro de uno.
    inside: f64,
    /// Has entrado y todavía no se ha enseñado.
    due: bool,
    at: f64,
}

impl Welcome {
    /// `inside`: hay un mundo cargado. `playing`: ya se puede jugar.
    fn tick(&mut self, inside: bool, playing: bool, now: f64) {
        if inside {
            // Reaparecer o cambiar de sala no es entrar.
            if now - self.inside > 8.0 && now - self.at > 120.0 {
                self.due = true;
            }
            self.inside = now;
        }
        if self.due && inside && playing {
            (self.due, self.at) = (false, now);
        }
    }

    /// Cuánto se ve ahora, de 0 a 1.
    fn alpha(&self, now: f64) -> f32 {
        let age = now - self.at;
        if age >= WELCOME { 0.0 } else { (age / 0.22).min((WELCOME - age) / 0.28).clamp(0.0, 1.0) as f32 }
    }
}

/// Cuánto se ha jugado hoy. Se guarda para que cerrar el juego no lo borre.
struct PlayTime {
    path: PathBuf,
    day: String,
    seconds: f64,
    saved: f64,
}

impl PlayTime {
    fn load(path: PathBuf, day: String) -> PlayTime {
        let j = read_json(&path);
        let seconds = if j["dia"].as_str() == Some(&day) { j["segundos"].as_f64().unwrap_or(0.0) } else { 0.0 };
        PlayTime { path, day, seconds, saved: seconds }
    }

    fn add(&mut self, dt: f64, day: &str, store: &Store) {
        if day != self.day {
            (self.day, self.seconds, self.saved) = (day.into(), 0.0, 0.0);
        }
        self.seconds += dt;
        if self.seconds - self.saved > 30.0 {
            self.saved = self.seconds;
            store.save(self.path.clone(), &serde_json::json!({ "dia": self.day, "segundos": self.seconds.round() }));
        }
    }
}

fn down(input: &Input, key: Key) -> bool {
    key.is_set() && input.down(key.code as u8) && held_with(input, key)
}
fn pressed(input: &Input, key: Key) -> bool {
    key.is_set() && input.pressed(key.code as u8) && held_with(input, key)
}
/// Los modificadores que pide el atajo están pulsados. Llevar otros no
/// importa: se puede ir corriendo con Ctrl.
fn held_with(input: &Input, key: Key) -> bool {
    [(key.control, CONTROL), (key.alt, ALT), (key.shift, SHIFT)].into_iter().all(|(needed, code)| !needed || input.down(code as u8))
}

fn read_json(path: &std::path::Path) -> serde_json::Value {
    std::fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// Letra de Windows, para lo que no traen las de LeX.
fn system_font() -> Option<Vec<u8>> {
    std::fs::read(PathBuf::from(std::env::var_os("WINDIR")?).join("Fonts").join("segoeui.ttf")).ok()
}

fn local_time() -> (String, [u32; 3], String) {
    let t = unsafe { GetLocalTime() };
    let day = format!("{:04}-{:02}-{:02}", t.wYear, t.wMonth, t.wDay);
    let clock = [t.wHour, t.wMinute, t.wSecond].map(u32::from);
    let file = format!("{day}_{:02}.{:02}.{:02}.{:03}", clock[0], clock[1], clock[2], t.wMilliseconds);
    (day, clock, file)
}

fn memory_mb() -> u32 {
    let mut m = PROCESS_MEMORY_COUNTERS::default();
    let size = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &mut m, size) }.map_or(0, |()| (m.WorkingSetSize >> 20) as u32)
}

/// Color de un módulo con su modo RGB.
fn rainbow(m: &Module, now: f64) -> Color {
    let c = m.color("Color");
    if m.on("RGB") { Color::from_hsv(now as f32 * 0.22, 0.72, 1.0).with_alpha(c.0[3]) } else { c }
}

fn parts_of(c: Color) -> [f32; 4] {
    c.0.map(|v| f32::from(v) / 255.0)
}

/// Escala de la interfaz del juego para una ventana de este tamaño.
fn gui_scale(size: [i32; 2], offset: i32) -> i32 {
    let most = (size[0] / 320).min(size[1] / 240).max(1);
    (most + offset).clamp(1, most)
}

impl App {
    pub fn new() -> App {
        let dir = crate::dir();
        let path = dir.join("client.json");
        let config = Config::load(&path);
        let (day, ..) = local_time();
        let mut app = App {
            store: Store::start(path.clone()),
            dirty: None,
            profiles: Profiles::new(&dir),
            kit: None,
            icons: Icons::new(),
            menu: Menu::default(),
            editor: Editor::default(),
            view: View::Closed,
            turned: -9.0,
            leaving: View::Closed,
            why: Why::Other,
            hud_on: false,
            opener: (0, -9.0),
            muted: None,
            modifier: 0,
            watch: Vec::new(),
            game_keys: GameKeys::default(),
            data: HudData::default(),
            frames: Frames::default(),
            hitches: Hitches::default(),
            lately: ("nada", -99.0),
            tweaks: Tweaks::new(dir.clone()),
            toasts: VecDeque::new(),
            checks: Vec::new(),
            dress: Dress::default(),
            next_second: 0.0,
            last: 0.0,
            last_show: 0.0,
            size: [0; 2],
            guiscale: 0,
            stopwatch: (0.0, false),
            clock: PlayTime::load(dir.join("tiempo.json"), day),
            faces: Faces::default(),
            hit_at: -9.0,
            alert: None,
            worn: [false; 4],
            shot: None,
            paint: Paint::new(),
            next_paint: 0.0,
            welcome: Welcome { inside: -99.0, due: false, at: -999.0 },
            sent: None,
            record: read_json(&dir.join("bajas.json"))["record"].as_u64().unwrap_or(0) as u32,
            #[cfg(feature = "dev")]
            trial: false,
            config,
            path,
        };
        let record = app.record;
        world::with(|w| w.combat.best = record);
        app.applied();
        app
    }

    /// Un contexto nuevo (al empezar o si el juego cambia de tarjeta gráfica).
    pub fn prepare(&mut self, context: &egui::Context) {
        kit::install_fonts(context, icons::font(), system_font());
        let mut kit = Kit::new(context);
        kit.clipboard = || Some(crate::input::clipboard()).filter(|t| !t.is_empty());
        kit.game_keys = self.game_keys.clone();
        self.faces = Faces::default();
        self.icons.again();
        self.kit = Some(kit);
    }

    pub fn keys(&self) -> impl Iterator<Item = u8> + '_ {
        self.watch.iter().copied()
    }

    /// La configuración ha cambiado: lo que depende de ella se pone al día.
    fn applied(&mut self) {
        if self.game_keys.make_room(&mut self.config) {
            self.dirty = Some(crate::now());
        }
        if let Some(kit) = &mut self.kit {
            kit.game_keys = self.game_keys.clone();
        }
        let c = &self.config;
        let mut all: Vec<u16> = vec![c.theme.menu_key.code, ALT, CONTROL, SHIFT];
        all.extend(c.modules.iter().map(|m| m.keybind.code));
        all.extend(c.modules.iter().flat_map(|m| &m.settings).filter_map(|s| if let Value::Key(k) = s.value { Some(k.code) } else { None }));
        all.extend(self.game_keys.moves.iter().chain(&self.game_keys.chat).map(|k| u16::from(*k)));
        self.watch = all.into_iter().filter(|k| (1..256).contains(k)).map(|k| k as u8).collect();
        self.watch.sort_unstable();
        self.watch.dedup();

        let other = match c.theme.own_packs {
            1 => packs::Others::Below,
            2 => packs::Others::Above,
            _ => packs::Others::Needed,
        };
        packs::configure(true, other);
        let (hearts, name, cape) = (c.module("Vida de jugadores"), c.module("Nombre en F5"), c.module("Física de capa"));
        let (plates, estimate) = (hearts.enabled, hearts.on("Estimar si no la envían"));
        let own = plates && hearts.on("También la tuya en F5");
        world::with(|w| (w.plates, w.estimate, w.own_plate) = (plates, estimate, own));
        let bit = |on: bool| f32::from(u8::from(on));
        world::set_value(value::SWITCH, Some([bit(cape.enabled), bit(name.enabled), hearts.choice("Estilo") as f32, bit(own)]));
        let m = c.module("Física de objetos");
        items::configure(m.enabled, m.float("Giro al caer"), m.float("Tamaño"), m.float("Altura"));
        let m = c.module("Primera persona limpia");
        swirls::configure(m.enabled && m.on("Tu estela"), m.enabled && m.on("Tus pociones"));
        let m = c.module("Sonidos de combate");
        let own = Some(m.choice("Al golpear")).filter(|i| m.enabled && *i > 0).and_then(|i| lex_core::catalog::HIT_SOUNDS.get(i));
        sounds::configure(own.map(|name| (*name, m.float("Volumen"))), m.on("Solo el tuyo"));
        let m = c.module("Armas 3D");
        let tools = Tool::ALL.map(|t| match m.choice("Herramientas") {
            0 => true,
            1 => matches!(t, Tool::Sword | Tool::Pickaxe | Tool::Bow),
            _ => m.on(t.name()),
        });
        weapons::configure(weapons::How { on: m.enabled, hit: m.on("Efecto propio al golpear"), arrow: m.on("Flecha propia"), everyone: m.on("También las de los demás"), tools });
        world::set_value(value::WEAPON, Some([bit(m.enabled && m.on("Estela al golpear")), 0.0, 0.0, 0.0]));
        let m = c.module("Borde de bloque");
        outline::configure(m.enabled.then(|| outline::How { mode: m.choice("Modo de color"), color: m.color("Color"), second: m.color("Segundo color"), speed: m.float("Velocidad"), thick: m.float("Grosor"), neon: m.choice("Estilo") == 1 }));
        let m = c.module("Objeto en la mano");
        for (which, side, skip) in [(value::HAND_RIGHT, 1.0, 2), (value::HAND_LEFT, -1.0, 1)] {
            let at = |name: &str, by: f32| m.float(name) * by + value::HAND_ZERO;
            // Separar es apartar cada mano hacia su lado.
            let how = || [m.float("Tamaño"), at("Separación", side), at("Altura", 1.0), at("Distancia", 1.0)];
            world::set_value(which, (m.enabled && m.choice("Mano") != skip).then(how));
        }
        // Lo que coloca el juego se mide en bloques, no en dieciseisavos.
        let by = |name: &str| m.float(name) / 16.0;
        held::configure([(1.0, 2), (-1.0, 1)].map(|(side, skip)| (m.enabled && m.choice("Mano") != skip).then(|| [m.float("Tamaño"), by("Separación") * side, by("Altura"), by("Distancia")])));
        let out = |skip: usize| if m.on("También en tercera persona") && m.choice("Mano") != skip { m.float("Tamaño") } else { 1.0 };
        world::set_value(value::HAND_OUT, m.enabled.then(|| [out(2), out(1), 0.0, 0.0]));
        self.tweaks.hurry();
    }

    fn changed(&mut self, now: f64) {
        self.dirty = Some(now);
        self.applied();
    }

    /// Órdenes de prueba: cambian módulos sin tocar lo guardado.
    #[cfg(feature = "dev")]
    fn wish(&mut self, line: &str) {
        if line == "restaurar" {
            self.config = Config::load(&self.path);
            (self.dirty, self.trial) = (None, false);
        } else if let Some((id, what)) = line.split_once('|')
            && let Some(m) = self.config.modules.iter_mut().find(|m| m.id == id)
        {
            self.trial = true;
            match what.split_once('=') {
                None => m.enabled = what == "si",
                Some((name, v)) => {
                    let Some(s) = m.setting_mut(name) else { return warning!("prueba: no existe {name}") };
                    let number = v.parse::<f32>().unwrap_or_default();
                    s.value = match s.value {
                        Value::Bool(_) => Value::Bool(v == "si"),
                        Value::Float(_) => Value::Float(number),
                        Value::Int(_) => Value::Int(number as i32),
                        Value::Choice(_) => Value::Choice(number as usize),
                        Value::Color(_) => Value::Color(lex_core::Color::from_argb(u32::from_str_radix(v, 16).unwrap_or_default())),
                        Value::Key(_) => Value::Key(Key { code: number as u16, ..Default::default() }),
                    };
                }
            }
        } else {
            return warning!("prueba: no se entiende {line}");
        }
        self.applied();
    }

    fn save(&mut self) {
        #[cfg(feature = "dev")]
        if self.trial {
            self.dirty = None;
        }
        if self.dirty.take().is_some() {
            self.store.save(self.path.clone(), &self.config.to_json());
        }
    }

    pub fn menu_open(&self) -> bool {
        self.view != View::Closed
    }

    /// Hay que volver a dibujar en cada fotograma.
    pub fn moving(&self, now: f64) -> bool {
        self.menu_open() || now - self.turned < CLOSING + 0.05
    }

    fn turn(&mut self, to: View, now: f64) {
        if self.view == to {
            return;
        }
        (self.leaving, self.view, self.turned) = (self.view, to, now);
        self.lately = ("abrir o cerrar el menú", now);
        self.modifier = 0;
        _ = window::take_key();
        if to == View::Closed {
            self.save();
        }
    }

    /// Cierra y evita que el juego vea la tecla con la que se cerró.
    fn close(&mut self, key: u8, now: f64) {
        self.turn(View::Closed, now);
        if key != 0 {
            gameinput::mute(key, true);
            self.muted = Some((key, now));
        }
    }

    fn toast(&mut self, text: impl Into<String>, on: bool, now: f64) {
        self.toasts.push_back(Toast { text: text.into(), on, at: now });
        if self.toasts.len() > 3 {
            self.toasts.pop_front();
        }
    }

    /// En cada fotograma del juego, se dibuje o no.
    pub fn tick(&mut self, input: &Input, size: [i32; 2], now: f64) {
        let dt = (now - self.last) as f32;
        self.last = now;
        self.size = size;
        let lex = crate::overlay::LAST.load(Ordering::Relaxed) as f32 / 1e6;
        let after = (self.lately.0, (now - self.lately.1) as f32);
        #[cfg(feature = "dev")]
        crate::dev::paced(now, dt, lex, after);
        if self.frames.add(now, dt) && input.focused {
            self.hitches.add(Hitch { at: now, took: dt, lex, after });
        }
        if let Some(fresh) = self.store.take().filter(|_| self.dirty.is_none() && !self.menu_open()) {
            self.config = fresh;
            self.applied();
        }
        // Lo que tienes puesto en el juego, y otra vez cuando lo cambies en sus ajustes.
        if let Some(chosen) = self.store.chosen() {
            self.guiscale = chosen.guiscale.unwrap_or(self.guiscale);
            if chosen.keys != self.game_keys {
                self.game_keys = chosen.keys;
                self.applied();
            }
        }
        #[cfg(feature = "dev")]
        if let Some(open) = crate::dev::MENU.lock().unwrap_or_else(|e| e.into_inner()).take() {
            self.turn(if open { View::Menu } else { View::Closed }, now);
        }
        #[cfg(feature = "dev")]
        if crate::dev::EDITOR.swap(false, Ordering::Relaxed) {
            self.trial = true;
            self.editor = Editor::with(None);
            self.turn(View::Editor, now);
        }
        #[cfg(feature = "dev")]
        for line in crate::dev::wishes() {
            self.wish(&line);
        }
        self.reason(input, now);
        self.finish_chat(input, now);
        if let Some((key, _)) = self.muted {
            if input.down(key) {
                self.muted = Some((key, now));
            } else if self.muted.is_some_and(|m| now - m.1 > 0.12) {
                gameinput::mute(key, false);
                self.muted = None;
            }
        }
        match gfx::SAVED.swap(0, Ordering::Relaxed) {
            1 => self.toast("Captura guardada en Imágenes\\LeX Client", true, now),
            2 => self.toast("No se pudo guardar la captura", false, now),
            _ => {}
        }
        let playing = input.gameplay && !self.menu_open();
        // Sin el paquete de LeX no se sabe si hay un mundo: vale la primera vez.
        let inside = if molang::greeted() { world::with(|w| w.inside(now)) } else { input.gameplay && self.welcome.at < 0.0 };
        self.welcome.tick(inside, playing, now);
        self.shortcuts(input, playing, now);
        self.watch_world(input, playing, now);
        careful::tick(now);
        self.tweaks.tick(&self.config, &self.game_keys, input, playing, now, dt);
        if self.tweaks.adopt(&mut self.config) {
            self.changed(now);
        }
        if self.stopwatch.1 {
            self.stopwatch.0 += dt;
        }
        if self.dirty.is_some_and(|at| now - at > 0.8) {
            self.save();
        }
        if now >= self.next_paint {
            self.next_paint = now + 0.1;
            self.paint.plain = self.icons.plain.clone();
            self.paint.tick(&self.config);
        }
        if now >= self.next_second {
            self.each_second(input, now);
        }
    }

    /// Como en Java, el chat se cierra al enviar. El juego solo lo cierra solo con
    /// las órdenes: si un momento después de Intro sigue abierto, se pulsa Esc.
    fn finish_chat(&mut self, input: &Input, now: f64) {
        if self.why != Why::Chat || input.gameplay || self.menu_open() {
            self.sent = None;
        } else if input.typed(RETURN) && now - self.opener.1 > 0.25 {
            self.sent = Some((now, 0));
        } else if let Some((at, frames)) = &mut self.sent {
            *frames += 1;
            if *frames >= 5 && now - *at > 0.12 {
                self.sent = None;
                window::press(ESCAPE);
            }
        }
    }

    /// Averigua qué ha abierto el juego cuando enseña el cursor.
    fn reason(&mut self, input: &Input, now: f64) {
        if let Some(k) = [ESCAPE].iter().chain(&self.game_keys.chat).find(|k| input.typed(**k)) {
            // Con el chat abierto, las letras no abren nada.
            if self.why != Why::Chat || input.gameplay {
                self.opener = (*k, now);
            }
        }
        if self.menu_open() {
            return;
        }
        if input.gameplay {
            self.why = Why::Playing;
        } else if self.why == Why::Playing {
            let recent = now - self.opener.1 < 0.6;
            self.why = match self.opener.0 {
                _ if !input.focused => Why::Pause,
                ESCAPE if recent => Why::Pause,
                k if recent && self.game_keys.chat.contains(&k) => Why::Chat,
                _ => Why::Other,
            };
        }
    }

    fn shortcuts(&mut self, input: &Input, playing: bool, now: f64) {
        let theme = self.config.theme;
        if pressed(input, theme.menu_key) {
            let writing = self.kit.as_ref().is_some_and(|k| k.capturing || k.writing);
            match self.view {
                // Como en Java, solo jugando: en las pantallas del juego se escribe.
                View::Closed if playing => {
                    self.menu = Menu::default();
                    self.turn(View::Menu, now);
                    return;
                }
                View::Menu | View::Editor if !writing => {
                    self.close(theme.menu_key.code as u8, now);
                    return;
                }
                _ => {}
            }
        }
        if !playing {
            return;
        }
        let toggled: Vec<usize> = self.config.modules.iter().enumerate().filter(|(_, m)| m.bindable && pressed(input, m.keybind)).map(|(i, _)| i).collect();
        for i in toggled {
            let m = &mut self.config.modules[i];
            m.enabled = !m.enabled;
            let (text, on) = (format!("{} {}", m.label, if m.enabled { "activado" } else { "desactivado" }), m.enabled);
            self.toast(text, on, now);
            self.changed(now);
        }
        let watch = self.config.module("Cronómetro");
        let (run, clear) = (watch.enabled && pressed(input, watch.key("Iniciar o parar")), watch.enabled && pressed(input, watch.key("Poner a cero")));
        if run {
            self.stopwatch.1 = !self.stopwatch.1;
        }
        if clear {
            self.stopwatch.0 = 0.0;
        }
        let photo = self.config.module("Capturas");
        if photo.enabled && pressed(input, photo.key("Tecla")) && self.shot.is_none() {
            let folder = std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_default().join("Pictures").join("LeX Client");
            self.shot = Some(Shot { clean: photo.on("Sin el HUD de LeX"), path: folder.join(format!("{}.png", local_time().2)) });
        }
    }

    /// La captura que haya pedido el usuario.
    pub fn take_shot(&mut self) -> Option<Shot> {
        self.shot.take()
    }

    fn watch_world(&mut self, input: &Input, playing: bool, now: f64) {
        let (click, busy) = (playing && input.pressed(LBUTTON), playing && input.busy());
        world::glance();
        let events = world::with(|w| {
            if click {
                w.click(now, input.clicks);
            }
            if busy {
                w.stir(now);
            }
            w.tick(now);
            std::mem::take(&mut w.events)
        });
        if !events.is_empty() {
            for (event, name) in [(Event::Strike, "un golpe"), (Event::Kill, "una baja"), (Event::Died, "tu muerte")] {
                if events.contains(&event) {
                    self.lately = (name, now);
                }
            }
            // El de los golpes ya ha sonado: sale en el mismo momento de atacar.
            let m = self.config.module("Sonidos de combate");
            if m.enabled && events.contains(&Event::Kill) {
                sounds::play(lex_core::catalog::HIT_SOUNDS.get(m.choice("Al conseguir una baja")).unwrap_or(&""), m.float("Volumen"));
            }
            if events.contains(&Event::Strike) || events.contains(&Event::Kill) {
                self.hit_at = now;
            }
        }
        let (glow, boxes) = (self.config.module("Color de golpe"), self.config.module("Hitbox"));
        world::set_value(value::HIT, glow.enabled.then(|| parts_of(rainbow(glow, now))));
        world::set_value(value::HITBOX, boxes.enabled.then(|| parts_of(boxes.color("Color"))));
        let bit = |name: &str| f32::from(u8::from(boxes.on(name)));
        // Lo que mide un píxel de la pantalla a un bloque de distancia.
        let pixel = |fov: f32| 2.0 * (fov.clamp(5.0, 170.0) / 2.0).to_radians().tan() / self.size[1].max(1) as f32;
        let fov = options::get("gfx_field_of_view").unwrap_or(70.0);
        outline::seen(pixel(fov));
        let seen = view::fov(self.size, now).unwrap_or(fov);
        world::set_value(value::HITBOX_HOW, boxes.enabled.then(|| [bit("Tu hitbox en F5"), bit("Altura de los ojos"), bit("Hacia dónde mira"), pixel(seen) * boxes.float("Grosor")]));
        // Con tus ojos la mascota se dibuja con la lente de la mano, que no es la del mundo.
        pet::shrink(1.0 - pixel(HAND_FOV) / pixel(seen));
    }

    fn each_second(&mut self, input: &Input, now: f64) {
        self.next_second = now + 1.0;
        if let Some(text) = self.hitches.report(now) {
            info!("{text}");
        }
        let (day, clock, _) = local_time();
        self.data.clock = clock;
        self.data.memory_mb = memory_mb();
        let inside = world::with(|w| w.inside(now));
        if inside || input.gameplay {
            players::touch();
            self.clock.add(1.0, &day, &self.store);
        }
        if inside {
            let others = players::list().into_iter().filter(|o| !o.me).map(|o| o.name).collect();
            let present = world::with(|w| w.me.as_ref().map(|m| m.actor)).and_then(world::present);
            let best = world::with(|w| {
                if let Some(me) = w.me.as_ref().map(|m| m.actor) {
                    players::learn(me);
                    // Se vuelve a leer: otro jugador puede ocupar el sitio de uno que se fue.
                    for p in w.players.iter_mut().filter(|p| now - p.seen < 1.0) {
                        p.name = players::called(p.actor);
                    }
                }
                w.listed(others);
                w.around(now, present.as_deref());
                w.combat.best
            });
            if best > self.record {
                self.record = best;
                self.store.save(crate::dir().join("bajas.json"), &serde_json::json!({ "record": best }));
            }
        }
        sounds::mute(options::get("audio_main") == Some(0.0));
        self.guiscale = options::get("gfx_guiscale_offset").map_or(self.guiscale, |v| v as i32);
        self.checks = checks(now);
    }

    /// Puntos por píxel de la interfaz en esta ventana.
    pub fn scale(&self) -> f32 {
        let chosen = self.config.theme.scale;
        // En una ventana pequeña se encoge lo que haga falta para que quepa el menú.
        let room = lex_ui::menu::LEAST + egui::Vec2::splat(24.0);
        let most = (self.size[0] as f32 / room.x).min(self.size[1] as f32 / room.y).max(0.1);
        if chosen > 0.0 { chosen.min(most) } else { (self.size[1] as f32 / 1080.0).clamp(0.75, 3.0).min(most) }
    }

    /// Cuánto miden las cosas del HUD, en puntos. En la pantalla va de medio en
    /// medio píxel para que la letra del juego salga nítida.
    fn hud_base(&self) -> f32 {
        let pixels = (self.size[1] as f32 / 1080.0 * 2.0).round().max(1.0) / 2.0;
        pixels / self.scale()
    }

    /// La barra de objetos del juego, en puntos.
    fn hotbar(&self) -> Rect {
        let k = gui_scale(self.size, self.guiscale) as f32 / self.scale();
        let (w, h) = (self.size[0] as f32 / self.scale(), self.size[1] as f32 / self.scale());
        Rect::from_min_max(pos2(w / 2.0 - 91.0 * k, h - 22.0 * k), pos2(w / 2.0 + 91.0 * k, h))
    }

    fn collect(&mut self, ui: &Ui, input: &Input, now: f64) {
        let dt = ((now - self.last_show) as f32).clamp(0.0, 0.1);
        self.last_show = now;
        let fade = |level: &mut f32, on: bool| *level = if on { 1.0 } else { (*level - dt / 0.12).max(0.0) };
        let (playing, hotbar) = (input.gameplay && !self.menu_open(), self.hotbar());
        let d = &mut self.data;
        for (level, key) in d.keys.iter_mut().zip(self.game_keys.moves) {
            fade(level, playing && input.down(key));
        }
        for (level, key) in d.mouse.iter_mut().zip([LBUTTON, RBUTTON]) {
            fade(level, playing && input.down(key));
        }
        (d.time, d.fps, d.low, d.cps) = (now, self.frames.fps, self.frames.low, input.cps());
        (d.ping, d.server) = (net::ping(), net::server());
        (d.session, d.stopwatch) = (self.clock.seconds as f32, self.stopwatch.0);
        d.hotbar = Some(hotbar);
        let hands = hands::held();
        // Como en Java: cuenta los bloques y lo que va en montones. De una espada o
        // de una brújula no hay nada que contar.
        d.held = hands[0].as_ref().filter(|h| h.block || h.count > 1).map(|h| (h.count.into(), h.block));
        let keep = self.config.module("Rival").float("Se queda en pantalla");
        let mut rival = None;
        world::with(|w| {
            let inside = w.inside(now);
            let me = w.me.as_ref().filter(|_| inside);
            d.armor = me.map_or([None; 4], |m| m.armor);
            d.position = me.map(|m| m.pos);
            d.yaw = me.map(|m| m.yaw);
            d.speed = me.map(|m| m.speed);
            d.offhand = packs::offhand_slot() && me.is_some_and(|m| m.offhand);
            d.hands = hands.map(|h| h.filter(|_| inside).map(|h| hud::Tool { name: h.name, damage: h.damage, count: h.count }));
            d.effects = if inside { effects::now() } else { Vec::new() };
            d.world = me.map(|m| (m.day as u32, (m.time * 24.0) % 24.0));
            d.combo = w.combat.combo;
            d.reach = w.combat.reach.filter(|r| now - r.1 < 4.0).map(|r| r.0);
            d.accuracy = w.accuracy(now);
            d.combat = w.combat.fight.filter(|f| now - f.1 < 8.0).map(|f| (now - f.0) as f32);
            (d.kills, d.best_streak) = (w.combat.kills, w.combat.best);
            d.show_kills = w.company || w.combat.kills > 0;
            let age = (now - w.combat.hit_at.max(w.combat.strike_at)) as f32;
            if let Some(p) = w.target().filter(|_| inside && age < keep) {
                let (health, estimated) = w.health_of(p);
                rival = Some((p.actor, Rival { name: p.name.clone().unwrap_or_default(), health, max_health: p.max_health.max(1.0), estimated, armor: p.armor.map(|m| m.map(|material| hud::Piece { material, damage: 0 })), distance: w.distance_to(p), head: None, age }));
            }
        });
        d.rival = rival.map(|(other, mut r)| {
            let name = if r.name.is_empty() { players::called(other) } else { Some(std::mem::take(&mut r.name)) };
            r.head = name.as_ref().map(|n| self.faces.of(ui.ctx(), n, players::list().into_iter().find(|o| o.name == *n).and_then(|o| o.face)));
            r.name = name.unwrap_or_else(|| "Rival".into());
            r
        });
    }

    /// Monta la imagen de este fotograma.
    pub fn show(&mut self, ui: &mut Ui, input: &Input, now: f64) {
        self.faces.left = Faces::EACH;
        self.collect(ui, input, now);
        let Some(mut kit) = self.kit.take() else { return };
        self.icons.tick(packs::version(), ui.ctx(), &mut kit);
        let screen = ui.max_rect();
        let p = ui.painter().clone();
        let base = self.hud_base();
        let hidden = options::get("gfx_hidehud").is_some_and(|v| v != 0.0);
        // Como en Java: el HUD es parte de la partida. En el menú, al cargar o al
        // descargar paquetes no hay partida que dibujar, así que no sale nada.
        let on_screen = matches!(self.why, Why::Playing | Why::Chat) && !hidden && world::with(|w| w.on_screen(now));
        if on_screen != std::mem::replace(&mut self.hud_on, on_screen) && on_screen {
            let late = world::with(|w| w.me.as_ref().map_or(0.0, |m| now - m.since));
            // Solo al entrar: después aparece y se va con cada menú.
            if late < 10.0 {
                info!("HUD en pantalla {:.0} ms después de la primera imagen", late * 1000.0);
            }
        }
        // En pausa lo que hay detrás es el menú del juego, no la partida.
        kit.live = (self.why == Why::Playing).then_some(screen.size());
        if on_screen && self.view != View::Editor {
            kit.accent = kit::paint_color(self.config.theme.accent);
            self.data.covered = (self.why == Why::Chat).then(|| self.chat_area(screen, CHAT_OPEN));
            let placed = hud::draw(&p, &kit, &self.config.modules, &self.data, screen, base);
            if self.why == Why::Playing && !self.config.theme.chat_room {
                self.make_room(&placed, screen, now);
            }
            if self.why == Why::Playing {
                self.settle(&p, &kit, screen, base, now);
            }
        }
        if on_screen && self.view == View::Closed {
            self.over_the_game(&p, &kit, ui, input, screen, base, now);
        }

        kit.animations = self.config.theme.animations;
        let since = now - self.turned;
        let t = if kit.animations { (since / OPENING).min(1.0) as f32 } else { 1.0 };
        match self.view {
            View::Closed => {
                // Se desvanece sin quedarse con el ratón: ya se está jugando.
                let left = 1.0 - (since / CLOSING) as f32;
                if kit.animations && left > 0.0 && self.leaving == View::Menu {
                    let mut env = Env { kit: &mut kit, config: &mut self.config, data: &self.data, profiles: &self.profiles, checks: &self.checks, dress: &self.dress, in_game: true, launch: None };
                    self.menu.show(ui, &mut env, left);
                }
                (kit.capturing, kit.writing) = (false, false);
            }
            View::Menu => self.show_menu(ui, &mut kit, input, t, now),
            View::Editor => {
                let back = escape(ui, &kit);
                if back && !self.editor.back() {
                    self.close(ESCAPE, now);
                } else {
                    self.capture(&mut kit, input);
                    for a in self.editor.show(ui, &mut kit, &mut self.config, &self.data, base, t) {
                        match a {
                            editor::Action::Done => self.close(0, now),
                            editor::Action::Changed => self.changed(now),
                        }
                    }
                }
                kit.writing = ui.ctx().egui_wants_keyboard_input();
            }
        }
        let mut below = 0.0;
        let alpha = self.welcome.alpha(now);
        if alpha > 0.0 && self.config.theme.welcome && self.view == View::Closed {
            menu::welcome(&p, &kit, screen, &self.config.theme.menu_key.label(), alpha);
            below = 52.0 * alpha;
        }
        self.show_toasts(&p, screen.translate(vec2(0.0, below)), now);
        self.kit = Some(kit);
    }

    fn show_menu(&mut self, ui: &mut Ui, kit: &mut Kit, input: &Input, t: f32, now: f64) {
        if escape(ui, kit) && !self.menu.back() {
            self.close(ESCAPE, now);
            return;
        }
        self.capture(kit, input);
        self.dress = Dress { worn: Slot::ALL.map(wardrobe::worn), skin: players::own_skin() };
        let mut env = Env { kit, config: &mut self.config, data: &self.data, profiles: &self.profiles, checks: &self.checks, dress: &self.dress, in_game: true, launch: None };
        for a in self.menu.show(ui, &mut env, t) {
            match a {
                menu::Action::Close => self.close(0, now),
                menu::Action::EditHud(module) => {
                    self.editor = Editor::with(module);
                    self.turn(View::Editor, now);
                }
                menu::Action::Changed => self.changed(now),
                menu::Action::Wear(slot, on) => wardrobe::wear(slot, on),
                // Eso es cosa del launcher.
                menu::Action::Order(_) => {}
            }
        }
        kit.writing = ui.ctx().egui_wants_keyboard_input();
    }

    /// La tecla que se está eligiendo. Un modificador solo cuenta al soltarlo:
    /// puede ser el principio de una combinación.
    fn capture(&mut self, kit: &mut Kit, input: &Input) {
        let code = window::take_key();
        if !kit.capturing {
            self.modifier = 0;
            return;
        }
        let is_modifier = |k: u8| matches!(k, 0x10..=0x12 | 0xA0..=0xA5);
        if code != 0 && !is_modifier(code) {
            let with = |k: u16| self.modifier != 0 && input.down(k as u8);
            kit.captured = Some(Key { code: code.into(), control: with(CONTROL), alt: with(ALT), shift: with(SHIFT) });
            self.modifier = 0;
        } else if code != 0 {
            self.modifier = code;
        } else if self.modifier != 0 && ![CONTROL, ALT, SHIFT].iter().any(|k| input.down(*k as u8)) {
            kit.captured = Some(Key::new(self.modifier.into()));
            self.modifier = 0;
        }
    }

    /// Lo que va sobre el juego y no es del HUD que se coloca.
    #[allow(clippy::too_many_arguments)]
    fn over_the_game(&mut self, p: &egui::Painter, kit: &Kit, ui: &Ui, input: &Input, screen: Rect, base: f32, now: f64) {
        let center = screen.center();
        let mark = self.config.module("Marcador de golpe");
        let age = (now - self.hit_at) as f32;
        if mark.enabled && age < hud::MARK {
            hud::hit_mark(p, center, age, kit::paint_color(mark.color("Color")), mark.float("Tamaño") * base);
        }
        self.aim(p, kit, center, now);
        let me = world::with(|w| w.me.clone().filter(|m| now - m.seen < 0.5));
        if let Some(me) = me {
            let low = self.config.module("Aviso de vida baja");
            let least = low.int("Avisar por debajo de") as f32;
            if low.enabled && me.alive && me.health > 0.0 && me.health <= least {
                // Late más fuerte cuanto menos queda.
                let need = 1.0 - (me.health - 1.0).max(0.0) / least.max(1.0);
                hud::danger(p, screen, (0.45 + 0.55 * need) * (0.8 + 0.2 * (now * 6.0).sin() as f32));
            }
            self.wear(&me.armor, now);
            let tag = self.config.module("Nombre en F5");
            let name = players::own_name();
            if tag.enabled && me.alive && !me.first_person && !name.is_empty() {
                let fov = view::fov(self.size, now).or_else(|| options::get("gfx_field_of_view")).unwrap_or(70.0);
                // De frente, la cámara te mira a ti: sube cuando tú miras al suelo.
                let down = if options::get(tweaks::VIEW) == Some(2.0) { -me.pitch } else { me.pitch };
                if let Some((at, block)) = hud::above_you(screen, ABOVE + hat(), down, me.distance, fov) {
                    hud::nametag(p, kit, at, &name, tag, block * hud::TAG_PIXEL);
                }
            }
        }
        if !self.config.module("Aviso de armadura").enabled {
            // Apagado, se va en el momento; encendido otra vez, vuelve a avisar.
            (self.alert, self.worn) = (None, [false; 4]);
        }
        if let Some((text, at)) = &self.alert {
            let (since, alpha) = ((now - at) as f32, |t: f32| (t / 0.15).clamp(0.0, 1.0));
            if since < 3.0 {
                hud::warning(p, screen, kit::module_icon("Aviso de armadura"), text, alpha(since) * alpha(3.0 - since));
            } else {
                self.alert = None;
            }
        }
        let list = self.config.module("Lista de jugadores");
        if list.enabled && down(input, list.key("Tecla")) {
            let mut people = players::list();
            if people.is_empty() {
                // Aún no se ha leído la del juego: los que se ven alrededor.
                people = world::with(|w| w.in_sight(now)).into_iter().map(|n| players::Online::named(n, false)).collect();
                people.insert(0, players::Online::named(Some(players::own_name()).filter(|n| !n.is_empty()).unwrap_or_else(|| "Tú".into()), true));
            }
            if list.on("Solo tu partida") && world::with(|w| w.inside(now)) {
                people = world::with(|w| w.in_match(people, |o| &o.name, |o| o.me));
            }
            let people: Vec<Person> = people
                .into_iter()
                .map(|o| Person { head: list.on("Caras").then(|| self.faces.of(ui.ctx(), &o.name, o.face)), lex: o.lex && list.on("Logo LeX"), me: o.me, name: o.name })
                .collect();
            tab::draw(p, kit, screen, "Jugadores", &people, base * list.float("Tamaño"), kit::paint_color(list.color("Color de fondo")));
        }
    }

    /// Donde el juego escribe el chat: abajo a la izquierda, como en Java.
    fn chat_area(&self, screen: Rect, tall: f32) -> Rect {
        let k = gui_scale(self.size, self.guiscale) as f32 / self.scale();
        let low = screen.bottom() - CHAT_LOW * k;
        Rect::from_min_max(pos2(screen.left(), low - tall * k), pos2(screen.left() + CHAT_WIDE * k, low))
    }

    /// El chat estaba arriba y ahora está abajo: lo que haya ahí sube lo justo.
    /// Solo una vez; luego manda donde lo ponga cada uno.
    fn make_room(&mut self, placed: &[hud::Placed], screen: Rect, now: f64) {
        self.config.theme.chat_room = true;
        let chat = self.chat_area(screen, CHAT_LINES);
        for q in placed.iter().filter(|q| q.part.is_none() && q.rect.intersects(chat)) {
            let free = (screen.height() - q.rect.height()).max(1.0);
            self.config.modules[q.module].place[1] = ((chat.top() - 8.0 - q.rect.height() - screen.top()) / free).clamp(0.0, 1.0);
        }
        self.changed(now);
    }

    /// Lo que se enciende por primera vez y sigue donde viene de fábrica busca sitio
    /// si ahí ya hay algo.
    fn settle(&mut self, p: &egui::Painter, kit: &Kit, screen: Rect, base: f32, now: f64) {
        let new: Vec<usize> = self.config.modules.iter().enumerate().filter(|(_, m)| m.enabled && m.is_hud() && !m.settled()).map(|(i, _)| i).collect();
        if new.is_empty() {
            return;
        }
        let taken = [self.hotbar(), self.chat_area(screen, CHAT_LINES)];
        for i in new {
            if hud::settle(p, kit, &mut self.config.modules, i, &taken, screen, base) {
                info!("{} estaba encima de otro: se aparta a {:?}", self.config.modules[i].label, self.config.modules[i].place);
            }
            self.config.modules[i].settle();
        }
        self.changed(now);
    }

    /// La mira, justo donde el juego pone la suya y solo cuando la pone.
    fn aim(&self, p: &egui::Painter, kit: &Kit, center: egui::Pos2, now: f64) {
        let m = self.config.module("Crosshair");
        if !m.enabled || !gfx::live::crosshair_seen() {
            return;
        }
        let cell = (gui_scale(self.size, self.guiscale) as f32 * m.float("Tamaño")).round().max(1.0) / self.scale();
        sheet::aim(p, kit, m, &sheet::grid_of(m), center, cell, now);
    }

    /// Avisa una vez por pieza cuando está a punto de romperse.
    fn wear(&mut self, armor: &[Option<hud::Piece>; 4], now: f64) {
        let m = self.config.module("Aviso de armadura");
        let least = m.int("Avisar por debajo de") as f32 / 100.0;
        for (i, piece) in armor.iter().enumerate() {
            let left = piece.map_or(1.0, |p| 1.0 - f32::from(p.damage) / f32::from(hud::durability(p.material, i)));
            let bad = m.enabled && left <= least;
            if bad && !std::mem::replace(&mut self.worn[i], true) {
                let name = ["Tu casco está", "Tu peto está", "Tu pantalón está", "Tus botas están"][i];
                self.alert = Some((format!("{name} a punto de romperse"), now));
            } else if left > least + 0.02 {
                self.worn[i] = false;
            }
        }
    }

    fn show_toasts(&mut self, p: &egui::Painter, screen: Rect, now: f64) {
        self.toasts.retain(|t| now - t.at < TOAST);
        for (i, t) in self.toasts.iter().rev().enumerate() {
            let age = (now - t.at) as f32;
            let alpha = (age / 0.14).min((TOAST as f32 - age) / 0.22).clamp(0.0, 1.0);
            menu::toast(p, screen.translate(vec2(0.0, 44.0 * i as f32)), &t.text, t.on, alpha);
        }
    }

    /// Cuánto esperar para no gastar de más con el juego en segundo plano.
    pub fn rest(&self, focused: bool) -> Option<f64> {
        let m = self.config.module("Segundo plano");
        (m.enabled && !focused).then(|| 1.0 / f64::from(m.int("FPS al salir").max(1)))
    }

    /// Entra un cliente más nuevo: se deja todo como estaba.
    pub fn leave(&mut self) {
        self.save();
        self.view = View::Closed;
        if let Some((key, _)) = self.muted.take() {
            gameinput::mute(key, false);
        }
        self.tweaks.leave();
    }
}

/// Se ha pulsado Esc, y no es para elegir una tecla.
fn escape(ui: &Ui, kit: &Kit) -> bool {
    !kit.capturing && ui.input(|i| i.key_pressed(egui::Key::Escape))
}

/// Las caras de los jugadores, listas para dibujar.
#[derive(Default)]
struct Faces {
    all: HashMap<String, (players::Face, TextureHandle)>,
    /// La de quien todavía no la tiene preparada.
    plain: Option<TextureHandle>,
    /// Las que se pueden preparar todavía en este fotograma.
    left: u8,
}

impl Faces {
    /// En una sala llena, prepararlas todas al abrir la lista se notaría: van unas
    /// pocas en cada fotograma y en un suspiro están todas.
    const EACH: u8 = 6;

    /// La de un jugador. Si cambia de skin, se cambia.
    fn of(&mut self, context: &egui::Context, name: &str, face: Option<players::Face>) -> egui::TextureId {
        let face = face.unwrap_or_else(players::plain_face);
        let image = |f: &players::Face| ColorImage::from_rgba_unmultiplied([8, 8], f.as_flattened());
        let load = |f: &players::Face| context.load_texture("lex-cara", image(f), TextureOptions::NEAREST);
        if self.all.len() > 400 {
            self.all.clear();
        }
        match self.all.get_mut(name) {
            Some((old, texture)) => {
                if *old != face && self.left > 0 {
                    self.left -= 1;
                    *old = face;
                    texture.set(image(&face), TextureOptions::NEAREST);
                }
                texture.id()
            }
            None if self.left == 0 => self.plain.get_or_insert_with(|| load(&players::plain_face())).id(),
            None => {
                self.left -= 1;
                self.all.entry(name.into()).or_insert((face, load(&face))).1.id()
            }
        }
    }
}

fn checks(now: f64) -> Vec<Check> {
    let s = packs::status();
    let inside = world::with(|w| w.inside(now));
    let mut out = vec![
        Check {
            name: "Prioridad sobre los servidores",
            ok: (s.seen).then_some(s.placed),
            detail: match (s.seen, s.placed, s.forced, s.server) {
                (false, ..) => "Se comprueba al cargar los paquetes".into(),
                (_, false, ..) => "LeX no está en tu lista de paquetes: ábrelo desde el launcher".into(),
                (_, _, true, n) => format!("LeX va por encima de los {n} paquetes que obliga este servidor"),
                (_, _, _, 0) => "LeX es el primero de tus paquetes".into(),
                (_, _, _, n) => format!("LeX va por encima de los {n} paquetes del servidor"),
            },
        },
        Check {
            name: "Cosméticos y vida de jugadores",
            ok: if molang::greeted() { Some(molang::same_list()) } else { inside.then_some(false) },
            detail: match (molang::greeted(), molang::same_list()) {
                (true, true) => "El paquete de LeX responde",
                (true, false) => "El paquete es de otra versión: abre el juego desde el launcher",
                _ => "Se comprueba al entrar en un mundo",
            }
            .into(),
        },
        Check {
            name: "Opciones del juego",
            ok: if options::ready() { Some(true) } else { options::gave_up().then_some(false) },
            detail: if options::ready() { format!("{} opciones disponibles", options::count()) } else if options::gave_up() { "No se encontraron en esta versión del juego".into() } else { "Buscándolas…".into() },
        },
        Check { name: "Ratón y teclado", ok: gameinput::ready().then_some(true), detail: if gameinput::ready() { "Zoom y perspectiva libre listos".into() } else { "Se comprueba al mover el ratón en el juego".into() } },
    ];
    // Un trozo del juego que ha cambiado, o que ya había tocado otro programa.
    let mut lost = offsets::LOST.get().cloned().unwrap_or_default();
    if !items::ready() && !lost.contains(&offsets::ITEMS) {
        lost.push(offsets::ITEMS);
    }
    if !lost.is_empty() {
        out.push(Check { name: "Dentro del juego", ok: Some(false), detail: format!("No funciona con el juego así: {}. Prueba a cerrarlo y abrirlo", lost.join(", ")) });
    }
    let off = careful::off();
    if !off.is_empty() {
        // De una opción del juego se dice el módulo que la usa.
        let modules = Config::default().modules;
        let name = |what: &String| modules.iter().find(|m| m.wants().iter().any(|w| w.0 == what)).map_or(what.clone(), |m| m.label.into());
        let names: std::collections::BTreeSet<String> = off.iter().map(name).collect();
        out.push(Check { name: "Seguro", ok: Some(false), detail: format!("El juego se cerró al usar {}: LeX lo ha apagado", names.into_iter().collect::<Vec<_>>().join(", ")) });
    }
    if let Some(at) = net::server() {
        out.push(Check { name: "Servidor", ok: Some(true), detail: net::ping().map_or(at.clone(), |p| format!("{at} · {p} ms")) });
    }
    out
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_game_scale_matches_what_was_measured() {
        // Ventana de 1920×1009 y escala −2: la barra mide 364 píxeles.
        assert_eq!(gui_scale([1920, 1009], -2), 2);
        assert_eq!(gui_scale([1920, 1080], 0), 4);
        assert_eq!(gui_scale([640, 480], -9), 1);
    }

    #[test]
    fn the_key_is_shown_two_seconds_and_only_on_entering() {
        let mut w = Welcome { inside: -99.0, due: false, at: -999.0 };
        let mut shown = Vec::new();
        for i in 0..4000 {
            let t = i as f64 * 0.1;
            // Portada, mundo cargando, jugando, muerto 5 s, y otra vez a la portada.
            let inside = (20.0..100.0).contains(&t) && !(60.0..65.0).contains(&t) || t > 300.0;
            let playing = inside && t > 22.0;
            w.tick(inside, playing, t);
            if w.alpha(t) > 0.0 {
                shown.push(t);
            }
        }
        let first: Vec<_> = shown.iter().filter(|t| **t < 200.0).collect();
        assert!(*first[0] > 22.0 && *first[first.len() - 1] < 24.3, "{first:?}");
        assert!(shown.iter().any(|t| *t > 300.0) && shown[shown.len() - 1] < 302.5);
    }
}
