//! El cliente visto desde un fotograma: módulos, HUD, menú y botones.

pub mod buttons;
#[path = "../../../../crates/lex-client/src/app/frames.rs"]
pub mod frames;
pub mod icons;
#[path = "../../../../crates/lex-client/src/app/paint.rs"]
mod paint;
mod store;
#[cfg(feature = "dev")]
mod tour;
pub mod tweaks;

use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::Ordering;

use egui::{Color32, ColorImage, Rect, TextureHandle, TextureOptions, Ui, UiBuilder, pos2, vec2};
use lex_core::channel::value;
use lex_core::config::Profiles;
use lex_core::{Color, Config, GameKeys, Key, Module};
use lex_cosmetics::catalog::{self, Slot};
use lex_ui::closet::Dress;
use lex_ui::hud::{self, HudData, Rival};
use lex_ui::kit::{self, Kit};
use lex_ui::menu::Check;
use lex_ui::tab::{self, Person};
use lex_ui::{menu as shared, sheet};

use crate::game::world::{self, Event};
use crate::game::{effects, hands, held, items, molang, offsets, options, packs, players, sounds, swirls, view, wardrobe};
use crate::input::{self, ESCAPE, Input, LBUTTON, RBUTTON, touch, window};
use crate::loader::{self, Screen};
use crate::ui::editor::{self, Editor};
use crate::ui::menu::{self, Env, Menu, Page};
use crate::ui::touch as touch_ui;
use crate::{careful, gfx, info, light, net, phone, sys, update};
use buttons::{Buttons, Did, What};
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

/// Qué hay en la pantalla del juego.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Why {
    Playing,
    Pause,
    /// El inventario, el chat, un cofre…
    Inside,
    /// El inicio del juego, sin ningún mundo abierto.
    Outside,
}

struct Toast {
    text: String,
    on: bool,
    at: f64,
}

/// El cartel de cada jugador va a esta altura sobre sus ojos, en bloques.
const ABOVE: f32 = 0.775;
/// Lo que sube tu nombre para no caer sobre unos cuernos o un sombrero alto. El
/// cartel empieza a 0,64 bloques de los ojos y la cabeza acaba a 0,285.
fn hat() -> f32 {
    let on = wardrobe::worn(Slot::Head).and_then(|i| lex_cosmetics::catalog::of(Slot::Head).get(i));
    let tall = on.map_or(0.0, |i| i.rise());
    (0.285 + tall * 0.0586 + 0.04 - 0.64).max(0.0)
}
/// Lo que dura un aviso de «encendido» o «apagado».
const TOAST: f64 = 1.8;
/// Lo que dura el letrero del botón de LeX al entrar en un mundo.
const WELCOME: f64 = 2.0;
/// Lo que se ve en el inicio lo de una versión nueva.
const NEWS: f64 = 9.0;
const OPENING: f64 = 0.16;
const CLOSING: f64 = 0.10;

// Las teclas que se combinan con otras.
const SHIFT: u16 = 0x10;
const CONTROL: u16 = 0x11;
const ALT: u16 = 0x12;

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
    buttons: Buttons,
    view: View,
    /// Cuándo se abrió o se cerró lo que hay en `view`.
    turned: f64,
    /// Lo que se está cerrando, mientras se desvanece.
    leaving: View,
    why: Why,
    /// El HUD se estaba dibujando en el fotograma anterior.
    hud_on: bool,
    data: HudData,
    frames: Frames,
    hitches: Hitches,
    /// Lo último que ha pasado en la partida, y cuándo.
    lately: (&'static str, f64),
    walk: Walk,
    tweaks: Tweaks,
    toasts: VecDeque<Toast>,
    checks: Vec<Check>,
    dress: Dress,
    next_second: f64,
    last: f64,
    last_show: f64,
    size: [i32; 2],
    shape: Shape,
    game_keys: GameKeys,
    /// Las teclas que hacen algo en LeX mientras se juega.
    ours: Vec<Key>,
    /// Un Ctrl, Alt o Mayús que se ha pulsado mientras se elige una tecla.
    modifier: u8,
    /// El ratón era del juego antes de abrir el menú.
    caught: bool,
    /// Ya se ha preguntado si hay una versión nueva.
    asked: bool,
    /// Cuántos botones de LeX había la última vez que se miró si tapaban algo.
    crowd: usize,
    /// Hay un teclado, y se juega con él y con un ratón: lo último que se sabía.
    keyboard: bool,
    by_keys: bool,
    stopwatch: (f32, bool),
    clock: PlayTime,
    faces: Faces,
    hit_at: f64,
    alert: Option<(String, f64)>,
    worn: [bool; 4],
    /// Hay algo sobre el juego que cambia en cada fotograma.
    lively: bool,
    shot: Option<Shot>,
    paint: Paint,
    next_paint: f64,
    welcome: Welcome,
    /// Lo que se cuenta en el inicio sobre las versiones de LeX, y desde cuándo.
    news: Option<([String; 2], f64)>,
    /// Lo último que se sabía de ellas.
    updates: update::State,
    /// Cuántas cosas se han ensayado ya, y cuándo toca la siguiente.
    rehearsed: (usize, f64),
    /// De qué son las tarjetas que se están dibujando.
    cards: Option<Slot>,
    record: u32,
    #[cfg(feature = "dev")]
    tour: tour::Tour,
}

/// El letrero del botón de LeX: sale solo al entrar en un mundo.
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

/// Hacia dónde andas, dicho con las teclas de un teclado: en la pantalla no hay.
#[derive(Default)]
struct Walk {
    last: Option<([f32; 3], f64)>,
    keys: [bool; 5],
}

impl Walk {
    /// Tu sitio y hacia dónde miras, en grados (0 = sur, 90 = oeste).
    fn step(&mut self, me: Option<([f32; 3], f32)>, now: f64) {
        let Some((pos, yaw)) = me else {
            *self = Walk::default();
            return;
        };
        if let Some((old, at)) = self.last {
            let dt = (now - at) as f32;
            if (0.0..0.045).contains(&dt) {
                return;
            }
            let v: [f32; 3] = std::array::from_fn(|i| (pos[i] - old[i]) / dt.max(0.001));
            let (sin, cos) = yaw.to_radians().sin_cos();
            let (ahead, left) = (cos * v[2] - sin * v[0], cos * v[0] + sin * v[2]);
            // Más deprisa que esto no se anda: es que te han llevado a otro sitio.
            let real = dt < 0.5 && v.iter().all(|v| v.abs() < 60.0);
            self.keys = [ahead > 1.0, left > 1.0, ahead < -1.0, left < -1.0, v[1] > 2.6].map(|on| on && real);
        }
        self.last = Some((pos, now));
    }
}

