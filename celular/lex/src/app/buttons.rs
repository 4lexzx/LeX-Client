//! Los botones de LeX sobre el juego: el que abre el menú y los de los módulos que en
//! un teclado se usan con una tecla.

use std::path::PathBuf;

use egui::{Color32, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2, pos2, vec2};
use lex_ui::kit::{self, Kit};
use serde_json::{Value as Json, json};

use crate::input::{Phase, Press, Zone, gameinput};
use crate::phone;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum What {
    Menu,
    View,
    Zoom,
    List,
    Photo,
    Watch,
}

impl What {
    pub const ALL: [What; 6] = [What::Menu, What::View, What::Zoom, What::List, What::Photo, What::Watch];

    /// El módulo que lo enciende. El del menú está siempre.
    pub fn module(self) -> Option<&'static str> {
        match self {
            What::Menu => None,
            What::View => Some(phone::VIEW),
            What::Zoom => Some("Zoom"),
            What::List => Some("Lista de jugadores"),
            What::Photo => Some("Capturas"),
            What::Watch => Some("Cronómetro"),
        }
    }

    pub fn icon(self) -> char {
        match self {
            What::Menu => kit::sign::GRID,
            What::View => '\u{E7A4}',
            other => kit::module_icon(other.module().unwrap_or_default()),
        }
    }

    /// Con qué nombre se guarda dónde está.
    fn key(self) -> &'static str {
        self.module().unwrap_or("LeX")
    }

    /// Dónde está su centro de fábrica, de 0 a 1: arriba a la derecha, por encima de los
    /// botones que el juego tiene en ese lado.
    pub fn home(self) -> [f32; 2] {
        let (column, row) = match self {
            What::Menu => (0, 0),
            What::View => (0, 1),
            What::List => (1, 0),
            What::Zoom => (1, 1),
            What::Photo => (2, 0),
            What::Watch => (2, 1),
        };
        [0.958 - column as f32 * 0.058, 0.066 + row as f32 * 0.108]
    }

    /// Se queda puesto con un toque, o solo mientras se mantiene.
    fn stays(self) -> bool {
        matches!(self, What::Zoom | What::List)
    }
}

/// Fuera de la partida, el del menú: la cabecera de los menús del juego tiene ese hueco, y
/// arriba a la derecha están sus propios botones.
const OUTSIDE: [f32; 2] = [0.100, 0.060];

/// Dónde están todos y cómo se ven, para poder deshacer.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Layout {
    places: [Option<[f32; 2]>; What::ALL.len()],
    size: f32,
    alpha: f32,
}

/// Lo que se ha hecho con un botón.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Did {
    Tap,
    /// Se ha mantenido sin moverlo.
    Long,
}

#[derive(Clone, Copy, Default)]
struct State {
    /// Desde cuándo hay un dedo encima.
    since: Option<f64>,
    /// Puesto con un toque.
    latched: bool,
    /// Ya lo estaba al volver a tocarlo.
    was: bool,
    moved: bool,
    long: bool,
    /// Por dónde iba el dedo, para el zoom.
    y: f32,
    /// Cuándo se soltó.
    left: f64,
}

/// Mantener el dedo este tiempo ya no es un toque.
const QUICK: f64 = 0.26;
const HOLD: f64 = 0.38;

pub struct Buttons {
    file: PathBuf,
    places: [Option<[f32; 2]>; What::ALL.len()],
    /// Tamaño respecto al normal, y cuánto se ven.
    pub size: f32,
    pub alpha: f32,
    state: [State; What::ALL.len()],
    /// El del menú se está llevando a otro sitio: del dedo a su centro.
    drag: Option<[f32; 2]>,
    /// Se está en los menús del juego.
    pub outside: bool,
    /// Lo que mide un botón, en píxeles.
    side: f32,
    dirty: bool,
}

impl Buttons {
    pub fn load(file: PathBuf) -> Buttons {
        let raw: Json = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let number = |name: &str, low: f32, high: f32| raw[name].as_f64().map_or(1.0, |v| (v as f32).clamp(low, high));
        let place = |w: What| {
            let at = &raw["sitios"][w.key()];
            let axis = |i: usize| Some((at.get(i)?.as_f64()? as f32).clamp(0.0, 1.0));
            Some([axis(0)?, axis(1)?])
        };
        Buttons { places: What::ALL.map(place), size: number("tamaño", 0.6, 1.8), alpha: number("se ven", 0.25, 1.0), state: Default::default(), drag: None, outside: false, side: 95.0, dirty: false, file }
    }

