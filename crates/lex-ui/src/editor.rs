//! Colocar el HUD: cada elemento se arrastra directamente sobre el juego.
//!
//! Como en los clientes de Java: cada uno lleva un recuadro fino y, en la esquina
//! que queda hacia el centro, un cuadradito del que se tira para agrandarlo o
//! achicarlo, igual que una imagen. Nada más encima del juego. El clic derecho
//! abre lo demás. Con un recuadro, Ctrl + clic o Ctrl + A se eligen varios y todo
//! vale para todos. Las guías lo alinean con los bordes y lo demás.

use egui::{Align2, Color32, CursorIcon, Id, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, pos2, vec2};
use lex_core::{Config, Module, Value};

use crate::hud::{self, HudData, Placed};
use crate::kit::{self, BACK, DIM, FAINT, FLOAT, HAIR, Kit, Look, SIDE, SMALL, TEXT, WHITE, icon, mark, mix, module_icon, paint_color, plain, sign, strong, text, tint};
use crate::sheet::Sheet;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Done,
    Changed,
}

/// Un elemento o uno de sus trozos sueltos.
type Item = (usize, Option<usize>);

enum Drag {
    /// Lo elegido se mueve a la vez. `alone`: si al final era un clic, queda
    /// elegido solo ese.
    Move { from: Pos2, start: Vec<(Item, Rect)>, moved: bool, alone: Option<Item> },
    /// Se tira de la esquina del primero y todos crecen lo mismo. `whole`: los
    /// módulos con todas sus piezas elegidas y en su sitio de fábrica.
    Scale { corner: Vec2, start: Vec<(Item, Rect, f32)>, whole: Vec<usize> },
    /// Un recuadro para elegir varios. Lo que ya estaba elegido se conserva.
    Frame { from: Pos2, before: Vec<Item> },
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
    /// Menú del clic derecho.
    menu: Option<Pos2>,
    sheet: Option<Sheet>,
    undo: Vec<Vec<Step>>,
    wheel_until: f64,
}

/// Distancia a la que un elemento se pega a una guía.
const SNAP: f32 = 7.0;
/// Aire junto a los bordes de la pantalla.
const MARGIN: f32 = 8.0;
const SCALES: std::ops::RangeInclusive<f32> = 0.5..=3.0;
/// Con estos tamaños la letra del juego cae en píxeles enteros: al tirar de la
/// esquina se queda en ellos si se pasa cerca.
const CRISP: [f32; 6] = [0.5, 1.0, 1.5, 2.0, 2.5, 3.0];
/// Aire entre un elemento y su recuadro, y a qué distancia se coge la esquina.
const EDGE: f32 = 3.0;
const GRIP: f32 = 11.0;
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

