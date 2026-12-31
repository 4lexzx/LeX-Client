//! Las páginas que solo tiene el launcher: jugar, con tu personaje delante del
//! paisaje del juego, y «Más FPS».

use std::f32::consts::TAU;
use std::sync::mpsc::{Receiver, channel};

use egui::{Align2, Color32, ColorImage, CursorIcon, Mesh, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, TextureHandle, TextureId, TextureOptions, Ui, Vec2, pos2, vec2};
use lex_core::Config;
use lex_cosmetics::catalog::{self, Slot};
use lex_cosmetics::stage::{Act, Portrait};

use crate::closet::{Doll, Dress, SLOTS, glow, image, slot_icon, turned};
use crate::hud;
use crate::skins::Skins;
use crate::kit::{self, BACK, CARD, DIM, FAINT, GREEN, HAIR, Kit, Look, RED, SMALL, TEXT, WHITE, hex, icon, mark, mix, module_icon, plain, sign, strong, text, tint};

/// Cómo está el juego.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stage {
    Missing,
    Ready,
    /// Abriéndolo: qué se está haciendo y cuánto lleva, de 0 a 1.
    Busy(&'static str, f32),
    /// Abierto, pero sin LeX.
    Open,
    Active,
}

/// Lo que se le pide al launcher.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Order {
    Play,
    Speed(usize),
    /// Los ajustes gráficos de antes de LeX.
    Restore,
    Folder,
    /// Quitar LeX de Minecraft.
    Remove,
    /// Han cambiado las opciones de la propia ventana.
    Options,
    /// Buscar un archivo de skin y ponerla.
    AddSkin,
    /// Ponerse una de las guardadas.
    Skin(usize),
    DropSkin(usize),
    /// Brazos finos o normales.
    Arms(bool),
    Minimize,
    Maximize,
    Drag,
    Close,
}

/// Cada grupo de ajustes de «Más FPS».
pub struct Speed {
    pub name: &'static str,
    pub help: &'static str,
    pub changes: &'static [&'static str],
    sign: char,
}
pub const SPEEDS: [Speed; 2] = [
    Speed {
        name: "Equilibrado",
        help: "Quita lo que frena y apenas se nota. El juego se ve casi igual.",
        changes: &["FPS sin límite", "Sin nubes, sombras ni niebla pesada", "Sin bordes suavizados", "Distancia de 10 chunks como mucho"],
        sign: sign::SCALES,
    },
    Speed {
        name: "Máximos FPS",
        help: "Todo lo que se pueda quitar, fuera. Para PvP y para PC justos.",
        changes: &["Todo lo de Equilibrado", "Gráficos simples y hojas macizas", "Sin luz suave ni cielos", "Distancia de 6 chunks como mucho"],
        sign: sign::ROCKET,
    },
];

/// Lo que el launcher sabe del juego y de sí mismo.
pub struct Launch {
    pub version: Option<String>,
    pub stage: Stage,
    /// Lo último que pasó, y si fue bien.
    pub note: Option<(bool, String)>,
    /// Tu nombre en el juego.
    pub name: String,
    /// Las caras del paisaje: delante, derecha, detrás, izquierda, arriba y abajo.
    pub sky: Option<[TextureId; 6]>,
    /// Ajustes de FPS puestos ahora, y los que esperan a que se cierre el juego
    /// (`None` dentro = los de antes de LeX).
    pub speed: Option<usize>,
    pub pending: Option<Option<usize>>,
    pub can_restore: bool,
    /// Cómo tiene el juego sus gráficos: nombre, valor y si ayuda.
    pub facts: Vec<(&'static str, String, bool)>,
    /// Qué hace la ventana al abrirse el juego: 0 se minimiza, 1 se cierra, 2 nada.
    pub after: usize,
    pub maximized: bool,
    pub skins: Skins,
}

impl Launch {
    /// Los ajustes de FPS que valen ahora: los elegidos, aunque estén esperando.
    fn chosen(&self) -> Option<usize> {
        self.pending.unwrap_or(self.speed)
    }
}

/// A dónde lleva una tarjeta.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Go {
    Order(Order),
    Closet(Slot),
    Skins,
    Speed,
}

/// Dibujos de lo que llevas puesto, hechos en otro hilo.
#[derive(Default)]
struct Thumbs {
    wanted: [Option<usize>; SLOTS],
    side: usize,
    seen: [Option<TextureHandle>; SLOTS],
    more: Option<Receiver<(usize, usize, ColorImage)>>,
}