fn read_json(path: &std::path::Path) -> serde_json::Value {
    std::fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// Color de un módulo con su modo RGB.
fn rainbow(m: &Module, now: f64) -> Color {
    let c = m.color("Color");
    if m.on("RGB") { Color::from_hsv(now as f32 * 0.22, 0.72, 1.0).with_alpha(c.0[3]) } else { c }
}

fn parts_of(c: Color) -> [f32; 4] {
    c.0.map(|v| f32::from(v) / 255.0)
}

/// La de abrir LeX, las de los módulos encendidos y las de encenderlos o apagarlos.
fn keys_of(c: &Config) -> Vec<Key> {
    let used = c.modules.iter().filter(|m| m.enabled).flat_map(|m| &m.settings).filter_map(|s| if let lex_core::Value::Key(k) = s.value { Some(k) } else { None });
    let turn = c.modules.iter().filter(|m| m.bindable).map(|m| m.keybind);
    std::iter::once(c.theme.menu_key).chain(used).chain(turn).filter(|k| k.is_set()).collect()
}

fn down(input: &Input, key: Key) -> bool {
    key.is_set() && input.down(key.code as u8) && held_with(input, key)
}
fn pressed(input: &Input, key: Key) -> bool {
    key.is_set() && input.pressed(key.code as u8) && held_with(input, key)
}
/// Lo que pide el atajo además de su tecla está pulsado. Llevar otras no importa: se puede
/// ir corriendo con Ctrl.
fn held_with(input: &Input, key: Key) -> bool {
    [(key.control, CONTROL), (key.alt, ALT), (key.shift, SHIFT)].into_iter().all(|(needed, code)| !needed || input.down(code as u8))
}

/// Cómo pone el juego su interfaz en esta pantalla.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shape {
    /// Lo que has cambiado el tamaño de su interfaz.
    pub guiscale: i32,
    /// Qué parte de la pantalla usa, a lo ancho y a lo alto: deja un margen alrededor.
    pub safe: [f32; 2],
    /// Con los dedos salen los mandos, y su barra tiene un botón más.
    pub touch: bool,
}

impl Default for Shape {
    fn default() -> Self {
        Shape { guiscale: 0, safe: [1.0; 2], touch: true }
    }
}

impl Shape {
    /// El margen de arriba y el de abajo, de 0 a 1.
    pub fn margin(&self) -> f32 {
        (1.0 - self.safe[1]) / 2.0
    }
    /// Hasta dónde llegan los botones que el juego tiene arriba en medio.
    fn top(&self) -> f32 {
        if self.touch { phone::CONTROLS[2][3] + self.margin() } else { 0.0 }
    }
}

/// Escala de la interfaz del juego para una pantalla de este tamaño.
fn gui_scale(size: [i32; 2], offset: i32) -> i32 {
    let most = (size[0] / 320).min(size[1] / 240).max(1);
    (most + offset).clamp(1, most)
}

/// Píxeles por punto de los menús: que se lea igual de grande en un celular que en
/// una tableta, y que quepan. `density`: la de Android.
pub fn auto_scale(size: [i32; 2], density: Option<f32>) -> f32 {
    let high = size[1].max(1) as f32;
    let by = density.map_or(high / 470.0, |d| d * 0.82);
    by.clamp(high / 620.0, high / 450.0)
}

/// Píxeles de cada punto del HUD, de medio en medio para que la letra del juego
/// salga nítida.
pub fn hud_pixels(size: [i32; 2], density: Option<f32>) -> f32 {
    let by = density.map_or(size[1] as f32 / 540.0, |d| d * 0.7);
    (by * 2.0).round().max(2.0) / 2.0
}

/// La barra de objetos del juego, en puntos. `scale`: píxeles por punto.
pub fn hotbar(size: [i32; 2], shape: &Shape, scale: f32) -> Rect {
    let k = gui_scale(size, shape.guiscale) as f32 / scale;
    let (w, h) = (size[0] as f32 / scale, size[1] as f32 / scale);
    let (half, low) = (if shape.touch { 101.0 } else { 91.0 } * k, h * (1.0 - shape.margin()));
    Rect::from_min_max(pos2(w / 2.0 - half, low - 22.0 * k), pos2(w / 2.0 + half, low))
}

/// Donde el HUD no puede ponerse solo: los mandos del juego, su barra y los botones.
pub fn taken(screen: Rect, shape: &Shape, hotbar: Rect, buttons: impl Iterator<Item = Rect>) -> Vec<Rect> {
    let part = |[l, t, r, b]: [f32; 4]| Rect::from_min_max(screen.min + vec2(l, t) * screen.size(), screen.min + vec2(r, b) * screen.size());
    let controls = phone::CONTROLS.into_iter().filter(|_| shape.touch).map(|[l, t, r, b]| part([l, t, r, if t > 0.0 { b } else { shape.top() }]));
    controls.chain([hotbar]).chain(buttons).collect()
}

/// Reparte por la pantalla lo que sigue donde viene de fábrica: primero lo más grande, y
/// cada cosa aparta su sitio para las siguientes. Dice qué se ha movido.
fn spread(p: &egui::Painter, kit: &Kit, modules: &mut [Module], new: &[usize], taken: &[Rect], screen: Rect, base: f32) -> Vec<usize> {
    // Los efectos no se mueven: tienen toda la izquierda, y al reparto le parecería poco.
    let mut order: Vec<usize> = new.iter().copied().filter(|i| modules[*i].home == Some(modules[*i].place) && modules[*i].id != "Efectos").collect();
    order.sort_by_key(|i| phone::BIG.iter().position(|b| *b == modules[*i].id).unwrap_or(phone::BIG.len()));
    for i in &order {
        modules[*i].enabled = false;
    }
    let mut moved = Vec::new();
    for i in order {
        modules[i].enabled = true;
        if hud::settle(p, kit, modules, i, taken, screen, base) {
            moved.push(i);
        }
    }
    moved
}

