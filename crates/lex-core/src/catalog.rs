//! Todos los módulos de LeX, con sus ajustes y valores de fábrica.
//!
//! Los `id` y los nombres de los ajustes son los del `client.json` de siempre:
//! cambiarlos haría perder la configuración a quien ya usa el cliente.

use crate::module::{Category::*, *};
use crate::value::{Color, Key};
use serde_json::Map;

const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color::rgba(r, g, b, a)
}

pub const ACCENT: Color = Color::rgb(0x61, 0xBF, 0xFF);

/// Formas de escribir un dato con su nombre.
pub const FORMATS: &[&str] = &["144 FPS", "FPS 144", "[144 FPS]", "Solo el valor"];
pub const COLOR_MODES: &[&str] = &["Fijo", "RGB", "RGB en ola", "Degradado"];
/// Cómo se enseña lo que le queda a cada pieza de armadura.
pub const WEAR: &[&str] = &["Porcentaje", "Puntos", "Barra", "Nada"];
pub const BESIDE: &[&str] = &["Debajo", "Encima", "A la derecha", "A la izquierda"];
pub const FRAMES: &[&str] = &["Sin marco", "Como la barra", "Oscuro"];
/// Dónde empiezan las piezas de armadura, respecto a la barra de objetos.
pub const SIDES: &[&str] = &["A los dos lados", "A la izquierda", "A la derecha"];
pub const HEARTS: &[&str] = &["Corazones", "Corazón y número"];
pub const LETTERS: &[&str] = &["Moderna", "Minecraft"];
pub const HIT_SOUNDS: &[&str] = &["Ninguno", "Campana", "Pop", "Cristal", "Moneda", "Clic", "Golpe seco", "Láser", "Doble campana", "Triunfo", "Flecha", "Espadazo", "Madera", "Tambor", "Burbuja", "Crítico"];

/// Aspecto común de cada elemento del HUD. Lo habitual a la vista y el resto
/// plegado.
fn style() -> Vec<Setting> {
    let mut all = vec![
        slider("Escala", 1.0, 0.5, 3.0, 0.05, "×").label("Tamaño"),
        toggle("Fondo", true),
        color("Color de fondo", rgba(8, 13, 23, 158)).needs("Fondo"),
        choice("Modo de color", 0, COLOR_MODES).label("Color").help("Un color fijo, o que cambie solo"),
        color("Acento", ACCENT).label("Color principal").needs("Modo de color=Fijo|Degradado"),
        color("Segundo color", rgba(158, 115, 255, 255)).needs("Modo de color=Degradado"),
        slider("Velocidad RGB", 1.0, 0.1, 4.0, 0.1, "×").label("Velocidad").needs("Modo de color"),
        toggle("Todo de color", false).help("El color va en todo el texto, no solo en el dato").extra(),
        color("Color de texto", rgba(242, 247, 255, 255)).needs("!Todo de color").extra(),
        slider("Redondeo", 6.0, 0.0, 20.0, 1.0, "px").needs("Fondo").extra(),
        toggle("Sombra", true).help("Sombra detrás de las letras").extra(),
        toggle("Borde", false).extra(),
        toggle("Borde RGB", false).needs("Borde").extra(),
    ];
    for s in &mut all {
        s.style = true;
    }
    all
}

/// Un módulo a medio hacer y los ajustes de aspecto que no le sirven.
struct Builder(Module, &'static [&'static str]);

fn module(id: &'static str, category: Category, help: &'static str) -> Builder {
    Builder(Module {
        id,
        label: id,
        help,
        category,
        enabled: false,
        default_on: false,
        home: None,
        place: [0.0; 2],
        parts: Vec::new(),
        sizes: Vec::new(),
        settings: Vec::new(),
        tweaks: &[],
        keybind: Key::NONE,
        bindable: true,
        favorite: false,
        search: "",
        extra: Map::new(),
    }, &[])
}

fn hud(id: &'static str, help: &'static str, x: f32, y: f32) -> Builder {
    let mut b = module(id, Hud, help);
    b.0.home = Some([x, y]);
    b.0.place = [x, y];
    b
}

/// Módulo que solo enseña un dato: además del aspecto, se elige cómo se escribe.
fn text(id: &'static str, help: &'static str, x: f32, y: f32) -> Builder {
    hud(id, help, x, y).with(vec![choice("Formato", 0, FORMATS)])
}

impl Builder {
    fn on(mut self) -> Self {
        self.0.enabled = true;
        self.0.default_on = true;
        self
    }

    fn label(mut self, label: &'static str) -> Self {
        self.0.label = label;
        self
    }

    fn words(mut self, search: &'static str) -> Self {
        self.0.search = search;
        self
    }

    fn with(mut self, settings: Vec<Setting>) -> Self {
        self.0.settings.extend(settings);
        self
    }

