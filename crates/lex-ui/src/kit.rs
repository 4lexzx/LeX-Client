//! Lo básico de la interfaz: colores, letras, iconos y controles.
//!
//! Oscura y limpia: esquinas suaves, un color de acento y nada que no haga
//! falta. La letra del juego se queda para el HUD.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant};

use egui::epaint::Shadow;
use egui::epaint::text::VariationCoords;
use egui::{
    Align2, Color32, ColorImage, Context, CursorIcon, FontData, FontFamily, FontId, FontTweak, Id, LayerId, Mesh, Order, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, TextureHandle, TextureId, TextureOptions, Ui, Vec2, pos2, vec2,
};
use lex_core::{Category, Color, GameKeys, Key};

/// Tamaños de letra de los menús.
pub const SMALL: f32 = 12.0;
pub const TEXT: f32 = 13.5;
pub const TITLE: f32 = 18.0;

pub const fn hex(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

pub const BACK: Color32 = hex(0x0F1218);
pub const SIDE: Color32 = hex(0x13171F);
pub const CARD: Color32 = hex(0x1A1F29);
pub const CARD_HI: Color32 = hex(0x212734);
pub const FLOAT: Color32 = hex(0x1C222D);
pub const FIELD: Color32 = hex(0x2A3240);
pub const WHITE: Color32 = hex(0xF4F7FC);
pub const DIM: Color32 = hex(0xA9B4C6);
pub const FAINT: Color32 = hex(0x6F7C92);
/// Lo lleno de las barras.
const LIGHT: Color32 = hex(0xC9D2E0);
/// Los iconos de lo que está apagado.
pub const GRAY: Color32 = hex(0x6B7280);
pub const GREEN: Color32 = hex(0x3ED98A);
pub const GOLD: Color32 = hex(0xFFC94D);
pub const RED: Color32 = hex(0xFF6273);
/// Línea fina que separa y perfila.
pub const HAIR: Color32 = Color32::from_rgba_premultiplied(16, 16, 16, 16);

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_premultiplied(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()), m(a.a(), b.a()))
}

/// Un color con menos cuerpo, para fondos.
pub fn tint(c: Color32, alpha: f32) -> Color32 {
    c.gamma_multiply(alpha)
}

/// Letra que se lee sobre un color: oscura en los claros y blanca en los demás.
pub fn ink_on(c: Color32) -> Color32 {
    let light = 0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32;
    if light > 150.0 { hex(0x0B1018) } else { WHITE }
}

/// La luz que da un color, de 0 a 1, como la percibe el ojo.
fn light(c: Color32) -> f32 {
    let c = egui::Rgba::from(c);
    0.2126 * c.r() + 0.7152 * c.g() + 0.0722 * c.b()
}

/// Un color con fuerza para rellenos con letra blanca encima.
pub fn deep(c: Color32) -> Color32 {
    // Se oscurece lo justo para que el blanco se lea bien.
    let dark = (0..20).map(|i| mix(c, Color32::BLACK, i as f32 * 0.04)).find(|c| light(*c) < 0.24).unwrap_or(c);
    // Al oscurecer pierde viveza: se separa del gris.
    let gray = (u32::from(dark.r()) + u32::from(dark.g()) + u32::from(dark.b())) as f32 / 3.0;
    let vivid = |v: u8| (gray + (f32::from(v) - gray) * 1.22).clamp(0.0, 255.0) as u8;
    Color32::from_rgb(vivid(dark.r()), vivid(dark.g()), vivid(dark.b()))
}

