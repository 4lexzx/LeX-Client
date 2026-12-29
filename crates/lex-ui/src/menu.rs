//! El menú de LeX: módulos en tarjetas, sus ajustes en una hoja, perfiles y
//! opciones.

use egui::scroll_area::ScrollSource;
use egui::{Align2, Color32, CornerRadius, CursorIcon, Id, Painter, Rect, ScrollArea, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, pos2, vec2};
use lex_core::config::Profiles;
use lex_core::{Category, Config, Key};
use lex_cosmetics::catalog::Slot;

use crate::closet::{Closet, Dress};
use crate::home::{Go, Home, Launch, Order};
use crate::hud::HudData;
use crate::kit::{self, AMBER, BACK, CARD, CARD_HI, DIM, FAINT, GOLD, GREEN, HAIR, Kit, Look, RED, SIDE, SLATE, SMALL, TEXT, TITLE, WHITE, icon, mark, mix, module_icon, paint_color, plain, sign, strong, text, tint};
use crate::picker::{Picker, swatch};
use crate::sheet::{self, Sheet, panel};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    /// Solo en el launcher.
    Play,
    Modules,
    Cosmetics,
    /// Solo en el launcher.
    Skins,
    Profiles,
    /// Solo en el launcher.
    Speed,
    Settings,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Filter {
    All,
    Favorites,
    Only(Category),
}

/// Una comprobación del apartado «Estado».
#[derive(Clone, Debug)]
pub struct Check {
    pub name: &'static str,
    /// `None` = todavía no se sabe.
    pub ok: Option<bool>,
    pub detail: String,
}

/// Lo que el menú pide a quien lo aloja.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Close,
    /// Colocar el HUD, con un elemento ya elegido o sin él.
    EditHud(Option<usize>),
    /// Ha cambiado algo que hay que guardar.
    Changed,
    /// Ponerse un cosmético, o quitárselo.
    Wear(Slot, Option<usize>),
    /// Algo que solo sabe hacer el launcher.
    Order(Order),
}

pub struct Env<'a> {
    pub kit: &'a mut Kit,
    pub config: &'a mut Config,
    pub data: &'a HudData,
    pub profiles: &'a Profiles,
    pub checks: &'a [Check],
    /// Lo que llevas puesto.
    pub dress: &'a Dress,
    /// Dentro del juego (y no en el launcher).
    pub in_game: bool,
    /// Lo del launcher, si es él quien aloja el menú.
    pub launch: Option<&'a mut Launch>,
}

pub struct Menu {
    pub tab: Tab,
    pub filter: Filter,
    pub search: String,
    pub closet: Closet,
    home: Home,
    skins: crate::skins::Page,
    sheet: Option<Sheet>,
    /// La hoja está abierta (si no, se está yendo).
    open: bool,
    waiting: bool,
    picking: Option<Picker>,
    new_profile: String,
    confirm: Option<String>,
    profiles: Option<Vec<String>>,
    actions: Vec<Action>,
}

impl Default for Menu {
    fn default() -> Self {
        Menu { tab: Tab::Modules, filter: Filter::All, search: String::new(), closet: Closet::default(), home: Home::default(), skins: Default::default(), sheet: None, open: false, waiting: false, picking: None, new_profile: String::new(), confirm: None, profiles: None, actions: Vec::new() }
    }
}

fn normal(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            c => c,
        })
        .collect()
}

/// Módulos que tocan enseñar, con los que mejor encajan primero.
pub fn matching(config: &Config, filter: Filter, search: &str) -> Vec<usize> {
    let wanted = normal(search.trim());
    let mut out: Vec<(u8, usize)> = config
        .modules
        .iter()
        .enumerate()
        .filter_map(|(i, m)| {
            if wanted.is_empty() {
                let shown = match filter {
                    Filter::All => true,
                    Filter::Favorites => m.favorite,
                    Filter::Only(c) => m.category == c,
                };
                return shown.then_some((0, i));
            }
            // Al buscar se mira en todas las categorías.
            let label = normal(m.label);
            let rank = if label.starts_with(&wanted) {
                0
            } else if label.contains(&wanted) {
                1
            } else if normal(m.search).contains(&wanted) || normal(m.id).contains(&wanted) {
                2
            } else if normal(m.help).contains(&wanted) {
                3
            } else {
                return None;
            };
            Some((rank, i))
        })
        .collect();
    out.sort();
    out.into_iter().map(|(_, i)| i).collect()
}

const ROUND: f32 = 16.0;
/// Alto del pie de una tarjeta.
const FOOT: f32 = 34.0;
/// Ancho de la barra lateral, abierta y recogida.
const WIDE: f32 = 212.0;
const NARROW: f32 = 60.0;
/// Lo menos que puede medir el menú para que quepa todo.
pub const LEAST: Vec2 = vec2(760.0, 460.0);

/// «32 capas», «35 para la cabeza».
fn how_many(slot: Slot, n: usize) -> String {
    match slot {
        Slot::Head => format!("{n} para la cabeza"),
        Slot::Body => format!("{n} para el cuerpo"),
        _ => format!("{n} {}", slot.name().to_lowercase()),
    }
}

