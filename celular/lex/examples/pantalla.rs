//! Dibuja cada pantalla del celular en un PNG, para revisarla sin el celular:
//! `cargo run --example pantalla -- <carpeta> [2340x1080@2.8125] [nombres] [raton]`.

use std::path::PathBuf;

use egui::{Color32, ColorImage, Context, Event, Modifiers, PointerButton, Vec2, pos2, vec2};
use lex::app::buttons::{Bubble, Buttons, What};
use lex::ui::editor::Editor;
use lex::ui::menu::{Env, Menu, Page};
use lex::{app, phone, ui};
use lex_core::config::Profiles;
use lex_core::{Category, Config};
use lex_cosmetics::catalog::Slot;
use lex_cosmetics::stage::Act;
use lex_ui::closet::Dress;
use lex_ui::hud::{self, HudData};
use lex_ui::kit::{self, Kit};
use lex_ui::menu::{Check, Filter};
use lex_ui::raster;

struct Bench {
    context: Context,
    raster: raster::Raster,
    kit: Kit,
    config: Config,
    buttons: Buttons,
    out: PathBuf,
    back: ColorImage,
    size: [usize; 2],
    scale: f32,
    only: Option<String>,
    time: f64,
}

impl Bench {
    fn wants(&self, name: &str) -> bool {
        self.only.as_deref().is_none_or(|o| o.split(',').any(|o| name.contains(o)))
    }

    /// Unos cuantos fotogramas con esos toques, y se guarda el último.
    fn shot(&mut self, name: &str, events: Vec<Vec<Event>>, mut draw: impl FnMut(&mut egui::Ui, &mut Kit, &mut Config, &mut Buttons, f64)) {
        if !self.wants(name) {
            return;
        }
        let mut image = self.back.clone();
        let frames = 60.max(events.len() + 40);
        for i in 0..frames {
            let last = i + 1 == frames;
            let events = i.checked_sub(12).and_then(|k| events.get(k)).cloned().unwrap_or_default();
            self.time += 1.0 / 60.0;
            let (kit, config, buttons, time) = (&mut self.kit, &mut self.config, &mut self.buttons, self.time);
            self.raster.frame(&self.context, self.size, events, last.then_some(&mut image), self.scale, |ui| draw(ui, kit, config, buttons, time));
        }
        raster::save(&self.out.join(format!("{name}.png")), &image).unwrap();
        println!("{name}");
    }
}

fn button(at: egui::Pos2, pressed: bool) -> Event {
    Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
}

fn tap(x: f32, y: f32) -> Vec<Vec<Event>> {
    let at = pos2(x, y);
    vec![vec![Event::PointerMoved(at), button(at, true)], vec![], vec![button(at, false)], vec![Event::PointerGone]]
}

fn hold(x: f32, y: f32) -> Vec<Vec<Event>> {
    let at = pos2(x, y);
    let mut out = vec![vec![Event::PointerMoved(at), button(at, true)]];
    out.extend(vec![Vec::new(); 40]);
    out.extend([vec![button(at, false)], vec![Event::PointerGone]]);
    out
}