    /// Ajustes de aspecto que en este elemento no harían nada.
    fn without(mut self, names: &'static [&'static str]) -> Self {
        self.1 = names;
        self
    }

    fn parts(mut self, n: usize) -> Self {
        self.0.parts = vec![None; n];
        self.0.sizes = vec![1.0; n];
        self
    }

    fn game(mut self, tweaks: &'static [Tweak]) -> Self {
        self.0.tweaks = tweaks;
        self
    }

    fn done(mut self) -> Module {
        if self.0.is_hud() {
            self.0.settings.extend(style().into_iter().filter(|s| !self.1.contains(&s.name)));
        }
        match self.0.id {
            // Su color principal es el de la tecla pulsada.
            "Teclas" => {
                let s = self.0.setting_mut("Acento").unwrap();
                *s = color("Acento", rgba(43, 127, 255, 235)).label("Color al pulsar").needs("Modo de color=Fijo|Degradado");
                s.style = true;
                let s = self.0.setting_mut("Todo de color").unwrap();
                (s.label, s.help, s.extra) = ("Letras de color", "Las letras también llevan el color o el RGB", false);
            }
            // El fondo solo se ve con el cuadro oscuro.
            "Armadura" => {
                for s in self.0.settings.iter_mut().filter(|s| s.style && s.name != "Escala") {
                    s.needs = Some("Marco=Oscuro");
                }
            }
            _ => {}
        }
        self.0
    }
}

pub fn all() -> Vec<Module> {
    let mut out = Vec::with_capacity(64);
    let mut add = |b: Builder| out.push(b.done());
    hud_modules(&mut add);
    pvp_modules(&mut add);
    visual_modules(&mut add);
    utility_modules(&mut add);
    performance_modules(&mut add);
    out
}

fn hud_modules(add: &mut dyn FnMut(Builder)) {
    add(text("FPS", "Fotogramas por segundo reales", 0.008, 0.014).on().words("fotogramas rendimiento"));
    add(text("CPS", "Tus clics por segundo", 0.008, 0.066).on().with(vec![toggle("Clic derecho", true).help("Enseña también el botón derecho")]).words("clics"));
    add(text("Ping", "Lo que tarda el servidor en responderte", 0.008, 0.118).words("latencia lag ms servidor"));
    add(hud("Teclas", "WASD, clics y espacio en vivo", 0.008, 0.64).on().with(vec![
        toggle("Botones del ratón", true),
        toggle("CPS en los botones", true).needs("Botones del ratón"),
        toggle("Barra espaciadora", true),
        choice("Letra", 0, LETTERS),
        slider("Separación", 4.0, 0.0, 12.0, 1.0, "px").extra(),
    ]).words("keystrokes wasd"));
    add(hud("Armadura", "Lo que aguantan tu armadura y lo que llevas en la mano, con los iconos de tu paquete de texturas", 0.3, 0.995).label("Armadura y armas").on().parts(6).without(&["Fondo", "Acento", "Color de texto", "Sombra", "Modo de color", "Segundo color", "Velocidad RGB", "Todo de color", "Borde", "Borde RGB"]).with(vec![
        toggle("Piezas sueltas", true).help("Cada una se arrastra a donde quieras en «Editar HUD». Apagado, se mueven juntas"),
        choice("Colocación", 0, SIDES).needs("Piezas sueltas").help("Dónde empiezan, junto a la barra de objetos. Luego puedes mover cada una"),
        toggle("En vertical", false).needs("!Piezas sueltas"),
        choice("Lo que queda", 0, WEAR).help("Cómo se enseña lo que aguanta cada una"),
        choice("Número", 0, BESIDE).help("Dónde va el número respecto al icono"),
        choice("Marco", 0, FRAMES).help("Detrás de cada icono"),
        toggle("Lo que llevas en la mano", true).help("Espada, arco, hacha, pico… con su durabilidad"),
        toggle("La otra mano", true).help("El escudo o lo que lleves en la mano izquierda"),
    ]).words("armor durabilidad casco peto pantalon botas espada arco hacha pico escudo herramientas"));
    add(hud("Rival", "Vida, armadura y distancia del último jugador al que golpeaste", 0.5, 0.2).with(vec![
        slider("Se queda en pantalla", 4.0, 1.0, 10.0, 0.5, "s"),
        toggle("Armadura del rival", true),
        toggle("Distancia", true),
    ]).words("target enemigo vida"));
    add(text("Combo", "Golpes seguidos sin que te den", 0.5, 0.62).on().with(vec![toggle("Ocultar a cero", true)]));
    add(text("Alcance", "Distancia de tu último golpe", 0.5, 0.67).on().words("reach distancia"));
    add(text("Precisión", "Cuántos de tus clics aciertan", 0.5, 0.86).words("aciertos"));
    add(text("Tiempo de combate", "Segundos desde el último golpe", 0.5, 0.81).words("combat tag"));
    add(text("Kills", "Las de esta partida: empieza de cero en cada una y no se pierde si reapareces", 0.992, 0.30).label("Bajas").on().with(vec![toggle("Récord", true).help("Enseña también tu mejor partida")]).words("kills racha"));
    add(text("Bloques", "Cuántos te quedan en la mano", 0.5, 0.72).on().words("contador cantidad"));
    add(hud("Efectos", "Los que tienes puestos, con su nivel y el tiempo que les queda", 0.008, 0.36).label("Efectos de poción").on().with(vec![
        toggle("Icono", true),
        toggle("Nombre", true).help("El del efecto y su nivel"),
        toggle("Parpadea al acabarse", true),
        count("Desde", 10, 2, 20, "s").label("Parpadea desde").needs("Parpadea al acabarse"),
        toggle("Barra de tiempo", false),
        toggle("En horizontal", false),
        toggle("Del color del efecto", false).help("Cada nombre, del color de su poción").needs("Nombre"),
        choice("Lado del icono", 0, &["Automático", "A la izquierda", "A la derecha"]).needs("Icono").help("Automático: hacia el borde de la pantalla").extra(),
        toggle("Ocultar los que no se acaban", false).extra(),
    ]).words("pociones potion effects estado tiempo velocidad fuerza"));
    add(hud("Coordenadas", "Dónde estás", 0.5, 0.014).with(vec![
        toggle("En una línea", true),
        toggle("Decimales", false),
        toggle("Coordenadas del Nether", false).help("Tu posición en la otra dimensión"),
    ]).words("xyz posicion nether"));
    add(hud("Rumbo", "Brújula con los puntos cardinales", 0.5, 0.066).label("Brújula").with(vec![
        slider("Ancho", 260.0, 140.0, 480.0, 10.0, "px"),
        toggle("Grados", true),
    ]).words("direccion norte brujula"));
    add(text("Velocidad", "Bloques por segundo", 0.008, 0.17));
    add(text("FPS mínimos", "El 1 % más lento: si baja mucho, notarás tirones", 0.008, 0.222).words("1% low tirones"));
    add(text("Memoria", "Memoria que usa el juego", 0.008, 0.274).words("ram"));
    add(text("Reloj", "La hora de tu PC", 0.992, 0.014).with(vec![toggle("24 horas", true), toggle("Segundos", false)]));
    add(text("Hora del mundo", "Día y hora dentro del juego", 0.992, 0.066).words("noche dia tiempo"));
    add(text("Tiempo de juego", "Cuánto llevas jugando hoy", 0.992, 0.118).words("sesion"));
    add(text("Cronómetro", "Se inicia y se para con una tecla", 0.5, 0.13).with(vec![key("Iniciar o parar", 0), key("Poner a cero", 0)]).words("stopwatch"));
    add(text("Servidor", "Dirección del servidor en el que estás", 0.992, 0.17).words("ip"));
}

