//! Lo que cambia con una pantalla en vez de teclado y ratón: qué ajustes tienen
//! sentido, qué dicen y dónde empieza cada cosa para no estorbar a los dedos.

use std::path::Path;

use lex_core::module::Category;
use lex_core::{Config, Key, Kind, Module, Setting, Value};
use lex_pack::start::Java;
use serde_json::{Map, Value as Json};

use crate::app::tweaks;
use crate::game::{items, options, view};

/// Cambiar de vista con un botón: en un teclado lo hace el propio juego.
pub const VIEW: &str = "Vista";

/// El menú de inicio del juego como el de Java.
pub const START: &str = "Inicio estilo Java";

/// Módulos que aquí no tienen sentido, o que aún no pueden funcionar.
const WITHOUT: [&str; 2] = ["Segundo plano", "Perspectiva libre"];
/// Ajustes sueltos a los que les pasa lo mismo.
const LESS: [(&str, &str); 3] = [("Optimizador", "Prioridad al juego"), ("Optimizador", "Multitudes ligeras"), (START, "Tamaño")];
/// Los que solo sirven con un ratón. Los de elegir una tecla, todos, solo con un teclado.
const MOUSE: [(&str, &str); 2] = [("Zoom", "Rueda del ratón"), ("CPS", "Clic derecho")];

/// Lo que en el celular se explica de otra forma: con los dedos y, si cambia, con un teclado.
const HELP: [(&str, &str, &str); 15] = [
    ("CPS", "Cuántas veces tocas por segundo", "Tus clics por segundo"),
    ("Teclas", "Hacia dónde andas, tus saltos y tus toques, en vivo", "WASD, clics y espacio en vivo"),
    ("Precisión", "Cuántos de tus toques aciertan", "Cuántos de tus clics aciertan"),
    ("Reloj", "La hora", ""),
    ("Crosshair", "Tu propia mira. Con los dedos solo sale si en los controles táctiles del juego eliges «Joystick y apuntar…»", "Dibuja tu propia mira o elige una"),
    ("Cronómetro", "Con su propio botón: un toque lo pone en marcha o lo para, y si lo mantienes vuelve a cero", "Empieza, se para y vuelve a cero con las teclas que elijas"),
    ("Armadura", "Lo que aguantan tu armadura y lo que llevas en la mano, con los iconos de tu paquete de texturas", ""),
    ("Lista de jugadores", "Quién hay en la partida. Toca su botón para verla, o mantenlo", "Quién hay en la partida, mientras mantienes la tecla"),
    ("Zoom", "Acerca la vista. Un toque en su botón lo deja puesto; si lo mantienes, desliza arriba o abajo para acercar más o menos", "Acerca la vista mientras mantienes la tecla. Con la rueda del ratón acercas más o menos"),
    ("Capturas", "Un botón que guarda una foto en tu galería, en LeX Client", "Guarda una foto en tu galería, en LeX Client"),
    ("Sin límite de FPS", "Sin tope: todos los FPS que dé tu celular", ""),
    ("Sin ayudas", "Quita los consejos de la pantalla", "Quita los consejos y los nombres de teclas de la pantalla"),
    ("Campo de visión", "Más ángulo del que permite el juego", ""),
    (START, "El menú de inicio como el de Java, con tu personaje al lado. El cambio se ve al abrir otra vez el juego", ""),
    (VIEW, "Un botón para verte por detrás o de frente, como F5 en Java", "El botón para verte por detrás o de frente. Con un teclado no sale: eso ya lo hace el juego con la F5"),
];

/// Dónde empieza cada cosa del HUD. Abajo a la izquierda está el mando de andar, abajo
/// a la derecha el de saltar, arriba en medio los botones del juego y a la derecha
/// los de LeX.
const PLACES: [(&str, [f32; 2]); 22] = [
    ("FPS", [0.024, 0.022]),
    ("CPS", [0.135, 0.022]),
    ("Ping", [0.222, 0.022]),
    ("Efectos", [0.024, 0.145]),
    ("FPS mínimos", [0.272, 0.098]),
    ("Memoria", [0.312, 0.022]),
    ("Coordenadas", [0.290, 0.250]),
    ("Velocidad", [0.275, 0.174]),
    ("Rumbo", [0.500, 0.135]),
    ("Rival", [0.500, 0.360]),
    ("Kills", [0.790, 0.022]),
    ("Reloj", [0.976, 0.262]),
    ("Hora del mundo", [0.273, 0.326]),
    ("Tiempo de juego", [0.775, 0.262]),
    ("Servidor", [0.771, 0.174]),
    ("Cronómetro", [0.744, 0.098]),
    ("Teclas", [0.745, 0.740]),
    ("Combo", [0.420, 0.640]),
    ("Alcance", [0.575, 0.640]),
    ("Precisión", [0.420, 0.785]),
    ("Tiempo de combate", [0.580, 0.785]),
    ("Bloques", [0.500, 0.713]),
];

