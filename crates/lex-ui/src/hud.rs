//! Los elementos del HUD. Reciben los datos ya listos y solo dibujan, así que
//! se ven igual en el juego, en el editor y en el launcher.

use std::sync::Arc;

use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, Galley, Painter, Pos2, Rect, Vec2, pos2, vec2};
use lex_core::{Color, Module};

use crate::kit::{self, Kit, mix, paint_color};

/// Letra del HUD: cada píxel de la letra del juego mide 2.
const TEXT: f32 = 20.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Piece {
    /// Índice en [`MATERIALS`].
    pub material: u8,
    /// Desgaste acumulado, en puntos.
    pub damage: u16,
}

pub const MATERIALS: [&str; 9] = ["cuero", "malla", "hierro", "diamante", "oro", "elitros", "tortuga", "netherita", "cobre"];
pub const PIECES: [&str; 4] = ["casco", "peto", "pantalon", "botas"];

/// Puntos que aguanta cada pieza (casco, peto, pantalón, botas).
pub fn durability(material: u8, slot: usize) -> u16 {
    const TABLE: [[u16; 4]; 9] = [
        [55, 80, 75, 65],
        [165, 240, 225, 195],
        [165, 240, 225, 195],
        [363, 528, 495, 429],
        [77, 112, 105, 91],
        [432, 432, 432, 432],
        [275, 275, 275, 275],
        [407, 592, 555, 481],
        [121, 176, 165, 143],
    ];
    TABLE.get(material as usize).map_or(1, |r| r[slot & 3])
}

/// Lo que llevas en una mano.
#[derive(Clone, PartialEq, Debug)]
pub struct Tool {
    /// Como lo llama el juego: `diamond_sword`.
    pub name: String,
    pub damage: u16,
    pub count: u8,
}

/// Puntos que aguanta un arma o una herramienta; 0 si no se gasta.
pub fn tool_life(name: &str) -> u16 {
    let fixed = match name {
        "bow" | "fishing_rod" => 384,
        "crossbow" => 464,
        "trident" => 250,
        "shield" => 336,
        "shears" => 238,
        "flint_and_steel" | "brush" => 64,
        "elytra" => 432,
        "mace" => 500,
        "carrot_on_a_stick" => 25,
        "warped_fungus_on_a_stick" => 100,
        _ => 0,
    };
    if fixed > 0 {
        return fixed;
    }
    let Some((material, "sword" | "pickaxe" | "axe" | "shovel" | "hoe" | "spear")) = name.split_once('_') else { return 0 };
    match material {
        "wooden" => 59,
        "stone" => 131,
        "iron" => 250,
        "golden" => 32,
        "diamond" => 1561,
        "netherite" => 2031,
        "copper" => 190,
        _ => 0,
    }
}

fn material_tint(material: u8) -> Color32 {
    let c = |r, g, b| Color32::from_rgb(r, g, b);
    match material {
        0 => c(0xB0, 0x6A, 0x3C),
        1 => c(0xB8, 0xBC, 0xC4),
        2 => c(0xF2, 0xF2, 0xF2),
        3 => c(0x5F, 0xEC, 0xDC),
        4 => c(0xFF, 0xE0, 0x58),
        5 => c(0x9A, 0x8F, 0xC8),
        6 => c(0x58, 0xC4, 0x50),
        7 => c(0x6A, 0x5C, 0x66),
        _ => c(0xE0, 0x86, 0x5C),
    }
}

#[derive(Clone, Default)]
pub struct Rival {
    pub name: String,
    pub health: f32,
    pub max_health: f32,
    /// El servidor no manda su vida: se calcula por los golpes.
    pub estimated: bool,
    pub armor: [Option<Piece>; 4],
    pub distance: f32,
    pub head: Option<egui::TextureId>,
    /// Segundos desde el último golpe.
    pub age: f32,
}

/// Un efecto de poción.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Effect {
    /// Su número en el juego ([`lex_core::effects::of`]).
    pub kind: u8,
    /// 0 es el nivel I.
    pub level: u8,
    /// Segundos que le quedan. `None`: no se acaba.
    pub left: Option<f32>,
    /// Los que tenía al empezar.
    pub whole: f32,
}

/// Todo lo que el HUD puede enseñar. `None` = todavía no se sabe.
#[derive(Clone, Default)]
pub struct HudData {
    pub time: f64,
    pub fps: f32,
    pub low: f32,
    pub cps: [u32; 2],
    /// W, A, S, D y espacio: 1 = pulsada, y baja a 0 poco a poco al soltarla.
    pub keys: [f32; 5],
    pub mouse: [f32; 2],
    pub ping: Option<u32>,
    pub server: Option<String>,
    pub armor: [Option<Piece>; 4],
    /// La mano principal y la otra.
    pub hands: [Option<Tool>; 2],
    /// Dónde está la barra de objetos del juego, si se sabe.
    pub hotbar: Option<Rect>,
    /// Sitio que ocupa ahora el historial del chat: ahí no se pinta nada.
    pub covered: Option<Rect>,
    /// Llevas algo en la otra mano: su cuadro sale a la izquierda de la barra.
    pub offhand: bool,
    pub combo: u32,
    pub reach: Option<f32>,
    pub accuracy: Option<f32>,
    pub combat: Option<f32>,
    pub kills: u32,
    pub best_streak: u32,
    pub show_kills: bool,
    pub held: Option<(u32, bool)>,
    pub position: Option<[f32; 3]>,
    /// Hacia dónde miras, en grados (0 = sur, 90 = oeste, como en el juego).
    pub yaw: Option<f32>,
    pub speed: Option<f32>,
    pub memory_mb: u32,
    pub clock: [u32; 3],
    /// Día y hora del mundo (0–24).
    pub world: Option<(u32, f32)>,
    pub session: f32,
    pub stopwatch: f32,
    pub rival: Option<Rival>,
    pub effects: Vec<Effect>,
}

impl HudData {
    /// Datos de muestra para el editor y las vistas previas.
    pub fn sample(time: f64) -> HudData {
        // Se pulsa un rato y, al soltarla, se apaga en 0,12 s.
        let beat = |every: f64, on: f64| (1.0 - ((time % every) - on).max(0.0) / 0.12).max(0.0) as f32;
        let effect = |kind, level, whole: f64| Effect { kind, level, left: Some((whole - time % whole) as f32), whole: whole as f32 };
        HudData {
            time,
            fps: 144.0,
            low: 121.0,
            cps: [9, 3],
            keys: [1.0, beat(2.0, 0.5), 0.0, beat(3.0, 0.7), beat(1.6, 0.3)],
            mouse: [beat(0.3, 0.15), beat(1.4, 0.4)],
            ping: Some(32),
            server: Some("play.servidor.net".into()),
            hotbar: None,
            covered: None,
            offhand: false,
            armor: [Some(Piece { material: 3, damage: 40 }), Some(Piece { material: 3, damage: 210 }), Some(Piece { material: 7, damage: 300 }), Some(Piece { material: 2, damage: 170 })],
            hands: [Some(Tool { name: "diamond_sword".into(), damage: 420, count: 1 }), Some(Tool { name: "shield".into(), damage: 60, count: 1 })],
            combo: 4,
            reach: Some(2.8),
            accuracy: Some(0.64),
            combat: Some(3.4),
            kills: 5,
            best_streak: 8,
            show_kills: true,
            held: Some((64, true)),
            position: Some([128.4, 71.0, -342.7]),
            yaw: Some(((time * 12.0) % 360.0) as f32),
            speed: Some(5.6),
            memory_mb: 1890,
            clock: [21, 45, 12],
            world: Some((12, 18.5)),
            session: 5040.0,
            stopwatch: 72.4,
            rival: Some(Rival {
                name: "Rival".into(),
                health: 11.0,
                max_health: 20.0,
                estimated: false,
                armor: [Some(Piece { material: 3, damage: 40 }), Some(Piece { material: 3, damage: 90 }), Some(Piece { material: 3, damage: 60 }), Some(Piece { material: 3, damage: 30 })],
                distance: 2.8,
                head: None,
                age: 0.5,
            }),
            effects: vec![effect(10, 0, 9.0), effect(1, 1, 92.0), effect(12, 0, 480.0)],
        }
    }
}