    /// Lo que hay que guardar, si ha cambiado algo.
    pub fn save(&mut self) -> Option<(PathBuf, Json)> {
        std::mem::take(&mut self.dirty).then(|| {
            let places: serde_json::Map<String, Json> = What::ALL.iter().zip(self.places).filter_map(|(w, p)| Some((w.key().to_string(), json!(p?)))).collect();
            (self.file.clone(), json!({ "sitios": places, "tamaño": self.size, "se ven": self.alpha }))
        })
    }

    pub fn changed(&mut self) {
        self.dirty = true;
    }

    pub fn place(&self, w: What) -> [f32; 2] {
        self.places[w as usize].unwrap_or_else(|| w.home())
    }

    pub fn put(&mut self, w: What, at: [f32; 2]) {
        self.places[w as usize] = Some(at.map(|v| v.clamp(0.0, 1.0)));
        self.dirty = true;
    }

    /// Uno, a su sitio de fábrica.
    pub fn send_home(&mut self, w: What) {
        self.places[w as usize] = None;
        self.dirty = true;
    }

    pub fn layout(&self) -> Layout {
        Layout { places: self.places, size: self.size, alpha: self.alpha }
    }

    pub fn set_layout(&mut self, l: Layout) {
        (self.places, self.size, self.alpha, self.dirty) = (l.places, l.size, l.alpha, true);
    }

    /// Todos a su sitio y a su tamaño de fábrica.
    pub fn reset(&mut self) {
        (self.places, self.size, self.alpha, self.dirty) = ([None; What::ALL.len()], 1.0, 1.0, true);
    }

    /// `point`: cuántos píxeles tiene un punto en esta pantalla.
    pub fn measure(&mut self, point: f32) {
        self.side = (42.0 * point * self.size).round();
    }

    /// Dónde está en la pantalla, en píxeles: su centro no se sale de ella.
    fn center(&self, w: What, size: [f32; 2]) -> [f32; 2] {
        let at = if self.outside && w == What::Menu { OUTSIDE } else { self.place(w) };
        let half = self.side / 2.0 + 4.0;
        std::array::from_fn(|i| (at[i] * size[i]).clamp(half, (size[i] - half).max(half)))
    }

    /// Los que se tocan ahora. Un poco más grandes de lo que se ven, sin quitarle
    /// sitio al de al lado.
    pub fn zones(&self, shown: &[What], size: [f32; 2]) -> Vec<Zone> {
        let all: Vec<(What, [f32; 2])> = shown.iter().map(|w| (*w, self.center(*w, size))).collect();
        let zone = |&(w, [x, y]): &(What, [f32; 2])| {
            let near = all.iter().filter(|o| o.0 != w).map(|(_, o)| (o[0] - x).abs().max((o[1] - y).abs()) / 2.0);
            let half = near.fold(self.side * 0.64, f32::min).max(self.side * 0.5);
            Zone { id: w as u8, rect: [x - half, y - half, x + half, y + half] }
        };
        all.iter().map(zone).collect()
    }

    /// Está haciendo efecto: con el dedo encima o puesto con un toque.
    pub fn held(&self, w: What) -> bool {
        let s = &self.state[w as usize];
        w.stays() && (s.since.is_some() || s.latched)
    }

    /// Algo se mueve: hay que dibujar en cada fotograma.
    pub fn moving(&self, now: f64) -> bool {
        self.state.iter().any(|s| s.since.is_some() || now - s.left < 0.2)
    }

    /// Se ha abierto otra pantalla: nada se queda puesto.
    pub fn release(&mut self) {
        for s in &mut self.state {
            (s.since, s.latched) = (None, false);
        }
        self.drag = None;
    }

    /// Lo que ha pasado con los dedos desde el fotograma anterior.
    pub fn feed(&mut self, presses: &[Press], size: [f32; 2], now: f64) -> Vec<(What, Did)> {
        let mut out = Vec::new();
        for p in presses {
            let Some(w) = What::ALL.get(p.id as usize).copied() else { continue };
            // Antes de que se mueva, por si ya llevaba un rato quieto.
            self.hold(w, p.time, &mut out);
            let far = (p.at[0] - p.from[0]).hypot(p.at[1] - p.from[1]) > self.side * 0.28;
            let center = self.center(w, size);
            let s = &mut self.state[w as usize];
            match p.phase {
                Phase::Down => *s = State { since: Some(p.since), was: s.latched, latched: s.latched, y: p.at[1], ..State::default() },
                Phase::Move => {
                    s.moved |= far;
                    if w == What::Zoom {
                        // Un botón de recorrido son dos muescas de la rueda.
                        let notches = (s.y - p.at[1]) / self.side * 2.0;
                        gameinput::turn_wheel((notches * 120.0) as i64);
                        s.y = p.at[1];
                    }
                    if w == What::Menu && s.long && !self.outside {
                        let [dx, dy] = *self.drag.get_or_insert([center[0] - p.at[0], center[1] - p.at[1]]);
                        self.put(w, [(p.at[0] + dx) / size[0].max(1.0), (p.at[1] + dy) / size[1].max(1.0)]);
                    }
                }
                Phase::Up | Phase::Lost => {
                    let quick = p.phase == Phase::Up && !s.moved && !s.long;
                    if quick {
                        out.push((w, Did::Tap));
                    }
                    s.latched = w.stays() && quick && p.time - p.since < QUICK && !s.was;
                    (s.since, s.left) = (None, p.time);
                    if w == What::Menu {
                        self.drag = None;
                    }
                }
            }
        }
        for w in What::ALL {
            self.hold(w, now, &mut out);
        }
        out
    }

