//! La página de los cosméticos: tarjetas con todo lo que hay y, al lado, tu
//! personaje con ello puesto, en 3D y moviéndose.

use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use egui::{Align2, Color32, ColorImage, CornerRadius, CursorIcon, Rect, ScrollArea, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui, UiBuilder, Vec2, pos2, vec2};
use lex_cosmetics::arms::{SETS, Tool};
use lex_cosmetics::catalog::{self, Slot};
use lex_cosmetics::draw::View;
use lex_cosmetics::model::Picture;
use lex_cosmetics::stage::{Act, Marks, Portrait, Rack, Skin, Stage};

use crate::kit::{self, CARD, CARD_HI, DIM, FAINT, GREEN, HAIR, Kit, Look, SMALL, WHITE, hex, icon, mark, mix, plain, sign, strong, text, tint};

pub const SLOTS: usize = Slot::ALL.len();

/// Lo que llevas puesto y con qué skin.
#[derive(Clone, Default)]
pub struct Dress {
    pub worn: [Option<usize>; SLOTS],
    pub skin: Option<Arc<Skin>>,
}
impl Dress {
    /// Lo que se enseña de un sitio de [`Slot::TABS`]: de las armas, la primera que tenga
    /// aspecto propio.
    pub fn shown(&self, tab: Slot) -> Slot {
        if tab.tool().is_none() {
            return tab;
        }
        Tool::ALL.map(Slot::Arm).into_iter().find(|s| self.worn[s.index()].is_some()).unwrap_or(tab)
    }
    /// El juego de armas que lleva entero.
    fn set(&self) -> Option<usize> {
        let first = self.worn[Slot::Arm(Tool::Sword).index()]?;
        Page::Sets.on(self, first).then_some(first)
    }
}

/// De qué son unas tarjetas: de una ranura, o de juegos de armas enteros.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Page {
    One(Slot),
    Sets,
}
impl Page {
    const COUNT: usize = SLOTS + 1;
    fn index(self) -> usize {
        if let Page::One(s) = self { s.index() } else { SLOTS }
    }
    fn len(self) -> usize {
        if let Page::One(s) = self { catalog::of(s).len() } else { SETS.len() }
    }
    fn title(self) -> &'static str {
        if let Page::One(s) = self { s.name() } else { "Armas" }
    }
    fn name(self, i: usize) -> &'static str {
        if let Page::One(s) = self { catalog::of(s)[i].name } else { SETS[i][0].name }
    }
    fn portrait(self, i: usize, live: bool, size: [usize; 2]) -> Option<Portrait> {
        if let Page::One(s) = self { Portrait::new(s, i, live, size) } else { Portrait::set(i, live, size) }
    }
    fn on(self, dress: &Dress, i: usize) -> bool {
        let one = |s: Slot| dress.worn[s.index()] == Some(i);
        if let Page::One(s) = self { one(s) } else { Tool::ALL.into_iter().all(|t| one(Slot::Arm(t))) }
    }
    /// Lo que cambia al ponerse ese, o al quitárselo.
    fn change(self, to: Option<usize>) -> Vec<(Slot, Option<usize>)> {
        if let Page::One(s) = self { vec![(s, to)] } else { Tool::ALL.map(|t| (Slot::Arm(t), to)).to_vec() }
    }
}