/// Aspecto de un elemento, sacado de sus ajustes.
#[derive(Clone, Copy)]
pub struct Style {
    pub scale: f32,
    back: Option<Color32>,
    round: f32,
    text: Color,
    shadow: bool,
    mode: usize,
    accent: Color,
    second: Color,
    speed: f32,
    border: bool,
    border_rgb: bool,
    /// El color va en todas las letras y no solo en el dato.
    all: bool,
}

impl Style {
    pub fn of(m: &Module, part: Option<usize>) -> Style {
        Style {
            scale: m.scale(part).max(0.1),
            back: m.on("Fondo").then(|| paint_color(m.color("Color de fondo"))),
            round: m.float("Redondeo"),
            text: m.color("Color de texto"),
            shadow: m.on("Sombra"),
            mode: m.choice("Modo de color"),
            accent: m.color("Acento"),
            second: m.color("Segundo color"),
            speed: m.float("Velocidad RGB"),
            border: m.on("Borde"),
            border_rgb: m.on("Borde RGB"),
            all: m.on("Todo de color"),
        }
    }

    /// Color de acento de la letra número `i` en el momento `t`.
    pub fn accent(&self, t: f64, i: usize) -> Color {
        let turn = t as f32 * 0.22 * self.speed;
        match self.mode {
            1 => Color::from_hsv(turn, 0.72, 1.0),
            2 => Color::from_hsv(turn - i as f32 * 0.045, 0.72, 1.0),
            3 => self.accent.mix(self.second, 0.5 + 0.5 * (t as f32 * 1.6 * self.speed - i as f32 * 0.45).sin()),
            _ => self.accent,
        }
    }
}

/// Dónde se dibuja un elemento. Sin `painter` solo se mide.
struct Ink<'a> {
    draw: bool,
    p: &'a Painter,
    kit: &'a Kit,
    at: Pos2,
    st: Style,
    t: f64,
    alpha: f32,
    /// Letra moderna en vez de la del juego.
    modern: bool,
}

#[derive(Clone, Copy)]
enum Tone {
    Plain,
    Accent,
    Fixed(Color32),
}

const PAD: Vec2 = vec2(8.0, 5.0);
/// Alto de una línea normal (letra de 20).
const LINE: f32 = 20.0;

impl Ink<'_> {
    fn k(&self) -> f32 {
        self.st.scale
    }

    fn point(&self, x: f32, y: f32) -> Pos2 {
        let k = self.k();
        whole_pixel(self.at + vec2(x, y) * k, self.p.pixels_per_point())
    }

    fn area(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_max(self.point(x, y), self.point(x + w, y + h))
    }

    fn fade(&self, c: Color32) -> Color32 {
        if self.alpha >= 1.0 { c } else { c.gamma_multiply(self.alpha) }
    }

    fn layout(&self, parts: &[(&str, Tone)], size: f32, first: usize) -> Arc<Galley> {
        let font = if self.modern { kit::strong(size * self.k()) } else { kit::game(size * self.k()) };
        let mut job = LayoutJob::default();
        job.wrap.max_width = f32::INFINITY;
        let mut i = first;
        for (s, tone) in parts {
            let mut push = |s: &str, c: Color32| job.append(s, 0.0, TextFormat { font_id: font.clone(), color: self.fade(c), ..Default::default() });
            match tone {
                Tone::Plain if !self.st.all => push(s, paint_color(self.st.text)),
                Tone::Fixed(c) => push(s, *c),
                // Los modos con onda dan un color a cada letra.
                Tone::Accent | Tone::Plain if self.st.mode >= 2 => {
                    for c in s.chars() {
                        push(c.encode_utf8(&mut [0; 4]), paint_color(self.st.accent(self.t, i)));
                        i += 1;
                    }
                }
                Tone::Accent | Tone::Plain => push(s, paint_color(self.st.accent(self.t, 0))),
            }
        }
        self.p.layout_job(job)
    }

    /// Escribe y devuelve el ancho, sin escalar.
    fn text(&self, x: f32, y: f32, align: f32, parts: &[(&str, Tone)], size: f32) -> f32 {
        let g = self.layout(parts, size, 0);
        let w = g.size().x / self.k();
        if self.draw {
            let mut at = self.point(x - w * align, y);
            // La letra del juego deja su aire arriba: se centra en su línea.
            at.y += ((size * self.k() - g.size().y) / 2.0).round();
            if self.st.shadow {
                let off = (size / 10.0 * self.k()).round().max(1.0);
                self.p.galley_with_override_text_color(at + vec2(off, off), g.clone(), self.fade(Color32::from_black_alpha(140)));
            }
            self.p.galley(at, g, Color32::WHITE);
        }
        w
    }

    /// Raya con las puntas redondas.
    fn pill(&self, x: f32, y: f32, w: f32, h: f32, c: Color32) {
        if self.draw {
            let r = self.area(x, y, w, h);
            self.p.rect_filled(r, r.height() / 2.0, self.fade(c));
        }
    }

    fn rect(&self, x: f32, y: f32, w: f32, h: f32, c: Color32) {
        if self.draw {
            kit::blocks(self.p, [(self.area(x, y, w, h), self.fade(c))]);
        }
    }

    /// Fondo y borde de una caja, con el aspecto elegido.
    fn frame(&self, x: f32, y: f32, w: f32, h: f32, fill: Option<Color32>) {
        if !self.draw {
            return;
        }
        let r = self.area(x, y, w, h);
        let round = (self.st.round * self.k()).min(r.height() / 2.0);
        if let Some(c) = fill.or(self.st.back) {
            self.p.rect_filled(r, round, self.fade(c));
        }
        if self.st.border {
            let c = if self.st.border_rgb { Color::from_hsv(self.t as f32 * 0.22 * self.st.speed, 0.72, 1.0) } else { self.st.accent(self.t, 0) };
            self.p.rect_stroke(r, round, egui::Stroke::new((2.0 * self.k()).round().max(1.0), self.fade(paint_color(c))), egui::StrokeKind::Inside);
        }
    }


    /// Pieza de armadura con su textura del juego o, si no está, dibujada.
    fn piece(&self, x: f32, y: f32, size: f32, slot: usize, piece: Piece) {
        if !self.draw {
            return;
        }
        let name = if piece.material == 5 { "elytra".to_string() } else { format!("{}_{}", MATERIALS[piece.material as usize % 9], PIECES[slot]) };
        let r = self.area(x, y, size, size);
        match self.kit.items.get(&name) {
            Some(t) => kit::quad(self.p, t.id(), r, kit::FULL, self.fade(Color32::WHITE)),
            None => self.kit.art(self.p, r, ["@casco", "@peto", "@pantalon", "@botas"][slot], self.fade(material_tint(piece.material))),
        }
    }

    /// Un arma o herramienta con su textura del juego.
    fn held(&self, x: f32, y: f32, size: f32, name: &str) {
        if !self.draw {
            return;
        }
        let r = self.area(x, y, size, size);
        match self.kit.items.get(name) {
            Some(t) => kit::quad(self.p, t.id(), r, kit::FULL, self.fade(Color32::WHITE)),
            None => kit::icon(self.p, r.center(), r.height() * 0.8, kit::module_icon("Armadura"), self.fade(Color32::WHITE)),
        }
    }

    fn boxed(&self, w: f32, h: f32) {
        self.frame(0.0, 0.0, w, h, None);
    }

    /// Caja con una línea de texto.
    fn line(&self, parts: &[(&str, Tone)]) -> Vec2 {
        let w = self.layout(parts, TEXT, 0).size().x / self.k();
        let size = if self.st.back.is_some() || self.st.border { vec2(w + PAD.x * 2.0, LINE + PAD.y * 2.0) } else { vec2(w, LINE) };
        if self.draw {
            self.boxed(size.x, size.y);
            self.text(size.x / 2.0, (size.y - LINE) / 2.0, 0.5, parts, TEXT);
        }
        size
    }

    /// Un dato con su nombre, escrito como haya elegido el usuario.
    fn value(&self, m: &Module, name: &str, value: &str, unit: &str) -> Vec2 {
        use Tone::{Accent, Plain};
        let tail = if unit.is_empty() { name } else { unit };
        let v = if unit.is_empty() { value.to_string() } else { format!("{value} {unit}") };
        match m.choice("Formato") {
            1 => self.line(&[(name, Plain), (" ", Plain), (&v, Accent)]),
            2 => self.line(&[("[", Plain), (value, Accent), (" ", Plain), (tail, Plain), ("]", Plain)]),
            3 => self.line(&[(value, Accent)]),
            _ => self.line(&[(value, Accent), (" ", Plain), (tail, Plain)]),
        }
    }
}

