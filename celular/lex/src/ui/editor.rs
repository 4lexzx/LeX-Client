//! Colocar el HUD y los botones con los dedos: se arrastra cada cosa sobre el juego,
//! se tira de su esquina (o se pellizca) para cambiarle el tamaño, y manteniendo el
//! dedo sale lo demás.

use egui::{Align2, Color32, Id, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, pos2, vec2};
use lex_core::{Config, Module, Value};
use lex_ui::hud::{self, HudData};
use lex_ui::kit::{self, BACK, DIM, FAINT, FLOAT, HAIR, Kit, Look, SIDE, SMALL, TEXT, WHITE, icon, mark, mix, module_icon, paint_color, plain, sign, strong, text, tint};

use super::sheet::Sheet;
use crate::app::buttons::{Buttons, What};
use crate::input;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Done,
    Changed,
}

/// Lo que se puede mover: un elemento del HUD, una de sus piezas o un botón.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Item {
    Hud(usize, Option<usize>),
    Button(What),
}

impl Item {
    fn module(self) -> Option<usize> {
        match self {
            Item::Hud(m, _) => Some(m),
            Item::Button(_) => None,
        }
    }
}

struct Spot {
    item: Item,
    rect: Rect,
}

enum Drag {
    /// Lo elegido se mueve a la vez. `alone`: si al final solo era un toque, queda
    /// elegido solo ese.
    Move { from: Pos2, start: Vec<(Item, Rect)>, moved: bool, alone: Option<Item> },
    /// Se tira de la esquina, o se pellizca. `grip`: la esquina y el dedo.
    Scale { grip: Option<(Vec2, Rect, f32)>, start: Vec<(Item, Rect, f32)>, whole: Vec<usize>, by: f32 },
    /// Un recuadro para elegir varios.
    Frame { from: Pos2 },
}

#[derive(Clone)]
struct Step {
    module: usize,
    place: [f32; 2],
    parts: Vec<Option<[f32; 2]>>,
    sizes: Vec<f32>,
    scale: f32,
    enabled: bool,
}

/// Cómo ordenar varios elementos.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Order {
    Left,
    Middle,
    Right,
    /// Uno debajo de otro, bien juntos.
    Pile,
}

#[derive(Default)]
pub struct Editor {
    drag: Option<Drag>,
    selected: Vec<Item>,
    /// Lista para añadir elementos.
    adding: bool,
    /// Lo que sale al mantener el dedo.
    menu: Option<Pos2>,
    sheet: Option<Sheet>,
    undo: Vec<(Vec<Step>, crate::app::buttons::Layout)>,
    /// Dónde y cuándo se apoyó el dedo, por si se queda quieto.
    pressed: Option<(Pos2, f64)>,
    /// El último toque, por si son dos seguidos.
    tapped: Option<(Item, f64)>,
}

/// Distancia a la que un elemento se pega a una guía.
const SNAP: f32 = 7.0;
/// Aire junto a los bordes de la pantalla.
const MARGIN: f32 = 8.0;
const SCALES: std::ops::RangeInclusive<f32> = 0.5..=3.0;
/// Con estos tamaños la letra del juego cae en píxeles enteros.
const CRISP: [f32; 6] = [0.5, 1.0, 1.5, 2.0, 2.5, 3.0];
const EDGE: f32 = 3.0;
/// El dedo tapa la esquina: se coge desde un poco más afuera y con margen.
const OUT: f32 = 7.0;
const GRIP: f32 = 21.0;
/// Hasta aquí el dedo no se ha movido.
const SLOP: f32 = 6.0;
const LONG: f64 = 0.42;
/// A menos de esto, dos elementos elegidos se tratan como uno al agrandarlos.
const BESIDE: f32 = 14.0;

/// Dónde se pega un borde. Devuelve cuánto hay que moverse y la guía.
fn snap(edges: [f32; 3], lines: &[(f32, bool)]) -> Option<(f32, f32)> {
    let mut best: Option<(f32, f32)> = None;
    for (i, edge) in edges.into_iter().enumerate() {
        for (line, center) in lines {
            // El centro solo se alinea con centros, y los lados con lados.
            if *center != (i == 1) {
                continue;
            }
            let d = line - edge;
            if d.abs() <= SNAP && best.is_none_or(|(b, _)| d.abs() < b.abs()) {
                best = Some((d, *line));
            }
        }
    }
    best
}

fn place_of(screen: Rect, at: Pos2, size: Vec2) -> [f32; 2] {
    let free = screen.size() - size;
    let f = |v: f32, free: f32| if free <= 0.5 { 0.5 } else { (v / free).clamp(0.0, 1.0) };
    [f(at.x - screen.left(), free.x), f(at.y - screen.top(), free.y)]
}

fn put(all: &mut [Module], buttons: &mut Buttons, screen: Rect, item: Item, r: Rect) {
    match item {
        Item::Hud(module, part) => {
            let place = place_of(screen, r.min, r.size());
            let m = &mut all[module];
            match part.and_then(|i| m.parts.get_mut(i)) {
                Some(p) => *p = Some(place),
                None => m.place = place,
            }
        }
        Item::Button(w) => {
            let at = (r.center() - screen.min) / screen.size();
            buttons.put(w, [at.x, at.y]);
        }
    }
}