impl App {
    pub fn new() -> App {
        let dir = crate::dir();
        let path = dir.join("client.json");
        let config = phone::load(&path);
        let (day, ..) = sys::local_time();
        let mut app = App {
            store: Store::start(path.clone()),
            dirty: None,
            profiles: Profiles::new(&dir),
            kit: None,
            icons: Icons::new(),
            menu: Menu::default(),
            editor: Editor::default(),
            buttons: Buttons::load(dir.join("celular.json")),
            view: View::Closed,
            turned: -9.0,
            leaving: View::Closed,
            why: Why::Outside,
            hud_on: false,
            data: HudData::default(),
            frames: Frames::default(),
            hitches: Hitches::default(),
            lately: ("nada", -99.0),
            walk: Walk::default(),
            tweaks: Tweaks::new(crate::own()),
            toasts: VecDeque::new(),
            checks: Vec::new(),
            dress: Dress::default(),
            next_second: 0.0,
            last: 0.0,
            last_show: 0.0,
            size: [0; 2],
            shape: Shape::default(),
            game_keys: GameKeys::default(),
            ours: Vec::new(),
            modifier: 0,
            caught: false,
            asked: false,
            crowd: 0,
            keyboard: input::keyboard(),
            by_keys: false,
            stopwatch: (0.0, false),
            clock: PlayTime::load(dir.join("tiempo.json"), day),
            faces: Faces::default(),
            hit_at: -9.0,
            alert: None,
            worn: [false; 4],
            lively: false,
            shot: None,
            paint: Paint::new(),
            next_paint: 0.0,
            welcome: Welcome { inside: -99.0, due: false, at: -999.0 },
            news: None,
            updates: update::State::Quiet,
            rehearsed: (0, 0.0),
            cards: None,
            record: read_json(&dir.join("bajas.json"))["record"].as_u64().unwrap_or(0) as u32,
            #[cfg(feature = "dev")]
            tour: tour::Tour::default(),
            config,
            path,
        };
        #[cfg(feature = "dev")]
        tour::listen();
        #[cfg(all(feature = "dev", target_os = "android"))]
        crate::dev::probe();
        let record = app.record;
        world::with(|w| w.combat.best = record);
        app.applied();
        app
    }

    /// Un contexto nuevo (al empezar o si el juego rehace su pantalla).
    pub fn prepare(&mut self, context: &egui::Context) {
        kit::install_fonts(context, icons::font(), sys::font());
        touch_ui::tune(context);
        let mut kit = Kit::new(context);
        kit.clipboard = || Some(input::clipboard()).filter(|t| !t.is_empty());
        kit.game_keys = self.game_keys.clone();
        self.faces = Faces::default();
        self.icons.again();
        self.kit = Some(kit);
        self.rehearsed = (0, 0.0);
    }

    /// Las letras se preparan la primera vez que salen, y eso se nota. En el inicio, donde no
    /// estorba, se ensaya lo que luego tiene que salir al momento: sin que se vea, y poco a poco.
    fn rehearse(&mut self, ui: &mut Ui, kit: &mut Kit, base: f32, now: f64) {
        const PAGES: [Page; 3] = [Page::Modules, Page::Settings, Page::Profiles];
        let (step, next) = self.rehearsed;
        if step > PAGES.len() + 1 || now < next || self.why != Why::Outside || self.view != View::Closed || self.leaving != View::Closed || !options::ready() {
            return;
        }
        self.rehearsed = (step + 1, now + 0.2);
        let mut ui = ui.new_child(UiBuilder::new().max_rect(ui.max_rect()).id_salt("ensayo").invisible());
        let p = ui.painter().clone();
        if step == 0 {
            _ = hud::draw(&p, kit, &self.config.modules, &HudData { hotbar: Some(self.hotbar()), ..HudData::sample(0.0) }, ui.max_rect(), base);
        } else if let Some(page) = PAGES.get(step - 1) {
            let mut env = Env { kit, config: &mut self.config, data: &self.data, profiles: &self.profiles, checks: &self.checks, dress: &self.dress, buttons: &mut self.buttons, news: (update::state(), update::how()), base };
            _ = Menu::at(*page).show(&mut ui, &mut env, 1.0);
        } else {
            for name in Slot::ALL.iter().flat_map(|s| catalog::of(*s).iter().map(|i| i.name).chain([s.name()])) {
                for size in [12.5, 11.0] {
                    _ = p.layout_no_wrap(name.into(), kit::strong(size), Color32::WHITE);
                }
            }
        }
    }