fn wear_color(left: f32) -> Color32 {
    let (r, y, g) = (Color32::from_rgb(0xF0, 0x55, 0x5B), Color32::from_rgb(0xFF, 0xD8, 0x4A), Color32::from_rgb(0x7B, 0xE0, 0x66));
    if left < 0.5 { mix(r, y, left * 2.0) } else { mix(y, g, left * 2.0 - 1.0) }
}

fn clock(seconds: f32) -> String {
    let s = seconds.max(0.0) as u32;
    if s >= 3600 { format!("{} h {:02} min", s / 3600, s / 60 % 60) } else { format!("{} min {:02} s", s / 60, s % 60) }
}

/// Dibuja (o mide) un elemento. `None` si ahora no tiene nada que enseñar.
fn element(m: &Module, part: Option<usize>, d: &HudData, ink: &Ink) -> Option<Vec2> {
    let one = |v: f32| format!("{v:.1}");
    Some(match m.id {
        "FPS" => ink.value(m, "FPS", &format!("{:.0}", d.fps), ""),
        "FPS mínimos" => ink.value(m, "FPS mín.", &format!("{:.0}", d.low), ""),
        "CPS" => {
            let v = if m.on("Clic derecho") { format!("{} | {}", d.cps[0], d.cps[1]) } else { d.cps[0].to_string() };
            ink.value(m, "CPS", &v, "")
        }
        "Ping" => ink.value(m, "Ping", &d.ping?.to_string(), "ms"),
        "Combo" => {
            if d.combo == 0 && m.on("Ocultar a cero") {
                return None;
            }
            ink.value(m, "Combo", &d.combo.to_string(), "")
        }
        "Alcance" => ink.value(m, "Alcance", &one(d.reach?), "bloques"),
        "Precisión" => ink.value(m, "Precisión", &format!("{:.0}%", d.accuracy? * 100.0), ""),
        "Tiempo de combate" => ink.value(m, "En combate", &one(d.combat?), "s"),
        "Kills" => {
            if !d.show_kills {
                return None;
            }
            let name = if d.kills == 1 { "Baja" } else { "Bajas" };
            if m.on("Récord") && m.choice("Formato") != 3 && d.best_streak > 0 {
                let (k, b) = (d.kills.to_string(), format!("récord {}", d.best_streak));
                return Some(ink.line(&[(&k, Tone::Accent), (" ", Tone::Plain), (name, Tone::Plain), (" · ", Tone::Plain), (&b, Tone::Plain)]));
            }
            ink.value(m, name, &d.kills.to_string(), "")
        }
        "Bloques" => {
            let (count, blocks) = d.held?;
            ink.value(m, if !blocks { "En mano" } else if count == 1 { "Bloque" } else { "Bloques" }, &count.to_string(), "")
        }
        "Velocidad" => ink.value(m, "Velocidad", &one(d.speed?), "bloques/s"),
        "Memoria" => ink.value(m, "Memoria", &one(d.memory_mb as f32 / 1024.0), "GB"),
        "Reloj" => {
            let [h, min, s] = d.clock;
            let (hour, tail) = if m.on("24 horas") { (h, "") } else { ((h + 11) % 12 + 1, if h < 12 { " a. m." } else { " p. m." }) };
            let mut v = if m.on("24 horas") { format!("{hour:02}:{min:02}") } else { format!("{hour}:{min:02}") };
            if m.on("Segundos") {
                v += &format!(":{s:02}");
            }
            match m.choice("Formato") {
                1 => ink.line(&[("Hora ", Tone::Plain), (&v, Tone::Accent), (tail, Tone::Plain)]),
                2 => ink.line(&[("[", Tone::Plain), (&v, Tone::Accent), (tail, Tone::Plain), ("]", Tone::Plain)]),
                _ => ink.line(&[(&v, Tone::Accent), (tail, Tone::Plain)]),
            }
        }
        "Hora del mundo" => {
            let (day, hour) = d.world?;
            let v = format!("{:02}:{:02}", hour as u32 % 24, (hour.fract() * 60.0) as u32);
            ink.line(&[("Día ", Tone::Plain), (&day.to_string(), Tone::Accent), ("  ", Tone::Plain), (&v, Tone::Accent)])
        }
        "Tiempo de juego" => ink.value(m, "Jugando", &clock(d.session), ""),
        "Cronómetro" => {
            let s = d.stopwatch;
            ink.value(m, "Crono", &format!("{:02}:{:04.1}", (s / 60.0) as u32, s % 60.0), "")
        }
        "Servidor" => {
            let s = d.server.as_deref()?;
            if m.choice("Formato") == 1 { ink.line(&[("Servidor ", Tone::Plain), (s, Tone::Accent)]) } else { ink.line(&[(s, Tone::Accent)]) }
        }
        "Coordenadas" => coordinates(m, d, ink)?,
        "Rumbo" => compass(m, d.yaw?, ink),
        "Teclas" => keystrokes(m, d, ink),
        "Armadura" => armor(m, part, d, ink)?,
        "Rival" => rival(m, d, ink)?,
        "Efectos" => effects(m, d, ink)?,
        _ => return None,
    })
}