fn pvp_modules(add: &mut dyn FnMut(Builder)) {
    add(module("Crosshair", Pvp, "Dibuja tu propia mira o elige una").label("Mira").with(vec![
        choice("Color de la mira", 0, &["Como el juego", "Color fijo", "RGB"]).help("«Como el juego» invierte el color de lo que hay detrás"),
        color("Color", Color::WHITE).needs("Color de la mira"),
        slider("Tamaño", 1.0, 0.5, 3.0, 0.1, "×"),
        toggle("Contorno", false),
    ]).words("crosshair punto"));
    add(module("Vida de jugadores", Pvp, "Corazones encima de cada jugador").on().with(vec![
        choice("Estilo", 0, HEARTS),
        toggle("Estimar si no la envían", true).help("Muchos servidores ocultan la vida: se calcula por los golpes"),
        toggle("También la tuya en F5", false),
    ]).words("health indicator corazones"));
    add(module("Color de golpe", Pvp, "Color con el que brilla quien recibe un golpe").on().with(vec![color("Color", rgba(64, 166, 255, 178)), toggle("RGB", false)]).words("hit color"));
    add(module("Marcador de golpe", Pvp, "Una marca en la mira cuando aciertas").with(vec![color("Color", Color::WHITE), slider("Tamaño", 1.0, 0.5, 2.5, 0.1, "×")]).words("hitmarker"));
    add(module("Sonidos de combate", Pvp, "Un sonido al golpear a un jugador y otro al conseguir una baja").with(vec![
        slider("Volumen", 0.5, 0.05, 1.0, 0.05, ""),
        toggle("Solo el tuyo", true).help("Quita el sonido normal del juego cuando golpeas a un jugador"),
        choice("Al golpear", 5, HIT_SOUNDS),
        choice("Al conseguir una baja", 1, HIT_SOUNDS),
    ]).words("hit sound"));
    add(module("Hitbox", Pvp, "La caja en la que se puede golpear a cada jugador").with(vec![
        color("Color", Color::WHITE),
        slider("Grosor", 2.5, 1.0, 6.0, 0.5, "px"),
        toggle("Altura de los ojos", true),
        toggle("Hacia dónde mira", true),
        toggle("Tu hitbox en F5", true),
    ]).words("caja f3 b"));
    add(module("Aviso de vida baja", Pvp, "Los bordes se ponen rojos con poca vida").with(vec![count("Avisar por debajo de", 6, 1, 19, "")]).words("alerta"));
    add(module("Aviso de armadura", Pvp, "Te avisa cuando una pieza está a punto de romperse").with(vec![count("Avisar por debajo de", 15, 5, 50, "%")]).words("alerta romper"));
}