/// Lo que aquí empieza con otro valor. Con la pantalla tan cerca ocuparía mucho, y con los
/// dedos no hay clic derecho.
const OTHER: [(&str, &str, Value); 3] = [("Efectos", "Escala", Value::Float(0.85)), ("CPS", "Clic derecho", Value::Bool(false)), (FAR, "Distancia", Value::Int(5))];

/// Lo que ocupan los mandos del juego: izquierda, arriba, derecha y abajo, de 0 a 1.
pub const CONTROLS: [[f32; 4]; 3] = [[0.0, 0.375, 0.235, 1.0], [0.785, 0.328, 1.0, 1.0], [0.40, 0.0, 0.60, 0.075]];

fn view() -> Module {
    Module {
        id: VIEW,
        label: "Cambiar de vista",
        help: "",
        category: Category::Utility,
        enabled: true,
        default_on: true,
        home: None,
        place: [0.0; 2],
        parts: Vec::new(),
        sizes: Vec::new(),
        settings: Vec::new(),
        tweaks: &[],
        keybind: Key::NONE,
        bindable: false,
        favorite: false,
        search: "f5 camara tercera persona perspectiva espalda",
        extra: Map::new(),
    }
}

/// Los ajustes del Optimizador que solo hay aquí.
const DOTS: &str = "Menos resolución";
const NEAR: &str = "Ver menos lejos";
/// El módulo que dice hasta dónde se ve.
const FAR: &str = "Distancia de visión";
/// Hasta dónde se ve con lo primero, en chunks.
pub const CLOSE: f32 = 5.0;

/// El Optimizador acerca hasta dónde se ve. Si la distancia la has elegido tú, manda esa.
pub fn sees_less(config: &Config) -> bool {
    let m = config.module("Optimizador");
    m.enabled
        && !config.module(FAR).enabled
        && match m.choice("Nivel") {
            0 => false,
            1 => true,
            _ => m.on(NEAR),
        }
}

/// El juego tiene que dibujar con menos puntos. Solo si se pide: casi siempre lo que frena es el
/// procesador, y entonces no se gana nada.
pub fn fewer_dots(config: &Config) -> bool {
    let m = config.module("Optimizador");
    m.enabled && m.choice("Nivel") > 1 && m.on(DOTS)
}

/// Lo que ocupa más: busca sitio antes que lo demás, que cabe en cualquier hueco.
pub const BIG: [&str; 3] = ["Rumbo", "Rival", "Teclas"];

/// La configuración, ya preparada para los dedos.
pub fn load(path: &Path) -> Config {
    let raw: Option<Json> = std::fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok());
    let mut config = Config::load(path);
    adapt(&mut config, raw.as_ref());
    config
}