/// Lo que queda, como lo escribe el juego: 1:32.
fn countdown(left: Option<f32>) -> String {
    let Some(s) = left.map(|s| s.max(0.0) as u32) else { return "∞".into() };
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

/// Como en el juego, el nivel I no se escribe.
fn roman(level: u8) -> String {
    const ALL: [&str; 10] = ["", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"];
    ALL.get(usize::from(level)).map_or_else(|| (u32::from(level) + 1).to_string(), |s| s.to_string())
}

/// El color de un efecto, lo bastante claro para leerse sobre el juego.
fn readable(c: Color) -> Color32 {
    let [r, g, b, _] = c.0;
    let most = f32::from(r.max(g).max(b)).max(1.0);
    // Primero se le sube la fuerza sin cambiar el tono; luego, un poco de blanco.
    let up = (190.0 / most).max(1.0);
    let full = Color32::from_rgb((f32::from(r) * up) as u8, (f32::from(g) * up) as u8, (f32::from(b) * up) as u8);
    mix(full, Color32::WHITE, 0.25)
}

/// Los efectos que llevas: su icono del juego, su nombre con el nivel y lo que
/// les queda. Primero los que antes se acaban.
fn effects(m: &Module, d: &HudData, ink: &Ink) -> Option<Vec2> {
    const ICON: f32 = 36.0;
    let (icon, name, bar) = (m.on("Icono"), m.on("Nombre"), m.on("Barra de tiempo"));
    // El icono, hacia el borde de la pantalla que tenga más cerca.
    let right = match m.choice("Lado del icono") {
        0 => m.place[0] > 0.5,
        n => n == 2,
    };
    let pad = if ink.st.back.is_some() || ink.st.border { PAD } else { Vec2::ZERO };
    let lead = if icon { ICON + 8.0 } else { 0.0 };
    let tall = if name { LINE * 2.0 } else if icon { ICON } else { LINE };
    let step = tall + if bar { 8.0 } else { 0.0 } + 6.0;
    let mut rows = Vec::new();
    for e in d.effects.iter().filter(|e| e.left.is_some() || !m.on("Ocultar los que no se acaban")) {
        let kind = lex_core::effects::of(e.kind);
        let color = kind.map_or(Color32::WHITE, |k| readable(k.color));
        let (mut title, level, time) = (kind.map_or_else(|| format!("Efecto {}", e.kind), |k| k.name.to_string()), roman(e.level), countdown(e.left));
        if !level.is_empty() {
            title = format!("{title} {level}");
        }
        let short = if level.is_empty() { level } else { format!("{level} ") };
        let wide = |parts: &[(&str, Tone)]| ink.layout(parts, TEXT, 0).size().x / ink.k();
        let w = if name { wide(&[(&title, Tone::Plain)]).max(wide(&[(&time, Tone::Accent)])) } else { wide(&[(&short, Tone::Plain), (&time, Tone::Accent)]) };
        rows.push((e, kind, color, title, short, time, lead + w));
    }
    let widest = rows.iter().map(|r| r.6).reduce(f32::max)?;
    let across = m.on("En horizontal");
    let size = if across {
        vec2(rows.iter().map(|r| r.6 + 14.0).sum::<f32>() - 14.0, step - 6.0)
    } else {
        vec2(widest, step * rows.len() as f32 - 6.0)
    } + pad * 2.0;
    if !ink.draw {
        return Some(size);
    }
    ink.boxed(size.x, size.y);
    let mut at = pad;
    for (e, kind, color, title, short, time, own) in &rows {
        let w = if across { *own } else { widest };
        if icon {
            let (x, y) = (if right { at.x + w - ICON } else { at.x }, at.y + (tall - ICON) / 2.0);
            match kind.and_then(|k| ink.kit.items.get(&format!("effect_{}", k.id))) {
                Some(t) => kit::quad(ink.p, t.id(), ink.area(x, y, ICON, ICON), kit::FULL, ink.fade(Color32::WHITE)),
                None => kit::icon(ink.p, ink.area(x, y, ICON, ICON).center(), ICON * 0.8 * ink.k(), kit::module_icon("Efectos"), ink.fade(*color)),
            }
        }
        // En los últimos segundos late, una vez en cada uno.
        let late = e.left.filter(|left| m.on("Parpadea al acabarse") && *left < m.int("Desde") as f32);
        let ink = &Ink { alpha: ink.alpha * late.map_or(1.0, |left| 0.65 + 0.35 * (left * std::f32::consts::TAU).cos()), ..*ink };
        let (x, side) = if right { (at.x + w - lead, 1.0) } else { (at.x + lead, 0.0) };
        if name {
            let tone = if m.on("Del color del efecto") { Tone::Fixed(*color) } else { Tone::Plain };
            ink.text(x, at.y, side, &[(title, tone)], TEXT);
            ink.text(x, at.y + LINE, side, &[(time, Tone::Accent)], TEXT);
        } else {
            ink.text(x, at.y + (tall - LINE) / 2.0, side, &[(short, Tone::Plain), (time, Tone::Accent)], TEXT);
        }
        if bar {
            let part = e.left.map_or(1.0, |left| (left / e.whole.max(0.05)).clamp(0.0, 1.0));
            ink.rect(at.x, at.y + tall + 3.0, w, 4.0, Color32::from_black_alpha(150));
            ink.rect(if right { at.x + w * (1.0 - part) } else { at.x }, at.y + tall + 3.0, w * part, 4.0, *color);
        }
        at += if across { vec2(w + 14.0, 0.0) } else { vec2(0.0, step) };
    }
    Some(size)
}

fn coordinates(m: &Module, d: &HudData, ink: &Ink) -> Option<Vec2> {
    use Tone::{Accent, Plain};
    let p = d.position?;
    let show = |v: f32| if m.on("Decimales") { format!("{v:.1}") } else { format!("{:.0}", v.floor()) };
    let row = |p: [f32; 3]| [show(p[0]), show(p[1]), show(p[2])];
    let mut rows = vec![("", row(p))];
    if m.on("Coordenadas del Nether") {
        rows.push(("Nether ", row([p[0] / 8.0, p[1], p[2] / 8.0])));
    }
    if m.on("En una línea") {
        let lines: Vec<Vec<(&str, Tone)>> = rows
            .iter()
            .map(|(name, v)| {
                let mut line = if name.is_empty() { vec![] } else { vec![(*name, Plain)] };
                for (axis, v) in ["X ", "  Y ", "  Z "].into_iter().zip(v) {
                    line.extend([(axis, Plain), (v.as_str(), Accent)]);
                }
                line
            })
            .collect();
        let w = lines.iter().map(|l| ink.layout(l, TEXT, 0).size().x / ink.k()).fold(0.0, f32::max);
        let size = vec2(w + PAD.x * 2.0, PAD.y * 2.0 + lines.len() as f32 * (LINE + 4.0) - 4.0);
        ink.boxed(size.x, size.y);
        for (i, l) in lines.iter().enumerate() {
            ink.text(size.x / 2.0, PAD.y + i as f32 * (LINE + 4.0), 0.5, l, TEXT);
        }
        return Some(size);
    }
    let mut lines: Vec<[(&str, Tone); 2]> = Vec::new();
    for (name, v) in &rows {
        for (axis, v) in [["X ", "Y ", "Z "], ["NX ", "NY ", "NZ "]][usize::from(!name.is_empty())].into_iter().zip(v) {
            lines.push([(axis, Plain), (v, Accent)]);
        }
    }
    let w = lines.iter().map(|l| ink.layout(l, TEXT, 0).size().x / ink.k()).fold(60.0, f32::max);
    let size = vec2(w + PAD.x * 2.0, PAD.y * 2.0 + lines.len() as f32 * (LINE + 4.0) - 4.0);
    ink.boxed(size.x, size.y);
    for (i, l) in lines.iter().enumerate() {
        ink.text(PAD.x, PAD.y + i as f32 * (LINE + 4.0), 0.0, l, TEXT);
    }
    Some(size)
}

fn compass(m: &Module, yaw: f32, ink: &Ink) -> Vec2 {
    let w = m.float("Ancho").max(60.0);
    let degrees = m.on("Grados");
    let size = vec2(w, if degrees { 58.0 } else { 40.0 });
    ink.boxed(size.x, size.y);
    if !ink.draw {
        return size;
    }
    // 180° caben en el ancho. En el juego, 0 es el sur y se gira hacia el oeste.
    let per = w / 180.0;
    for step in 0..24 {
        let angle = step as f32 * 15.0;
        let off = (angle - yaw + 540.0).rem_euclid(360.0) - 180.0;
        let x = w / 2.0 + off * per;
        let edge = ((x.min(w - x)) / 34.0).clamp(0.0, 1.0);
        if edge <= 0.0 {
            continue;
        }
        let name = match step {
            0 => "S",
            3 => "SO",
            6 => "O",
            9 => "NO",
            12 => "N",
            15 => "NE",
            18 => "E",
            21 => "SE",
            _ => "",
        };
        let main = step % 6 == 0;
        let white = paint_color(ink.st.text).gamma_multiply(edge);
        if name.is_empty() {
            ink.rect(x - 1.0, 12.0, 2.0, 10.0, white.gamma_multiply(0.55));
        } else {
            let tone = if main { paint_color(ink.st.accent(ink.t, step)).gamma_multiply(edge) } else { white };
            ink.text(x, 7.0, 0.5, &[(name, Tone::Fixed(tone))], TEXT);
        }
    }
    // Marca de hacia dónde miras.
    let c = paint_color(ink.st.accent(ink.t, 0));
    for i in 0..4 {
        ink.rect(w / 2.0 - 4.0 + i as f32, 36.0 - i as f32 - 1.0, 8.0 - i as f32 * 2.0, 1.0, c);
    }
    if degrees {
        ink.text(w / 2.0, 38.0, 0.5, &[(&format!("{:.0}°", yaw.rem_euclid(360.0)), Tone::Plain)], TEXT);
    }
    size
}

/// Las teclas, como en los demás clientes: cuadros translúcidos que se
/// encienden al pulsar. La letra no cambia de color, así siempre se lee.
fn keystrokes(m: &Module, d: &HudData, ink: &Ink) -> Vec2 {
    let modern = m.choice("Letra") == 0;
    let ink = &Ink { modern, ..*ink };
    let (key, gap) = (44.0, m.float("Separación"));
    let wide = key * 3.0 + gap * 2.0;
    let words = paint_color(ink.st.text);
    let big = if modern { 18.0 } else { TEXT };
    let cap = |x: f32, y: f32, w: f32, h: f32, level: f32, label: &str, small: Option<String>| {
        // Con RGB en ola, cada tecla va un poco por detrás de la anterior.
        let lit = paint_color(ink.st.accent(ink.t, ((x + y) / 24.0) as usize));
        let back = ink.st.back.unwrap_or(Color32::TRANSPARENT);
        // Pulsada se encoge un poco, como si bajara.
        let s = level;
        ink.frame(x + s, y + s, w - s * 2.0, h - s * 2.0, Some(mix(back, lit, level)));
        // Con las letras de color, al pulsar vuelven a blanco: siempre se leen.
        let words = if ink.st.all { mix(lit.to_opaque(), words, level) } else { words };
        let tone = Tone::Fixed(words);
        if label == "_" {
            ink.pill(x + w / 2.0 - 22.0, y + h / 2.0 - 1.5, 44.0, 3.0, words);
        } else if let Some(s) = small {
            let (top, low) = if modern { (14.0, 11.0) } else { (TEXT, TEXT / 2.0) };
            let air = if modern { 1.0 } else { 3.0 };
            let y = y + (h - top - low - air) / 2.0;
            ink.text(x + w / 2.0, y, 0.5, &[(label, tone)], top);
            ink.text(x + w / 2.0, y + top + air, 0.5, &[(&s, Tone::Fixed(words.gamma_multiply(0.85)))], low);
        } else {
            ink.text(x + w / 2.0, y + (h - big) / 2.0, 0.5, &[(label, tone)], big);
        }
    };
    let mut y = 0.0;
    cap(key + gap, y, key, key, d.keys[0], "W", None);
    y += key + gap;
    for (i, label) in ["A", "S", "D"].into_iter().enumerate() {
        cap(i as f32 * (key + gap), y, key, key, d.keys[i + 1], label, None);
    }
    y += key + gap;
    if m.on("Botones del ratón") {
        let w = (wide - gap) / 2.0;
        let cps = m.on("CPS en los botones");
        for (i, label) in ["LMB", "RMB"].into_iter().enumerate() {
            cap(i as f32 * (w + gap), y, w, key, d.mouse[i], label, cps.then(|| format!("{} CPS", d.cps[i])));
        }
        y += key + gap;
    }
    if m.on("Barra espaciadora") {
        cap(0.0, y, wide, 22.0, d.keys[4], "_", None);
        y += 22.0 + gap;
    }
    vec2(wide, y - gap)
}

/// Lado del cuadro de una pieza: el mismo que los de la barra de objetos.
const SLOT: f32 = 44.0;
const PIECE_GAP: f32 = 2.0;

/// Cómo queda cada icono: su lado, dónde va el número y lo que ocupa todo.
struct Shape {
    side: f32,
    icon: Vec2,
    number: Vec2,
    align: f32,
    size: Vec2,
}

/// Alto y ancho que se guardan para el número.
const NUMBER: Vec2 = vec2(40.0, 17.0);

fn shape(m: &Module) -> Shape {
    let side = if m.choice("Marco") == 0 { 36.0 } else { SLOT };
    let says = m.choice("Lo que queda") < 2;
    let (wide, tall) = (side.max(NUMBER.x), side + NUMBER.y);
    let middle = (side - NUMBER.y) / 2.0;
    match m.choice("Número") {
        _ if !says => Shape { side, icon: Vec2::ZERO, number: Vec2::ZERO, align: 0.0, size: Vec2::splat(side) },
        0 => Shape { side, icon: vec2((wide - side) / 2.0, 0.0), number: vec2(wide / 2.0, side), align: 0.5, size: vec2(wide, tall) },
        1 => Shape { side, icon: vec2((wide - side) / 2.0, NUMBER.y), number: vec2(wide / 2.0, 0.0), align: 0.5, size: vec2(wide, tall) },
        2 => Shape { side, icon: Vec2::ZERO, number: vec2(side + 3.0, middle), align: 0.0, size: vec2(side + NUMBER.x, side) },
        _ => Shape { side, icon: vec2(NUMBER.x, 0.0), number: vec2(NUMBER.x - 3.0, middle), align: 1.0, size: vec2(side + NUMBER.x, side) },
    }
}

/// Una pieza suelta (`part`) o las que llevas, en fila o en columna.
fn armor(m: &Module, part: Option<usize>, d: &HudData, ink: &Ink) -> Option<Vec2> {
    let s = shape(m);
    if let Some(slot) = part {
        wearing(m, d, slot)?;
        slot_box(m, ink, Vec2::ZERO, &s, slot, d);
        return Some(s.size);
    }
    let worn: Vec<usize> = (0..6).filter(|i| wearing(m, d, *i).is_some()).collect();
    if worn.is_empty() {
        return None;
    }
    let step = if m.on("En vertical") { vec2(0.0, s.size.y + PIECE_GAP) } else { vec2(s.size.x + PIECE_GAP, 0.0) };
    for (i, slot) in worn.iter().enumerate() {
        slot_box(m, ink, step * i as f32, &s, *slot, d);
    }
    Some(s.size + step * (worn.len() - 1) as f32)
}

/// Lo que aguanta y lo gastado de cada sitio: casco, peto, pantalón, botas y,
/// después, la mano principal y la otra. De las manos, solo lo que se gasta.
fn wearing(m: &Module, d: &HudData, slot: usize) -> Option<(u16, u16)> {
    match slot {
        0..4 => d.armor[slot].map(|p| (durability(p.material, slot).max(1), p.damage)),
        _ => {
            let wanted = if slot == 4 { "Lo que llevas en la mano" } else { "La otra mano" };
            let tool = d.hands.get(slot - 4)?.as_ref().filter(|_| m.on(wanted))?;
            Some((tool_life(&tool.name), tool.damage)).filter(|(life, _)| *life > 0)
        }
    }
}

/// Una pieza con lo que le queda. `at`: su esquina dentro del elemento.
fn slot_box(m: &Module, ink: &Ink, at: Vec2, s: &Shape, slot: usize, d: &HudData) {
    let Some((max, damage)) = wearing(m, d, slot).filter(|_| ink.draw) else { return };
    let (x, y) = (at.x + s.icon.x, at.y + s.icon.y);
    match m.choice("Marco") {
        1 => match ink.kit.items.get("cuadro") {
            Some(t) => kit::quad(ink.p, t.id(), ink.area(x, y, SLOT, SLOT), kit::FULL, ink.fade(Color32::WHITE)),
            None => {
                ink.rect(x, y, SLOT, SLOT, Color32::from_black_alpha(190));
                ink.rect(x + 2.0, y + 2.0, SLOT - 4.0, SLOT - 4.0, Color32::from_rgba_unmultiplied(139, 139, 139, 150));
                ink.rect(x + 4.0, y + 4.0, SLOT - 8.0, SLOT - 8.0, Color32::from_black_alpha(120));
            }
        },
        2 => ink.frame(x, y, SLOT, SLOT, Some(paint_color(m.color("Color de fondo")))),
        _ => {}
    }
    let edge = (s.side - 32.0) / 2.0;
    match (d.armor.get(slot).copied().flatten(), slot.checked_sub(4).and_then(|i| d.hands[i].as_ref())) {
        (Some(piece), _) => ink.piece(x + edge, y + edge, 32.0, slot, piece),
        (_, Some(tool)) => ink.held(x + edge, y + edge, 32.0, &tool.name),
        _ => {}
    }
    let left = max.saturating_sub(damage);
    let part = left as f32 / max as f32;
    match m.choice("Lo que queda") {
        n @ (0 | 1) => {
            let says = if n == 0 { format!("{:.0}%", (part * 100.0).ceil()) } else { left.to_string() };
            _ = ink.text(at.x + s.number.x, at.y + s.number.y, s.align, &[(&says, Tone::Fixed(wear_color(part)))], TEXT * 0.8);
        }
        // Como el juego: solo si está gastada, 13 píxeles de ancho.
        2 if damage > 0 => {
            ink.rect(x + edge + 4.0, y + edge + 26.0, 26.0, 4.0, Color32::BLACK);
            ink.rect(x + edge + 4.0, y + edge + 26.0, (13.0 * part).round() * 2.0, 2.0, paint_color(Color::from_hsv(part / 3.0, 1.0, 1.0)));
        }
        _ => {}
    }
}

fn rival(m: &Module, d: &HudData, ink: &Ink) -> Option<Vec2> {
    let r = d.rival.as_ref()?;
    let hold = m.float("Se queda en pantalla");
    if r.age > hold {
        return None;
    }
    let shows_armor = m.on("Armadura del rival") && r.armor.iter().any(Option::is_some);
    let size = vec2(264.0, 72.0);
    // Se desvanece en el último medio segundo.
    let ink = &Ink { alpha: ink.alpha * ((hold - r.age) / 0.5).clamp(0.0, 1.0), ..*ink };
    ink.boxed(size.x, size.y);
    if !ink.draw {
        return Some(size);
    }
    let head = ink.area(10.0, 10.0, 52.0, 52.0);
    match r.head {
        Some(id) => kit::quad(ink.p, id, head, kit::FULL, ink.fade(Color32::WHITE)),
        None => ink.kit.art(ink.p, ink.area(12.0, 12.0, 48.0, 48.0), "Rival", ink.fade(Color32::WHITE)),
    }
    let x = 72.0;
    let name: String = r.name.chars().take(14).collect();
    ink.text(x, 8.0, 0.0, &[(&name, Tone::Plain)], TEXT);
    let part = (r.health / r.max_health.max(1.0)).clamp(0.0, 1.0);
    let bar = size.x - x - 10.0;
    ink.rect(x, 32.0, bar, 10.0, Color32::from_black_alpha(170));
    ink.rect(x + 2.0, 34.0, (bar - 4.0) * part, 6.0, wear_color(part));
    let hp = format!("{}{:.0}", if r.estimated { "~" } else { "" }, r.health.ceil());
    let w = ink.text(x, 45.0, 0.0, &[(&hp, Tone::Accent)], TEXT);
    if m.on("Distancia") {
        ink.text(size.x - 10.0, 8.0, 1.0, &[(&format!("{:.1}", r.distance), Tone::Accent)], TEXT);
    }
    if shows_armor {
        let mut x = (x + 12.0 + w).max(size.x - 10.0 - 4.0 * 22.0);
        for (slot, p) in r.armor.iter().enumerate() {
            if let Some(p) = p {
                ink.piece(x, 46.0, 18.0, slot, *p);
            }
            x += 22.0;
        }
    }
    Some(size)
}

/// Un elemento (o un trozo suelto de él) ya colocado en pantalla.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Placed {
    pub module: usize,
    /// El trozo, si se coloca por separado.
    pub part: Option<usize>,
    pub rect: Rect,
}

/// Los trozos que se colocan por separado; `None` = el elemento entero.
pub fn parts(m: &Module) -> Vec<Option<usize>> {
    if m.parts.is_empty() || !m.on("Piezas sueltas") { vec![None] } else { (0..m.parts.len()).map(Some).collect() }
}

fn tool<'a>(p: &'a Painter, kit: &'a Kit, (m, part): (&Module, Option<usize>), d: &HudData, at: Option<Pos2>, base: f32, alpha: f32) -> Ink<'a> {
    let mut st = Style::of(m, part);
    st.scale *= base;
    // Sus números van sobre el juego, sin caja: siempre con sombra.
    st.shadow |= m.id == "Armadura";
    Ink { draw: at.is_some(), p, kit, at: at.unwrap_or(Pos2::ZERO), st, t: d.time, alpha, modern: false }
}

/// Tamaño que ocupa con estos datos. `None` si no hay nada que enseñar.
pub fn measure(p: &Painter, kit: &Kit, m: &Module, part: Option<usize>, d: &HudData, base: f32) -> Option<Vec2> {
    let ink = tool(p, kit, (m, part), d, None, base, 1.0);
    element(m, part, d, &ink).map(|v| v * ink.k())
}

/// Dibuja un elemento con su esquina en `at`.
#[allow(clippy::too_many_arguments)]
pub fn draw_at(p: &Painter, kit: &Kit, m: &Module, part: Option<usize>, d: &HudData, at: Pos2, base: f32, alpha: f32) {
    element(m, part, d, &tool(p, kit, (m, part), d, Some(at), base, alpha));
}

/// Tamaño con todos sus trozos juntos (para las vistas previas).
pub fn whole(p: &Painter, kit: &Kit, m: &Module, d: &HudData) -> Option<Vec2> {
    measure(p, kit, m, None, d, 1.0)
}

pub fn draw_whole(p: &Painter, kit: &Kit, m: &Module, d: &HudData, at: Pos2, base: f32) {
    draw_at(p, kit, m, None, d, at, base, 1.0);
}

/// Esquina de algo de este tamaño según su lugar guardado.
pub fn corner(screen: Rect, place: [f32; 2], size: Vec2) -> Pos2 {
    let free = (screen.size() - size).max(Vec2::ZERO);
    (screen.min + vec2(free.x * place[0], free.y * place[1])).round()
}

/// Dónde va un elemento: donde lo dejó el usuario o en su sitio de fábrica. Las
/// piezas de armadura empiezan pegadas a la barra de objetos: casco y peto a un
/// lado, y pantalón y botas al otro.
pub fn spot(screen: Rect, m: &Module, part: Option<usize>, size: Vec2, d: &HudData, base: f32) -> Pos2 {
    let Some(i) = part else { return corner(screen, m.place, size) };
    if let Some(place) = m.parts.get(i).copied().flatten() {
        return corner(screen, place, size);
    }
    let bar = d.hotbar.unwrap_or_else(|| Rect::from_min_max(pos2(screen.center().x - 182.0 * base, screen.bottom() - 44.0 * base), pos2(screen.center().x + 182.0 * base, screen.bottom())));
    let (step, gap) = (size.x + PIECE_GAP * base, 8.0 * base);
    // El cuadro de la otra mano ocupa 26 de los 182 puntos que mide la barra.
    let taken = if d.offhand { bar.width() * 26.0 / 182.0 } else { 0.0 };
    let left = |place: usize, of: usize| bar.left() - gap - taken - (of - place) as f32 * step + PIECE_GAP * base;
    let right = |place: usize| bar.right() + gap + place as f32 * step;
    // Casco y peto a la izquierda; pantalón, botas y lo que llevas en la mano, a
    // la derecha. La otra mano queda en la punta izquierda, como en el juego.
    let x = match (m.choice("Colocación"), i) {
        (0, 0 | 1) => left(i, 2),
        (0, 5) => left(0, 3),
        (0, _) => right(i - 2),
        (1, 5) => left(0, 6),
        (1, _) => left(i, 5),
        _ => right(i),
    };
    pos2(x.clamp(screen.left(), (screen.right() - size.x).max(screen.left())), bar.bottom() - size.y).round()
}

/// Un elemento que nadie ha movido y cae encima de otro se va al hueco libre más
/// cercano. `taken`: lo que ocupa el propio juego. Dice si lo ha movido.
pub fn settle(p: &Painter, kit: &Kit, modules: &mut [Module], i: usize, taken: &[Rect], screen: Rect, base: f32) -> bool {
    let mut d = HudData::sample(0.0);
    // Con unos cuantos efectos a la vez también tiene que caber.
    d.effects.extend_from_within(..2);
    let m = &modules[i];
    if m.home != Some(m.place) || parts(m) != [None] {
        return false;
    }
    let Some(size) = measure(p, kit, m, None, &d, base) else { return false };
    let mut busy = taken.to_vec();
    for o in modules.iter().enumerate().filter(|(j, o)| *j != i && o.enabled && o.is_hud()).map(|(_, o)| o) {
        busy.extend(parts(o).into_iter().filter_map(|part| {
            let size = measure(p, kit, o, part, &d, base)?;
            Some(Rect::from_min_size(spot(screen, o, part, size, &d, base), size))
        }));
    }
    let Some(at) = clear(&busy, screen, corner(screen, m.place, size), size, 6.0 * base) else { return false };
    let free = (screen.size() - size).max(Vec2::splat(1.0));
    modules[i].place = [((at.x - screen.left()) / free.x).clamp(0.0, 1.0), ((at.y - screen.top()) / free.y).clamp(0.0, 1.0)];
    true
}

/// La esquina libre más cercana a `from` para algo de ese tamaño. `None` si donde
/// está no estorba o no cabe en ningún sitio.
fn clear(busy: &[Rect], screen: Rect, from: Pos2, size: Vec2, gap: f32) -> Option<Pos2> {
    if !busy.iter().any(|b| b.intersects(Rect::from_min_size(from, size))) {
        return None;
    }
    let free = |at: Pos2| {
        let r = Rect::from_min_size(at, size);
        screen.expand(0.5).contains_rect(r) && !busy.iter().any(|b| b.expand(gap - 0.5).intersects(r))
    };
    let beside = |from: f32, len: f32, ends: fn(&Rect) -> [f32; 2]| -> Vec<f32> { std::iter::once(from).chain(busy.iter().map(ends).flat_map(|[a, b]| [a - gap - len, b + gap])).collect() };
    let (xs, ys) = (beside(from.x, size.x, |b| [b.left(), b.right()]), beside(from.y, size.y, |b| [b.top(), b.bottom()]));
    // Antes arriba o abajo que hacia un lado: así sigue pegado a su borde.
    let far = |at: &Pos2| (at.y - from.y).abs() + (at.x - from.x).abs() * 3.0;
    xs.iter().flat_map(|x| ys.iter().map(|y| pos2(*x, *y))).filter(|at| free(*at)).min_by(|a, b| far(a).total_cmp(&far(b)))
}

/// Dibuja todo el HUD y dice dónde ha quedado cada cosa.
pub fn draw(p: &Painter, kit: &Kit, modules: &[Module], d: &HudData, screen: Rect, base: f32) -> Vec<Placed> {
    let mut out = Vec::new();
    for (i, m) in modules.iter().enumerate().filter(|(_, m)| m.enabled && m.is_hud()) {
        for part in parts(m) {
            let Some(size) = measure(p, kit, m, part, d, base) else { continue };
            let at = spot(screen, m, part, size, d, base);
            if d.covered.is_some_and(|c| c.intersects(Rect::from_min_size(at, size))) {
                continue;
            }
            draw_at(p, kit, m, part, d, at, base, 1.0);
            out.push(Placed { module: i, part, rect: Rect::from_min_size(at, size) });
        }
    }
    out
}

/// La mira de LeX. Sin color, invierte lo que hay detrás, como la del juego.
pub fn crosshair(p: &Painter, center: Pos2, grid: &str, cell: f32, color: Option<Color32>, outline: bool) {
    let n = lex_core::catalog::GRID;
    let bytes = grid.as_bytes();
    let on = |x: i32, y: i32| x >= 0 && y >= 0 && (x as usize) < n && (y as usize) < n && bytes.get(y as usize * n + x as usize) == Some(&b'1');
    let corner = whole_pixel(center - Vec2::splat(cell * n as f32 / 2.0), p.pixels_per_point());
    let r = |x: i32, y: i32| Rect::from_min_size(corner + vec2(x as f32 * cell, y as f32 * cell), Vec2::splat(cell));
    let around = |x: i32, y: i32| (-1..=1).any(|a| (-1..=1).any(|b| on(x + a, y + b)));
    let cells = (-1..=n as i32).flat_map(|y| (-1..=n as i32).map(move |x| (x, y)));
    if outline {
        kit::blocks(p, cells.clone().filter(|(x, y)| !on(*x, *y) && around(*x, *y)).map(|(x, y)| (r(x, y), Color32::from_black_alpha(200))));
    }
    let ink = cells.filter(|(x, y)| on(*x, *y)).map(|(x, y)| (r(x, y), color.unwrap_or(Color32::WHITE)));
    match color {
        Some(_) => kit::blocks(p, ink),
        None => {
            let mut mesh = egui::Mesh::default();
            ink.for_each(|(r, c)| mesh.add_colored_rect(r, c));
            mesh.texture_id = kit::INVERT;
            p.add(egui::Shape::mesh(mesh));
        }
    }
}

/// Lo que dura la marca de haber acertado, en segundos.
pub const MARK: f32 = 0.26;

/// Lo que mide en el mundo un píxel de la letra de tu nombre, en bloques. En el
/// de los demás son 0,0224; el tuyo siempre está a cuatro bloques de la cámara,
/// así que se ve como el de alguien que está a cinco o seis.
pub const TAG_PIXEL: f32 = 0.019;

/// Tu nombre en tercera persona: el mismo cartel que pone el juego a los demás,
/// medido sobre él, con el logo delante. `px`: un píxel de su letra, en puntos.
pub fn nametag(p: &Painter, kit: &Kit, center: Pos2, name: &str, m: &Module, px: f32) {
    let ppp = p.pixels_per_point();
    // De medio en medio píxel de la pantalla: así la letra queda nítida.
    let px = ((px * m.float("Tamaño") * ppp * 2.0).round() / 2.0).max(1.0) / ppp;
    let ink = kit::paint_color(m.color("Color"));
    // Las mayúsculas miden siete píxeles en las dos letras.
    let font = if m.choice("Letra") == 0 { kit::game(10.0 * px) } else { kit::strong(9.6 * px) };
    let words = p.layout_no_wrap(name.into(), font, ink);
    let logo = if m.on("Logo LeX") { 11.0 * px } else { 0.0 };
    let size = vec2(logo + words.size().x + 2.0 * px, 10.0 * px);
    let r = Rect::from_min_size(whole_pixel(center - size / 2.0, ppp), size);
    if m.on("Fondo") {
        p.rect_filled(r, 0.0, kit::paint_color(m.color("Color de fondo")));
    }
    if logo > 0.0 {
        kit.badge(p, Rect::from_min_size(r.min + vec2(px, 0.5 * px), Vec2::splat(9.0 * px)), 1.0);
    }
    // La letra se apoya a ocho píxeles del borde de arriba.
    let stand = words.rows.first().and_then(|w| Some(w.pos.y + w.row.glyphs.first()?.pos.y)).unwrap_or(0.0);
    p.galley(whole_pixel(pos2(r.left() + logo + px, r.top() + 8.0 * px - stand), ppp), words, ink);
}

/// Dónde cae en la pantalla un punto que está `up` bloques por encima de tus
/// ojos, en tercera persona: la cámara gira alrededor de ellos y siempre los
/// tiene en el centro. `down`: cuánto mira hacia abajo, en grados.
pub fn above_you(screen: Rect, up: f32, down: f32, distance: f32, fov: f32) -> Option<(Pos2, f32)> {
    let (tilt, half) = (down.to_radians(), (fov.clamp(5.0, 170.0) / 2.0).to_radians().tan());
    let deep = distance - up * tilt.sin();
    // Tamaño de un bloque a esa distancia, en puntos.
    let block = screen.height() / 2.0 / half / deep;
    (deep > 0.3).then(|| (pos2(screen.center().x, screen.center().y - up * tilt.cos() * block), block))
}

/// Cuatro rayas en diagonal que se abren desde la mira al acertar un golpe.
pub fn hit_mark(p: &Painter, center: Pos2, age: f32, color: Color32, size: f32) {
    let t = (age / MARK).clamp(0.0, 1.0);
    let open = 1.0 - (1.0 - t).powi(3);
    let (from, to) = ((5.0 + 3.0 * open) * size, (9.0 + 5.0 * open) * size);
    let ink = color.gamma_multiply(1.0 - t * t);
    for (x, y) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let way = vec2(x, y) * std::f32::consts::FRAC_1_SQRT_2;
        let ends = [center + way * from, center + way * to];
        p.line_segment(ends, egui::Stroke::new(3.4 * size, Color32::from_black_alpha((90.0 * (1.0 - t)) as u8)));
        p.line_segment(ends, egui::Stroke::new(1.8 * size, ink));
    }
}