/// Dónde va cada uno al ordenar varios.
fn arrange(screen: Rect, all: &[(Item, Rect)], how: Order) -> Vec<(Item, Rect)> {
    let whole = all.iter().fold(Rect::NOTHING, |a, (_, r)| a.union(*r));
    let x = |r: &Rect| match how {
        Order::Left => whole.left(),
        Order::Middle => whole.center().x - r.width() / 2.0,
        Order::Right => whole.right() - r.width(),
        // Pegados al lado de la pantalla que tienen más cerca.
        Order::Pile if whole.center().x > screen.center().x => whole.right() - r.width(),
        Order::Pile => whole.left(),
    };
    let mut out: Vec<(Item, Rect)> = all.to_vec();
    out.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
    let high: f32 = out.iter().map(|(_, r)| r.height() + 4.0).sum::<f32>() - 4.0;
    let mut y = whole.top().min(screen.bottom() - high).max(screen.top());
    for (_, r) in &mut out {
        let top = if how == Order::Pile { y } else { r.top() };
        y += r.height() + 4.0;
        *r = Rect::from_min_size(pos2(x(r), top).round(), r.size());
    }
    out
}

/// Los módulos de una selección, sin repetir.
fn modules(items: &[Item]) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    for m in items.iter().filter_map(|i| i.module()) {
        if !out.contains(&m) {
            out.push(m);
        }
    }
    out
}

/// La esquina que mira al centro de la pantalla (0–1 en cada eje).
fn handle_corner(screen: Rect, r: Rect) -> Vec2 {
    let c = r.center();
    vec2(if c.x > screen.center().x + 1.0 { 0.0 } else { 1.0 }, if c.y > screen.center().y + 1.0 { 0.0 } else { 1.0 })
}

/// Dónde se dibuja el cuadradito del que se tira.
fn grip_point(screen: Rect, r: Rect) -> Pos2 {
    let r = r.expand(EDGE);
    r.min + r.size() * handle_corner(screen, r)
}

/// El dedo está en la esquina de este elemento. Dentro de él manda moverlo, salvo
/// justo en el cuadradito.
fn on_grip(screen: Rect, r: Rect, at: Pos2) -> bool {
    let corner = grip_point(screen, r);
    let away = (handle_corner(screen, r) * 2.0 - Vec2::splat(1.0)) * OUT;
    (corner + away).distance(at) < GRIP && (!r.contains(at) || corner.distance(at) < 9.0)
}

/// Cambia el tamaño de varios, contado siempre desde como empezaron. Los que están
/// juntos siguen juntos: crecen como si fueran uno solo.
fn resize_all(all: &mut [Module], buttons: &mut Buttons, screen: Rect, start: &[(Item, Rect, f32)], whole: &[usize], ratio: f32) {
    let ratio = start.iter().fold(ratio, |r, (_, _, before)| r.clamp(SCALES.start() / before, (SCALES.end() / before).max(SCALES.start() / before)));
    let mut groups: Vec<(Rect, Vec<usize>)> = Vec::new();
    for (i, (item, rect, before)) in start.iter().enumerate() {
        match item {
            // Los botones miden todos lo mismo.
            Item::Button(_) => {
                buttons.size = (before * ratio).clamp(0.6, 1.8);
                buttons.changed();
                continue;
            }
            Item::Hud(module, _) if whole.contains(module) => {
                all[*module].set("Escala", Value::Float(before * ratio));
                continue;
            }
            Item::Hud(..) => {}
        }
        let near = rect.expand(BESIDE);
        let (mut one, mut mine) = (*rect, vec![i]);
        groups.retain(|(r, items)| {
            let touch = items.iter().any(|&i| start[i].1.intersects(near));
            if touch {
                one = one.union(*r);
                mine.extend(items);
            }
            !touch
        });
        groups.push((one, mine));
    }
    for (around, items) in groups {
        let keep = around.min + around.size() * (Vec2::splat(1.0) - handle_corner(screen, around));
        for (item, rect, before) in items.into_iter().map(|i| &start[i]) {
            if let Item::Hud(module, part) = item {
                all[*module].set_scale(*part, before * ratio);
            }
            put(all, buttons, screen, *item, Rect::from_min_size(keep + (rect.min - keep) * ratio, rect.size() * ratio));
        }
    }
}

const LIST: Vec2 = vec2(700.0, 342.0);

fn bar_rect(screen: Rect) -> Rect {
    let size = vec2(540.0f32.min(screen.width() - 24.0), 56.0);
    Rect::from_min_size((screen.center() - size / 2.0).round(), size)
}

/// El panel va al lado contrario del elemento, para no taparlo.
fn panel_rect(screen: Rect, target: Option<Rect>) -> Rect {
    let size = vec2(392.0, screen.height() - 20.0);
    let left = target.is_some_and(|r| r.center().x > screen.center().x);
    let x = if left { screen.left() + 26.0 } else { screen.right() - size.x - 26.0 };
    Rect::from_min_size(pos2(x, screen.top() + 10.0).round(), size)
}

impl Editor {
    /// Empieza con un elemento ya elegido.
    /// Con uno ya elegido: lo que enseña o, si solo tiene un botón, su botón.
    pub fn with(module: Option<usize>, all: &[Module]) -> Editor {
        let item = |m: usize| What::ALL.into_iter().find(|w| w.module() == Some(all[m].id) && !all[m].is_hud()).map_or(Item::Hud(m, None), Item::Button);
        Editor { selected: module.map(item).into_iter().collect(), ..Default::default() }
    }

    /// Cierra lo que haya abierto encima. `false` si no había nada.
    pub fn back(&mut self) -> bool {
        if let Some(s) = &mut self.sheet {
            if !s.back() {
                self.sheet = None;
            }
            return true;
        }
        if self.menu.take().is_some() || std::mem::take(&mut self.adding) {
            return true;
        }
        let several = self.selected.len() > 1;
        if several {
            self.selected.clear();
        }
        several
    }

    fn remember(&mut self, all: &[Module], buttons: &Buttons, which: &[usize]) {
        let steps = which.iter().map(|&i| (i, &all[i])).map(|(module, m)| Step { module, place: m.place, parts: m.parts.clone(), sizes: m.sizes.clone(), scale: m.float("Escala"), enabled: m.enabled }).collect();
        self.undo.push((steps, buttons.layout()));
        if self.undo.len() > 60 {
            self.undo.remove(0);
        }
    }