pub fn paint_color(c: Color) -> Color32 {
    let [r, g, b, a] = c.0;
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

/// Acelera y frena: así se mueve todo.
pub fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Iconos sueltos de la interfaz (Phosphor, trazo grueso).
pub mod sign {
    pub const CLOSE: char = '\u{E4F6}';
    pub const CHECK: char = '\u{E182}';
    pub const PLUS: char = '\u{E3D4}';
    pub const DOWN: char = '\u{E136}';
    pub const RIGHT: char = '\u{E13A}';
    pub const SEARCH: char = '\u{E30C}';
    pub const RESET: char = '\u{E038}';
    pub const TRASH: char = '\u{E4A6}';
    pub const COPY: char = '\u{E1CA}';
    pub const PASTE: char = '\u{E196}';
    pub const GEAR: char = '\u{E270}';
    pub const STAR: char = '\u{E46A}';
    pub const MOVE: char = '\u{E0A4}';
    pub const GRID: char = '\u{E464}';
    pub const HANGER: char = '\u{E7FE}';
    pub const USER: char = '\u{E4C4}';
    pub const PERSON: char = '\u{E3A8}';
    pub const HIDE: char = '\u{E224}';
    pub const MIRROR: char = '\u{ED6A}';
    pub const WARNING: char = '\u{E4E0}';
    pub const SAVE: char = '\u{E248}';
    pub const SIDEBAR: char = '\u{EAB6}';
    pub const RAINBOW: char = '\u{E598}';
    pub const IMAGE: char = '\u{E2CA}';
    pub const LEFT_SIDE: char = '\u{E50E}';
    pub const MIDDLE: char = '\u{E50A}';
    pub const RIGHT_SIDE: char = '\u{E510}';
    pub const ROWS: char = '\u{E5A2}';
    pub const PLAY: char = '\u{E3D0}';
    pub const MINUS: char = '\u{E32A}';
    pub const SQUARE: char = '\u{E45E}';
    pub const STACKED: char = '\u{E1CC}';
    pub const PAD: char = '\u{E26E}';
    pub const ROCKET: char = '\u{E3FE}';
    pub const SCALES: char = '\u{E750}';
    pub const FOLDER: char = '\u{E256}';
    pub const OUT: char = '\u{E5DE}';
}

/// Fondo de los iconos que no son de ninguna categoría, y el de los favoritos.
pub const SLATE: Color32 = hex(0x47546B);
pub const AMBER: Color32 = hex(0xB98A2A);

/// Icono y color de cada categoría. Son los únicos colores de los módulos.
pub fn category_look(c: Category) -> (char, Color32) {
    match c {
        Category::Hud => ('\u{E6D6}', hex(0x3D74D1)),
        Category::Pvp => ('\u{E5BA}', hex(0xC94F5C)),
        Category::Visual => ('\u{E220}', hex(0x8361D2)),
        Category::Utility => ('\u{E5D4}', hex(0xC27C2B)),
        Category::Performance => ('\u{E2DE}', hex(0x2B966A)),
    }
}


/// Icono de cada módulo (Phosphor, relleno).
pub fn module_icon(id: &str) -> char {
    match id {
        "FPS" => '\u{E628}',
        "FPS mínimos" => '\u{E8B6}',
        "CPS" => '\u{E334}',
        "Ping" => '\u{E142}',
        "Teclas" => '\u{E2D8}',
        "Armadura" => '\u{E670}',
        "Rival" => '\u{E6FC}',
        "Combo" => '\u{E57A}',
        "Alcance" => '\u{E6B8}',
        "Precisión" => '\u{E47C}',
        "Tiempo de combate" => '\u{E5BA}',
        "Kills" => '\u{E916}',
        "Bloques" => '\u{E1DA}',
        "Efectos" => '\u{E79E}',
        "Coordenadas" => '\u{E316}',
        "Rumbo" => '\u{E1C8}',
        "Velocidad" => '\u{E5D2}',
        "Memoria" => '\u{E9C4}',
        "Reloj" => '\u{E19A}',
        "Hora del mundo" => '\u{E5B6}',
        "Tiempo de juego" => '\u{E26E}',
        "Cronómetro" => '\u{E492}',
        "Servidor" => '\u{E2A0}',
        "Crosshair" => '\u{E1D6}',
        "Vida de jugadores" => '\u{E2A8}',
        "Color de golpe" => '\u{E6C8}',
        "Marcador de golpe" => '\u{E09A}',
        "Sonidos de combate" => '\u{E44A}',
        "Hitbox" => '\u{E6CE}',
        "Aviso de vida baja" => '\u{EBE8}',
        "Aviso de armadura" => '\u{E412}',
        "Brillo total" => '\u{E2DC}',
        "Campo de visión" => '\u{E220}',
        "Lista de jugadores" => '\u{E68E}',
        "Física de capa" => '\u{E622}',
        "Física de objetos" => '\u{E390}',
        "Objeto en la mano" => '\u{E57C}',
        "Armas 3D" => '\u{E9FC}',
        "Nombre en F5" => '\u{E478}',
        "Brillo de encantamiento" => '\u{E6B6}',
        "Borde de bloque" => '\u{EC7C}',
        "Sin sacudida" => '\u{E4D8}',
        "Sin balanceo" => '\u{EA88}',
        "Sin mano" => '\u{E57E}',
        "Sin mareos" => '\u{E7BA}',
        "Primera persona limpia" => '\u{E954}',
        "Inicio estilo Java" => '\u{E2C2}',
        "Interfaz transparente" => '\u{E566}',
        "Zoom" => '\u{E310}',
        "Perspectiva libre" => '\u{E7A4}',
        "Sprint automático" => '\u{E730}',
        "Sigilo fijo" => '\u{E83E}',
        "Capturas" => '\u{E10E}',
        "Chat" => '\u{E17A}',
        "Sin ayudas" => '\u{E3E8}',
        "Sin muñeco" => '\u{E3A8}',
        "Optimizador" => '\u{E3FE}',
        "Sin límite de FPS" => '\u{E634}',
        "Distancia de visión" => '\u{E7AE}',
        "Sin nubes" => '\u{E1B6}',
        "Segundo plano" => '\u{E5DA}',
        _ => '\u{E464}',
    }
}

static STRONG: LazyLock<FontFamily> = LazyLock::new(|| FontFamily::Name("fuerte".into()));
static BRAND: LazyLock<FontFamily> = LazyLock::new(|| FontFamily::Name("marca".into()));
static GAME: LazyLock<FontFamily> = LazyLock::new(|| FontFamily::Name("juego".into()));
static FILLED: LazyLock<FontFamily> = LazyLock::new(|| FontFamily::Name("iconos".into()));
static LINES: LazyLock<FontFamily> = LazyLock::new(|| FontFamily::Name("trazos".into()));

pub fn plain(size: f32) -> FontId {
    FontId::proportional(size)
}
pub fn strong(size: f32) -> FontId {
    FontId::new(size, STRONG.clone())
}
/// La letra de Minecraft: solo para el HUD.
pub fn game(size: f32) -> FontId {
    FontId::new(size, GAME.clone())
}

/// Prepara las letras. `game` es la del juego (si se encuentra) y `system` una
/// del sistema para los símbolos que falten en los nombres de jugadores.
pub fn install_fonts(ctx: &Context, game: Option<Vec<u8>>, system: Option<Vec<u8>>) {
    const INTER: &[u8] = include_bytes!("../assets/letras/Inter.ttf");
    let inter = |weight: f32| {
        let coords = VariationCoords::new([(b"wght", weight), (b"opsz", 14.0)]);
        Arc::new(FontData::from_static(INTER).tweak(FontTweak { coords, ..Default::default() }))
    };
    let mut fonts = egui::FontDefinitions::empty();
    fonts.font_data.insert("normal".into(), inter(460.0));
    fonts.font_data.insert("fuerte".into(), inter(660.0));
    fonts.font_data.insert("marca".into(), inter(850.0));
    fonts.font_data.insert("iconos".into(), Arc::new(FontData::from_static(include_bytes!("../assets/letras/Phosphor-Fill.ttf"))));
    fonts.font_data.insert("trazos".into(), Arc::new(FontData::from_static(include_bytes!("../assets/letras/Phosphor-Bold.ttf"))));
    let mut rest = Vec::new();
    if let Some(bytes) = system {
        fonts.font_data.insert("sistema".into(), Arc::new(FontData::from_owned(bytes)));
        rest.push("sistema".to_string());
    }
    let has_game = game.is_some();
    if let Some(bytes) = game {
        fonts.font_data.insert("juego".into(), Arc::new(FontData::from_owned(bytes)));
    }
    let mut family = |family: FontFamily, first: &[&str]| {
        fonts.families.insert(family, first.iter().map(|s| s.to_string()).chain(rest.iter().cloned()).collect());
    };
    family(FontFamily::Proportional, &["normal"]);
    family(FontFamily::Monospace, &["normal"]);
    family(STRONG.clone(), &["fuerte"]);
    family(BRAND.clone(), &["marca"]);
    family(GAME.clone(), if has_game { &["juego", "fuerte"] } else { &["fuerte"] });
    family(FILLED.clone(), &["iconos"]);
    family(LINES.clone(), &["trazos"]);
    ctx.set_fonts(fonts);
    ctx.all_styles_mut(|s| {
        s.interaction.selectable_labels = false;
        s.animation_time = 0.12;
        s.spacing.item_spacing = Vec2::ZERO;
        s.spacing.scroll = egui::style::ScrollStyle { bar_width: 5.0, bar_inner_margin: 4.0, bar_outer_margin: 3.0, floating: true, floating_allocated_width: 0.0, foreground_color: false, ..egui::style::ScrollStyle::thin() };
        s.visuals = egui::Visuals::dark();
        s.visuals.extreme_bg_color = Color32::TRANSPARENT;
        s.visuals.selection.bg_fill = hex(0x2B5FA8);
        s.visuals.text_cursor.stroke = Stroke::new(1.5, WHITE);
        let w = &mut s.visuals.widgets;
        for w in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open, &mut w.noninteractive] {
            w.corner_radius = 3.0.into();
        }
        w.inactive.bg_fill = Color32::from_white_alpha(34);
        w.hovered.bg_fill = Color32::from_white_alpha(70);
        w.active.bg_fill = Color32::from_white_alpha(100);
    });
}