/// El punto, puesto justo en un píxel de la pantalla.
fn whole_pixel(at: Pos2, px: f32) -> Pos2 {
    pos2((at.x * px).round() / px, (at.y * px).round() / px)
}

/// Bordes rojos de «Aviso de vida baja». `force` de 0 a 1.
pub fn danger(p: &Painter, screen: Rect, force: f32) {
    let c = Color32::from_rgba_unmultiplied(220, 20, 30, (150.0 * force.clamp(0.0, 1.0)) as u8);
    let deep = screen.height() * 0.16;
    let clear = Color32::TRANSPARENT;
    let mut m = egui::Mesh::default();
    let inner = screen.shrink(deep);
    let corners = [screen.left_top(), screen.right_top(), screen.right_bottom(), screen.left_bottom()];
    let inside = [inner.left_top(), inner.right_top(), inner.right_bottom(), inner.left_bottom()];
    for i in 0..4 {
        m.colored_vertex(corners[i], c);
        m.colored_vertex(inside[i], clear);
    }
    for i in 0..4u32 {
        let j = (i + 1) % 4;
        m.add_triangle(i * 2, j * 2, i * 2 + 1);
        m.add_triangle(j * 2, j * 2 + 1, i * 2 + 1);
    }
    p.add(egui::Shape::mesh(m));
}

