//! El inicio del juego como el de Java: el título arriba, los botones de siempre en
//! el centro y tu personaje a un lado. Los botones son los del propio juego, así que
//! hacen lo de siempre: solo cambian de sitio y de cara.
//!
//! El personaje no es el muñeco del juego. Fuera de las partidas el juego no enseña a
//! nadie cuya ficha tenga partículas, y la del jugador lleva las de los cosméticos. Es
//! tu skin, dibujada aquí en piezas que el menú va pasando.
//!
//! Las medidas son las de Java. Se agrandan todas a la vez, para que ocupe lo mismo
//! que allí aunque tengas el resto de los menús pequeños.

use std::fmt;

use lex_cosmetics::stage::{Skin, standing};
use serde_json::{Value as Json, json};

use crate::image::Image;

/// Cómo se quiere el inicio.
#[derive(Clone, Default, Debug)]
pub struct Look {
    /// Como el de Java. Sin esto es el del juego, solo que tu personaje se ve.
    pub java: Option<Java>,
    /// Tu skin, si se sabe cuál es.
    pub skin: Option<Worn>,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Java {
    /// Cuánto se agranda respecto a los demás menús.
    pub scale: f32,
    /// Los puntos de la pantalla que mide cada uno de los de Java.
    pub dots: usize,
    /// Tu personaje, a la derecha de los botones.
    pub doll: bool,
}

impl Java {
    /// `offset` es lo que has achicado los menús en el juego (de 0 hacia abajo) y
    /// `size` lo que se quiere este, de -1 a 1.
    pub fn new(screen: [u32; 2], offset: i32, size: i32, doll: bool) -> Java {
        // Lo que agranda el juego los menús en una pantalla así, si no se toca nada.
        let auto = (screen[0] / 320).min(screen[1] / 240).max(1) as i32;
        let yours = (auto + offset.min(0)).max(1);
        // Java en grande se queda un paso por debajo del máximo.
        let wanted = ((auto as f32 * 0.75).round() as i32 + size).max(1);
        Java { scale: wanted as f32 / yours as f32, dots: wanted as usize, doll }
    }
}

/// La skin que llevas. De ella solo se escribe su huella: es lo que dice si el paquete
/// hay que rehacerlo.
#[derive(Clone)]
pub struct Worn(pub Skin);
impl fmt::Debug for Worn {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let p = &self.0.picture;
        let print = p.px.as_flattened().iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3));
        write!(f, "{}x{} {} {print:016x}", p.w, p.h, self.0.slim)
    }
}

const FOLDER: &str = "textures/ui/lex";
/// Los tres anchos de botón, y lo que miden todos de alto.
const WIDE: usize = 200;
const HALF: usize = 98;
const TALL: usize = 20;
/// Entre un botón y el siguiente.
const GAP: f32 = 4.0;

/// Los archivos que hacen falta.
pub fn files(look: &Look) -> Vec<(String, Vec<u8>)> {
    let shows = look.java.is_none_or(|j| j.doll);
    let skin = look.skin.as_ref().filter(|_| shows);
    // En el inicio del juego es más pequeño.
    let person = skin.map(|s| Person::new(&s.0, look.java.map_or(2, |j| j.dots.clamp(1, 6))));
    let page = match look.java {
        Some(java) => screen(java, person.as_ref()),
        None => match &person {
            Some(p) => theirs(p),
            None => return Vec::new(),
        },
    };
    let mut out = vec![("ui/start_screen.json".to_string(), serde_json::to_vec(&page).unwrap_or_default())];
    out.extend(person.map(|p| p.pictures).unwrap_or_default());
    if look.java.is_none() {
        return out;
    }
    let mut put = |name: &str, off: Image, on: Image| {
        out.push((format!("{FOLDER}/{name}.png"), off.png()));
        out.push((format!("{FOLDER}/{name}_on.png"), on.png()));
    };
    put("ancho", face(WIDE, false), face(WIDE, true));
    put("medio", face(HALF, false), face(HALF, true));
    for (name, art) in [("correo", &MAIL), ("tienda", &SHOP), ("perfil", &HEAD)] {
        put(name, icon(art, false), icon(art, true));
    }
    out
}