const ICONS: &str = include_str!("icons.txt");
const CELL: usize = 16;

fn ink(c: u8) -> Color32 {
    hex(match c {
        b'k' => 0x16181D,
        b'K' => 0x2B2F38,
        b'd' => 0x4A505C,
        b'g' => 0x7E8694,
        b'l' => 0xB4BCC8,
        b'w' => 0xFFFFFF,
        b'r' => 0xE5484D,
        b'R' => 0x9E1F2B,
        b'p' => 0xFF8A8F,
        b'b' => 0x61BFFF,
        b'B' => 0x2F6FE0,
        b't' => 0xB98850,
        b'u' => 0x8A5A31,
        b'U' => 0x4D2F14,
        b's' => 0xF2C79B,
        b'S' => 0xC98E5F,
        _ => return Color32::TRANSPARENT,
    })
}

/// Dibujos de repuesto del HUD: nombre y sus 16 filas.
fn icon_grids() -> Vec<(&'static str, Vec<&'static [u8]>)> {
    let mut out: Vec<(&str, Vec<&[u8]>)> = Vec::new();
    for line in ICONS.lines() {
        if let Some(name) = line.strip_prefix("# ") {
            out.push((name.trim(), Vec::with_capacity(CELL)));
        } else if let Some((_, rows)) = out.last_mut()
            && !line.is_empty()
        {
            rows.push(line.as_bytes());
        }
    }
    out
}

/// Imagen PNG a píxeles RGBA. Admite paletas y escala de grises.
/// Tamaños a los que se guarda el logo pequeño: reducido de golpe por la tarjeta
/// gráfica sale lleno de dientes.
const BADGES: [usize; 16] = [12, 14, 16, 18, 20, 22, 24, 28, 32, 36, 40, 48, 56, 64, 96, 128];

/// Reduce una imagen cuadrada haciendo la media de lo que cae en cada píxel.
fn shrink(image: &ColorImage, side: usize) -> ColorImage {
    let [w, _] = image.resolution();
    if side >= w {
        return image.clone();
    }
    let step = w as f32 / side as f32;
    let mut out = ColorImage::filled([side, side], Color32::TRANSPARENT);
    for y in 0..side {
        for x in 0..side {
            let (x0, x1, y0, y1) = (x as f32 * step, (x + 1) as f32 * step, y as f32 * step, (y + 1) as f32 * step);
            let mut sum = [0.0f32; 4];
            for v in y0 as usize..(y1.ceil() as usize).min(w) {
                for u in x0 as usize..(x1.ceil() as usize).min(w) {
                    let part = ((u + 1) as f32).min(x1) - (u as f32).max(x0);
                    let part = part * (((v + 1) as f32).min(y1) - (v as f32).max(y0));
                    for (s, c) in sum.iter_mut().zip(image[(u, v)].to_array()) {
                        *s += part * f32::from(c);
                    }
                }
            }
            let [r, g, b, a] = sum.map(|s| (s / step / step).round() as u8);
            out[(x, y)] = Color32::from_rgba_premultiplied(r, g, b, a);
        }
    }
    out
}