impl Thumbs {
    fn update(&mut self, ui: &Ui, dress: &Dress, side: usize) {
        if self.wanted != dress.worn || self.side != side {
            let changed: Vec<(usize, usize)> = Slot::TABS.map(|t| dress.shown(t).index()).into_iter().filter(|i| self.side != side || self.wanted[*i] != dress.worn[*i] || self.seen[*i].is_none()).filter_map(|i| Some((i, dress.worn[i]?))).collect();
            for i in 0..SLOTS {
                if self.side != side || self.wanted[i] != dress.worn[i] {
                    self.seen[i] = None;
                }
            }
            (self.wanted, self.side) = (dress.worn, side);
            let (send, more) = channel();
            self.more = Some(more);
            let ctx = ui.ctx().clone();
            _ = std::thread::Builder::new().name("lex-puesto".into()).spawn(move || {
                for (slot, item) in changed {
                    if let Some(mut p) = Portrait::new(Slot::ALL[slot], item, false, [side, side])
                        && send.send((slot, item, image(&p.draw()))).is_err()
                    {
                        return;
                    }
                    ctx.request_repaint();
                }
            });
        }
        for (slot, item, image) in self.more.iter().flat_map(Receiver::try_iter) {
            if self.wanted[slot] == Some(item) {
                self.seen[slot] = Some(ui.ctx().load_texture("lex-puesto", image, TextureOptions::LINEAR));
            }
        }
    }
}

#[derive(Default)]
pub struct Home {
    doll: Doll,
    /// Lo que se ha girado al personaje con el ratón, y su impulso.
    turned: f32,
    spin: f32,
    /// Lo que sube el nombre por lo que lleve en la cabeza.
    hat: f32,
    thumbs: Thumbs,
    /// Lo que lleva abierta la ventana, sin contar cuando nadie mira.
    clock: f32,
}

/// El paisaje del juego visto desde dentro, girado `yaw` y `pitch` radianes.
/// `fov`: cuánto se ve de alto.
fn landscape(p: &Painter, r: Rect, faces: &[TextureId; 6], yaw: f32, pitch: f32, fov: f32) {
    const N: usize = 14;
    let focus = r.height() / 2.0 / (fov / 2.0).tan();
    let ((sy, cy), (sp, cp)) = (yaw.sin_cos(), pitch.sin_cos());
    let p = p.with_clip_rect(r.intersect(p.clip_rect()));
    for (i, texture) in faces.iter().enumerate() {
        let mut m = Mesh::with_texture(*texture);
        // Detrás de la cámara no hay nada que dibujar.
        let mut front = [[false; N + 1]; N + 1];
        for (row, seen) in front.iter_mut().enumerate() {
            for (column, seen) in seen.iter_mut().enumerate() {
                let (s, t) = (column as f32 / N as f32, row as f32 / N as f32);
                let (u, v) = (s * 2.0 - 1.0, t * 2.0 - 1.0);
                let [x, y, z] = match i {
                    0 => [u, -v, 1.0],
                    1 => [1.0, -v, -u],
                    2 => [-u, -v, -1.0],
                    3 => [-1.0, -v, u],
                    4 => [u, 1.0, v],
                    _ => [u, -1.0, -v],
                };
                let (x, z) = (x * cy - z * sy, x * sy + z * cy);
                let (y, z) = (y * cp - z * sp, y * sp + z * cp);
                *seen = z > 0.12;
                let deep = z.max(0.12);
                m.vertices.push(egui::epaint::Vertex { pos: r.center() + vec2(x, -y) / deep * focus, uv: pos2(s, t), color: Color32::WHITE });
            }
        }
        for y in 0..N {
            for x in 0..N {
                if front[y][x] && front[y][x + 1] && front[y + 1][x] && front[y + 1][x + 1] {
                    let a = (y * (N + 1) + x) as u32;
                    let b = a + N as u32 + 1;
                    m.add_triangle(a, a + 1, b);
                    m.add_triangle(a + 1, b, b + 1);
                }
            }
        }
        if !m.indices.is_empty() {
            p.add(Shape::mesh(m));
        }
    }
}