    fn undo(&mut self, all: &mut [Module], buttons: &mut Buttons) -> bool {
        let Some((step, layout)) = self.undo.pop() else { return false };
        for s in step {
            let m = &mut all[s.module];
            (m.place, m.parts, m.sizes, m.enabled) = (s.place, s.parts, s.sizes, s.enabled);
            m.set("Escala", Value::Float(s.scale));
        }
        buttons.set_layout(layout);
        true
    }

    /// Los módulos elegidos con todas sus piezas, y todas en su sitio de fábrica: esos
    /// cambian de tamaño enteros y se recolocan solos junto a la barra.
    fn whole(&self, all: &[Module], placed: &[Spot]) -> Vec<usize> {
        let mut out = modules(&self.selected);
        out.retain(|&i| {
            let mine: Vec<Item> = placed.iter().map(|p| p.item).filter(|p| matches!(p, Item::Hud(m, Some(_)) if *m == i)).collect();
            !mine.is_empty() && all[i].parts.iter().all(Option::is_none) && all[i].sizes.iter().all(|s| *s == 1.0) && mine.iter().all(|p| self.selected.contains(p))
        });
        out
    }

    /// Los elegidos con su sitio y su tamaño de ahora.
    fn scales(&self, all: &[Module], buttons: &Buttons, placed: &[Spot]) -> Vec<(Item, Rect, f32)> {
        let scale = |i: Item| match i {
            Item::Hud(m, part) => all[m].scale(part),
            Item::Button(_) => buttons.size,
        };
        self.selected.iter().filter_map(|s| Some((*s, placed.iter().find(|p| p.item == *s)?.rect, scale(*s)))).collect()
    }

