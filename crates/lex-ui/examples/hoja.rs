//! Dibuja cada pantalla de la interfaz en un PNG para revisarla sin abrir el
//! juego: `cargo run -p lex-ui --features raster --example hoja -- <carpeta> [fondo.png]`.

use std::path::PathBuf;

use egui::{Color32, ColorImage, Context, Event, Modifiers, PointerButton, pos2};
use lex_core::config::Profiles;
use lex_core::{Category, Config, Value};
use lex_cosmetics::arms::Tool;
use lex_cosmetics::catalog::{self, Slot};
use lex_cosmetics::stage::Act;
use lex_ui::closet::Dress;
use lex_ui::home::{Launch, Order, Stage as State};
use lex_ui::hud::{self, HudData};
use lex_ui::kit::{self, Kit};
use lex_ui::menu::{Check, Env, Filter, Menu, Tab};
use lex_ui::{editor::Editor, raster};

const GAME: &str = r"C:\XboxGames\Minecraft for Windows\Content\data\fonts\Mojangles.ttf";

struct Stage {
    ctx: Context,
    raster: raster::Raster,
    kit: Kit,
    config: Config,
    out: PathBuf,
    back: ColorImage,
    size: [usize; 2],
    scale: f32,
}

impl Stage {
    fn shot(&mut self, name: &str, events: Vec<Event>, mut draw: impl FnMut(&mut egui::Ui, &mut Kit, &mut Config)) {
        let mut image = self.back.clone();
        for i in 0..60usize {
            let last = i == 59;
            // De uno en uno, como llegan de verdad.
            let events = i.checked_sub(20).and_then(|k| events.get(k)).cloned().into_iter().collect();
            let (kit, config) = (&mut self.kit, &mut self.config);
            self.raster.frame(&self.ctx, self.size, events, last.then_some(&mut image), self.scale, |ui| draw(ui, kit, config));
        }
        raster::save(&self.out.join(format!("{name}.png")), &image).unwrap();
    }
}

/// El menú abierto por una página concreta.
fn at(tab: Tab, filter: Filter, open: Option<usize>) -> Menu {
    let mut m = Menu::default();
    if let Some(i) = open {
        m.open(i);
    }
    (m.tab, m.filter) = (tab, filter);
    m
}

/// Clic derecho.
fn second(x: f32, y: f32) -> Vec<Event> {
    let at = pos2(x, y);
    [true, false].into_iter().flat_map(|pressed| [Event::PointerMoved(at), Event::PointerButton { pos: at, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE }]).collect()
}

fn click(x: f32, y: f32) -> Vec<Event> {
    let at = pos2(x, y);
    [true, false].into_iter().flat_map(|pressed| [Event::PointerMoved(at), Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }]).collect()
}

/// Arrastrar con el botón izquierdo.
fn drag(from: egui::Pos2, to: egui::Pos2) -> Vec<Event> {
    let press = |pos, pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    vec![Event::PointerMoved(from), press(from, true), Event::PointerMoved(to), press(to, false)]
}