fn visual_modules(add: &mut dyn FnMut(Builder)) {
    use Tweak::{Fixed, From, When};
    add(module("Brillo total", Visual, "Ves claro en las cuevas y de noche. Apagado, vuelve la oscuridad").label("Visión clara").with(vec![slider("Intensidad", 6.0, 1.0, 15.0, 0.5, "×")]).game(&[From("gfx_gamma", "Intensidad", 1.0)]).words("brillo total fullbright gamma luz oscuridad noche cueva nocturna"));
    add(module("Campo de visión", Visual, "Más ángulo del que permite el juego").with(vec![slider("FOV", 90.0, 30.0, 140.0, 1.0, "°"), toggle("Fijo al correr", false).help("No se abre al correr ni con efectos de velocidad")]).game(&[From("gfx_field_of_view", "FOV", 1.0), When("Fijo al correr", "gfx_field_of_view_toggle", 0.0)]).words("fov"));
    add(module("Lista de jugadores", Visual, "Quién hay en la partida, mientras mantienes la tecla").on().with(vec![
        key("Tecla", 9),
        toggle("Solo tu partida", true).help("Los que están contigo y siguen en pie, no todo el servidor"),
        toggle("Caras", true),
        toggle("Logo LeX", true).help("Marca a quien juega con LeX en tu red"),
        slider("Tamaño", 1.0, 0.6, 2.0, 0.1, "×"),
        color("Color de fondo", rgba(0, 0, 0, 140)),
    ]).words("tab"));
    add(module("Física de capa", Visual, "Tu capa se mueve como tela al correr, girar y caer").on());
    add(module("Física de objetos", Visual, "Los objetos del suelo caen, ruedan y se quedan tumbados").on().with(vec![
        slider("Giro al caer", 1.0, 0.0, 3.0, 0.1, "×"),
        slider("Tamaño", 1.0, 0.5, 2.5, 0.1, "×").help("De los objetos que hay en el suelo"),
        slider("Altura", 0.0, -0.5, 0.5, 0.05, ""),
    ]).words("item physics suelo"));
    add(module("Objeto en la mano", Visual, "Más grande o más pequeño, y más separado, más alto o más lejos").with(vec![
        slider("Tamaño", 0.8, 0.2, 2.0, 0.05, "×"),
        slider("Separación", 0.0, -8.0, 8.0, 0.5, "").help("Hacia los lados de la pantalla"),
        slider("Altura", 0.0, -8.0, 8.0, 0.5, ""),
        slider("Distancia", 0.0, -8.0, 8.0, 0.5, "").help("Más cerca o más lejos de ti"),
        choice("Mano", 0, &["Las dos", "Solo la derecha", "Solo la izquierda"]),
        toggle("También en tercera persona", false).help("El tamaño, cuando te ves desde fuera"),
    ]).words("item customizer espada escudo held size viewmodel"));
    add(module("Armas 3D", Visual, "Tu espada, pico, hacha, pala, azada y arco con el diseño que elijas en Cosméticos. Solo cambia cómo se ven").on().with(vec![
        choice("Herramientas", 0, &["Todas", "PvP 1.8", "A mi gusto"]).help("Cuáles cambian. En PvP 1.8, solo espada, pico y arco"),
        toggle("Espada", true).needs("Herramientas=A mi gusto"),
        toggle("Pico", true).needs("Herramientas=A mi gusto"),
        toggle("Hacha", true).needs("Herramientas=A mi gusto"),
        toggle("Pala", true).needs("Herramientas=A mi gusto"),
        toggle("Azada", true).needs("Herramientas=A mi gusto"),
        toggle("Arco", true).needs("Herramientas=A mi gusto"),
        toggle("Efecto propio al golpear", true).help("Cada diseño lleva el suyo. Sin él, el que tengas elegido en Golpes"),
        toggle("Estela al golpear", true).help("El rastro que deja el arma al moverla"),
        toggle("Flecha propia", true).help("Las flechas que tiras llevan el diseño de tu arco"),
        toggle("También las de los demás", false).help("Todos llevan tu mismo diseño. Solo lo ves tú"),
    ]).words("arma espada pico hacha pala azada arco flecha guadaña hoz skin 3d texture pack"));
    add(module("Nombre en F5", Visual, "Tu nombre sobre tu cabeza en tercera persona").on().with(vec![
        slider("Tamaño", 1.0, 0.5, 2.5, 0.1, "×"),
        toggle("Logo LeX", true),
        choice("Letra", 0, &["Del juego", "Moderna"]),
        color("Color", Color::WHITE),
        toggle("Fondo", true),
        color("Color de fondo", rgba(0, 0, 0, 112)).needs("Fondo"),
    ]).words("nametag"));
    add(module("Brillo de encantamiento", Visual, "Fuerza y color del brillo de lo encantado").on().with(vec![
        slider("Fuerza", 1.0, 0.0, 2.0, 0.1, "×"),
        toggle("Color propio", true).help("Sin él, el morado del juego"),
        color("Color", rgba(64, 156, 255, 255)).needs("Color propio"),
        slider("Velocidad", 0.5, 0.0, 1.0, 0.05, ""),
    ]).game(&[From("glint_speed", "Velocidad", 1.0)]).words("glint"));
    add(module("Borde de bloque", Visual, "El borde del bloque al que apuntas, del color y del grosor que quieras").with(vec![
        choice("Modo de color", 1, COLOR_MODES).label("Color").help("Un color fijo, o que cambie solo"),
        color("Color", ACCENT).label("Color principal").needs("Modo de color=Fijo|Degradado"),
        color("Segundo color", rgba(158, 115, 255, 255)).needs("Modo de color=Degradado"),
        slider("Velocidad", 1.0, 0.1, 4.0, 0.1, "×").needs("Modo de color"),
        slider("Grosor", 4.0, 1.0, 10.0, 0.5, "px"),
        choice("Estilo", 1, &["Línea", "Neón"]).help("El neón lleva el centro casi blanco"),
    ]).game(&[Fixed("gfx_classic_box_selection", 1.0)]).words("outline contorno selección rgb neón arcoíris"));
    add(module("Sin sacudida", Visual, "La cámara no tiembla cuando te golpean").game(&[Fixed("gfx_damagebobbing", 0.0), Fixed("camera_shake", 0.0)]).words("hurtcam"));
    add(module("Sin balanceo", Visual, "La cámara no se mueve al andar").game(&[Fixed("gfx_viewbobbing", 0.0)]).words("bobbing"));
    add(module("Sin mano", Visual, "Oculta tu mano").game(&[Fixed("gfx_hidehand", 1.0)]));
    add(module("Sin mareos", Visual, "Sin la distorsión de portales y náuseas ni los pulsos de oscuridad").game(&[Fixed("screen_distortion", 0.0), Fixed("darkness_effect_modifier", 0.0)]).words("nausea distorsion portal"));
    add(module("Primera persona limpia", Visual, "Con tus ojos no ves tus propias partículas, que tapan y parecen golpes. En F5 siguen ahí").on().with(vec![
        toggle("Tu estela", true).label("Quitar tu estela").help("Las pisadas y lo que dejas al pasar. Las auras solo se ven en F5"),
        toggle("Tus pociones", true).label("Quitar las de tus pociones").help("Los remolinos de los efectos. Los demás te los siguen viendo"),
    ]).words("sin partículas auras pisadas fuego efectos remolinos burbujas potion particles first person"));
    add(module("Inicio estilo Java", Visual, "El menú de inicio como el de Java, con tu personaje al lado. El cambio se ve al abrir otra vez el juego desde el launcher").on().with(vec![
        choice("Tamaño", 1, &["Pequeño", "Normal", "Grande"]),
        toggle("Tu personaje", true).help("Con tu skin y tus cosméticos. Arrástralo para girarlo"),
    ]).words("menú principal título un jugador multijugador quick skin texture pack interfaz pantalla"));
    add(module("Interfaz transparente", Visual, "La barra de objetos y el resto del HUD del juego, más transparentes").with(vec![slider("Opacidad", 0.6, 0.1, 1.0, 0.05, "")]).game(&[From("gfx_interface_opacity", "Opacidad", 1.0)]));
    add(module("Chat", Visual, "Tamaño de la letra y fondo del chat").with(vec![slider("Fondo", 0.3, 0.0, 1.0, 0.05, ""), slider("Letra", 12.0, 8.0, 24.0, 1.0, "").label("Tamaño de letra")]).game(&[From("gfx_chat_background_opacity", "Fondo", 1.0), From("chat_font_size", "Letra", 1.0)]).words("mensajes"));
    add(module("Sin ayudas", Visual, "Quita los consejos y los nombres de teclas de la pantalla").game(&[Fixed("gfx_hide_tooltips", 1.0), Fixed("game_tips_enabled", 0.0), Fixed("show_control_tips", 0.0)]).words("tooltips consejos tutorial"));
    add(module("Sin muñeco", Visual, "Quita tu muñeco de la esquina").game(&[Fixed("gfx_hidepaperdoll", 1.0)]).words("paperdoll"));
}

