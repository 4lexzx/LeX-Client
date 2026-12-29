//! La ventana del launcher: el mismo menú que se abre dentro del juego, con la
//! página de jugar delante.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant, SystemTime};

use eframe::egui::{self, Color32, ColorImage, Context, CursorIcon, Rect, ResizeDirection, Sense, TextureHandle, TextureOptions, ViewportCommand, pos2, vec2};
use lex_core::config::Profiles;
use lex_core::{Config, Key};
use lex_pack::{Game, icons, panorama};
use lex_ui::closet::Dress;
use lex_ui::home::{Launch, Order, Stage};
use lex_ui::hud::HudData;
use lex_ui::kit::{self, Kit};
use lex_ui::menu::{Action, Env, Menu, Tab};
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

use crate::data::{self, Own};
use crate::skins::{self, Locker};
use crate::work::{Job, Status, Work};

pub const TITLE: &str = "LeX Client";
/// Tamaño al abrirse y el más pequeño.
pub const SIZE: [f32; 2] = [1180.0, 740.0];
pub const LEAST: [f32; 2] = [980.0, 640.0];

/// Los archivos que también escribe el cliente mientras juegas.
const SHARED: [&str; 4] = ["client.json", "loadout.json", "skin.png", "jugador.json"];

/// Lo que se saca del juego sin parar la ventana.
enum Found {
    Items(Vec<(String, ColorImage)>),
    Sky([ColorImage; 6]),
}

/// La tecla que se está eligiendo para un atajo. Un modificador solo cuenta al
/// soltarlo: puede ser el principio de una combinación.
#[derive(Default)]
struct Catch {
    on: bool,
    /// Las que ya estaban pulsadas al empezar.
    was: Vec<u8>,
    modifier: u8,
}

const MODIFIERS: [u8; 3] = [0x11, 0x12, 0x10];

impl Catch {
    fn look(&mut self, kit: &mut Kit, down: impl Fn(u8) -> bool) {
        if !kit.capturing {
            self.on = false;
            return;
        }
        // Los dos botones del ratón manejan la ventana; las variantes izquierda
        // y derecha de un modificador ya salen con su nombre común.
        let now: Vec<u8> = (3..=254u8).filter(|k| !(0xA0..=0xA5).contains(k) && down(*k)).collect();
        if !self.on {
            *self = Catch { on: true, was: now, modifier: 0 };
            return;
        }
        let mut new = now.iter().copied().filter(|k| !self.was.contains(k));
        // Con Ctrl ya pulsado, la que cuenta es la otra.
        let fresh = new.clone().find(|k| !MODIFIERS.contains(k)).or_else(|| new.next());
        self.was.retain(|k| now.contains(k));
        match fresh {
            Some(k) if !MODIFIERS.contains(&k) => {
                let [control, alt, shift] = MODIFIERS.map(|m| now.contains(&m));
                kit.captured = Some(Key { code: k.into(), control, alt, shift });
                self.on = false;
            }
            Some(k) => self.modifier = k,
            None if self.modifier != 0 && !MODIFIERS.iter().any(|m| now.contains(m)) => {
                kit.captured = Some(Key::new(self.modifier.into()));
                self.on = false;
            }
            None => {}
        }
    }
}

pub struct App {
    kit: Kit,
    menu: Menu,
    config: Config,
    /// Cuándo cambió algo que aún no se ha guardado.
    dirty: Option<Instant>,
    profiles: Profiles,
    data: HudData,
    dress: Dress,
    launch: Launch,
    work: Work,
    stamps: [Option<SystemTime>; SHARED.len()],
    next: Instant,
    entered: u32,
    found: Receiver<Found>,
    sky: Vec<TextureHandle>,
    catch: Catch,
    locker: Locker,
    /// La ventana, para que la de elegir archivos salga encima.
    window: isize,
    /// La respuesta de la ventana de elegir archivos, y si está abierta.
    files: (Sender<Option<PathBuf>>, Receiver<Option<PathBuf>>),
    asking: bool,
    /// Hasta cuándo se enseña lo que salió mal con una skin.
    noted: Option<Instant>,
    #[cfg(debug_assertions)]
    trial: Option<crate::trial::Trial>,
}