/// Lo puesto; las ranuras que no se dicen, vacías.
fn wear(items: &[(Slot, usize)]) -> [Option<usize>; Slot::ALL.len()] {
    Slot::ALL.map(|s| items.iter().find(|i| i.0 == s).map(|i| i.1))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = PathBuf::from(args.get(1).expect("falta la carpeta de salida"));
    std::fs::create_dir_all(&out).unwrap();
    let size = [1920, 1009];
    let back = args.get(2).and_then(|p| kit::decode_png(&std::fs::read(p).ok()?)).filter(|i| i.resolution() == size).unwrap_or_else(|| ColorImage::filled(size, Color32::from_rgb(110, 150, 200)));
    let ctx = Context::default();
    kit::install_fonts(&ctx, std::fs::read(GAME).ok(), std::fs::read(r"C:\Windows\Fonts\segoeui.ttf").ok());
    let mut kit = Kit::new(&ctx);
    // El fondo hace también de partida en vivo.
    kit.live = Some(egui::vec2(size[0] as f32, size[1] as f32));
    // Los iconos de verdad, con los paquetes que tenga puestos el usuario.
    let game = lex_pack::Game::find();
    if let Some(game) = &game {
        let layers = game.current().map(|h| game.active(&h)).unwrap_or_default();
        let vanilla = game.vanilla();
        for (name, i) in lex_pack::icons::all(&lex_pack::icons::Source::new(&layers, &vanilla)) {
            let image = ColorImage::from_rgba_unmultiplied([i.w, i.h], i.px.as_flattened());
            let how = if i.w <= 32 { egui::TextureOptions::NEAREST } else { egui::TextureOptions::LINEAR };
            kit.items.insert(name.clone(), ctx.load_texture(name, image, how));
        }
    }
    println!("{} iconos", kit.items.len());
    let mut config = Config::default();
    config.module_mut("FPS").favorite = true;
    let mut s = Stage { ctx, raster: raster::Raster::over(back.clone()), kit, config, out, back, size, scale: 1.0 };
    let only = args.get(3).cloned();
    let want = |n: &str| only.as_deref().is_none_or(|o| o.split(',').any(|o| n.contains(o)));
    let data = HudData::sample(3.1);
    let profiles = Profiles::new(&std::env::temp_dir().join(format!("lex-hoja-{}", std::process::id())));
    for n in ["PvP", "Supervivencia"] {
        profiles.save(n, &s.config).unwrap();
    }
    s.config.profile = "PvP".into();
    let checks = [
        Check { name: "Por encima de los servidores", ok: Some(true), detail: "LeX es el primero de 66 paquetes".into() },
        Check { name: "Cosméticos", ok: Some(true), detail: "El paquete de LeX responde".into() },
        Check { name: "Opciones del juego", ok: Some(false), detail: "No se encontró: Campo de visión".into() },
        Check { name: "Ping", ok: None, detail: "Entra en un servidor para medirlo".into() },
    ];
    let skin = std::fs::read(r"C:\XboxGames\Minecraft for Windows\Content\data\skin_packs\vanilla\steve.png").ok().and_then(|b| lex_cosmetics::body::decode(&b)).map(|p| std::sync::Arc::new(lex_cosmetics::stage::Skin::new(p)));
    let dress = Dress { worn: wear(&[(Slot::Cape, 28), (Slot::Wings, 11), (Slot::Pet, 1)]), skin };
    let menu = |s: &mut Stage, name: &str, events: Vec<Event>, m: &mut Menu| {
        if want(name) {
            s.shot(name, events, |ui, kit, config| _ = m.show(ui, &mut Env { kit, config, data: &data, profiles: &profiles, checks: &checks, dress: &dress, in_game: true, launch: None }, 1.0));
        }
    };
    menu(&mut s, "menu", vec![Event::PointerMoved(pos2(900.0, 330.0))], &mut Menu::default());
    menu(&mut s, "menu-pvp", vec![], &mut at(Tab::Modules, Filter::Only(Category::Pvp), None));
    s.config.theme.compact = true;
    menu(&mut s, "menu-recogido", vec![Event::PointerMoved(pos2(450.0, 400.0))], &mut Menu::default());
    s.config.theme.compact = false;
    s.config.theme.tiles = true;
    menu(&mut s, "menu-color", vec![], &mut Menu::default());
    s.config.theme.tiles = false;
    let index = |s: &Stage, id: &str| s.config.modules.iter().position(|m| m.id == id);
    for (name, id) in [("ajustes-teclas", "Teclas"), ("ajustes-mira", "Crosshair"), ("ajustes-fps", "FPS"), ("ajustes-armadura", "Armadura"), ("ajustes-optimizador", "Optimizador"), ("ajustes-zoom", "Zoom"), ("ajustes-nombre", "Nombre en F5"), ("ajustes-efectos", "Efectos"), ("ajustes-sonidos", "Sonidos de combate")] {
        let open = index(&s, id);
        menu(&mut s, name, vec![], &mut at(Tab::Modules, Filter::All, open));
    }
    let open = index(&s, "Color de golpe");
    menu(&mut s, "ajustes-color", click(1460.0, 268.0), &mut at(Tab::Modules, Filter::All, open));
    let open = index(&s, "FPS");
    menu(&mut s, "ajustes-lista", click(1430.0, 396.0), &mut at(Tab::Modules, Filter::All, open));
    // Se dibujan en otros hilos: hay que darles tiempo de verdad.
    for (name, slot, act, compact) in [("cosmeticos-capas", Slot::Cape, Act::Still, false), ("cosmeticos-alas", Slot::Wings, Act::Run, false), ("cosmeticos-nadando", Slot::Wings, Act::Swim, true), ("cosmeticos-cabeza", Slot::Head, Act::Still, false), ("cosmeticos-espalda", Slot::Body, Act::Still, false), ("cosmeticos-torso", Slot::Torso, Act::Still, false), ("cosmeticos-manos", Slot::Hands, Act::Still, false)] {
        if want(name) {
            let mut m = at(Tab::Cosmetics, Filter::All, None);
            (m.closet.slot, m.closet.act) = (slot, act);
            s.config.theme.compact = compact;
            for _ in 0..90 {
                std::thread::sleep(std::time::Duration::from_millis(16));
                let (kit, config, scale) = (&mut s.kit, &mut s.config, s.scale);
                s.raster.frame(&s.ctx, s.size, vec![], None, scale, |ui| _ = m.show(ui, &mut Env { kit, config, data: &data, profiles: &profiles, checks: &checks, dress: &dress, in_game: true, launch: None }, 1.0));
            }
            menu(&mut s, name, vec![Event::PointerMoved(pos2(900.0, 420.0))], &mut m);
            s.config.theme.compact = false;
        }
    }
    for (name, slot, i) in [("cosmeticos-mascotas", Slot::Pet, 1), ("cosmeticos-cuervo", Slot::Pet, catalog::find(Slot::Pet, "pet-crow").unwrap_or(0)), ("cosmeticos-auras", Slot::Aura, 0), ("cosmeticos-estelas", Slot::Trail, 0), ("cosmeticos-golpes", Slot::Hit, 2), ("cosmeticos-bajas", Slot::Kill, 3), ("cosmeticos-muertes", Slot::Death, 0)] {
        if want(name) {
            let mut dress = Dress { worn: wear(&[(Slot::Cape, 28)]), skin: dress.skin.clone() };
            dress.worn[slot.index()] = Some(i);
            let mut m = at(Tab::Cosmetics, Filter::All, None);
            m.closet.turn_to(slot);
            for _ in 0..90 {
                std::thread::sleep(std::time::Duration::from_millis(16));
                let (kit, config, scale) = (&mut s.kit, &mut s.config, s.scale);
                s.raster.frame(&s.ctx, s.size, vec![], None, scale, |ui| _ = m.show(ui, &mut Env { kit, config, data: &data, profiles: &profiles, checks: &checks, dress: &dress, in_game: true, launch: None }, 1.0));
            }
            s.shot(name, vec![], |ui, kit, config| _ = m.show(ui, &mut Env { kit, config, data: &data, profiles: &profiles, checks: &checks, dress: &dress, in_game: true, launch: None }, 1.0));
        }
    }
    // Las armas: los juegos, y las de una herramienta.
    for (name, tool, set) in [("cosmeticos-armas", None, 0), ("cosmeticos-espadas", Some(Tool::Sword), 4), ("cosmeticos-arcos", Some(Tool::Bow), 2)] {
        if want(name) {
            let mut dress = Dress { worn: wear(&[(Slot::Cape, 28)]), skin: dress.skin.clone() };
            for t in Tool::ALL {
                dress.worn[Slot::Arm(t).index()] = Some(set);
            }
            let mut m = at(Tab::Cosmetics, Filter::All, None);
            m.closet.turn_to(Slot::Arm(Tool::Sword));
            m.closet.tool = tool;
            for _ in 0..126 {
                std::thread::sleep(std::time::Duration::from_millis(16));
                let (kit, config, scale) = (&mut s.kit, &mut s.config, s.scale);
                s.raster.frame(&s.ctx, s.size, vec![], None, scale, |ui| _ = m.show(ui, &mut Env { kit, config, data: &data, profiles: &profiles, checks: &checks, dress: &dress, in_game: true, launch: None }, 1.0));
            }
            s.shot(name, vec![], |ui, kit, config| _ = m.show(ui, &mut Env { kit, config, data: &data, profiles: &profiles, checks: &checks, dress: &dress, in_game: true, launch: None }, 1.0));
        }
    }
    // El launcher, a su tamaño.
    if only.as_deref().is_none_or(|o| o.contains("launcher")) {
        let ctx = s.ctx.clone();
        let sky = game.as_ref().and_then(|g| lex_pack::panorama::faces(&g.vanilla())).map(|f| f.map(|i| ctx.load_texture("cielo", ColorImage::from_rgba_unmultiplied([i.w, i.h], i.px.as_flattened()), egui::TextureOptions::LINEAR)));
        let facts = game.as_ref().and_then(|g| g.current()).map(|h| lex_pack::speed::facts(&lex_pack::Game::options(&h))).unwrap_or_default();
        let mut launch = Launch {
            version: game.as_ref().and_then(|g| g.version()),
            stage: State::Ready,
            note: None,
            name: "Steve286646".into(),
            sky: sky.as_ref().map(|s| std::array::from_fn(|i| s[i].id())),
            speed: None,
            pending: None,
            can_restore: true,
            facts: facts.into_iter().map(|f| (f.name, f.value, f.good)).collect(),
            after: 0,
            maximized: false,
            skins: Default::default(),
        };
        let own = std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("lex-client").join("skin.png")).and_then(|p| std::fs::read(p).ok()).and_then(|b| lex_cosmetics::body::decode(&b)).map(|p| std::sync::Arc::new(lex_cosmetics::stage::Skin::new(p)));
        // Unas cuantas skins de colores para ver la página.
        launch.skins = lex_ui::skins::Skins { can: true, on: Some(0), slim: own.as_ref().map(|s| s.slim), ..Default::default() };
        for (i, name) in ["Mi skin", "Caballero", "Skin de los torneos con nombre largo", "Robot"].into_iter().enumerate() {
            let mut skin = own.as_deref().cloned().unwrap_or_default();
            for (n, c) in skin.picture.px.iter_mut().enumerate() {
                if i > 0 && n / 64 >= 16 {
                    c.rotate_right(0);
                    let k = [c[0], c[1], c[2]];
                    (c[0], c[1], c[2]) = (k[i % 3], k[(i + 1) % 3], k[(i + 2) % 3]);
                }
            }
            launch.skins.all.push(lex_ui::skins::Saved { name: name.into(), skin: std::sync::Arc::new(skin) });
        }
        let dress = Dress { worn: wear(&[(Slot::Cape, 11), (Slot::Wings, 11), (Slot::Pet, 1), (Slot::Head, 0), (Slot::Body, 0)]), skin: own };
        let full = std::mem::replace(&mut s.size, [1180, 740]);
        let back = std::mem::replace(&mut s.back, ColorImage::filled([1180, 740], Color32::BLACK));
        for (name, tab, state) in [
            ("launcher-jugar", Tab::Play, State::Ready),
            ("launcher-abriendo", Tab::Play, State::Busy("Preparando tus cosméticos", 0.42)),
            ("launcher-activo", Tab::Play, State::Active),
            ("launcher-fps", Tab::Speed, State::Ready),
            ("launcher-ajustes", Tab::Settings, State::Ready),
            ("launcher-modulos", Tab::Modules, State::Ready),
            ("launcher-cosmeticos", Tab::Cosmetics, State::Ready),
            ("launcher-skins", Tab::Skins, State::Ready),
        ] {
            if !want(name) {
                continue;
            }
            launch.stage = state;
            let mut m = at(tab, Filter::All, None);
            for _ in 0..45 {
                std::thread::sleep(std::time::Duration::from_millis(16));
                let (kit, config, scale) = (&mut s.kit, &mut s.config, s.scale);
                s.raster.frame(&s.ctx, s.size, vec![], None, scale, |ui| _ = m.show(ui, &mut Env { kit, config, data: &data, profiles: &profiles, checks: &[], dress: &dress, in_game: false, launch: Some(&mut launch) }, 1.0));
            }
            s.shot(name, vec![], |ui, kit, config| {
                let asked = m.show(ui, &mut Env { kit, config, data: &data, profiles: &profiles, checks: &checks, dress: &dress, in_game: false, launch: Some(&mut launch) }, 1.0);
                assert!(!asked.contains(&lex_ui::menu::Action::Order(Order::Play)));
            });
        }
        (s.size, s.back) = (full, back);
    }
    menu(&mut s, "perfiles", vec![], &mut at(Tab::Profiles, Filter::All, None));
    menu(&mut s, "opciones", vec![], &mut at(Tab::Settings, Filter::All, None));
    if want("iconos") {
        s.shot("iconos", vec![], |ui, _, config| {
            let p = ui.painter();
            p.rect_filled(ui.max_rect(), 0.0, kit::BACK);
            for (i, m) in config.modules.iter().enumerate() {
                let at = pos2(90.0 + (i % 10) as f32 * 186.0, 70.0 + (i / 10) as f32 * 130.0);
                kit::icon(p, at, 44.0, kit::module_icon(m.id), kit::WHITE);
                kit::text(p, at + egui::vec2(0.0, 46.0), egui::Align2::CENTER_CENTER, m.label, kit::plain(15.0), kit::DIM);
            }
            for (i, c) in ['\u{E270}', '\u{E272}', '\u{E87C}', '\u{E434}', '\u{E432}', '\u{E22A}'].into_iter().enumerate() {
                let at = pos2(90.0 + i as f32 * 120.0, 940.0);
                kit::icon(p, at, 16.0, c, kit::WHITE);
                kit::mark(p, at + egui::vec2(40.0, 0.0), 16.0, c, kit::WHITE);
            }
        });
    }
    if want("lista") {
        let names = ["Bruno", "NitroCreeper", "xX_Dragon_Xx", "Luna", "PandaRojo77", "ElPrimo", "Steve_2008", "Marisol", "DiamanteAzul", "Koji", "RayoVerde", "Noa"];
        // Caras inventadas, solo para ver el tamaño.
        let faces: Vec<egui::TextureHandle> = (0..names.len())
            .map(|n| {
                let tone = lex_core::Color::from_hsv(n as f32 * 0.137, 0.45, 0.7).0;
                let px: Vec<Color32> = (0..64).map(|i| match (i % 8, i / 8) { (_, 0..=1) | (0 | 7, 2) => Color32::from_rgb(tone[0] / 2, tone[1] / 2, tone[2] / 2), (1 | 6, 4) => Color32::WHITE, (2 | 5, 4) => Color32::from_rgb(40, 50, 90), (3..=4, 6) => Color32::from_rgb(150, 80, 70), _ => Color32::from_rgb(222, 172, 140) }).collect();
                s.ctx.load_texture(format!("cara{n}"), ColorImage::new([8, 8], px), egui::TextureOptions::NEAREST)
            })
            .collect();
        for (name, n) in [("lista", 12), ("lista-llena", 38)] {
            let people: Vec<lex_ui::tab::Person> = names.iter().cycle().take(n).enumerate().map(|(i, n)| lex_ui::tab::Person { name: n.to_string(), head: Some(faces[i % faces.len()].id()), lex: i % 7 == 0, me: i == 0 }).collect();
            s.shot(name, vec![], |ui, kit, _| lex_ui::tab::draw(ui.painter(), kit, ui.max_rect(), "En tu partida", &people, 1.0, Color32::from_black_alpha(140)));
        }
    }
    if want("aviso") {
        s.shot("aviso", vec![], |ui, kit, config| {
            let (p, r) = (ui.painter(), ui.max_rect());
            lex_ui::menu::welcome(p, kit, r, "L", 1.0);
            lex_ui::menu::toast(p, r.translate(egui::vec2(0.0, 52.0)), "Zoom activado", true, 1.0);
            hud::warning(p, r, kit::module_icon("Aviso de armadura"), "Tu casco está a punto de romperse", 1.0);
            hud::hit_mark(p, r.center(), 0.08, Color32::WHITE, 1.0);
            hud::nametag(p, kit, pos2(960.0, 420.0), "Steve286646", config.module("Nombre en F5"), 1.0);
            hud::crosshair(p, r.center(), &lex_core::catalog::crosshairs()[0].1, 2.0, None, false);
        });
    }
    if want("efectos") {
        // Los mismos, de cada una de las maneras en que se pueden poner.
        let ways: [(&[(&str, Value)], [f32; 2]); 8] = [
            (&[], [0.02, 0.05]),
            (&[("Del color del efecto", Value::Bool(true)), ("Barra de tiempo", Value::Bool(true))], [0.2, 0.05]),
            (&[("Nombre", Value::Bool(false))], [0.42, 0.05]),
            (&[], [0.98, 0.05]),
            (&[("Barra de tiempo", Value::Bool(true)), ("Fondo", Value::Bool(true))], [0.98, 0.3]),
            (&[("Nombre", Value::Bool(false)), ("En horizontal", Value::Bool(true))], [0.42, 0.3]),
            (&[("En horizontal", Value::Bool(true)), ("Barra de tiempo", Value::Bool(true))], [0.02, 0.45]),
            (&[("Icono", Value::Bool(false))], [0.02, 0.62]),
        ];
        let many = HudData { effects: (1..=38).map(|kind| hud::Effect { kind, level: kind % 5, left: (kind % 6 != 0).then_some(f32::from(kind) * 37.0), whole: f32::from(kind) * 50.0 }).collect(), ..data.clone() };
        s.shot("efectos", vec![], |ui, kit, _| {
            for (ajustes, place) in ways {
                let mut all = Config::default().modules;
                all.retain(|m| m.id == "Efectos");
                for (name, value) in ajustes {
                    all[0].set(name, *value);
                }
                (all[0].enabled, all[0].place) = (true, place);
                hud::draw(ui.painter(), kit, &all, &data, ui.max_rect(), 1.0);
            }
            let mut all = Config::default().modules;
            all.retain(|m| m.id == "Efectos");
            (all[0].enabled, all[0].place) = (true, [0.5, 0.0]);
            for (i, part) in many.effects.chunks(10).enumerate() {
                all[0].place = [0.25 + i as f32 * 0.17, 0.95];
                hud::draw(ui.painter(), kit, &all, &HudData { effects: part.to_vec(), ..data.clone() }, ui.max_rect(), 1.0);
            }
        });
    }
    if want("hud") {
        s.shot("hud", vec![], |ui, kit, config| _ = hud::draw(ui.painter(), kit, &config.modules, &data, ui.max_rect(), 1.0));
        for m in s.config.modules.iter_mut().filter(|m| m.is_hud()) {
            m.enabled = true;
        }
        s.shot("hud-todo", vec![], |ui, kit, config| _ = hud::draw(ui.painter(), kit, &config.modules, &data, ui.max_rect(), 1.0));
    }
    for (name, events) in [("editor", click(60.0, 30.0)), ("editor-lista", click(750.0, 505.0)), ("editor-clic-derecho", second(80.0, 900.0)), ("editor-pieza", click(720.0, 990.0)), ("editor-varios", drag(pos2(700.0, 590.0), pos2(1240.0, 760.0)))] {
        if want(name) {
            let mut e = Editor::default();
            s.config = Config::default();
            s.shot(name, events, |ui, kit, config| _ = e.show(ui, kit, config, &data, 1.0, 1.0));
        }
    }
    _ = std::fs::remove_dir_all(std::env::temp_dir().join(format!("lex-hoja-{}", std::process::id())));
}
