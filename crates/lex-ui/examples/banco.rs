//! Cuánto cuesta cada pantalla, sin ventana ni tarjeta gráfica: montarla, convertirla en
//! triángulos y las texturas que hay que subir; y dibujar al personaje.
//! `cargo run --release -p lex-ui --example banco -- [nombres,…]`

use std::time::Instant;

use egui::{Context, Event, Pos2, RawInput, Rect, pos2, vec2};
use lex_core::Config;
use lex_core::config::Profiles;
use lex_cosmetics::catalog::{self, Slot};
use lex_cosmetics::draw::View;
use lex_cosmetics::stage::{Act, Skin, Stage};
use lex_ui::closet::Dress;
use lex_ui::hud::{self, HudData};
use lex_ui::kit::{self, Kit};
use lex_ui::menu::{Env, Filter, Menu, Tab};

struct Times(Vec<f64>);
impl Times {
    fn show(&mut self) -> String {
        self.0.sort_by(f64::total_cmp);
        let n = self.0.len();
        format!("{:6.2} ms ({:5.2} el 95 %, {:5.2} el peor)", self.0.iter().sum::<f64>() / n as f64, self.0[n * 95 / 100], self.0[n - 1])
    }
}
fn ms(from: Instant) -> f64 {
    from.elapsed().as_secs_f64() * 1000.0
}

fn wear(ids: &[(Slot, &str)]) -> [Option<usize>; Slot::ALL.len()] {
    let mut out = [None; Slot::ALL.len()];
    for (slot, id) in ids {
        out[slot.index()] = catalog::find(*slot, id);
    }
    out
}

fn main() {
    let only = std::env::args().nth(1);
    let want = |n: &str| only.as_deref().is_none_or(|o| o.split(',').any(|o| n.contains(o)));
    let size = vec2(1920.0, 1080.0);
    let game = r"C:\XboxGames\Minecraft for Windows\Content\data";
    let skin = std::fs::read(format!(r"{game}\skin_packs\vanilla\steve.png")).ok().and_then(|b| lex_cosmetics::body::decode(&b)).map(|p| std::sync::Arc::new(Skin::new(p)));
    let worn = wear(&[(Slot::Wings, "wings-dragon"), (Slot::Pet, "pet-crow"), (Slot::Head, "head-kitsune"), (Slot::Aura, "aura-shadow"), (Slot::Trail, "trail-ender"), (Slot::Body, "body-katana")]);
    let dress = Dress { worn, skin: skin.clone() };

    let data = HudData::sample(3.1);
    let profiles = Profiles::new(&std::env::temp_dir().join("lex-banco"));
    for (name, tab, closet) in [("hud", None, None), ("modulos", Some(Tab::Modules), None), ("ajustes", Some(Tab::Modules), None), ("cosmeticos", Some(Tab::Cosmetics), Some(Slot::Wings)), ("mascotas", Some(Tab::Cosmetics), Some(Slot::Pet))] {
        if !want(name) {
            continue;
        }
        let ctx = Context::default();
        kit::install_fonts(&ctx, std::fs::read(format!(r"{game}\fonts\Mojangles.ttf")).ok(), None);
        let mut kit = Kit::new(&ctx);
        kit.live = Some(size);
        let mut config = Config::default();
        let mut menu = Menu::default();
        if let Some(t) = tab {
            (menu.tab, menu.filter) = (t, Filter::All);
        }
        if name == "ajustes" {
            menu.open(config.modules.iter().position(|m| m.id == "Teclas").unwrap());
        }
        if let Some(s) = closet {
            menu.closet.turn_to(s);
        }
        let (mut ui_time, mut mesh_time, mut bytes, mut points, mut images) = (Times(vec![]), Times(vec![]), 0usize, 0usize, 0usize);
        for f in 0..420 {
            let time = f as f64 / 144.0;
            // Pasando por las tarjetas y con la rueda.
            let at: Pos2 = pos2(900.0 + 200.0 * (time as f32 * 1.7).sin(), 500.0 + 200.0 * (time as f32 * 1.1).cos());
            let mut events = vec![Event::PointerMoved(at)];
            if f % 40 < 10 {
                events.push(Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, if f % 80 < 40 { -40.0 } else { 40.0 }), modifiers: Default::default(), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Unknown });
            }
            let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)), time: Some(time), predicted_dt: 1.0 / 144.0, max_texture_side: Some(8192), focused: true, events, ..Default::default() };
            let begin = Instant::now();
            let out = ctx.run_ui(raw, |ui| {
                if tab.is_some() {
                    menu.show(ui, &mut Env { kit: &mut kit, config: &mut config, data: &data, profiles: &profiles, checks: &[], dress: &dress, in_game: true, launch: None }, 1.0);
                } else {
                    hud::draw(ui.painter(), &kit, &config.modules, &data, ui.max_rect(), 1.0);
                }
            });
            let built = ms(begin);
            let begin = Instant::now();
            let shapes = ctx.tessellate(out.shapes, 1.0);
            let meshed = ms(begin);
            if f >= 60 {
                ui_time.0.push(built);
                mesh_time.0.push(meshed);
                for d in out.textures_delta.set.values().flatten() {
                    bytes += d.image.resolution().iter().product::<usize>() * 4;
                    images += 1;
                }
                points += shapes.iter().map(|s| if let egui::epaint::Primitive::Mesh(m) = &s.primitive { m.vertices.len() } else { 0 }).sum::<usize>();
            }
            std::thread::sleep(std::time::Duration::from_secs_f64((1.0 / 144.0 - begin.elapsed().as_secs_f64()).max(0.0)));
        }
        println!("{name:<11} montar {}  triángulos {}  {} puntos, {:.2} MB en {:.2} texturas por imagen", ui_time.show(), mesh_time.show(), points / 360, bytes as f64 / 360.0 / 1e6, images as f64 / 360.0);
    }

    let steve = skin.as_deref().cloned().unwrap_or_default();
    for (name, worn) in [("nada", wear(&[])), ("lo tuyo", worn), ("alas y dragón", wear(&[(Slot::Wings, "wings-angel"), (Slot::Pet, "pet-blackdragon")])), ("aura", wear(&[(Slot::Aura, "aura-dragons")]))] {
        if !want("personaje") {
            continue;
        }
        let mut stage = Stage::new(&steve);
        let mut rack = lex_cosmetics::stage::Rack::default();
        for (i, slot) in Slot::ALL.into_iter().enumerate() {
            stage.put(slot, worn[i].and_then(|n| rack.get(slot, n)));
        }
        stage.run(2.5, Act::Still.at(0.0).0);
        for soft in [1, 2] {
            let (mut steps, mut draws) = (Times(vec![]), Times(vec![]));
            for i in 0..60 {
                let begin = Instant::now();
                stage.step(0.008, Act::Run.at(1.0).0, 0.0);
                stage.step(0.008, Act::Run.at(1.0).0, 0.0);
                steps.0.push(ms(begin));
                let begin = Instant::now();
                let view = View { yaw: i as f32 * 6.0, pitch: -7.0, center: stage.center(), zoom: 7.2 };
                std::hint::black_box(stage.draw(view, 366, 580, soft));
                draws.0.push(ms(begin));
            }
            println!("personaje, {name:<14} a {soft}: mover {}  dibujar {}", steps.show(), draws.show());
        }
    }
}