fn utility_modules(add: &mut dyn FnMut(Builder)) {
    use Tweak::Fixed;
    add(module("Zoom", Utility, "Acerca la vista mientras mantienes la tecla").on().with(vec![
        key("Tecla de zoom", 82),
        slider("Aumento", 4.0, 1.5, 12.0, 0.5, "×"),
        toggle("Suave", true),
        toggle("Rueda del ratón", true).help("Con la rueda cambias el aumento"),
        toggle("Sensibilidad reducida", true).help("Apunta con precisión al acercar"),
    ]));
    add(module("Perspectiva libre", Utility, "Mira a tu alrededor; al soltar vuelves a apuntar donde estabas").on().with(vec![key("Tecla", 164)]).words("freelook"));
    add(module("Sprint automático", Utility, "Corre siempre que avanzas").game(&[Fixed("ctrl_sprintonmovement", 1.0)]).words("toggle sprint correr"));
    add(module("Sigilo fijo", Utility, "Un toque te agacha y otro te levanta").game(&[Fixed("ctrl_togglecrouch", 1.0)]).words("toggle sneak agacharse"));
    add(module("Capturas", Utility, "Guarda una captura en Imágenes\\LeX Client").on().with(vec![key("Tecla", 113), toggle("Sin el HUD de LeX", false)]).words("screenshot foto"));
}