/// Una fila de la barra lateral.
enum Row {
    Title(&'static str),
    Go(Tab, Filter, char, &'static str, Color32),
}

impl Menu {
    /// Una vuelta atrás: cierra lo que esté encima. `false` si ya no queda nada.
    pub fn back(&mut self) -> bool {
        if std::mem::take(&mut self.waiting) || self.picking.take().is_some() || self.confirm.take().is_some() {
            return true;
        }
        if self.open {
            if !self.sheet.as_mut().is_some_and(Sheet::back) {
                self.open = false;
            }
            return true;
        }
        if !self.search.is_empty() {
            self.search.clear();
            return true;
        }
        false
    }

    /// Abre los ajustes de un módulo.
    pub fn open(&mut self, module: usize) {
        self.tab = Tab::Modules;
        self.sheet = Some(Sheet::new(module));
        self.open = true;
    }

    /// Dibuja el menú. `t` va de 0 a 1 mientras se abre.
    pub fn show(&mut self, ui: &mut Ui, env: &mut Env, t: f32) -> Vec<Action> {
        env.kit.capturing = false;
        env.kit.accent = paint_color(env.config.theme.accent);
        env.kit.animations = env.config.theme.animations;
        env.kit.tiles = env.config.theme.tiles;
        let screen = ui.max_rect();
        let ease = 1.0 - (1.0 - t).powi(3);
        if env.config.theme.dim && env.in_game {
            ui.painter().rect_filled(screen, 0.0, Color32::from_black_alpha((130.0 * ease) as u8));
        }
        let size = if env.in_game { vec2(1088.0, 668.0).min(screen.size() - Vec2::splat(24.0)) } else { screen.size() };
        let r = Rect::from_center_size(screen.center() + vec2(0.0, (1.0 - ease) * 16.0), size);
        let r = Rect::from_min_size(r.min.round(), size.floor());
        let round = if env.in_game { ROUND } else { 0.0 };
        let mut ui = ui.new_child(UiBuilder::new().max_rect(r).id_salt("lex-menu"));
        ui.set_opacity(ease);
        let p = ui.painter();
        if env.in_game {
            p.add(kit::shadow(48, 0.55).as_shape(r, round));
        }
        p.rect_filled(r, round, BACK);
        // Minimizada, o muy encogida: ahí no cabe nada.
        if size.x < LEAST.x || size.y < LEAST.y {
            return Vec::new();
        }
        let wide = env.kit.ease(&ui, ui.scope_id().with("plegada"), !env.config.theme.compact, 0.18);
        let side = Rect::from_min_size(r.min, vec2((NARROW + (WIDE - NARROW) * wide).round(), r.height()));
        p.rect_filled(side, CornerRadius { nw: round as u8, sw: round as u8, ne: 0, se: 0 }, SIDE);
        p.vline(side.right(), r.y_range(), Stroke::new(1.0, HAIR));
        let top = Rect::from_min_max(side.right_top(), pos2(r.right(), r.top() + 64.0));
        let body = Rect::from_min_max(top.left_bottom(), r.max);
        if env.launch.is_some() {
            // Por arriba se arrastra la ventana; lo que va encima manda más.
            let bar = Rect::from_min_max(r.min, top.max);
            let grip = ui.interact(bar, ui.scope_id().with("asa"), Sense::click_and_drag());
            if grip.double_clicked() {
                self.actions.push(Action::Order(Order::Maximize));
            } else if grip.drag_started() {
                self.actions.push(Action::Order(Order::Drag));
            }
        }
        self.sidebar(&mut ui, env, side, wide);
        if let (Tab::Play, Some(launch)) = (self.tab, env.launch.as_deref()) {
            let all = Rect::from_min_max(top.min, r.max);
            match self.home.play(&mut ui, env.kit, env.config, env.dress, launch, all) {
                Some(Go::Order(o)) => self.actions.push(Action::Order(o)),
                Some(Go::Speed) => self.tab = Tab::Speed,
                Some(Go::Skins) => self.tab = Tab::Skins,
                Some(Go::Closet(slot)) => {
                    self.tab = Tab::Cosmetics;
                    self.closet.turn_to(slot);
                }
                None => {}
            }
        }
        self.header(&mut ui, env, top);
        match self.tab {
            Tab::Play => {}
            Tab::Speed => {
                if let Some(o) = env.launch.as_deref().and_then(|l| self.home.speed(&mut ui, env.kit, l, body)) {
                    self.actions.push(Action::Order(o));
                }
            }
            Tab::Modules => self.grid(&mut ui, env, body),
            Tab::Cosmetics => {
                if let Some((slot, on)) = self.closet.show(&mut ui, env.kit, env.dress, &self.search, body) {
                    self.actions.push(Action::Wear(slot, on));
                }
            }
            Tab::Skins => {
                if let Some(o) = env.launch.as_deref().and_then(|l| self.skins.show(&mut ui, env.kit, env.dress, &l.skins, body)) {
                    self.actions.push(Action::Order(o));
                }
            }
            Tab::Profiles => self.profile_page(&mut ui, env, body),
            Tab::Settings => self.settings_page(&mut ui, env, body),
        }
        self.show_sheet(&mut ui, env, r, round);
        self.pick_accent(&mut ui, env);
        if env.in_game {
            ui.painter().rect_stroke(r, round, Stroke::new(1.0, HAIR), StrokeKind::Inside);
        }
        env.kit.show_tip(ui.ctx());
        std::mem::take(&mut self.actions)
    }

    fn changed(&mut self) {
        if !self.actions.contains(&Action::Changed) {
            self.actions.push(Action::Changed);
        }
    }

    /// La barra lateral: las categorías, las demás páginas y colocar el HUD.
    /// `open` va de 0 (recogida, solo iconos) a 1.
    fn sidebar(&mut self, ui: &mut Ui, env: &mut Env, r: Rect, open: f32) {
        let mut ui = ui.new_child(UiBuilder::new().max_rect(r).id_salt("barra"));
        ui.set_clip_rect(r.intersect(ui.clip_rect()));
        let ui = &mut ui;
        let words = kit::smooth((open - 0.35) / 0.65);
        let middle = r.left() + NARROW / 2.0;
        let p = ui.painter();
        env.kit.badge(p, Rect::from_center_size(pos2(middle, r.top() + 34.0), Vec2::splat(36.0)), 1.0);
        if words > 0.0 {
            kit::brand(p, pos2(r.left() + 60.0, r.top() + 34.0), 15.5, WHITE.gamma_multiply(words), mix(env.kit.accent, WHITE, 0.15).gamma_multiply(words));
        }

        let mut rows: Vec<Row> = Vec::new();
        if env.launch.is_some() {
            rows.push(Row::Go(Tab::Play, Filter::All, sign::PLAY, "Jugar", SLATE));
        }
        rows.extend([Row::Title("MÓDULOS"), Row::Go(Tab::Modules, Filter::All, sign::GRID, "Todos", SLATE), Row::Go(Tab::Modules, Filter::Favorites, sign::STAR, "Favoritos", AMBER)]);
        rows.extend(Category::ALL.map(|c| {
            let (sign, tone) = kit::category_look(c);
            Row::Go(Tab::Modules, Filter::Only(c), sign, c.label(), tone)
        }));
        rows.push(Row::Title("LEX"));
        rows.push(Row::Go(Tab::Cosmetics, Filter::All, sign::HANGER, "Cosméticos", SLATE));
        if env.launch.is_some() {
            rows.push(Row::Go(Tab::Skins, Filter::All, sign::PERSON, "Skins", SLATE));
        }
        rows.push(Row::Go(Tab::Profiles, Filter::All, sign::USER, "Perfiles", SLATE));
        if env.launch.is_some() {
            rows.push(Row::Go(Tab::Speed, Filter::All, sign::ROCKET, "Más FPS", SLATE));
        }
        rows.push(Row::Go(Tab::Settings, Filter::All, sign::GEAR, "Ajustes", SLATE));

        let mut y = r.top() + 68.0;
        let mut places = Vec::new();
        for row in &rows {
            let h = if matches!(row, Row::Title(_)) { 30.0 } else { 38.0 };
            places.push(Rect::from_min_size(pos2(r.left() + 10.0, y), vec2(r.width() - 20.0, h)));
            y += h;
        }
        let now = (self.tab, self.filter, self.search.is_empty());
        let here = |row: &Row| matches!(row, Row::Go(tab, filter, ..) if *tab == now.0 && (*tab != Tab::Modules || (*filter == now.1 && now.2)));
        // La marca de dónde estás se desliza de una a otra.
        if let Some(n) = rows.iter().position(here) {
            let y = ui.ctx().animate_value_with_time(ui.scope_id().with("aqui"), places[n].top() - r.top(), env.kit.time(0.14)) + r.top();
            let b = Rect::from_min_size(pos2(places[n].left(), y + 1.0), vec2(places[n].width(), 36.0));
            ui.painter().rect_filled(b, 10.0, Color32::from_white_alpha(17));
        }
        for (i, (row, at)) in rows.iter().zip(&places).enumerate() {
            let (tab, filter, s, name, tone) = match row {
                Row::Title(name) => {
                    let p = ui.painter();
                    if words > 0.0 {
                        text(p, pos2(at.left() + 12.0, at.bottom() - 9.0), Align2::LEFT_CENTER, name, strong(10.5), FAINT.gamma_multiply(words));
                    }
                    if words < 1.0 {
                        p.hline(middle - 10.0..=middle + 10.0, at.bottom() - 9.0, Stroke::new(1.0, Color32::from_white_alpha((28.0 * (1.0 - words)) as u8)));
                    }
                    continue;
                }
                Row::Go(tab, filter, s, name, tone) => (*tab, *filter, *s, *name, *tone),
            };
            let b = at.shrink2(vec2(0.0, 1.0));
            let id = ui.scope_id().with(("fila", i));
            let response = ui.interact(b, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let on = here(row);
            let hot = env.kit.hover(ui, id, response.hovered());
            let p = ui.painter();
            if !on {
                p.rect_filled(b, 10.0, Color32::from_white_alpha((12.0 * hot) as u8));
            }
            env.kit.emblem(p, Rect::from_center_size(pos2(middle, b.center().y), Vec2::splat(26.0)), s, tone, if on { 1.0 } else { 0.0 }, hot * 1.6);
            if words > 0.0 {
                let ink = if on { WHITE } else { mix(DIM, WHITE, hot) }.gamma_multiply(words);
                text(p, pos2(r.left() + 58.0, b.center().y), Align2::LEFT_CENTER, name, if on { strong(13.5) } else { plain(13.5) }, ink);
                if tab == Tab::Modules {
                    let n = matching(env.config, filter, "").len().to_string();
                    text(p, pos2(b.right() - 12.0, b.center().y), Align2::RIGHT_CENTER, &n, plain(11.5), FAINT.gamma_multiply(words));
                }
            } else if response.hovered() {
                env.kit.tip(b, name);
            }
            if response.clicked() {
                (self.tab, self.filter) = (tab, filter);
                self.search.clear();
                self.leave_page();
            }
        }
        if env.in_game {
            let b = Rect::from_min_size(pos2(r.left() + 10.0, r.bottom() - 52.0), vec2(r.width() - 20.0, 40.0));
            let name = if open > 0.7 { "Editar HUD" } else { "" };
            if env.kit.button(ui, b, "colocar", Some(sign::MOVE), name, Look::Main).clicked() {
                self.actions.push(Action::EditHud(None));
            }
            if name.is_empty() && ui.rect_contains_pointer(b) {
                env.kit.tip(b, "Editar HUD");
            }
        }
        if words > 0.0 {
            let version = concat!("Versión ", env!("CARGO_PKG_VERSION"));
            text(ui.painter(), pos2(r.center().x, r.bottom() - if env.in_game { 68.0 } else { 24.0 }), Align2::CENTER_CENTER, version, plain(11.0), FAINT.gamma_multiply(words));
        }
    }

    /// Al cambiar de página se cierra lo que hubiera abierto.
    fn leave_page(&mut self) {
        self.open = false;
        self.waiting = false;
        self.picking = None;
        self.confirm = None;
        self.profiles = None;
    }

    fn header(&mut self, ui: &mut Ui, env: &mut Env, r: Rect) {
        let y = r.center().y;
        let fold = Rect::from_min_size(pos2(r.left() + 14.0, y - 16.0), Vec2::splat(32.0));
        let compact = env.config.theme.compact;
        let folding = env.kit.button(ui, fold, "plegar", Some(sign::SIDEBAR), "", Look::Ghost);
        if folding.hovered() {
            env.kit.tip(fold, if compact { "Abrir la barra lateral" } else { "Recoger la barra lateral" });
        }
        if folding.clicked() {
            env.config.theme.compact = !compact;
            self.changed();
        }
        let mut right = r.right() - 16.0;
        if env.in_game {
            let b = Rect::from_min_size(pos2(right - 32.0, y - 16.0), Vec2::splat(32.0));
            if env.kit.button(ui, b, "cerrar", Some(sign::CLOSE), "", Look::Ghost).clicked() {
                self.actions.push(Action::Close);
            }
            right = b.left() - 8.0;
        }
        if let Some(launch) = env.launch.as_deref() {
            // Los botones de la ventana.
            let whole = if launch.maximized { sign::STACKED } else { sign::SQUARE };
            if self.tab == Tab::Play {
                // Sobre el paisaje también tienen que verse.
                let back = Rect::from_min_max(pos2(right - 104.0, y - 18.0), pos2(right + 4.0, y + 18.0));
                ui.painter().rect_filled(back, 11.0, Color32::from_black_alpha(110));
            }
            for (id, sign, order) in [("cerrar", sign::CLOSE, Order::Close), ("agrandar", whole, Order::Maximize), ("minimizar", sign::MINUS, Order::Minimize)] {
                let b = Rect::from_min_size(pos2(right - 32.0, y - 16.0), Vec2::splat(32.0));
                if env.kit.button(ui, b, id, Some(sign), "", Look::Ghost).clicked() {
                    self.actions.push(Action::Order(order));
                }
                right = b.left() - 2.0;
            }
            right -= 10.0;
        }
        if self.tab == Tab::Play {
            return;
        }
        let name = match (self.tab, self.filter) {
            (Tab::Cosmetics, _) => "Cosméticos",
            (Tab::Skins, _) => "Skins",
            (Tab::Profiles, _) => "Perfiles",
            (Tab::Speed, _) => "Más FPS",
            (Tab::Settings, _) => "Ajustes",
            _ if !self.search.is_empty() => "Buscar",
            (_, Filter::All) => "Todos los módulos",
            (_, Filter::Favorites) => "Favoritos",
            (_, Filter::Only(c)) => c.label(),
        };
        let end = text(ui.painter(), pos2(fold.right() + 10.0, y), Align2::LEFT_CENTER, name, strong(TITLE), WHITE).right();
        let field = Rect::from_min_size(pos2(right - 220.0, y - 17.0), vec2(220.0, 34.0));
        if self.tab == Tab::Cosmetics {
            text(ui.painter(), pos2(end + 12.0, y + 1.0), Align2::LEFT_CENTER, &how_many(self.closet.slot, self.closet.count()), plain(TEXT), FAINT);
            env.kit.field(ui, field, "buscar", &mut self.search, "Buscar cosmético", Some(sign::SEARCH));
        }
        if self.tab != Tab::Modules {
            return;
        }
        let list = matching(env.config, self.filter, &self.search);
        let on = list.iter().filter(|i| env.config.modules[**i].enabled).count();
        if !list.is_empty() {
            text(ui.painter(), pos2(end + 12.0, y + 1.0), Align2::LEFT_CENTER, &format!("{on} de {} activados", list.len()), plain(TEXT), FAINT);
        }
        env.kit.field(ui, field, "buscar", &mut self.search, "Buscar módulo", Some(sign::SEARCH));
    }

    fn grid(&mut self, ui: &mut Ui, env: &mut Env, r: Rect) {
        let list = matching(env.config, self.filter, &self.search);
        if list.is_empty() {
            let message = if self.search.is_empty() { "Marca módulos con la estrella para tenerlos aquí" } else { "Ningún módulo se llama así" };
            text(ui.painter(), r.center() - vec2(0.0, 24.0), Align2::CENTER_CENTER, message, plain(14.0), FAINT);
            return;
        }
        let area = Rect::from_min_max(r.min + vec2(20.0, 0.0), r.max);
        let mut child = ui.new_child(UiBuilder::new().max_rect(area).id_salt("cuadro-tarjetas"));
        let source = if self.open { ScrollSource::NONE } else { ScrollSource::ALL };
        ScrollArea::vertical().auto_shrink(false).scroll_source(source).id_salt("tarjetas").show(&mut child, |ui| {
            let gap = 12.0;
            let width = area.width() - 20.0;
            let columns = ((width + gap) / (150.0 + gap)).floor().max(1.0);
            let w = ((width - gap * (columns - 1.0)) / columns).floor();
            let h = 134.0;
            // Viéndolos todos, cada categoría va junta y con su nombre.
            let split = self.filter == Filter::All && self.search.trim().is_empty();
            let groups: Vec<(Option<Category>, Vec<usize>)> = if split { Category::ALL.map(|c| (Some(c), list.iter().copied().filter(|i| env.config.modules[*i].category == c).collect())).into() } else { vec![(None, list.clone())] };
            for (category, group) in groups {
                let head = if category.is_some() { 32.0 } else { 2.0 };
                let rows = group.len().div_ceil(columns as usize) as f32;
                let (_, space) = ui.allocate_space(vec2(width, head + rows * (h + gap) + 4.0));
                if let Some(c) = category {
                    let on = group.iter().filter(|i| env.config.modules[**i].enabled).count();
                    let end = text(ui.painter(), space.min + vec2(2.0, 13.0), Align2::LEFT_CENTER, c.label(), strong(14.0), WHITE).right();
                    text(ui.painter(), pos2(end + 8.0, space.top() + 13.5), Align2::LEFT_CENTER, &format!("{on} de {}", group.len()), plain(SMALL), FAINT);
                }
                for (n, i) in group.into_iter().enumerate() {
                    let (column, row) = ((n % columns as usize) as f32, (n / columns as usize) as f32);
                    let card = Rect::from_min_size(space.min + vec2(column * (w + gap), head + row * (h + gap)), vec2(w, h));
                    if ui.is_rect_visible(card) {
                        self.card(ui, env, card, i);
                    }
                }
            }
        });
        // Las tarjetas se pierden con suavidad abajo.
        let clear = Color32::from_rgba_unmultiplied(BACK.r(), BACK.g(), BACK.b(), 0);
        let fade = Rect::from_min_max(pos2(r.left() + 1.0, r.bottom() - 36.0), r.max - vec2(10.0, 0.0));
        kit::gradient(ui.painter(), fade, [clear, clear, BACK, BACK]);
    }

    /// Una tarjeta: clic para encender o apagar, engranaje o clic derecho para
    /// sus ajustes.
    fn card(&mut self, ui: &mut Ui, env: &mut Env, r: Rect, i: usize) {
        let id = ui.scope_id().with(("tarjeta", i));
        let response = ui.interact(r, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let over = ui.rect_contains_pointer(r) && !self.open;
        let hot = env.kit.hover(ui, id, over);
        let m = &mut env.config.modules[i];
        let on = env.kit.ease(ui, id.with("encendido"), m.enabled, 0.16);
        let p = ui.painter();
        // Todas iguales: icono blanco y pie verde si está puesta, y gris si no.
        p.rect_filled(r, 14.0, mix(CARD, CARD_HI, hot));
        let foot = Rect::from_min_max(pos2(r.left(), r.bottom() - FOOT), r.max);
        let round = CornerRadius { nw: 0, ne: 0, sw: 14, se: 14 };
        p.rect_filled(foot, round, mix(Color32::from_black_alpha(56), tint(GREEN, 0.15), on));
        p.rect_stroke(r, 14.0, Stroke::new(1.0, mix(HAIR, Color32::from_white_alpha(34), hot)), StrokeKind::Inside);
        let tile = Rect::from_center_size(pos2(r.center().x, r.top() + 38.0), Vec2::splat(44.0));
        env.kit.emblem(p, tile, module_icon(m.id), kit::category_look(m.category).1, on, hot);
        text(p, pos2(r.center().x, r.top() + 78.0), Align2::CENTER_CENTER, m.label, strong(13.0), mix(DIM, WHITE, on.max(hot)));

        let gear = Rect::from_min_max(pos2(foot.right() - 38.0, foot.top()), foot.max);
        p.vline(gear.left(), foot.y_range().shrink(9.0), Stroke::new(1.0, Color32::from_white_alpha(22)));
        let middle = pos2((foot.left() + gear.left()) / 2.0, foot.center().y);
        let g = p.layout_no_wrap(if m.enabled { "Activado" } else { "Desactivado" }.into(), strong(SMALL), mix(DIM, mix(GREEN, WHITE, 0.25), on));
        let left = middle.x - (g.size().x + 14.0) / 2.0;
        p.circle_filled(pos2(left + 3.5, middle.y), 3.5, mix(mix(RED, Color32::BLACK, 0.08), GREEN, on));
        p.galley(pos2(left + 14.0, middle.y - g.size().y / 2.0).round(), g, WHITE);

        // La estrella sale al pasar por encima.
        let star = Rect::from_center_size(pos2(r.right() - 17.0, r.top() + 17.0), Vec2::splat(24.0));
        let mut starred = false;
        if m.favorite || hot > 0.0 {
            let s = ui.interact(star, id.with("estrella"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let tone = if m.favorite { GOLD } else { mix(FAINT, GOLD, if s.hovered() { 1.0 } else { 0.0 }).gamma_multiply(hot) };
            icon(ui.painter(), star.center(), 14.0, sign::STAR, tone);
            if s.clicked() {
                m.favorite = !m.favorite;
                starred = true;
            }
            if s.hovered() {
                env.kit.tip(star, if m.favorite { "Quitar de favoritos" } else { "Añadir a favoritos" });
            }
        }
        let settings = ui.interact(gear, id.with("ajustes"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let lit = env.kit.hover(ui, id.with("ajustes"), settings.hovered());
        mark(ui.painter(), gear.center(), 15.0, sign::GEAR, mix(mix(FAINT, DIM, on), WHITE, lit));
        if settings.hovered() {
            env.kit.tip(gear, "Ajustes");
        } else if response.hovered() {
            env.kit.tip(r, m.help);
        }
        if response.clicked() {
            m.enabled = !m.enabled;
        }
        if starred || response.clicked() {
            self.changed();
        }
        if settings.clicked() || response.secondary_clicked() {
            self.open(i);
        }
    }

    /// La hoja de ajustes, que entra desde la derecha.
    fn show_sheet(&mut self, ui: &mut Ui, env: &mut Env, r: Rect, round: f32) {
        let t = ui.ctx().animate_bool_with_time(ui.scope_id().with("hoja"), self.open, env.kit.time(0.18));
        if t <= 0.0 && !self.open {
            self.sheet = None;
        }
        let Some(sheet) = &mut self.sheet else { return };
        let ease = 1.0 - (1.0 - t).powi(3);
        let veil = ui.interact(r, ui.scope_id().with("velo"), Sense::click_and_drag());
        ui.painter().rect_filled(r, round, Color32::from_black_alpha((125.0 * ease) as u8));
        let w = sheet::width(&env.config.modules[sheet.module]).min(r.width() - 40.0);
        let at = Rect::from_min_size(pos2(r.right() - w * ease, r.top()), vec2(w, r.height()));
        let mut ui = ui.new_child(UiBuilder::new().max_rect(at).id_salt("hoja"));
        ui.set_clip_rect(r);
        ui.interact(at, ui.scope_id().with("fondo"), Sense::click_and_drag());
        ui.painter().rect_filled(at, CornerRadius { ne: round as u8, se: round as u8, nw: 0, sw: 0 }, SIDE);
        ui.painter().vline(at.left(), at.y_range(), Stroke::new(1.0, HAIR));
        let out = sheet.show(&mut ui, env.kit, env.config, env.data.time, at, true);
        let module = sheet.module;
        if out.close || (veil.clicked() && !sheet.back()) {
            self.open = false;
        }
        if out.changed {
            self.changed();
        }
        if out.place {
            self.open = false;
            self.actions.push(Action::EditHud(Some(module)));
        }
    }

    fn profile_page(&mut self, ui: &mut Ui, env: &mut Env, r: Rect) {
        let names = self.profiles.get_or_insert_with(|| env.profiles.list()).clone();
        let w = 620.0f32.min(r.width() - 48.0);
        let left = r.left() + 24.0;
        kit::paragraph(ui.painter(), pos2(left, r.top()), w, "Guarda cómo tienes LeX ahora y vuelve a ello con un clic. Por ejemplo, uno para PvP y otro para construir.", TEXT, DIM);
        let field = Rect::from_min_size(pos2(left, r.top() + 48.0), vec2(w - 156.0, 38.0));
        let response = env.kit.field(ui, field, "perfil", &mut self.new_profile, "Nombre del perfil", None);
        let enter = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let ready = !self.new_profile.trim().is_empty();
        let save = Rect::from_min_size(pos2(field.right() + 8.0, field.top()), vec2(148.0, 38.0));
        let clicked = env.kit.button(ui, save, "guardar", Some(sign::PLUS), "Guardar actual", if ready { Look::Main } else { Look::Soft }).clicked();
        if (clicked || enter) && ready {
            let name = self.new_profile.trim().to_string();
            if env.profiles.save(&name, env.config).is_ok() {
                env.config.profile = name;
                self.new_profile.clear();
                self.profiles = None;
                self.changed();
            }
        }
        let list = Rect::from_min_max(pos2(left, field.bottom() + 18.0), pos2(left + w + 14.0, r.bottom()));
        let mut child = ui.new_child(UiBuilder::new().max_rect(list).id_salt("perfiles"));
        ScrollArea::vertical().auto_shrink(false).id_salt("perfiles").show(&mut child, |ui| {
            for name in &names {
                let (_, row) = ui.allocate_space(vec2(w, 64.0));
                let b = Rect::from_min_size(row.min, vec2(w, 56.0));
                let current = *name == env.config.profile;
                let p = ui.painter();
                p.rect(b, 12.0, CARD, Stroke::new(1.0, if current { tint(env.kit.accent, 0.5) } else { HAIR }), StrokeKind::Inside);
                icon(p, pos2(b.left() + 26.0, b.center().y), 20.0, sign::USER, if current { env.kit.accent } else { FAINT });
                let end = text(p, pos2(b.left() + 48.0, b.center().y), Align2::LEFT_CENTER, name, strong(14.0), WHITE).right();
                if current {
                    text(p, pos2(end + 12.0, b.center().y), Align2::LEFT_CENTER, "En uso", plain(SMALL), env.kit.accent);
                }
                let mut x = b.right() - 12.0;
                let mut place = |w: f32| {
                    x -= w;
                    let r = Rect::from_min_size(pos2(x, b.center().y - 16.0), vec2(w, 32.0));
                    x -= 6.0;
                    r
                };
                let sure = self.confirm.as_deref() == Some(name);
                let (sign, label, look, width) = if sure { (None, "¿Borrar?", Look::Danger, 88.0) } else { (Some(sign::TRASH), "", Look::Ghost, 32.0) };
                if env.kit.button(ui, place(width), ("borrar", name), sign, label, look).clicked() {
                    if sure {
                        _ = env.profiles.remove(name);
                        self.confirm = None;
                        self.profiles = None;
                    } else {
                        self.confirm = Some(name.clone());
                    }
                }
                let at = place(32.0);
                let update = env.kit.button(ui, at, ("actualizar", name), Some(sign::SAVE), "", Look::Ghost);
                if update.hovered() {
                    env.kit.tip(at, "Guardar aquí cómo tienes LeX ahora");
                }
                if update.clicked() && env.profiles.save(name, env.config).is_ok() {
                    env.config.profile = name.clone();
                    self.changed();
                }
                if env.kit.button(ui, place(72.0), ("usar", name), None, "Usar", Look::Soft).clicked() && env.profiles.load(name, env.config) {
                    self.changed();
                }
            }
        });
    }

    fn settings_page(&mut self, ui: &mut Ui, env: &mut Env, r: Rect) {
        let w = ((r.width() - 24.0 * 2.0 - 20.0) / 2.0).min(430.0);
        let column = |x: f32| Rect::from_min_max(pos2(r.left() + 24.0 + x, r.top()), pos2(r.left() + 24.0 + x + w, r.bottom()));
        // Los recuadros dejan su propio margen a la izquierda.
        let shift = vec2(-16.0, 0.0);
        let mut child = ui.new_child(UiBuilder::new().max_rect(column(0.0).translate(shift)).id_salt("opciones"));
        let left = &mut child;
        let theme = env.config.theme;
        let mut new = theme;
        let line = |ui: &Ui, at: Rect, i: usize, name: &str| {
            let row = Rect::from_min_size(at.min + vec2(14.0, i as f32 * 48.0), vec2(w - 28.0, 48.0));
            text(ui.painter(), row.left_center(), Align2::LEFT_CENTER, name, plain(TEXT), WHITE);
            row
        };
        title(left, "Menú", w);
        let at = panel(left, w, &[48.0; 7]);
        let row = line(left, at, 0, "Tecla del menú");
        let mut key: Key = new.menu_key;
        let mut waiting = self.waiting;
        if env.kit.key(left, row.right_center() - vec2(0.0, 1.0), "tecla-menu", &mut key, &mut waiting) && key.is_set() {
            new.menu_key = key;
        }
        self.waiting = waiting;
        let row = line(left, at, 1, "Color de LeX");
        if let Some(at) = swatch(left, env.kit, row.right_center(), "acento", new.accent) {
            self.picking = Some(Picker::new(new.accent, at));
        }
        let row = line(left, at, 2, "Tamaño del menú");
        let sizes = [0.0, 0.85, 1.0, 1.25, 1.5];
        let mut size = sizes.iter().position(|s| *s == new.scale).unwrap_or(0);
        if env.kit.choice(left, Rect::from_min_size(row.right_center() - vec2(140.0, 15.0), vec2(140.0, 30.0)), "tamaño", &mut size, &["Automático", "Pequeño", "Normal", "Grande", "Muy grande"]) {
            new.scale = sizes[size];
        }
        let row = line(left, at, 3, "Animaciones");
        env.kit.switch(left, row.right_center(), "animaciones", &mut new.animations);
        let row = line(left, at, 4, "Oscurecer el juego detrás");
        env.kit.switch(left, row.right_center(), "oscurecer", &mut new.dim);
        let row = line(left, at, 5, "Recordar la tecla al entrar en un mundo");
        env.kit.switch(left, row.right_center(), "recordar", &mut new.welcome);
        let row = line(left, at, 6, "Iconos sobre el color de su categoría");
        env.kit.switch(left, row.right_center(), "fondos", &mut new.tiles);

        title(left, "Servidores con sus propios paquetes", w);
        let at = panel(left, w, &[48.0]);
        let row = line(left, at, 0, "Tus otros paquetes");
        let mut own = new.own_packs as usize;
        if env.kit.choice(left, Rect::from_min_size(row.right_center() - vec2(180.0, 15.0), vec2(180.0, 30.0)), "paquetes", &mut own, &["Solo los necesarios", "Debajo del servidor", "Encima del servidor"]) {
            new.own_packs = own as u8;
        }
        let (_, note) = left.allocate_space(vec2(w, 60.0));
        kit::paragraph(left.painter(), note.min + vec2(18.0, 0.0), w - 8.0, "LeX siempre se pone por encima de los paquetes del servidor, aunque sean obligatorios. Esto decide qué pasa con los demás paquetes que tengas.", SMALL, FAINT);
        if new != theme {
            env.config.theme = new;
            self.changed();
        }

        let mut child = ui.new_child(UiBuilder::new().max_rect(column(w + 20.0).translate(shift)).id_salt("estado"));
        let right = &mut child;
        if let Some(launch) = env.launch.as_deref_mut() {
            title(right, "Launcher", w);
            let at = panel(right, w, &[48.0, 48.0, 64.0]);
            let row = line(right, at, 0, "Al abrirse el juego");
            if env.kit.choice(right, Rect::from_min_size(row.right_center() - vec2(150.0, 15.0), vec2(150.0, 30.0)), "despues", &mut launch.after, &["Se minimiza", "Se cierra", "Se queda igual"]) {
                self.actions.push(Action::Order(Order::Options));
            }
            let row = line(right, at, 1, "Carpeta de LeX");
            if env.kit.button(right, Rect::from_min_size(row.right_center() - vec2(94.0, 15.0), vec2(94.0, 30.0)), "carpeta", Some(sign::FOLDER), "Abrir", Look::Soft).clicked() {
                self.actions.push(Action::Order(Order::Folder));
            }
            let row = Rect::from_min_size(at.min + vec2(14.0, 96.0), vec2(w - 28.0, 64.0));
            let p = right.painter();
            text(p, row.min + vec2(0.0, 14.0), Align2::LEFT_TOP, "Quitar LeX de Minecraft", plain(TEXT), WHITE);
            text(p, row.min + vec2(0.0, 34.0), Align2::LEFT_TOP, "Lo deja como estaba. Tus ajustes no se borran.", plain(SMALL), FAINT);
            let sure = self.confirm.as_deref() == Some("quitar");
            let (label, look) = if sure { ("¿Seguro?", Look::Danger) } else { ("Quitar", Look::Soft) };
            if env.kit.button(right, Rect::from_min_size(row.right_center() - vec2(94.0, 15.0), vec2(94.0, 30.0)), "quitar", None, label, look).clicked() {
                self.confirm = if sure { None } else { Some("quitar".into()) };
                if sure {
                    self.actions.push(Action::Order(Order::Remove));
                }
            }
        }
        title(right, "Estado", w);
        if env.checks.is_empty() {
            let (_, note) = right.allocate_space(vec2(w, 40.0));
            kit::paragraph(right.painter(), note.min + vec2(18.0, 0.0), w - 8.0, "Entra al juego con LeX para ver si todo funciona.", SMALL, FAINT);
            return;
        }
        let at = panel(right, w, &vec![56.0; env.checks.len()]);
        for (i, c) in env.checks.iter().enumerate() {
            let row = Rect::from_min_size(at.min + vec2(0.0, i as f32 * 56.0), vec2(w, 56.0));
            let (s, tone) = match c.ok {
                Some(true) => (sign::CHECK, GREEN),
                Some(false) => (sign::CLOSE, RED),
                None => (sign::WARNING, GOLD),
            };
            let p = right.painter();
            let dot = pos2(row.left() + 28.0, row.center().y);
            p.circle_filled(dot, 13.0, tint(tone, 0.15));
            mark(p, dot, 13.0, s, tone);
            text(p, row.min + vec2(52.0, 12.0), Align2::LEFT_TOP, c.name, strong(TEXT), WHITE);
            text(&p.with_clip_rect(row.shrink2(vec2(12.0, 0.0))), row.min + vec2(52.0, 31.0), Align2::LEFT_TOP, &c.detail, plain(SMALL), FAINT);
        }
    }

    fn pick_accent(&mut self, ui: &mut Ui, env: &mut Env) {
        let Some(picker) = &mut self.picking else { return };
        let open = picker.show(ui, env.kit, Id::unique("lex-acento"), false);
        let color = picker.color().with_alpha(255);
        if color != env.config.theme.accent {
            env.config.theme.accent = color;
            self.changed();
        }
        if !open {
            self.picking = None;
        }
    }
}

fn title(ui: &mut Ui, name: &str, w: f32) {
    let (_, r) = ui.allocate_space(vec2(w, 28.0));
    text(ui.painter(), pos2(r.left() + 18.0, r.bottom() - 7.0), Align2::LEFT_BOTTOM, name, strong(SMALL), FAINT);
}

/// Aviso corto arriba a la derecha («Zoom activado»). `alpha` de 0 a 1.
pub fn toast(p: &Painter, screen: Rect, message: &str, on: bool, alpha: f32) {
    let g = p.layout_no_wrap(message.into(), strong(TEXT), WHITE);
    let size = vec2(g.size().x + 50.0, 36.0);
    let at = pos2(screen.right() - (size.x + 14.0) * kit::smooth(alpha), screen.top() + 14.0).round();
    let r = Rect::from_min_size(at, size);
    let tone = if on { GREEN } else { RED };
    p.rect(r, 11.0, Color32::from_rgba_unmultiplied(BACK.r(), BACK.g(), BACK.b(), 235).gamma_multiply(alpha), Stroke::new(1.0, HAIR.gamma_multiply(alpha)), StrokeKind::Inside);
    mark(p, pos2(r.left() + 21.0, r.center().y), 14.0, if on { sign::CHECK } else { sign::CLOSE }, tone.gamma_multiply(alpha));
    p.galley_with_override_text_color(pos2(r.left() + 36.0, r.center().y - g.size().y / 2.0).round(), g, WHITE.gamma_multiply(alpha));
}

/// Al entrar en un mundo: con qué tecla se abre LeX. Arriba a la derecha, donde
/// no tapa nada. `alpha` de 0 a 1.
pub fn welcome(p: &Painter, kit: &Kit, screen: Rect, key: &str, alpha: f32) {
    let mut p = p.clone();
    p.multiply_opacity(alpha);
    let word = |s: &str, font, color| p.layout_no_wrap(s.into(), font, color);
    let (first, cap, second) = (word("Pulsa", plain(TEXT), DIM), word(key, strong(TEXT), WHITE), word("para abrir LeX", plain(TEXT), DIM));
    let wide = [first.size().x, (cap.size().x + 16.0).max(26.0), second.size().x];
    let size = vec2(44.0 + wide.iter().sum::<f32>() + 16.0 + 16.0, 42.0);
    let at = pos2(screen.right() - (size.x + 14.0) * kit::smooth(alpha), screen.top() + 14.0).round();
    let r = Rect::from_min_size(at, size);
    p.rect(r, 13.0, Color32::from_rgba_unmultiplied(BACK.r(), BACK.g(), BACK.b(), 228), Stroke::new(1.0, HAIR), StrokeKind::Inside);
    kit.logo(&p, Rect::from_center_size(pos2(r.left() + 24.0, r.center().y), Vec2::splat(24.0)));
    let mut x = r.left() + 44.0;
    for (i, (g, w)) in [first, cap, second].into_iter().zip(wide).enumerate() {
        if i == 1 {
            key_cap(&p, Rect::from_min_size(pos2(x, r.center().y - 13.0), vec2(w, 24.0)));
        }
        p.galley(pos2(x + (w - g.size().x) / 2.0, r.center().y - g.size().y / 2.0 - f32::from(u8::from(i == 1))).round(), g, WHITE);
        x += w + 8.0;
    }
}

/// Como la tecla de un teclado: con su canto debajo.
fn key_cap(p: &Painter, r: Rect) {
    p.rect_filled(r.translate(vec2(0.0, 2.0)), 7.0, Color32::from_black_alpha(110));
    p.rect(r, 7.0, kit::FIELD, Stroke::new(1.0, HAIR), StrokeKind::Inside);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_ignores_accents_and_ranks_by_name() {
        let c = Config::default();
        let found = |s: &str| matching(&c, Filter::All, s).into_iter().map(|i| c.modules[i].id).collect::<Vec<_>>();
        assert_eq!(found("fisica")[0], "Física de capa");
        assert_eq!(found("fullbright"), ["Brillo total"]);
        assert_eq!(found("keystrokes"), ["Teclas"]);
        assert_eq!(found("vida")[0], "Vida de jugadores");
        assert!(found("zzz").is_empty());
        assert_eq!(matching(&c, Filter::Only(Category::Performance), "").len(), 5);
        assert_eq!(matching(&c, Filter::All, "").len(), c.modules.len());
    }

    /// La ventana puede medir cualquier cosa, también casi nada al minimizarla.
    #[test]
    fn every_page_fits_any_window() {
        let ctx = egui::Context::default();
        kit::install_fonts(&ctx, None, None);
        let (mut kit, mut config) = (Kit::new(&ctx), Config::default());
        let data = HudData::sample(3.1);
        let profiles = Profiles::new(&std::env::temp_dir().join(format!("lex-menu-{}", std::process::id())));
        let checks = [Check { name: "Ping", ok: None, detail: "Entra en un servidor para medirlo".into() }];
        let dress = Dress::default();
        let mut launch = Launch { version: Some("1.26".into()), stage: crate::home::Stage::Ready, note: None, name: "Alex".into(), sky: None, speed: None, pending: None, can_restore: true, facts: Vec::new(), after: 0, maximized: false, skins: Default::default() };
        let open = config.modules.iter().position(|m| m.id == "Crosshair");
        for in_game in [true, false] {
            for tab in [Tab::Play, Tab::Modules, Tab::Cosmetics, Tab::Skins, Tab::Profiles, Tab::Speed, Tab::Settings] {
                for sheet in [None, open] {
                    if (in_game && matches!(tab, Tab::Play | Tab::Skins | Tab::Speed)) || (sheet.is_some() && tab != Tab::Modules) {
                        continue;
                    }
                    let mut menu = Menu { tab, ..Default::default() };
                    if let Some(i) = sheet {
                        menu.open(i);
                    }
                    for (w, h) in [(1180.0, 740.0), (160.0, 28.0), (980.0, 640.0), (760.0, 460.0), (784.0, 484.0), (1.0, 1.0), (640.0, 360.0), (400.0, 1200.0), (2560.0, 300.0), (880.0, 540.0), (3840.0, 2160.0)] {
                        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(w, h))), ..Default::default() };
                        let mut out = ctx.run_ui(input, |ui| {
                            let mut env = Env { kit: &mut kit, config: &mut config, data: &data, profiles: &profiles, checks: &checks, dress: &dress, in_game, launch: (!in_game).then_some(&mut launch) };
                            menu.show(ui, &mut env, 1.0);
                        });
                        out.textures_delta.clear();
                    }
                }
            }
        }
    }
}