impl App {
    pub fn new(ctx: &Context, window: isize, play: bool) -> App {
        let game = Game::find();
        let letters = game.as_ref().and_then(|g| std::fs::read(g.content.join("data").join("fonts").join("Mojangles.ttf")).ok());
        let windows = std::env::var_os("WINDIR").and_then(|d| std::fs::read(std::path::Path::new(&d).join("Fonts").join("segoeui.ttf")).ok());
        kit::install_fonts(ctx, letters, windows);
        let mut kit = Kit::new(ctx);
        kit.clipboard = clipboard;

        let locker = Locker::new(game.clone());
        let (send, found) = channel();
        if let Some(game) = game {
            let ctx = ctx.clone();
            _ = std::thread::Builder::new().name("lex-dibujos".into()).spawn(move || {
                let vanilla = game.vanilla();
                let image = |i: lex_pack::Image| ColorImage::from_rgba_unmultiplied([i.w, i.h], i.px.as_flattened());
                if let Some(faces) = panorama::faces(&vanilla) {
                    _ = send.send(Found::Sky(faces.map(image)));
                    ctx.request_repaint();
                }
                let layers = game.current().map(|h| game.active(&h)).unwrap_or_default();
                let all = icons::all(&icons::Source::new(&layers, &vanilla));
                _ = send.send(Found::Items(all.into_iter().map(|(name, i)| (name, image(i))).collect()));
                ctx.request_repaint();
            });
        }

        let mut menu = Menu::default();
        menu.tab = Tab::Play;
        let mut app = App {
            kit,
            menu,
            config: Config::load(&data::dir().join(SHARED[0])),
            dirty: None,
            profiles: Profiles::new(&data::dir()),
            data: HudData::sample(3.1),
            dress: data::dress(data::skin()),
            launch: Launch { version: None, stage: Stage::Missing, note: None, name: data::name(), sky: None, speed: None, pending: None, can_restore: false, facts: Vec::new(), after: Own::load().after, maximized: false, skins: Default::default() },
            work: Work::start(ctx.clone()),
            stamps: SHARED.map(data::stamp),
            next: Instant::now(),
            entered: 0,
            found,
            sky: Vec::new(),
            catch: Catch::default(),
            locker,
            window,
            files: channel(),
            asking: false,
            noted: None,
            #[cfg(debug_assertions)]
            trial: crate::trial::Trial::asked(),
        };
        app.follow(ctx);
        app.look_skins();
        if play {
            app.work.ask(Job::Play);
        }
        app
    }

    /// Lo que cuenta el hilo del juego.
    fn follow(&mut self, ctx: &Context) {
        let Status { stage, note, version, speed, pending, can_restore, facts, checks: _, keys, entered } = self.work.status();
        let l = &mut self.launch;
        (l.stage, l.note, l.version, l.speed, l.pending, l.can_restore, l.facts) = (stage, note, version, speed, pending, can_restore, facts);
        if keys != self.kit.game_keys {
            if keys.make_room(&mut self.config) {
                self.dirty = Some(Instant::now());
            }
            self.kit.game_keys = keys;
        }
        if entered != self.entered {
            self.entered = entered;
            match l.after {
                0 => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
                1 => ctx.send_viewport_cmd(ViewportCommand::Close),
                _ => {}
            }
        }
    }

    /// Lo que el cliente ha cambiado mientras jugabas.
    fn refresh(&mut self) {
        if self.next > Instant::now() {
            return;
        }
        self.next = Instant::now() + Duration::from_secs(1);
        self.look_skins();
        let now = SHARED.map(data::stamp);
        let changed: Vec<bool> = now.iter().zip(&self.stamps).map(|(a, b)| a != b).collect();
        if changed[0] && self.dirty.is_some() {
            // Se está cambiando algo aquí: manda lo de aquí.
            return;
        }
        self.stamps = now;
        if changed[0] {
            self.config = Config::load(&data::dir().join(SHARED[0]));
            if self.kit.game_keys.make_room(&mut self.config) {
                self.dirty = Some(Instant::now());
            }
        }
        if changed[1] || changed[2] {
            let skin = if changed[2] { data::skin().or(self.dress.skin.take()) } else { self.dress.skin.take() };
            self.dress = data::dress(self.locker.skin().or(skin));
        }
        if changed[3] {
            self.launch.name = data::name();
        }
    }

