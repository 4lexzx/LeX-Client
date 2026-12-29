//! Los ajustes de un módulo, en una hoja lateral. La misma en el menú y al
//! colocar el HUD.

use egui::{Align2, Color32, CursorIcon, Id, Painter, Pos2, Rect, ScrollArea, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, pos2, vec2};
use lex_core::{Config, Kind, Module, Setting, Value, catalog};

use crate::hud::{self, HudData};
use crate::kit::{self, BACK, CARD, CARD_HI, DIM, FAINT, GREEN, HAIR, Kit, Look, RED, SIDE, SMALL, TEXT, WHITE, mark, mix, module_icon, plain, sign, strong, text, tint};
use crate::picker::{Picker, swatch};

/// Lo que ha pasado en la hoja durante un fotograma.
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
    waiting: Option<&'static str>,
    picking: Option<(&'static str, Picker)>,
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

const NAMETAG: &str = "Nombre en F5";
const KEYBIND: &str = "\0tecla";
const PAD: f32 = 16.0;

/// Cuánto mide la hoja de un módulo.
pub fn width(m: &Module) -> f32 {
    if m.id == "Crosshair" { 684.0 } else { 372.0 }
}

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

fn tall(s: &Setting) -> f32 {
    if matches!(s.kind, Kind::Slider { .. } | Kind::Count { .. }) { 58.0 } else { 44.0 }
}

impl Sheet {
    pub fn new(module: usize) -> Self {
        Sheet::group(vec![module])
    }

    /// Una hoja para varios: solo el aspecto, y vale para todos. El primero es
    /// el que se enseña.
    pub fn group(mut modules: Vec<usize>) -> Self {
        let module = if modules.is_empty() { 0 } else { modules.remove(0) };
        Sheet { module, others: modules, more: false, waiting: None, picking: None, mirror: true, painting: None, note: ("", 0.0), board: Board::default() }
    }

    /// Una vuelta atrás dentro de la hoja. `false` si no había nada abierto.
    pub fn back(&mut self) -> bool {
        self.picking.take().is_some() || self.waiting.take().is_some()
    }

    /// `preview` enseña cómo queda: sobra cuando el elemento ya está a la vista.
    pub fn show(&mut self, ui: &mut Ui, kit: &mut Kit, config: &mut Config, time: f64, r: Rect, preview: bool) -> Outcome {
        let mut out = Outcome::default();
        let i = self.module;
        if !self.others.is_empty() {
            return self.many(ui, kit, config, r);
        }
        let mut ui = ui.new_child(UiBuilder::new().max_rect(r).id_salt(("hoja", i)));
        let ui = &mut ui;
        let head = self.header(ui, kit, &mut config.modules[i], r, &mut out);
        let body = Rect::from_min_max(pos2(r.left(), head), r.max - vec2(0.0, 8.0));
        if config.modules[i].id == "Crosshair" {
            self.crosshair(ui, kit, config, time, body, &mut out);
        } else {
            let mut child = ui.new_child(UiBuilder::new().max_rect(body).id_salt("ajustes"));
            ScrollArea::vertical().auto_shrink(false).id_salt("ajustes").show(&mut child, |ui| {
                let w = r.width() - PAD * 2.0;
                if preview && (config.modules[i].is_hud() || config.modules[i].id == NAMETAG) {
                    let tall = if config.modules[i].id == NAMETAG { 60.0 } else { hud::whole(ui.painter(), kit, &config.modules[i], &HudData::sample(time)).map_or(0.0, |s| s.y) };
                    let h = (tall + 48.0).clamp(150.0, 210.0).round();
                    let (_, b) = ui.allocate_space(vec2(r.width(), h + 14.0));
                    show_off(ui, kit, &config.modules[i], time, Rect::from_min_size(b.min + vec2(PAD, 2.0), vec2(w, h)));
                }
                self.groups(ui, kit, config, w, &mut out);
                self.actions(ui, kit, config, w, preview, &mut out);
            });
        }
        self.pick(ui, kit, config, &mut out);
        out
    }

    /// El aspecto de varios elementos. Lo que se toca cambia en todos; lo que
    /// no, se queda como lo tenga cada uno.
    fn many(&mut self, ui: &mut Ui, kit: &mut Kit, config: &mut Config, r: Rect) -> Outcome {
        let mut out = Outcome::default();
        let mut ui = ui.new_child(UiBuilder::new().max_rect(r).id_salt("hoja-varios"));
        let ui = &mut ui;
        let p = ui.painter();
        text(p, r.min + vec2(PAD, 17.0), Align2::LEFT_TOP, &format!("{} elementos", self.others.len() + 1), strong(16.0), WHITE);
        text(p, r.min + vec2(PAD, 39.0), Align2::LEFT_TOP, "Lo que cambies vale para todos", plain(SMALL), FAINT);
        let close = Rect::from_min_size(pos2(r.right() - PAD - 28.0, r.top() + 22.0), Vec2::splat(28.0));
        out.close = kit.button(ui, close, "cerrar", Some(sign::CLOSE), "", Look::Ghost).clicked();
        let before: Vec<Value> = config.modules[self.module].settings.iter().map(|s| s.value).collect();
        let body = Rect::from_min_max(r.min + vec2(0.0, 66.0), r.max - vec2(0.0, 8.0));
        let mut child = ui.new_child(UiBuilder::new().max_rect(body).id_salt("ajustes"));
        ScrollArea::vertical().auto_shrink(false).id_salt("ajustes-varios").show(&mut child, |ui| {
            let m = &config.modules[self.module];
            let style: Vec<usize> = (0..m.settings.len()).filter(|&s| m.settings[s].style && m.shows(&m.settings[s])).collect();
            self.group_of(ui, kit, config, "", &style, r.width() - PAD * 2.0, &mut out);
        });
        self.pick(ui, kit, config, &mut out);
        let touched: Vec<(&'static str, Value)> = config.modules[self.module].settings.iter().zip(before).filter(|(s, old)| s.style && s.value != *old).map(|(s, _)| (s.name, s.value)).collect();
        for (name, value) in touched {
            for i in &self.others {
                config.modules[*i].set(name, value);
            }
        }
        out
    }

    fn header(&mut self, ui: &mut Ui, kit: &mut Kit, m: &mut Module, r: Rect, out: &mut Outcome) -> f32 {
        let tile = Rect::from_min_size(r.min + vec2(PAD, 16.0), Vec2::splat(40.0));
        let p = ui.painter();
        kit.emblem(p, tile, module_icon(m.id), kit::category_look(m.category).1, 1.0, 0.0);
        let left = tile.right() + 12.0;
        let close = Rect::from_min_size(pos2(r.right() - PAD - 28.0, r.top() + 22.0), Vec2::splat(28.0));
        let flip = pos2(close.left() - 8.0, close.center().y);
        text(p, pos2(left, r.top() + 17.0), Align2::LEFT_TOP, m.label, strong(16.0), WHITE);
        let h = kit::paragraph(p, pos2(left, r.top() + 39.0), flip.x - 38.0 - 14.0 - left, m.help, SMALL, FAINT);
        if kit.power(ui, flip, "encendido", &mut m.enabled).changed() {
            out.changed = true;
        }
        if kit.button(ui, close, "cerrar", Some(sign::CLOSE), "", Look::Ghost).clicked() {
            out.close = true;
        }
        (r.top() + 39.0 + h).max(tile.bottom()) + 14.0
    }

    /// Los ajustes propios, el aspecto y la tecla, cada uno en su recuadro.
    fn groups(&mut self, ui: &mut Ui, kit: &mut Kit, config: &mut Config, w: f32, out: &mut Outcome) {
        let i = self.module;
        let m = &config.modules[i];
        let pick = |style: bool, extra: bool| -> Vec<usize> { (0..m.settings.len()).filter(|&s| m.settings[s].style == style && m.settings[s].extra == extra && !is_sound(&m.settings[s]) && m.shows(&m.settings[s])).collect() };
        let (own, style) = (pick(false, false), pick(true, false));
        let rest: Vec<usize> = [pick(false, true), pick(true, true)].concat();
        for (title, group) in [("", own), ("Aspecto", style)] {
            if !group.is_empty() {
                self.group_of(ui, kit, config, title, &group, w, out);
            }
        }
        if config.modules[i].settings.iter().any(is_sound) {
            self.sounds(ui, kit, &mut config.modules[i], w, out);
        }
        if !rest.is_empty() {
            let (id, row) = ui.allocate_space(vec2(w, 40.0));
            let at = row.translate(vec2(PAD, 0.0));
            let response = ui.interact(at, id.with("mas"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let tone = if response.hovered() { WHITE } else { DIM };
            let end = text(ui.painter(), at.left_center() + vec2(2.0, 0.0), Align2::LEFT_CENTER, if self.more { "Menos opciones" } else { "Más opciones" }, strong(TEXT), tone).right();
            mark(ui.painter(), pos2(end + 13.0, at.center().y + 0.5), 11.0, if self.more { sign::DOWN } else { sign::RIGHT }, tone);
            if response.clicked() {
                self.more = !self.more;
            }
            if self.more {
                self.group_of(ui, kit, config, "", &rest, w, out);
            }
        }
        let m = &mut config.modules[i];
        if m.bindable {
            let at = panel(ui, w, &[44.0]);
            let row = Rect::from_min_size(at.min, vec2(w, 44.0));
            text(ui.painter(), row.left_center() + vec2(14.0, 0.0), Align2::LEFT_CENTER, "Tecla para activarlo", plain(TEXT), WHITE);
            let mut waiting = self.waiting == Some(KEYBIND);
            if kit.key(ui, row.right_center() - vec2(12.0, 1.0), "tecla", &mut m.keybind, &mut waiting) {
                out.changed = true;
            }
            self.wait(waiting, KEYBIND);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn group_of(&mut self, ui: &mut Ui, kit: &mut Kit, config: &mut Config, title: &str, which: &[usize], w: f32, out: &mut Outcome) {
        let m = &mut config.modules[self.module];
        if !title.is_empty() {
            let (_, t) = ui.allocate_space(vec2(w, 28.0));
            text(ui.painter(), pos2(t.left() + PAD + 2.0, t.bottom() - 7.0), Align2::LEFT_BOTTOM, title, strong(SMALL), FAINT);
        }
        let heights: Vec<f32> = which.iter().map(|&s| tall(&m.settings[s])).collect();
        let at = panel(ui, w, &heights);
        let mut y = at.top();
        for (&s, h) in which.iter().zip(heights) {
            let row = Rect::from_min_size(pos2(at.left(), y), vec2(w, h));
            y += h;
            if ui.is_rect_visible(row) && self.row(ui, kit, &mut m.settings[s], row.shrink2(vec2(14.0, 0.0))) {
                out.changed = true;
                // Al elegir otra colocación, las piezas vuelven a ella.
                if m.settings[s].name == "Colocación" {
                    m.gather();
                }
            }
        }
    }

    /// Los sonidos, a la vista: cada uno se puede oír antes de elegirlo. Arriba, para qué
    /// es el que se elige.
    fn sounds(&mut self, ui: &mut Ui, kit: &mut Kit, m: &mut Module, w: f32, out: &mut Outcome) {
        const HEAD: f32 = 62.0;
        const TILE: f32 = 34.0;
        const GAP: f32 = 6.0;
        let which: Vec<usize> = (0..m.settings.len()).filter(|&s| is_sound(&m.settings[s])).collect();
        self.board.which = self.board.which.min(which.len() - 1);
        let volume = m.float("Volumen");
        let time = ui.input(|i| i.time);
        // Sin elegir ninguno, al golpear suena lo de siempre.
        let called = |setting: &str, i: usize| if i == 0 && setting == "Al golpear" { "El del juego" } else { catalog::HIT_SOUNDS.get(i).unwrap_or(&"") };
        let rows = catalog::HIT_SOUNDS.len().div_ceil(2) as f32;
        let at = panel(ui, w, &[HEAD + rows * (TILE + GAP) + 8.0]);
        if self.board.volume.is_none() && ui.rect_contains_pointer(at) {
            // Que el primero también suene al instante.
            lex_sound::prepare(catalog::HIT_SOUNDS[1]);
            self.board.volume = Some(volume);
        }

        let bar = Rect::from_min_size(at.min + vec2(10.0, 10.0), vec2(w - 20.0, 44.0));
        ui.painter().rect_filled(bar, 10.0, Color32::from_black_alpha(70));
        let part = bar.width() / which.len() as f32;
        for (k, &s) in which.iter().enumerate() {
            let b = Rect::from_min_size(bar.min + vec2(k as f32 * part, 0.0), vec2(part, bar.height()));
            let id = ui.scope_id().with(("para", k));
            let response = ui.interact(b, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let hot = kit.hover(ui, id, response.hovered());
            let lit = kit.ease(ui, id.with("elegido"), self.board.which == k, 0.14);
            let p = ui.painter();
            p.rect_filled(b.shrink(3.0), 8.0, Color32::from_white_alpha((12.0 * hot + 26.0 * lit) as u8));
            text(p, pos2(b.center().x, b.top() + 15.0), Align2::CENTER_CENTER, m.settings[s].label, plain(11.5), mix(FAINT, DIM, hot.max(lit)));
            text(p, pos2(b.center().x, b.top() + 30.0), Align2::CENTER_CENTER, called(m.settings[s].name, m.choice(m.settings[s].name)), strong(12.5), mix(mix(DIM, WHITE, hot), WHITE, lit));
            if response.clicked() {
                self.board.which = k;
            }
        }

        let name = m.settings[which[self.board.which]].name;
        let now = m.choice(name);
        let mut hear = None;
        let side = (w - 20.0 - GAP) / 2.0;
        for i in 0..catalog::HIT_SOUNDS.len() {
            let b = Rect::from_min_size(at.min + vec2(10.0 + (i % 2) as f32 * (side + GAP), HEAD + (i / 2) as f32 * (TILE + GAP)), vec2(side, TILE));
            let b = kit::snap(ui, b);
            let id = ui.scope_id().with(("sonido", i));
            let response = ui.interact(b, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            // Encima, el botón de oírlo: no lo elige.
            let round = pos2(b.left() + 18.0, b.center().y);
            let listen = (i > 0).then(|| ui.interact(Rect::from_center_size(round, Vec2::splat(30.0)), id.with("oir"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand));
            let hot = kit.hover(ui, id, response.hovered());
            let on = kit.ease(ui, id.with("elegido"), now == i, 0.14);
            let p = ui.painter();
            p.rect(b, 9.0, mix(CARD_HI, WHITE, 0.05 * hot), Stroke::new(kit::line(ui, 1.0 + 0.5 * on), mix(HAIR, GREEN, on)), StrokeKind::Inside);
            let mut left = b.left() + 12.0;
            if let Some(listen) = listen {
                // Mientras suena, el botón se enciende y se apaga con él.
                let sounding = self.board.heard.filter(|h| h.0 == i).map_or(0.0, |h| 1.0 - ((time - h.1) / 0.55).clamp(0.0, 1.0) as f32);
                let over = kit.hover(ui, id.with("oir"), listen.hovered());
                let p = ui.painter();
                if sounding > 0.0 {
                    p.circle_filled(round, 11.0 + 6.0 * (1.0 - sounding), tint(kit.accent, 0.35 * sounding));
                    ui.ctx().request_repaint();
                }
                p.circle_filled(round, 11.0, mix(Color32::from_white_alpha(16), kit.accent, over.max(sounding)));
                kit::icon(p, round + vec2(0.5, 0.0), 11.0, sign::PLAY, WHITE);
                if listen.hovered() {
                    kit.tip(Rect::from_center_size(round, Vec2::splat(24.0)), "Escuchar");
                }
                if listen.clicked() {
                    hear = Some(i);
                }
                left = b.left() + 36.0;
            }
            let p = ui.painter();
            text(p, pos2(left, b.center().y), Align2::LEFT_CENTER, called(name, i), if now == i { strong(12.5) } else { plain(12.5) }, mix(mix(DIM, WHITE, hot), WHITE, on));
            if on > 0.0 {
                mark(p, pos2(b.right() - 14.0, b.center().y), 12.0, sign::CHECK, GREEN.gamma_multiply(on));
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

    /// Un ajuste. Devuelve si ha cambiado.
    fn row(&mut self, ui: &mut Ui, kit: &mut Kit, s: &mut Setting, row: Rect) -> bool {
        let id = ("ajuste", s.name);
        let bar = tall(s) > 50.0;
        let y = if bar { row.top() + 21.0 } else { row.center().y };
        // Si el juego ya usa esa tecla se dice debajo: puede que el módulo no haga nada.
        let taken = match s.value {
            Value::Key(k) if self.waiting != Some(s.name) => kit.game_keys.uses(k),
            _ => None,
        };
        let up = if taken.is_some() { 8.0 } else { 0.0 };
        let name = text(ui.painter(), pos2(row.left(), y - up), Align2::LEFT_CENTER, s.label, plain(TEXT), WHITE);
        if let Some(what) = taken {
            text(ui.painter(), pos2(row.left(), y + 9.0), Align2::LEFT_CENTER, &format!("Minecraft ya la usa para {what}"), plain(SMALL), RED);
        }
        let over = ui.rect_contains_pointer(Rect::from_min_max(row.min, pos2(name.right() + 26.0, row.bottom())));
        if over && !s.help.is_empty() {
            kit.tip(name, s.help);
        }
        let mut changed = false;
        if !s.is_default() && ui.rect_contains_pointer(row) {
            let b = Rect::from_center_size(pos2(name.right() + 15.0, name.center().y), Vec2::splat(20.0));
            let response = ui.interact(b, ui.scope_id().with((id, "volver")), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            mark(ui.painter(), b.center(), 12.0, sign::RESET, if response.hovered() { WHITE } else { FAINT });
            if response.hovered() {
                kit.tip(b, "Volver al valor de fábrica");
            }
            if response.clicked() {
                s.value = s.default;
                changed = true;
            }
        }
        let right = pos2(row.right(), y);
        let track = Rect::from_min_max(pos2(row.left() - 2.0, row.bottom() - 26.0), pos2(row.right() + 2.0, row.bottom() - 6.0));
        let amount = |ui: &Ui, s: &str| _ = text(ui.painter(), right, Align2::RIGHT_CENTER, s, strong(TEXT), DIM);
        match (s.kind, &mut s.value) {
            (Kind::Toggle, Value::Bool(v)) => changed |= kit.switch(ui, right, id, v).changed(),
            (Kind::Slider { min, max, step, unit }, Value::Float(v)) => {
                changed |= kit.slider(ui, track, id, v, min, max, step).changed();
                amount(ui, &number(*v, step, unit, max));
            }
            (Kind::Count { min, max, unit }, Value::Int(v)) => {
                let mut f = *v as f32;
                changed |= kit.slider(ui, track, id, &mut f, min as f32, max as f32, 1.0).changed();
                *v = f.round() as i32;
                amount(ui, &number(f, 1.0, unit, f32::MAX));
            }
            (Kind::Choice(options), Value::Choice(v)) => {
                let widest = options.iter().map(|o| ui.painter().layout_no_wrap(o.to_string(), plain(TEXT), WHITE).size().x).fold(0.0, f32::max);
                let w = (widest + 44.0).clamp(110.0, (row.right() - name.right() - 36.0).max(110.0));
                changed |= kit.choice(ui, Rect::from_min_size(pos2(row.right() - w, y - 15.0), vec2(w, 30.0)), id, v, options);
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

    fn wait(&mut self, waiting: bool, name: &'static str) {
        if waiting {
            self.waiting = Some(name);
        } else if self.waiting == Some(name) {
            self.waiting = None;
        }
    }

    fn actions(&mut self, ui: &mut Ui, kit: &mut Kit, config: &mut Config, w: f32, preview: bool, out: &mut Outcome) {
        let i = self.module;
        let hud = config.modules[i].is_hud();
        let (_, row) = ui.allocate_space(vec2(w, if hud { 88.0 } else { 48.0 }));
        let half = (w - 8.0) / 2.0;
        let b = |x: f32, y: f32, w: f32| Rect::from_min_size(row.min + vec2(PAD + x, y), vec2(w, 34.0));
        if hud && preview && kit.button(ui, b(0.0, 4.0, half), "colocar", Some(sign::MOVE), "Colocar", Look::Soft).clicked() {
            out.place = true;
        }
        if hud {
            let at = if preview { b(half + 8.0, 4.0, half) } else { b(0.0, 4.0, w) };
            let copy = kit.button(ui, at, "copiar", Some(sign::COPY), "Copiar aspecto", Look::Soft);
            if copy.hovered() {
                kit.tip(at, "Pone los colores y el fondo de este elemento en todo el HUD");
            }
            if copy.clicked() {
                copy_style(config, i);
                out.changed = true;
            }
        }
        let y = if hud { 44.0 } else { 4.0 };
        if kit.button(ui, b(0.0, y, w), "restablecer", Some(sign::RESET), "Restablecer", Look::Ghost).clicked() {
            config.modules[i].reset();
            out.changed = true;
        }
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

    /// Dibujar la mira punto a punto, o elegir una hecha.
    fn crosshair(&mut self, ui: &mut Ui, kit: &mut Kit, config: &mut Config, time: f64, r: Rect, out: &mut Outcome) {
        let n = catalog::GRID;
        let i = self.module;
        let presets = catalog::crosshairs();
        let mut grid: Vec<u8> = grid_of(&config.modules[i]).into_bytes();
        let before = grid.clone();
        let cell = 20.0;
        let board = Rect::from_min_size(r.min + vec2(PAD, 2.0), Vec2::splat(cell * n as f32));
        let response = ui.interact(board, ui.scope_id().with("cuadricula"), Sense::click_and_drag()).on_hover_cursor(CursorIcon::Crosshair);
        let hovered = response.hover_pos().map(|at| ((at - board.min) / cell).floor()).filter(|c| c.x >= 0.0 && c.y >= 0.0 && c.x < n as f32 && c.y < n as f32);
        if response.is_pointer_button_down_on() || response.dragged() {
            if let Some(c) = hovered {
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
        p.rect(board.expand(4.0), 12.0, BACK, Stroke::new(1.0, HAIR), StrokeKind::Inside);
        for y in 0..n {
            for x in 0..n {
                let c = Rect::from_min_size(board.min + vec2(x as f32, y as f32) * cell, Vec2::splat(cell)).shrink(1.0);
                let mid = x == n / 2 || y == n / 2;
                let tone = if grid[y * n + x] == b'1' { WHITE } else { Color32::from_white_alpha(if mid { 20 } else { 9 }) };
                p.rect_filled(c, 3.0, tone);
            }
        }
        if let Some(c) = hovered {
            p.rect_stroke(Rect::from_min_size(board.min + c * cell, Vec2::splat(cell)).shrink(1.0), 3.0, Stroke::new(1.5, kit.accent), StrokeKind::Inside);
        }

        // Herramientas del dibujo.
        let (y, w) = (board.bottom() + 14.0, (board.width() - 8.0) / 2.0);
        let b = |x: f32, y: f32| Rect::from_min_size(pos2(board.left() + x, y), vec2(w, 34.0));
        if kit.button(ui, b(0.0, y), "borrar", Some(sign::TRASH), "Borrar", Look::Soft).clicked() {
            grid.fill(b'0');
        }
        let mirror = kit.button(ui, b(w + 8.0, y), "espejo", Some(sign::MIRROR), "Simétrica", if self.mirror { Look::On } else { Look::Soft });
        if mirror.hovered() {
            kit.tip(b(w + 8.0, y), "Lo que dibujas se repite en los cuatro lados");
        }
        if mirror.clicked() {
            self.mirror = !self.mirror;
        }
        let copied = time < self.note.1;
        if kit.button(ui, b(0.0, y + 42.0), "copiar", Some(sign::COPY), if copied && self.note.0 == "copiado" { "Copiado" } else { "Copiar código" }, Look::Soft).clicked() {
            ui.ctx().copy_text(catalog::crosshair_code(std::str::from_utf8(&grid).unwrap_or_default()));
            self.note = ("copiado", time + 1.6);
        }
        if kit.button(ui, b(w + 8.0, y + 42.0), "pegar", Some(sign::PASTE), if copied && self.note.0 == "mal" { "No es una mira" } else { "Pegar código" }, Look::Soft).clicked() {
            match (kit.clipboard)().and_then(|t| catalog::crosshair_from_code(&t)) {
                Some(g) => grid = g.into_bytes(),
                None => self.note = ("mal", time + 1.6),
            }
        }

        // Debajo, cómo se ve en el juego a su tamaño de verdad.
        let top = y + 42.0 + 34.0 + 14.0;
        let view = Rect::from_min_max(pos2(board.left() - 4.0, top), pos2(board.right() + 4.0, (r.bottom() - 10.0).min(top + 190.0)));
        if view.height() > 60.0 {
            scenery(ui, kit, view, Vec2::splat(0.5));
            let m = &config.modules[i];
            let cell = (2.0 * m.float("Tamaño") * ui.painter().pixels_per_point()).round().max(1.0) / ui.painter().pixels_per_point();
            aim(&ui.painter().with_clip_rect(view), kit, m, std::str::from_utf8(&grid).unwrap_or_default(), view.center().round(), cell, time);
        }

        // A la derecha: las hechas y cómo se pinta.
        let right = Rect::from_min_max(pos2(board.right() + 20.0, r.top()), r.max);
        let mut child = ui.new_child(UiBuilder::new().max_rect(right).id_salt("miras"));
        ScrollArea::vertical().auto_shrink(false).id_salt("miras").show(&mut child, |ui| {
            let w = right.width() - PAD;
            let (across, gap) = (7, 5.0);
            let side = ((w - gap * (across - 1) as f32) / across as f32).floor();
            let rows = presets.len().div_ceil(across);
            let (_, space) = ui.allocate_space(vec2(w, rows as f32 * (side + gap) + 8.0));
            for (k, (name, art)) in presets.iter().enumerate() {
                let at = space.min + vec2((k % across) as f32 * (side + gap), 2.0 + (k / across) as f32 * (side + gap));
                let b = Rect::from_min_size(at, Vec2::splat(side));
                let id = ui.scope_id().with(("mira", k));
                let response = ui.interact(b, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                let hot = kit.hover(ui, id, response.hovered());
                let on = art.as_bytes() == grid.as_slice();
                let line = if on { kit.accent } else { HAIR };
                ui.painter().rect(b, 8.0, mix(CARD, kit::CARD_HI, hot), Stroke::new(if on { 1.5 } else { 1.0 }, line), StrokeKind::Inside);
                hud::crosshair(ui.painter(), b.center(), art, 2.0, Some(WHITE), false);
                if response.hovered() {
                    kit.tip(b, *name);
                }
                if response.clicked() {
                    grid = art.clone().into_bytes();
                }
            }
            let m = &config.modules[i];
            let own: Vec<usize> = (0..m.settings.len()).filter(|&s| m.shows(&m.settings[s])).collect();
            let shift = ui.max_rect().left() - PAD;
            let mut inner = ui.new_child(UiBuilder::new().max_rect(Rect::from_min_size(pos2(shift, space.bottom()), vec2(w + PAD, 260.0))).id_salt("mira-ajustes"));
            self.group_of(&mut inner, kit, config, "", &own, w, out);
            self.actions(&mut inner, kit, config, w, true, out);
            let used = inner.min_rect().height();
            ui.allocate_space(vec2(w, used));
        });
        if grid != before {
            config.modules[i].extra.insert("grid".into(), String::from_utf8(grid).unwrap_or_default().into());
            out.changed = true;
        }
    }
}

/// La cuadrícula de la mira, o la clásica si no hay ninguna.
pub fn grid_of(m: &Module) -> String {
    match m.extra.get("grid").and_then(|g| g.as_str()) {
        Some(g) if g.len() == catalog::GRID * catalog::GRID => g.into(),
        _ => catalog::crosshairs()[0].1.clone(),
    }
}

/// Recuadro para varias filas, con una línea fina entre ellas.
pub fn panel(ui: &mut Ui, w: f32, heights: &[f32]) -> Rect {
    let h: f32 = heights.iter().sum();
    let (_, at) = ui.allocate_space(vec2(w, h + 10.0));
    let r = Rect::from_min_size(at.min + vec2(PAD, 0.0), vec2(w, h));
    let p = ui.painter();
    p.rect_filled(r, 12.0, CARD);
    let mut y = r.top();
    for h in &heights[..heights.len().saturating_sub(1)] {
        y += h;
        p.hline(r.left() + 14.0..=r.right() - 14.0, y, Stroke::new(1.0, HAIR));
    }
    r
}

/// Un trozo del juego con las esquinas redondas y, abajo, los puntos para
/// cambiar de paisaje.
fn scenery(ui: &mut Ui, kit: &mut Kit, r: Rect, focus: Vec2) {
    kit.backdrop(ui.painter(), r, focus);
    kit::soften(ui.painter(), r, 12.0, SIDE);
    ui.painter().rect_stroke(r, 12.0, Stroke::new(1.0, HAIR), StrokeKind::Inside);
    let views = kit.views();
    if views.len() < 2 {
        return;
    }
    let now = kit.scene.min(views.len() - 1);
    let width = views.len() as f32 * 16.0 + 8.0;
    let pill = Rect::from_min_size(pos2(r.right() - width - 8.0, r.bottom() - 28.0), vec2(width, 20.0));
    ui.painter().rect_filled(pill, 10.0, Color32::from_black_alpha(130));
    for (i, (name, _)) in views.iter().enumerate() {
        let b = Rect::from_center_size(pos2(pill.left() + 12.0 + i as f32 * 16.0, pill.center().y), Vec2::splat(16.0));
        let response = ui.interact(b, ui.scope_id().with(("paisaje", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let tone = if i == now { WHITE } else { Color32::from_white_alpha(if response.hovered() { 200 } else { 95 }) };
        ui.painter().circle_filled(b.center(), if i == now { 4.0 } else { 3.0 }, tone);
        if response.hovered() {
            kit.tip(b, *name);
        }
        if response.clicked() {
            kit.scene = i;
        }
    }
}

/// La mira, pintada como se pintará en el juego.
pub fn aim(p: &Painter, kit: &Kit, m: &Module, grid: &str, center: Pos2, cell: f32, time: f64) {
    let ink = match m.choice("Color de la mira") {
        0 => None,
        1 => Some(kit::paint_color(m.color("Color"))),
        _ => Some(kit::paint_color(lex_core::Color::from_hsv(time as f32 * 0.22, 0.72, 1.0))),
    };
    let ink = if ink.is_none() && !kit.can_invert { Some(WHITE) } else { ink };
    hud::crosshair(p, center, grid, cell, ink, m.on("Contorno"));
}

/// Un elemento del HUD sobre el juego, con datos de muestra.
fn show_off(ui: &mut Ui, kit: &mut Kit, m: &Module, time: f64, r: Rect) {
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
        // Un píxel del juego (dos puntos) ocupa píxeles enteros de la pantalla.
        let base = ppp.round().max(1.0) / ppp / 2.0;
        let bar = Rect::from_min_size(pos2(r.center().x - 182.0 * base, r.center().y + 8.0).round(), vec2(364.0, 44.0) * base);
        for i in 0..9 {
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
    let fit = ((r.width() - 24.0) / size.x).min((r.height() - 20.0) / size.y).min(1.0);
    hud::draw_whole(&p.with_clip_rect(r), kit, m, &sample, (r.center() - size * fit / 2.0).round(), fit);
}

/// Copia el aspecto de un elemento a todo el HUD.
pub fn copy_style(config: &mut Config, from: usize) {
    let style: Vec<(&'static str, Value)> = config.modules[from].settings.iter().filter(|s| s.style && s.name != "Escala").map(|s| (s.name, s.value)).collect();
    for m in config.modules.iter_mut().filter(|m| m.is_hud()) {
        for (name, value) in &style {
            m.set(name, *value);
        }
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
        assert_eq!(number(0.05, 0.05, "", 1.0), "0,05");
        assert_eq!(number(15.0, 1.0, "%", f32::MAX), "15 %");
    }

    #[test]
    fn style_can_be_copied_to_the_whole_hud() {
        let mut c = Config::default();
        c.module_mut("FPS").set("Fondo", Value::Bool(false));
        c.module_mut("FPS").set("Escala", Value::Float(2.0));
        copy_style(&mut c, 0);
        assert!(c.modules.iter().filter(|m| m.is_hud()).all(|m| !m.on("Fondo")));
        // El tamaño es de cada uno.
        assert_eq!(c.module("Teclas").float("Escala"), 1.0);
    }
}