/// Texto con aire entre letras.
fn spaced(p: &Painter, at: Pos2, s: &str, size: f32, gap: f32, color: Color32) -> Rect {
    let mut job = egui::text::LayoutJob::default();
    job.append(s, 0.0, egui::TextFormat { font_id: strong(size), extra_letter_spacing: gap, color, ..Default::default() });
    let g = p.layout_job(job);
    let r = Rect::from_min_size(pos2(at.x, at.y - g.size().y / 2.0).round(), g.size());
    p.galley(r.min, g, color);
    r
}

impl Home {
    /// La página de jugar. `r` llega hasta arriba: la cabecera va encima.
    pub fn play(&mut self, ui: &mut Ui, kit: &mut Kit, config: &Config, dress: &Dress, launch: &Launch, r: Rect) -> Option<Go> {
        if !kit.still {
            self.clock += ui.input(|i| i.unstable_dt).min(0.05);
            kit.flow(ui.ctx());
        }
        let low = 186.0;
        let hero = Rect::from_min_max(r.min, pos2(r.right(), r.bottom() - low));
        self.scene(ui, kit, config, dress, launch, hero);
        let out = self.start(ui, kit, config, launch, hero);
        let b = kit::snap(ui, Rect::from_min_size(pos2(r.right() - 28.0 - 134.0, hero.bottom() - 50.0), vec2(134.0, 34.0)));
        ui.painter().rect_filled(b, 9.0, Color32::from_black_alpha(130));
        let out = kit.button(ui, b, "skin", Some(sign::PERSON), "Cambiar skin", Look::Soft).clicked().then_some(Go::Skins).or(out);
        let row = Rect::from_min_max(pos2(r.left() + 28.0, hero.bottom() + 2.0), r.max - vec2(28.0, 26.0));
        let gap = 14.0;
        let side = (row.width() * 0.36).clamp(280.0, 400.0).floor();
        let out = self.worn(ui, kit, dress, Rect::from_min_max(row.min, pos2(row.right() - side - gap, row.bottom()))).or(out);
        speed_card(ui, kit, launch, Rect::from_min_max(pos2(row.right() - side, row.top()), row.max)).or(out)
    }

    /// El paisaje, moviéndose despacio, y tu personaje delante.
    fn scene(&mut self, ui: &mut Ui, kit: &mut Kit, config: &Config, dress: &Dress, launch: &Launch, r: Rect) {
        let t = self.clock;
        let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
        match &launch.sky {
            Some(faces) => landscape(&p, r, faces, -0.42 + 0.24 * (t * 0.045).sin(), -0.02 + 0.035 * (t * 0.071).sin(), 1.12),
            None => kit.backdrop(&p, r, vec2(0.5, 0.5)),
        }
        // Se oscurece donde hay letras y se funde con lo de abajo.
        let night = |a: u8| Color32::from_rgba_unmultiplied(BACK.r(), BACK.g(), BACK.b(), a);
        let middle = r.left() + r.width() * 0.66;
        kit::gradient(&p, Rect::from_min_max(r.min, pos2(middle, r.bottom())), [night(225), night(0), night(0), night(225)]);
        kit::gradient(&p, Rect::from_min_max(r.min, pos2(r.right(), r.top() + 96.0)), [night(150), night(150), night(0), night(0)]);
        kit::gradient(&p, Rect::from_min_max(pos2(r.left(), r.bottom() - 170.0), r.max), [night(0), night(0), BACK, BACK]);

        let zoom = r.height() / 54.0;
        let feet = pos2(r.right() - (r.width() * 0.33).min(365.0), r.bottom() - 34.0);
        let stand = Rect::from_center_size(feet - vec2(0.0, 16.0 * zoom), vec2(15.0, 34.0) * zoom);
        let id = ui.scope_id().with("personaje");
        let response = ui.interact(stand.expand2(vec2(5.0, 0.0) * zoom), id, Sense::click_and_drag()).on_hover_cursor(CursorIcon::Grab);
        let dt = ui.input(|i| i.unstable_dt).min(0.05);
        if response.dragged() {
            let by = turned(response.drag_delta().x);
            self.turned += by;
            self.spin = self.spin * 0.7 + by / dt.max(1e-3) * 0.3;
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        } else {
            self.turned += self.spin * dt;
            self.spin *= (1.0 - dt * 4.5).max(0.0);
        }
        if response.double_clicked() {
            (self.turned, self.spin) = (0.0, 0.0);
        }
        // Se balancea un poco: se ve lo que lleva por los lados.
        let yaw = 352.0 + 20.0 * (t * 0.42).sin() + self.turned;
        // Con sitio para la mascota, que puede volar por todo alrededor.
        let all = Rect::from_center_size(stand.center(), vec2(r.width() * 0.92, (stand.center().y - r.top()) * 2.0));
        // La sombra va debajo: se dibuja con lo que se sabe de la imagen anterior.
        let ppp = ui.ctx().pixels_per_point();
        let point = |at: [f32; 2]| all.center() + vec2(at[0], at[1]) / ppp;
        let shade = |at: Pos2, size: Vec2, dark: f32| {
            for k in 0..6 {
                p.add(Shape::ellipse_filled(at, size * zoom * (1.0 - k as f32 * 0.15), Color32::from_black_alpha((34.0 * dark) as u8)));
            }
        };
        if self.doll.ready() {
            shade(point(self.doll.marks.feet), vec2(10.0, 2.3), 1.0);
            if let Some((at, high)) = self.doll.marks.friend {
                shade(point(at), vec2(8.0, 1.9), 1.0 / (1.0 + high * 0.12));
            }
        }
        self.doll.draw(ui, &p, kit.still, all, dress, Act::Still, yaw, 4.0, zoom);
        if !launch.name.is_empty() && self.doll.ready() {
            // Justo encima de la cabeza, esté donde esté, y de lo que lleve en
            // ella: sube al momento y baja despacio, para no bailar con él.
            self.hat = (self.hat - dt * 1.5).max(self.doll.marks.hat);
            let head = point(self.doll.marks.head);
            hud::nametag(&p, kit, pos2(head.x, head.y - (3.4 + self.hat) * zoom), &launch.name, config.module("Nombre en F5"), 1.75);
        }
    }