/// Icono de cada tipo de cosmético.
pub fn slot_icon(slot: Slot) -> char {
    match slot {
        Slot::Cape => '\u{E622}',
        Slot::Wings => '\u{E72C}',
        Slot::Pet => '\u{E648}',
        Slot::Aura => '\u{E6A2}',
        Slot::Trail => '\u{EA88}',
        Slot::Hit => '\u{E57A}',
        Slot::Kill => '\u{E916}',
        Slot::Death => '\u{E62A}',
        Slot::Head => '\u{EA28}',
        Slot::Body => '\u{E922}',
        Slot::Torso => '\u{E670}',
        Slot::Hands => '\u{E57E}',
        Slot::Arm(_) => '\u{E5BA}',
    }
}
fn act_icon(act: Act) -> char {
    match act {
        Act::Still => '\u{E72E}',
        Act::Run => '\u{E730}',
        Act::Jump => '\u{E52A}',
        Act::Sneak => '\u{E518}',
        Act::Swim => '\u{E736}',
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
pub(crate) fn image(p: &Picture) -> ColorImage {
    ColorImage::from_rgba_unmultiplied([p.w, p.h], p.px.as_flattened())
}

/// Un taller aparte: dibuja en su propio hilo, sin frenar al juego, y se duerme
/// en cuanto nadie mira.
struct Bench<W, P> {
    shared: Arc<Shared<W, P>>,
}
struct Shared<W, P> {
    wanted: Mutex<Wanted<W>>,
    bell: Condvar,
    done: Mutex<Option<P>>,
}
struct Wanted<W> {
    what: Option<W>,
    quit: bool,
}

impl<W: Send + 'static, P: Send + 'static> Bench<W, P> {
    fn new(work: impl FnOnce(&Shared<W, P>) + Send + 'static) -> Bench<W, P> {
        let shared = Arc::new(Shared { wanted: Mutex::new(Wanted { what: None, quit: false }), bell: Condvar::new(), done: Mutex::new(None) });
        let mine = shared.clone();
        _ = std::thread::Builder::new().name("lex-vista".into()).spawn(move || work(&mine));
        Bench { shared }
    }
    /// Pide una imagen y recoge la última, si hay una nueva.
    fn ask(&self, what: W) -> Option<P> {
        lock(&self.shared.wanted).what = Some(what);
        self.shared.bell.notify_one();
        lock(&self.shared.done).take()
    }
}
impl<W, P> Drop for Bench<W, P> {
    fn drop(&mut self) {
        lock(&self.shared.wanted).quit = true;
        self.shared.bell.notify_all();
    }
}
impl<W, P> Shared<W, P> {
    /// Lo último que se ha pedido. Espera si no hay nada nuevo: cada imagen se
    /// dibuja porque alguien la quiere.
    fn next(&self) -> Option<W> {
        let mut w = lock(&self.wanted);
        loop {
            if w.quit {
                return None;
            }
            if let Some(what) = w.what.take() {
                return Some(what);
            }
            w = self.bell.wait(w).unwrap_or_else(|e| e.into_inner());
        }
    }
}

/// Tantas imágenes por segundo como enseña la pantalla, sin correr más. Si cada una
/// cuesta mucho, menos: la mitad del tiempo se deja para lo demás.
struct Pace {
    from: Instant,
    worked: Duration,
}
impl Pace {
    fn new() -> Pace {
        Pace { from: Instant::now(), worked: Duration::ZERO }
    }
    /// Segundos desde la anterior.
    fn step(&mut self) -> f32 {
        let rest = (self.worked * 2).max(Duration::from_micros(6_900)).saturating_sub(self.from.elapsed());
        if !rest.is_zero() {
            std::thread::sleep(rest);
        }
        let dt = self.from.elapsed().as_secs_f32();
        self.from = Instant::now();
        dt.min(0.05)
    }
    /// La imagen ya está.
    fn done(&mut self) {
        self.worked = self.from.elapsed();
    }
}

/// Las imágenes que ya nadie mira se vuelven a usar: pedir sitio para cada una
/// costaría más que dibujarla.
#[derive(Default)]
struct Album(Vec<Arc<ColorImage>>);
impl Album {
    fn draw(&mut self, size: [usize; 2], paint: impl FnOnce(&mut [Color32])) -> Arc<ColorImage> {
        self.0.retain(|i| i.resolution() == size);
        let free = self.0.iter_mut().position(|i| Arc::get_mut(i).is_some());
        let mut page = free.map_or_else(|| Arc::new(ColorImage::filled(size, Color32::TRANSPARENT)), |i| self.0.swap_remove(i));
        if let Some(i) = Arc::get_mut(&mut page) {
            paint(i.pixels_mut());
        }
        self.0.push(page.clone());
        page
    }
}

/// Cómo se quiere ver al personaje.
#[derive(Clone)]
struct Sight {
    dress: Dress,
    act: Act,
    focus: Option<Slot>,
    up: f32,
    yaw: f32,
    pitch: f32,
    zoom: f32,
    size: [usize; 2],
}

fn mirror(shared: &Shared<Sight, (Arc<ColorImage>, Marks)>) {
    let (mut rack, mut stage, mut album) = (Rack::default(), Stage::new(&Skin::default()), Album::default());
    let (mut on, mut skin): ([Option<usize>; SLOTS], Option<Arc<Skin>>) = ([None; SLOTS], None);
    let (mut act, mut since, mut pace) = (Act::Still, 0.0, Pace::new());
    let mut first = true;
    while let Some(s) = shared.next() {
        let same = match (&s.dress.skin, &skin) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        if !same {
            skin = s.dress.skin.clone();
            stage.dress(skin.as_deref().unwrap_or(&Skin::default()));
        }
        for (i, slot) in Slot::ALL.into_iter().enumerate() {
            if on[i] != s.dress.worn[i] {
                on[i] = s.dress.worn[i];
                stage.put(slot, on[i].and_then(|n| rack.get(slot, n)));
            }
        }
        if act != s.act {
            (act, since) = (s.act, 0.0);
        }
        stage.focus = s.focus;
        if std::mem::take(&mut first) {
            // La primera imagen ya sale con cada cosa en su sitio.
            stage.run(2.5, act.at(0.0).0);
        }
        let dt = pace.step();
        since += dt;
        // A pasos cortos: los muelles van más suaves.
        for i in 1..3 {
            let (doing, height) = act.at(since - dt * (1.0 - i as f32 / 2.0));
            stage.step(dt / 2.0, doing, height);
        }
        let [x, y, z] = stage.center();
        let view = View { yaw: s.yaw, pitch: s.pitch, center: [x, y + s.up, z], zoom: s.zoom };
        let done = album.draw(s.size, |out| stage.draw_to(view, s.size, 2, true, out, |[r, g, b, a]| Color32::from_rgba_premultiplied(r, g, b, a)));
        *lock(&shared.done) = Some((done, stage.marks(view)));
        pace.done();
    }
}

/// Tu personaje en 3D con lo que lleves, dibujado en otro hilo.
#[derive(Default)]
pub struct Doll {
    mirror: Option<Bench<Sight, (Arc<ColorImage>, Marks)>>,
    seen: Option<TextureHandle>,
    /// Dónde quedó cada cosa en la última imagen, en píxeles desde el centro.
    pub marks: Marks,
    /// Qué se está eligiendo: los golpes, las bajas y la muerte solo se enseñan
    /// mientras se miran.
    pub focus: Option<Slot>,
    /// Cuánto se mira por encima de su centro, en píxeles de la skin.
    pub up: f32,
    /// Lo que ocupa hacia los lados: crece al momento y encoge despacio, para no ir y
    /// venir con cada aleteo.
    wide: f32,
}

impl Doll {
    /// Ya hay una imagen suya.
    pub fn ready(&self) -> bool {
        self.seen.is_some()
    }
    /// Lo pinta con su centro en el de `r`. `zoom`: puntos por píxel de la skin.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&mut self, ui: &Ui, p: &egui::Painter, still: bool, r: Rect, dress: &Dress, act: Act, yaw: f32, pitch: f32, zoom: f32) {
        let ppp = ui.ctx().pixels_per_point();
        let size = [(r.width() * ppp).round() as usize, (r.height() * ppp).round() as usize];
        if !still || self.seen.is_none() {
            let bench = self.mirror.get_or_insert_with(|| Bench::new(mirror));
            if let Some((image, marks)) = bench.ask(Sight { dress: dress.clone(), act, focus: self.focus, up: self.up, yaw, pitch, zoom: zoom * ppp, size }) {
                refresh(ui, &mut self.seen, image);
                self.wide = marks.wide.max(self.wide - 0.05);
                self.marks = marks;
            }
        }
        if let Some(t) = &self.seen {
            p.add(egui::Shape::image(t.id(), r, kit::FULL, Color32::WHITE));
        }
    }
}

type Spot = (Page, usize);
/// El de la tarjeta que hay bajo el ratón, moviéndose.
fn peek(shared: &Shared<(Spot, [usize; 2]), (Spot, ColorImage)>) {
    let mut now: Option<(Spot, Portrait)> = None;
    let mut pace = Pace::new();
    while let Some((spot, size)) = shared.next() {
        if now.as_ref().is_none_or(|n| n.0 != spot) {
            now = spot.0.portrait(spot.1, true, size).map(|p| (spot, p));
            pace = Pace::new();
        }
        let dt = pace.step();
        let Some((_, p)) = &mut now else { continue };
        p.step(dt);
        *lock(&shared.done) = Some((spot, image(&p.draw())));
        pace.done();
    }
}

/// Las tarjetas de un tipo, todas en una textura. Se dibujan una vez.
struct Shelf {
    texture: TextureHandle,
    cell: [usize; 2],
    columns: usize,
    rows: usize,
    /// Cuándo llegó cada una.
    since: Vec<Option<f64>>,
    more: Receiver<(usize, ColorImage)>,
}

impl Shelf {
    fn new(ui: &Ui, page: Page, cell: [usize; 2]) -> Shelf {
        let n = page.len();
        let columns = (2048 / cell[0]).max(1);
        let rows = n.div_ceil(columns).max(1);
        let (send, more) = channel();
        // Se reparten las tarjetas entre varios hilos, primero las de arriba.
        const LANES: usize = 4;
        for k in 0..LANES {
            let send = send.clone();
            _ = std::thread::Builder::new().name("lex-tarjetas".into()).spawn(move || {
                for i in (k..n).step_by(LANES) {
                    let Some(mut p) = page.portrait(i, false, cell) else { continue };
                    // Si ya no se quieren, se deja.
                    if send.send((i, image(&p.draw()))).is_err() {
                        return;
                    }
                }
            });
        }
        let blank = ColorImage::filled([columns * cell[0], rows * cell[1]], Color32::TRANSPARENT);
        Shelf { texture: ui.ctx().load_texture("lex-tarjetas", blank, TextureOptions::LINEAR), cell, columns, rows, since: vec![None; n], more }
    }
    fn gather(&mut self, now: f64) {
        for (i, image) in self.more.try_iter().take(6) {
            self.texture.set_partial([i % self.columns * self.cell[0], i / self.columns * self.cell[1]], image, TextureOptions::LINEAR);
            self.since[i] = Some(now);
        }
    }
    fn part(&self, i: usize) -> Rect {
        let one = vec2(1.0 / self.columns as f32, 1.0 / self.rows as f32);
        Rect::from_min_size(pos2((i % self.columns) as f32 * one.x, (i / self.columns) as f32 * one.y), one)
    }
}

fn normal(s: &str) -> String {
    s.to_lowercase().chars().map(|c| match c { 'á' => 'a', 'é' => 'e', 'í' => 'i', 'ó' => 'o', 'ú' | 'ü' => 'u', c => c }).collect()
}

/// Desde dónde se ve mejor cada cosa.
fn best_view(slot: Slot) -> f32 {
    match slot {
        Slot::Cape => 207.0,
        Slot::Wings => 198.0,
        Slot::Pet => 328.0,
        // De lado: lo que dejas atrás.
        Slot::Trail => 58.0,
        Slot::Aura | Slot::Hit | Slot::Kill | Slot::Death => 24.0,
        Slot::Head => 330.0,
        Slot::Body => 208.0,
        Slot::Torso => 332.0,
        Slot::Hands => 28.0,
        // De medio lado: se ve lo que lleva y dónde pega.
        Slot::Arm(_) => 56.0,
    }
}

pub struct Closet {
    pub slot: Slot,
    pub act: Act,
    /// Qué alas se ven: todas, las grandes o las pequeñas.
    pub size: usize,
    /// Qué armas se ven: los juegos enteros, o las de una herramienta.
    pub tool: Option<Tool>,
    turn: Turn,
    doll: Doll,
    peek: Option<Bench<(Spot, [usize; 2]), (Spot, ColorImage)>>,
    peeked: Option<(Spot, TextureHandle)>,
    shelves: [Option<Shelf>; Page::COUNT],
}

impl Default for Closet {
    fn default() -> Self {
        Closet {
            slot: Slot::Cape,
            act: Act::Still,
            size: 0,
            tool: None,
            turn: Turn::new(best_view(Slot::Cape)),
            doll: Doll::default(),
            peek: None,
            peeked: None,
            shelves: std::array::from_fn(|_| None),
        }
    }
}

/// Cambia una textura; si mide lo mismo, sin crear otra.
fn refresh(ui: &Ui, texture: &mut Option<TextureHandle>, image: Arc<ColorImage>) {
    match texture {
        Some(t) if t.resolution() == image.resolution() => t.set_partial([0, 0], image, TextureOptions::LINEAR),
        _ => *texture = Some(ui.ctx().load_texture("lex-vista", image, TextureOptions::LINEAR)),
    }
}

const GAP: f32 = 12.0;
/// Alto del pie de cada tarjeta, con su nombre.
const FOOT: f32 = 30.0;

impl Closet {
    /// Qué tarjetas se ven sin buscar nada.
    fn page(&self) -> Page {
        match self.slot {
            Slot::Arm(_) => self.tool.map_or(Page::Sets, |t| Page::One(Slot::Arm(t))),
            s => Page::One(s),
        }
    }
    /// Cuántos hay de este tipo, para la cabecera: «32 capas», «35 para la cabeza».
    pub fn count(&self) -> String {
        let n = self.page().len();
        match self.slot {
            Slot::Head => format!("{n} para la cabeza"),
            Slot::Body => format!("{n} para la espalda"),
            Slot::Torso => format!("{n} para el torso"),
            Slot::Hands => format!("{n} para las manos"),
            Slot::Arm(_) if self.tool.is_none() => format!("{n} juegos, en 3D"),
            Slot::Arm(_) => format!("{n} diseños, en 3D"),
            s => format!("{n} {}", s.name().to_lowercase()),
        }
    }

    pub fn turn_to(&mut self, slot: Slot) {
        let slot = slot.tab();
        if self.slot != slot {
            // Una estela se ve al moverse.
            if slot == Slot::Trail {
                self.act = Act::Run;
            } else if self.slot == Slot::Trail {
                self.act = Act::Still;
            }
            self.slot = slot;
            self.turn.to(best_view(slot));
        }
    }

    /// Dibuja la página. Devuelve lo que hay que ponerse o quitarse.
    pub fn show(&mut self, ui: &mut Ui, kit: &mut Kit, dress: &Dress, search: &str, r: Rect) -> Vec<(Slot, Option<usize>)> {
        let wide = (r.width() * 0.42).clamp(280.0, 440.0).round();
        let side = Rect::from_min_max(pos2(r.right() - 20.0 - wide, r.top()), r.max - vec2(20.0, 20.0));
        let left = Rect::from_min_max(pos2(r.left() + 20.0, r.top()), pos2(side.left() - 16.0, r.bottom()));
        let bottom = self.tabs(ui, kit, dress, left);
        let grid = Rect::from_min_max(pos2(left.left(), bottom + 14.0), left.max);
        let picked = self.cards(ui, kit, dress, search, grid);
        let taken = self.figure(ui, kit, dress, side);
        kit.flow(ui.ctx());
        picked.or(taken).map_or(Vec::new(), |(page, to)| page.change(to))
    }

    /// Los tipos, en filas que llenan el ancho; si no caben en dos, en tres: lo que te
    /// pones, lo que llevas contigo y los efectos. Un punto verde marca lo que llevas.
    fn tabs(&mut self, ui: &mut Ui, kit: &mut Kit, dress: &Dress, r: Rect) -> f32 {
        const H: f32 = 32.0;
        const GAP: f32 = 6.0;
        /// Lo que puede encoger cada uno.
        const SQUEEZE: f32 = 12.0;
        let words = Slot::TABS.map(|s| ui.painter().layout_no_wrap(s.title().into(), if self.slot == s { strong(12.5) } else { plain(12.5) }, WHITE));
        let need = |from: usize, n: usize| words[from..from + n].iter().map(|g| g.size().x + 40.0).sum::<f32>() + GAP * (n - 1) as f32;
        let wide = need(0, 7) - SQUEEZE * 7.0 <= r.width();
        let rows: &[usize] = if wide { &[7, 6] } else { &[5, 4, 4] };
        let (mut top, mut from) = (r.top(), 0);
        for &n in rows {
            let row = &Slot::TABS[from..from + n];
            // Lo que sobra o falta se reparte entre todos.
            let more = ((r.width() - need(from, n)) / n as f32).clamp(-SQUEEZE, 60.0);
            let words = words[from..from + n].iter().cloned();
            from += n;
            let mut x = r.left();
            for (slot, g) in row.iter().zip(words) {
                let on = self.slot == *slot;
                let w = g.size().x + 40.0 + more;
                let b = kit::snap(ui, Rect::from_min_size(pos2(x, top), vec2(w, H)));
                let id = ui.scope_id().with(("tipo", slot));
                let response = ui.interact(b, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                let hot = kit.hover(ui, id, response.hovered());
                let lit = kit.ease(ui, id.with("elegido"), on, 0.14);
                let p = ui.painter();
                p.rect(b, 10.0, mix(mix(CARD, CARD_HI, hot), hex(0x2C3546), lit), Stroke::new(kit::line(ui, 1.0), mix(HAIR, Color32::from_white_alpha(46), lit)), StrokeKind::Inside);
                let ink = mix(mix(DIM, WHITE, hot), WHITE, lit);
                let from = b.center().x - (g.size().x + 20.0) / 2.0;
                icon(p, pos2(from + 7.0, b.center().y), 14.0, slot_icon(*slot), ink);
                p.galley_with_override_text_color(pos2(from + 20.0, b.center().y - g.size().y / 2.0).round(), g, ink);
                if dress.worn[dress.shown(*slot).index()].is_some() {
                    p.circle_filled(pos2(b.right() - 6.5, b.top() + 6.5), 2.75, GREEN);
                }
                if response.clicked() {
                    self.turn_to(*slot);
                }
                x += w + GAP;
            }
            top += H + GAP;
        }
        top - GAP
    }

    fn cards(&mut self, ui: &mut Ui, kit: &mut Kit, dress: &Dress, search: &str, r: Rect) -> Option<(Page, Option<usize>)> {
        let wanted = normal(search.trim());
        let mut r = r;
        let mut shown = 0;
        if wanted.is_empty() {
            // Las alas, también por tamaño; las armas, por juegos o de una en una.
            let chips: Option<(f32, Vec<&str>, usize)> = match self.slot {
                Slot::Wings => Some((330.0, vec!["Todas", "Grandes", "Pequeñas"], self.size)),
                Slot::Arm(_) => Some((560.0, std::iter::once("Juegos").chain(Tool::ALL.map(Tool::name)).collect(), self.tool.map_or(0, |t| t as usize + 1))),
                _ => None,
            };
            if let Some((most, names, on)) = chips {
                let bar = Rect::from_min_size(r.min, vec2((r.width() - 14.0).min(most), 32.0));
                let on = sizes(ui, kit, bar, &names, on);
                match self.slot {
                    Slot::Wings => (self.size, shown) = (on, on),
                    _ => self.tool = on.checked_sub(1).map(|i| Tool::ALL[i]),
                }
                r.min.y += 32.0 + GAP;
            }
        }
        let list = |page: Page, fits: &dyn Fn(usize) -> bool| (page, (0..page.len()).filter(|i| fits(*i)).collect::<Vec<usize>>());
        let mut groups = if wanted.is_empty() {
            let page = self.page();
            vec![list(page, &|i| shown == 0 || catalog::of(self.slot)[i].small() == (shown == 2))]
        } else {
            // Al buscar se mira en todos los tipos; de las armas salen los juegos enteros,
            // o las de una herramienta si es su nombre.
            let mut all = Vec::new();
            for tab in Slot::TABS {
                if tab.tool().is_none() {
                    all.push(list(Page::One(tab), &|i| normal(catalog::of(tab)[i].name).contains(&wanted)));
                    continue;
                }
                all.push(list(Page::Sets, &|i| normal(SETS[i][0].name).contains(&wanted) || "armas".starts_with(&wanted)));
                all.extend(Tool::ALL.map(|t| list(Page::One(Slot::Arm(t)), &|_| wanted.len() > 2 && normal(t.name()).starts_with(&wanted))));
            }
            all
        };
        groups.retain(|g| !g.1.is_empty());
        if groups.is_empty() {
            text(ui.painter(), pos2(r.center().x, r.top() + 120.0), Align2::CENTER_CENTER, "Ningún cosmético se llama así", plain(14.0), FAINT);
            return None;
        }
        let width = r.width() - 14.0;
        let columns = ((width + GAP) / (138.0 + GAP)).round().max(1.0);
        let w = ((width - GAP * (columns - 1.0)) / columns).floor();
        let h = (w * 0.76).round() + FOOT;
        let mut out = None;
        let mut hovered = None;
        let mut child = ui.new_child(UiBuilder::new().max_rect(Rect::from_min_max(r.min, pos2(r.right() + 4.0, r.bottom()))).id_salt("cuadro-cosmeticos"));
        // Cada tipo recuerda por dónde ibas.
        ScrollArea::vertical().auto_shrink(false).id_salt(("cosmeticos", self.page(), wanted.is_empty(), shown)).show(&mut child, |ui| {
            for (page, list) in &groups {
                let head = if wanted.is_empty() { 1.0 } else { 30.0 };
                let rows = list.len().div_ceil(columns as usize) as f32;
                let (_, space) = ui.allocate_space(vec2(width, head + rows * (h + GAP) + 8.0));
                if !wanted.is_empty() {
                    text(ui.painter(), space.min + vec2(2.0, 13.0), Align2::LEFT_CENTER, page.title(), strong(14.0), WHITE);
                }
                for (n, i) in list.iter().enumerate() {
                    let (column, row) = ((n % columns as usize) as f32, (n / columns as usize) as f32);
                    let card = kit::snap(ui, Rect::from_min_size(space.min + vec2(column * (w + GAP), head + row * (h + GAP)), vec2(w, h)));
                    if ui.is_rect_visible(card) {
                        let (clicked, over) = self.card(ui, kit, dress, card, (*page, *i));
                        if over {
                            hovered = Some((*page, *i));
                        }
                        if clicked {
                            out = Some((*page, (!page.on(dress, *i)).then_some(*i)));
                        }
                    }
                }
            }
        });
        // El de debajo del ratón se mueve en su tarjeta.
        if let Some(spot) = hovered
            && let Some(shelf) = &self.shelves[spot.0.index()]
        {
            let bench = self.peek.get_or_insert_with(|| Bench::new(peek));
            if let Some((what, image)) = bench.ask((spot, shelf.cell)) {
                let mut texture = self.peeked.take().map(|p| p.1);
                refresh(ui, &mut texture, Arc::new(image));
                self.peeked = texture.map(|t| (what, t));
            }
        }
        match out {
            Some((Page::One(slot), Some(_))) => {
                self.turn_to(slot);
                self.tool = slot.tool().or(self.tool);
            }
            Some((Page::Sets, Some(_))) => {
                self.turn_to(Slot::Arm(Tool::Sword));
                self.tool = None;
            }
            _ => {}
        }
        // Se pierden con suavidad abajo.
        let clear = Color32::from_rgba_unmultiplied(kit::BACK.r(), kit::BACK.g(), kit::BACK.b(), 0);
        let fade = Rect::from_min_max(pos2(r.left() - 2.0, r.bottom() - 30.0), pos2(r.right() - 10.0, r.bottom()));
        kit::gradient(ui.painter(), fade, [clear, clear, kit::BACK, kit::BACK]);
        out
    }

    /// Una tarjeta: clic para ponérselo o quitárselo.
    fn card(&mut self, ui: &mut Ui, kit: &mut Kit, dress: &Dress, r: Rect, (page, i): Spot) -> (bool, bool) {
        let id = ui.scope_id().with(("cosmetico", page, i));
        let response = ui.interact(r, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let over = response.hovered();
        let hot = kit.hover(ui, id, over);
        let on = kit.ease(ui, id.with("puesto"), page.on(dress, i), 0.16);
        let now = ui.input(|i| i.time);
        let art = Rect::from_min_max(r.min, pos2(r.right(), r.bottom() - FOOT));
        let ppp = ui.ctx().pixels_per_point();
        let shelf = self.shelves[page.index()].get_or_insert_with(|| Shelf::new(ui, page, [(art.width() * ppp).round() as usize, (art.height() * ppp).round() as usize]));
        shelf.gather(now);
        let p = ui.painter();
        p.rect_filled(r, 13.0, mix(CARD, CARD_HI, hot));
        // Con luz detrás también se ve lo oscuro.
        glow(p, art, art.center(), art.width() * 0.56, mix(hex(0x3B4860), hex(0x4C5C7A), hot));
        let foot = Rect::from_min_max(pos2(r.left(), art.bottom()), r.max);
        p.rect_filled(foot, CornerRadius { nw: 0, ne: 0, sw: 13, se: 13 }, mix(Color32::from_black_alpha(46), tint(GREEN, 0.16), on));
        if let Some(since) = shelf.since[i] {
            let shown = (((now - since) / 0.2) as f32).clamp(0.0, 1.0);
            let live = self.peeked.as_ref().filter(|l| l.0 == (page, i));
            let k = if live.is_some() { hot } else { 0.0 };
            // Con las dos a medias se vería a través: la quieta no se va del todo
            // hasta que la otra la tapa.
            if k < 1.0 {
                kit::quad(p, shelf.texture.id(), art, shelf.part(i), Color32::WHITE.gamma_multiply(shown * (1.0 - k).powf(0.4)));
            }
            if let Some((_, t)) = live {
                kit::quad(p, t.id(), art, kit::FULL, Color32::WHITE.gamma_multiply(k.powf(0.4)));
            }
        }
        p.rect_stroke(r, 13.0, Stroke::new(kit::line(ui, 1.0 + 0.6 * on), mix(mix(HAIR, Color32::from_white_alpha(34), hot), GREEN, on)), StrokeKind::Inside);
        let room = if on > 0.0 { 16.0 * on } else { 0.0 };
        let name = |size: f32| p.layout_no_wrap(page.name(i).into(), strong(size), mix(mix(DIM, WHITE, hot), WHITE, on));
        let mut g = name(12.5);
        if g.size().x + room > foot.width() - 14.0 {
            g = name(11.0);
        }
        let left = foot.center().x - (g.size().x + room) / 2.0;
        if on > 0.0 {
            mark(p, pos2(left + 5.0, foot.center().y), 12.0, sign::CHECK, GREEN.gamma_multiply(on));
        }
        p.with_clip_rect(foot.shrink2(vec2(6.0, 0.0)).intersect(p.clip_rect())).galley(pos2(left + room, foot.center().y - g.size().y / 2.0).round(), g, WHITE);
        (response.clicked(), over)
    }

    /// Tu personaje con lo que lleves puesto.
    fn figure(&mut self, ui: &mut Ui, kit: &mut Kit, dress: &Dress, r: Rect) -> Option<(Page, Option<usize>)> {
        const LOW: f32 = 92.0;
        let id = ui.scope_id().with("personaje");
        let page = self.page();
        self.doll.focus = Some(match page {
            Page::One(slot) => slot,
            // De un juego, cada vez con una de las que lleva.
            Page::Sets => {
                let all: Vec<Slot> = Tool::ALL.map(Slot::Arm).into_iter().filter(|s| dress.worn[s.index()].is_some()).collect();
                let turn = (ui.input(|i| i.time) / 3.0) as usize;
                all.get(turn % all.len().max(1)).copied().unwrap_or(self.slot)
            }
        });
        figure(ui, kit, &mut self.doll, &mut self.turn, dress, self.act, best_view(self.slot), r, LOW);
        let foot = Rect::from_min_max(pos2(r.left() + 1.0, r.bottom() - LOW), r.max - vec2(1.0, 1.0));

        // Debajo: qué llevas de este tipo y cómo quieres verlo moverse.
        let worn = match page {
            Page::One(slot) => dress.worn[slot.index()].and_then(|i| catalog::of(slot).get(i)).map(|i| i.name.to_string()),
            Page::Sets => match (dress.set(), Tool::ALL.into_iter().filter(|t| dress.worn[Slot::Arm(*t).index()].is_some()).count()) {
                (Some(i), _) => Some(page.name(i).to_string()),
                (_, 0) => None,
                (_, 1) => Some("1 herramienta".into()),
                (_, n) => Some(format!("{n} herramientas")),
            },
        };
        let y = foot.top() + 18.0;
        let mut out = None;
        match worn {
            Some(name) => {
                let g = ui.painter().layout_no_wrap(name, strong(14.5), WHITE);
                let left = foot.center().x - (g.size().x + 32.0) / 2.0;
                let end = left + g.size().x;
                ui.painter().galley(pos2(left, y - g.size().y / 2.0).round(), g, WHITE);
                let b = Rect::from_center_size(pos2(end + 20.0, y), Vec2::splat(26.0));
                let off = kit.button(ui, b, "quitar", Some(sign::CLOSE), "", Look::Ghost);
                if off.hovered() {
                    kit.tip(b, if self.slot.tool().is_some() { "Volver al aspecto normal" } else { "Quitar" });
                }
                if off.clicked() {
                    out = Some((page, None));
                }
            }
            None => _ = text(ui.painter(), pos2(foot.center().x, y), Align2::CENTER_CENTER, if self.slot.tool().is_some() { "Aspecto normal" } else { "Nada puesto" }, plain(13.5), FAINT),
        }
        let (w, h) = (((foot.width() - 24.0) / 5.0).min(52.0).floor(), 34.0);
        let bar = Rect::from_center_size(pos2(foot.center().x, foot.bottom() - 28.0), vec2(w * 5.0, h)).translate(vec2(0.5, 0.5));
        ui.painter().rect(bar, 10.0, Color32::from_black_alpha(70), Stroke::new(1.0, HAIR), StrokeKind::Inside);
        for (i, act) in Act::ALL.into_iter().enumerate() {
            let b = Rect::from_min_size(bar.min + vec2(i as f32 * w, 0.0), vec2(w, h));
            let id = id.with(("postura", i));
            let response = ui.interact(b, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let hot = kit.hover(ui, id, response.hovered());
            let lit = kit.ease(ui, id.with("elegida"), self.act == act, 0.14);
            let p = ui.painter();
            p.rect_filled(b.shrink(3.0), 8.0, Color32::from_white_alpha((12.0 * hot + 26.0 * lit) as u8));
            icon(p, b.center(), 18.0, act_icon(act), mix(mix(FAINT, DIM, hot), WHITE, lit));
            if response.hovered() {
                kit.tip(b, act.name());
            }
            if response.clicked() {
                self.act = act;
            }
        }
        out
    }
}

/// Unos botones en fila de los que hay uno elegido. Devuelve cuál.
fn sizes(ui: &mut Ui, kit: &mut Kit, r: Rect, names: &[&str], chosen: usize) -> usize {
    let mut out = chosen;
    let r = kit::snap(ui, r);
    let w = r.width() / names.len() as f32;
    ui.painter().rect(r, 10.0, Color32::from_black_alpha(70), Stroke::new(kit::line(ui, 1.0), HAIR), StrokeKind::Inside);
    for (i, name) in names.iter().enumerate() {
        let b = Rect::from_min_size(r.min + vec2(i as f32 * w, 0.0), vec2(w, r.height()));
        let id = ui.scope_id().with(("talla", names.len(), i));
        let response = ui.interact(b, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let on = chosen == i;
        let hot = kit.hover(ui, id, response.hovered());
        let lit = kit.ease(ui, id.with("elegida"), on, 0.14);
        let p = ui.painter();
        p.rect_filled(b.shrink(3.0), 8.0, Color32::from_white_alpha((12.0 * hot + 26.0 * lit) as u8));
        text(p, b.center(), Align2::CENTER_CENTER, name, if on { strong(12.5) } else { plain(12.5) }, mix(mix(DIM, WHITE, hot), WHITE, lit));
        if response.clicked() {
            out = i;
        }
    }
    out
}

/// Cuánto gira al arrastrarlo: lo que tienes delante va hacia donde llevas el ratón,
/// como si lo cogieras con la mano.
pub(crate) fn turned(by: f32) -> f32 {
    by * 0.55
}

/// Lo mismo hacia abajo: enseña la coronilla. Se mira desde arriba con el ángulo en
/// negativo, y se empieza así, un poco por encima.
const OVER: f32 = -7.0;
fn tipped(pitch: f32, by: f32) -> f32 {
    (pitch - by * 0.3).clamp(-65.0, 30.0)
}

/// Por dónde se mira al personaje: se arrastra para girarlo, la rueda lo acerca
/// y con dos clics vuelve a su sitio.
pub(crate) struct Turn {
    yaw: f32,
    pitch: f32,
    zoom: f32,
    /// Hacia dónde está girando solo, y el impulso que lleva al soltarlo.
    goal: Option<f32>,
    spin: f32,
}

impl Turn {
    pub fn new(yaw: f32) -> Turn {
        Turn { yaw, pitch: OVER, zoom: 1.0, goal: None, spin: 0.0 }
    }
    fn to(&mut self, yaw: f32) {
        (self.goal, self.spin) = (Some(yaw), 0.0);
    }
    fn follow(&mut self, ui: &mut Ui, response: &egui::Response, r: Rect, home: f32) {
        let dt = ui.input(|i| i.unstable_dt).min(0.05);
        if response.dragged() {
            let by = response.drag_delta();
            self.goal = None;
            self.yaw += turned(by.x);
            self.pitch = tipped(self.pitch, by.y);
            self.spin = self.spin * 0.7 + (turned(by.x) / dt.max(1e-3)) * 0.3;
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        } else {
            self.yaw += self.spin * dt;
            self.spin *= (1.0 - dt * 4.5).max(0.0);
        }
        if response.double_clicked() {
            (self.goal, self.pitch, self.zoom, self.spin) = (Some(home), OVER, 1.0, 0.0);
        }
        if let Some(yaw) = self.goal {
            let far = (yaw - self.yaw + 180.0).rem_euclid(360.0) - 180.0;
            self.yaw += far * (dt * 7.0).min(1.0);
            if far.abs() < 0.2 {
                self.goal = None;
            }
        }
        if ui.rect_contains_pointer(r) {
            let by = ui.input(|i| i.smooth_scroll_delta().y);
            self.zoom = (self.zoom * (by * 0.0016).exp()).clamp(0.6, 2.2);
        }
    }
}

/// El personaje en su recuadro, con una luz detrás y sombra en el suelo. `home`:
/// por dónde se ve mejor. `low`: lo que se deja abajo para los botones.
#[allow(clippy::too_many_arguments)]
pub(crate) fn figure(ui: &mut Ui, kit: &mut Kit, doll: &mut Doll, turn: &mut Turn, dress: &Dress, act: Act, home: f32, r: Rect, low: f32) {
    let id = ui.scope_id().with("personaje");
    let response = ui.interact(r, id, Sense::click_and_drag()).on_hover_cursor(CursorIcon::Grab);
    turn.follow(ui, &response, r, home);
    let p = ui.painter();
    // Fondo con una luz detrás, y el suelo bajo los pies.
    p.rect_filled(r, 14.0, hex(0x151A23));
    glow(p, r, pos2(r.center().x, r.top() + r.height() * 0.42), r.width() * 0.78, hex(0x34425C));
    kit::soften(p, r, 14.0, kit::BACK);
    let stand = Rect::from_min_max(r.min, pos2(r.right(), r.bottom() - low));
    // Con alas, mascota o algo a la espalda se aleja un poco: que quepa todo.
    let on = |s: Slot| dress.worn[s.index()].is_some();
    let wide = kit.ease(ui, id.with("alas"), on(Slot::Wings), 0.35);
    let beside = kit.ease(ui, id.with("mascota"), on(Slot::Pet), 0.35);
    let back = kit.ease(ui, id.with("espalda"), on(Slot::Body), 0.35);
    let around = kit.ease(ui, id.with("aura"), on(Slot::Aura), 0.35);
    let arms = kit.ease(ui, id.with("arma"), doll.focus.is_some_and(|s| s.tool().is_some() && on(s)), 0.35);
    let near = stand.height() / 46.0;
    // Una baja y una muerte llenan varios bloques: se ven enteras, de más lejos.
    let scene = doll.focus.filter(|s| matches!(s, Slot::Kill | Slot::Death)).and_then(|s| catalog::of(s).get(dress.worn[s.index()]?)?.spark());
    let (far, up) = match scene {
        Some(s) => ((r.width() / s.room[0]).min(stand.height() / s.room[1]) / 16.0 / near, s.room[1] * 8.0 - 17.0),
        // Al elegir mascota tienen que caber los dos, sea como sea de grande.
        None if doll.focus == Some(Slot::Pet) && beside > 0.0 && doll.wide > 0.0 => (((r.width() / 2.0 - 10.0) / doll.wide / near).clamp(0.3, 1.0), 0.0),
        None => (1.0 - (0.32 * wide.max(around)).max(0.28 * arms).max(0.24 * back).max(0.12 * beside), 0.0),
    };
    let slow = if kit.still { 0.0 } else { 0.3 };
    let zoom = near * turn.zoom * ui.ctx().animate_value_with_time(id.with("lejos"), far, slow);
    doll.up = ui.ctx().animate_value_with_time(id.with("arriba"), up, slow);
    // La imagen ocupa todo el recuadro: las alas pueden salirse del sitio. Su
    // centro va donde está el personaje.
    let all = r.translate(vec2(0.0, stand.center().y - r.center().y));
    let clip = p.with_clip_rect(r.shrink(1.0).intersect(p.clip_rect()));
    // Cada uno con su sombra, donde pisaba en la imagen anterior.
    let flat = (turn.pitch.to_radians().sin().abs() * zoom).max(0.12 * zoom);
    let swim = kit.ease(ui, id.with("nada"), act == Act::Swim, 0.3);
    if doll.ready() {
        let shade = |at: [f32; 2], wide: f32, dark: f32| {
            for k in 0..5 {
                let size = vec2(wide * zoom, wide * flat) * (1.0 - k as f32 * 0.16);
                clip.add(egui::Shape::ellipse_filled(all.center() + vec2(at[0], at[1]) / ui.ctx().pixels_per_point(), size, Color32::from_black_alpha((26.0 * dark) as u8)));
            }
        };
        shade(doll.marks.feet, 11.0, 1.0 - swim);
        if let Some((at, high)) = doll.marks.friend {
            shade(at, 8.0, (1.0 - swim) / (1.0 + high * 0.12));
        }
    }
    doll.draw(ui, &clip, kit.still, all, dress, act, turn.yaw, turn.pitch, zoom);
    let p = ui.painter();
    p.rect_stroke(r, 14.0, Stroke::new(1.0, HAIR), StrokeKind::Inside);
    let foot = Rect::from_min_max(pos2(r.left() + 1.0, r.bottom() - low), r.max - vec2(1.0, 1.0));
    let clear = Color32::from_rgba_unmultiplied(0x15, 0x1A, 0x23, 0);
    let solid = Color32::from_rgba_unmultiplied(0x15, 0x1A, 0x23, 235);
    kit::gradient(p, Rect::from_min_max(foot.min - vec2(0.0, 22.0), pos2(foot.right(), foot.top() + 6.0)), [clear, clear, solid, solid]);
    p.rect_filled(Rect::from_min_max(foot.min + vec2(0.0, 6.0), foot.max), CornerRadius { nw: 0, ne: 0, sw: 13, se: 13 }, solid);
    if turn.goal.is_none() && response.hovered() && !response.dragged() && turn.spin.abs() < 1.0 {
        let shown = kit.hover(ui, id.with("ayuda"), true);
        text(ui.painter(), pos2(r.center().x, r.top() + 18.0), Align2::CENTER_CENTER, "Arrastra para girarlo", plain(SMALL), FAINT.gamma_multiply(shown));
    }
}

/// Una luz redonda que se apaga hacia fuera, recortada a un recuadro.
pub(crate) fn glow(p: &egui::Painter, r: Rect, at: egui::Pos2, radius: f32, color: Color32) {
    let mut m = egui::Mesh::default();
    let clear = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 0);
    m.colored_vertex(at, color.gamma_multiply(0.75));
    let (rings, turns) = (6, 40);
    for i in 1..=rings {
        let t = i as f32 / rings as f32;
        // Se apaga como una luz de verdad: deprisa al principio.
        let k = (1.0 - t).powi(2) * 0.75;
        for j in 0..turns {
            let a = j as f32 / turns as f32 * std::f32::consts::TAU;
            m.colored_vertex(at + egui::Vec2::angled(a) * radius * t, if i == rings { clear } else { color.gamma_multiply(k) });
        }
    }
    for j in 0..turns {
        let next = (j + 1) % turns;
        m.add_triangle(0, 1 + j, 1 + next);
        for i in 0..rings - 1 {
            let (a, b) = (1 + i * turns, 1 + (i + 1) * turns);
            m.add_triangle(a + j, b + j, b + next);
            m.add_triangle(a + j, b + next, a + next);
        }
    }
    p.with_clip_rect(r.intersect(p.clip_rect())).add(egui::Shape::mesh(m));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Una skin gris con la nariz roja y la coronilla verde.
    fn painted() -> Skin {
        let mut skin = Skin::default();
        for y in 0..16 {
            for x in 8..16 {
                let c = if y < 8 { [0, 255, 0, 255] } else if (11..13).contains(&x) { [255, 0, 0, 255] } else { continue };
                skin.picture.px[y * 64 + x] = c;
            }
        }
        skin
    }
    /// Cuántos puntos de ese color se ven y hacia dónde caen, desde el centro.
    fn seen(yaw: f32, pitch: f32, which: usize) -> (usize, f32) {
        let (w, h) = (240, 320);
        let mut stage = Stage::new(&painted());
        stage.run(0.1, Act::Still.at(0.0).0);
        let picture = stage.draw(View { yaw, pitch, center: stage.center(), zoom: 7.0 }, w, h, 1);
        let strong = |p: &[u8; 4]| p[3] > 200 && p[which] > 90 && (0..3).all(|i| i == which || p[i] < p[which] / 3);
        let all: Vec<f32> = picture.px.iter().enumerate().filter(|(_, p)| strong(p)).map(|(i, _)| (i % w) as f32 - w as f32 / 2.0).collect();
        (all.len(), all.iter().sum::<f32>() / all.len().max(1) as f32)
    }

    /// Un juego de armas se pone y se quita entero, y se sabe cuándo está.
    #[test]
    fn a_set_is_worn_whole() {
        let mut dress = Dress::default();
        let mut wear = |dress: &mut Dress, page: Page, to: Option<usize>| page.change(to).into_iter().for_each(|(s, on)| dress.worn[s.index()] = on);
        assert_eq!((dress.set(), dress.shown(Slot::Arm(Tool::Sword))), (None, Slot::Arm(Tool::Sword)));
        wear(&mut dress, Page::Sets, Some(2));
        assert!(Page::Sets.on(&dress, 2) && !Page::Sets.on(&dress, 1));
        assert_eq!(dress.worn.iter().flatten().count(), 6);
        assert_eq!(dress.set(), Some(2));
        wear(&mut dress, Page::One(Slot::Arm(Tool::Sword)), None);
        assert_eq!((dress.set(), dress.shown(Slot::Arm(Tool::Sword))), (None, Slot::Arm(Tool::Pickaxe)));
        wear(&mut dress, Page::Sets, None);
        assert_eq!(dress.worn.iter().flatten().count(), 0);
    }

    #[test]
    fn it_turns_to_where_it_is_dragged() {
        let still = seen(0.0, 0.0, 0);
        assert!(still.0 > 50 && still.1.abs() < 3.0, "{still:?}");
        // Hacia la derecha la cara va a la derecha; hacia la izquierda, al revés.
        let (right, left) = (seen(turned(60.0), 0.0, 0), seen(turned(-60.0), 0.0, 0));
        assert!(right.1 > 8.0 && left.1 < -8.0, "{right:?} {left:?}");
        // Y hacia abajo enseña la coronilla.
        let (down, up) = (seen(0.0, tipped(0.0, 100.0), 1), seen(0.0, tipped(0.0, -100.0), 1));
        assert!(down.0 > 50 && up.0 == 0, "{down:?} {up:?}");
    }
}