    /// Tu skin puede cambiar aquí, en el juego o a mano en su carpeta.
    fn look_skins(&mut self) {
        let playing = self.playing();
        if self.locker.look(playing) {
            if let Some(skin) = self.locker.skin() {
                self.dress.skin = Some(skin);
            }
            let note = self.launch.skins.note.take();
            self.launch.skins = self.locker.view.clone();
            self.launch.skins.note = note;
        }
        if self.noted.is_some_and(|t| t.elapsed() > Duration::from_secs(7)) {
            (self.noted, self.launch.skins.note) = (None, None);
        }
    }
    fn playing(&self) -> bool {
        matches!(self.launch.stage, Stage::Active | Stage::Open | Stage::Busy(..))
    }

    /// Lo que se ha hecho con las skins, y si salió mal, por qué.
    fn done(&mut self, how: Result<(), String>) {
        self.launch.skins.note = how.err();
        self.noted = self.launch.skins.note.is_some().then(Instant::now);
        self.look_skins();
    }

    /// Guarda la skin de un archivo y se la pone.
    fn take(&mut self, file: &Path) {
        self.menu.tab = Tab::Skins;
        let playing = self.playing();
        let how = self.locker.add(file).and_then(|i| if self.locker.view.can { self.locker.put_on(i, playing) } else { Ok(()) });
        self.done(how);
        // Aunque no se pueda poner, ya está en la lista.
        let note = self.launch.skins.note.take();
        self.launch.skins = self.locker.view.clone();
        self.launch.skins.note = note;
    }

    fn save(&mut self) {
        if self.dirty.take().is_some() {
            _ = self.config.save(&data::dir().join(SHARED[0]));
            self.stamps[0] = data::stamp(SHARED[0]);
        }
    }

    fn gather(&mut self, ctx: &Context) {
        for f in self.found.try_iter() {
            match f {
                Found::Items(all) => {
                    self.kit.items = all
                        .into_iter()
                        .map(|(name, image)| {
                            // Los de píxeles gordos se ven nítidos; los de más detalle, suaves.
                            let how = if image.width() <= 32 { TextureOptions::NEAREST } else { TextureOptions::LINEAR };
                            let t = ctx.load_texture(format!("lex-{name}"), image, how);
                            (name, t)
                        })
                        .collect();
                }
                Found::Sky(faces) => {
                    self.sky = faces.into_iter().map(|f| ctx.load_texture("lex-cielo", f, TextureOptions::LINEAR)).collect();
                    self.launch.sky = Some(std::array::from_fn(|i| self.sky[i].id()));
                }
            }
        }
    }

    fn act(&mut self, ctx: &Context, action: Action) {
        match action {
            Action::Changed => self.dirty = Some(Instant::now()),
            Action::Wear(slot, on) => {
                data::wear(slot, on);
                self.dress.worn[slot.index()] = on;
                self.stamps[1] = data::stamp(SHARED[1]);
            }
            Action::Order(o) => match o {
                Order::Play => self.work.ask(Job::Play),
                Order::Speed(i) => self.work.ask(Job::Speed(i)),
                Order::Restore => self.work.ask(Job::Restore),
                Order::Remove => self.work.ask(Job::Remove),
                Order::Folder => _ = std::process::Command::new("explorer.exe").arg(data::dir()).spawn(),
                Order::Options => Own { after: self.launch.after, ..Own::load() }.save(),
                Order::Minimize => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
                Order::Maximize => ctx.send_viewport_cmd(ViewportCommand::Maximized(!self.launch.maximized)),
                Order::Drag => ctx.send_viewport_cmd(ViewportCommand::StartDrag),
                Order::Close => ctx.send_viewport_cmd(ViewportCommand::Close),
                Order::AddSkin => {
                    if !std::mem::replace(&mut self.asking, true) {
                        skins::ask(self.window, self.files.0.clone(), ctx.clone());
                    }
                }
                Order::Skin(i) => {
                    let how = self.locker.put_on(i, self.playing());
                    self.done(how);
                }
                Order::Arms(slim) => {
                    let how = self.locker.arms(slim, self.playing());
                    self.done(how);
                }
                Order::DropSkin(i) => {
                    self.locker.discard(i);
                    self.look_skins();
                }
            },
            // Solo existen dentro del juego.
            Action::Close | Action::EditHud(_) => {}
        }
    }
}