fn performance_modules(add: &mut dyn FnMut(Builder)) {
    use Tweak::{Fixed, From};
    let own = "Nivel=A mi gusto";
    add(module("Optimizador", Performance, "Quita lo que más pesa del juego para ganar FPS").with(vec![
        choice("Nivel", 0, &["Equilibrado", "Máximo", "A mi gusto"]).help("Equilibrado quita lo que casi no se ve. Máximo simplifica los gráficos"),
        toggle("Prioridad al juego", true).help("Windows atiende antes a Minecraft"),
        toggle("Multitudes ligeras", true).help("Con mucha gente a la vista, a los que están lejos se les anima menos veces por segundo"),
        toggle("Sin efectos vibrantes", true).help("Sombras, niebla, reflejos y luz avanzada").needs(own),
        toggle("Sin suavizado", true).help("Los bordes se ven con dientes de sierra").needs(own),
        toggle("Sin burbujas", true).needs(own),
        toggle("Sin tramado", true).help("Los objetos cercanos no se vuelven transparentes").needs(own),
        toggle("Sin destello del End", true).needs(own),
        toggle("Sin registro de errores", true).help("El juego deja de apuntar en el disco los fallos de los paquetes de cada servidor").needs(own),
        toggle("Sin animaciones de menús", true).needs(own),
        toggle("Cielo simple", true).needs(own),
        toggle("Luz simple", true).needs(own),
        toggle("Hojas opacas", true).needs(own),
        toggle("Gráficos simples", false).needs(own),
    ]).words("fps boost lag"));
    add(module("Sin límite de FPS", Performance, "Sin sincronía vertical ni tope: todos los FPS que dé tu PC").game(&[Fixed("gfx_vsync", 0.0), Fixed("gfx_max_framerate", 0.0)]).words("vsync"));
    add(module("Distancia de visión", Performance, "Hasta dónde se ve el mundo. Cuanto menos, más FPS").with(vec![count("Distancia", 8, 4, 32, "chunks")]).game(&[From("gfx_viewdistance", "Distancia", 1.0)]).words("render chunks"));
    add(module("Sin nubes", Performance, "El cielo, despejado").game(&[Fixed("gfx_toggleclouds", 0.0)]));
    add(module("Segundo plano", Performance, "Al cambiar de ventana el juego baja sus FPS y deja libre tu PC").with(vec![count("FPS al salir", 20, 5, 60, "FPS")]).words("alt tab unfocused"));
}

/// Lo que cambia el Optimizador: desde qué nivel, ajuste, opción del juego y valor.
pub const OPTIMIZER: &[(u8, &str, &str, f32)] = &[
    (0, "Sin efectos vibrantes", "shadow_quality", 0.0),
    (0, "Sin efectos vibrantes", "volumetric_fog_quality", 0.0),
    (0, "Sin efectos vibrantes", "reflections_quality", 0.0),
    (0, "Sin efectos vibrantes", "block_light_quality", 0.0),
    (0, "Sin efectos vibrantes", "cloud_quality", 0.0),
    (0, "Sin suavizado", "gfx_msaa", 1.0),
    (0, "Sin suavizado", "gfx_texel_aa_2", 0.0),
    (0, "Sin burbujas", "gfx_bubble_particles", 0.0),
    (0, "Sin tramado", "enable_dithering_mobs", 0.0),
    (0, "Sin tramado", "enable_dithering_blocks", 0.0),
    (0, "Sin destello del End", "hide_endflash", 1.0),
    (0, "Sin registro de errores", "content_log_file", 0.0),
    (1, "Sin animaciones de menús", "screen_animations", 0.0),
    (1, "Cielo simple", "gfx_fancyskies", 0.0),
    (1, "Luz simple", "gfx_smoothlighting", 0.0),
    (1, "Hojas opacas", "gfx_transparentleaves", 0.0),
    (1, "Gráficos simples", "graphics_mode", 0.0),
];

