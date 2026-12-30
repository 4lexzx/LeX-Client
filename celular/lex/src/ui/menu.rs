//! El menú de LeX en el celular: casi toda la pantalla, las páginas a la izquierda y
//! cada cosa del tamaño de un dedo.

use egui::scroll_area::{ScrollBarVisibility, ScrollSource};
use egui::{Align2, Color32, CornerRadius, Id, Rect, ScrollArea, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, pos2, vec2};
use lex_core::config::Profiles;
use lex_core::{Category, Config, Value};
use lex_cosmetics::catalog::Slot;
use lex_ui::closet::{Closet, Dress};
use lex_ui::hud::HudData;
use lex_ui::kit::{self, AMBER, BACK, CARD, CARD_HI, DIM, FAINT, GOLD, GREEN, HAIR, Kit, Look, RED, SIDE, SMALL, TEXT, TITLE, WHITE, icon, mark, mix, paint_color, plain, sign, strong, text, tint};
use lex_ui::menu::{Check, Filter, matching};
use lex_ui::picker::{Picker, swatch};

use super::editor::module_icon_of;
use super::sheet::{HEAD, Sheet, panel, title};
use super::touch::{Hold, Slides, Touched, moves};
use crate::app::buttons::Buttons;
use crate::input;
use crate::update::{How, State};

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
    /// Mirar si hay algo nuevo, descargarlo, y qué hacer cuando salga.
    Look,
    Download,
    Updates(How),
}

pub struct Env<'a> {
    pub kit: &'a mut Kit,
    pub config: &'a mut Config,
    pub data: &'a HudData,
    pub profiles: &'a Profiles,
    pub checks: &'a [Check],
    /// Lo que llevas puesto.
    pub dress: &'a Dress,
    /// Los botones que hay sobre el juego.
    pub buttons: &'a mut Buttons,
    /// Si hay una versión nueva, y qué se hace cuando la hay.
    pub news: (State, How),
    /// Lo que mide un punto del HUD.
    pub base: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Modules,
    Cosmetics,
    Profiles,
    Settings,
}

/// Las teclas de los módulos, para tenerlas juntas en los ajustes: cómo se llama, y de qué
/// ajuste de qué módulo es.
const KEYS: [(&str, &str, &str); 5] = [
    ("Zoom", "Zoom", "Tecla de zoom"),
    ("Lista de jugadores", "Lista de jugadores", "Tecla"),
    ("Hacer una captura", "Capturas", "Tecla"),
    ("Cronómetro: empezar o parar", "Cronómetro", "Iniciar o parar"),
    ("Cronómetro: volver a cero", "Cronómetro", "Poner a cero"),
];
/// La que abre el menú.
const OPEN: &str = "Abrir LeX";

const PAGES: [(Page, char, &str); 4] = [(Page::Modules, sign::GRID, "Módulos"), (Page::Cosmetics, sign::HANGER, "Cosméticos"), (Page::Profiles, sign::USER, "Perfiles"), (Page::Settings, sign::GEAR, "Ajustes")];

pub struct Menu {
    pub page: Page,
    pub filter: Filter,
    pub search: String,
    pub closet: Closet,
    sheet: Option<Sheet>,
    /// Los ajustes de un módulo están abiertos (si no, se están yendo).
    open: bool,
    /// La tecla de los ajustes que se está eligiendo.
    waiting: Option<&'static str>,
    picking: Option<Picker>,
    new_profile: String,
    confirm: Option<String>,
    profiles: Option<Vec<String>>,
    hold: Hold,
    slides: Slides,
    actions: Vec<Action>,
}

impl Default for Menu {
    fn default() -> Self {
        Menu {
            page: Page::Modules,
            filter: Filter::All,
            search: String::new(),
            closet: Closet::default(),
            sheet: None,
            open: false,
            waiting: None,
            picking: None,
            new_profile: String::new(),
            confirm: None,
            profiles: None,
            hold: Hold::default(),
            slides: Slides::default(),
            actions: Vec::new(),
        }
    }
}

const ROUND: f32 = 18.0;
/// Ancho de la barra de páginas.
const RAIL: f32 = 84.0;
const PAD: f32 = 16.0;
/// Alto del pie de una tarjeta.
const FOOT: f32 = 38.0;

/// Dónde va el menú: casi toda la pantalla, sin meterse debajo de la cámara.
fn place(screen: Rect) -> Rect {
    let wide = screen.width() / screen.height().max(1.0) > 1.85;
    let size = (screen.size() - vec2(if wide { 52.0 } else { 20.0 }, 18.0)).min(vec2(1180.0, 720.0));
    Rect::from_center_size(screen.center(), size.floor())
}

impl Menu {
    /// Recién abierto, en esa página.
    pub fn at(page: Page) -> Menu {
        Menu { page, ..Menu::default() }
    }