// --------------------------------------------------------------- personaje

/// Lo que ocupa, en puntos de Java.
const ROOM: [usize; 2] = [96, 176];

/// Tu personaje: sus piezas, una encima de otra, y las imágenes que usan.
struct Person {
    /// Cómo pasa cada pieza sus dibujos.
    moves: Vec<(String, Json)>,
    /// Dónde va cada pieza y lo que ocupa, en partes del total, y lo demás que dice de sí.
    pieces: Vec<([f64; 4], Json)>,
    pictures: Vec<(String, Vec<u8>)>,
}

impl Person {
    fn new(skin: &Skin, dots: usize) -> Person {
        let size = ROOM.map(|v| v * dots);
        let mut out = Person { moves: Vec::new(), pieces: Vec::new(), pictures: Vec::new() };
        for (i, p) in standing(skin, size, 4 * dots).into_iter().enumerate() {
            let [w, h] = p.size;
            let mut one = json!({ "type": "image", "texture": format!("{FOLDER}/yo_{i}"), "keep_ratio": false, "anchor_from": "top_left", "anchor_to": "top_left", "layer": i + 1 });
            let count = p.frames.len();
            if count > 1 {
                let pace = (count as f32 / p.lasts * 100.0).round() as f64 / 100.0;
                one["uv"] = json!(format!("@start.lex_yo_{i}"));
                one["uv_size"] = json!([w, h]);
                out.moves.push((format!("lex_yo_{i}"), json!({ "anim_type": "flip_book", "initial_uv": [0, 0], "frame_count": count, "frame_step": w, "fps": pace, "reversible": true, "easing": "linear" })));
            }
            let part = |v: usize, of: usize| v as f64 / of as f64;
            out.pieces.push(([part(p.at[0], size[0]), part(p.at[1], size[1]), part(w, size[0]), part(h, size[1])], one));
            // Un dibujo al lado del otro: el juego los pasa hacia la derecha.
            let all = Image { w: w * count, h, px: (0..h).flat_map(|y| p.frames.iter().flat_map(move |f| f.px[y * w..][..w].iter().copied())).collect() };
            out.pictures.push((format!("{FOLDER}/yo_{i}.png"), all.png()));
        }
        out
    }
    /// `at` dice cómo se escribe una parte del ancho (0) o del alto (1).
    fn controls(&self, at: impl Fn(usize, f64) -> Json) -> Json {
        let one = |(i, ([x, y, w, h], piece)): (usize, &([f64; 4], Json))| {
            let mut piece = piece.clone();
            piece["offset"] = json!([at(0, *x), at(1, *y)]);
            piece["size"] = json!([at(0, *w), at(1, *h)]);
            json!({ format!("piece_{i}"): piece })
        };
        self.pieces.iter().enumerate().map(one).collect()
    }
}

/// El inicio del juego, con tu personaje dibujado aquí en vez de su muñeco.
fn theirs(person: &Person) -> Json {
    let mut out = json!({ "namespace": "start", "skin_viewer_panel": { "controls": [
        { "paper_doll_panel": { "type": "panel", "size": ["100%", "100% - 10px"], "controls": [{ "lex_person": {
            "type": "panel", "size": [format!("{:.3}%y", ROOM[0] as f64 / ROOM[1] as f64 * 100.0), "100%"], "anchor_from": "bottom_middle", "anchor_to": "bottom_middle",
            "controls": person.controls(|_, v| json!(format!("{:.4}%", v * 100.0)))
        } }] } },
        { "paper_doll_name_tag": {
            "type": "custom", "renderer": "name_tag_renderer", "layer": 2, "anchor_from": "top_middle", "anchor_to": "bottom_middle", "size": [8, 8],
            "bindings": [{ "binding_name": "#playername" }]
        } }
    ] } });
    for (name, moves) in &person.moves {
        out[name] = moves.clone();
    }
    out
}

// ---------------------------------------------------------------- pantalla