/// `raw`: lo guardado, si había algo.
pub fn adapt(config: &mut Config, raw: Option<&Json>) {
    config.modules.retain(|m| !WITHOUT.contains(&m.id));
    if !config.modules.iter().any(|m| m.id == VIEW) {
        let mut m = view();
        if let Some(saved) = raw {
            m.enabled = saved["modules"][VIEW]["enabled"].as_bool().unwrap_or(true);
            m.favorite = saved["clickgui"]["favorites"].as_array().is_some_and(|f| f.iter().any(|f| f == VIEW));
        }
        config.modules.push(m);
    }
    for m in &mut config.modules {
        let id = m.id;
        m.settings.retain(|s| !LESS.contains(&(id, s.name)));
        if id == "Optimizador" && m.setting(DOTS).is_none() {
            let extra = [
                (DOTS, false, "La imagen se dibuja más pequeña y se estira: se ve menos nítida, y solo da FPS si lo que va justo es la tarjeta gráfica"),
                (NEAR, true, "El mundo se ve hasta 5 chunks: menos cosas que preparar y que dibujar"),
            ];
            for (name, usual, help) in extra {
                let on = raw.and_then(|r| r["modules"][id]["settings"][name].as_bool()).unwrap_or(usual);
                m.settings.insert(1, Setting { name, help, kind: Kind::Toggle, value: Value::Bool(on), default: Value::Bool(usual), style: false, needs: Some("Nivel=A mi gusto"), label: name, extra: false });
            }
            if let Some(s) = m.setting_mut("Nivel") {
                s.help = "Equilibrado quita lo que casi no se ve. Máximo simplifica también la luz, el cielo y las hojas, y se ve menos lejos";
            }
        }
        if let Some((_, at)) = PLACES.iter().find(|(of, _)| *of == id) {
            if m.home == Some(m.place) {
                m.place = *at;
            }
            m.home = Some(*at);
        }
    }
    for (id, name, v) in OTHER {
        let saved = raw.is_some_and(|r| !r["modules"][id]["settings"][name].is_null());
        if let Some(s) = config.module_mut(id).setting_mut(name) {
            s.default = v;
            if !saved {
                s.value = s.default;
            }
        }
    }
    speak(config, crate::input::keyboard());
    // La primera vez: lo que en un teclado ayuda, aquí solo taparía el juego.
    if raw.is_none() {
        for id in ["Teclas", "Capturas"] {
            config.module_mut(id).enabled = false;
        }
        config.module_mut("Teclas").set("Botones del ratón", Value::Bool(false));
    }
}

/// El inicio de Java en una pantalla así: lo más grande que cabe, para acertar con los
/// dedos. `offset` es lo que has achicado los menús en el juego (de 0 hacia abajo).
pub fn start(screen: [u32; 2], offset: i32, doll: bool) -> Java {
    let most = (screen[0] / 320).min(screen[1] / 240).max(1);
    let yours = (most as i32 + offset.min(0)).max(1);
    Java { scale: most as f32 / yours as f32, dots: most as usize, doll }
}

/// Pone las explicaciones para quien juega con los dedos o para quien tiene un teclado.
pub fn speak(config: &mut Config, keyboard: bool) {
    let say = |fingers: &'static str, typing: &'static str| if keyboard && !typing.is_empty() { typing } else { fingers };
    for (id, fingers, typing) in HELP {
        config.module_mut(id).help = say(fingers, typing);
    }
    if let Some(s) = config.module_mut(START).setting_mut("Tu personaje") {
        s.help = "Con la skin que llevas puesta";
    }
    let keys = config.module_mut("Teclas");
    for (name, fingers) in [("Botones del ratón", "Toques"), ("CPS en los botones", "Toques por segundo")] {
        if let Some(s) = keys.setting_mut(name) {
            s.label = say(fingers, s.name);
        }
    }
}

/// Un ajuste que ahora sirve de algo.
pub fn shows(m: &Module, s: &Setting, keyboard: bool) -> bool {
    m.shows(s) && (keyboard || !matches!(s.kind, Kind::Key) && !MOUSE.contains(&(m.id, s.name)))
}