    /// `size`: la pantalla en píxeles, que es como se guardan los botones.
    #[allow(clippy::too_many_arguments)]
    pub fn show(&mut self, ui: &mut Ui, kit: &mut Kit, config: &mut Config, buttons: &mut Buttons, live: &HudData, base: f32, size: [f32; 2], t: f32) -> Vec<Action> {
        let mut actions = Vec::new();
        let screen = ui.max_rect();
        let now = live.time;
        let scale = size[0] / screen.width().max(1.0);
        kit.capturing = false;
        kit.accent = paint_color(config.theme.accent);
        kit.animations = config.theme.animations;
        let p = ui.painter().clone();
        p.rect_filled(screen, 0.0, Color32::from_black_alpha((80.0 * t) as u8));

        // Lo que ahora no tiene datos se enseña con unos de muestra.
        let mut sample = HudData::sample(now);
        sample.hotbar = live.hotbar;
        let mut placed: Vec<Spot> = Vec::new();
        for (i, m) in config.modules.iter().enumerate().filter(|(_, m)| m.enabled && m.is_hud()) {
            for part in hud::parts(m) {
                let data = if hud::measure(&p, kit, m, part, live, base).is_some() { live } else { &sample };
                let Some(size) = hud::measure(&p, kit, m, part, data, base) else { continue };
                let at = hud::spot(screen, m, part, size, data, base);
                hud::draw_at(&p, kit, m, part, data, at, base, 1.0);
                placed.push(Spot { item: Item::Hud(i, part), rect: Rect::from_min_size(at, size) });
            }
        }
        let shown: Vec<What> = What::ALL.into_iter().filter(|w| !input::by_keys() && w.module().is_none_or(|id| config.modules.iter().any(|m| m.id == id && m.enabled))).collect();
        buttons.draw(&p, kit, &shown, size, scale, now);
        placed.extend(shown.iter().map(|w| Spot { item: Item::Button(*w), rect: buttons.rect(*w, size, scale) }));
        // Un módulo entero con las piezas sueltas son todas sus piezas.
        self.selected = std::mem::take(&mut self.selected)
            .into_iter()
            .flat_map(|s| {
                let mine = |i: &Item| *i == s || matches!((s, i), (Item::Hud(a, None), Item::Hud(b, Some(_))) if a == *b);
                placed.iter().map(|p| p.item).filter(mine).collect::<Vec<_>>()
            })
            .collect();
        let place = |item: Item| placed.iter().find(|p| p.item == item).map(|p| p.rect);
        let chosen: Vec<(Item, Rect)> = self.selected.iter().filter_map(|s| Some((*s, place(*s)?))).collect();

        let dragging = matches!(self.drag, Some(Drag::Move { moved: true, .. } | Drag::Scale { .. } | Drag::Frame { .. }));
        let bar = bar_rect(screen);
        let list = Rect::from_center_size(screen.center(), LIST.min(screen.size() - Vec2::splat(16.0)));
        let aside = self.sheet.as_ref().map(|s| panel_rect(screen, placed.iter().find(|p| p.item.module() == Some(s.module)).map(|p| p.rect)));
        let pinch = ui.input(|i| i.multi_touch());
        let (pointer, pressed, second, down) = ui.input(|i| (i.pointer.interact_pos(), i.pointer.primary_pressed(), i.pointer.secondary_pressed(), i.pointer.primary_down()));
        let floating = self.menu.is_some();
        let busy = |at: Pos2| floating || (self.adding && list.contains(at)) || (!self.adding && bar.contains(at)) || aside.is_some_and(|r| r.contains(at)) || (aside.is_some() && ui.ctx().layer_id_at(at).is_some_and(|l| l.order > egui::Order::Middle));

        if (pressed || second) && let Some(at) = pointer.filter(|at| !busy(*at)) {
            self.adding = false;
            self.pressed = Some((at, now));
            // Los más pequeños ganan: así se puede coger uno que está sobre otro.
            let least = |a: &&Spot, b: &&Spot| a.rect.area().total_cmp(&b.rect.area());
            let grip = placed.iter().filter(|q| self.selected.contains(&q.item) && on_grip(screen, q.rect, at)).min_by(least);
            let under = placed.iter().filter(|q| q.rect.contains(at)).min_by(least).or_else(|| placed.iter().filter(|q| q.rect.expand(9.0).contains(at)).min_by(|a, b| a.rect.distance_to_pos(at).total_cmp(&b.rect.distance_to_pos(at))));
            if let Some(q) = grip.or(under) {
                let known = self.selected.contains(&q.item);
                if !known {
                    self.selected = vec![q.item];
                }
                // El que se ha cogido va delante: es el que manda.
                self.selected.sort_by_key(|s| *s != q.item);
                self.remember(&config.modules, buttons, &modules(&self.selected));
                self.drag = Some(if grip.is_some() {
                    let start = self.scales(&config.modules, buttons, &placed);
                    let before = start.first().map_or(1.0, |s| s.2);
                    Drag::Scale { grip: Some((handle_corner(screen, q.rect), q.rect, before)), whole: self.whole(&config.modules, &placed), start, by: 1.0 }
                } else {
                    let start = self.selected.iter().filter_map(|s| Some((*s, place(*s)?))).collect();
                    Drag::Move { from: at, start, moved: false, alone: known.then_some(q.item) }
                });
                match q.item.module() {
                    Some(m) if self.sheet.as_ref().is_some_and(|s| s.module != m || self.selected.len() > 1) => self.sheet = Some(Sheet::group(modules(&self.selected))),
                    None => self.sheet = None,
                    _ => {}
                }
            } else {
                self.selected.clear();
                self.sheet = None;
                self.drag = Some(Drag::Frame { from: at });
            }
        }
        // Con dos dedos se pellizca lo elegido, sin tener que acertar en la esquina.
        if let Some(touch) = pinch.filter(|_| self.menu.is_none() && !self.adding && self.sheet.is_none() && !self.selected.is_empty()) {
            if !matches!(self.drag, Some(Drag::Scale { grip: None, .. })) {
                if self.drag.is_none() {
                    self.remember(&config.modules, buttons, &modules(&self.selected));
                }
                self.drag = Some(Drag::Scale { grip: None, start: self.scales(&config.modules, buttons, &placed), whole: self.whole(&config.modules, &placed), by: 1.0 });
            }
            if let Some(Drag::Scale { by, .. }) = &mut self.drag {
                *by *= touch.zoom_delta;
            }
        }
        // El dedo quieto o el clic derecho.
        let still = matches!(self.drag, Some(Drag::Move { moved: false, .. }));
        if still && let Some((at, since)) = self.pressed
            && (second || down && now - since >= LONG)
        {
            (self.drag, self.pressed, self.menu) = (None, None, Some(at));
            self.undo.pop();
            if !second {
                crate::sys::buzz();
            }
        }
        if !down && let Some(drag) = self.drag.take() {
            self.pressed = None;
            if let Drag::Move { moved: false, alone, .. } = &drag {
                if let Some(item) = alone {
                    self.selected = vec![*item];
                }
                // Dos toques seguidos abren sus ajustes.
                let item = self.selected[0];
                let twice = self.tapped.take().is_some_and(|(last, at)| last == item && now - at < 0.4);
                match item.module() {
                    Some(m) if twice => self.sheet = Some(Sheet::new(m)),
                    _ => self.tapped = Some((item, now)),
                }
            }
            if !matches!(drag, Drag::Frame { .. }) {
                // Un toque sin mover nada no cuenta como cambio.
                let same = self.undo.last().is_some_and(|(steps, layout)| {
                    *layout == buttons.layout()
                        && steps.iter().all(|s| {
                            let m = &config.modules[s.module];
                            m.place == s.place && m.parts == s.parts && m.sizes == s.sizes && m.float("Escala") == s.scale
                        })
                });
                if same {
                    self.undo.pop();
                } else {
                    actions.push(Action::Changed);
                }
            }
        }

        let mut guides: Vec<[Pos2; 2]> = Vec::new();
        match (&mut self.drag, pointer) {
            (Some(Drag::Move { from, start, moved, .. }), Some(at)) => {
                *moved |= at.distance(*from) > SLOP;
                if *moved {
                    let whole = start.iter().fold(Rect::NOTHING, |a, (_, r)| a.union(*r));
                    let size = whole.size();
                    let mut min = whole.min + (at - *from);
                    let mut x = vec![(screen.left(), false), (screen.left() + MARGIN, false), (screen.right(), false), (screen.right() - MARGIN, false), (screen.center().x, true)];
                    let mut y = vec![(screen.top(), false), (screen.top() + MARGIN, false), (screen.bottom(), false), (screen.bottom() - MARGIN, false), (screen.center().y, true)];
                    for r in placed.iter().filter(|o| !start.iter().any(|(s, _)| *s == o.item)).map(|o| o.rect).chain(live.hotbar) {
                        x.extend([(r.left(), false), (r.right(), false), (r.left() - 4.0, false), (r.right() + 4.0, false), (r.center().x, true)]);
                        y.extend([(r.top(), false), (r.bottom(), false), (r.top() - 4.0, false), (r.bottom() + 4.0, false), (r.center().y, true)]);
                    }
                    if let Some((d, line)) = snap([min.x, min.x + size.x / 2.0, min.x + size.x], &x) {
                        min.x += d;
                        guides.push([pos2(line, screen.top()), pos2(line, screen.bottom())]);
                    }
                    if let Some((d, line)) = snap([min.y, min.y + size.y / 2.0, min.y + size.y], &y) {
                        min.y += d;
                        guides.push([pos2(screen.left(), line), pos2(screen.right(), line)]);
                    }
                    // El grupo entero se queda dentro sin deshacerse.
                    let min = min.clamp(screen.min, (screen.max - size).max(screen.min));
                    for (item, r) in start.iter() {
                        put(&mut config.modules, buttons, screen, *item, Rect::from_min_size(min + (r.min - whole.min), r.size()));
                    }
                }
            }
            (Some(Drag::Scale { grip, start, whole, by }), at) => {
                // Cuánto se ha alejado el dedo de la esquina opuesta, sobre la diagonal.
                let before = start.first().map_or(1.0, |s| s.2);
                let raw = match (grip, at) {
                    (Some((corner, r, before)), Some(at)) => {
                        let anchor = r.min + r.size() * (Vec2::splat(1.0) - *corner);
                        let diagonal = r.size() * (*corner * 2.0 - Vec2::splat(1.0));
                        // Se empezó a tirar desde un poco fuera de la esquina.
                        let from = self.pressed.map_or(at, |p| p.0);
                        let begin = anchor + diagonal;
                        *before * (begin + (at - from) - anchor).dot(diagonal) / diagonal.length_sq().max(1.0)
                    }
                    _ => before * *by,
                };
                let near = CRISP.into_iter().find(|s| (s - raw).abs() < 0.03);
                resize_all(&mut config.modules, buttons, screen, start, whole, near.unwrap_or((raw * 100.0).round() / 100.0) / before);
            }
            (Some(Drag::Frame { from }), Some(at)) => {
                let r = Rect::from_two_pos(*from, at);
                self.selected = placed.iter().filter(|q| r.area() > 200.0 && r.intersects(q.rect)).map(|q| q.item).collect();
                p.rect(r, 4.0, tint(kit.accent, 0.10), Stroke::new(1.0, tint(kit.accent, 0.8)), StrokeKind::Inside);
            }
            _ => {}
        }

        for g in guides {
            p.line_segment(g, Stroke::new(1.0, tint(kit.accent, 0.8)));
        }
        // Un marco fino en todos, y el cuadradito solo en lo elegido.
        for q in &placed {
            let on = self.selected.contains(&q.item);
            let (size, at) = match q.item {
                Item::Hud(i, part) => {
                    let m = &config.modules[i];
                    let data = if hud::measure(&p, kit, m, part, live, base).is_some() { live } else { &sample };
                    let size = hud::measure(&p, kit, m, part, data, base).unwrap_or(q.rect.size());
                    (size, hud::spot(screen, m, part, size, data, base))
                }
                Item::Button(w) => {
                    let r = buttons.rect(w, [scale * screen.width(), scale * screen.height()], scale);
                    (r.size(), r.min)
                }
            };
            let r = Rect::from_min_size(at, size).expand(EDGE);
            let round = if matches!(q.item, Item::Button(_)) { r.width() * 0.3 } else { 0.0 };
            let lit = kit.ease(ui, Id::unique(("lex-marco", format!("{:?}", q.item))), on, 0.1);
            p.rect_stroke(r, round, Stroke::new(1.0 + 0.5 * lit, mix(Color32::from_white_alpha(56), WHITE, lit)), StrokeKind::Inside);
            let sizing = matches!(self.drag, Some(Drag::Scale { .. }));
            if on && !matches!(self.drag, Some(Drag::Move { moved: true, .. } | Drag::Frame { .. })) {
                let square = Rect::from_center_size(grip_point(screen, Rect::from_min_size(at, size)), Vec2::splat(if sizing { 15.0 } else { 12.0 }));
                p.rect(square, 2.0, if sizing { kit.accent } else { WHITE }, Stroke::new(1.0, Color32::from_black_alpha(200)), StrokeKind::Outside);
            }
            if on && sizing {
                let scale = match q.item {
                    Item::Hud(i, part) => config.modules[i].scale(part),
                    Item::Button(_) => buttons.size,
                };
                tag(&p, screen, r, &format!("{:.0} %", scale * 100.0));
            } else if on && self.menu.is_none() && self.selected.len() == 1 {
                tag(&p, screen, r, name(&config.modules, q.item));
            }
        }

        self.bar(ui, kit, config, buttons, bar, dragging || self.sheet.is_some() || self.adding, placed.len() < 2, &mut actions);
        if self.adding {
            self.add(ui, kit, config, buttons, list, &mut actions);
        }
        self.context(ui, config, buttons, &chosen, &mut actions);
        if let Some((sheet, r)) = self.sheet.as_mut().zip(aside) {
            let p = ui.painter();
            p.add(kit::shadow(36, 0.5).as_shape(r, 16.0));
            p.rect(r, 16.0, SIDE, Stroke::new(1.0, HAIR), StrokeKind::Inside);
            ui.interact(r, ui.scope_id().with("hoja-fondo"), Sense::click_and_drag());
            let mut child = ui.new_child(UiBuilder::new().max_rect(r).id_salt("hoja-editor"));
            let out = sheet.panel(&mut child, kit, config, r);
            if out.changed {
                actions.push(Action::Changed);
            }
            if out.close {
                self.sheet = None;
            }
        }
        actions
    }

