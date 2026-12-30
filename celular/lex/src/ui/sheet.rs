//! Los ajustes de un módulo. En el menú ocupan la página entera: a un lado cómo queda
//! y al otro los ajustes. Al colocar el HUD van en un panel estrecho.

use egui::{Align2, Color32, Id, Rect, ScrollArea, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, pos2, vec2};
use lex_core::{Config, Kind, Module, Setting, Value, catalog};
use lex_ui::hud::{self, HudData};
use lex_ui::kit::{self, BACK, CARD, CARD_HI, DIM, FAINT, GREEN, HAIR, Kit, Look, SMALL, TEXT, WHITE, mark, mix, plain, sign, strong, text, tint};
use lex_ui::picker::{Picker, swatch};
use lex_ui::sheet::{aim, copy_style, grid_of};

use super::editor::module_icon_of;
use super::touch::{Slides, moves};
use crate::app::buttons::What;
use crate::{input, phone};

/// Lo que ha pasado durante un fotograma.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Outcome {
    pub changed: bool,
    pub close: bool,
    /// Quiere colocar este elemento en la pantalla.
    pub place: bool,
}

pub struct Sheet {
    pub module: usize,
    /// Los demás, si se cambia el aspecto de varios a la vez.
    others: Vec<usize>,
    more: bool,
    /// El ajuste que espera que se pulse una tecla.
    waiting: Option<&'static str>,
    picking: Option<(&'static str, Picker)>,
    slides: Slides,
    mirror: bool,
    painting: Option<bool>,
    /// «Copiado», «Ese código no vale»…, y hasta cuándo se enseña.
    note: (&'static str, f64),
    board: Board,
}

/// El tablero de sonidos: de cuál de los ajustes se elige, el último que se ha oído y
/// cuándo, y el volumen con el que se oyó.
#[derive(Default)]
struct Board {
    which: usize,
    heard: Option<(usize, f64)>,
    volume: Option<f32>,
}

/// Un ajuste que es elegir un sonido.
fn is_sound(s: &Setting) -> bool {
    matches!(s.kind, Kind::Choice(all) if all == catalog::HIT_SOUNDS)
}

/// La tecla que enciende y apaga el módulo entero: no es un ajuste suyo.
const KEYBIND: &str = "\0tecla";
pub const CROSSHAIR: &str = "Crosshair";
const NAMETAG: &str = "Nombre en F5";
/// Una flecha hacia atrás.
pub const LEFT: char = '\u{E138}';
/// Alto de la cabecera.
pub const HEAD: f32 = 58.0;
const PAD: f32 = 16.0;
/// Lo que mide una fila sin explicación.
const ROW: f32 = 50.0;
const BAR: f32 = 34.0;

fn number(v: f32, step: f32, unit: &str, max: f32) -> String {
    if unit == "×" && max <= 3.0 {
        return format!("{:.0} %", v * 100.0);
    }
    let n = if step >= 1.0 { 0 } else if step >= 0.1 { 1 } else { 2 };
    let mut s = format!("{v:.n$}");
    if s.contains('.') {
        s = s.trim_end_matches('0').trim_end_matches('.').replace('.', ",");
    }
    let gap = if matches!(unit, "" | "×" | "°") { "" } else { " " };
    format!("{s}{gap}{unit}")
}

/// Un recuadro para varias filas, con una línea fina entre ellas.
pub fn panel(ui: &mut Ui, w: f32, heights: &[f32]) -> Rect {
    let h: f32 = heights.iter().sum();
    let (_, at) = ui.allocate_space(vec2(w, h + 12.0));
    let r = Rect::from_min_size(at.min, vec2(w, h));
    let p = ui.painter();
    p.rect_filled(r, 14.0, CARD);
    let mut y = r.top();
    for h in &heights[..heights.len().saturating_sub(1)] {
        y += h;
        p.hline(r.left() + 14.0..=r.right() - 14.0, y, Stroke::new(1.0, HAIR));
    }
    r
}

pub fn title(ui: &mut Ui, name: &str, w: f32) {
    let (_, r) = ui.allocate_space(vec2(w, 28.0));
    text(ui.painter(), pos2(r.left() + 3.0, r.bottom() - 7.0), Align2::LEFT_BOTTOM, name, strong(SMALL), FAINT);
}

/// Un trozo del juego con las esquinas redondas.
fn scenery(ui: &Ui, kit: &Kit, r: Rect, focus: Vec2) {
    kit.backdrop(ui.painter(), r, focus);
    kit::soften(ui.painter(), r, 14.0, BACK);
    ui.painter().rect_stroke(r, 14.0, Stroke::new(1.0, HAIR), StrokeKind::Inside);
}

/// Cómo queda un elemento sobre el juego, con datos de muestra. `base`: a su tamaño
/// de verdad en esta pantalla, si cabe.
fn show_off(ui: &Ui, kit: &Kit, m: &Module, time: f64, r: Rect, base: f32) {
    if m.id == NAMETAG {
        scenery(ui, kit, r, vec2(0.5, 0.42));
        hud::nametag(&ui.painter().with_clip_rect(r), kit, r.center(), &kit.name, m, 2.0);
        return;
    }
    let mut sample = HudData::sample(time);
    let pieces = hud::parts(m);
    if pieces.len() > 1 {
        // Las piezas, donde quedan alrededor de una barra de objetos.
        scenery(ui, kit, r, vec2(0.5, 0.72));
        let p = &ui.painter().with_clip_rect(r);
        let ppp = p.pixels_per_point();
        // Lo que asoman por cada lado de la barra las que nadie ha movido.
        let mut beside = |base: f32| -> [f32; 2] {
            let bar = Rect::from_min_size(r.center(), vec2(364.0, 44.0) * base);
            let far = Rect::from_center_size(r.center(), Vec2::splat(9000.0));
            sample.hotbar = Some(bar);
            let home = pieces.iter().filter(|part| part.is_none_or(|i| m.parts.get(i).copied().flatten().is_none()));
            home.filter_map(|part| {
                let size = hud::measure(p, kit, m, *part, &sample, base)?;
                let x = hud::spot(far, m, *part, size, &sample, base).x;
                Some([bar.left() - x, x + size.x - bar.right()])
            })
            .fold([0.0; 2], |a, b| [a[0].max(b[0]), a[1].max(b[1])])
        };
        // Tienen que caber todas: antes una barra con menos cuadros que piezas
        // diminutas.
        let mut px = (base * 0.75 * ppp).round().max(1.0);
        let (base, [left, right], slots) = loop {
            let base = px / ppp;
            let [left, right] = beside(base);
            let slots = ((r.width() - 16.0 - left - right) / base - 4.0) / 40.0;
            if slots >= 3.0 || px <= 1.0 {
                break (base, [left, right], slots.floor().clamp(3.0, 9.0));
            }
            px -= 1.0;
        };
        let size = vec2(slots * 40.0 + 4.0, 44.0) * base;
        let bar = Rect::from_min_size(pos2(r.center().x + (left - right - size.x) / 2.0, r.center().y + 8.0).round(), size);
        for i in 0..slots as usize {
            let b = Rect::from_min_size(bar.min + vec2(i as f32 * 40.0 * base, 0.0), Vec2::splat(44.0 * base));
            match kit.items.get("cuadro") {
                Some(t) => kit::quad(p, t.id(), b, kit::FULL, Color32::WHITE),
                None => _ = p.rect_stroke(b, 0.0, Stroke::new(2.0 * base, Color32::from_white_alpha(120)), StrokeKind::Inside),
            }
        }
        sample.hotbar = Some(bar);
        for part in pieces {
            let Some(size) = hud::measure(p, kit, m, part, &sample, base) else { continue };
            hud::draw_at(p, kit, m, part, &sample, hud::spot(r, m, part, size, &sample, base), base, 1.0);
        }
        return;
    }
    // Se enseña el trozo de pantalla en el que va el elemento.
    scenery(ui, kit, r, vec2(m.place[0], m.place[1]));
    let p = ui.painter();
    let Some(size) = hud::whole(p, kit, m, &sample) else { return };
    let fit = ((r.width() - 28.0) / size.x).min((r.height() - 24.0) / size.y).min(1.4);
    hud::draw_whole(&p.with_clip_rect(r), kit, m, &sample, (r.center() - size * fit / 2.0).round(), fit);
}

impl Sheet {
    pub fn new(module: usize) -> Self {
        Sheet::group(vec![module])
    }

    /// Para varios: solo el aspecto, y vale para todos. El primero es el que se
    /// enseña.
    pub fn group(mut modules: Vec<usize>) -> Self {
        let module = if modules.is_empty() { 0 } else { modules.remove(0) };
        Sheet { module, others: modules, more: false, waiting: None, picking: None, slides: Slides::default(), mirror: true, painting: None, note: ("", 0.0), board: Board::default() }
    }

    /// Una vuelta atrás. `false` si no había nada abierto encima.
    pub fn back(&mut self) -> bool {
        self.picking.take().is_some() || self.waiting.take().is_some()
    }

    /// La página entera, con la vista previa a la izquierda. `base`: lo que mide un
    /// punto del HUD en esta pantalla.
    pub fn page(&mut self, ui: &mut Ui, kit: &mut Kit, config: &mut Config, time: f64, r: Rect, base: f32) -> Outcome {
        let mut out = Outcome::default();
        let i = self.module;
        let y = r.top() + HEAD / 2.0;
        let back = Rect::from_center_size(pos2(r.left() + PAD + 20.0, y), Vec2::splat(40.0));
        out.close = kit.button(ui, back, "volver", Some(LEFT), "", Look::Soft).clicked();
        let m = &mut config.modules[i];
        let tile = Rect::from_center_size(pos2(back.right() + 30.0, y), Vec2::splat(34.0));
        kit.emblem(ui.painter(), tile, module_icon_of(m.id), kit::category_look(m.category).1, 1.0, 0.0);
        let end = text(ui.painter(), pos2(tile.right() + 12.0, y), Align2::LEFT_CENTER, m.label, strong(18.0), WHITE).right();
        let state = text(ui.painter(), pos2(r.right() - PAD - 50.0, y), Align2::RIGHT_CENTER, if m.enabled { "Activado" } else { "Desactivado" }, plain(TEXT), DIM);
        debug_assert!(end < state.left());
        out.changed |= kit.power(ui, pos2(r.right() - PAD, y), "encendido", &mut m.enabled).changed();

        let body = Rect::from_min_max(pos2(r.left() + PAD, r.top() + HEAD), r.max - vec2(PAD, 12.0));
        let m = &config.modules[i];
        if !m.is_hud() && !matches!(m.id, CROSSHAIR | NAMETAG) {
            self.column(ui, kit, config, body.with_max_y(r.bottom()), &mut out);
            self.pick(ui, kit, config, &mut out);
            return out;
        }
        let left = Rect::from_min_size(body.min, vec2((body.width() * 0.42).clamp(260.0, 420.0).floor(), body.height()));
        let right = Rect::from_min_max(pos2(left.right() + 18.0, body.top()), pos2(body.right() + PAD - 4.0, r.bottom()));
        let w = body.right() - right.left();
        if config.modules[i].id == CROSSHAIR {
            self.drawing(ui, kit, config, time, left, &mut out);
        } else {
            self.beside(ui, kit, config, time, left, base, &mut out);
        }
        let mut child = ui.new_child(UiBuilder::new().max_rect(right).id_salt(("ajustes", i)));
        ScrollArea::vertical().auto_shrink(false).scroll_source(moves(self.slides.busy())).id_salt(("ajustes", i)).show(&mut child, |ui| {
            if config.modules[i].id == CROSSHAIR {
                self.ready_made(ui, kit, config, w, &mut out);
            }
            self.groups(ui, kit, config, w, &mut out);
            ui.allocate_space(vec2(w, 10.0));
        });
        self.pick(ui, kit, config, &mut out);
        out
    }

    /// Lo que no se puede enseñar aquí va en una sola columna: para qué sirve, sus
    /// ajustes y sus botones.
    fn column(&mut self, ui: &mut Ui, kit: &mut Kit, config: &mut Config, body: Rect, out: &mut Outcome) {
        let i = self.module;
        let w = body.width().min(640.0).floor();
        let left = (body.center().x - w / 2.0).floor();
        let mut child = ui.new_child(UiBuilder::new().max_rect(Rect::from_min_max(pos2(left, body.top()), pos2((left + w + 20.0).min(body.right() + PAD - 4.0), body.bottom()))).id_salt(("ajustes", i)));
        ScrollArea::vertical().auto_shrink(false).scroll_source(moves(self.slides.busy())).id_salt(("ajustes", i)).show(&mut child, |ui| {
            let help = ui.painter().layout(config.modules[i].help.into(), plain(TEXT), DIM, w - 4.0);
            let (_, at) = ui.allocate_space(vec2(w, help.size().y + 14.0));
            ui.painter().galley(at.min + vec2(2.0, 0.0), help, DIM);
            self.groups(ui, kit, config, w, out);
            self.buttons(ui, kit, config, w, true, out);
            ui.allocate_space(vec2(w, 10.0));
        });
    }

    /// Un panel estrecho, mientras se coloca el HUD: el elemento ya está a la vista.
    pub fn panel(&mut self, ui: &mut Ui, kit: &mut Kit, config: &mut Config, r: Rect) -> Outcome {
        let mut out = Outcome::default();
        let i = self.module;
        let y = r.top() + HEAD / 2.0;
        let close = Rect::from_center_size(pos2(r.right() - PAD - 16.0, y), Vec2::splat(38.0));
        out.close = kit.button(ui, close, "cerrar", Some(sign::CLOSE), "", Look::Ghost).clicked();
        let several = !self.others.is_empty();
        let p = ui.painter().with_clip_rect(Rect::from_min_max(r.min, pos2(close.left() - 54.0, r.bottom())));
        if several {
            text(&p, pos2(r.left() + PAD, y - 9.0), Align2::LEFT_CENTER, &format!("{} elementos", self.others.len() + 1), strong(16.0), WHITE);
            text(&p, pos2(r.left() + PAD, y + 10.0), Align2::LEFT_CENTER, "Lo que cambies vale para todos", plain(SMALL), FAINT);
        } else {
            let m = &mut config.modules[i];
            let tile = Rect::from_center_size(pos2(r.left() + PAD + 15.0, y), Vec2::splat(30.0));
            kit.emblem(&p, tile, module_icon_of(m.id), kit::category_look(m.category).1, 1.0, 0.0);
            text(&p, pos2(tile.right() + 12.0, y), Align2::LEFT_CENTER, m.label, strong(16.0), WHITE);
            out.changed |= kit.power(ui, pos2(close.left() - 10.0, y), "encendido", &mut m.enabled).changed();
        }
        let before: Vec<Value> = config.modules[i].settings.iter().map(|s| s.value).collect();
        let body = Rect::from_min_max(pos2(r.left() + PAD, r.top() + HEAD), pos2(r.right() - 4.0, r.bottom() - 6.0));
        let w = r.width() - PAD * 2.0;
        let mut child = ui.new_child(UiBuilder::new().max_rect(body).id_salt(("panel", i)));
        ScrollArea::vertical().auto_shrink(false).scroll_source(moves(self.slides.busy())).id_salt(("panel", i, several)).show(&mut child, |ui| {
            if several {
                let m = &config.modules[i];
                let style: Vec<usize> = (0..m.settings.len()).filter(|&s| m.settings[s].style && m.shows(&m.settings[s])).collect();
                self.rows(ui, kit, config, "", &style, w, &mut out);
            } else {
                self.groups(ui, kit, config, w, &mut out);
                self.buttons(ui, kit, config, w, false, &mut out);
            }
        });
        self.pick(ui, kit, config, &mut out);
        if several {
            let touched: Vec<(&'static str, Value)> = config.modules[i].settings.iter().zip(before).filter(|(s, old)| s.style && s.value != *old).map(|(s, _)| (s.name, s.value)).collect();
            for (name, value) in touched {
                for other in &self.others {
                    config.modules[*other].set(name, value);
                }
            }
        }
        out
    }

    /// A la izquierda: cómo queda, para qué sirve y los botones.
    #[allow(clippy::too_many_arguments)]
    fn beside(&mut self, ui: &mut Ui, kit: &mut Kit, config: &mut Config, time: f64, r: Rect, base: f32, out: &mut Outcome) {
        let m = &config.modules[self.module];
        let help = ui.painter().layout(m.help.into(), plain(TEXT), DIM, r.width() - 4.0);
        let low = if m.is_hud() { 96.0 } else { 48.0 };
        let h = (r.height() - low - help.size().y - 24.0).clamp(90.0, 260.0).floor();
        show_off(ui, kit, m, time, Rect::from_min_size(r.min, vec2(r.width(), h)), base);
        let y = r.top() + h + 12.0;
        let high = help.size().y;
        ui.painter().galley(pos2(r.left() + 2.0, y), help, DIM);
        let mut child = ui.new_child(UiBuilder::new().max_rect(Rect::from_min_max(pos2(r.left(), y + high + 12.0), r.max)).id_salt("botones"));
        self.buttons(&mut child, kit, config, r.width(), true, out);
    }

    fn buttons(&mut self, ui: &mut Ui, kit: &mut Kit, config: &mut Config, w: f32, place: bool, out: &mut Outcome) {
        let i = self.module;
        let hud = config.modules[i].is_hud();
        // Los que se usan con un botón sobre el juego: también se coloca.
        let button = place && !hud && !input::by_keys() && What::ALL.iter().any(|w| w.module() == Some(config.modules[i].id));
        if !hud && !button && config.modules[i].settings.is_empty() {
            return;
        }
        let (_, row) = ui.allocate_space(vec2(w, if hud { 92.0 } else { 46.0 }));
        let half = (w - 8.0) / 2.0;
        let b = |x: f32, y: f32, w: f32| Rect::from_min_size(row.min + vec2(x, y), vec2(w, 40.0));
        if button && kit.button(ui, b(0.0, 0.0, half), "colocar", Some(sign::MOVE), "Mover su botón", Look::Soft).clicked() || hud && place && kit.button(ui, b(0.0, 0.0, half), "colocar", Some(sign::MOVE), "Colocar", Look::Main).clicked() {
            out.place = true;
        }
        if hud {
            let at = if place { b(half + 8.0, 0.0, half) } else { b(0.0, 0.0, w) };
            if kit.button(ui, at, "copiar", Some(sign::COPY), "Aspecto a todos", Look::Soft).clicked() {
                copy_style(config, i);
                out.changed = true;
            }
        }
        let last = if button { b(half + 8.0, 0.0, half) } else { b(0.0, if hud { 46.0 } else { 0.0 }, w) };
        if kit.button(ui, last, "restablecer", Some(sign::RESET), "Restablecer", Look::Ghost).clicked() {
            config.modules[i].reset();
            out.changed = true;
        }
    }

    /// Los ajustes propios, el aspecto, lo que casi nadie toca y, con un teclado, la tecla que
    /// lo enciende.
    fn groups(&mut self, ui: &mut Ui, kit: &mut Kit, config: &mut Config, w: f32, out: &mut Outcome) {
        self.settings(ui, kit, config, w, out);
        let m = &mut config.modules[self.module];
        if !m.bindable || !input::keyboard() {
            return;
        }
        let row = panel(ui, w, &[ROW]).shrink2(vec2(14.0, 0.0));
        text(ui.painter(), row.left_center(), Align2::LEFT_CENTER, "Tecla para encenderlo o apagarlo", plain(TEXT), WHITE);
        let mut waiting = self.waiting == Some(KEYBIND);
        out.changed |= kit.key(ui, row.right_center() - vec2(0.0, 1.0), "tecla", &mut m.keybind, &mut waiting);
        self.wait(waiting, KEYBIND);
    }

    /// Solo una espera a la vez.
    fn wait(&mut self, waiting: bool, name: &'static str) {
        if waiting {
            self.waiting = Some(name);
        } else if self.waiting == Some(name) {
            self.waiting = None;
        }
    }

    fn settings(&mut self, ui: &mut Ui, kit: &mut Kit, config: &mut Config, w: f32, out: &mut Outcome) {
        let m = &config.modules[self.module];
        let keyboard = input::keyboard();
        let pick = |style: bool, extra: bool| -> Vec<usize> { (0..m.settings.len()).filter(|&s| m.settings[s].style == style && m.settings[s].extra == extra && !is_sound(&m.settings[s]) && phone::shows(m, &m.settings[s], keyboard)).collect() };
        let (own, style) = (pick(false, false), pick(true, false));
        let rest: Vec<usize> = [pick(false, true), pick(true, true)].concat();
        for (name, group) in [("", own), ("Aspecto", style)] {
            if !group.is_empty() {
                self.rows(ui, kit, config, name, &group, w, out);
            }
        }
        if config.modules[self.module].settings.iter().any(is_sound) {
            self.sounds(ui, kit, &mut config.modules[self.module], w, out);
        }
        if rest.is_empty() {
            return;
        }
        let (id, row) = ui.allocate_space(vec2(w, 44.0));
        let response = ui.interact(row, id.with("mas"), Sense::click());
        let end = text(ui.painter(), row.left_center() + vec2(4.0, -3.0), Align2::LEFT_CENTER, if self.more { "Menos opciones" } else { "Más opciones" }, strong(TEXT), DIM).right();
        mark(ui.painter(), pos2(end + 14.0, row.center().y - 2.5), 12.0, if self.more { sign::DOWN } else { sign::RIGHT }, DIM);
        if response.clicked() {
            self.more = !self.more;
        }
        if self.more {
            self.rows(ui, kit, config, "", &rest, w, out);
        }
    }

    /// Los sonidos, a la vista: cada uno se puede oír antes de elegirlo. Arriba, para
    /// qué es el que se elige.
    fn sounds(&mut self, ui: &mut Ui, kit: &mut Kit, m: &mut Module, w: f32, out: &mut Outcome) {
        const TOP: f32 = 66.0;
        const TILE: f32 = 44.0;
        const GAP: f32 = 7.0;
        let which: Vec<usize> = (0..m.settings.len()).filter(|&s| is_sound(&m.settings[s])).collect();
        self.board.which = self.board.which.min(which.len() - 1);
        let volume = m.float("Volumen");
        let time = ui.input(|i| i.time);
        if self.board.volume.is_none() {
            // Que el primero también suene al instante.
            lex_sound::prepare(catalog::HIT_SOUNDS[1]);
            self.board.volume = Some(volume);
        }
        // Sin elegir ninguno, al golpear suena lo de siempre.
        let called = |setting: &str, i: usize| if i == 0 && setting == "Al golpear" { "El del juego" } else { catalog::HIT_SOUNDS.get(i).unwrap_or(&"") };
        let columns = if w > 540.0 { 3 } else { 2 };
        let rows = catalog::HIT_SOUNDS.len().div_ceil(columns) as f32;
        let at = panel(ui, w, &[TOP + rows * (TILE + GAP) + 6.0]);
        let bar = Rect::from_min_size(at.min + vec2(10.0, 10.0), vec2(w - 20.0, 48.0));
        ui.painter().rect_filled(bar, 12.0, Color32::from_black_alpha(70));
        let part = bar.width() / which.len() as f32;
        for (k, &s) in which.iter().enumerate() {
            let b = Rect::from_min_size(bar.min + vec2(k as f32 * part, 0.0), vec2(part, bar.height()));
            let id = ui.scope_id().with(("para", k));
            let response = ui.interact(b, id, Sense::click());
            let hot = kit.hover(ui, id, response.is_pointer_button_down_on());
            let lit = kit.ease(ui, id.with("elegido"), self.board.which == k, 0.14);
            let p = ui.painter();
            p.rect_filled(b.shrink(3.0), 10.0, Color32::from_white_alpha((12.0 * hot + 26.0 * lit) as u8));
            text(p, pos2(b.center().x, b.top() + 16.0), Align2::CENTER_CENTER, m.settings[s].label, plain(SMALL), mix(FAINT, DIM, hot.max(lit)));
            text(p, pos2(b.center().x, b.top() + 32.0), Align2::CENTER_CENTER, called(m.settings[s].name, m.choice(m.settings[s].name)), strong(TEXT), mix(DIM, WHITE, hot.max(lit)));
            if response.clicked() {
                self.board.which = k;
            }
        }

        let name = m.settings[which[self.board.which]].name;
        let now = m.choice(name);
        let mut hear = None;
        let side = (w - 20.0 - GAP * (columns - 1) as f32) / columns as f32;
        for i in 0..catalog::HIT_SOUNDS.len() {
            let b = kit::snap(ui, Rect::from_min_size(at.min + vec2(10.0 + (i % columns) as f32 * (side + GAP), TOP + (i / columns) as f32 * (TILE + GAP)), vec2(side, TILE)));
            let id = ui.scope_id().with(("sonido", i));
            let response = ui.interact(b, id, Sense::click());
            // Encima, el botón de oírlo: no lo elige.
            let round = pos2(b.left() + 22.0, b.center().y);
            let listen = (i > 0).then(|| ui.interact(Rect::from_min_size(b.min, Vec2::splat(TILE)), id.with("oir"), Sense::click()));
            let hot = kit.hover(ui, id, response.is_pointer_button_down_on());
            let on = kit.ease(ui, id.with("elegido"), now == i, 0.14);
            let p = ui.painter();
            p.rect(b, 11.0, mix(CARD_HI, WHITE, 0.06 * hot), Stroke::new(kit::line(ui, 1.0 + 0.5 * on), mix(HAIR, GREEN, on)), StrokeKind::Inside);
            let mut left = b.left() + 16.0;
            if let Some(listen) = listen {
                // Mientras suena, el botón se enciende y se apaga con él.
                let sounding = self.board.heard.filter(|h| h.0 == i).map_or(0.0, |h| 1.0 - ((time - h.1) / 0.55).clamp(0.0, 1.0) as f32);
                let lit = if listen.is_pointer_button_down_on() { 1.0 } else { sounding };
                if sounding > 0.0 {
                    p.circle_filled(round, 14.0 + 6.0 * (1.0 - sounding), tint(kit.accent, 0.35 * sounding));
                    ui.ctx().request_repaint();
                }
                p.circle_filled(round, 14.0, mix(Color32::from_white_alpha(18), kit.accent, lit));
                kit::icon(p, round + vec2(0.5, 0.0), 14.0, sign::PLAY, WHITE);
                if listen.clicked() {
                    hear = Some(i);
                }
                left = b.left() + TILE;
            }
            text(p, pos2(left, b.center().y), Align2::LEFT_CENTER, called(name, i), if now == i { strong(TEXT) } else { plain(TEXT) }, mix(mix(DIM, WHITE, hot), WHITE, on));
            if on > 0.0 {
                mark(p, pos2(b.right() - 16.0, b.center().y), 14.0, sign::CHECK, GREEN.gamma_multiply(on));
            }
            if response.clicked() {
                if now != i {
                    m.set(name, Value::Choice(i));
                    out.changed = true;
                }
                hear = Some(i).filter(|i| *i > 0);
            }
        }
        // Al soltar la barra del volumen, cómo suena así el que está puesto.
        if self.board.volume.is_some_and(|v| v != volume) && !ui.input(|i| i.pointer.any_down()) {
            self.board.volume = Some(volume);
            hear = hear.or(Some(now).filter(|i| *i > 0));
        }
        if let Some(i) = hear {
            lex_sound::play(catalog::HIT_SOUNDS[i], volume);
            self.board.heard = Some((i, time));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn rows(&mut self, ui: &mut Ui, kit: &mut Kit, config: &mut Config, name: &str, which: &[usize], w: f32, out: &mut Outcome) {
        let m = &mut config.modules[self.module];
        if !name.is_empty() {
            title(ui, name, w);
        }
        // La explicación va debajo del nombre: no hay ratón que dejar encima.
        let helps: Vec<_> = which.iter().map(|&s| (!m.settings[s].help.is_empty()).then(|| ui.painter().layout(m.settings[s].help.into(), plain(SMALL), FAINT, w - 28.0 - beside(&m.settings[s])))).collect();
        let heights: Vec<f32> = which.iter().zip(&helps).map(|(&s, h)| ROW + h.as_ref().map_or(0.0, |h| h.size().y) + if slides(&m.settings[s]) { BAR - 4.0 } else { 0.0 }).collect();
        let at = panel(ui, w, &heights);
        let mut y = at.top();
        for ((&s, h), help) in which.iter().zip(heights).zip(helps) {
            let row = Rect::from_min_size(pos2(at.left(), y), vec2(w, h)).shrink2(vec2(14.0, 0.0));
            y += h;
            if ui.is_rect_visible(row) && self.row(ui, kit, &mut m.settings[s], row, help) {
                out.changed = true;
                // Al elegir otra colocación, las piezas vuelven a ella.
                if m.settings[s].name == "Colocación" {
                    m.gather();
                }
            }
        }
    }

    /// Un ajuste. Devuelve si ha cambiado.
    fn row(&mut self, ui: &mut Ui, kit: &mut Kit, s: &mut Setting, row: Rect, help: Option<std::sync::Arc<egui::Galley>>) -> bool {
        let id = ("ajuste", s.name);
        let bar = slides(s);
        let high = help.as_ref().map_or(0.0, |h| h.size().y);
        let y = row.top() + ROW / 2.0 - if high > 0.0 { 3.0 } else { 0.0 };
        let name = text(ui.painter(), pos2(row.left(), y), Align2::LEFT_CENTER, s.label, plain(TEXT), WHITE);
        if let Some(help) = help {
            ui.painter().galley(pos2(row.left(), y + 11.0), help, FAINT);
        }
        let mut changed = false;
        if !s.is_default() {
            let b = Rect::from_center_size(pos2(name.right() + 17.0, name.center().y), Vec2::splat(26.0));
            let response = ui.interact(b, ui.scope_id().with((id, "volver")), Sense::click());
            mark(ui.painter(), b.center(), 13.0, sign::RESET, mix(FAINT, WHITE, if response.is_pointer_button_down_on() { 1.0 } else { 0.25 }));
            if response.clicked() {
                s.value = s.default;
                changed = true;
            }
        }
        // Lo que se toca va centrado en la fila; si hay barra, arriba y ella debajo.
        let right = pos2(row.right(), if bar { y } else { row.center().y });
        let track = Rect::from_min_max(pos2(row.left() - 2.0, row.bottom() - BAR - 4.0), pos2(row.right() + 2.0, row.bottom() - 6.0));
        let amount = |ui: &Ui, s: &str| _ = text(ui.painter(), right, Align2::RIGHT_CENTER, s, strong(TEXT), DIM);
        match (s.kind, &mut s.value) {
            (Kind::Toggle, Value::Bool(v)) => changed |= kit.switch(ui, right, id, v).changed(),
            (Kind::Slider { min, max, step, unit }, Value::Float(v)) => {
                changed |= self.slides.show(ui, kit, track, id, v, min, max, step);
                amount(ui, &number(*v, step, unit, max));
            }
            (Kind::Count { min, max, unit }, Value::Int(v)) => {
                let mut f = *v as f32;
                changed |= self.slides.show(ui, kit, track, id, &mut f, min as f32, max as f32, 1.0);
                *v = f.round() as i32;
                amount(ui, &number(f, 1.0, unit, f32::MAX));
            }
            (Kind::Choice(options), Value::Choice(v)) => {
                let widest = options.iter().map(|o| ui.painter().layout_no_wrap(o.to_string(), plain(TEXT), WHITE).size().x).fold(0.0, f32::max);
                let w = (widest + 46.0).clamp(120.0, (row.right() - name.right() - 40.0).max(120.0));
                changed |= kit.choice(ui, Rect::from_min_size(pos2(row.right() - w, right.y - 18.0), vec2(w, 36.0)), id, v, options);
            }
            (Kind::Color, Value::Color(v)) => {
                if let Some(at) = swatch(ui, kit, right, id, *v) {
                    self.picking = Some((s.name, Picker::new(*v, at)));
                }
            }
            (Kind::Key, Value::Key(v)) => {
                let mut waiting = self.waiting == Some(s.name);
                changed |= kit.key(ui, right - vec2(0.0, 1.0), id, v, &mut waiting);
                self.wait(waiting, s.name);
            }
            _ => {}
        }
        changed
    }

    fn pick(&mut self, ui: &mut Ui, kit: &mut Kit, config: &mut Config, out: &mut Outcome) {
        let Some((name, picker)) = &mut self.picking else { return };
        let before = picker.color();
        let open = picker.show(ui, kit, Id::unique("lex-color"), true);
        if picker.color() != before {
            config.modules[self.module].set(name, Value::Color(picker.color()));
            out.changed = true;
        }
        if !open {
            self.picking = None;
        }
    }

    /// La mira, dibujada punto a punto con el dedo.
    fn drawing(&mut self, ui: &mut Ui, kit: &mut Kit, config: &mut Config, time: f64, r: Rect, out: &mut Outcome) {
        let n = catalog::GRID;
        let m = &mut config.modules[self.module];
        let mut grid: Vec<u8> = grid_of(m).into_bytes();
        let before = grid.clone();
        const TOOLS: f32 = 40.0;
        let ppp = ui.ctx().pixels_per_point();
        let side = r.width().min(r.height() - (TOOLS + 8.0) * 2.0 - 4.0);
        let cell = (side / n as f32 * ppp).floor() / ppp;
        let board = Rect::from_min_size(pos2(r.center().x - cell * n as f32 / 2.0, r.top() + 2.0), Vec2::splat(cell * n as f32));
        let response = ui.interact(board, ui.scope_id().with("cuadricula"), Sense::click_and_drag());
        let under = response.interact_pointer_pos().map(|at| ((at - board.min) / cell).floor()).filter(|c| c.x >= 0.0 && c.y >= 0.0 && c.x < n as f32 && c.y < n as f32);
        if response.is_pointer_button_down_on() || response.dragged() {
            if let Some(c) = under {
                let (x, y) = (c.x as usize, c.y as usize);
                let v = if *self.painting.get_or_insert(grid[y * n + x] != b'1') { b'1' } else { b'0' };
                let twins = if self.mirror { vec![(x, y), (n - 1 - x, y), (x, n - 1 - y), (n - 1 - x, n - 1 - y)] } else { vec![(x, y)] };
                for (a, b) in twins {
                    grid[b * n + a] = v;
                }
            }
        } else {
            self.painting = None;
        }
        let p = ui.painter();
        p.rect(board.expand(5.0), 12.0, CARD, Stroke::new(1.0, HAIR), StrokeKind::Inside);
        for y in 0..n {
            for x in 0..n {
                let c = Rect::from_min_size(board.min + vec2(x as f32, y as f32) * cell, Vec2::splat(cell)).shrink(1.0);
                let mid = x == n / 2 || y == n / 2;
                let tone = if grid[y * n + x] == b'1' { WHITE } else { Color32::from_white_alpha(if mid { 22 } else { 10 }) };
                p.rect_filled(c, 3.0, tone);
            }
        }
        let top = r.bottom() - (TOOLS + 8.0) * 2.0 + 8.0;
        let w = (r.width() - 8.0) / 2.0;
        let b = |column: usize, row: usize| Rect::from_min_size(pos2(r.left() + column as f32 * (w + 8.0), top + row as f32 * (TOOLS + 8.0)), vec2(w, TOOLS));
        if kit.button(ui, b(0, 0), "borrar", Some(sign::TRASH), "Borrar", Look::Soft).clicked() {
            grid.fill(b'0');
        }
        if kit.button(ui, b(1, 0), "espejo", Some(sign::MIRROR), "Simétrica", if self.mirror { Look::On } else { Look::Soft }).clicked() {
            self.mirror = !self.mirror;
        }
        let said = |what: &str| time < self.note.1 && self.note.0 == what;
        let (copy, paste) = (if said("copiado") { "Copiado" } else { "Copiar código" }, if said("mal") { "No es una mira" } else { "Pegar código" });
        if kit.button(ui, b(0, 1), "copiar", Some(sign::COPY), copy, Look::Soft).clicked() {
            ui.ctx().copy_text(catalog::crosshair_code(std::str::from_utf8(&grid).unwrap_or_default()));
            self.note = ("copiado", time + 1.6);
        }
        if kit.button(ui, b(1, 1), "pegar", Some(sign::PASTE), paste, Look::Soft).clicked() {
            match (kit.clipboard)().and_then(|t| catalog::crosshair_from_code(&t)) {
                Some(g) => grid = g.into_bytes(),
                None => self.note = ("mal", time + 1.6),
            }
        }
        if grid != before {
            m.extra.insert("grid".into(), String::from_utf8(grid).unwrap_or_default().into());
            out.changed = true;
        }
    }

    /// Cómo se ve la mira en el juego, y las que ya vienen hechas.
    fn ready_made(&mut self, ui: &mut Ui, kit: &mut Kit, config: &mut Config, w: f32, out: &mut Outcome) {
        let time = ui.input(|i| i.time);
        let (_, view) = ui.allocate_space(vec2(w, 112.0));
        let view = Rect::from_min_size(view.min, vec2(w, 100.0));
        scenery(ui, kit, view, Vec2::splat(0.5));
        let m = &mut config.modules[self.module];
        let ppp = ui.ctx().pixels_per_point();
        let grid = grid_of(m);
        aim(&ui.painter().with_clip_rect(view), kit, m, &grid, view.center().round(), (4.0 * m.float("Tamaño")).round().max(1.0) / ppp, time);
        let presets = catalog::crosshairs();
        const GAP: f32 = 7.0;
        let across = ((w + GAP) / (46.0 + GAP)).floor().max(1.0);
        let side = ((w - GAP * (across - 1.0)) / across).floor();
        let rows = presets.len().div_ceil(across as usize) as f32;
        let (_, space) = ui.allocate_space(vec2(w, rows * (side + GAP) + 6.0));
        for (k, (_, art)) in presets.iter().enumerate() {
            let at = space.min + vec2((k % across as usize) as f32, (k / across as usize) as f32) * (side + GAP);
            let b = Rect::from_min_size(at, Vec2::splat(side));
            let response = ui.interact(b, ui.scope_id().with(("mira", k)), Sense::click());
            let on = *art == grid;
            ui.painter().rect(b, 9.0, if response.is_pointer_button_down_on() { kit::CARD_HI } else { CARD }, Stroke::new(if on { 1.5 } else { 1.0 }, if on { kit.accent } else { HAIR }), StrokeKind::Inside);
            hud::crosshair(ui.painter(), b.center(), art, (side * ppp / 24.0).floor().max(1.0) / ppp, Some(WHITE), false);
            if response.clicked() {
                m.extra.insert("grid".into(), art.clone().into());
                out.changed = true;
            }
        }
    }
}

/// Un ajuste con barra ocupa dos líneas.
fn slides(s: &Setting) -> bool {
    matches!(s.kind, Kind::Slider { .. } | Kind::Count { .. })
}

/// Lo que hay que dejar a la derecha de la explicación.
fn beside(s: &Setting) -> f32 {
    match s.kind {
        Kind::Choice(_) => 170.0,
        Kind::Slider { .. } | Kind::Count { .. } => 64.0,
        Kind::Key => 130.0,
        _ => 60.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_written_as_people_read_them() {
        assert_eq!(number(1.25, 0.05, "×", 3.0), "125 %");
        assert_eq!(number(4.0, 0.5, "×", 12.0), "4×");
        assert_eq!(number(2.5, 0.5, "s", 10.0), "2,5 s");
        assert_eq!(number(90.0, 1.0, "°", 140.0), "90°");
        assert_eq!(number(15.0, 1.0, "%", f32::MAX), "15 %");
    }
}