/// No puede hacer nada en esta versión del juego: no se enseña.
pub fn useless(m: &Module) -> bool {
    use lex_core::module::Tweak::{Fixed, From, When};
    let lost = |tag: &str| if options::ready() { options::get(tag).is_none() } else { options::gave_up() };
    match m.id {
        "Física de objetos" => !items::ready(),
        "Zoom" => lost(tweaks::FOV) && !view::alive(crate::now()),
        VIEW => lost(tweaks::VIEW),
        _ => !m.tweaks.is_empty() && m.tweaks.iter().all(|t| matches!(t, Fixed(tag, _) | From(tag, ..) | When(_, tag, _) if lost(tag))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_only_talked_about_with_a_keyboard() {
        let mut c = Config::default();
        adapt(&mut c, None);
        assert!(!c.module("Teclas").enabled && c.module(VIEW).enabled && !c.module("CPS").on("Clic derecho"));
        for (keyboard, words) in [(false, ["tecla", "PC", "Windows", "ratón", "clic"]), (true, ["Toca", "tocas", "toques", "mantenlo", "desliza"])] {
            speak(&mut c, keyboard);
            for m in &c.modules {
                let seen: Vec<&Setting> = m.settings.iter().filter(|s| shows(m, s, keyboard)).collect();
                for word in words {
                    assert!(!m.help.contains(word), "{}: {}", m.id, m.help);
                    assert!(seen.iter().all(|s| !s.help.contains(word) && !s.label.contains(word)), "{}", m.id);
                }
                assert!(keyboard || seen.iter().all(|s| s.kind != Kind::Key), "{}", m.id);
            }
        }
        // Las mismas que en PC, y de fábrica.
        let keys = [("Zoom", "Tecla de zoom", 82), ("Lista de jugadores", "Tecla", 9), ("Capturas", "Tecla", 113), ("Cronómetro", "Iniciar o parar", 0)];
        for (id, name, code) in keys {
            let m = c.module(id);
            assert!(m.key(name) == Key::new(code) && shows(m, m.setting(name).unwrap(), true), "{id}");
        }
        assert!(c.modules.iter().all(|m| m.bindable == (m.id != VIEW)));
    }

    #[test]
    fn the_most_fps_is_also_seeing_less_far() {
        let mut c = Config::default();
        adapt(&mut c, None);
        let mut with = |on: bool, level: usize, near: bool, own: bool| {
            let m = c.module_mut("Optimizador");
            m.enabled = on;
            m.set("Nivel", Value::Choice(level));
            m.set(NEAR, Value::Bool(near));
            c.module_mut(FAR).enabled = own;
            sees_less(&c)
        };
        assert_eq!([with(true, 1, false, false), with(true, 2, true, false)], [true, true]);
        assert_eq!([with(false, 1, true, false), with(true, 0, true, false), with(true, 2, false, false), with(true, 1, true, true)], [false; 4]);
        assert_eq!(c.module(FAR).float("Distancia"), CLOSE);
    }

    #[test]
    fn the_game_draws_fewer_dots_only_if_you_ask_for_it() {
        let mut c = Config::default();
        adapt(&mut c, None);
        c.module_mut("Optimizador").enabled = true;
        let mut with = |level: usize, on: bool| {
            c.module_mut("Optimizador").set("Nivel", Value::Choice(level));
            c.module_mut("Optimizador").set(DOTS, Value::Bool(on));
            fewer_dots(&c)
        };
        assert_eq!([with(0, true), with(1, true), with(2, false), with(2, true)], [false, false, false, true]);
        // Y se acuerda.
        let saved = c.to_json();
        let mut again = Config::from_json(saved.clone());
        adapt(&mut again, Some(&saved));
        assert!(fewer_dots(&again) && again.module("Optimizador").settings.iter().filter(|s| s.name == DOTS).count() == 1);
        assert_eq!(again.to_json(), saved);
    }

    #[test]
    fn what_you_move_stays_where_you_leave_it() {
        let mut c = Config::default();
        c.module_mut("FPS").place = [0.4, 0.4];
        c.module_mut(if c.modules.iter().any(|m| m.id == "Kills") { "Kills" } else { "FPS" }).enabled = false;
        adapt(&mut c, Some(&Json::Null));
        assert_eq!((c.module("FPS").place, c.module("CPS").place), ([0.4, 0.4], [0.135, 0.022]));
        // Guardar y volver a leer lo deja igual.
        c.module_mut(VIEW).enabled = false;
        c.module_mut("CPS").place = [0.7, 0.2];
        let saved = c.to_json();
        let mut again = Config::from_json(saved.clone());
        adapt(&mut again, Some(&saved));
        assert_eq!((again.module("FPS").place, again.module("CPS").place, again.module("Kills").enabled, again.module(VIEW).enabled), ([0.4, 0.4], [0.7, 0.2], false, false));
        // Adaptarla dos veces tampoco cambia nada.
        adapt(&mut again, Some(&saved));
        assert_eq!(again.to_json(), c.to_json());
    }

    #[test]
    fn every_place_is_a_real_module_and_not_under_a_thumb() {
        let mut c = Config::default();
        adapt(&mut c, None);
        for (id, [x, y]) in PLACES {
            assert!(c.modules.iter().any(|m| m.id == id && m.is_hud()), "{id}");
            assert!(!CONTROLS.iter().any(|[l, t, r, b]| (l..r).contains(&&x) && (t..b).contains(&&y)), "{id}");
        }
        for (id, ..) in HELP {
            assert!(c.modules.iter().any(|m| m.id == id), "{id}");
        }
    }
}