/// Miras ya hechas, en una cuadrícula de 15×15.
pub const GRID: usize = 15;

/// Las más usadas en Java: cruces, puntos, cuadros, círculos y marcas.
pub fn crosshairs() -> Vec<(&'static str, String)> {
    let draw = |f: &dyn Fn(i32, i32) -> bool| -> String {
        (0..GRID as i32).flat_map(|y| (0..GRID as i32).map(move |x| (x - 7, y - 7))).map(|(x, y)| if f(x, y) { '1' } else { '0' }).collect()
    };
    let ring = |x: i32, y: i32, r: f32| ((((x * x + y * y) as f32).sqrt()) - r).abs() < 0.5;
    let dot = |x: i32, y: i32| x == 0 && y == 0;
    // Brazos de una cruz entre dos distancias del centro.
    let arms = |x: i32, y: i32, from: i32, to: i32| (x == 0 && (from..=to).contains(&y.abs())) || (y == 0 && (from..=to).contains(&x.abs()));
    let square = |x: i32, y: i32, r: i32| x.abs().max(y.abs()) == r;
    let corners = |x: i32, y: i32, r: i32, long: i32| square(x, y, r) && x.abs().min(y.abs()) > r - long;
    vec![
        ("Clásica", draw(&|x, y| arms(x, y, 0, 4))),
        ("Larga", draw(&|x, y| arms(x, y, 0, 7))),
        ("Pequeña", draw(&|x, y| arms(x, y, 0, 2))),
        ("Mini", draw(&|x, y| arms(x, y, 0, 1))),
        ("Punto", draw(&|x, y| dot(x, y))),
        ("Punto grande", draw(&|x, y| x.abs() <= 1 && y.abs() <= 1)),
        ("Abierta", draw(&|x, y| arms(x, y, 2, 4))),
        ("Abierta con punto", draw(&|x, y| dot(x, y) || arms(x, y, 2, 4))),
        ("Abierta grande", draw(&|x, y| arms(x, y, 3, 6))),
        ("Cuadro pequeño", draw(&|x, y| square(x, y, 2))),
        ("Cuadro", draw(&|x, y| square(x, y, 3))),
        ("Cuadro con punto", draw(&|x, y| square(x, y, 3) || dot(x, y))),
        ("Cuadro grande", draw(&|x, y| square(x, y, 5))),
        ("Cuadro doble", draw(&|x, y| square(x, y, 2) || square(x, y, 5))),
        ("Cuadro con cruz", draw(&|x, y| square(x, y, 4) || arms(x, y, 0, 1))),
        ("Cuadro con brazos", draw(&|x, y| square(x, y, 2) || arms(x, y, 3, 5))),
        ("Cuadro con brazos largos", draw(&|x, y| square(x, y, 3) || arms(x, y, 5, 7))),
        ("Esquinas", draw(&|x, y| corners(x, y, 4, 3))),
        ("Esquinas con punto", draw(&|x, y| corners(x, y, 4, 3) || dot(x, y))),
        ("Esquinas con cruz", draw(&|x, y| corners(x, y, 5, 3) || arms(x, y, 0, 1))),
        ("Círculo", draw(&|x, y| ring(x, y, 4.0))),
        ("Círculo con punto", draw(&|x, y| ring(x, y, 4.0) || dot(x, y))),
        ("Círculo con cruz", draw(&|x, y| ring(x, y, 5.0) || arms(x, y, 0, 1))),
        ("Círculo con brazos", draw(&|x, y| ring(x, y, 3.0) || arms(x, y, 5, 7))),
        ("Diana", draw(&|x, y| ring(x, y, 6.0) || ring(x, y, 3.0) || dot(x, y))),
        ("Rombo", draw(&|x, y| x.abs() + y.abs() == 4)),
        ("Rombo con punto", draw(&|x, y| x.abs() + y.abs() == 4 || dot(x, y))),
        ("Equis", draw(&|x, y| x.abs() == y.abs() && x.abs() <= 3)),
        ("Equis abierta", draw(&|x, y| x.abs() == y.abs() && (2..=4).contains(&x.abs()))),
        ("Equis con punto", draw(&|x, y| dot(x, y) || (x.abs() == y.abs() && (2..=4).contains(&x.abs())))),
        ("Te", draw(&|x, y| (y == 0 && (2..=4).contains(&x.abs())) || (x == 0 && (2..=4).contains(&y)))),
        ("Flecha", draw(&|x, y| y == x.abs() && x.abs() <= 4)),
        ("Triángulo", draw(&|x, y| (y == 3 && x.abs() <= 6) || ((-3..=3).contains(&y) && x.abs() == y + 3))),
        ("Gruesa", draw(&|x, y| (x.abs() <= 1 && y.abs() <= 4) || (y.abs() <= 1 && x.abs() <= 4))),
        ("Estrella", draw(&|x, y| arms(x, y, 0, 5) || (x.abs() == y.abs() && x.abs() <= 2))),
    ]
}