    /// Quita de la pantalla todo lo elegido. El botón del menú se queda: sin él no
    /// habría cómo volver a entrar.
    fn hide(&mut self, config: &mut Config, buttons: &Buttons, actions: &mut Vec<Action>) {
        let mut which = modules(&self.selected);
        which.extend(self.selected.iter().filter_map(|i| if let Item::Button(w) = i { config.modules.iter().position(|m| Some(m.id) == w.module()) } else { None }));
        self.remember(&config.modules, buttons, &which);
        for i in which {
            config.modules[i].enabled = false;
        }
        self.selected.clear();
        self.sheet = None;
        actions.push(Action::Changed);
    }

    /// Lo que sale al mantener el dedo: todo lo que no es mover ni cambiar el tamaño.
    fn context(&mut self, ui: &mut Ui, config: &mut Config, buttons: &mut Buttons, picked: &[(Item, Rect)], actions: &mut Vec<Action>) {
        #[derive(Clone, Copy, PartialEq)]
        enum Do {
            Settings,
            Rainbow(bool),
            Order(Order),
            Reset,
            Hide,
        }
        let Some(at) = self.menu else { return };
        let which = modules(&self.selected);
        let several = picked.len() > 1;
        let colored: Vec<usize> = which.iter().copied().filter(|i| config.modules[*i].setting("Modo de color").is_some()).collect();
        let rainbow = colored.first().map(|i| matches!(config.modules[*i].choice("Modo de color"), 1 | 2));
        let mut rows = Vec::new();
        if !which.is_empty() {
            rows.push((sign::GEAR, if several { "Aspecto de todos" } else { "Ajustes" }, Do::Settings));
        }
        rows.extend(rainbow.map(|on| (sign::RAINBOW, if on { "Quitar el RGB" } else { "Poner RGB" }, Do::Rainbow(on))));
        if several {
            rows.extend([
                (sign::LEFT_SIDE, "Alinear a la izquierda", Do::Order(Order::Left)),
                (sign::MIDDLE, "Centrar", Do::Order(Order::Middle)),
                (sign::RIGHT_SIDE, "Alinear a la derecha", Do::Order(Order::Right)),
                (sign::ROWS, "Apilar, uno debajo de otro", Do::Order(Order::Pile)),
            ]);
        }
        rows.push((sign::RESET, "Tamaño y sitio de fábrica", Do::Reset));
        if self.selected.iter().any(|i| *i != Item::Button(What::Menu)) {
            rows.push((sign::HIDE, "Quitar de la pantalla", Do::Hide));
        }
        const ROW: f32 = 44.0;
        let size = vec2(248.0, rows.len() as f32 * ROW + 8.0);
        let mut chosen = None;
        let anchor = Rect::from_min_size(at + vec2(size.x, 6.0), Vec2::ZERO);
        let open = kit::float(ui, Id::unique("lex-menu-elemento"), anchor, size, |ui, r| {
            for (i, (s, name, what)) in rows.into_iter().enumerate() {
                let b = Rect::from_min_size(r.min + vec2(4.0, 4.0 + i as f32 * ROW), vec2(r.width() - 8.0, ROW));
                let response = ui.interact(b, ui.scope_id().with(("opcion", i)), Sense::click());
                let p = ui.painter();
                if response.is_pointer_button_down_on() {
                    p.rect_filled(b, 9.0, Color32::from_white_alpha(20));
                }
                let red = what == Do::Hide;
                mark(p, pos2(b.left() + 20.0, b.center().y), 17.0, s, if red { kit::RED } else { DIM });
                text(p, pos2(b.left() + 40.0, b.center().y), Align2::LEFT_CENTER, name, plain(TEXT), if red { kit::RED } else { WHITE });
                if response.clicked() {
                    chosen = Some(what);
                }
            }
        });
        let screen = ui.max_rect();
        match chosen {
            Some(Do::Settings) => self.sheet = Some(Sheet::group(which)),
            Some(Do::Rainbow(on)) => {
                for i in colored {
                    let m = &mut config.modules[i];
                    m.set("Modo de color", Value::Choice(if on { 0 } else { 2 }));
                    if m.id == "Teclas" {
                        m.set("Todo de color", Value::Bool(!on));
                    }
                }
                actions.push(Action::Changed);
            }
            Some(Do::Order(how)) => {
                self.remember(&config.modules, buttons, &which);
                for (item, r) in arrange(screen, picked, how) {
                    put(&mut config.modules, buttons, screen, item, r);
                }
                actions.push(Action::Changed);
            }
            Some(Do::Reset) => {
                self.remember(&config.modules, buttons, &which);
                for item in self.selected.clone() {
                    match item {
                        Item::Hud(module, part) => {
                            let m = &mut config.modules[module];
                            match part.filter(|i| *i < m.parts.len()) {
                                Some(i) => (m.parts[i], m.sizes[i]) = (None, 1.0),
                                None => m.place = m.home.unwrap_or_default(),
                            }
                            // Con una pieza suelta, las demás no cambian.
                            if m.parts.iter().all(Option::is_none) {
                                m.set("Escala", Value::Float(1.0));
                            }
                        }
                        Item::Button(w) => buttons.send_home(w),
                    }
                }
                actions.push(Action::Changed);
            }
            Some(Do::Hide) => self.hide(config, buttons, actions),
            None => {}
        }
        if !open || chosen.is_some() {
            self.menu = None;
        }
    }