/// Un paisaje sencillo con los mandos del juego donde suelen estar.
fn scenery(size: [usize; 2]) -> ColorImage {
    let [w, h] = size;
    let mut image = ColorImage::filled(size, Color32::BLACK);
    for y in 0..h {
        for x in 0..w {
            let (u, v) = (x as f32 / w as f32, y as f32 / h as f32);
            let hill = 0.52 + 0.05 * (u * 9.0).sin() + 0.02 * (u * 31.0).sin();
            let c = if v < hill {
                kit::mix(Color32::from_rgb(110, 160, 235), Color32::from_rgb(190, 215, 245), v / hill)
            } else {
                let block = ((x / 38) * 7 + (y / 30) * 13) % 5;
                kit::mix(Color32::from_rgb(96, 148, 62), Color32::from_rgb(70, 112, 44), block as f32 / 5.0 * 0.7 + (v - hill) * 0.5)
            };
            image[(x, y)] = c;
        }
    }
    let mut circle = |cx: f32, cy: f32, r: f32| {
        for y in 0..h {
            for x in 0..w {
                let d = (x as f32 - cx * w as f32).hypot(y as f32 - cy * h as f32) / h as f32;
                if (d - r).abs() < 0.004 || d < r * 0.35 {
                    image[(x, y)] = kit::mix(image[(x, y)], Color32::WHITE, 0.45);
                }
            }
        }
    };
    circle(0.13, 0.74, 0.17);
    circle(0.92, 0.80, 0.09);
    circle(0.84, 0.92, 0.06);
    for x in [0.46, 0.50, 0.54] {
        circle(x, 0.05, 0.035);
    }
    image
}

fn at(page: Page, filter: Filter, open: Option<usize>) -> Menu {
    let mut m = Menu::default();
    if let Some(i) = open {
        m.open(i);
    }
    (m.page, m.filter) = (page, filter);
    m
}