const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Una mira en una línea de texto, para compartirla.
pub fn crosshair_code(grid: &str) -> String {
    let bits = grid.as_bytes().chunks(6).map(|c| (0..6).fold(0, |v, i| v << 1 | usize::from(c.get(i) == Some(&b'1'))));
    std::iter::once("LEX-".to_string()).chain(bits.map(|v| char::from(DIGITS[v]).to_string())).collect()
}

pub fn crosshair_from_code(code: &str) -> Option<String> {
    let body = code.trim().strip_prefix("LEX-")?;
    if body.len() != (GRID * GRID).div_ceil(6) {
        return None;
    }
    let mut grid = String::new();
    for c in body.bytes() {
        let v = DIGITS.iter().position(|d| *d == c)?;
        grid.extend((0..6).rev().map(|i| if v >> i & 1 == 1 { '1' } else { '0' }));
    }
    grid.truncate(GRID * GRID);
    Some(grid)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value::{Kind, Value};
    use std::collections::HashSet;

    #[test]
    fn every_module_is_well_defined() {
        let all = all();
        let names: HashSet<_> = all.iter().map(|m| m.id).collect();
        assert_eq!(names.len(), all.len(), "hay módulos repetidos");
        for m in &all {
            assert!(!m.help.is_empty() && !m.help.ends_with('.'), "{}: {}", m.id, m.help);
            let settings: HashSet<_> = m.settings.iter().map(|s| s.name).collect();
            assert_eq!(settings.len(), m.settings.len(), "ajustes repetidos en {}", m.id);
            for s in &m.settings {
                match (s.kind, s.value) {
                    (Kind::Slider { min, max, .. }, Value::Float(v)) => assert!((min..=max).contains(&v)),
                    (Kind::Count { min, max, .. }, Value::Int(v)) => assert!((min..=max).contains(&v)),
                    (Kind::Choice(o), Value::Choice(v)) => assert!(v < o.len()),
                    (Kind::Toggle, Value::Bool(_)) | (Kind::Color, Value::Color(_)) | (Kind::Key, Value::Key(_)) => {}
                    other => panic!("{} / {}: {other:?}", m.id, s.name),
                }
                if let Some(n) = s.needs.map(|n| n.trim_start_matches('!')) {
                    let (name, option) = n.split_once('=').map_or((n, None), |(n, o)| (n, Some(o)));
                    let other = m.setting(name).unwrap_or_else(|| panic!("{} depende de {n}, que no existe", s.name));
                    assert!(option.is_none_or(|o| matches!(other.kind, Kind::Choice(all) if o.split('|').all(|o| all.contains(&o)))), "{n}");
                }
            }
            for t in m.tweaks {
                if let Tweak::From(_, s, _) | Tweak::When(s, _, _) = t {
                    assert!(m.setting(s).is_some());
                }
            }
        }
        let optimizer = all.iter().find(|m| m.id == "Optimizador").unwrap();
        assert!(OPTIMIZER.iter().all(|(_, s, _, _)| optimizer.setting(s).is_some()));
    }

    #[test]
    fn the_optimizer_has_levels() {
        let mut m = all().into_iter().find(|m| m.id == "Optimizador").unwrap();
        let has = |m: &Module, tag: &str| m.wants().iter().any(|w| w.0 == tag);
        assert!(has(&m, "shadow_quality") && !has(&m, "gfx_smoothlighting"));
        assert!(!m.shows(m.setting("Luz simple").unwrap()));
        m.set("Nivel", Value::Choice(1));
        assert!(has(&m, "shadow_quality") && has(&m, "graphics_mode"));
        m.set("Nivel", Value::Choice(2));
        m.set("Sin efectos vibrantes", Value::Bool(false));
        assert!(!has(&m, "shadow_quality") && has(&m, "gfx_smoothlighting") && !has(&m, "graphics_mode"));
        assert!(m.shows(m.setting("Luz simple").unwrap()));
        let far = all().into_iter().find(|m| m.id == "Distancia de visión").unwrap();
        assert_eq!(far.wants(), [("gfx_viewdistance", 8.0)]);
    }

    #[test]
    fn crosshairs_can_be_shared_as_text() {
        for (name, grid) in crosshairs() {
            assert_eq!(crosshair_from_code(&crosshair_code(&grid)).as_deref(), Some(grid.as_str()), "{name}");
        }
        assert_eq!(crosshair_from_code("hola"), None);
        assert_eq!(crosshair_from_code("LEX-AAAA"), None);
    }

    #[test]
    fn crosshairs_are_symmetric_and_fit() {
        for (name, grid) in crosshairs() {
            assert_eq!(grid.len(), GRID * GRID);
            assert!(grid.contains('1'), "{name} está vacía");
            for row in grid.as_bytes().chunks(GRID) {
                assert!(row.iter().eq(row.iter().rev()), "{name} no es simétrica");
            }
        }
    }
}