/// Aviso breve en el centro («Casco a punto de romperse»). `alpha` de 0 a 1.
pub fn warning(p: &Painter, screen: Rect, icon: char, message: &str, alpha: f32) {
    let g = p.layout_no_wrap(message.into(), kit::strong(15.0), kit::WHITE);
    let size = vec2(g.size().x + 58.0, 40.0);
    let at = pos2(screen.center().x - size.x / 2.0, screen.top() + screen.height() * 0.22 - (1.0 - alpha) * 8.0);
    let r = Rect::from_min_size(at.round(), size);
    p.rect(r, 12.0, Color32::from_rgba_unmultiplied(20, 12, 16, 215).gamma_multiply(alpha), egui::Stroke::new(1.0, kit::tint(kit::RED, 0.55 * alpha)), egui::StrokeKind::Inside);
    kit::icon(p, pos2(r.left() + 24.0, r.center().y), 19.0, icon, kit::RED.gamma_multiply(alpha));
    p.galley_with_override_text_color(pos2(r.left() + 42.0, r.center().y - g.size().y / 2.0).round(), g, kit::WHITE.gamma_multiply(alpha));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corners_keep_the_element_inside() {
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(1920.0, 1080.0));
        assert_eq!(corner(screen, [1.0, 1.0], vec2(100.0, 30.0)), pos2(1820.0, 1050.0));
        assert_eq!(corner(screen, [0.5, 0.0], vec2(100.0, 30.0)), pos2(910.0, 0.0));
        // Más grande que la pantalla: pegado a la esquina, nunca fuera por la izquierda.
        assert_eq!(corner(screen, [1.0, 0.5], vec2(5000.0, 30.0)).x, 0.0);
    }

    #[test]
    fn a_new_element_leaves_room_for_the_others() {
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(1920.0, 1080.0));
        let (from, size) = (pos2(15.0, 300.0), vec2(200.0, 250.0));
        let keys = Rect::from_min_size(pos2(8.0, 360.0), vec2(150.0, 190.0));
        // Sin nada debajo no se mueve de su sitio.
        assert_eq!(clear(&[], screen, from, size, 6.0), None);
        assert_eq!(clear(&[keys.translate(vec2(0.0, 300.0))], screen, from, size, 6.0), None);
        // Encima de las teclas, justo por arriba.
        assert_eq!(clear(&[keys], screen, from, size, 6.0), Some(pos2(15.0, 104.0)));
        // Si arriba también hay algo, por debajo.
        let counter = Rect::from_min_size(pos2(15.0, 200.0), vec2(80.0, 26.0));
        assert_eq!(clear(&[keys, counter], screen, from, size, 6.0), Some(pos2(15.0, 556.0)));
        // Y con toda la orilla ocupada, al lado.
        let wall = Rect::from_min_size(Pos2::ZERO, vec2(158.0, 1080.0));
        assert_eq!(clear(&[wall], screen, from, size, 6.0), Some(pos2(164.0, 300.0)));
        assert_eq!(clear(&[screen], screen, from, size, 6.0), None);
    }

    /// Como viene de fábrica no se pisa nada, y con las teclas donde las suele poner
    /// la gente, los efectos se apartan de ellas.
    #[test]
    fn the_factory_layout_has_no_overlaps() {
        let ctx = egui::Context::default();
        kit::install_fonts(&ctx, None, None);
        let kit = Kit::new(&ctx);
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(1920.0, 1080.0));
        let mut seen = false;
        // Las letras no están listas hasta el segundo fotograma.
        for _ in 0..2 {
            let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), ..Default::default() }, |ui| {
                let p = ui.painter();
                let mut c = lex_core::Config::default();
                let on: Vec<usize> = (0..c.modules.len()).filter(|i| c.modules[*i].enabled && c.modules[*i].is_hud()).collect();
                let moved: Vec<usize> = on.into_iter().filter(|i| settle(p, &kit, &mut c.modules, *i, &[], screen, 1.0)).collect();
                assert!(moved.is_empty(), "se pisan: {:?}", moved.iter().map(|i| c.modules[*i].id).collect::<Vec<_>>());
                c.module_mut("Teclas").place = [0.0042, 0.3887];
                let i = c.modules.iter().position(|m| m.id == "Efectos").unwrap();
                assert!(settle(p, &kit, &mut c.modules, i, &[], screen, 1.0));
                assert!(c.modules[i].place[0] < 0.02 && c.modules[i].place[1] < 0.3, "{:?}", c.modules[i].place);
                // Una vez en su sitio, ahí se queda.
                assert!(!settle(p, &kit, &mut c.modules, i, &[], screen, 1.0));
                seen = true;
            });
            out.textures_delta.clear();
        }
        assert!(seen);
    }

    #[test]
    fn loose_armor_starts_next_to_the_hotbar() {
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(1920.0, 1009.0));
        let c = lex_core::Config::default();
        let m = c.module("Armadura");
        let bar = Rect::from_min_max(pos2(778.0, 965.0), pos2(1142.0, 1009.0));
        let d = HudData { hotbar: Some(bar), ..Default::default() };
        let at: Vec<Pos2> = (0..4).map(|i| spot(screen, m, Some(i), Vec2::splat(44.0), &d, 1.0)).collect();
        // Casco y peto a la izquierda; pantalón y botas a la derecha.
        assert_eq!(at, [pos2(680.0, 965.0), pos2(726.0, 965.0), pos2(1150.0, 965.0), pos2(1196.0, 965.0)]);
        // Y las manos, en las puntas.
        assert_eq!([4, 5].map(|i| spot(screen, m, Some(i), Vec2::splat(44.0), &d, 1.0)), [pos2(1242.0, 965.0), pos2(634.0, 965.0)]);
        // Con algo en la otra mano, dejan sitio a su cuadro.
        let busy = HudData { offhand: true, ..d.clone() };
        assert_eq!(spot(screen, m, Some(1), Vec2::splat(44.0), &busy, 1.0), pos2(674.0, 965.0));
        assert_eq!(spot(screen, m, Some(2), Vec2::splat(44.0), &busy, 1.0), at[2]);
        // Al mover una, las demás se quedan donde estaban.
        let mut m = m.clone();
        m.parts[0] = Some([1.0, 0.0]);
        assert_eq!(spot(screen, &m, Some(0), Vec2::splat(44.0), &d, 1.0), pos2(1876.0, 0.0));
        assert_eq!(spot(screen, &m, Some(1), Vec2::splat(44.0), &d, 1.0), at[1]);
        m.set("Piezas sueltas", lex_core::Value::Bool(false));
        assert_eq!(parts(&m), [None]);
    }

    #[test]
    fn durability_matches_the_game() {
        assert_eq!(durability(3, 1), 528);
        assert_eq!(durability(7, 0), 407);
        assert_eq!(durability(5, 1), 432);
        assert_eq!(["diamond_sword", "netherite_axe", "golden_hoe", "bow", "shield", "dirt", "iron_ingot"].map(tool_life), [1561, 2031, 32, 384, 336, 0, 0]);
    }

    #[test]
    fn your_name_stays_over_your_head() {
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(1920.0, 1000.0));
        // De frente, a 4 bloques y con 90°: un bloque son 125 puntos.
        let (at, block) = above_you(screen, 0.8, 0.0, 4.0, 90.0).unwrap();
        assert!((block - 125.0).abs() < 0.01 && (at.y - 400.0).abs() < 0.01 && at.x == 960.0);
        // Desde arriba del todo queda en el centro, y más cerca.
        let (at, block) = above_you(screen, 0.8, 90.0, 4.0, 90.0).unwrap();
        assert!((at.y - 500.0).abs() < 0.01 && block > 150.0);
        assert!(above_you(screen, 0.8, 90.0, 0.9, 90.0).is_none());
    }

    #[test]
    fn times_are_readable() {
        assert_eq!(clock(5040.0), "1 h 24 min");
        assert_eq!(clock(65.0), "1 min 05 s");
        assert_eq!([Some(92.9), Some(9.0), Some(0.4), Some(3725.0), None].map(countdown), ["1:32", "0:09", "0:00", "1:02:05", "∞"]);
        assert_eq!([0, 1, 3, 9, 254].map(roman), ["", "II", "IV", "X", "255"]);
    }
}