fn put(m: &mut Module, part: Option<usize>, place: [f32; 2]) {
    match part.and_then(|i| m.parts.get_mut(i)) {
        Some(p) => *p = Some(place),
        None => m.place = place,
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
    for (m, _) in items {
        if !out.contains(m) {
            out.push(*m);
        }
    }
    out
}

impl Editor {
    /// Empieza con un elemento ya elegido.
    pub fn with(module: Option<usize>) -> Editor {
        Editor { selected: module.map(|m| (m, None)).into_iter().collect(), ..Default::default() }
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

    fn remember(&mut self, all: &[Module], which: &[usize]) {
        self.undo.push(which.iter().map(|&i| (i, &all[i])).map(|(module, m)| Step { module, place: m.place, parts: m.parts.clone(), sizes: m.sizes.clone(), scale: m.float("Escala"), enabled: m.enabled }).collect());
        if self.undo.len() > 60 {
            self.undo.remove(0);
        }
    }

    fn undo(&mut self, modules: &mut [Module]) -> bool {
        let Some(step) = self.undo.pop() else { return false };
        for s in step {
            let m = &mut modules[s.module];
            m.place = s.place;
            m.parts = s.parts;
            m.sizes = s.sizes;
            m.enabled = s.enabled;
            m.set("Escala", Value::Float(s.scale));
        }
        true
    }

    /// Los módulos elegidos con todas sus piezas, y todas en su sitio de fábrica:
    /// esos cambian de tamaño enteros y se recolocan solos junto a la barra.
    fn whole(&self, all: &[Module], placed: &[Placed]) -> Vec<usize> {
        let mut out = modules(&self.selected);
        out.retain(|&i| {
            let mine = placed.iter().filter(|p| p.module == i && p.part.is_some());
            mine.clone().next().is_some() && all[i].parts.iter().all(Option::is_none) && all[i].sizes.iter().all(|s| *s == 1.0) && mine.clone().all(|p| self.selected.contains(&(i, p.part)))
        });
        out
    }

    /// Cambia el tamaño de varios, contado siempre desde como empezaron. Los que
    /// están juntos siguen juntos: crecen como si fueran uno solo.
    fn resize_all(all: &mut [Module], screen: Rect, start: &[(Item, Rect, f32)], whole: &[usize], ratio: f32) {
        // Ninguno pasa de los límites.
        let ratio = start.iter().fold(ratio, |r, (_, _, before)| r.clamp(SCALES.start() / before, (SCALES.end() / before).max(SCALES.start() / before)));
        let mut groups: Vec<(Rect, Vec<usize>)> = Vec::new();
        for (i, ((module, _), rect, before)) in start.iter().enumerate() {
            if whole.contains(module) {
                all[*module].set("Escala", Value::Float(before * ratio));
                continue;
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
            for ((module, part), rect, before) in items.into_iter().map(|i| &start[i]) {
                let m = &mut all[*module];
                m.set_scale(*part, before * ratio);
                put(m, *part, place_of(screen, keep + (rect.min - keep) * ratio, rect.size() * ratio));
            }
        }
    }

    pub fn show(&mut self, ui: &mut Ui, kit: &mut Kit, config: &mut Config, live: &HudData, base: f32, t: f32) -> Vec<Action> {
        let mut actions = Vec::new();
        let screen = ui.max_rect();
        let now = live.time;
        kit.capturing = false;
        kit.accent = paint_color(config.theme.accent);
        kit.animations = config.theme.animations;
        let p = ui.painter().clone();
        p.rect_filled(screen, 0.0, Color32::from_black_alpha((70.0 * t) as u8));

        // Lo que ahora no tiene datos se enseña con unos de muestra.
        let mut sample = HudData::sample(now);
        sample.hotbar = live.hotbar;
        let mut placed: Vec<Placed> = Vec::new();
        for (i, m) in config.modules.iter().enumerate().filter(|(_, m)| m.enabled && m.is_hud()) {
            for part in hud::parts(m) {
                let data = if hud::measure(&p, kit, m, part, live, base).is_some() { live } else { &sample };
                let Some(size) = hud::measure(&p, kit, m, part, data, base) else { continue };
                let at = hud::spot(screen, m, part, size, data, base);
                hud::draw_at(&p, kit, m, part, data, at, base, 1.0);
                placed.push(Placed { module: i, part, rect: Rect::from_min_size(at, size) });
            }
        }
        // Un módulo entero con las piezas sueltas son todas sus piezas.
        self.selected = std::mem::take(&mut self.selected).into_iter().flat_map(|s| {
            let same = placed.iter().filter(|p| (p.module, p.part) == s);
            let whole = placed.iter().filter(move |p| p.module == s.0 && s.1.is_none() && p.part.is_some());
            same.chain(whole).map(|p| (p.module, p.part)).collect::<Vec<_>>()
        }).collect();
        let place = |item: Item| placed.iter().find(|p| (p.module, p.part) == item).map(|p| p.rect);
        let chosen: Vec<(Item, Rect)> = self.selected.iter().filter_map(|s| Some((*s, place(*s)?))).collect();

        let dragging = matches!(self.drag, Some(Drag::Move { moved: true, .. } | Drag::Scale { .. } | Drag::Frame { .. }));
        let bar = bar_rect(screen);
        let list = Rect::from_center_size(pos2(bar.center().x, bar.top() - 12.0 - LIST.y / 2.0), LIST);
        let aside = self.sheet.as_ref().map(|s| sheet_rect(screen, placed.iter().find(|p| p.module == s.module).map(|p| p.rect), &config.modules[s.module]));
        let pointer = ui.input(|i| i.pointer.interact_pos());
        let floating = self.menu.is_some();
        let busy = |at: Pos2| floating || bar.contains(at) || (self.adding && list.contains(at)) || aside.is_some_and(|r| r.contains(at)) || (aside.is_some() && ui.ctx().layer_id_at(at).is_some_and(|l| l.order > egui::Order::Middle));

        // Los más pequeños ganan: así se puede coger uno que está sobre otro.
        let hovered = pointer.filter(|at| !busy(*at)).and_then(|at| placed.iter().filter(|p| p.rect.expand(3.0).contains(at)).min_by(|a, b| a.rect.area().total_cmp(&b.rect.area())).copied());
        // El tirador del tamaño está en la esquina que da hacia el centro.
        let near = |q: &Placed, at: Pos2| corner_point(q.rect.expand(EDGE), handle_corner(screen, q.rect)).distance(at);
        let on_handle = pointer
            .filter(|at| !busy(*at) && self.drag.is_none())
            .and_then(|at| placed.iter().filter(|q| near(q, at) < GRIP).min_by(|a, b| near(a, at).total_cmp(&near(b, at))))
            .copied();

        let (pressed, second, down, more) = ui.input(|i| (i.pointer.primary_pressed(), i.pointer.secondary_pressed(), i.pointer.primary_down(), i.modifiers.ctrl || i.modifiers.shift));
        let twice = ui.input(|i| i.pointer.button_double_clicked(egui::PointerButton::Primary));
        if pressed && let Some(at) = pointer.filter(|at| !busy(*at)) {
            self.adding = false;
            if let Some(q) = on_handle.or(hovered) {
                let item = (q.module, q.part);
                let known = self.selected.contains(&item);
                if more && on_handle.is_none() {
                    // Con Ctrl o Mayús se añade a los elegidos, o se quita.
                    if known {
                        self.selected.retain(|s| *s != item);
                    } else {
                        self.selected.push(item);
                    }
                } else if !known {
                    self.selected = vec![item];
                }
                // El que se ha cogido va delante: es el que manda.
                self.selected.sort_by_key(|s| *s != item);
                self.remember(&config.modules, &modules(&self.selected));
                let start = self.selected.iter().filter_map(|s| Some((*s, place(*s)?)));
                self.drag = if on_handle.is_some() {
                    let start = start.map(|(s, r)| (s, r, config.modules[s.0].scale(s.1))).collect();
                    let whole = self.whole(&config.modules, &placed);
                    Some(Drag::Scale { corner: handle_corner(screen, q.rect), start, whole })
                } else {
                    Some(Drag::Move { from: at, start: start.collect(), moved: false, alone: (known && !more).then_some(item) })
                };
                if self.sheet.as_ref().is_some_and(|s| s.module != q.module || self.selected.len() > 1) {
                    self.sheet = Some(Sheet::group(modules(&self.selected)));
                }
            } else {
                if !more {
                    self.selected.clear();
                }
                self.sheet = None;
                self.drag = Some(Drag::Frame { from: at, before: self.selected.clone() });
            }
        }
        if second && let Some((at, q)) = pointer.zip(hovered) {
            if !self.selected.contains(&(q.module, q.part)) {
                self.selected = vec![(q.module, q.part)];
            }
            self.menu = Some(at);
        }
        if twice && let Some(q) = hovered {
            self.selected = vec![(q.module, q.part)];
            self.sheet = Some(Sheet::new(q.module));
        }
        if !down && let Some(drag) = self.drag.take() {
            if let Drag::Move { moved: false, alone: Some(item), .. } = drag {
                self.selected = vec![item];
            }
            if !matches!(drag, Drag::Frame { .. }) {
                // Un clic sin mover nada no cuenta como cambio.
                let same = self.undo.last().is_some_and(|s| {
                    s.iter().all(|s| {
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
        let free = ui.input(|i| i.modifiers.alt);
        match (&mut self.drag, pointer) {
            (Some(Drag::Move { from, start, moved, .. }), Some(at)) => {
                *moved |= at.distance(*from) > 3.0;
                if *moved {
                    let whole = start.iter().fold(Rect::NOTHING, |a, (_, r)| a.union(*r));
                    let size = whole.size();
                    let mut min = whole.min + (at - *from);
                    if !free {
                        let mut x = vec![(screen.left(), false), (screen.left() + MARGIN, false), (screen.right(), false), (screen.right() - MARGIN, false), (screen.center().x, true)];
                        let mut y = vec![(screen.top(), false), (screen.top() + MARGIN, false), (screen.bottom(), false), (screen.bottom() - MARGIN, false), (screen.center().y, true)];
                        let bars = live.hotbar.into_iter();
                        for r in placed.iter().filter(|o| !start.iter().any(|(s, _)| *s == (o.module, o.part))).map(|o| o.rect).chain(bars) {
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
                    }
                    // El grupo entero se queda dentro sin deshacerse.
                    let min = min.clamp(screen.min, (screen.max - size).max(screen.min));
                    for ((module, part), r) in start.iter() {
                        put(&mut config.modules[*module], *part, place_of(screen, min + (r.min - whole.min), r.size()));
                    }
                }
                ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            }
            (Some(Drag::Scale { corner, start, whole }), Some(at)) => {
                // Cuánto se ha alejado el ratón de la esquina opuesta, sobre la diagonal.
                if let Some((_, r, before)) = start.first() {
                    let anchor = r.min + r.size() * (Vec2::splat(1.0) - *corner);
                    let diagonal = r.size() * (*corner * 2.0 - Vec2::splat(1.0));
                    let raw = before * (at - anchor).dot(diagonal) / diagonal.length_sq().max(1.0);
                    let near = CRISP.into_iter().find(|s| !free && (s - raw).abs() < 0.03);
                    Self::resize_all(&mut config.modules, screen, start, whole, near.unwrap_or((raw * 100.0).round() / 100.0) / before);
                }
                ui.ctx().set_cursor_icon(diagonal_cursor(*corner));
            }
            (Some(Drag::Frame { from, before }), Some(at)) => {
                let r = Rect::from_two_pos(*from, at);
                self.selected = before.clone();
                self.selected.extend(placed.iter().filter(|q| r.area() > 16.0 && r.intersects(q.rect)).map(|q| (q.module, q.part)).filter(|s| !before.contains(s)));
                p.rect(r, 4.0, tint(kit.accent, 0.10), Stroke::new(1.0, tint(kit.accent, 0.8)), StrokeKind::Inside);
            }
            _ => {
                if let Some(q) = on_handle {
                    ui.ctx().set_cursor_icon(diagonal_cursor(handle_corner(screen, q.rect)));
                } else if hovered.is_some() {
                    ui.ctx().set_cursor_icon(CursorIcon::Grab);
                }
            }
        }

        // La rueda cambia el tamaño de lo que hay debajo, y de los elegidos con él.
        let wheel = ui.input(|i| i.events.iter().filter_map(|e| if let egui::Event::MouseWheel { delta, .. } = e { Some(delta.y.signum()) } else { None }).sum::<f32>());
        if wheel != 0.0
            && let Some(q) = hovered.filter(|_| !dragging)
        {
            if !self.selected.contains(&(q.module, q.part)) {
                self.selected = vec![(q.module, q.part)];
            }
            if now > self.wheel_until {
                self.remember(&config.modules, &modules(&self.selected));
            }
            self.wheel_until = now + 0.7;
            // El de debajo del ratón va de 5 en 5 % y los demás crecen lo mismo.
            self.selected.sort_by_key(|s| *s != (q.module, q.part));
            let start = self.scales(config, place);
            if let Some((.., before)) = start.first() {
                let whole = self.whole(&config.modules, &placed);
                let next = ((before + wheel * 0.05) * 20.0).round() / 20.0;
                Self::resize_all(&mut config.modules, screen, &start, &whole, next / before);
            }
            actions.push(Action::Changed);
        }

        // Flechas, suprimir, elegir todo y deshacer.
        let (dx, dy, delete, undo, all) = ui.input(|i| {
            let n = |k| i.num_presses(k) as f32;
            let step = if i.modifiers.shift { 10.0 } else { 1.0 };
            let x = n(egui::Key::ArrowRight) - n(egui::Key::ArrowLeft);
            let y = n(egui::Key::ArrowDown) - n(egui::Key::ArrowUp);
            (x * step, y * step, i.key_pressed(egui::Key::Delete), i.modifiers.ctrl && i.key_pressed(egui::Key::Z), i.modifiers.ctrl && i.key_pressed(egui::Key::A))
        });
        if self.sheet.is_none() && !chosen.is_empty() {
            if dx != 0.0 || dy != 0.0 {
                self.remember(&config.modules, &modules(&self.selected));
                for ((module, part), r) in &chosen {
                    put(&mut config.modules[*module], *part, place_of(screen, r.min + vec2(dx, dy), r.size()));
                }
                actions.push(Action::Changed);
            }
            if delete {
                self.hide(config, &mut actions);
            }
        }
        if all && self.sheet.is_none() {
            self.selected = placed.iter().map(|q| (q.module, q.part)).collect();
        }
        if undo && self.undo(&mut config.modules) {
            actions.push(Action::Changed);
        }

        for g in guides {
            p.line_segment(g, Stroke::new(1.0, tint(kit.accent, 0.8)));
        }
        // Un marco fino solo en lo que se toca; en los demás, apenas una sombra.
        for q in &placed {
            let item = (q.module, q.part);
            let on = self.selected.contains(&item);
            let over = hovered.is_some_and(|h| (h.module, h.part) == item) && self.drag.is_none();
            let id = Id::unique(("lex-marco", q.module, q.part));
            let lit = kit.ease(ui, id, on || over, 0.1);
            // El marco sigue al elemento aunque se acabe de mover.
            let m = &config.modules[q.module];
            let data = if hud::measure(&p, kit, m, q.part, live, base).is_some() { live } else { &sample };
            let size = hud::measure(&p, kit, m, q.part, data, base).unwrap_or(q.rect.size());
            let r = Rect::from_min_size(hud::spot(screen, m, q.part, size, data, base), size).expand(EDGE);
            let line = if on { WHITE } else { mix(Color32::from_white_alpha(46), Color32::from_white_alpha(190), lit) };
            p.rect_stroke(r, 0.0, Stroke::new(1.0, line), StrokeKind::Inside);
            if (on || over) && !matches!(self.drag, Some(Drag::Move { moved: true, .. } | Drag::Frame { .. })) {
                let held = on_handle.is_some_and(|h| (h.module, h.part) == item) || matches!(self.drag, Some(Drag::Scale { .. }));
                let side = if held { 10.0 } else { 8.0 };
                let square = Rect::from_center_size(corner_point(r, handle_corner(screen, q.rect)), Vec2::splat(side));
                p.rect(square, 0.0, if held { kit.accent } else { WHITE }, Stroke::new(1.0, Color32::from_black_alpha(200)), StrokeKind::Outside);
            }
            let sizing = on && (matches!(self.drag, Some(Drag::Scale { .. })) || now < self.wheel_until);
            if sizing {
                tag(&p, screen, r, &format!("{:.0} %", m.scale(q.part) * 100.0));
            } else if over && !on && self.menu.is_none() {
                let piece = q.part.map(|i| ["Casco", "Peto", "Pantalón", "Botas", "Mano principal", "Otra mano"][i % 6]);
                tag(&p, screen, r, piece.unwrap_or(m.label));
            }
        }

        self.bar(ui, kit, config, bar, list, dragging, placed.is_empty(), &mut actions);
        self.context(ui, config, &chosen, &mut actions);
        if let Some((sheet, r)) = self.sheet.as_mut().zip(aside) {
            let p = ui.painter();
            p.add(kit::shadow(36, 0.5).as_shape(r, 14.0));
            p.rect(r, 14.0, SIDE, Stroke::new(1.0, HAIR), StrokeKind::Inside);
            ui.interact(r, ui.scope_id().with("hoja-fondo"), Sense::click_and_drag());
            let out = sheet.show(ui, kit, config, now, r, false);
            if out.changed {
                actions.push(Action::Changed);
            }
            if out.close {
                self.sheet = None;
            }
        }
        kit.show_tip(ui.ctx());
        actions
    }

    /// Los elegidos con su sitio y su tamaño de ahora.
    fn scales(&self, config: &Config, place: impl Fn(Item) -> Option<Rect>) -> Vec<(Item, Rect, f32)> {
        self.selected.iter().filter_map(|s| Some((*s, place(*s)?, config.modules[s.0].scale(s.1)))).collect()
    }

    /// Quita de la pantalla todo lo elegido.
    fn hide(&mut self, config: &mut Config, actions: &mut Vec<Action>) {
        let which = modules(&self.selected);
        self.remember(&config.modules, &which);
        for i in which {
            config.modules[i].enabled = false;
        }
        self.selected.clear();
        self.sheet = None;
        actions.push(Action::Changed);
    }

    /// El menú del clic derecho: todo lo que no es mover ni cambiar el tamaño.
    fn context(&mut self, ui: &mut Ui, config: &mut Config, picked: &[(Item, Rect)], actions: &mut Vec<Action>) {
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
        let mut rows = vec![(sign::GEAR, if several { "Aspecto de todos" } else { "Ajustes" }, Do::Settings)];
        rows.extend(rainbow.map(|on| (sign::RAINBOW, if on { "Quitar el RGB" } else { "Poner RGB" }, Do::Rainbow(on))));
        if several {
            rows.extend([
                (sign::LEFT_SIDE, "Alinear a la izquierda", Do::Order(Order::Left)),
                (sign::MIDDLE, "Centrar", Do::Order(Order::Middle)),
                (sign::RIGHT_SIDE, "Alinear a la derecha", Do::Order(Order::Right)),
                (sign::ROWS, "Apilar, uno debajo de otro", Do::Order(Order::Pile)),
            ]);
        }
        rows.extend([(sign::RESET, "Tamaño y sitio de fábrica", Do::Reset), (sign::HIDE, "Quitar de la pantalla", Do::Hide)]);
        let size = vec2(222.0, rows.len() as f32 * 34.0 + 8.0);
        let mut chosen = None;
        let anchor = Rect::from_min_size(at + vec2(size.x, -6.0), Vec2::ZERO);
        let open = kit::float(ui, Id::unique("lex-menu-elemento"), anchor, size, |ui, r| {
            for (i, (s, name, what)) in rows.into_iter().enumerate() {
                let b = Rect::from_min_size(r.min + vec2(4.0, 4.0 + i as f32 * 34.0), vec2(r.width() - 8.0, 34.0));
                let response = ui.interact(b, ui.scope_id().with(("opcion", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                let p = ui.painter();
                if response.hovered() {
                    p.rect_filled(b, 8.0, Color32::from_white_alpha(18));
                }
                let red = what == Do::Hide;
                mark(p, pos2(b.left() + 18.0, b.center().y), 15.0, s, if red { kit::RED } else { DIM });
                text(p, pos2(b.left() + 36.0, b.center().y), Align2::LEFT_CENTER, name, plain(TEXT), if red { kit::RED } else { WHITE });
                if response.clicked() {
                    chosen = Some(what);
                }
            }
        });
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
                self.remember(&config.modules, &which);
                for ((module, part), r) in arrange(ui.max_rect(), picked, how) {
                    put(&mut config.modules[module], part, place_of(ui.max_rect(), r.min, r.size()));
                }
                actions.push(Action::Changed);
            }
            Some(Do::Reset) => {
                self.remember(&config.modules, &which);
                for (module, part) in self.selected.clone() {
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
                actions.push(Action::Changed);
            }
            Some(Do::Hide) => self.hide(config, actions),
            None => {}
        }
        if !open || chosen.is_some() {
            self.menu = None;
        }
    }

    /// La pastilla del centro: añadir, deshacer y listo. Se aparta al arrastrar.
    #[allow(clippy::too_many_arguments)]
    fn bar(&mut self, ui: &mut Ui, kit: &mut Kit, config: &mut Config, r: Rect, list: Rect, dragging: bool, empty: bool, actions: &mut Vec<Action>) {
        let mut ui = ui.new_child(UiBuilder::new().max_rect(r).id_salt("barra-editor"));
        let away = kit.ease(&ui, ui.scope_id().with("aparte"), dragging, 0.12);
        ui.set_opacity(1.0 - away);
        if away >= 1.0 {
            return;
        }
        let ui = &mut ui;
        let p = ui.painter();
        p.add(kit::shadow(28, 0.45).as_shape(r, 14.0));
        p.rect(r, 14.0, Color32::from_rgba_unmultiplied(BACK.r(), BACK.g(), BACK.b(), 242), Stroke::new(1.0, HAIR), StrokeKind::Inside);
        ui.interact(r, ui.scope_id().with("fondo"), Sense::click_and_drag());
        let y = r.top() + 8.0;
        let done = Rect::from_min_size(pos2(r.right() - 88.0, y), vec2(80.0, 34.0));
        if kit.button(ui, done, "listo", None, "Listo", Look::Main).clicked() {
            actions.push(Action::Done);
        }
        let add = Rect::from_min_size(pos2(r.left() + 8.0, y), vec2(98.0, 34.0));
        if kit.button(ui, add, "añadir", Some(sign::PLUS), "Añadir", if self.adding { Look::On } else { Look::Soft }).clicked() {
            self.adding = !self.adding;
        }
        let back = Rect::from_min_size(pos2(add.right() + 4.0, y), Vec2::splat(34.0));
        let undo = kit.button(ui, back, "deshacer", Some(sign::RESET), "", Look::Ghost);
        if undo.hovered() {
            kit.tip(back, "Deshacer (Ctrl + Z)");
        }
        if undo.clicked() && self.undo(&mut config.modules) {
            actions.push(Action::Changed);
        }
        let hint = if empty { "Pulsa «Añadir» para poner algo" } else { "Arrastra para mover · tira de la esquina · clic derecho para más" };
        text(ui.painter(), pos2((back.right() + done.left()) / 2.0, r.center().y), Align2::CENTER_CENTER, hint, plain(SMALL), DIM);
        if !self.adding {
            return;
        }
        let p = ui.painter();
        p.add(kit::shadow(28, 0.45).as_shape(list, 14.0));
        p.rect(list, 14.0, FLOAT, Stroke::new(1.0, HAIR), StrokeKind::Inside);
        ui.interact(list, ui.scope_id().with("lista"), Sense::click_and_drag());
        let hud: Vec<usize> = (0..config.modules.len()).filter(|&i| config.modules[i].is_hud()).collect();
        let columns = 3;
        let w = (list.width() - 16.0) / columns as f32;
        for (n, i) in hud.into_iter().enumerate() {
            let at = list.min + vec2(8.0 + (n % columns) as f32 * w, 8.0 + (n / columns) as f32 * 38.0);
            let b = Rect::from_min_size(at, vec2(w, 38.0)).shrink(1.0);
            let id = ui.scope_id().with(("elemento", i));
            let response = ui.interact(b, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let hot = kit.hover(ui, id, response.hovered());
            let on = config.modules[i].enabled;
            let lit = kit.ease(ui, id.with("puesto"), on, 0.12);
            let p = ui.painter();
            p.rect_filled(b, 9.0, mix(Color32::from_white_alpha((16.0 * hot) as u8), tint(kit.accent, 0.16 + 0.06 * hot), lit));
            icon(p, pos2(b.left() + 19.0, b.center().y), 17.0, module_icon(config.modules[i].id), mix(FAINT, kit.accent, lit));
            text(p, pos2(b.left() + 36.0, b.center().y), Align2::LEFT_CENTER, config.modules[i].label, plain(TEXT), mix(DIM, WHITE, lit.max(hot)));
            if response.clicked() {
                self.remember(&config.modules, &[i]);
                config.modules[i].enabled = !on;
                self.selected = if on { Vec::new() } else { vec![(i, None)] };
                actions.push(Action::Changed);
            }
        }
    }
}

const LIST: Vec2 = vec2(560.0, 8.0 * 38.0 + 16.0);

fn bar_rect(screen: Rect) -> Rect {
    let size = vec2(610.0, 50.0);
    Rect::from_min_size((screen.center() - size / 2.0).round(), size)
}

/// La hoja va al lado contrario del elemento, para no taparlo.
fn sheet_rect(screen: Rect, target: Option<Rect>, m: &Module) -> Rect {
    let size = vec2(crate::sheet::width(m), 600.0f32.min(screen.height() - 40.0));
    let left = target.is_some_and(|r| r.center().x > screen.center().x);
    let x = if left { screen.left() + 24.0 } else { screen.right() - size.x - 24.0 };
    Rect::from_min_size(pos2(x, screen.center().y - size.y / 2.0).round(), size)
}

/// La esquina que mira al centro de la pantalla (0–1 en cada eje).
fn handle_corner(screen: Rect, r: Rect) -> Vec2 {
    let c = r.center();
    vec2(if c.x > screen.center().x + 1.0 { 0.0 } else { 1.0 }, if c.y > screen.center().y + 1.0 { 0.0 } else { 1.0 })
}

fn corner_point(r: Rect, c: Vec2) -> Pos2 {
    r.min + r.size() * c
}

fn diagonal_cursor(c: Vec2) -> CursorIcon {
    if c.x == c.y { CursorIcon::ResizeNwSe } else { CursorIcon::ResizeNeSw }
}

/// Etiqueta con el nombre, encima (o debajo) de un elemento.
fn tag(p: &Painter, screen: Rect, r: Rect, name: &str) {
    let g = p.layout_no_wrap(name.into(), strong(SMALL), WHITE);
    let size = g.size() + vec2(16.0, 8.0);
    let mut at = pos2(r.center().x - size.x / 2.0, r.top() - size.y - 6.0);
    if at.y < screen.top() {
        at.y = r.bottom() + 6.0;
    }
    at.x = at.x.clamp(screen.left() + 2.0, (screen.right() - size.x - 2.0).max(screen.left()));
    let b = Rect::from_min_size(at.round(), size);
    p.rect_filled(b, 7.0, Color32::from_rgba_unmultiplied(BACK.r(), BACK.g(), BACK.b(), 235));
    p.galley(b.min + vec2(8.0, 4.0), g, WHITE);
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Rect = Rect { min: Pos2::ZERO, max: pos2(1920.0, 1080.0) };

    #[test]
    fn snapping_prefers_the_nearest_line() {
        let lines = [(100.0, false), (104.0, false), (500.0, true)];
        assert_eq!(snap([97.0, 200.0, 300.0], &lines), Some((3.0, 100.0)));
        assert_eq!(snap([103.0, 200.0, 300.0], &lines), Some((1.0, 104.0)));
        // El centro va con el centro, no con un lado.
        assert_eq!(snap([10.0, 101.0, 200.0], &lines), None);
        assert_eq!(snap([400.0, 497.0, 590.0], &lines), Some((3.0, 500.0)));
        assert_eq!(snap([150.0, 160.0, 170.0], &lines), None);
    }

    #[test]
    fn a_place_survives_the_round_trip() {
        let size = vec2(130.0, 30.0);
        for at in [pos2(8.0, 8.0), pos2(1782.0, 1042.0), pos2(895.0, 525.0), pos2(0.0, 1050.0)] {
            assert_eq!(hud::corner(SCREEN, place_of(SCREEN, at, size), size), at);
        }
    }

    fn sized(m: &Module, part: Option<usize>, size: Vec2) -> Rect {
        let place = part.and_then(|i| m.parts[i]).unwrap_or(m.place);
        Rect::from_min_size(hud::corner(SCREEN, place, size), size)
    }

    #[test]
    fn resizing_keeps_the_far_corner_still() {
        let mut config = Config::default();
        let i = config.modules.iter().position(|m| m.id == "FPS").unwrap();
        let size = vec2(100.0, 30.0);
        config.modules[i].place = [1.0, 0.9];
        let rect = sized(&config.modules[i], None, size);
        let start = [((i, None), rect, 1.0)];
        Editor::resize_all(&mut config.modules, SCREEN, &start, &[], 2.0);
        let m = &config.modules[i];
        assert_eq!(m.float("Escala"), 2.0);
        // Abajo a la derecha se tira de la esquina de arriba a la izquierda.
        assert_eq!(sized(m, None, size * 2.0).max, rect.max);
        // Nunca pasa de los límites del ajuste.
        Editor::resize_all(&mut config.modules, SCREEN, &start, &[], 9.0);
        assert_eq!(config.modules[i].float("Escala"), 3.0);
    }

    #[test]
    fn a_loose_piece_moves_and_grows_alone() {
        let mut config = Config::default();
        let i = config.modules.iter().position(|m| m.id == "Armadura").unwrap();
        put(&mut config.modules[i], Some(1), [0.2, 0.9]);
        assert_eq!(config.modules[i].parts, [None, Some([0.2, 0.9]), None, None, None, None]);
        let r = Rect::from_min_size(pos2(400.0, 900.0), vec2(44.0, 44.0));
        Editor::resize_all(&mut config.modules, SCREEN, &[((i, Some(0)), r, 1.0)], &[], 1.5);
        let m = &config.modules[i];
        assert_eq!([Some(0), Some(1), Some(2)].map(|p| m.scale(p)), [1.5, 1.0, 1.0]);
        assert_eq!(sized(m, Some(0), r.size() * 1.5).left_bottom(), r.left_bottom());
        assert!(m.parts[2].is_none());
    }

    #[test]
    fn all_the_pieces_in_their_place_grow_as_one() {
        let mut config = Config::default();
        let i = config.modules.iter().position(|m| m.id == "Armadura").unwrap();
        let placed: Vec<Placed> = (0..6).map(|p| Placed { module: i, part: Some(p), rect: Rect::from_min_size(pos2(500.0 + p as f32 * 40.0, 1000.0), vec2(34.0, 44.0)) }).collect();
        let mut e = Editor { selected: placed.iter().map(|p| (p.module, p.part)).collect(), ..Default::default() };
        assert_eq!(e.whole(&config.modules, &placed), [i]);
        let start: Vec<_> = placed.iter().map(|p| ((p.module, p.part), p.rect, 1.0)).collect();
        Editor::resize_all(&mut config.modules, SCREEN, &start, &[i], 1.2);
        assert_eq!(config.modules[i].float("Escala"), 1.2);
        assert!(config.modules[i].parts.iter().all(Option::is_none));
        // Con una sin elegir, o ya movida, cada una va por su cuenta.
        e.selected.pop();
        assert!(e.whole(&config.modules, &placed).is_empty());
    }

    #[test]
    fn several_elements_line_up() {
        let r = |x: f32, y: f32, w: f32| Rect::from_min_size(pos2(x, y), vec2(w, 30.0));
        let all = [((0, None), r(1700.0, 300.0, 100.0)), ((1, None), r(1720.0, 100.0, 60.0)), ((2, Some(1)), r(1650.0, 200.0, 80.0))];
        // Apilados: en el orden en que estaban, juntos y pegados a su lado.
        let pile = arrange(SCREEN, &all, Order::Pile);
        assert_eq!(pile.iter().map(|(i, r)| (i.0, r.min)).collect::<Vec<_>>(), [(1, pos2(1740.0, 100.0)), (2, pos2(1720.0, 134.0)), (0, pos2(1700.0, 168.0))]);
        assert!(arrange(SCREEN, &all, Order::Left).iter().all(|(_, r)| r.left() == 1650.0));
        assert!(arrange(SCREEN, &all, Order::Right).iter().all(|(_, r)| r.right() == 1800.0));
        assert!(arrange(SCREEN, &all, Order::Middle).iter().all(|(_, r)| r.center().x == 1725.0));
        // Cerca del borde de abajo no se salen.
        let low = [((0, None), r(10.0, 1040.0, 50.0)), ((1, None), r(10.0, 1045.0, 50.0))];
        assert!(arrange(SCREEN, &low, Order::Pile).iter().all(|(_, r)| r.bottom() <= SCREEN.bottom()));
        assert_eq!(modules(&[(3, Some(0)), (3, Some(1)), (5, None)]), [3, 5]);
    }

    #[test]
    fn several_grow_together() {
        let mut config = Config::default();
        let r = |x: f32, y: f32, w: f32| Rect::from_min_size(pos2(x, y), vec2(w, 30.0));
        // Dos juntos arriba a la izquierda y otro lejos, a la derecha.
        let start = [((0, None), r(8.0, 8.0, 100.0), 1.0), ((1, None), r(1800.0, 500.0, 80.0), 2.0), ((2, None), r(8.0, 42.0, 60.0), 1.0)];
        for ratio in [1.3, 0.7, 1.25] {
            Editor::resize_all(&mut config.modules, SCREEN, &start, &[], ratio);
        }
        // Siempre desde el principio: ir y volver no acumula nada.
        assert_eq!([0, 1, 2].map(|i: usize| config.modules[i].float("Escala")), [1.25, 2.5, 1.25]);
        let at = |i: usize, w: f32| sized(&config.modules[i], None, vec2(w, 30.0) * 1.25);
        assert_eq!(at(1, 80.0).right(), 1880.0);
        // Los que estaban juntos guardan la distancia, que crece con ellos.
        assert_eq!(at(0, 100.0).min, pos2(8.0, 8.0));
        assert!((at(2, 60.0).top() - at(0, 100.0).bottom() - 5.0).abs() <= 1.0);
        // Si uno llega al límite, se paran todos.
        Editor::resize_all(&mut config.modules, SCREEN, &start, &[], 2.0);
        assert_eq!([0, 1].map(|i: usize| config.modules[i].float("Escala")), [1.5, 3.0]);
    }

    #[test]
    fn undo_returns_to_the_previous_state() {
        let mut config = Config::default();
        let mut e = Editor::default();
        let before = config.modules[0].place;
        e.remember(&config.modules, &[0]);
        config.modules[0].place = [0.3, 0.3];
        config.modules[0].enabled = false;
        assert!(e.undo(&mut config.modules));
        assert_eq!(config.modules[0].place, before);
        assert!(config.modules[0].enabled && !e.undo(&mut config.modules));
    }
}