    /// La pastilla del centro: añadir, deshacer y listo. Se aparta al arrastrar.
    #[allow(clippy::too_many_arguments)]
    fn bar(&mut self, ui: &mut Ui, kit: &mut Kit, config: &mut Config, buttons: &mut Buttons, r: Rect, hidden: bool, empty: bool, actions: &mut Vec<Action>) {
        let mut ui = ui.new_child(UiBuilder::new().max_rect(r).id_salt("barra-editor"));
        let away = kit.ease(&ui, ui.scope_id().with("aparte"), hidden, 0.12);
        ui.set_opacity(1.0 - away);
        if away >= 1.0 {
            return;
        }
        let ui = &mut ui;
        let p = ui.painter();
        p.add(kit::shadow(28, 0.45).as_shape(r, 16.0));
        p.rect(r, 16.0, Color32::from_rgba_unmultiplied(BACK.r(), BACK.g(), BACK.b(), 242), Stroke::new(1.0, HAIR), StrokeKind::Inside);
        ui.interact(r, ui.scope_id().with("fondo"), Sense::click_and_drag());
        let y = r.top() + 8.0;
        let done = Rect::from_min_size(pos2(r.right() - 92.0, y), vec2(84.0, 40.0));
        if kit.button(ui, done, "listo", None, "Listo", Look::Main).clicked() {
            actions.push(Action::Done);
        }
        let add = Rect::from_min_size(pos2(r.left() + 8.0, y), vec2(108.0, 40.0));
        if kit.button(ui, add, "añadir", Some(sign::PLUS), "Añadir", Look::Soft).clicked() {
            self.adding = true;
        }
        let back = Rect::from_min_size(pos2(add.right() + 6.0, y), Vec2::splat(40.0));
        if kit.button(ui, back, "deshacer", Some(sign::RESET), "", Look::Ghost).clicked() && self.undo(&mut config.modules, buttons) {
            actions.push(Action::Changed);
        }
        let middle = (back.right() + done.left()) / 2.0;
        let (first, second) = if empty { ("Pulsa «Añadir» para poner algo", "") } else { ("Arrastra para mover", "Tira de la esquina · mantén para más") };
        let down = if second.is_empty() { 0.0 } else { 8.0 };
        text(ui.painter(), pos2(middle, r.center().y - down), Align2::CENTER_CENTER, first, strong(SMALL), WHITE);
        text(ui.painter(), pos2(middle, r.center().y + down), Align2::CENTER_CENTER, second, plain(SMALL), DIM);
    }