    fn hold(&mut self, w: What, now: f64, out: &mut Vec<(What, Did)>) {
        let s = &mut self.state[w as usize];
        if s.since.is_some_and(|at| now - at >= HOLD) && !s.moved && !s.long {
            s.long = true;
            out.push((w, Did::Long));
        }
    }

    /// `scale`: píxeles por punto.
    pub fn draw(&self, p: &Painter, kit: &Kit, shown: &[What], size: [f32; 2], scale: f32, now: f64) {
        for w in shown {
            let [x, y] = self.center(*w, size);
            let s = &self.state[*w as usize];
            let on = self.held(*w);
            let press = if s.since.is_some() { 1.0 } else { (1.0 - (now - s.left) as f32 / 0.16).clamp(0.0, 1.0) };
            button(p, kit, *w, pos2(x, y) / scale, self.side / scale, on, press, self.alpha);
        }
    }

    /// El sitio de cada uno en puntos, para moverlos en el editor.
    pub fn rect(&self, w: What, size: [f32; 2], scale: f32) -> Rect {
        let [x, y] = self.center(w, size);
        Rect::from_center_size(pos2(x, y) / scale, Vec2::splat(self.side / scale))
    }
}

/// Un botón: oscuro y medio transparente para no tapar el juego, y del color de LeX
/// mientras hace algo.
#[allow(clippy::too_many_arguments)]
fn button(p: &Painter, kit: &Kit, w: What, center: Pos2, side: f32, on: bool, press: f32, alpha: f32) {
    let r = Rect::from_center_size(center, Vec2::splat(side * (1.0 - 0.06 * press)));
    let round = r.width() * 0.30;
    let accent = kit::deep(kit.accent);
    let lit = if on { 1.0 } else { press * 0.8 };
    let fill = kit::mix(Color32::from_rgba_unmultiplied(9, 13, 20, (150.0 * alpha) as u8), kit::tint(accent, 0.85), lit);
    p.rect_filled(r, round, fill);
    p.rect_stroke(r, round, Stroke::new(1.0, Color32::from_white_alpha(((26.0 + 60.0 * lit) * alpha) as u8)), StrokeKind::Inside);
    if w == What::Menu {
        let k = r.width() * 0.62;
        kit.badge(p, Rect::from_center_size(center, vec2(k, k)), 0.35 + 0.65 * alpha.max(lit));
    } else {
        kit::icon(p, center, r.width() * 0.54, w.icon(), Color32::from_white_alpha(((190.0 + 65.0 * lit) * alpha.max(lit)) as u8));
    }
}

/// Un aviso corto junto a un botón, con el sitio que ocupa.
pub struct Bubble {
    pub rect: Rect,
    texts: [std::sync::Arc<egui::Galley>; 2],
    alpha: f32,
}

impl Bubble {
    pub fn new(p: &Painter, screen: Rect, beside: Rect, title: &str, text: &str, alpha: f32) -> Bubble {
        let ink = |c: Color32| c.gamma_multiply(alpha);
        let first = p.layout_no_wrap(title.into(), kit::strong(kit::TEXT), ink(kit::WHITE));
        let second = p.layout_no_wrap(text.into(), kit::plain(kit::SMALL), ink(kit::DIM));
        let size = vec2(first.size().x.max(second.size().x) + 28.0, 46.0);
        let slide = (1.0 - alpha) * 10.0;
        let x = if beside.center().x > screen.center().x { beside.left() - 10.0 - size.x + slide } else { beside.right() + 10.0 - slide };
        let y = (beside.center().y - size.y / 2.0).clamp(screen.top() + 6.0, screen.bottom() - size.y - 6.0);
        Bubble { rect: Rect::from_min_size(pos2(x, y), size), texts: [first, second], alpha }
    }