    /// La configuración ha cambiado: lo que depende de ella se pone al día.
    fn applied(&mut self) {
        let c = &self.config;
        self.ours = keys_of(c);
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

    fn save(&mut self) {
        // Lo que cambia un recorrido de prueba no se guarda.
        #[cfg(feature = "dev")]
        if self.tour.running() {
            self.dirty = None;
        }
        if self.dirty.take().is_some() {
            self.store.save(self.path.clone(), &self.config.to_json());
        }
        if let Some((path, json)) = self.buttons.save() {
            self.store.save(path, &json);
        }
    }

    pub fn menu_open(&self) -> bool {
        self.view != View::Closed
    }

    /// Se espera una tecla para un ajuste: lo que se pulse no es para el menú.
    pub fn choosing(&self) -> bool {
        self.kit.as_ref().is_some_and(|k| k.capturing)
    }

    /// Hay que volver a dibujar en cada fotograma.
    pub fn moving(&self, now: f64) -> bool {
        self.menu_open() || self.lively || !self.toasts.is_empty() || now - self.turned < CLOSING + 0.05 || self.buttons.moving(now)
    }

    fn turn(&mut self, to: View, now: f64) {
        if self.view == to {
            return;
        }
        (self.leaving, self.view, self.turned) = (self.view, to, now);
        self.lately = ("abrir o cerrar el menú", now);
        if to == View::Closed {
            window::writing(false);
            self.save();
            if std::mem::take(&mut self.caught) {
                sys::catch_mouse();
            }
        } else {
            self.buttons.release();
            // Con ratón, su cursor sale para usar el menú; al cerrarlo vuelve al juego.
            self.caught |= (input::mode() == input::MOUSE || self.by_keys) && sys::free_mouse();
        }
    }

    fn toast(&mut self, text: impl Into<String>, on: bool, now: f64) {
        self.toasts.push_back(Toast { text: text.into(), on, at: now });
        if self.toasts.len() > 3 {
            self.toasts.pop_front();
        }
    }

    fn pixels(&self) -> [f32; 2] {
        self.size.map(|v| v as f32)
    }

    /// En cada fotograma del juego, se dibuje o no.
    pub fn tick(&mut self, input: &Input, size: [i32; 2], now: f64) {
        let dt = (now - self.last) as f32;
        self.last = now;
        self.size = size;
        let lex = crate::overlay::LAST.load(Ordering::Relaxed) as f32 / 1e6;
        if self.frames.add(now, dt) {
            #[cfg(feature = "dev")]
            crate::info!("tirón de {:.0} ms (LeX {:.1} ms), {:.1} s tras {}", dt * 1000.0, lex * 1000.0, now - self.lately.1, self.lately.0);
            self.hitches.add(Hitch { at: now, took: dt, lex, after: (self.lately.0, (now - self.lately.1) as f32) });
        }
        #[cfg(feature = "dev")]
        self.follow(now, dt, lex);
        self.buttons.measure(self.scale());
        self.shape.touch = input::mode() != input::MOUSE;
        if let Some(chosen) = self.store.chosen() {
            self.shape.guiscale = chosen.guiscale.unwrap_or(self.shape.guiscale);
            self.game_keys = chosen.keys;
            if let Some(kit) = &mut self.kit {
                kit.game_keys = self.game_keys.clone();
            }
        }
        if let Some(fresh) = self.store.take().filter(|_| self.dirty.is_none() && !self.menu_open()) {
            self.config = fresh;
            self.applied();
        }
        self.plugged(now);
        self.reason(input, now);
        match gfx::SAVED.swap(0, Ordering::Relaxed) {
            1 => self.toast(format!("Captura guardada en {}", sys::PICTURES), true, now),
            2 => self.toast("No se pudo guardar la captura", false, now),
            _ => {}
        }
        self.resolution();
        let playing = input.gameplay && !self.menu_open();
        // Sin el paquete de LeX no se sabe si hay un mundo: vale la primera vez.
        let inside = if molang::greeted() { world::with(|w| w.inside(now)) } else { input.gameplay && self.welcome.at < 0.0 };
        self.welcome.tick(inside, playing, now);
        self.fingers(input, playing, now);
        self.shortcuts(input, playing, now);
        window::set_ours(if input.gameplay && !self.menu_open() { &self.ours } else { &[] });
        self.watch_world(input, playing, now);
        careful::tick(now);
        let near = self.buttons.held(What::Zoom) || down(input, self.config.module("Zoom").key("Tecla de zoom"));
        self.tweaks.tick(&self.config, playing && near, now, dt);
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

    /// Con cuántos puntos tiene que dibujar el juego. En el inicio, siempre con todos: allí
    /// sobra tiempo, y el de LeX está hecho a la medida de la pantalla.
    fn resolution(&self) {
        #[cfg(feature = "dev")]
        if self.tour.part > 0.0 {
            return gfx::size::want(self.tour.part);
        }
        let less = self.why != Why::Outside && phone::fewer_dots(&self.config);
        gfx::size::want(if less { gfx::size::smaller(gfx::size::glass(self.size), |s| gui_scale(s, self.shape.guiscale)) } else { 1.0 });
    }

    /// Se ha conectado o se ha quitado un teclado o un ratón.
    fn plugged(&mut self, now: f64) {
        let keyboard = input::keyboard();
        if std::mem::replace(&mut self.keyboard, keyboard) != keyboard {
            phone::speak(&mut self.config, keyboard);
        }
        let by_keys = input::by_keys();
        if std::mem::replace(&mut self.by_keys, by_keys) != by_keys {
            self.buttons.release();
            if by_keys {
                self.toast(format!("Teclado y ratón: LeX se abre con la tecla {}", self.config.theme.menu_key.label()), true, now);
            }
        }
    }

    /// Averigua qué tiene el juego en la pantalla.
    fn reason(&mut self, input: &Input, now: f64) {
        let why = match loader::screen() {
            _ if input.gameplay => Why::Playing,
            Some(Screen::Paused) => Why::Pause,
            _ if molang::greeted() && world::with(|w| w.inside(now)) => Why::Inside,
            _ => Why::Outside,
        };
        #[cfg(feature = "dev")]
        if why != self.why {
            info!("pantalla {}", why as u8);
        }
        self.why = why;
    }

    /// Los botones que se ven ahora. Los de un módulo, solo si van a hacer algo.
    fn shown(&self, now: f64) -> Vec<What> {
        // En el inventario o el chat solo estorbarían. Con teclado y ratón hay teclas, y jugando
        // el ratón no los puede tocar.
        if self.menu_open() || self.by_keys || self.why == Why::Inside || self.why == Why::Playing && !self.shape.touch {
            return Vec::new();
        }
        let works = |w: What| match w {
            What::Menu => true,
            _ if self.why != Why::Playing => false,
            What::Zoom => view::alive(now) || options::ready(),
            What::View => options::get(tweaks::VIEW).is_some(),
            _ => true,
        };
        What::ALL.into_iter().filter(|w| works(*w) && w.module().is_none_or(|id| self.config.module(id).enabled)).collect()
    }

    /// Lo que se ha tocado en los botones de LeX.
    fn fingers(&mut self, input: &Input, playing: bool, now: f64) {
        if !playing && self.why != Why::Playing {
            // Fuera de la partida solo queda el del menú.
            for w in [What::Zoom, What::List] {
                if self.buttons.held(w) {
                    self.buttons.release();
                }
            }
        }
        let size = self.pixels();
        self.buttons.outside = self.why == Why::Outside;
        for (what, did) in self.buttons.feed(&input.presses, size, now) {
            match (what, did) {
                // Queda debajo del que cierra el menú: el segundo toque de uno doble no es
                // para volver a abrirlo.
                (What::Menu, Did::Tap) if !self.menu_open() && now - self.turned > 0.4 => {
                    // Con algo que descargar, a donde se descarga.
                    if self.why == Why::Outside && matches!(self.updates, update::State::There(_)) {
                        self.menu.page = menu::Page::Settings;
                    }
                    self.turn(View::Menu, now);
                }
                // Para que se note que ya se puede llevar a otro sitio.
                (What::Menu, Did::Long) if !self.buttons.outside => sys::buzz(),
                (What::View, Did::Tap) if playing => self.tweaks.turn_view(),
                (What::Watch, Did::Tap) if playing => self.stopwatch.1 = !self.stopwatch.1,
                (What::Watch, Did::Long) if playing => {
                    self.stopwatch.0 = 0.0;
                    sys::buzz();
                }
                (What::Photo, Did::Tap) if playing => self.photo(),
                _ => {}
            }
        }
        touch::set_zones(self.buttons.zones(&self.shown(now), size));
    }

    fn photo(&mut self) {
        if self.shot.is_none() {
            let clean = self.config.module("Capturas").on("Sin el HUD de LeX");
            self.shot = Some(Shot { clean, path: sys::pictures().join(format!("{}.png", sys::local_time().2)) });
        }
    }

    /// Sin sus botones, LeX también se abre con su tecla en el inicio del juego y en la pausa:
    /// ahí solo se escribe en los cuadros de texto.
    fn opens_here(&self) -> bool {
        self.by_keys && matches!(self.why, Why::Pause | Why::Outside) && !sys::typing()
    }

    /// Con un teclado, las mismas teclas que en PC.
    fn shortcuts(&mut self, input: &Input, playing: bool, now: f64) {
        if pressed(input, self.config.theme.menu_key) {
            // Escribiendo, o eligiendo una tecla, es una más.
            let busy = window::is_writing() || self.choosing();
            match self.view {
                View::Closed if playing || self.opens_here() => return self.turn(View::Menu, now),
                View::Menu | View::Editor if !busy => return self.turn(View::Closed, now),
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
        self.stopwatch.1 ^= run;
        if clear {
            self.stopwatch.0 = 0.0;
        }
        let photo = self.config.module("Capturas");
        if photo.enabled && pressed(input, photo.key("Tecla")) {
            self.photo();
        }
    }

    /// La tecla que se está eligiendo para un módulo. Un Ctrl, Alt o Mayús solo cuenta al
    /// soltarlo: puede ser el principio de una combinación. Devuelve la que se ha pulsado.
    fn capture(&mut self, kit: &mut Kit, input: &Input) -> u8 {
        let code = window::take_key();
        if !kit.capturing {
            self.modifier = 0;
            return code;
        }
        let combines = |k: u8| [SHIFT, CONTROL, ALT].contains(&k.into());
        if code != 0 && !combines(code) {
            let with = |k: u16| input.down(k as u8);
            kit.captured = Some(Key { code: code.into(), control: with(CONTROL), alt: with(ALT), shift: with(SHIFT) });
            self.modifier = 0;
        } else if code != 0 {
            self.modifier = code;
        } else if self.modifier != 0 && !input.down(self.modifier) {
            kit.captured = Some(Key::new(self.modifier.into()));
            self.modifier = 0;
        }
        code
    }

    /// La captura que haya pedido el usuario.
    pub fn take_shot(&mut self) -> Option<Shot> {
        self.shot.take()
    }

    fn watch_world(&mut self, input: &Input, playing: bool, now: f64) {
        let click = playing && input.pressed(LBUTTON);
        world::glance();
        let events = world::with(|w| {
            if click {
                w.click(now, input.clicks);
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
        let fov = if boxes.enabled { self.fov(now) } else { 70.0 };
        let pixel = 2.0 * (fov.clamp(5.0, 170.0) / 2.0).to_radians().tan() / self.size[1].max(1) as f32;
        // En una pantalla con tantos píxeles, uno solo no se ve.
        let thick = pixel * boxes.float("Grosor") * hud_pixels(self.size, gfx::size::density());
        world::set_value(value::HITBOX_HOW, boxes.enabled.then(|| [bit("Tu hitbox en F5"), bit("Altura de los ojos"), bit("Hacia dónde mira"), thick]));
    }

    fn fov(&self, now: f64) -> f32 {
        view::fov(now).or_else(|| options::get(tweaks::FOV)).unwrap_or(70.0)
    }

    fn each_second(&mut self, input: &Input, now: f64) {
        self.next_second = now + 1.0;
        let (day, clock, _) = sys::local_time();
        self.data.clock = clock;
        self.data.memory_mb = sys::memory_mb();
        if let Some(text) = self.hitches.report(now) {
            info!("{text}");
        }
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
                if w.company {
                    sounds::ready();
                }
                w.combat.best
            });
            if best > self.record {
                self.record = best;
                self.store.save(crate::dir().join("bajas.json"), &serde_json::json!({ "record": best }));
            }
        }
        sounds::mute(options::get("audio_main") == Some(0.0));
        let old = self.shape;
        self.shape.guiscale = options::get("gfx_guiscale_offset").map_or(old.guiscale, |v| v as i32);
        for (part, tag) in self.shape.safe.iter_mut().zip(["gfx_safe_zone_x", "gfx_safe_zone_y"]) {
            *part = options::get(tag).filter(|v| (0.5..=1.0).contains(v)).unwrap_or(*part);
        }
        if (old.guiscale, old.safe) != (self.shape.guiscale, self.shape.safe) {
            info!("interfaz del juego: tamaño {}, usa {:?} de la pantalla de {:?}", self.shape.guiscale, self.shape.safe, self.size);
        }
        self.checks = checks(now);
        light::tick(now, Slot::ALL.map(wardrobe::worn));
        self.tell_news(now);
    }

    /// En el inicio del juego se mira una vez si hay una versión nueva, y se cuenta al lado
    /// del botón de LeX. Jugando no se dice nada.
    fn tell_news(&mut self, now: f64) {
        use update::State::{Ready, There};
        if self.why != Why::Outside || !options::ready() {
            return;
        }
        if !std::mem::replace(&mut self.asked, true) {
            if let Some(n) = update::just() {
                self.news = Some(([format!("LeX se ha actualizado a la {}", n.version), n.news.join(" · ")], now));
            }
            update::look(false);
            return;
        }
        // De una en una: primero lo que acaba de cambiar.
        if self.news.as_ref().is_some_and(|n| now - n.1 < NEWS) {
            return;
        }
        let new = update::state();
        if std::mem::discriminant(&new) == std::mem::discriminant(&self.updates) {
            return;
        }
        match &new {
            There(n) => self.news = Some(([format!("Ya hay LeX {}", n.version), "Toca aquí para ver qué trae y descargarla".into()], now)),
            Ready(n) => self.news = Some(([format!("LeX {} ya está descargada", n.version), "Sale al cerrar el juego y volver a abrirlo".into()], now)),
            _ => {}
        }
        self.updates = new;
    }

    /// Píxeles por punto de la interfaz en esta pantalla.
    pub fn scale(&self) -> f32 {
        let auto = auto_scale(self.size, gfx::size::density());
        let chosen = self.config.theme.scale;
        // Más grande, lo justo para que el menú siga cabiendo.
        if chosen > 0.0 { (auto * chosen).min(self.size[1].max(1) as f32 / 400.0) } else { auto }
    }

    /// Cuánto miden las cosas del HUD, en puntos.
    fn hud_base(&self) -> f32 {
        hud_pixels(self.size, gfx::size::density()) / self.scale()
    }

    /// La barra de objetos del juego, en puntos.
    fn hotbar(&self) -> Rect {
        hotbar(self.size, &self.shape, self.scale())
    }

    fn collect(&mut self, ui: &Ui, input: &Input, now: f64) {
        let dt = ((now - self.last_show) as f32).clamp(0.0, 0.1);
        self.last_show = now;
        let fade = |level: &mut f32, on: bool| *level = if on { 1.0 } else { (*level - dt / 0.12).max(0.0) };
        let (playing, hotbar) = (input.gameplay && !self.menu_open(), self.hotbar());
        self.walk.step(world::with(|w| w.me.as_ref().filter(|m| playing && now - m.seen < 0.5).map(|m| (m.pos, m.yaw))), now);
        let d = &mut self.data;
        // Con un teclado, sus teclas; con los dedos, hacia dónde te mueves.
        for ((level, key), moved) in d.keys.iter_mut().zip(self.game_keys.moves).zip(self.walk.keys) {
            fade(level, playing && (input.down(key) || moved));
        }
        for (level, key) in d.mouse.iter_mut().zip([LBUTTON, RBUTTON]) {
            fade(level, playing && (input.down(key) || input.pressed(key)));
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
        kit.accent = kit::paint_color(self.config.theme.accent);
        kit.animations = self.config.theme.animations;
        let screen = ui.max_rect();
        let p = ui.painter().clone();
        let base = self.hud_base();
        let hidden = options::get("gfx_hidehud").is_some_and(|v| v != 0.0);
        // Como en Java: el HUD es parte de la partida. En el menú, al cargar o al
        // descargar paquetes no hay partida que dibujar, así que no sale nada.
        let there = if molang::greeted() { world::with(|w| w.on_screen(now)) } else { input.gameplay };
        let on_screen = self.why == Why::Playing && !hidden && there;
        if on_screen != std::mem::replace(&mut self.hud_on, on_screen) && on_screen {
            let late = world::with(|w| w.me.as_ref().map_or(99.0, |m| now - m.since));
            // Solo al entrar: después aparece y se va con cada menú.
            if late < 10.0 {
                info!("HUD en pantalla {:.0} ms después de la primera imagen", late * 1000.0);
            }
        }
        self.rehearse(ui, &mut kit, base, now);
        // En pausa lo que hay detrás es el menú del juego, no la partida.
        kit.live = (self.why == Why::Playing).then_some(screen.size());
        self.lively = false;
        // El aviso de entrada tapa lo que tiene debajo: mientras, eso no se dibuja.
        let alpha = if self.config.theme.welcome && self.view == View::Closed { self.welcome.alpha(now) } else { 0.0 };
        let hello = (alpha > 0.0 && self.shown(now).contains(&What::Menu))
            .then(|| buttons::Bubble::new(&p, screen, self.buttons.rect(What::Menu, self.pixels(), self.scale()), "LeX Client", "Toca aquí para abrirlo", alpha));
        // En el inicio, lo de las versiones nuevas.
        let told = self.news.as_ref().filter(|_| self.why == Why::Outside && self.view == View::Closed).map(|(texts, at)| (texts, ((now - at) / 0.22).min((at + NEWS - now) / 0.28).clamp(0.0, 1.0) as f32));
        let hello = hello.or_else(|| {
            let (texts, alpha) = told.filter(|t| t.1 > 0.0)?;
            Some(buttons::Bubble::new(&p, screen, self.buttons.rect(What::Menu, self.pixels(), self.scale()), &texts[0], &texts[1], alpha))
        });
        // Con teclado, el de PC, arriba a la derecha: dice qué tecla es.
        let by_key = alpha > 0.0 && self.why == Why::Playing && (self.by_keys || !self.shape.touch);
        self.data.covered = hello.as_ref().map(|h| h.rect).or(by_key.then(|| Rect::from_min_max(pos2(screen.right() - 270.0, screen.top()), pos2(screen.right(), screen.top() + 60.0))));
        if on_screen && self.view != View::Editor {
            hud::draw(&p, &kit, &self.config.modules, &self.data, screen, base);
            self.settle(&p, &kit, screen, base, now);
        }
        if on_screen && self.view == View::Closed {
            self.over_the_game(&p, &kit, ui, input, screen, base, now);
        }

        let since = now - self.turned;
        let t = if kit.animations { (since / OPENING).min(1.0) as f32 } else { 1.0 };
        match self.view {
            View::Closed => {
                // Se desvanece sin quedarse con los dedos: ya se está jugando.
                let left = 1.0 - (since / CLOSING) as f32;
                if kit.animations && left > 0.0 && self.leaving == View::Menu {
                    let mut env = Env { kit: &mut kit, config: &mut self.config, data: &self.data, profiles: &self.profiles, checks: &self.checks, dress: &self.dress, buttons: &mut self.buttons, news: (update::state(), update::how()), base };
                    self.menu.show(ui, &mut env, left);
                } else {
                    if self.leaving != View::Closed {
                        // Ya no se ve: se suelta lo que ocupa memoria.
                        self.leaving = View::Closed;
                        self.cards = None;
                        self.menu.rest();
                    }
                    let shown = self.shown(now);
                    self.buttons.draw(&p, &kit, &shown, self.pixels(), self.scale(), now);
                    if self.why != Why::Playing && shown.contains(&What::Menu) && matches!(self.updates, update::State::There(_) | update::State::Ready(_)) {
                        let r = self.buttons.rect(What::Menu, self.pixels(), self.scale());
                        p.circle_filled(r.right_top() + vec2(-r.width() * 0.1, r.width() * 0.1), r.width() * 0.12, kit::GREEN);
                    }
                }
                (kit.capturing, kit.writing) = (false, false);
            }
            View::Menu => self.show_menu(ui, &mut kit, input, base, t, now),
            View::Editor => {
                let choosing = self.capture(&mut kit, input) == ESCAPE && kit.capturing;
                if back(ui) && !choosing && !self.editor.back() {
                    self.turn(View::Menu, now);
                } else {
                    let size = self.pixels();
                    for a in self.editor.show(ui, &mut kit, &mut self.config, &mut self.buttons, &self.data, base, size, t) {
                        match a {
                            editor::Action::Done => self.turn(View::Closed, now),
                            editor::Action::Changed => self.changed(now),
                        }
                    }
                }
                window::writing(ui.ctx().egui_wants_keyboard_input());
            }
        }
        if let Some(hello) = hello {
            self.lively = true;
            hello.draw(&p);
        }
        if by_key {
            self.lively = true;
            shared::welcome(&p, &kit, screen, &self.config.theme.menu_key.label(), alpha);
        }
        self.show_toasts(&p, screen, now);
        #[cfg(feature = "dev")]
        self.tour.draw(&p, self.scale());
        self.kit = Some(kit);
    }

    fn show_menu(&mut self, ui: &mut Ui, kit: &mut Kit, input: &Input, base: f32, t: f32, now: f64) {
        // Con Esc una tecla se queda sin poner; el botón de atrás del celular lo deja como estaba.
        let choosing = self.capture(kit, input) == ESCAPE && kit.capturing;
        if back(ui) && !choosing && !self.menu.back() {
            self.turn(View::Closed, now);
            return;
        }
        self.dress = Dress { worn: Slot::ALL.map(wardrobe::worn), skin: players::own_skin() };
        // Sus tarjetas se dibujan en cuatro hilos: que no le quiten sitio al juego.
        let cards = (self.menu.page == Page::Cosmetics).then_some(self.menu.closet.slot);
        if std::mem::replace(&mut self.cards, cards) != cards && cards.is_some() {
            update::away(|| {
                std::thread::sleep(std::time::Duration::from_millis(25));
                sys::calm("lex-tarjetas");
            });
        }
        let mut env = Env { kit, config: &mut self.config, data: &self.data, profiles: &self.profiles, checks: &self.checks, dress: &self.dress, buttons: &mut self.buttons, news: (update::state(), update::how()), base };
        for a in self.menu.show(ui, &mut env, t) {
            match a {
                menu::Action::Close => self.turn(View::Closed, now),
                menu::Action::EditHud(module) => {
                    self.editor = Editor::with(module, &self.config.modules);
                    self.turn(View::Editor, now);
                }
                menu::Action::Changed => self.changed(now),
                menu::Action::Wear(slot, on) => {
                    wardrobe::wear(slot, on);
                    // En un servidor solo están los últimos que te has puesto.
                    if self.why != Why::Outside && on.is_some_and(|i| !light::there(slot, i)) {
                        self.toast("Guardado: lo verás al volver a entrar", true, now);
                    }
                }
                menu::Action::Look => update::look(true),
                menu::Action::Download => update::take(),
                menu::Action::Updates(how) => update::choose(how),
            }
        }
        window::writing(ui.ctx().egui_wants_keyboard_input());
    }

    /// Lo que va sobre el juego y no es del HUD que se coloca.
    #[allow(clippy::too_many_arguments)]
    fn over_the_game(&mut self, p: &egui::Painter, kit: &Kit, ui: &Ui, input: &Input, screen: Rect, base: f32, now: f64) {
        let center = screen.center();
        let mark = self.config.module("Marcador de golpe");
        let age = (now - self.hit_at) as f32;
        if mark.enabled && age < hud::MARK {
            self.lively = true;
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
                self.lively = true;
                hud::danger(p, screen, (0.45 + 0.55 * need) * (0.8 + 0.2 * (now * 6.0).sin() as f32));
            }
            self.wear(&me.armor, now);
            let tag = self.config.module("Nombre en F5");
            let name = players::own_name();
            if tag.enabled && me.alive && !me.first_person && !name.is_empty() {
                // De frente, la cámara te mira a ti: sube cuando tú miras al suelo.
                let down = if options::get(tweaks::VIEW) == Some(2.0) { -me.pitch } else { me.pitch };
                if let Some((at, block)) = hud::above_you(screen, ABOVE + hat(), down, me.distance, self.fov(now)) {
                    // Sigue a la cámara: tiene que moverse con ella.
                    self.lively = true;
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
                self.lively = true;
                hud::warning(p, screen, kit::module_icon("Aviso de armadura"), text, alpha(since) * alpha(3.0 - since));
            } else {
                self.alert = None;
            }
        }
        let list = self.config.module("Lista de jugadores");
        if list.enabled && (self.buttons.held(What::List) || down(input, list.key("Tecla"))) {
            players::watch();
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
            // Con los dedos, por debajo de los botones que el juego tiene arriba.
            let below = screen.with_min_y(screen.top() + self.shape.top() * screen.height());
            tab::draw(p, kit, below, "Jugadores", &people, base * list.float("Tamaño"), kit::paint_color(list.color("Color de fondo")));
        }
    }

    /// Lo que se enciende por primera vez y sigue donde viene de fábrica busca sitio
    /// si ahí ya hay algo, y si sale un botón más de LeX también.
    fn settle(&mut self, p: &egui::Painter, kit: &Kit, screen: Rect, base: f32, now: f64) {
        let shown = self.shown(now);
        let more = shown.len() > self.crowd;
        if self.shape.touch && !self.by_keys {
            self.crowd = shown.len();
        }
        let new: Vec<usize> = self.config.modules.iter().enumerate().filter(|(_, m)| m.enabled && m.is_hud() && (more || !m.settled())).map(|(i, _)| i).collect();
        if new.is_empty() {
            return;
        }
        let taken = taken(screen, &self.shape, self.hotbar(), shown.into_iter().map(|w| self.buttons.rect(w, self.pixels(), self.scale())));
        let moved = spread(p, kit, &mut self.config.modules, &new, &taken, screen, base);
        for i in &moved {
            info!("{} estaba encima de otro: se aparta a {:?}", self.config.modules[*i].label, self.config.modules[*i].place);
        }
        let fresh = new.iter().any(|i| !self.config.modules[*i].settled());
        new.iter().for_each(|i| self.config.modules[*i].settle());
        if fresh || !moved.is_empty() {
            self.changed(now);
        }
    }

    /// La mira, justo donde el juego pone la suya y solo cuando la pone.
    fn aim(&mut self, p: &egui::Painter, kit: &Kit, center: egui::Pos2, now: f64) {
        let m = self.config.module("Crosshair");
        if !m.enabled || !gfx::live::crosshair_seen() {
            return;
        }
        let cell = (gui_scale(self.size, self.shape.guiscale) as f32 * m.float("Tamaño")).round().max(1.0) / self.scale();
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
        // Debajo de los botones que el juego tiene arriba en medio.
        let below = if self.view == View::Closed { screen.height() * self.shape.top() } else { 0.0 };
        for (i, t) in self.toasts.iter().rev().enumerate() {
            let age = (now - t.at) as f32;
            let alpha = (age / 0.14).min((TOAST as f32 - age) / 0.22).clamp(0.0, 1.0);
            shared::toast(p, screen.translate(vec2(0.0, below + 44.0 * i as f32)), &t.text, t.on, alpha);
        }
    }

    /// El juego se cierra: se deja todo como estaba.
    pub fn leave(&mut self) {
        self.turn(View::Closed, crate::now());
        self.save();
        self.tweaks.leave();
    }
}

/// El botón de atrás del celular, o Esc en un teclado.
fn back(ui: &Ui) -> bool {
    ui.input(|i| i.key_pressed(egui::Key::Escape))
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
    const EACH: u8 = 4;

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
            name: "Cosméticos y vida de jugadores",
            ok: if molang::greeted() { Some(molang::same_list()) } else { inside.then_some(false) },
            detail: match (molang::greeted(), molang::same_list()) {
                (true, true) => "El paquete de LeX responde",
                (true, false) => "El paquete es de otra versión: cierra el juego y vuelve a abrirlo",
                _ => "Se comprueba al entrar en un mundo",
            }
            .into(),
        },
        Check {
            name: "Prioridad sobre los servidores",
            ok: (s.seen).then_some(s.placed),
            detail: match (s.seen, s.placed, s.forced, s.server) {
                (false, ..) => "Se comprueba al cargar los paquetes".into(),
                (_, false, ..) => "LeX no está en tu lista de paquetes: cierra el juego y vuelve a abrirlo".into(),
                (_, _, true, n) => format!("LeX va por encima de los {n} paquetes que obliga este servidor"),
                (_, _, _, 0) => "LeX es el primero de tus paquetes".into(),
                (_, _, _, n) => format!("LeX va por encima de los {n} paquetes del servidor"),
            },
        },
        Check {
            name: "Opciones del juego",
            ok: if options::ready() { Some(true) } else { options::gave_up().then_some(false) },
            detail: if options::ready() { format!("{} opciones disponibles", options::count()) } else if options::gave_up() { "No se encontraron en esta versión del juego".into() } else { "Buscándolas…".into() },
        },
    ];
    // Un trozo del juego que ha cambiado, o que ya había tocado otro mod.
    let lost = offsets::LOST.get().cloned().unwrap_or_default();
    if !lost.is_empty() {
        out.push(Check { name: "Dentro del juego", ok: Some(false), detail: format!("No funciona con esta versión del juego: {}", lost.join(", ")) });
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

    /// Lo que viene encendido cabe donde empieza, en celulares y en tabletas: la
    /// primera vez que se juega no hay nada que apartar. Y encendiéndolo todo, cada
    /// cosa encuentra un hueco: nada se pisa ni queda debajo de un dedo.
    #[test]
    fn everything_fits_where_it_starts() {
        let mut wrong = Vec::new();
        // Con la letra del juego, si está en este equipo, y sin ella.
        let game = lex_pack::Game::find().and_then(|g| std::fs::read(g.content.join("data/fonts/Mojangles.ttf")).ok());
        for font in [None, Some(game).flatten()] {
            let context = egui::Context::default();
            kit::install_fonts(&context, font.clone(), None);
            context.run_ui(crate::overlay::canvas([800, 600], 1.0), |_| ()).textures_delta.clear();
            // Con los dedos, con el margen que deja el juego en un celular de verdad, y con ratón.
            let shapes = [Shape::default(), Shape { guiscale: -1, safe: [1.0, 0.893], touch: true }, Shape { guiscale: 0, safe: [1.0, 0.893], touch: false }];
            for (size, density) in [([2340, 1080], 2.8125), ([2400, 1080], 2.625), ([1600, 720], 2.0), ([3120, 1440], 3.5), ([1920, 1080], 2.625), ([2560, 1600], 2.0)] {
                // Con los veintidós a la vez, en las pantallas más pequeñas ya no hay sitio: ahí
                // basta con que no se pise lo que viene puesto.
                let room = size[1] >= 1080 && size[0] > size[1] * 2 || size[1] >= 1600;
                for (all, shape) in [false, true].into_iter().filter(|all| room || !all).flat_map(|all| shapes.map(|s| (all, s))) {
                    let scale = auto_scale(size, Some(density));
                    let base = hud_pixels(size, Some(density)) / scale;
                    let pixels = size.map(|v| v as f32);
                    let mut config = Config::default();
                    phone::adapt(&mut config, None);
                    for m in config.modules.iter_mut().filter(|_| all) {
                        m.enabled = true;
                    }
                    let mut buttons = Buttons::load(std::env::temp_dir().join("no-existe-lex-celular.json"));
                    buttons.measure(scale);
                    let shown: Vec<What> = What::ALL.into_iter().filter(|w| shape.touch && w.module().is_none_or(|id| config.module(id).enabled)).collect();
                    let bar = hotbar(size, &shape, scale);
                    context
                        .run_ui(crate::overlay::canvas(size, scale), |ui| {
                            let (screen, kit) = (ui.max_rect(), Kit::new(ui.ctx()));
                            let taken = taken(screen, &shape, bar, shown.iter().map(|w| buttons.rect(*w, pixels, scale)));
                            let on: Vec<usize> = (0..config.modules.len()).filter(|i| config.modules[*i].enabled && config.modules[*i].is_hud()).collect();
                            for i in spread(ui.painter(), &kit, &mut config.modules, &on, &taken, screen, base).into_iter().filter(|_| !all) {
                                let m = &config.modules[i];
                                wrong.push(format!("{size:?} {shape:?}: {} se va a {:?}", m.label, m.place));
                            }
                            let placed = hud::draw(ui.painter(), &kit, &config.modules, &HudData { hotbar: Some(bar), ..HudData::sample(0.0) }, screen, base);
                            for (n, one) in placed.iter().enumerate().filter(|(_, one)| one.part.is_none()) {
                                let name = config.modules[one.module].label;
                                if taken.iter().any(|t| t.shrink(0.5).intersects(one.rect)) {
                                    wrong.push(format!("{size:?} {shape:?}: {name} queda debajo de un mando"));
                                }
                                for other in placed.iter().enumerate().filter(|(k, other)| *k != n && other.rect.shrink(0.5).intersects(one.rect)).map(|(_, other)| other) {
                                    wrong.push(format!("{size:?} {shape:?}: {name} pisa {}", config.modules[other.module].label));
                                }
                            }
                        })
                        .textures_delta
                        .clear();
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Lo medido en un celular con la barra de los dedos: 606 píxeles de ancho, en medio, y
    /// 58 de margen por debajo.
    #[test]
    fn the_bar_is_where_a_real_phone_puts_it() {
        let shape = Shape { guiscale: -1, safe: [1.0, 964.0 / 1080.0], touch: true };
        let r = hotbar([2343, 1080], &shape, 1.0);
        assert!((r.width() - 606.0).abs() < 0.5 && (r.center().x - 1171.5).abs() < 0.5, "{r:?}");
        assert!((r.bottom() - 1022.0).abs() < 1.0 && (r.top() - 956.0).abs() < 1.5, "{r:?}");
        assert_eq!(hotbar([1920, 1080], &Shape { touch: false, ..Shape::default() }, 1.0), Rect::from_min_max(pos2(596.0, 992.0), pos2(1324.0, 1080.0)));
    }

    #[test]
    fn the_note_is_shown_two_seconds_and_only_on_entering() {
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

    #[test]
    fn walking_lights_the_same_keys_as_on_a_keyboard() {
        let keys = |yaw: f32, step: [f32; 3]| {
            let mut w = Walk::default();
            w.step(Some(([0.0, 64.0, 0.0], yaw)), 1.0);
            w.step(Some(([step[0], 64.0 + step[1], step[2]], yaw)), 1.1);
            w.keys
        };
        let only = |i: usize| std::array::from_fn::<bool, 5, _>(|k| k == i);
        // Mirando al sur, avanzar es ir hacia +z y la izquierda queda al este.
        assert_eq!((keys(0.0, [0.0, 0.0, 0.43]), keys(0.0, [0.43, 0.0, 0.0])), (only(0), only(1)));
        assert_eq!((keys(0.0, [0.0, 0.0, -0.43]), keys(0.0, [-0.43, 0.0, 0.0])), (only(2), only(3)));
        // Mirando al oeste, avanzar es ir hacia −x.
        assert_eq!((keys(90.0, [-0.43, 0.0, 0.0]), keys(90.0, [0.0, 0.42, 0.0])), (only(0), only(4)));
        // Quieto, o llevado a otro sitio de golpe, ninguna.
        assert_eq!((keys(0.0, [0.01, 0.0, 0.0]), keys(0.0, [0.0, 0.0, 90.0])), ([false; 5], [false; 5]));
    }

    #[test]
    fn it_reads_the_same_on_a_phone_and_on_a_tablet() {
        // Un celular de 6,6 pulgadas y una tableta de 10.
        let (phone, tablet) = (auto_scale([2340, 1080], Some(2.8125)), auto_scale([2560, 1600], Some(2.0)));
        assert!((2.2..2.41).contains(&phone) && (2.4..2.7).contains(&tablet), "{phone} {tablet}");
        assert_eq!((hud_pixels([2340, 1080], Some(2.8125)), hud_pixels([2340, 1080], None), hud_pixels([1280, 720], Some(1.0))), (2.0, 2.0, 1.0));
    }
}