    /// Todo lo que se puede poner en la pantalla.
    fn add(&mut self, ui: &mut Ui, kit: &mut Kit, config: &mut Config, buttons: &Buttons, r: Rect, actions: &mut Vec<Action>) {
        let mut ui = ui.new_child(UiBuilder::new().max_rect(r).id_salt("lista-editor"));
        let ui = &mut ui;
        let p = ui.painter();
        p.add(kit::shadow(36, 0.5).as_shape(r, 16.0));
        p.rect(r, 16.0, FLOAT, Stroke::new(1.0, HAIR), StrokeKind::Inside);
        ui.interact(r, ui.scope_id().with("lista"), Sense::click_and_drag());
        text(ui.painter(), r.min + vec2(18.0, 27.0), Align2::LEFT_CENTER, "¿Qué quieres ver mientras juegas?", strong(16.0), WHITE);
        let done = Rect::from_min_size(pos2(r.right() - 92.0, r.top() + 8.0), vec2(84.0, 38.0));
        if kit.button(ui, done, "hecho", None, "Hecho", Look::Main).clicked() {
            self.adding = false;
        }
        // Los del HUD y los que tienen su propio botón.
        let own = |id: &str| !input::by_keys() && What::ALL.iter().any(|w| w.module() == Some(id));
        let fits = |m: &Module| (m.is_hud() || own(m.id)) && !crate::phone::useless(m);
        let all: Vec<usize> = (0..config.modules.len()).filter(|&i| fits(&config.modules[i])).collect();
        let columns = 4;
        let rows = all.len().div_ceil(columns) as f32;
        let (w, h) = ((r.width() - 20.0) / columns as f32, ((r.height() - 54.0 - 10.0) / rows).min(44.0));
        for (n, i) in all.into_iter().enumerate() {
            let at = r.min + vec2(10.0 + (n % columns) as f32 * w, 54.0 + (n / columns) as f32 * h);
            let b = Rect::from_min_size(at, vec2(w, h)).shrink(2.0);
            let id = ui.scope_id().with(("elemento", i));
            let response = ui.interact(b, id, Sense::click());
            let on = config.modules[i].enabled;
            let lit = kit.ease(ui, id.with("puesto"), on, 0.12);
            let hot = if response.is_pointer_button_down_on() { 1.0 } else { 0.0 };
            let p = ui.painter();
            p.rect_filled(b, 10.0, mix(Color32::from_white_alpha((9.0 + 14.0 * hot) as u8), tint(kit.accent, 0.20), lit));
            icon(p, pos2(b.left() + 20.0, b.center().y), 18.0, module_icon_of(config.modules[i].id), mix(FAINT, kit.accent, lit));
            text(&p.with_clip_rect(b), pos2(b.left() + 38.0, b.center().y), Align2::LEFT_CENTER, config.modules[i].label, plain(13.0), mix(DIM, WHITE, lit));
            if response.clicked() {
                self.remember(&config.modules, buttons, &[i]);
                config.modules[i].enabled = !on;
                self.selected = if on || !config.modules[i].is_hud() { Vec::new() } else { vec![Item::Hud(i, None)] };
                actions.push(Action::Changed);
            }
        }
    }
}

/// El icono de un módulo, también de los que solo hay en el celular.
pub fn module_icon_of(id: &str) -> char {
    What::ALL.into_iter().find(|w| w.module() == Some(id)).map_or_else(|| module_icon(id), What::icon)
}

fn name(all: &[Module], item: Item) -> &'static str {
    match item {
        Item::Hud(_, Some(i)) => ["Casco", "Peto", "Pantalón", "Botas", "Mano principal", "Otra mano"][i % 6],
        Item::Hud(m, None) => all[m].label,
        Item::Button(What::Menu) => "Botón de LeX",
        Item::Button(w) => all.iter().find(|m| Some(m.id) == w.module()).map_or("Botón", |m| m.label),
    }
}