/// Medidas de Java pasadas a las del juego.
struct Ruler(f64);
impl Ruler {
    fn n(&self, v: f32) -> f64 {
        (f64::from(v) * self.0 * 1000.0).round() / 1000.0
    }
    /// Una parte de la pantalla y algo más.
    fn part(&self, percent: &str, v: f32) -> String {
        let n = self.n(v);
        if n < 0.0 { format!("{percent} - {}px", -n) } else { format!("{percent} + {n}px") }
    }
}

fn shown(name: &str) -> Json {
    json!([{ "binding_name": name, "binding_name_override": "#visible" }])
}

fn screen(java: Java, person: Option<&Person>) -> Json {
    let r = Ruler(f64::from(java.scale));
    let (n, k) = (|v: f32| r.n(v), java.scale);
    let row = TALL as f32 + GAP;
    // Un botón: su cara, su texto y lo que hace en el juego.
    let button = |face: &str, wide: usize, text: &str, does: &str| {
        json!({
            "size": [n(wide as f32), n(TALL as f32)], "$pressed_button_name": does, "$lex_text": text,
            "$lex_off": format!("{FOLDER}/{face}"), "$lex_on": format!("{FOLDER}/{face}_on")
        })
    };
    let at = |mut b: Json, side: &str, x: f32, y: f32| {
        b["anchor_from"] = json!(side);
        b["anchor_to"] = json!(side);
        b["offset"] = json!([n(x), n(y)]);
        b
    };
    let bound = |mut b: Json, name: &str| {
        b["bindings"] = shown(name);
        b
    };
    // Una fila del centro, con lo que lleve.
    let line = |controls: Json| json!({ "type": "panel", "size": ["100%", n(TALL as f32)], "controls": controls });
    let space = |tall: f32| json!({ "type": "panel", "size": ["100%", n(tall)] });

    let mut play = button("ancho", WIDE, "menu.singleplayer", "$play_button_target");
    // Igual que en el juego: así se adelanta a cargar la lista de mundos.
    play["button_mappings"] = json!([
        { "from_button_id": "button.menu_select", "to_button_id": "$pressed_button_name", "mapping_type": "pressed" },
        { "from_button_id": "button.menu_ok", "to_button_id": "$pressed_button_name", "mapping_type": "pressed" },
        { "to_button_id": "play_button.is_hovered", "mapping_type": "pressed" }
    ]);
    play["default_focus_precedence"] = json!(1);

    let mut controls = vec![
        json!({ "lex_title": {
            "type": "panel", "anchor_from": "top_middle", "anchor_to": "top_middle", "size": [n(TITLE[0]), n(TITLE[1])], "offset": [0, n(TITLE_AT)],
            "controls": [{ "title_image@common_art.title_image": {} }, { "splash_text@common_art.splash_text": { "offset": [n(-12.0), n(14.0)] } }]
        } }),
        json!({ "lex_buttons": {
            "type": "stack_panel", "orientation": "vertical", "anchor_from": "top_middle", "anchor_to": "top_middle",
            "size": [n(WIDE as f32 + 2.0 * row), "100%c"], "offset": [0, r.part("25%", 48.0)],
            "bindings": shown("(not #showing_new_player_flow_buttons)"),
            "controls": [
                { "one": line(json!([{ "play_button@start.lex_button": play }])) },
                { "space_1": space(GAP) },
                { "many": line(json!([{ "servers@start.lex_button": button("ancho", WIDE, "menu.multiplayer", "button.menu_servers") }])) },
                { "space_2": space(GAP) },
                { "realms": line(json!([{ "realms_button@start.lex_button": button("ancho", WIDE, "Minecraft Realms", "button.menu_realms") }])) },
                { "space_3": space(GAP + 12.0) },
                { "last": line(json!([
                    { "inbox": {
                        "type": "panel", "size": [n(TALL as f32), n(TALL as f32)], "anchor_from": "left_middle", "anchor_to": "left_middle", "bindings": shown("#inbox_enabled"),
                        "controls": [{ "inbox_button@start.lex_button": button("correo", TALL, "", "button.menu_inbox") }, { "unread@start.unread_notification_icon": { "layer": 8 } }]
                    } },
                    { "options@start.lex_button": at(button("medio", HALF, "menu.options", "button.menu_settings"), "left_middle", row, 0.0) },
                    { "exit@start.lex_button": at(button("medio", HALF, "Salir del juego", "button.menu_exit"), "right_middle", -row, 0.0) },
                    { "store": {
                        "type": "panel", "ignored": "$store_ignored", "size": [n(TALL as f32), n(TALL as f32)], "anchor_from": "right_middle", "anchor_to": "right_middle",
                        "controls": [{ "store_button@start.lex_button": bound(button("tienda", TALL, "", "button.menu_store"), "(not #marketplace_disabled)") }]
                    } }
                ])) }
            ]
        } }),
        // La primera vez que se abre el juego: lo suyo, en el mismo sitio.
        json!({ "lex_new_player": {
            "type": "panel", "size": ["100%", "100%c"], "anchor_from": "top_middle", "anchor_to": "top_middle", "offset": [0, r.part("25%", 48.0)],
            "bindings": shown("#showing_new_player_flow_buttons"), "controls": [{ "buttons@start.main_buttons_panel_new_player_flow": {} }]
        } }),
        json!({ "sign_in@start.lex_button": bound(at(button("medio", HALF, "xbox.signin", "button.signin"), "bottom_left", 2.0, -14.0), "#sign_in_visible") }),
        json!({ "signing_in": {
            "type": "label", "text": "#signingin_text", "color": [1.0, 1.0, 1.0], "shadow": true, "font_scale_factor": k,
            "anchor_from": "bottom_left", "anchor_to": "bottom_left", "offset": [n(2.0), n(-16.0)],
            "bindings": [{ "binding_name": "#signingin_visible", "binding_name_override": "#visible" }, { "binding_name": "#signingin_text" }]
        } }),
        json!({ "gamepad_helpers@start.gamepad_helpers": { "anchor_from": "bottom_middle", "anchor_to": "bottom_middle", "offset": [0, n(-12.0)] } }),
        json!({ "lex_footer": {
            "type": "panel", "size": [r.part("100%", -4.0), n(10.0)], "anchor_from": "bottom_middle", "anchor_to": "bottom_middle",
            "controls": [
                { "left": {
                    "type": "stack_panel", "orientation": "horizontal", "size": ["100%c", "100%"], "anchor_from": "bottom_left", "anchor_to": "bottom_left",
                    "controls": [
                        { "lex@start.lex_text": { "text": concat!("LeX Client ", env!("CARGO_PKG_VERSION"), " / Minecraft ") } },
                        { "game@start.lex_text": { "text": "#version", "bindings": [{ "binding_name": "#version" }] } }
                    ]
                } },
                { "right@start.lex_text": { "text": "menu.copyright", "anchor_from": "bottom_right", "anchor_to": "bottom_right" } }
            ]
        } }),
        json!({ "friendsdrawer_button_panel@start.friendsdrawer_button_panel": { "$focus_id": "friendsdrawer_button", "bindings": shown("#friends_drawer_button_enabled") } }),
        json!({ "edu_external_link_popup_factory@start.edu_external_link_popup_factory": {} }),
    ];
    if java.doll {
        let skin = |b: Json| json!({ "type": "panel", "size": ["100%c", "100%"], "controls": [b] });
        controls.push(json!({ "lex_doll": {
            "type": "stack_panel", "orientation": "vertical", "layer": 1,
            "size": [r.part("50%", -(WIDE as f32) / 2.0), "72%"], "anchor_from": "bottom_right", "anchor_to": "bottom_right", "offset": [0, n(-14.0)],
            "controls": [
                { "viewer@start.lex_viewer": {} },
                { "space": space(GAP) },
                { "below": { "type": "panel", "size": ["100%", n(TALL as f32)], "bindings": shown("#persona_and_skins_enabled"), "controls": [{ "row": {
                    "type": "stack_panel", "orientation": "horizontal", "size": ["100%c", "100%"],
                    "controls": [
                        { "skin": skin(json!({ "skin_button@start.lex_button": bound(button("medio", HALF, "Cambiar skin", "button.to_profile_screen"), "#dressing_room_button_visible") })) },
                        { "space": { "type": "panel", "size": [n(GAP), "100%"] } },
                        // El juego enseña uno u otro según la pantalla: aquí es el mismo sitio.
                        { "profile": { "type": "panel", "size": [n(TALL as f32), "100%"], "controls": [
                            { "profile_a@start.lex_button": bound(button("perfil", TALL, "", "button.menu_profile"), "#profile_button_a_visible") },
                            { "profile_b@start.lex_button": bound(button("perfil", TALL, "", "button.menu_profile"), "#profile_button_b_visible") }
                        ] } }
                    ]
                } }] } }
            ]
        } }));
    }

    let text = json!({ "type": "label", "color": [1.0, 1.0, 1.0], "shadow": true, "font_scale_factor": k, "size": ["default", n(10.0)], "layer": 2 });
    let face = json!({
        "type": "image", "texture": "$lex_texture", "size": ["100%", "100%"],
        "controls": [{ "text": {
            "type": "label", "text": "$lex_text", "color": "$lex_color", "shadow": true, "font_scale_factor": k, "text_alignment": "center",
            "size": ["default", "default"], "max_size": [r.part("100%", -6.0), "100%"], "offset": [0, n(0.5)], "layer": 2
        } }]
    });
    let state = |picture: &str, color: [f32; 3]| json!({ "$lex_texture": picture, "$lex_color": color });
    let button = json!({
        "$lex_text|default": "",
        "controls": [
            { "default@start.lex_face": state("$lex_off", [1.0; 3]) },
            { "hover@start.lex_face": state("$lex_on", [1.0, 1.0, 0.63]) },
            { "pressed@start.lex_face": state("$lex_on", [1.0, 1.0, 0.63]) }
        ]
    });
    let name = json!({
        "type": "panel", "size": ["100%", n(12.0)], "anchor_from": "top_middle", "anchor_to": "top_middle",
        "controls": [
            { "label@start.lex_text": { "text": "#playername", "bindings": [{ "binding_name": "#playername" }] } },
            { "plate": { "type": "image", "texture": "textures/ui/Black", "alpha": 0.4, "size": [r.part("100%sm", 4.0), n(11.0)], "layer": 1 } }
        ]
    });
    // El nombre va justo encima de la cabeza.
    let who = json!({
        "type": "panel", "size": [n(ROOM[0] as f32), n(ROOM[1] as f32)],
        "controls": person.map(|p| p.controls(|k, v| json!(n((v * ROOM[k] as f64) as f32)))).unwrap_or_else(|| json!([]))
    });
    let viewer = json!({
        "type": "panel", "size": ["100%", "fill"],
        "controls": [{ "all": {
            "type": "stack_panel", "orientation": "vertical", "size": ["100%", "100%c"], "anchor_from": "bottom_middle", "anchor_to": "bottom_middle",
            "controls": [{ "name": name }, { "space": space(GAP / 2.0) }, { "row": { "type": "panel", "size": ["100%", n(ROOM[1] as f32)], "controls": [{ "who": who }] } }]
        } }]
    });
    let mut out = json!({
        "namespace": "start", "lex_text": text, "lex_face": face, "lex_button@common.button": button, "lex_viewer": viewer,
        "start_screen_content": { "controls": controls }
    });
    for (name, moves) in person.iter().flat_map(|p| &p.moves) {
        out[name] = moves.clone();
    }
    out
}