    /// Una vuelta atrás: cierra lo que esté encima. `false` si ya no queda nada.
    pub fn back(&mut self) -> bool {
        if self.picking.take().is_some() || self.waiting.take().is_some() || self.confirm.take().is_some() {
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

    /// Se ha cerrado: lo que ocupa memoria se suelta, y al volver a abrirlo está en
    /// la misma página.
    pub fn rest(&mut self) {
        let slot = self.closet.slot;
        *self = Menu { page: self.page, filter: self.filter, ..Menu::default() };
        self.closet.turn_to(slot);
    }

    /// Abre los ajustes de un módulo.
    pub fn open(&mut self, module: usize) {
        self.page = Page::Modules;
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
        if env.config.theme.dim {
            ui.painter().rect_filled(screen, 0.0, Color32::from_black_alpha((140.0 * ease) as u8));
        }
        let r = place(screen).translate(vec2(0.0, ((1.0 - ease) * 14.0).round()));
        let mut ui = ui.new_child(UiBuilder::new().max_rect(r).id_salt("lex-menu"));
        ui.set_opacity(ease);
        let ui = &mut ui;
        let p = ui.painter();
        p.add(kit::shadow(40, 0.5).as_shape(r, ROUND));
        p.rect_filled(r, ROUND, BACK);
        let rail = Rect::from_min_size(r.min, vec2(RAIL, r.height()));
        let corner = ROUND as u8;
        p.rect_filled(rail, CornerRadius { nw: corner, sw: corner, ne: 0, se: 0 }, SIDE);
        p.vline(rail.right(), r.y_range(), Stroke::new(1.0, HAIR));
        // Tocar fuera lo cierra.
        if ui.input(|i| i.pointer.primary_clicked() && i.pointer.interact_pos().is_some_and(|at| !r.contains(at))) && t >= 1.0 {
            self.actions.push(Action::Close);
        }
        self.pages(ui, env, rail);
        let all = Rect::from_min_max(rail.right_top(), r.max);
        let slide = ui.ctx().animate_bool_with_time(ui.scope_id().with("hoja"), self.open, env.kit.time(0.18));
        if slide <= 0.0 && !self.open {
            self.sheet = None;
        }
        if slide < 1.0 || self.sheet.is_none() {
            let head = Rect::from_min_size(all.min, vec2(all.width(), HEAD));
            let body = Rect::from_min_max(head.left_bottom(), all.max);
            let mut child = ui.new_child(UiBuilder::new().max_rect(all).id_salt("pagina"));
            child.set_opacity(1.0 - slide);
            let ui = &mut child;
            match self.page {
                Page::Modules => {
                    self.filters(ui, env, head);
                    self.grid(ui, env, body);
                }
                Page::Cosmetics => {
                    self.header(ui, env, head, "Cosméticos", &how_many(self.closet.slot, self.closet.count()), Some("Buscar cosmético"));
                    if let Some((slot, on)) = self.closet.show(ui, env.kit, env.dress, &self.search, body) {
                        self.actions.push(Action::Wear(slot, on));
                    }
                }
                Page::Profiles => {
                    self.header(ui, env, head, "Perfiles", "", None);
                    self.profile_page(ui, env, body);
                }
                Page::Settings => {
                    self.header(ui, env, head, "Ajustes", concat!("LeX Client ", env!("CARGO_PKG_VERSION")), None);
                    self.settings_page(ui, env, body);
                }
            }
        }
        if let Some(sheet) = &mut self.sheet {
            let ease = 1.0 - (1.0 - slide).powi(3);
            let at = all.translate(vec2((1.0 - ease) * 60.0, 0.0));
            let mut child = ui.new_child(UiBuilder::new().max_rect(at).id_salt("hoja"));
            child.set_clip_rect(all.intersect(ui.clip_rect()));
            child.set_opacity(ease);
            let out = sheet.page(&mut child, env.kit, env.config, env.data.time, at, env.base);
            let module = sheet.module;
            if out.close {
                self.open = false;
            }
            if out.changed {
                self.changed();
            }
            if out.place {
                self.actions.push(Action::EditHud(Some(module)));
            }
        }
        self.pick_accent(ui, env);
        ui.painter().rect_stroke(r, ROUND, Stroke::new(1.0, HAIR), StrokeKind::Inside);
        std::mem::take(&mut self.actions)
    }

    fn changed(&mut self) {
        if !self.actions.contains(&Action::Changed) {
            self.actions.push(Action::Changed);
        }
    }

    /// Las páginas, de arriba abajo, y colocar el HUD.
    fn pages(&mut self, ui: &mut Ui, env: &mut Env, r: Rect) {
        let x = r.center().x;
        env.kit.badge(ui.painter(), Rect::from_center_size(pos2(x, r.top() + 32.0), Vec2::splat(38.0)), 1.0);
        let last = Rect::from_center_size(pos2(x, r.bottom() - 40.0), vec2(RAIL - 16.0, 60.0));
        // Se reparten lo que queda entre el logo y el botón de abajo.
        let (top, room) = (r.top() + 62.0, last.top() - r.top() - 62.0 - 8.0);
        let h = (room / PAGES.len() as f32).min(64.0);
        let place = |i: usize| Rect::from_min_size(pos2(r.left() + 8.0, top + i as f32 * h), vec2(RAIL - 16.0, h - 4.0));
        let here = PAGES.iter().position(|p| p.0 == self.page).unwrap_or(0);
        let y = ui.ctx().animate_value_with_time(ui.scope_id().with("aqui"), place(here).top() - r.top(), env.kit.time(0.14)) + r.top();
        ui.painter().rect_filled(Rect::from_min_size(pos2(r.left() + 8.0, y), place(0).size()), 12.0, Color32::from_white_alpha(18));
        for (i, (page, s, name)) in PAGES.into_iter().enumerate() {
            let b = place(i);
            let id = ui.scope_id().with(("pagina", i));
            let response = ui.interact(b, id, Sense::click());
            let on = env.kit.ease(ui, id, self.page == page, 0.14);
            let hot = env.kit.hover(ui, id, response.is_pointer_button_down_on());
            let ink = mix(FAINT, WHITE, on.max(0.6 * hot));
            icon(ui.painter(), b.center() - vec2(0.0, 9.0), 24.0, s, ink);
            text(ui.painter(), b.center() + vec2(0.0, 15.0), Align2::CENTER_CENTER, name, if self.page == page { strong(11.0) } else { plain(11.0) }, mix(DIM, WHITE, on));
            if page == Page::Settings && matches!(env.news.0, State::There(_) | State::Coming(..) | State::Ready(_)) {
                ui.painter().circle_filled(b.center() + vec2(14.0, -19.0), 4.5, GREEN);
            }
            if response.clicked() && (self.page != page || self.open) {
                self.page = page;
                self.search.clear();
                (self.open, self.waiting, self.picking, self.confirm, self.profiles) = (false, None, None, None, None);
            }
        }
        let response = ui.interact(last, ui.scope_id().with("colocar"), Sense::click());
        let b = if response.is_pointer_button_down_on() { last.shrink(1.5) } else { last };
        ui.painter().rect_filled(b, 14.0, kit::deep(env.kit.accent));
        mark(ui.painter(), b.center() - vec2(0.0, 9.0), 21.0, sign::MOVE, Color32::WHITE);
        text(ui.painter(), b.center() + vec2(0.0, 15.0), Align2::CENTER_CENTER, "Editar HUD", strong(10.5), Color32::WHITE);
        if response.clicked() {
            self.actions.push(Action::EditHud(None));
        }
    }

    /// El botón de cerrar, siempre en la misma esquina. Devuelve lo que queda a su
    /// izquierda.
    fn close(&mut self, ui: &mut Ui, env: &mut Env, r: Rect) -> f32 {
        let b = Rect::from_center_size(pos2(r.right() - 12.0 - 20.0, r.center().y), Vec2::splat(40.0));
        if env.kit.button(ui, b, "cerrar", Some(sign::CLOSE), "", Look::Ghost).clicked() {
            self.actions.push(Action::Close);
        }
        b.left() - 8.0
    }

    fn header(&mut self, ui: &mut Ui, env: &mut Env, r: Rect, name: &str, note: &str, search: Option<&str>) {
        let right = self.close(ui, env, r);
        let y = r.center().y;
        let end = text(ui.painter(), pos2(r.left() + 20.0, y), Align2::LEFT_CENTER, name, strong(TITLE), WHITE).right();
        text(ui.painter(), pos2(end + 12.0, y + 1.0), Align2::LEFT_CENTER, note, plain(TEXT), FAINT);
        if let Some(hint) = search {
            env.kit.field(ui, Rect::from_min_size(pos2(right - 220.0, y - 19.0), vec2(220.0, 38.0)), "buscar", &mut self.search, hint, Some(sign::SEARCH));
        }
    }

    /// Las categorías y buscar.
    fn filters(&mut self, ui: &mut Ui, env: &mut Env, r: Rect) {
        const GAP: f32 = 6.0;
        let right = self.close(ui, env, r);
        let y = r.center().y;
        let mut chips = vec![(Filter::All, sign::GRID, "Todos"), (Filter::Favorites, sign::STAR, "")];
        chips.extend(Category::ALL.map(|c| (Filter::Only(c), kit::category_look(c).0, c.label())));
        let word = |ui: &Ui, s: &str, on: bool| ui.painter().layout_no_wrap(s.into(), if on { strong(13.0) } else { plain(13.0) }, WHITE);
        let width = |ui: &Ui, s: &str| if s.is_empty() { 42.0 } else { word(ui, s, true).size().x + 42.0 };
        let need: f32 = chips.iter().map(|c| width(ui, c.2) + GAP).sum();
        let left = r.left() + PAD;
        let field = (right - left - need - 10.0).clamp(150.0, 240.0);
        env.kit.field(ui, Rect::from_min_size(pos2(right - field, y - 19.0), vec2(field, 38.0)), "buscar", &mut self.search, "Buscar", Some(sign::SEARCH));
        // Si no caben todas, se pasan con el dedo.
        let area = Rect::from_min_max(pos2(left, y - 19.0), pos2(right - field - 10.0, y + 19.0));
        let mut child = ui.new_child(UiBuilder::new().max_rect(area).id_salt("categorias"));
        ScrollArea::horizontal().auto_shrink(false).scroll_source(ScrollSource::DRAG).scroll_bar_visibility(ScrollBarVisibility::AlwaysHidden).id_salt("categorias").show(&mut child, |ui| {
            let (_, space) = ui.allocate_space(vec2(need - GAP, 38.0));
            let mut x = space.left();
            for (i, (filter, s, name)) in chips.into_iter().enumerate() {
                let w = width(ui, name);
                let b = Rect::from_min_size(pos2(x, space.top()), vec2(w, 38.0));
                x += w + GAP;
                let id = ui.scope_id().with(("categoria", i));
                let response = ui.interact(b, id, Sense::click());
                let on = self.filter == filter && self.search.trim().is_empty();
                let lit = env.kit.ease(ui, id, on, 0.14);
                let hot = env.kit.hover(ui, id, response.is_pointer_button_down_on());
                let p = ui.painter();
                p.rect(b, 12.0, mix(mix(CARD, CARD_HI, hot), kit::hex(0x2C3546), lit), Stroke::new(1.0, mix(HAIR, Color32::from_white_alpha(46), lit)), StrokeKind::Inside);
                let ink = mix(DIM, WHITE, lit);
                if name.is_empty() {
                    icon(p, b.center(), 17.0, s, if on { GOLD } else { AMBER });
                } else {
                    icon(p, pos2(b.left() + 20.0, b.center().y), 16.0, s, ink);
                    let g = word(ui, name, on);
                    ui.painter().galley_with_override_text_color(pos2(b.left() + 32.0, b.center().y - g.size().y / 2.0), g, ink);
                }
                if response.clicked() {
                    self.filter = filter;
                    self.search.clear();
                }
            }
        });
    }

    fn grid(&mut self, ui: &mut Ui, env: &mut Env, r: Rect) {
        let mut list = matching(env.config, self.filter, &self.search);
        list.retain(|i| !crate::phone::useless(&env.config.modules[*i]));
        if list.is_empty() {
            let message = if self.search.trim().is_empty() { "Marca módulos con la estrella para tenerlos aquí" } else { "Ningún módulo se llama así" };
            text(ui.painter(), r.center() - vec2(0.0, 30.0), Align2::CENTER_CENTER, message, plain(14.0), FAINT);
            return;
        }
        let area = Rect::from_min_max(r.min + vec2(PAD, 0.0), r.max);
        let mut child = ui.new_child(UiBuilder::new().max_rect(area).id_salt("cuadro-tarjetas"));
        ScrollArea::vertical().auto_shrink(false).scroll_source(moves(self.open)).id_salt(("tarjetas", format!("{:?}", self.filter))).show(&mut child, |ui| {
            const GAP: f32 = 10.0;
            const H: f32 = 116.0;
            let width = area.width() - PAD;
            let columns = ((width + GAP) / (158.0 + GAP)).floor().max(1.0);
            let w = ((width - GAP * (columns - 1.0)) / columns).floor();
            // Viéndolos todos, cada categoría va junta y con su nombre.
            let split = self.filter == Filter::All && self.search.trim().is_empty();
            let groups: Vec<(Option<Category>, Vec<usize>)> = if split { Category::ALL.map(|c| (Some(c), list.iter().copied().filter(|i| env.config.modules[*i].category == c).collect())).into() } else { vec![(None, list.clone())] };
            for (category, group) in groups {
                let head = if category.is_some() { 30.0 } else { 2.0 };
                let rows = group.len().div_ceil(columns as usize) as f32;
                let (_, space) = ui.allocate_space(vec2(width, head + rows * (H + GAP) + 6.0));
                if let Some(c) = category {
                    let on = group.iter().filter(|i| env.config.modules[**i].enabled).count();
                    let end = text(ui.painter(), space.min + vec2(2.0, 13.0), Align2::LEFT_CENTER, c.label(), strong(14.0), WHITE).right();
                    text(ui.painter(), pos2(end + 8.0, space.top() + 13.5), Align2::LEFT_CENTER, &format!("{on} de {}", group.len()), plain(SMALL), FAINT);
                }
                for (n, i) in group.into_iter().enumerate() {
                    let (column, row) = ((n % columns as usize) as f32, (n / columns as usize) as f32);
                    let card = Rect::from_min_size(space.min + vec2(column * (w + GAP), head + row * (H + GAP)), vec2(w, H));
                    if ui.is_rect_visible(card) {
                        self.card(ui, env, card, i);
                    }
                }
            }
        });
        // Las tarjetas se pierden con suavidad abajo.
        let clear = Color32::from_rgba_unmultiplied(BACK.r(), BACK.g(), BACK.b(), 0);
        let fade = Rect::from_min_max(pos2(r.left() + 1.0, r.bottom() - 24.0), r.max - vec2(12.0, 1.0));
        kit::gradient(ui.painter(), fade, [clear, clear, BACK, BACK]);
    }

    /// Una tarjeta: un toque enciende o apaga; el engranaje, o mantener el dedo, abre
    /// sus ajustes.
    fn card(&mut self, ui: &mut Ui, env: &mut Env, r: Rect, i: usize) {
        let id = ui.scope_id().with(("tarjeta", i));
        let response = ui.interact(r, id, Sense::click());
        let hot = env.kit.hover(ui, id, response.is_pointer_button_down_on());
        let now = ui.input(|i| i.time);
        let charge = self.hold.charge(response.id, now);
        let done = self.hold.read(ui, &response);
        let m = &mut env.config.modules[i];
        let on = env.kit.ease(ui, id.with("encendido"), m.enabled, 0.16);
        let face = r.shrink(1.5 * hot + 1.5 * charge);
        let p = ui.painter();
        // Todas iguales: icono blanco y pie verde si está puesta, y gris si no.
        p.rect_filled(face, 14.0, mix(CARD, CARD_HI, hot));
        let foot = Rect::from_min_max(pos2(face.left(), face.bottom() - FOOT), face.max);
        p.rect_filled(foot, CornerRadius { nw: 0, ne: 0, sw: 14, se: 14 }, mix(Color32::from_black_alpha(56), tint(GREEN, 0.15), on));
        p.rect_stroke(face, 14.0, Stroke::new(1.0, mix(HAIR, Color32::from_white_alpha(34), hot)), StrokeKind::Inside);
        let tile = Rect::from_center_size(pos2(face.center().x, face.top() + 30.0), Vec2::splat(38.0));
        env.kit.emblem(p, tile, module_icon_of(m.id), kit::category_look(m.category).1, on, hot);
        let mut g = p.layout_no_wrap(m.label.into(), strong(13.0), WHITE);
        if g.size().x > face.width() - 12.0 {
            g = p.layout_no_wrap(m.label.into(), strong(11.5), WHITE);
        }
        p.galley_with_override_text_color(pos2(face.center().x - g.size().x / 2.0, face.top() + 63.0 - g.size().y / 2.0), g, mix(DIM, WHITE, on.max(hot)));

        let gear = Rect::from_min_max(pos2(foot.right() - 48.0, foot.top()), foot.max);
        p.vline(gear.left(), foot.y_range().shrink(10.0), Stroke::new(1.0, Color32::from_white_alpha(22)));
        let middle = pos2((foot.left() + gear.left()) / 2.0, foot.center().y);
        let g = p.layout_no_wrap(if m.enabled { "Activado" } else { "Desactivado" }.into(), strong(SMALL), mix(DIM, mix(GREEN, WHITE, 0.25), on));
        let left = middle.x - (g.size().x + 13.0) / 2.0;
        p.circle_filled(pos2(left + 3.5, middle.y), 3.5, mix(mix(RED, Color32::BLACK, 0.08), GREEN, on));
        p.galley(pos2(left + 13.0, middle.y - g.size().y / 2.0), g, WHITE);

        let star = Rect::from_min_size(pos2(r.right() - 40.0, r.top()), Vec2::splat(40.0));
        let s = ui.interact(star, id.with("estrella"), Sense::click());
        icon(ui.painter(), star.center() + vec2(3.0, -3.0), 15.0, sign::STAR, if m.favorite { GOLD } else { Color32::from_white_alpha(38) });
        if s.clicked() {
            m.favorite = !m.favorite;
        }
        let settings = ui.interact(gear, id.with("ajustes"), Sense::click());
        mark(ui.painter(), gear.center(), 17.0, sign::GEAR, if settings.is_pointer_button_down_on() { WHITE } else { DIM });
        if done == Some(Touched::Tap) {
            m.enabled = !m.enabled;
        }
        if s.clicked() || done == Some(Touched::Tap) {
            self.changed();
        }
        if settings.clicked() || done == Some(Touched::Long) {
            self.open(i);
        }
    }

    fn profile_page(&mut self, ui: &mut Ui, env: &mut Env, r: Rect) {
        let names = self.profiles.get_or_insert_with(|| env.profiles.list()).clone();
        let left = r.left() + 20.0;
        let w = 720.0f32.min(r.right() - 20.0 - left);
        kit::paragraph(ui.painter(), pos2(left, r.top()), w, "Guarda cómo tienes LeX ahora y vuelve a ello con un toque. Por ejemplo, uno para PvP y otro para construir.", TEXT, DIM);
        let field = Rect::from_min_size(pos2(left, r.top() + 34.0), vec2(w - 176.0, 42.0));
        let response = env.kit.field(ui, field, "perfil", &mut self.new_profile, "Nombre del perfil", None);
        let enter = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let ready = !self.new_profile.trim().is_empty();
        let save = Rect::from_min_size(pos2(field.right() + 8.0, field.top()), vec2(168.0, 42.0));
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
        let list = Rect::from_min_max(pos2(left, field.bottom() + 14.0), pos2(left + w + 14.0, r.bottom()));
        let mut child = ui.new_child(UiBuilder::new().max_rect(list).id_salt("perfiles"));
        ScrollArea::vertical().auto_shrink(false).scroll_source(moves(false)).id_salt("perfiles").show(&mut child, |ui| {
            for name in &names {
                let (_, row) = ui.allocate_space(vec2(w, 68.0));
                let b = Rect::from_min_size(row.min, vec2(w, 60.0));
                let current = *name == env.config.profile;
                let p = ui.painter();
                p.rect(b, 14.0, CARD, Stroke::new(1.0, if current { tint(env.kit.accent, 0.5) } else { HAIR }), StrokeKind::Inside);
                icon(p, pos2(b.left() + 28.0, b.center().y), 22.0, sign::USER, if current { env.kit.accent } else { FAINT });
                let end = text(p, pos2(b.left() + 52.0, b.center().y), Align2::LEFT_CENTER, name, strong(14.5), WHITE).right();
                if current {
                    text(p, pos2(end + 12.0, b.center().y), Align2::LEFT_CENTER, "En uso", plain(SMALL), env.kit.accent);
                }
                let mut x = b.right() - 10.0;
                let mut place = |w: f32| {
                    x -= w;
                    let r = Rect::from_min_size(pos2(x, b.center().y - 20.0), vec2(w, 40.0));
                    x -= 8.0;
                    r
                };
                let sure = self.confirm.as_deref() == Some(name);
                let (s, label, look, width) = if sure { (None, "¿Borrar?", Look::Danger, 92.0) } else { (Some(sign::TRASH), "", Look::Ghost, 40.0) };
                if env.kit.button(ui, place(width), ("borrar", name), s, label, look).clicked() {
                    if sure {
                        _ = env.profiles.remove(name);
                        (self.confirm, self.profiles) = (None, None);
                    } else {
                        self.confirm = Some(name.clone());
                    }
                }
                if env.kit.button(ui, place(112.0), ("actualizar", name), Some(sign::SAVE), "Guardar", Look::Ghost).clicked() && env.profiles.save(name, env.config).is_ok() {
                    env.config.profile = name.clone();
                    self.changed();
                }
                if env.kit.button(ui, place(84.0), ("usar", name), None, "Usar", Look::Soft).clicked() && env.profiles.load(name, env.config) {
                    self.changed();
                }
            }
        });
    }

    fn settings_page(&mut self, ui: &mut Ui, env: &mut Env, r: Rect) {
        let area = Rect::from_min_max(r.min + vec2(20.0, 0.0), r.max);
        let mut child = ui.new_child(UiBuilder::new().max_rect(area).id_salt("opciones"));
        ScrollArea::vertical().auto_shrink(false).scroll_source(moves(self.slides.busy())).id_salt("opciones").show(&mut child, |ui| {
            let full = area.width() - 20.0;
            let w = ((full - 18.0) / 2.0).floor();
            let top = ui.max_rect().min;
            let column = |ui: &mut Ui, x: f32, name: &str| ui.new_child(UiBuilder::new().max_rect(Rect::from_min_size(top + vec2(x, 0.0), vec2(w, 4000.0))).id_salt(name.to_string()));
            let mut left = column(ui, 0.0, "opciones-menu");
            self.options(&mut left, env, w);
            let mut right = column(ui, w + 18.0, "opciones-estado");
            self.updates(&mut right, env, w);
            self.keys(&mut right, env, w);
            state(&mut right, env, w);
            let high = left.min_rect().height().max(right.min_rect().height());
            ui.allocate_space(vec2(full, high + 16.0));
        });
    }

    /// Las versiones nuevas: si hay una, qué trae y ponerla.
    fn updates(&mut self, ui: &mut Ui, env: &mut Env, w: f32) {
        const ROW: f32 = 50.0;
        title(ui, "Actualizaciones", w);
        let (state, how) = env.news.clone();
        let room = w - 28.0;
        let (name, more, button): (String, Vec<String>, Option<(&str, Action)>) = match &state {
            State::Quiet => (concat!("LeX Client ", env!("CARGO_PKG_VERSION")).into(), vec![], Some(("Buscar", Action::Look))),
            State::Looking => ("Buscando…".into(), vec![], None),
            State::Latest => ("Tienes la última versión".into(), vec![], Some(("Buscar", Action::Look))),
            State::There(n) => (format!("LeX {} disponible", n.version), n.news.clone(), Some(("Descargar", Action::Download))),
            State::Coming(n, done) => (format!("Descargando LeX {}: {:.0} %", n.version, done * 100.0), n.news.clone(), None),
            State::Ready(n) => (format!("LeX {} ya está descargada", n.version), n.news.clone(), None),
            State::Failed(e) => ("No se pudo actualizar".into(), vec![format!("Motivo: {e}. Lo que tienes sigue funcionando.")], Some(("Probar otra vez", Action::Look))),
        };
        let size = if let State::There(n) = &state { n.size() } else { String::new() };
        let mut lines = match &state {
            State::Failed(_) => more,
            _ => more.iter().map(|s| format!("• {s}")).collect(),
        };
        if matches!(state, State::Ready(_)) {
            lines.insert(0, "Sale al cerrar el juego y volver a abrirlo.".into());
        }
        let lines = (!lines.is_empty()).then(|| ui.painter().layout(lines.join("\n"), plain(SMALL), DIM, room));
        let extra = lines.as_ref().map_or(0.0, |l| l.size().y + 12.0);
        let at = panel(ui, w, &[ROW + extra, ROW]);
        let row = Rect::from_min_size(at.min + vec2(14.0, 0.0), vec2(room, ROW));
        text(ui.painter(), row.left_center(), Align2::LEFT_CENTER, &name, strong(TEXT), WHITE);
        if let Some((label, act)) = button {
            let b = Rect::from_min_size(row.right_center() - vec2(130.0, 19.0), vec2(130.0, 38.0));
            if !size.is_empty() {
                text(ui.painter(), b.left_center() - vec2(10.0, 0.0), Align2::RIGHT_CENTER, &size, plain(SMALL), DIM);
            }
            if env.kit.button(ui, b, "novedades", None, label, if act == Action::Download { Look::Main } else { Look::Soft }).clicked() {
                self.actions.push(act);
            }
        }
        if let State::Coming(_, done) = state {
            let track = Rect::from_min_size(row.left_bottom() - vec2(0.0, 9.0), vec2(room, 4.0));
            ui.painter().rect_filled(track, 2.0, HAIR);
            ui.painter().rect_filled(track.with_max_x(track.left() + room * done.clamp(0.0, 1.0)), 2.0, kit::deep(env.kit.accent));
        }
        if let Some(l) = lines {
            ui.painter().galley(row.left_bottom() + vec2(0.0, 1.0), l, DIM);
        }
        let row = Rect::from_min_size(at.min + vec2(14.0, ROW + extra), vec2(room, ROW));
        text(ui.painter(), row.left_center(), Align2::LEFT_CENTER, "Cuando salga algo nuevo", plain(TEXT), WHITE);
        let mut chosen = how as usize;
        if env.kit.choice(ui, Rect::from_min_size(row.right_center() - vec2(150.0, 18.0), vec2(150.0, 36.0)), "novedades-como", &mut chosen, &How::NAMES) {
            self.actions.push(Action::Updates(How::ALL[chosen.min(2)]));
        }
        let note = "Trae versiones y cosméticos nuevos. Con datos del celular nunca se descarga sin que tú lo toques.";
        let note = ui.painter().layout(note.into(), plain(SMALL), FAINT, w - 8.0);
        let (_, r) = ui.allocate_space(vec2(w, note.size().y + 8.0));
        ui.painter().galley(r.min + vec2(3.0, -4.0), note, FAINT);
    }

    /// Todas las teclas juntas. Sin un teclado no hay ninguna que elegir.
    fn keys(&mut self, ui: &mut Ui, env: &mut Env, w: f32) {
        const ROW: f32 = 46.0;
        title(ui, "Teclado y ratón", w);
        let say = |ui: &Ui, s: &str, ink: Color32| ui.painter().layout(s.into(), plain(SMALL), ink, w - 28.0);
        if !input::keyboard() {
            let text = say(ui, "Conéctalos al celular y aquí podrás elegir con qué tecla se abre LeX, el zoom y lo demás. Mientras los tengas puestos, los botones de LeX se esconden.", DIM);
            let at = panel(ui, w, &[text.size().y + 24.0]);
            ui.painter().galley(at.min + vec2(14.0, 12.0), text, DIM);
            return;
        }
        let at = panel(ui, w, &[ROW; 1 + KEYS.len()]);
        for (i, (name, id, setting)) in [(OPEN, "", "")].into_iter().chain(KEYS).enumerate() {
            let row = Rect::from_min_size(at.min + vec2(14.0, i as f32 * ROW), vec2(w - 28.0, ROW));
            let end = text(ui.painter(), row.left_center(), Align2::LEFT_CENTER, name, plain(TEXT), WHITE).right();
            let mut key = if i == 0 { env.config.theme.menu_key } else { env.config.module(id).key(setting) };
            if i > 0 && !env.config.module(id).enabled {
                text(ui.painter(), pos2(end + 9.0, row.center().y + 0.5), Align2::LEFT_CENTER, "módulo apagado", plain(SMALL), FAINT);
            }
            let mut waiting = self.waiting == Some(name);
            let chosen = env.kit.key(ui, row.right_center() - vec2(0.0, 1.0), ("tecla", i), &mut key, &mut waiting);
            if waiting {
                self.waiting = Some(name);
            } else if self.waiting == Some(name) {
                self.waiting = None;
            }
            // Sin la de abrirlo no habría manera de volver aquí.
            if !chosen || i == 0 && !key.is_set() {
                continue;
            }
            if i == 0 {
                env.config.theme.menu_key = key;
            } else {
                env.config.module_mut(id).set(setting, Value::Key(key));
            }
            self.changed();
        }
        let note = say(ui, "En rojo, las que Minecraft ya usa: jugando, solo harán lo de LeX. Cada módulo tiene además, en sus ajustes, una tecla para encenderlo y apagarlo.", FAINT);
        let (_, r) = ui.allocate_space(vec2(w, note.size().y + 8.0));
        ui.painter().galley(r.min + vec2(3.0, -4.0), note, FAINT);
    }

    fn options(&mut self, ui: &mut Ui, env: &mut Env, w: f32) {
        const ROW: f32 = 50.0;
        const TALL: f32 = 78.0;
        let theme = env.config.theme;
        let mut new = theme;
        // Cada fila: su nombre a la izquierda y lo que se toca a la derecha.
        let line = |ui: &Ui, at: Rect, y: f32, name: &str| {
            let row = Rect::from_min_size(at.min + vec2(14.0, y), vec2(w - 28.0, ROW));
            text(ui.painter(), row.left_center(), Align2::LEFT_CENTER, name, plain(TEXT), WHITE);
            row.right_center()
        };
        title(ui, "Menú", w);
        let at = panel(ui, w, &[ROW; 6]);
        if let Some(at) = swatch(ui, env.kit, line(ui, at, 0.0, "Color de LeX"), "acento", new.accent) {
            self.picking = Some(Picker::new(new.accent, at));
        }
        let end = line(ui, at, ROW, "Tamaño del menú");
        let sizes = [0.0, 0.9, 1.15];
        let mut size = sizes.iter().position(|s| *s == new.scale).unwrap_or(0);
        if env.kit.choice(ui, Rect::from_min_size(end - vec2(150.0, 18.0), vec2(150.0, 36.0)), "tamaño", &mut size, &["Automático", "Más pequeño", "Más grande"]) {
            new.scale = sizes[size];
        }
        let end = line(ui, at, ROW * 2.0, "Animaciones");
        env.kit.switch(ui, end, "animaciones", &mut new.animations);
        let end = line(ui, at, ROW * 3.0, "Oscurecer el juego detrás");
        env.kit.switch(ui, end, "oscurecer", &mut new.dim);
        let by_keys = input::by_keys();
        let end = line(ui, at, ROW * 4.0, if by_keys { "Recordar la tecla al entrar en un mundo" } else { "Recordar el botón al entrar en un mundo" });
        env.kit.switch(ui, end, "recordar", &mut new.welcome);
        let end = line(ui, at, ROW * 5.0, "Iconos sobre el color de su categoría");
        env.kit.switch(ui, end, "fondos", &mut new.tiles);

        title(ui, if by_keys { "Botones sobre el juego (con teclado y ratón no salen)" } else { "Botones sobre el juego" }, w);
        let at = panel(ui, w, &[TALL, TALL, ROW + 8.0]);
        let (mut size, mut alpha) = (env.buttons.size, env.buttons.alpha);
        let mut touched = false;
        for (i, (name, value, min, max)) in [("Tamaño", &mut size, 0.6, 1.8), ("Cuánto se ven", &mut alpha, 0.25, 1.0)].into_iter().enumerate() {
            let y = i as f32 * TALL;
            let end = line(ui, at, y, name);
            text(ui.painter(), end, Align2::RIGHT_CENTER, &format!("{:.0} %", *value * 100.0), strong(TEXT), DIM);
            let track = Rect::from_min_size(at.min + vec2(12.0, y + 40.0), vec2(w - 24.0, 28.0));
            touched |= self.slides.show(ui, env.kit, track, ("botones", i), value, min, max, 0.05);
        }
        (env.buttons.size, env.buttons.alpha) = (size, alpha);
        let half = (w - 28.0 - 8.0) / 2.0;
        let b = |x: f32| Rect::from_min_size(at.min + vec2(14.0 + x, TALL * 2.0 + 9.0), vec2(half, 40.0));
        if env.kit.button(ui, b(0.0), "mover", Some(sign::MOVE), "Colocarlos", Look::Soft).clicked() {
            self.actions.push(Action::EditHud(None));
        }
        if env.kit.button(ui, b(half + 8.0), "a-su-sitio", Some(sign::RESET), "Como venían", Look::Soft).clicked() {
            env.buttons.reset();
            touched = true;
        }
        if touched {
            env.buttons.changed();
            self.changed();
        }

        title(ui, "Servidores con sus propios paquetes", w);
        let at = panel(ui, w, &[ROW]);
        let end = line(ui, at, 0.0, "Tus otros paquetes");
        let mut own = new.own_packs as usize;
        if env.kit.choice(ui, Rect::from_min_size(end - vec2(190.0, 18.0), vec2(190.0, 36.0)), "paquetes", &mut own, &["Solo los necesarios", "Debajo del servidor", "Encima del servidor"]) {
            new.own_packs = own as u8;
        }
        let (_, note) = ui.allocate_space(vec2(w, 50.0));
        kit::paragraph(ui.painter(), note.min + vec2(3.0, -4.0), w - 8.0, "LeX siempre va por encima de los paquetes del servidor, aunque sean obligatorios. Esto decide qué pasa con los demás paquetes que tengas.", SMALL, FAINT);
        if new != theme {
            env.config.theme = new;
            self.changed();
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

/// Lo que funciona y lo que no.
fn state(ui: &mut Ui, env: &mut Env, w: f32) {
    title(ui, "Estado", w);
    let texts: Vec<_> = env.checks.iter().map(|c| ui.painter().layout(c.detail.clone(), plain(SMALL), FAINT, w - 66.0)).collect();
    let heights: Vec<f32> = texts.iter().map(|t| 42.0 + t.size().y).collect();
    if heights.is_empty() {
        return;
    }
    let at = panel(ui, w, &heights);
    let mut y = at.top();
    for ((c, detail), h) in env.checks.iter().zip(texts).zip(heights) {
        let (s, tone) = match c.ok {
            Some(true) => (sign::CHECK, GREEN),
            Some(false) => (sign::CLOSE, RED),
            None => (sign::WARNING, GOLD),
        };
        let p = ui.painter();
        let dot = pos2(at.left() + 28.0, y + h / 2.0);
        p.circle_filled(dot, 13.0, tint(tone, 0.15));
        mark(p, dot, 13.0, s, tone);
        text(p, pos2(at.left() + 52.0, y + 11.0), Align2::LEFT_TOP, c.name, strong(TEXT), WHITE);
        p.galley(pos2(at.left() + 52.0, y + 30.0), detail, FAINT);
        y += h;
    }
}

/// «32 capas», «35 para la cabeza».
fn how_many(slot: Slot, n: usize) -> String {
    match slot {
        Slot::Head => format!("{n} para la cabeza"),
        Slot::Body => format!("{n} para el cuerpo"),
        _ => format!("{n} {}", slot.name().to_lowercase()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_fits_on_every_screen() {
        for (w, h) in [(1017.0, 470.0), (835.0, 470.0), (985.0, 615.0), (760.0, 570.0), (1300.0, 800.0)] {
            let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(w, h));
            let r = place(screen);
            assert!(screen.contains_rect(r) && r.height() > 440.0 && r.width() > 700.0, "{r:?}");
        }
    }
}