    /// El botón de jugar y cómo está todo.
    fn start(&mut self, ui: &mut Ui, kit: &mut Kit, config: &Config, launch: &Launch, r: Rect) -> Option<Go> {
        let left = r.left() + 48.0;
        let y = r.top() + r.height() * 0.40;
        let p = ui.painter();
        let end = spaced(p, pos2(left, y), "MINECRAFT BEDROCK", 12.0, 1.6, mix(DIM, WHITE, 0.35)).right();
        if let Some(v) = &launch.version {
            let g = p.layout_no_wrap(v.clone(), strong(11.5), WHITE);
            let pill = Rect::from_min_size(pos2(end + 12.0, y - 11.0).round(), vec2(g.size().x + 18.0, 22.0));
            p.rect_filled(pill, 11.0, Color32::from_white_alpha(30));
            p.galley((pill.center() - g.size() / 2.0).round(), g, WHITE);
        }
        kit::brand(p, pos2(left - 2.0, y + 46.0), 46.0, WHITE, mix(kit.accent, WHITE, 0.15));
        let b = Rect::from_min_size(pos2(left, y + 92.0).round(), vec2(292.0, 64.0));
        let out = big_button(ui, kit, launch.stage, b).then_some(Go::Order(Order::Play));

        let key = config.theme.menu_key.label();
        let (tone, line) = match (&launch.note, launch.stage) {
            (_, Stage::Busy(..)) => (kit.accent, "Tarda unos segundos".to_string()),
            (Some((false, why)), _) => (RED, why.clone()),
            (_, Stage::Active) => (GREEN, format!("LeX está activo. Entra en un mundo y pulsa {key}.")),
            (Some((true, what)), _) => (GREEN, what.clone()),
            (_, Stage::Missing) => (RED, "Instala Minecraft for Windows desde Microsoft Store.".into()),
            (_, Stage::Open) => (kit::GOLD, "Minecraft está abierto sin LeX.".into()),
            (_, Stage::Ready) if launch.pending.is_some() => (GREEN, "Al jugar se pondrán los gráficos que has elegido.".into()),
            (_, Stage::Ready) => (GREEN, "Listo para jugar".into()),
        };
        let p = ui.painter();
        let at = pos2(b.left() + 5.0, b.bottom() + 25.0);
        p.circle_filled(at, 4.0, tone);
        p.circle_filled(at, 8.0, tint(tone, 0.22));
        kit::paragraph(p, pos2(at.x + 15.0, at.y - 9.0), 380.0, &line, TEXT, mix(DIM, WHITE, 0.45));
        out
    }