/// Sin el marco de Windows, los bordes para cambiar el tamaño se ponen aquí.
fn edges(ui: &mut egui::Ui, r: Rect) {
    const T: f32 = 5.0;
    const C: f32 = 14.0;
    let side = |a: egui::Pos2, b: egui::Pos2| Rect::from_min_max(a, b);
    let (l, t, rr, b) = (r.left(), r.top(), r.right(), r.bottom());
    for (name, at, way, cursor) in [
        ("n", side(pos2(l + C, t), pos2(rr - C, t + T)), ResizeDirection::North, CursorIcon::ResizeNorth),
        ("s", side(pos2(l + C, b - T), pos2(rr - C, b)), ResizeDirection::South, CursorIcon::ResizeSouth),
        ("o", side(pos2(l, t + C), pos2(l + T, b - C)), ResizeDirection::West, CursorIcon::ResizeWest),
        ("e", side(pos2(rr - T, t + C), pos2(rr, b - C)), ResizeDirection::East, CursorIcon::ResizeEast),
        ("no", Rect::from_min_size(r.left_top(), vec2(C, C) * 0.7), ResizeDirection::NorthWest, CursorIcon::ResizeNorthWest),
        ("ne", Rect::from_min_size(pos2(rr - C * 0.7, t), vec2(C, C) * 0.7), ResizeDirection::NorthEast, CursorIcon::ResizeNorthEast),
        ("so", Rect::from_min_size(pos2(l, b - C * 0.7), vec2(C, C) * 0.7), ResizeDirection::SouthWest, CursorIcon::ResizeSouthWest),
        ("se", Rect::from_min_size(pos2(rr - C, b - C), vec2(C, C)), ResizeDirection::SouthEast, CursorIcon::ResizeSouthEast),
    ] {
        let response = ui.interact(at, ui.scope_id().with(("borde", name)), Sense::drag());
        if response.hovered() || response.dragged() {
            ui.ctx().set_cursor_icon(cursor);
        }
        if response.drag_started() {
            ui.ctx().send_viewport_cmd(ViewportCommand::BeginResize(way));
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let (focused, small, whole) = ctx.input(|i| {
            let v = i.viewport();
            (v.focused.unwrap_or(true), v.minimized.unwrap_or(false), v.maximized.unwrap_or(false))
        });
        self.launch.maximized = whole;
        self.gather(&ctx);
        self.follow(&ctx);
        if let Ok(file) = self.files.1.try_recv() {
            self.asking = false;
            if let Some(file) = file {
                self.take(&file);
            }
        }
        // También se puede soltar el archivo encima de la ventana.
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        for file in dropped {
            self.take(&file);
        }
        self.refresh();
        // Detrás del juego no se gasta nada: solo se mira una vez por segundo.
        let playing = matches!(self.launch.stage, Stage::Active | Stage::Open);
        self.kit.still = small || (!focused && playing);
        self.kit.animations = self.config.theme.animations;
        ctx.request_repaint_after(Duration::from_secs(1));

        if self.kit.capturing {
            self.catch.look(&mut self.kit, |k| focused && unsafe { GetAsyncKeyState(k.into()) } < 0);
            ctx.request_repaint();
        } else {
            self.catch.on = false;
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                _ = self.menu.back();
            }
        }
        self.data = HudData::sample(ui.input(|i| i.time));
        let checks = self.work.status().checks;
        let mut env = Env { kit: &mut self.kit, config: &mut self.config, data: &self.data, profiles: &self.profiles, checks: &checks, dress: &self.dress, in_game: false, launch: Some(&mut self.launch) };
        let asked = self.menu.show(ui, &mut env, 1.0);
        self.kit.writing = ctx.egui_wants_keyboard_input();
        for a in asked {
            self.act(&ctx, a);
        }
        if ctx.input(|i| !i.raw.hovered_files.is_empty()) {
            let r = ui.max_rect();
            let p = ui.painter();
            p.rect_filled(r, 0.0, Color32::from_black_alpha(170));
            let b = Rect::from_center_size(r.center(), vec2(340.0, 150.0));
            p.rect(b, 18.0, kit::CARD, egui::Stroke::new(1.6, kit::GREEN), egui::StrokeKind::Inside);
            kit::icon(p, b.center() - vec2(0.0, 22.0), 44.0, kit::sign::PERSON, kit::WHITE);
            kit::text(p, b.center() + vec2(0.0, 36.0), egui::Align2::CENTER_CENTER, "Suelta aquí tu skin", kit::strong(17.0), kit::WHITE);
        }
        if !whole {
            edges(ui, ui.max_rect());
        }
        // Se guarda cuando se deja de tocar, no a cada paso de una barra.
        match self.dirty {
            Some(t) if t.elapsed() > Duration::from_millis(350) => self.save(),
            Some(_) => ctx.request_repaint_after(Duration::from_millis(120)),
            None => {}
        }
    }

    #[cfg(debug_assertions)]
    fn raw_input_hook(&mut self, ctx: &Context, input: &mut egui::RawInput) {
        if let Some(trial) = &mut self.trial {
            trial.run(ctx, input);
        }
    }

    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.save();
    }

    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        Color32::from_rgb(kit::BACK.r(), kit::BACK.g(), kit::BACK.b()).to_normalized_gamma_f32()
    }
}