/// Etiqueta con el nombre, encima (o debajo) de un elemento.
fn tag(p: &Painter, screen: Rect, r: Rect, name: &str) {
    let g = p.layout_no_wrap(name.into(), strong(SMALL), WHITE);
    let size = g.size() + vec2(16.0, 8.0);
    let mut at = pos2(r.center().x - size.x / 2.0, r.top() - size.y - 8.0);
    if at.y < screen.top() {
        at.y = r.bottom() + 8.0;
    }
    at.x = at.x.clamp(screen.left() + 2.0, (screen.right() - size.x - 2.0).max(screen.left()));
    let b = Rect::from_min_size(at.round(), size);
    p.rect_filled(b, 7.0, Color32::from_rgba_unmultiplied(BACK.r(), BACK.g(), BACK.b(), 235));
    p.galley(b.min + vec2(8.0, 4.0), g, WHITE);
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers, PointerButton, RawInput};

    const SCREEN: Rect = Rect { min: Pos2::ZERO, max: pos2(1000.0, 460.0) };

    #[test]
    fn snapping_prefers_the_nearest_line() {
        let lines = [(100.0, false), (104.0, false), (500.0, true)];
        assert_eq!(snap([97.0, 200.0, 300.0], &lines), Some((3.0, 100.0)));
        assert_eq!(snap([103.0, 200.0, 300.0], &lines), Some((1.0, 104.0)));
        // El centro va con el centro, no con un lado.
        assert_eq!(snap([10.0, 101.0, 200.0], &lines), None);
        assert_eq!(snap([400.0, 497.0, 590.0], &lines), Some((3.0, 500.0)));
    }

    #[test]
    fn a_small_element_can_still_be_moved() {
        // Un texto de 60×16: por dentro se mueve; desde la esquina, hacia fuera, se
        // agranda.
        let r = Rect::from_min_size(pos2(20.0, 20.0), vec2(60.0, 16.0));
        assert!(!on_grip(SCREEN, r, r.center()) && !on_grip(SCREEN, r, r.min + vec2(5.0, 5.0)));
        assert!(on_grip(SCREEN, r, r.max + vec2(10.0, 10.0)) && on_grip(SCREEN, r, r.max));
    }

    struct Bed {
        context: egui::Context,
        kit: Kit,
        config: Config,
        buttons: Buttons,
        editor: Editor,
        time: f64,
    }

    impl Bed {
        fn new() -> Bed {
            let context = egui::Context::default();
            kit::install_fonts(&context, None, None);
            super::super::touch::tune(&context);
            let kit = Kit::new(&context);
            let mut config = Config::default();
            crate::phone::adapt(&mut config, None);
            for m in &mut config.modules {
                m.enabled = matches!(m.id, "FPS" | "Vista");
            }
            let mut buttons = Buttons::load(std::env::temp_dir().join("no-existe-lex-celular.json"));
            buttons.measure(2.3);
            let mut b = Bed { context, kit, config, buttons, editor: Editor::default(), time: 1.0 };
            b.frame(Vec::new());
            b.frame(Vec::new());
            b
        }

        fn frame(&mut self, events: Vec<Event>) {
            self.time += 1.0 / 60.0;
            let raw = RawInput { screen_rect: Some(SCREEN), time: Some(self.time), events, ..Default::default() };
            let data = HudData { time: self.time, ..HudData::sample(self.time) };
            let (kit, config, buttons, editor) = (&mut self.kit, &mut self.config, &mut self.buttons, &mut self.editor);
            let mut out = self.context.run_ui(raw, |ui| _ = editor.show(ui, kit, config, buttons, &data, 0.87, [2300.0, 1058.0], 1.0));
            out.textures_delta.clear();
        }

        fn finger(&mut self, from: Pos2, to: Pos2, still: usize) {
            let button = |pos, pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
            self.frame(vec![Event::PointerMoved(from), button(from, true)]);
            for _ in 0..still {
                self.frame(Vec::new());
            }
            for i in 1..=10 {
                self.frame(vec![Event::PointerMoved(from.lerp(to, i as f32 / 10.0))]);
            }
            self.frame(vec![button(to, false)]);
            self.frame(vec![Event::PointerGone]);
        }

        fn rect(&self) -> Rect {
            let p = self.context.debug_painter();
            let m = self.config.module("FPS");
            let data = HudData::sample(self.time);
            let size = hud::measure(&p, &self.kit, m, None, &data, 0.87).unwrap();
            Rect::from_min_size(hud::spot(SCREEN, m, None, size, &data, 0.87), size)
        }
    }

    #[test]
    fn a_finger_moves_resizes_and_opens_the_rest() {
        let mut b = Bed::new();
        let start = b.rect();
        b.finger(start.center(), start.center() + vec2(200.0, 90.0), 0);
        let moved = b.rect();
        assert!((moved.min - start.min - vec2(200.0, 90.0)).length() < 8.0, "{start:?} {moved:?}");
        // Queda elegido: se tira de su esquina, con el dedo un poco por fuera.
        let corner = moved.max + vec2(9.0, 9.0);
        b.finger(corner, corner + moved.size() * 0.5, 0);
        assert!((b.config.module("FPS").float("Escala") - 1.5).abs() < 0.06, "{}", b.config.module("FPS").float("Escala"));
        // Deshacer lo devuelve, paso a paso.
        assert!(b.editor.undo(&mut b.config.modules, &mut b.buttons) && b.config.module("FPS").float("Escala") == 1.0);
        assert!(b.editor.undo(&mut b.config.modules, &mut b.buttons) && (b.rect().min - start.min).length() < 1.0);
        // Con el dedo quieto salen las demás opciones, y no se mueve nada.
        let c = b.rect().center();
        b.finger(c, c, 40);
        assert!(b.editor.menu.is_some() && b.editor.undo.is_empty());
        assert!(b.editor.back() && b.editor.menu.is_none());
        // Dos toques abren sus ajustes.
        b.finger(c, c, 0);
        b.finger(c, c, 0);
        assert!(b.editor.sheet.is_some());
    }

    #[test]
    fn the_buttons_are_moved_like_everything_else() {
        let mut b = Bed::new();
        let size = [2300.0, 1058.0];
        let start = b.buttons.rect(What::View, size, 2.3).center();
        b.finger(start, start - vec2(300.0, -60.0), 0);
        let end = b.buttons.rect(What::View, size, 2.3).center();
        assert!((end - start - vec2(-300.0, 60.0)).length() < 9.0, "{start:?} {end:?}");
        assert!(b.editor.undo(&mut b.config.modules, &mut b.buttons));
        assert!((b.buttons.rect(What::View, size, 2.3).center() - start).length() < 1.0);
    }
}