    /// Lo que llevas puesto.
    fn worn(&mut self, ui: &mut Ui, kit: &mut Kit, dress: &Dress, r: Rect) -> Option<Go> {
        const TABS: usize = Slot::TABS.len();
        // Las armas cuentan como una cosa, tengan el aspecto que tengan.
        let shown = Slot::TABS.map(|t| dress.shown(t));
        let n = shown.iter().filter(|s| dress.worn[s.index()].is_some()).count();
        let mut out = head(ui, kit, r, "cosmeticos", "Llevas puesto", &if n == 0 { "Nada".into() } else { format!("{n} de {TABS}") }).then_some(Go::Closet(Slot::TABS[0]));
        let body = Rect::from_min_max(r.min + vec2(17.0, 46.0), r.max - vec2(17.0, 16.0));
        const IN_ROW: usize = 7;
        const GAP: f32 = 9.0;
        let rows = TABS.div_ceil(IN_ROW);
        let size = vec2((body.width() + GAP) / IN_ROW as f32 - GAP, (body.height() + GAP) / rows as f32 - GAP);
        let side = size.x.min(size.y).max(1.0).floor();
        self.thumbs.update(ui, dress, (side * ui.ctx().pixels_per_point()).round() as usize);
        for (i, slot) in shown.into_iter().enumerate() {
            let at = vec2((i % IN_ROW) as f32 * (size.x + GAP), (i / IN_ROW) as f32 * (size.y + GAP));
            let b = kit::snap(ui, Rect::from_min_size(body.min + at, size));
            let id = ui.scope_id().with(("puesto", i));
            let response = ui.interact(b, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let hot = kit.hover(ui, id, response.hovered());
            let p = ui.painter();
            p.rect_filled(b, 10.0, mix(hex(0x141923), hex(0x1D2431), hot));
            let worn = dress.worn[slot.index()].and_then(|n| catalog::of(slot).get(n));
            match (&self.thumbs.seen[slot.index()], worn) {
                (Some(t), Some(_)) => {
                    glow(p, b, b.center(), size.x * 0.55, mix(hex(0x3B4860), hex(0x4C5C7A), hot));
                    kit::soften(p, b, 10.0, CARD);
                    kit::quad(p, t.id(), Rect::from_center_size(b.center(), Vec2::splat(side)).shrink(1.0), kit::FULL, Color32::WHITE);
                }
                _ => icon(p, b.center(), 17.0, slot_icon(slot), mix(hex(0x3A4458), DIM, hot)),
            }
            p.rect_stroke(b, 10.0, Stroke::new(kit::line(ui, 1.0), mix(HAIR, Color32::from_white_alpha(46), hot)), StrokeKind::Inside);
            if response.hovered() {
                kit.tip(b, format!("{}: {}", slot.title(), worn.map_or(if slot.tool().is_some() { "aspecto normal" } else { "nada puesto" }, |w| w.name)));
            }
            if response.clicked() {
                out = Some(Go::Closet(slot));
            }
        }
        out
    }

    /// La página de «Más FPS».
    pub fn speed(&mut self, ui: &mut Ui, kit: &mut Kit, launch: &Launch, r: Rect) -> Option<Order> {
        let r = Rect::from_min_max(pos2(r.left() + 24.0, r.top()), r.max - vec2(24.0, 24.0));
        let mut out = None;
        let gap = 16.0;
        let w = ((r.width() - gap) / 2.0).min(460.0).floor();
        let closed = !matches!(launch.stage, Stage::Open | Stage::Active | Stage::Busy(..));
        kit::paragraph(ui.painter(), r.min, r.width(), "Cambian los gráficos de Minecraft, no los de LeX. Puedes volver a como lo tenías cuando quieras.", TEXT, DIM);
        for (i, s) in SPEEDS.iter().enumerate() {
            let b = kit::snap(ui, Rect::from_min_size(r.min + vec2(i as f32 * (w + gap), 38.0), vec2(w, 300.0)));
            let on = launch.chosen() == Some(i);
            let p = ui.painter();
            p.rect(b, 16.0, CARD, Stroke::new(kit::line(ui, if on { 1.6 } else { 1.0 }), if on { GREEN } else { HAIR }), StrokeKind::Inside);
            let tile = Rect::from_min_size(b.min + vec2(20.0, 20.0), Vec2::splat(46.0));
            p.rect_filled(tile, 13.0, Color32::from_white_alpha(16));
            icon(p, tile.center(), 25.0, s.sign, WHITE);
            text(p, pos2(tile.right() + 14.0, tile.center().y), Align2::LEFT_CENTER, s.name, strong(17.0), WHITE);
            let tall = kit::paragraph(p, pos2(b.left() + 20.0, tile.bottom() + 14.0), w - 40.0, s.help, TEXT, DIM);
            for (n, line) in s.changes.iter().enumerate() {
                let at = pos2(b.left() + 27.0, tile.bottom() + 14.0 + tall + 24.0 + n as f32 * 25.0);
                mark(p, at, 13.0, sign::CHECK, GREEN);
                text(p, at + vec2(16.0, 0.0), Align2::LEFT_CENTER, line, plain(TEXT), WHITE);
            }
            let at = Rect::from_min_max(pos2(b.left() + 20.0, b.bottom() - 58.0), b.max - vec2(20.0, 18.0));
            let (icon, label, look) = if !on { (None, "Usar", Look::Main) } else if launch.pending.is_some() { (Some(sign::CHECK), "Al volver a jugar", Look::Yes) } else { (Some(sign::CHECK), "En uso", Look::Yes) };
            if kit.button(ui, at, ("fps", i), icon, label, look).clicked() && !on {
                out = Some(Order::Speed(i));
            }
        }
        let y = r.top() + 38.0 + 300.0 + 26.0;
        let p = ui.painter();
        text(p, pos2(r.left() + 2.0, y), Align2::LEFT_CENTER, "Tu Minecraft ahora", strong(14.0), WHITE);
        let wide = w * 2.0 + gap;
        if launch.can_restore {
            let b = Rect::from_min_size(pos2(r.left() + wide - 216.0, y - 17.0), vec2(216.0, 34.0));
            let waiting = launch.pending == Some(None);
            if kit.button(ui, b, "restaurar", Some(if waiting { sign::CHECK } else { sign::RESET }), if waiting { "Al volver a jugar" } else { "Volver a como estaba" }, if waiting { Look::Yes } else { Look::Soft }).clicked() && !waiting {
                out = Some(Order::Restore);
            }
        }
        let columns = 4;
        let cell = vec2((wide - gap * (columns as f32 - 1.0)) / columns as f32, 62.0);
        for (i, (name, value, good)) in launch.facts.iter().enumerate() {
            let at = r.min + vec2((i % columns) as f32 * (cell.x + gap), y - r.top() + 28.0 + (i / columns) as f32 * (cell.y + 12.0));
            let b = Rect::from_min_size(at, cell);
            let p = ui.painter();
            p.rect(b, 12.0, CARD, Stroke::new(1.0, HAIR), StrokeKind::Inside);
            text(p, b.min + vec2(14.0, 12.0), Align2::LEFT_TOP, name, plain(SMALL), FAINT);
            text(&p.with_clip_rect(b), b.min + vec2(14.0, 31.0), Align2::LEFT_TOP, value, strong(TEXT), WHITE);
            p.circle_filled(b.right_top() + vec2(-15.0, 19.0), 3.5, if *good { GREEN } else { kit::GOLD });
        }
        if !closed && launch.pending.is_some() {
            let y = y + 28.0 + 2.0 * (cell.y + 12.0) + 4.0;
            kit::paragraph(ui.painter(), pos2(r.left() + 2.0, y), wide, "Minecraft está abierto y guarda sus gráficos al cerrarse: los nuevos se pondrán la próxima vez que pulses Jugar.", SMALL, FAINT);
        }
        out
    }
}

/// El botón grande. Mientras se abre el juego, se va llenando.
fn big_button(ui: &mut Ui, kit: &mut Kit, stage: Stage, r: Rect) -> bool {
    let id = ui.scope_id().with("jugar");
    let busy = matches!(stage, Stage::Busy(..));
    let response = ui.interact(r, id, if busy { Sense::hover() } else { Sense::click() });
    let hot = kit.hover(ui, id, response.hovered() && !busy);
    let press = if response.is_pointer_button_down_on() && !busy { 1.0 } else { 0.0 };
    if !busy && response.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let r = r.translate(vec2(0.0, 1.5 * press));
    let p = ui.painter();
    let round = 15.0;
    let full = stage == Stage::Ready || stage == Stage::Open;
    if full {
        // Un resplandor verde detrás, que crece al acercar el ratón.
        let blur = (20.0 + 16.0 * hot) as u8;
        p.add(egui::epaint::Shadow { offset: [0, 6], blur, spread: 0, color: Color32::from_rgba_unmultiplied(28, 190, 108, (74.0 + 60.0 * hot) as u8) }.as_shape(r, round));
    }
    let (top, base, edge) = match stage {
        Stage::Ready | Stage::Open => (mix(hex(0x34CF80), WHITE, 0.12 * hot), mix(hex(0x189454), WHITE, 0.08 * hot), hex(0x0F5F37)),
        Stage::Missing => (hex(0x2A3240), hex(0x222935), hex(0x171C25)),
        _ => (hex(0x1D2633), hex(0x18202B), hex(0x10151D)),
    };
    // El canto de debajo le da cuerpo.
    p.rect_filled(r.translate(vec2(0.0, 4.0 - 2.5 * press)), round, edge);
    p.rect_filled(r, round, base);
    slope(p, r.shrink(0.5), round, top, base);
    p.rect_stroke(r, round, Stroke::new(1.0, Color32::from_white_alpha(if full { 52 } else { 24 })), StrokeKind::Inside);

    let label = |p: &Painter, sign: char, words: &str, size: f32, ink: Color32| {
        let mut job = egui::text::LayoutJob::default();
        job.append(words, 0.0, egui::TextFormat { font_id: strong(size), extra_letter_spacing: size * 0.055, color: ink, ..Default::default() });
        let g = p.layout_job(job);
        let wide = g.size().x + size + 12.0;
        let x = r.center().x - wide / 2.0;
        icon(p, pos2(x + size / 2.0, r.center().y), size * 1.12, sign, ink);
        p.galley(pos2(x + size + 12.0, r.center().y - g.size().y / 2.0).round(), g, ink);
    };
    match stage {
        Stage::Ready => label(p, sign::PLAY, "JUGAR", 23.0, WHITE),
        Stage::Open => label(p, sign::PLAY, "PONER LEX", 21.0, WHITE),
        Stage::Active => label(p, sign::PAD, "VOLVER AL JUEGO", 17.0, mix(GREEN, WHITE, 0.3 + 0.5 * hot)),
        Stage::Missing => label(p, sign::SEARCH, "BUSCAR MINECRAFT", 16.0, mix(DIM, WHITE, hot)),
        Stage::Busy(what, done) => {
            // Avanza con suavidad aunque llegue a saltos.
            let done = ui.ctx().animate_value_with_time(id.with("avance"), done.clamp(0.03, 1.0), kit.time(0.6));
            let full = Rect::from_min_size(r.min, vec2((r.width() * done).max(round * 2.0), r.height()));
            let p = ui.painter();
            p.rect_filled(full, round, hex(0x1C9B5B));
            slope(p, full.shrink(0.5), round, hex(0x2FCB7B), hex(0x1C9B5B));
            let turn = ui.input(|i| i.time) as f32 * 3.4;
            let center = pos2(r.left() + 32.0, r.center().y);
            let arc: Vec<Pos2> = (0..=20).map(|i| center + Vec2::angled(turn + i as f32 / 20.0 * TAU * 0.7) * 9.0).collect();
            p.add(Shape::line(arc, Stroke::new(2.4, WHITE)));
            text(p, pos2(r.left() + 54.0, r.center().y), Align2::LEFT_CENTER, what, strong(15.5), WHITE);
        }
    }
    response.clicked()
}

/// Un recuadro redondo que va de un color a otro de arriba abajo.
fn slope(p: &Painter, r: Rect, round: f32, top: Color32, bottom: Color32) {
    let mut m = Mesh::default();
    let mut point = |at: Pos2| m.colored_vertex(at, mix(top, bottom, (at.y - r.top()) / r.height()));
    point(r.center());
    let mut n = 0;
    for (corner, turn) in [(pos2(r.right() - round, r.top() + round), -90.0f32), (r.right_bottom() - Vec2::splat(round), 0.0), (pos2(r.left() + round, r.bottom() - round), 90.0), (r.left_top() + Vec2::splat(round), 180.0)] {
        for i in 0..=10 {
            point(corner + Vec2::angled((turn + 9.0 * i as f32).to_radians()) * round);
            n += 1;
        }
    }
    for i in 0..n {
        m.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    p.add(Shape::mesh(m));
}

/// Una tarjeta con su título, y a la derecha un dato y una flecha.
fn head(ui: &mut Ui, kit: &mut Kit, r: Rect, id: &str, name: &str, info: &str) -> bool {
    let id = ui.scope_id().with(("tarjeta", id));
    let response = ui.interact(r, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    let hot = kit.hover(ui, id, response.hovered());
    let p = ui.painter();
    p.rect(r, 16.0, CARD, Stroke::new(1.0, mix(HAIR, Color32::from_white_alpha(38), hot)), StrokeKind::Inside);
    let y = r.top() + 26.0;
    text(p, pos2(r.left() + 17.0, y), Align2::LEFT_CENTER, name, strong(14.5), WHITE);
    mark(p, pos2(r.right() - 20.0, y), 12.0, sign::RIGHT, mix(FAINT, WHITE, hot));
    text(p, pos2(r.right() - 34.0, y), Align2::RIGHT_CENTER, info, plain(SMALL), mix(FAINT, DIM, hot));
    response.clicked()
}

/// Los ajustes de FPS que hay puestos.
fn speed_card(ui: &mut Ui, kit: &mut Kit, launch: &Launch, r: Rect) -> Option<Go> {
    let mut out = head(ui, kit, r, "fps", "Más FPS", "").then_some(Go::Speed);
    let chosen = launch.chosen();
    let (sign, name, help) = match chosen {
        Some(i) => (SPEEDS[i].sign, SPEEDS[i].name, SPEEDS[i].help),
        None => (module_icon("FPS"), "Como lo tienes tú", "Los gráficos que elegiste en Minecraft."),
    };
    let body = Rect::from_min_max(r.min + vec2(17.0, 46.0), r.max - vec2(17.0, 16.0));
    let p = ui.painter();
    let tile = Rect::from_min_size(body.min, Vec2::splat(42.0));
    p.rect_filled(tile, 12.0, Color32::from_white_alpha(14));
    icon(p, tile.center(), 23.0, sign, if chosen.is_some() { GREEN } else { DIM });
    let words = pos2(tile.right() + 13.0, tile.top() + 1.0);
    text(p, words, Align2::LEFT_TOP, name, strong(14.5), WHITE);
    kit::paragraph(p, words + vec2(0.0, 21.0), body.right() - words.x, help, SMALL, DIM);
    // Uno se pone con un clic; para compararlos está la página.
    let (label, look) = if chosen == Some(1) { ("Ver mis gráficos", Look::Soft) } else { ("Poner máximos FPS", Look::Main) };
    let b = Rect::from_min_max(pos2(body.left(), body.bottom() - 36.0), body.max);
    if kit.button(ui, b, "fps-ya", None, label, look).clicked() {
        out = Some(if chosen == Some(1) { Go::Speed } else { Go::Order(Order::Speed(1)) });
    }
    out
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_PI_2;

    use super::*;

    /// Lo que se ve al mirar hacia cada lado es el centro de su cara.
    #[test]
    fn each_way_shows_its_own_face() {
        let ctx = egui::Context::default();
        let faces: [TextureId; 6] = std::array::from_fn(|i| TextureId::User(i as u64 + 10));
        for (face, yaw, pitch) in [(0, 0.0, 0.0), (1, FRAC_PI_2, 0.0), (2, 2.0 * FRAC_PI_2, 0.0), (3, -FRAC_PI_2, 0.0), (4, 0.0, FRAC_PI_2), (5, 0.0, -FRAC_PI_2)] {
            let r = Rect::from_min_size(Pos2::ZERO, vec2(400.0, 400.0));
            let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(r), ..Default::default() }, |ui| landscape(ui.painter(), r, &faces, yaw, pitch, 1.0));
            let over: Vec<u64> = std::mem::take(&mut out.shapes)
                .into_iter()
                .filter_map(|s| if let Shape::Mesh(m) = s.shape { Some(m) } else { None })
                .filter(|m| {
                    m.indices.chunks_exact(3).any(|t| {
                        let [a, b, c] = [t[0], t[1], t[2]].map(|i| m.vertices[i as usize].pos - r.center() - vec2(1.0, 1.0));
                        let turn = |a: Vec2, b: Vec2| a.x * b.y - a.y * b.x;
                        let s = [turn(a, b), turn(b, c), turn(c, a)];
                        s.iter().all(|v| *v > 0.0) || s.iter().all(|v| *v < 0.0)
                    })
                })
                .map(|m| if let TextureId::User(i) = m.texture_id { i - 10 } else { 99 })
                .collect();
            out.textures_delta.clear();
            assert_eq!(over, [face as u64], "mirando a {yaw} {pitch}");
        }
    }
}