fn wear(items: &[Option<usize>]) -> [Option<usize>; Slot::ALL.len()] {
    std::array::from_fn(|i| items.get(i).copied().flatten())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = PathBuf::from(args.get(1).expect("falta la carpeta de salida"));
    std::fs::create_dir_all(&out).unwrap();
    let screen = args.get(2).map_or("2340x1080@2.8125", |s| s);
    let (size, density) = screen.split_once('@').expect("ANCHOxALTO@DENSIDAD");
    let (w, h) = size.split_once('x').unwrap();
    let size: [usize; 2] = [w.parse().unwrap(), h.parse().unwrap()];
    let density: f32 = density.parse().unwrap();
    let pixels = size.map(|v| v as i32);
    let scale = app::auto_scale(pixels, Some(density));
    let base = app::hud_pixels(pixels, Some(density)) / scale;
    let context = Context::default();
    kit::install_fonts(&context, std::fs::read(r"C:\XboxGames\Minecraft for Windows\Content\data\fonts\Mojangles.ttf").ok(), std::fs::read(r"C:\Windows\Fonts\segoeui.ttf").ok());
    ui::touch::tune(&context);
    let mut kit = Kit::new(&context);
    let points = vec2(size[0] as f32, size[1] as f32) / scale;
    println!("{points:?} puntos, {scale:.2} píxeles por punto, HUD ×{base:.2}");
    kit.live = Some(points);
    if let Some(game) = lex_pack::Game::find() {
        let layers = game.current().map(|h| game.active(&h)).unwrap_or_default();
        let vanilla = game.vanilla();
        for (name, i) in lex_pack::icons::all(&lex_pack::icons::Source::new(&layers, &vanilla)) {
            let image = ColorImage::from_rgba_unmultiplied([i.w, i.h], i.px.as_flattened());
            let how = if i.w <= 32 { egui::TextureOptions::NEAREST } else { egui::TextureOptions::LINEAR };
            kit.items.insert(name.clone(), context.load_texture(name, image, how));
        }
    }
    let mut config = Config::default();
    phone::adapt(&mut config, None);
    config.module_mut("FPS").favorite = true;
    let mut buttons = Buttons::load(PathBuf::from("no-existe.json"));
    buttons.measure(scale);
    let back = scenery(size);
    // La escala no vale hasta el segundo fotograma.
    let mut raster = raster::Raster::over(back.clone());
    raster.frame(&context, size, Vec::new(), None, scale, |_| ());
    let mut b = Bench { context, raster, kit, config, buttons, out, back, size, scale, only: args.get(3).cloned(), time: 0.0 };

    // Con el margen que deja el juego en un celular de verdad.
    let touch = args.get(4).is_none_or(|a| a != "raton");
    lex::input::connected([!touch; 2]);
    phone::speak(&mut b.config, !touch);
    let shape = app::Shape { guiscale: if touch { -1 } else { 0 }, safe: [1.0, 0.893], touch };
    let hotbar = app::hotbar(pixels, &shape, scale);
    let data = |time: f64| HudData { hotbar: Some(hotbar), ..HudData::sample(time) };
    let real = size.map(|v| v as f32);

    // Jugando: lo que se ve la primera vez, y con todo puesto.
    let playing = |ui: &mut egui::Ui, kit: &mut Kit, config: &mut Config, buttons: &mut Buttons, time: f64, all: bool| {
        let area = ui.max_rect();
        let p = ui.painter().clone();
        if all {
            for m in config.modules.iter_mut() {
                m.enabled = true;
            }
        }
        let shown: Vec<What> = What::ALL.into_iter().filter(|w| shape.touch && w.module().is_none_or(|id| config.module(id).enabled)).collect();
        let taken = app::taken(area, &shape, hotbar, shown.iter().map(|w| buttons.rect(*w, real, scale)));
        for i in 0..config.modules.len() {
            if config.modules[i].enabled && config.modules[i].is_hud() && !config.modules[i].settled() {
                hud::settle(&p, kit, &mut config.modules, i, &taken, area, base);
                config.modules[i].settle();
            }
        }
        let hello = (!all && shape.touch).then(|| Bubble::new(&p, area, buttons.rect(What::Menu, real, scale), "LeX Client", "Toca aquí para abrirlo", 1.0));
        hud::draw(&p, kit, &config.modules, &HudData { covered: hello.as_ref().map(|h| h.rect), ..data(time) }, area, base);
        buttons.draw(&p, kit, &shown, real, scale, time);
        if let Some(hello) = hello {
            hello.draw(&p);
        }
    };
    let clean = b.config.to_json();
    b.shot("jugando", vec![], |ui, kit, config, buttons, time| playing(ui, kit, config, buttons, time, false));
    b.shot("jugando-todo", vec![], |ui, kit, config, buttons, time| playing(ui, kit, config, buttons, time, true));
    b.config = Config::from_json(clean.clone());
    phone::adapt(&mut b.config, Some(&clean));

    let profiles = Profiles::new(&std::env::temp_dir().join(format!("lex-pantalla-{}", std::process::id())));
    for n in ["PvP", "Supervivencia"] {
        profiles.save(n, &b.config).unwrap();
    }
    b.config.profile = "PvP".into();
    let checks = [
        Check { name: "Cosméticos y vida de jugadores", ok: Some(true), detail: "El paquete de LeX responde".into() },
        Check { name: "Prioridad sobre los servidores", ok: Some(true), detail: "LeX va por encima de los 4 paquetes que obliga este servidor".into() },
        Check { name: "Opciones del juego", ok: Some(false), detail: "No se encontraron en esta versión del juego".into() },
        Check { name: "Servidor", ok: None, detail: "play.ejemplo.net · 48 ms".into() },
    ];
    let skin = std::fs::read(r"C:\XboxGames\Minecraft for Windows\Content\data\skin_packs\vanilla\steve.png").ok().and_then(|b| lex_cosmetics::body::decode(&b)).map(|p| std::sync::Arc::new(lex_cosmetics::stage::Skin::new(p)));
    let dress = Dress { worn: wear(&[Some(28), Some(11), Some(1)]), skin };
    // Con una versión nueva que descargar.
    let news = (lex::update::State::There(lex::update::New::sample("0.9.0", &["24 cosméticos nuevos: manos, samuráis y ninjas", "La física de los objetos del suelo"], 27_400_000)), lex::update::How::Alone);
    let menu = |b: &mut Bench, name: &str, events: Vec<Vec<Event>>, m: &mut Menu| {
        b.shot(name, events, |ui, kit, config, buttons, time| {
            _ = m.show(ui, &mut Env { kit, config, data: &data(time), profiles: &profiles, checks: &checks, dress: &dress, buttons, news: news.clone(), base }, 1.0);
        });
    };
    menu(&mut b, "menu", vec![], &mut Menu::default());
    menu(&mut b, "menu-pvp", vec![], &mut at(Page::Modules, Filter::Only(Category::Pvp), None));
    let mut m = Menu::default();
    m.search = "vida".into();
    menu(&mut b, "menu-buscar", vec![], &mut m);
    menu(&mut b, "menu-mantener", hold(200.0, 160.0), &mut Menu::default());
    menu(&mut b, "perfiles", vec![], &mut at(Page::Profiles, Filter::All, None));
    menu(&mut b, "opciones", vec![], &mut at(Page::Settings, Filter::All, None));
    for (name, id) in [("ajustes-teclas", "Teclas"), ("ajustes-mira", "Crosshair"), ("ajustes-fps", "FPS"), ("ajustes-armadura", "Armadura"), ("ajustes-optimizador", "Optimizador"), ("ajustes-zoom", "Zoom"), ("ajustes-nombre", "Nombre en F5"), ("ajustes-vida", "Vida de jugadores"), ("ajustes-golpe", "Color de golpe"), ("ajustes-sonidos", "Sonidos de combate"), ("ajustes-primera", "Primera persona limpia"), ("ajustes-vista", "Vista"), ("ajustes-lista", "Lista de jugadores")] {
        let open = b.config.modules.iter().position(|m| m.id == id);
        assert!(open.is_some(), "{id}");
        menu(&mut b, name, vec![], &mut at(Page::Modules, Filter::All, open));
    }
    // Se dibujan en otros hilos: hay que darles tiempo de verdad.
    for (name, slot, act) in [("cosmeticos-capas", Slot::Cape, Act::Still), ("cosmeticos-alas", Slot::Wings, Act::Run), ("cosmeticos-cabeza", Slot::Head, Act::Still)] {
        if !b.wants(name) {
            continue;
        }
        let mut m = at(Page::Cosmetics, Filter::All, None);
        m.closet.turn_to(slot);
        m.closet.act = act;
        for _ in 0..110 {
            std::thread::sleep(std::time::Duration::from_millis(16));
            b.time += 1.0 / 60.0;
            let (kit, config, buttons, time, scale) = (&mut b.kit, &mut b.config, &mut b.buttons, b.time, b.scale);
            b.raster.frame(&b.context, b.size, vec![], None, scale, |ui| _ = m.show(ui, &mut Env { kit, config, data: &data(time), profiles: &profiles, checks: &checks, dress: &dress, buttons, news: news.clone(), base }, 1.0));
        }
        menu(&mut b, name, vec![], &mut m);
    }

    // Colocando el HUD.
    let edit = |b: &mut Bench, name: &str, events: Vec<Vec<Event>>, e: &mut Editor| {
        b.shot(name, events, |ui, kit, config, buttons, time| {
            _ = e.show(ui, kit, config, buttons, &data(time), base, real, 1.0);
        });
    };
    let one = b.config.modules.iter().position(|m| m.id == "FPS");
    edit(&mut b, "editor", vec![], &mut Editor::default());
    edit(&mut b, "editor-elegido", vec![], &mut Editor::with(one, &Config::default().modules));
    let bar = points / 2.0 - Vec2::new(540.0f32.min(points.x - 24.0), 56.0) / 2.0;
    edit(&mut b, "editor-lista", tap(bar.x + 60.0, bar.y + 28.0), &mut Editor::default());
    let fps = b.config.module("FPS").place;
    let near = pos2(fps[0] * points.x + 30.0, fps[1] * points.y + 10.0);
    edit(&mut b, "editor-mantener", hold(near.x, near.y), &mut Editor::default());
    let mut twice = tap(near.x, near.y);
    twice.extend(tap(near.x, near.y));
    edit(&mut b, "editor-ajustes", twice, &mut Editor::default());
}