pub fn decode_png(bytes: &[u8]) -> Option<ColorImage> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    let size = [info.width as usize, info.height as usize];
    let rgba: Vec<u8> = match info.color_type {
        png::ColorType::Rgba => buf[..info.buffer_size()].to_vec(),
        png::ColorType::GrayscaleAlpha => buf[..info.buffer_size()].chunks(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
        _ => return None,
    };
    Some(ColorImage::from_rgba_unmultiplied(size, &rgba))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Look {
    /// Lo principal de la pantalla.
    Main,
    Soft,
    /// Encendido, en verde, o apagado, en rojo.
    Yes,
    No,
    /// Solo se ve al pasar por encima.
    Ghost,
    On,
    Danger,
}

/// Lo que comparte toda la interfaz.
pub struct Kit {
    art: TextureHandle,
    index: HashMap<&'static str, usize>,
    logo: Option<TextureHandle>,
    /// El logo pequeño ya reducido a cada tamaño, con su lado en píxeles.
    badge: Vec<(f32, TextureHandle)>,
    /// Texturas del juego con los paquetes del usuario: objetos
    /// (`diamante_casco`…) y el cuadro de la barra (`cuadro`).
    pub items: HashMap<String, TextureHandle>,
    pub accent: Color32,
    pub animations: bool,
    /// Los iconos van sobre el color de su categoría.
    pub tiles: bool,
    /// Tu nombre, para enseñar cómo queda.
    pub name: String,
    /// Se está esperando a que el usuario pulse una tecla para asignarla.
    pub capturing: bool,
    /// Tecla recién pulsada mientras se espera.
    pub captured: Option<Key>,
    /// Las que ya usa Minecraft: se avisa si se elige una de ellas.
    pub game_keys: GameKeys,
    /// Se está escribiendo en un campo: las teclas son letras.
    pub writing: bool,
    /// Paisajes para ver cómo queda algo dentro del juego.
    pub scenes: Vec<Scene>,
    /// El que está puesto. 0 es el juego en vivo, si se puede.
    pub scene: usize,
    /// Tamaño del juego en vivo, en puntos. `None` fuera de una partida.
    pub live: Option<Vec2>,
    /// Nadie mira la ventana: nada se mueve ni gasta.
    pub still: bool,
    /// Quien dibuja sabe invertir colores, como la mira del juego.
    pub can_invert: bool,
    /// Lo que hay en el portapapeles (depende de dónde se use la interfaz).
    pub clipboard: fn() -> Option<String>,
    /// Texto que se enseña junto a lo que hay bajo el ratón.
    tip: Option<(Rect, String)>,
    tip_since: (Rect, f64),
    /// Cuándo toca el siguiente fotograma de lo que se mueve solo.
    beat: Instant,
}

impl Kit {
    pub fn new(ctx: &Context) -> Kit {
        let grids = icon_grids();
        let mut image = ColorImage::filled([grids.len() * CELL, CELL], Color32::TRANSPARENT);
        let mut index = HashMap::new();
        for (i, (name, grid)) in grids.iter().enumerate() {
            index.insert(*name, i);
            for (y, row) in grid.iter().enumerate() {
                for (x, c) in row.iter().enumerate() {
                    image[(i * CELL + x, y)] = ink(*c);
                }
            }
        }
        let logo = decode_png(include_bytes!("../assets/logo.png")).map(|i| ctx.load_texture("lex-logo", i, TextureOptions::LINEAR));
        Kit {
            art: ctx.load_texture("lex-dibujos", image, TextureOptions::NEAREST),
            index,
            logo,
            badge: decode_png(include_bytes!("../assets/logo.png"))
                .map(|i| BADGES.map(|side| (side as f32, ctx.load_texture("lex-logo-chico", shrink(&i, side), TextureOptions::LINEAR))).into())
                .unwrap_or_default(),
            items: HashMap::new(),
            accent: hex(0x61BFFF),
            animations: true,
            tiles: false,
            name: "Steve".into(),
            capturing: false,
            captured: None,
            game_keys: GameKeys::default(),
            writing: false,
            scenes: Vec::new(),
            scene: 0,
            live: None,
            still: false,
            can_invert: true,
            clipboard: || None,
            tip: None,
            tip_since: (Rect::NOTHING, 0.0),
            beat: Instant::now(),
        }
    }

    /// Hay algo que se mueve solo: pide el siguiente fotograma. Como mucho sesenta
    /// por segundo, y la mitad mientras se usa otra ventana.
    pub fn flow(&mut self, ctx: &Context) {
        if self.still {
            return;
        }
        let step = Duration::from_micros(if ctx.input(|i| i.raw.focused) { 16_600 } else { 33_300 });
        let now = Instant::now();
        if self.beat <= now {
            self.beat = if now - self.beat < step { self.beat + step } else { now + step };
        }
        ctx.request_repaint_after(self.beat - now);
    }

    /// Los paisajes que se pueden elegir ahora: el juego en vivo y los guardados.
    pub fn views(&self) -> Vec<(&'static str, Scene)> {
        let live = self.live.map(|size| ("Tu partida", Scene { name: "Tu partida", texture: LIVE, size }));
        live.into_iter().chain(self.scenes.iter().map(|s| (s.name, *s))).collect()
    }

    /// Un paisaje del juego a tamaño real: se ve el trozo que hay alrededor de
    /// `focus` (0–1), así lo de encima sale igual que en la partida.
    pub fn backdrop(&self, p: &Painter, r: Rect, focus: Vec2) {
        let views = self.views();
        let Some((_, scene)) = views.get(self.scene.min(views.len().saturating_sub(1))) else {
            let [sky, haze, grass, ground] = [0x4F7FB5, 0x9CC0DD, 0x6E9A4A, 0x3E5E2C].map(hex);
            let line = r.top() + r.height() * 0.6;
            gradient(p, Rect::from_min_max(r.min, pos2(r.right(), line)), [sky, sky, haze, haze]);
            gradient(p, Rect::from_min_max(pos2(r.left(), line), r.max), [grass, grass, ground, ground]);
            return;
        };
        // Más grande que el paisaje: se amplía lo justo para llenarlo.
        let zoom = (r.width() / scene.size.x).max(r.height() / scene.size.y).max(1.0);
        let part = r.size() / (scene.size * zoom);
        let min = (focus - part / 2.0).clamp(Vec2::ZERO, Vec2::splat(1.0) - part);
        quad(p, scene.texture, r, Rect::from_min_size(min.to_pos2(), part), Color32::WHITE);
    }

    /// Duración de una animación, o nada si están apagadas.
    pub fn time(&self, seconds: f32) -> f32 {
        if self.animations { seconds } else { 0.0 }
    }

    /// De 0 a 1 según `on`, con suavidad.
    pub fn ease(&self, ui: &Ui, id: Id, on: bool, seconds: f32) -> f32 {
        smooth(ui.ctx().animate_bool_with_time(id, on, self.time(seconds)))
    }

    pub fn hover(&self, ui: &Ui, id: Id, on: bool) -> f32 {
        self.ease(ui, id.with("encima"), on, 0.1)
    }

    /// Dibujo de repuesto, píxel a píxel.
    pub fn art(&self, p: &Painter, r: Rect, name: &str, tint: Color32) {
        let Some(&i) = self.index.get(name) else { return };
        let w = 1.0 / self.index.len() as f32;
        quad(p, self.art.id(), r, Rect::from_min_size(pos2(i as f32 * w, 0.0), vec2(w, 1.0)), tint);
    }

    pub fn logo(&self, p: &Painter, r: Rect) {
        if let Some(l) = &self.logo {
            quad(p, l.id(), r, FULL, Color32::WHITE);
        }
    }

    /// El logo para sitios pequeños, ya reducido a su tamaño para que quede nítido.
    pub fn badge(&self, p: &Painter, r: Rect, alpha: f32) {
        let ppp = p.pixels_per_point();
        let side = r.width() * ppp;
        let far = |b: &(f32, TextureHandle)| (b.0 - side).abs();
        if let Some((_, l)) = self.badge.iter().min_by(|a, b| far(a).total_cmp(&far(b))) {
            let min = (r.min.to_vec2() * ppp).round() / ppp;
            quad(p, l.id(), Rect::from_min_size(min.to_pos2(), r.size()), FULL, Color32::WHITE.gamma_multiply(alpha));
        }
    }

    /// El icono de un módulo o una categoría: blanco si está puesto (`on` = 1) y
    /// gris si no. Con `tiles`, sobre el color de su categoría.
    pub fn emblem(&self, p: &Painter, r: Rect, sign: char, tone: Color32, on: f32, hot: f32) {
        let lit = on.max(0.4 * hot);
        if self.tiles {
            p.rect_filled(r, (r.height() * 0.29).round(), mix(CARD, tone, 0.5 + 0.5 * lit));
            icon(p, r.center(), r.height() * 0.55, sign, WHITE.gamma_multiply(0.7 + 0.3 * lit));
        } else {
            icon(p, r.center(), r.height() * 0.74, sign, mix(GRAY, WHITE, lit));
        }
    }

    /// Ayuda que aparece si el ratón se queda quieto sobre algo.
    pub fn tip(&mut self, over: Rect, text: impl Into<String>) {
        let text = text.into();
        if !text.is_empty() {
            self.tip = Some((over, text));
        }
    }

    /// Dibuja la ayuda pendiente. Va al final de cada fotograma.
    pub fn show_tip(&mut self, ctx: &Context) {
        let now = ctx.input(|i| i.time);
        let Some((over, text)) = self.tip.take() else {
            self.tip_since = (Rect::NOTHING, now);
            return;
        };
        if self.tip_since.0 != over {
            self.tip_since = (over, now);
        }
        let alpha = ((now - self.tip_since.1 - 0.35) / 0.12).clamp(0.0, 1.0) as f32;
        if alpha <= 0.0 {
            return;
        }
        let p = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::unique("lex-ayuda")));
        let g = p.layout(text, plain(SMALL), WHITE, 260.0);
        let size = g.size() + vec2(20.0, 14.0);
        let screen = ctx.content_rect().shrink(6.0);
        let mut at = pos2(over.center().x - size.x / 2.0, over.bottom() + 8.0);
        if at.y + size.y > screen.bottom() {
            at.y = over.top() - size.y - 8.0;
        }
        let r = Rect::from_min_size(at.clamp(screen.min, (screen.max - size).max(screen.min)).round(), size);
        p.add(shadow(12, 0.4 * alpha).as_shape(r, 8.0));
        p.rect(r, 8.0, hex(0x2A3240).gamma_multiply(alpha), Stroke::new(1.0, HAIR.gamma_multiply(alpha)), StrokeKind::Inside);
        p.galley(r.min + vec2(10.0, 7.0), g, WHITE.gamma_multiply(alpha));
    }

    /// Botón con texto, icono o ambos.
    pub fn button(&mut self, ui: &mut Ui, r: Rect, id: impl egui::AsIdSalt, sign: Option<char>, label: &str, look: Look) -> Response {
        let id = ui.scope_id().with(id);
        let response = ui.interact(r, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let hot = self.hover(ui, id, response.hovered());
        let white = |a: f32| Color32::from_white_alpha(a as u8);
        let (fill, ink) = match look {
            Look::Main => (mix(deep(self.accent), Color32::WHITE, 0.12 * hot), Color32::WHITE),
            Look::Yes => (tint(GREEN, 0.20 + 0.10 * hot), mix(GREEN, WHITE, 0.18)),
            Look::No => (tint(RED, 0.13 + 0.10 * hot), mix(RED, WHITE, 0.10 + 0.15 * hot)),
            Look::Soft => (white(15.0 + 15.0 * hot), mix(DIM, WHITE, 0.5 + hot * 0.5)),
            Look::Ghost => (white(18.0 * hot), mix(DIM, WHITE, hot)),
            Look::On => (tint(GREEN, 0.17 + 0.09 * hot), GREEN),
            Look::Danger => (tint(RED, 0.17 + 0.13 * hot), RED),
        };
        let face = if response.is_pointer_button_down_on() { r.shrink(1.0) } else { r };
        let p = ui.painter();
        p.rect_filled(face, round(r.height()), fill);
        let size = (r.height() * 0.46).clamp(13.0, 18.0);
        let galley = (!label.is_empty()).then(|| p.layout_no_wrap(label.into(), strong(TEXT.min(r.height() * 0.42)), ink));
        let words = galley.as_ref().map_or(0.0, |g| g.size().x);
        let gap = if sign.is_some() && galley.is_some() { 7.0 } else { 0.0 };
        let icon = if sign.is_some() { size } else { 0.0 };
        let mut x = face.center().x - (words + gap + icon) / 2.0;
        if let Some(s) = sign {
            mark(p, pos2(x + size / 2.0, face.center().y), size, s, ink);
            x += size + gap;
        }
        if let Some(g) = galley {
            p.galley(pos2(x, face.center().y - g.size().y / 2.0).round(), g, ink);
        }
        response
    }

    /// Interruptor.
    pub fn switch(&mut self, ui: &mut Ui, right: Pos2, id: impl egui::AsIdSalt, on: &mut bool) -> Response {
        self.flip(ui, right, id, on, mix(GREEN, Color32::BLACK, 0.12), FIELD)
    }

    /// El que enciende y apaga un módulo: verde o rojo.
    pub fn power(&mut self, ui: &mut Ui, right: Pos2, id: impl egui::AsIdSalt, on: &mut bool) -> Response {
        self.flip(ui, right, id, on, mix(GREEN, Color32::BLACK, 0.12), mix(RED, Color32::BLACK, 0.42))
    }

    fn flip(&mut self, ui: &mut Ui, right: Pos2, id: impl egui::AsIdSalt, on: &mut bool, lit: Color32, dark: Color32) -> Response {
        let id = ui.scope_id().with(id);
        let r = Rect::from_min_size(pos2(right.x - 38.0, right.y - 11.0), vec2(38.0, 22.0));
        let mut response = ui.interact(r.expand(4.0), id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        if response.clicked() {
            *on = !*on;
            response.mark_changed();
        }
        let t = self.ease(ui, id, *on, 0.13);
        let hot = self.hover(ui, id, response.hovered());
        let p = ui.painter();
        p.rect_filled(r, 11.0, mix(mix(dark, WHITE, 0.10 * hot), mix(lit, WHITE, 0.15 * hot), t));
        let center = pos2(r.left() + 11.0 + 16.0 * t, r.center().y);
        p.circle_filled(center + vec2(0.0, 1.0), 8.5, Color32::from_black_alpha(50));
        p.circle_filled(center, 8.0, mix(hex(0xC5CEDC), Color32::WHITE, t));
        response
    }

    /// Barra deslizante. Se puede arrastrar o usar las flechas con el ratón encima.
    #[allow(clippy::too_many_arguments)]
    pub fn slider(&mut self, ui: &mut Ui, r: Rect, id: impl egui::AsIdSalt, value: &mut f32, min: f32, max: f32, step: f32) -> Response {
        let id = ui.scope_id().with(id);
        let mut response = ui.interact(r, id, Sense::click_and_drag()).on_hover_cursor(CursorIcon::PointingHand);
        let snap = |v: f32| ((v / step).round() * step).clamp(min, max);
        let (from, span) = (r.left() + 7.0, r.width() - 14.0);
        let old = *value;
        if (response.dragged() || response.clicked())
            && let Some(at) = response.interact_pointer_pos()
        {
            *value = snap(min + (max - min) * ((at.x - from) / span).clamp(0.0, 1.0));
        }
        if response.hovered() {
            let keys = ui.input(|i| i.num_presses(egui::Key::ArrowRight) as f32 - i.num_presses(egui::Key::ArrowLeft) as f32);
            if keys != 0.0 {
                *value = snap(*value + keys * step);
            }
        }
        if *value != old {
            response.mark_changed();
        }
        let hot = self.hover(ui, id, response.hovered() || response.dragged());
        let t = ((*value - min) / (max - min)).clamp(0.0, 1.0);
        let t = ui.ctx().animate_value_with_time(id.with("lugar"), t, self.time(0.06));
        let p = ui.painter();
        let y = r.center().y;
        let x = from + span * t;
        p.rect_filled(Rect::from_min_max(pos2(r.left(), y - 2.0), pos2(r.right(), y + 2.0)), 2.0, FIELD);
        p.rect_filled(Rect::from_min_max(pos2(r.left(), y - 2.0), pos2(x, y + 2.0)), 2.0, LIGHT);
        if hot > 0.0 {
            p.circle_filled(pos2(x, y), 7.0 + 5.0 * hot, tint(LIGHT, 0.20 * hot));
        }
        p.circle_filled(pos2(x, y), 7.0, Color32::WHITE);
        response
    }

    /// Lista desplegable.
    pub fn choice(&mut self, ui: &mut Ui, r: Rect, id: impl egui::AsIdSalt, value: &mut usize, options: &[&str]) -> bool {
        let id = ui.scope_id().with(id);
        let response = ui.interact(r, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let mut open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
        if response.clicked() {
            open = !open;
        }
        let hot = self.hover(ui, id, response.hovered() || open);
        let p = ui.painter();
        p.rect(r, 8.0, Color32::from_white_alpha((14.0 + 12.0 * hot) as u8), Stroke::new(1.0, if open { self.accent } else { Color32::TRANSPARENT }), StrokeKind::Inside);
        let clip = p.with_clip_rect(Rect::from_min_max(r.min, pos2(r.right() - 24.0, r.bottom())));
        clip.text(pos2(r.left() + 11.0, r.center().y), Align2::LEFT_CENTER, options.get(*value).unwrap_or(&""), plain(TEXT), WHITE);
        mark(p, pos2(r.right() - 15.0, r.center().y), 12.0, sign::DOWN, DIM);
        let mut changed = false;
        if open {
            let row = 32.0;
            let size = vec2(r.width().max(150.0), options.len() as f32 * row + 8.0);
            let accent = self.accent;
            let stays = float(ui, id.with("lista"), r, size, |ui, at| {
                for (i, name) in options.iter().enumerate() {
                    let b = Rect::from_min_size(at.min + vec2(4.0, 4.0 + i as f32 * row), vec2(at.width() - 8.0, row));
                    let response = ui.interact(b, id.with(i), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                    let p = ui.painter();
                    if response.hovered() {
                        p.rect_filled(b, 7.0, Color32::from_white_alpha(18));
                    }
                    p.text(pos2(b.left() + 10.0, b.center().y), Align2::LEFT_CENTER, name, if i == *value { strong(TEXT) } else { plain(TEXT) }, if i == *value { accent } else { WHITE });
                    if i == *value {
                        mark(p, pos2(b.right() - 14.0, b.center().y), 13.0, sign::CHECK, accent);
                    }
                    if response.clicked() {
                        changed = *value != i;
                        *value = i;
                        open = false;
                    }
                }
            });
            open &= stays;
        }
        ui.data_mut(|d| d.insert_temp(id, open));
        changed
    }

    /// Campo de texto de una línea.
    pub fn field(&mut self, ui: &mut Ui, r: Rect, id: &str, text: &mut String, hint: &str, icon: Option<char>) -> Response {
        let p = ui.painter();
        p.rect_filled(r, 9.0, Color32::from_white_alpha(13));
        let mut x = r.left() + 12.0;
        if let Some(s) = icon {
            mark(p, pos2(x + 7.0, r.center().y), 14.0, s, FAINT);
            x += 24.0;
        }
        let area = Rect::from_min_max(pos2(x, r.top()), pos2(r.right() - 10.0, r.bottom()));
        let edit = egui::TextEdit::singleline(text)
            .id(ui.scope_id().with(id))
            .font(plain(TEXT))
            .text_color(WHITE)
            .hint_text(egui::RichText::new(hint).color(FAINT).size(TEXT))
            .frame(egui::Frame::NONE)
            .margin(egui::Margin::ZERO)
            .char_limit(400)
            .align(egui::Align2::LEFT_CENTER);
        let response = ui.put(area, edit);
        if response.has_focus() {
            ui.painter().rect_stroke(r, 9.0, Stroke::new(1.0, self.accent), StrokeKind::Inside);
        }
        response
    }

    /// Botón que espera una tecla. `waiting` dice si es este el que espera.
    /// Se dibuja pegado a la derecha y tan ancho como su texto.
    pub fn key(&mut self, ui: &mut Ui, right: Pos2, id: impl egui::AsIdSalt, value: &mut Key, waiting: &mut bool) -> bool {
        let label = if *waiting { "Pulsa una tecla".to_string() } else { value.label() };
        // En rojo si el juego ya la usa, como en los controles de Java.
        let taken = if *waiting { None } else { self.game_keys.uses(*value) };
        let g = ui.painter().layout_no_wrap(label, strong(TEXT), if *waiting { self.accent } else if taken.is_some() { RED } else { WHITE });
        let size = vec2((g.size().x + 22.0).max(46.0), 28.0);
        let r = Rect::from_min_size(pos2(right.x - size.x, right.y - size.y / 2.0).round(), size);
        let id = ui.scope_id().with(id);
        let response = ui.interact(r, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let hot = self.hover(ui, id, response.hovered());
        let p = ui.painter();
        // Como la tecla de un teclado: con su canto debajo.
        p.rect_filled(r.translate(vec2(0.0, 2.0)), 7.0, Color32::from_black_alpha(90));
        p.rect(r, 7.0, mix(FIELD, WHITE, 0.10 * hot), Stroke::new(1.0, if *waiting { self.accent } else if taken.is_some() { RED.gamma_multiply(0.55) } else { HAIR }), StrokeKind::Inside);
        p.galley((r.center() - g.size() / 2.0).round(), g, WHITE);
        if response.hovered() && !*waiting {
            match taken {
                Some(what) => self.tip(r, format!("Minecraft ya la usa para {what}. Clic para cambiarla")),
                None => self.tip(r, "Clic para cambiarla. Esc la deja sin asignar"),
            }
        }
        if *waiting {
            self.capturing = true;
            if let Some(k) = self.captured.take() {
                *value = if k.code == 27 { Key::NONE } else { k };
                *waiting = false;
                return true;
            }
        } else if response.clicked() {
            *waiting = true;
            self.captured = None;
        }
        false
    }
}

/// Un paisaje de Minecraft y lo que mide, en puntos.
#[derive(Clone, Copy, Debug)]
pub struct Scene {
    pub name: &'static str,
    pub texture: TextureId,
    pub size: Vec2,
}

/// Textura especial: lo que se dibuja con ella invierte lo que hay debajo.
pub const INVERT: TextureId = TextureId::User(0);
/// Textura especial: lo que está dibujando el juego en este momento.
pub const LIVE: TextureId = TextureId::User(1);

/// «LEX CLIENT», en mayúsculas y con aire entre letras. Devuelve su ancho.
pub fn brand(p: &Painter, at: Pos2, size: f32, first: Color32, second: Color32) -> f32 {
    let mut job = egui::text::LayoutJob::default();
    for (word, color) in [("LEX ", first), ("CLIENT", second)] {
        let format = egui::TextFormat { font_id: FontId::new(size, BRAND.clone()), extra_letter_spacing: size * 0.075, color, ..Default::default() };
        job.append(word, 0.0, format);
    }
    let g = p.layout_job(job);
    let w = g.size().x;
    p.galley(pos2(at.x, at.y - g.size().y / 2.0).round(), g, first);
    w
}

pub const FULL: Rect = Rect { min: Pos2::ZERO, max: pos2(1.0, 1.0) };

/// Redondeo de un control según su alto.
fn round(height: f32) -> f32 {
    (height * 0.27).clamp(6.0, 10.0)
}

pub fn shadow(blur: u8, alpha: f32) -> Shadow {
    Shadow { offset: [0, (blur / 3) as i8], blur, spread: 0, color: Color32::from_black_alpha((255.0 * alpha) as u8) }
}

/// Ventanita junto a `anchor`, por encima de todo. Devuelve si sigue abierta:
/// se cierra al pulsar fuera.
pub fn float(ui: &Ui, id: Id, anchor: Rect, size: Vec2, draw: impl FnOnce(&mut Ui, Rect)) -> bool {
    let screen = ui.ctx().content_rect().shrink(8.0);
    let mut at = pos2(anchor.right() - size.x, anchor.bottom() + 6.0);
    if at.y + size.y > screen.bottom() && anchor.top() - size.y - 6.0 > screen.top() {
        at.y = anchor.top() - size.y - 6.0;
    }
    let r = Rect::from_min_size(at.clamp(screen.min, (screen.max - size).max(screen.min)).round(), size);
    // El mismo clic que lo abre no debe cerrarlo.
    let frame = ui.ctx().cumulative_frame_nr();
    let seen: Option<u64> = ui.ctx().data_mut(|d| {
        let seen = d.get_temp(id);
        d.insert_temp(id, frame);
        seen
    });
    let fresh = seen.is_none_or(|s| s + 1 < frame);
    egui::Area::new(id).order(Order::Foreground).fixed_pos(r.min).constrain(false).show(ui.ctx(), |ui| {
        ui.allocate_exact_size(size, Sense::click_and_drag());
        ui.painter().add(shadow(24, 0.5).as_shape(r, 11.0));
        ui.painter().rect(r, 11.0, FLOAT, Stroke::new(1.0, HAIR), StrokeKind::Inside);
        draw(ui, r);
    });
    fresh || !ui.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|at| !r.contains(at) && !anchor.contains(at)))
}

/// Un recuadro en píxeles enteros de la pantalla: sus bordes salen nítidos.
pub fn snap(ui: &Ui, r: Rect) -> Rect {
    let k = ui.ctx().pixels_per_point();
    let at = |v: f32| (v * k).round() / k;
    Rect::from_min_max(pos2(at(r.left()), at(r.top())), pos2(at(r.right()), at(r.bottom())))
}
/// Grosor de una línea, sin medios píxeles.
pub fn line(ui: &Ui, wide: f32) -> f32 {
    let k = ui.ctx().pixels_per_point();
    (wide * k).round().max(1.0) / k
}

/// Rectángulo con textura.
pub fn quad(p: &Painter, texture: TextureId, r: Rect, uv: Rect, tint: Color32) {
    let mut m = Mesh::with_texture(texture);
    m.add_rect_with_uv(r, uv, tint);
    p.add(Shape::mesh(m));
}

/// Colores en las esquinas: arriba izquierda, arriba derecha, abajo derecha, abajo izquierda.
pub fn gradient(p: &Painter, r: Rect, c: [Color32; 4]) {
    let mut m = Mesh::default();
    for (at, c) in [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()].into_iter().zip(c) {
        m.colored_vertex(at, c);
    }
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    p.add(Shape::mesh(m));
}

/// Redondea las esquinas de algo ya pintado, tapándolas con el color de detrás.
pub fn soften(p: &Painter, r: Rect, round: f32, back: Color32) {
    let steps = 8;
    let mut m = Mesh::default();
    for (corner, turn) in [(r.left_top(), 180.0f32), (r.right_top(), 270.0), (r.right_bottom(), 0.0), (r.left_bottom(), 90.0)] {
        let center = corner + vec2(if corner.x == r.left() { round } else { -round }, if corner.y == r.top() { round } else { -round });
        let first = m.vertices.len() as u32;
        m.colored_vertex(corner, back);
        for i in 0..=steps {
            // Dos arcos: opaco por fuera y transparente un píxel más adentro.
            let out = Vec2::angled((turn + 90.0 * i as f32 / steps as f32).to_radians());
            m.colored_vertex(center + out * (round + 0.5), back);
            m.colored_vertex(center + out * (round - 0.5), Color32::TRANSPARENT);
        }
        for i in 0..steps as u32 {
            let a = first + 1 + i * 2;
            m.add_triangle(first, a, a + 2);
            m.add_triangle(a, a + 1, a + 2);
            m.add_triangle(a + 1, a + 2, a + 3);
        }
    }
    p.add(Shape::mesh(m));
}

/// Rectángulos de color sin suavizar: para dibujos hechos con píxeles.
pub fn blocks(p: &Painter, all: impl IntoIterator<Item = (Rect, Color32)>) {
    let mut m = Mesh::default();
    for (r, c) in all {
        m.add_colored_rect(r, c);
    }
    p.add(Shape::mesh(m));
}

fn glyph(p: &Painter, center: Pos2, size: f32, c: char, family: &FontFamily, color: Color32) {
    let g = p.layout_no_wrap(c.into(), FontId::new(size, family.clone()), color);
    p.galley(center - g.size() / 2.0, g, color);
}

/// Icono relleno (los de los módulos).
pub fn icon(p: &Painter, center: Pos2, size: f32, c: char, color: Color32) {
    glyph(p, center, size, c, &FILLED, color);
}

/// Icono de trazo (los de los botones).
pub fn mark(p: &Painter, center: Pos2, size: f32, c: char, color: Color32) {
    glyph(p, center, size, c, &LINES, color);
}

pub fn text(p: &Painter, at: Pos2, align: Align2, s: &str, font: FontId, color: Color32) -> Rect {
    p.text(at, align, s, font, color)
}

/// Texto que ocupa varias líneas si hace falta. Devuelve su alto.
pub fn paragraph(p: &Painter, at: Pos2, width: f32, s: &str, size: f32, color: Color32) -> f32 {
    let g = p.layout(s.into(), plain(size), color, width);
    let h = g.size().y;
    p.galley(at, g, color);
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spare_drawings_are_complete() {
        let grids = icon_grids();
        assert_eq!(grids.iter().map(|g| g.0).collect::<Vec<_>>(), ["Rival", "@casco", "@peto", "@pantalon", "@botas"]);
        for (name, rows) in grids {
            assert_eq!(rows.len(), CELL, "{name}");
            assert!(rows.iter().all(|r| r.len() == CELL && r.iter().all(|c| *c == b'.' || ink(*c) != Color32::TRANSPARENT)), "{name}: color desconocido");
        }
    }

    #[test]
    fn every_module_has_its_own_icon() {
        let mut seen = HashMap::new();
        for m in lex_core::catalog::all() {
            let c = module_icon(m.id);
            assert_ne!(c, sign::GRID, "{} no tiene icono", m.id);
            if let Some(other) = seen.insert(c, m.id) {
                panic!("{} y {other} tienen el mismo icono", m.id);
            }
        }
    }

    #[test]
    fn the_logo_loads() {
        assert_eq!(decode_png(include_bytes!("../assets/logo.png")).unwrap().resolution(), [128, 128]);
        let small = decode_png(include_bytes!("../assets/logo.png")).unwrap();
        // Al reducirlo no gana ni pierde luz.
        let light = |i: &ColorImage| i.pixels().iter().map(|c| f32::from(c.a())).sum::<f32>() / i.pixels().len() as f32;
        for side in BADGES {
            let i = shrink(&small, side);
            assert_eq!(i.resolution(), [side, side]);
            assert!((light(&i) - light(&small)).abs() < 1.5, "{side}: {} {}", light(&i), light(&small));
        }
    }

    #[test]
    fn main_buttons_keep_white_letters_readable() {
        for c in [0x61BFFF, 0xFFD84A, 0x4FD675, 0xFFFFFF, 0x2B5FA8, 0xFF5D6C] {
            let contrast = 1.05 / (light(deep(hex(c))) + 0.05);
            assert!(contrast > 3.3, "{c:06X}: {contrast:.1}");
        }
    }

    #[test]
    fn white_icons_stand_out_on_every_category() {
        for tone in Category::ALL.map(|c| category_look(c).1).into_iter().chain([SLATE, AMBER]) {
            let contrast = 1.05 / (light(tone) + 0.05);
            assert!(contrast > 3.0, "{tone:?}: {contrast:.1}");
        }
    }

    #[test]
    fn letters_can_be_read_on_any_colour() {
        assert_eq!(ink_on(hex(0x61BFFF)), hex(0x0B1018));
        assert_eq!(ink_on(hex(0x2B5FA8)), WHITE);
    }
}