/// Texto del portapapeles, para pegar una mira.
fn clipboard() -> Option<String> {
    use windows::Win32::Foundation::HGLOBAL;
    use windows::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard};
    use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};
    const TEXT: u32 = 13;
    unsafe {
        OpenClipboard(None).ok()?;
        let mut out = None;
        if let Ok(h) = GetClipboardData(TEXT) {
            let memory = HGLOBAL(h.0);
            let text = GlobalLock(memory).cast::<u16>();
            if !text.is_null() {
                let len = (0..4096).take_while(|i| *text.add(*i) != 0).count();
                out = Some(String::from_utf16_lossy(std::slice::from_raw_parts(text, len))).filter(|t| !t.is_empty());
                _ = GlobalUnlock(memory);
            }
        }
        _ = CloseClipboard();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lo que se elige al ir pulsando estas teclas, momento a momento.
    fn chosen(steps: &[&[u8]]) -> Option<Key> {
        let ctx = Context::default();
        let mut kit = Kit::new(&ctx);
        kit.capturing = true;
        let mut c = Catch::default();
        for held in steps {
            c.look(&mut kit, |k| held.contains(&k));
            if kit.captured.is_some() {
                break;
            }
        }
        kit.captured
    }

    #[test]
    fn a_shortcut_can_have_modifiers() {
        assert_eq!(chosen(&[&[], &[76]]), Some(Key::new(76)));
        assert_eq!(chosen(&[&[], &[0x11], &[0x11, 76]]), Some(Key { code: 76, control: true, ..Key::NONE }));
        // Un modificador solo vale al soltarlo.
        assert_eq!(chosen(&[&[], &[0x10]]), None);
        assert_eq!(chosen(&[&[], &[0x10], &[]]), Some(Key::new(0x10)));
        // Lo que ya estaba pulsado no cuenta hasta volver a pulsarlo.
        assert_eq!(chosen(&[&[13], &[13]]), None);
        assert_eq!(chosen(&[&[13], &[], &[13]]), Some(Key::new(13)));
    }
}