    pub fn draw(self, p: &Painter) {
        let r = self.rect;
        p.rect_filled(r, 12.0, Color32::from_rgba_unmultiplied(12, 16, 24, 246).gamma_multiply(self.alpha));
        for (text, y) in self.texts.into_iter().zip([8.0, 26.0]) {
            p.galley(r.min + vec2(14.0, y), text, kit::WHITE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: [f32; 2] = [2340.0, 1080.0];

    fn fresh() -> Buttons {
        Buttons::load(std::env::temp_dir().join("no-existe-lex-celular.json"))
    }

    /// Un dedo que se apoya, pasa por esos sitios y se levanta.
    fn touch(w: What, from: [f32; 2], path: &[([f32; 2], f64)], since: f64, end: f64) -> Vec<Press> {
        let press = |phase, at, time| Press { id: w as u8, phase, at, from, since, time };
        let last = path.last().map_or(from, |p| p.0);
        std::iter::once(press(Phase::Down, from, since)).chain(path.iter().map(|(at, t)| press(Phase::Move, *at, *t))).chain([press(Phase::Up, last, end)]).collect()
    }

    #[test]
    fn a_tap_opens_the_menu_and_a_swipe_does_not() {
        let mut b = fresh();
        assert_eq!(b.feed(&touch(What::Menu, [2200.0, 80.0], &[], 1.0, 1.1), SIZE, 1.2), [(What::Menu, Did::Tap)]);
        // Pasar el dedo por encima al girar la cámara no abre nada ni lo mueve.
        assert!(b.feed(&touch(What::Menu, [2200.0, 80.0], &[([1900.0, 300.0], 2.05)], 2.0, 2.1), SIZE, 2.2).is_empty());
        assert_eq!(b.place(What::Menu), What::Menu.home());
    }

    #[test]
    fn holding_the_menu_button_carries_it() {
        let mut b = fresh();
        let home = b.center(What::Menu, SIZE);
        let to = [home[0] - 1000.0, home[1] + 400.0];
        let did = b.feed(&touch(What::Menu, home, &[(home, 1.5), (to, 1.7)], 1.0, 1.8), SIZE, 1.9);
        assert_eq!(did, [(What::Menu, Did::Long)]);
        let now = b.center(What::Menu, SIZE);
        assert!((now[0] - to[0]).abs() < 1.0 && (now[1] - to[1]).abs() < 1.0, "{now:?}");
        // Se guarda, y no se puede sacar de la pantalla.
        let (_, json) = b.save().unwrap();
        assert!(json["sitios"]["LeX"].is_array() && b.save().is_none());
        b.put(What::Menu, [5.0, -3.0]);
        let edge = b.center(What::Menu, SIZE);
        assert!(edge[0] < SIZE[0] - b.side / 2.0 && edge[1] > b.side / 2.0);
    }

    #[test]
    fn zoom_stays_with_a_tap_or_while_you_hold_it() {
        let mut b = fresh();
        let at = b.center(What::Zoom, SIZE);
        b.feed(&touch(What::Zoom, at, &[], 1.0, 1.1), SIZE, 1.2);
        assert!(b.held(What::Zoom));
        // Otro toque lo quita.
        b.feed(&touch(What::Zoom, at, &[], 2.0, 2.1), SIZE, 2.2);
        assert!(!b.held(What::Zoom));
        // Manteniéndolo dura lo que el dedo, y deslizar es la rueda.
        let all = touch(What::Zoom, at, &[([at[0], at[1] - b.side], 3.3)], 3.0, 3.9);
        gameinput::take_wheel();
        b.feed(&all[..2], SIZE, 3.5);
        assert!(b.held(What::Zoom) && gameinput::take_wheel() == 240);
        b.feed(&all[2..], SIZE, 4.0);
        assert!(!b.held(What::Zoom));
        // Al abrir otra pantalla se suelta.
        b.feed(&touch(What::List, at, &[], 5.0, 5.1), SIZE, 5.2);
        assert!(b.held(What::List));
        b.release();
        assert!(!b.held(What::List));
    }

    #[test]
    fn buttons_start_apart_from_each_other_and_from_the_controls() {
        let mut b = fresh();
        b.measure(2.3);
        let zones = b.zones(&What::ALL, SIZE);
        for (i, a) in zones.iter().enumerate() {
            let [l, t, r, d] = a.rect;
            assert!(zones[i + 1..].iter().all(|o| r <= o.rect[0] || o.rect[2] <= l || d <= o.rect[1] || o.rect[3] <= t), "{i}");
            for [cl, ct, cr, cd] in phone::CONTROLS {
                assert!(r <= cl * SIZE[0] || cr * SIZE[0] <= l || d <= ct * SIZE[1] || cd * SIZE[1] <= t, "{i}");
            }
        }
    }
}