/// La imagen del título, con el hueco que lleva alrededor, y a qué altura va.
const TITLE: [f32; 2] = [290.0, 99.4];
const TITLE_AT: f32 = 4.0;

// ---------------------------------------------------------------- dibujos

/// Un número cualquiera, siempre el mismo para el mismo sitio.
fn chance(x: usize, y: usize) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA6B);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h ^ (h >> 13)
}

/// La cara de un botón: piedra con vetas, un canto con luz y otro en sombra.
fn face(w: usize, on: bool) -> Image {
    let h = TALL;
    let mut out = Image::new(w, h);
    let (stone, edge) = if on { ([116, 128, 178], [255; 3]) } else { ([111, 111, 111], [0; 3]) };
    for y in 0..h {
        // Las vetas son tramos de largo distinto; cada fila empieza por un sitio.
        let (mut left, mut grain) = (0, 0i32);
        for x in 0..w {
            if left == 0 {
                let c = chance(x, y);
                left = 2 + c as usize % 6;
                grain = [-7, -3, 0, 0, 4, 8][(c >> 8) as usize % 6];
            }
            left -= 1;
            let c = if x == 0 || y == 0 || x == w - 1 || y == h - 1 {
                edge
            } else {
                let light = if y == 1 || (x == 1 && y < h - 3) {
                    54
                } else if y >= h - 3 || x == w - 2 {
                    -40
                } else {
                    grain
                };
                stone.map(|c: i32| (c + light).clamp(0, 255) as u8)
            };
            out.set(x, y, [c[0], c[1], c[2], 255]);
        }
    }
    out
}

/// Dibujos de 12 × 12: `#` claro, `+` a media luz.
type Art = [&'static str; 12];
const MAIL: Art = [
    "............",
    "............",
    "############",
    "##++++++++##",
    "#+##++++##+#",
    "#+++####+++#",
    "#++++##++++#",
    "#++++++++++#",
    "#++++++++++#",
    "############",
    "............",
    "............",
];
const SHOP: Art = [
    "....####....",
    "...#....#...",
    "...#....#...",
    "############",
    "#++++++++++#",
    "#++#++++#++#",
    "#++#++++#++#",
    "#+++####+++#",
    "#++++++++++#",
    "#++++++++++#",
    "############",
    "............",
];
const HEAD: Art = [
    "...######...",
    "...#++++#...",
    "...#++++#...",
    "...#++++#...",
    "...######...",
    "............",
    "..########..",
    ".#++++++++#.",
    "#++++++++++#",
    "#++++++++++#",
    "############",
    "............",
];

/// Un botón pequeño con su dibujo, y la sombra que lleva el texto de los demás.
fn icon(art: &Art, on: bool) -> Image {
    let mut out = face(TALL, on);
    let at = |x: usize, y: usize| art.get(y).and_then(|r| r.as_bytes().get(x)).copied().filter(|c| *c != b'.');
    for pass in 0..2 {
        for y in 0..12 {
            for x in 0..12 {
                let Some(c) = at(x, y) else { continue };
                match (pass, c) {
                    (0, _) => out.set(x + 5, y + 5, [52, 52, 56, 255]),
                    (_, b'#') => out.set(x + 4, y + 4, if on { [255, 255, 160, 255] } else { [255; 4] }),
                    _ => out.set(x + 4, y + 4, if on { [206, 206, 120, 255] } else { [178, 178, 184, 255] }),
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// En 1080 ocupa lo mismo tengas los menús como los tengas, y siempre en puntos
    /// enteros de la pantalla: así las letras no salen borrosas.
    #[test]
    fn it_takes_the_same_room_whatever_your_menus_are() {
        for (screen, wanted) in [([1920, 1080], 3), ([2560, 1440], 5), ([1366, 768], 2), ([3840, 2160], 7), ([800, 600], 2)] {
            let auto = (screen[0] / 320).min(screen[1] / 240) as i32;
            for offset in -4..=0 {
                let yours = (auto + offset).max(1) as f32;
                let java = Java::new(screen, offset, 0, true);
                assert_eq!(((java.scale * yours).round() as i32, java.dots as i32), (wanted, wanted), "{screen:?} {offset}");
            }
        }
        assert_eq!(Java::new([1920, 1080], -2, 1, true).scale, 2.0);
        assert!(Java::new([640, 480], 0, -1, true).scale > 0.0);
    }

    fn walk<'a>(j: &'a Json, see: &mut dyn FnMut(&'a str, &'a Json)) {
        match j {
            Json::Array(a) => a.iter().for_each(|j| walk(j, see)),
            Json::Object(o) => o.iter().for_each(|(k, v)| {
                see(k, v);
                walk(v, see);
            }),
            _ => {}
        }
    }

    /// Todo lo que se nombra está: las piezas y los dibujos.
    #[test]
    fn everything_named_is_there() {
        for (doll, skin) in [(true, true), (true, false), (false, true)] {
            let look = Look { java: Some(Java { scale: 1.5, dots: 1, doll }), skin: skin.then(|| Worn(Skin::default())) };
            let all = files(&look);
            assert_eq!(all.iter().filter(|f| f.0.contains("/yo_")).count(), if doll && skin { 4 } else { 0 });
            let j: Json = serde_json::from_slice(&all[0].1).unwrap();
            let (mut pieces, mut pictures, mut does) = (Vec::new(), Vec::new(), Vec::new());
            walk(&j, &mut |k, v| {
                if let Some((_, base)) = k.split_once("@start.lex_").or_else(|| v.as_str()?.split_once("@start.lex_")) {
                    pieces.push(format!("lex_{base}"));
                }
                if let Some(p) = v.as_str().filter(|p| p.starts_with(FOLDER)) {
                    pictures.push(p.to_string());
                }
                if k == "$pressed_button_name" {
                    does.push(v.as_str().unwrap().to_string());
                }
            });
            for p in &pieces {
                assert!(j.as_object().unwrap().keys().any(|k| k.split('@').next() == Some(p)), "falta {p}");
            }
            for p in &pictures {
                assert!(all.iter().any(|f| f.0 == format!("{p}.png")), "falta {p}");
            }
            for id in ["$play_button_target", "button.menu_servers", "button.menu_settings", "button.menu_exit", "button.menu_realms", "button.signin"] {
                assert!(does.iter().any(|d| d == id), "falta {id}");
            }
            assert_eq!(does.iter().any(|d| d == "button.to_profile_screen"), doll);
        }
    }

    /// Con el inicio del juego solo se cambia tu personaje, y cada dibujo que pasa cae
    /// dentro de su imagen.
    #[test]
    fn your_skin_is_there_in_either() {
        assert!(files(&Look::default()).is_empty());
        for java in [None, Some(Java { scale: 1.5, dots: 2, doll: true })] {
            let all = files(&Look { java, skin: Some(Worn(Skin::default())) });
            let j: Json = serde_json::from_slice(&all[0].1).unwrap();
            assert_eq!(j.get("start_screen_content").is_some(), java.is_some());
            assert_eq!(j.get("skin_viewer_panel").is_some(), java.is_none());
            let mut seen = 0;
            walk(&j, &mut |k, v| {
                if k.starts_with("piece_") {
                    let picture = Image::decode(&all.iter().find(|f| f.0 == format!("{}.png", v["texture"].as_str().unwrap())).unwrap().1).unwrap();
                    seen += 1;
                    let Some(moves) = v["uv"].as_str() else { return };
                    let (moves, size) = (&j[moves.trim_start_matches("@start.")], [&v["uv_size"][0], &v["uv_size"][1]].map(|n| n.as_u64().unwrap() as usize));
                    assert_eq!((picture.w, picture.h), (size[0] * moves["frame_count"].as_u64().unwrap() as usize, size[1]));
                    assert!(picture.w <= 16384 && moves["frame_step"] == size[0]);
                }
            });
            assert_eq!(seen, 4);
        }
        // Otra skin es otro paquete, y la misma no.
        let print = |s: Skin| format!("{:?}", Look { java: None, skin: Some(Worn(s)) });
        let mut other = Skin::default();
        other.picture.px[9][0] ^= 1;
        assert_eq!(print(Skin::default()), print(Skin::default()));
        assert_ne!(print(Skin::default()), print(other));
        assert!(print(Skin::default()).len() < 120);
    }

    #[test]
    fn buttons_have_light_above_and_shadow_below() {
        for on in [false, true] {
            let i = face(WIDE, on);
            let row = |y: usize| (2..WIDE - 2).map(|x| i.get(x, y)[1] as u32).sum::<u32>() / (WIDE as u32 - 4);
            assert!(row(1) > row(9) + 30 && row(9) > row(17) + 20, "{} {} {}", row(1), row(9), row(17));
            assert!(i.px.iter().all(|p| p[3] == 255));
        }
        for art in [&MAIL, &SHOP, &HEAD] {
            assert!(art.iter().all(|r| r.len() == 12));
            assert_ne!(icon(art, false), face(TALL, false));
        }
    }
}
