//! El chat como en Java, colocado para el celular: los mensajes salen a la
//! izquierda, justo encima del mando de moverse, y al abrirlo queda abajo con su
//! historial, la línea de escribir y dos botones que se aciertan con el dedo.

use lex_pack::Vanilla;
use lex_pack::source::loose;
use serde_json::{Value as Json, json};

const WIDE: i32 = 250;
const LINES: i32 = 6;
/// Segundos que un mensaje se queda antes de irse.
const STAY: f32 = 7.0;
const BACK: f32 = 0.08;
/// Hay servidores que mandan por el chat datos para sus propios paneles. Se reconocen por
/// estos trozos, y no se leen.
const INNER: [&str; 2] = ["cc_card", "textures/ui/"];
/// Alto del historial y de la línea de escribir.
const TALL: i32 = 120;
const BAR: i32 = 24;

pub fn files(vanilla: &Vanilla) -> [(String, Vec<u8>); 2] {
    // Volver atrás una vez cierra el chat: la caja de escribir no se queda con ella.
    let keys = vanilla.read("ui/chat_screen.json").and_then(|b| loose(&b)).map(|j| j["text_edit_box@common.text_edit_box"]["button_mappings"].clone());
    let keys = keys.and_then(|k| k.as_array().cloned()).filter(|k| !k.is_empty()).map(|mut k| {
        for m in k.iter_mut().filter(|m| m["from_button_id"] == "button.menu_cancel") {
            m["consume_event"] = json!(false);
        }
        k
    });
    [("ui/hud_screen.json", hud()), ("ui/chat_screen.json", chat(keys))].map(|(name, j)| (name.to_string(), serde_json::to_vec(&j).unwrap_or_default()))
}

/// Lo ha escrito alguien, no es de esos. `text` es la propiedad donde está.
fn readable(text: &str) -> String {
    let parts: Vec<String> = INNER.iter().map(|i| format!("(({text} - '{i}') = {text})")).collect();
    format!("({})", parts.join(" and "))
}

fn hud() -> Json {
    json!({
        "namespace": "hud",
        "anim_chat_txt_wait": { "duration": STAY },
        "anim_chat_bg_wait": { "duration": STAY },
        "anim_chat_bg_alpha": { "from": BACK },
        "chat_grid_item": { "size": ["100%", "100%c"], "controls": [{ "chat_background": {
            "type": "image", "texture": "textures/ui/Black", "alpha": BACK, "size": ["100%", "100%c"], "anims": ["@hud.anim_chat_bg_wait"],
            // Se esconde el texto, no la línea: ahí es donde se sabe qué pone, y sin él la
            // línea se queda sin alto.
            "controls": [{ "chat_text@chat_label": { "anchor_from": "top_left", "anchor_to": "top_left", "offset": [4, 0], "size": ["100% - 8px", "default"], "bindings": [
                { "binding_name": "#chat_text", "binding_name_override": "#text", "binding_type": "collection", "binding_collection_name": "chat_text_grid", "binding_condition": "once" },
                { "binding_type": "view", "source_property_name": readable("#text"), "target_property_name": "#visible" }
            ] } }]
        } }] },
        "chat_panel": {
            // Por debajo de la mitad de la pantalla está el mando de moverse.
            "anchor_from": "bottom_left", "anchor_to": "bottom_left", "offset": [0, "-50%"], "size": [WIDE, "100%c"], "max_size": [WIDE, "50%"],
            "controls": [{ "stack_panel": {
                "type": "stack_panel", "anchor_from": "bottom_left", "anchor_to": "bottom_left",
                "factory": { "name": "chat_item_factory", "max_children_size": LINES, "control_ids": { "chat_item": "chat_item@hud.chat_grid_item" } }
            } }]
        },
        "root_panel": { "modifications": [
            { "array_name": "controls", "control_name": "chat_stack", "operation": "remove" },
            { "array_name": "controls", "operation": "insert_back", "value": [
                // Lo que compartía sitio con el chat se queda arriba.
                { "lex_top_stack": {
                    "type": "stack_panel", "orientation": "vertical", "size": ["40%", "100%"], "anchor_from": "top_left", "anchor_to": "top_left",
                    "controls": [
                        { "paper_doll_padding": { "type": "panel", "size": ["100%", 50], "bindings": [{ "binding_name": "#paper_doll_visible", "binding_name_override": "#visible" }] } },
                        { "non_centered_gui_padding": { "type": "panel", "size": ["100%", 32], "bindings": [{ "binding_name": "#hud_visible_not_centered", "binding_name_override": "#visible", "binding_type": "global" }] } },
                        { "player_position@hud.player_position": {} },
                        { "number_of_days_played@hud.number_of_days_played": {} },
                        { "game_tip@game_tip.game_tip_chat_stack_factory": { "size": ["100%", "100%c"] } }
                    ]
                } },
                { "lex_chat@hud.chat_panel": { "bindings": [{ "binding_name": "#editor_chat_visible", "binding_name_override": "#visible", "binding_condition": "always" }] } }
            ] }
        ] }
    })
}

fn chat(keys: Option<Vec<Json>>) -> Json {
    let cross = |tone: f32| json!({ "type": "image", "texture": "textures/ui/close_X_button", "size": [9, 9], "color": [tone, tone, tone] });
    let mut out = json!({
        "namespace": "chat",
        // Se abre y se cierra al instante, sin oscurecer la partida.
        "chat_screen": { "$screen_animations": [], "$background_animations": [] },
        "chat_background": { "alpha": 0.0 },
        "lex_bar": { "type": "image", "texture": "textures/ui/White", "color": [0.0, 0.0, 0.0], "alpha": 0.5 },
        // Fuera de la vista, pero puesto: sin él, volver atrás deja de cerrar.
        "chat_header": { "offset": [0, -600] },
        "messages_text": { "size": ["100%", "100%c"], "controls": [{ "lex_line": {
            "type": "image", "texture": "textures/ui/Black", "alpha": BACK, "size": ["100%", "100%c"],
            "controls": [{ "text": {
                "type": "label", "color": "$chat_text_color", "shadow": true, "enable_profanity_filter": true, "localize": false, "offset": [4, 0],
                "anchor_from": "top_left", "anchor_to": "top_left", "size": ["100% - 8px", "default"], "text": "#text", "text_tts": "#text_tts",
                "font_type": "$chat_font_type", "font_scale_factor": "$chat_font_scale_factor", "line_padding": "$chat_line_spacing",
                "bindings": [{ "binding_type": "view", "source_property_name": readable("#text"), "target_property_name": "#visible" }]
            } }]
        } }] },
        // Al subir por el historial el cuadro se oscurece: así no se mezcla con lo que
        // hay detrás.
        "lex_past": {
            "type": "image", "texture": "textures/ui/White", "color": [0.05, 0.05, 0.07], "alpha": 0.94, "size": [WIDE, TALL + 2],
            "anchor_from": "bottom_left", "anchor_to": "bottom_left", "offset": [0, -(BAR + 5)],
            "bindings": [{ "binding_type": "view", "source_control_name": "messages_scroll_view", "source_property_name": "(not #scrolled_to_end)", "target_property_name": "#visible" }]
        },
        "messages_scrolling_panel": { "size": [WIDE + 7, TALL], "offset": [0, -(BAR + 6)], "$scroll_size": [3, "100%"], "$scroll_bar_left_padding_size": [2, 0], "$scroll_bar_right_padding_size": [2, 0] },
        "text_edit_box": { "size": ["fill", BAR], "$text_background_default": "chat.lex_bar", "$text_background_hover": "chat.lex_bar" },
        "lex_close@common.button": {
            "$pressed_button_name": "button.menu_exit", "size": [BAR + 8, BAR],
            "controls": [{ "lex_back@chat.lex_bar": {} }, { "default": cross(0.8) }, { "hover": cross(0.8) }, { "pressed": cross(1.0) }]
        },
        "chat_bottom_panel": {
            "size": ["100% - 4px", BAR], "min_size": ["100% - 4px", BAR], "offset": [0, -2],
            "controls": [{ "lex_close@chat.lex_close": {} }, { "text_box@chat.text_edit_box": {} }, { "send_button@chat.send_button": { "size": [44, BAR] } }]
        },
        "commands_panel": { "offset": [2, -(BAR + 4)], "size": ["60%", "100%-50px"] },
        "chat_screen_content": { "type": "panel", "controls": [
            { "lex_past@chat.lex_past": {} },
            { "messages_panel@chat.messages_scrolling_panel": {} },
            { "chat_bottom_panel@chat.chat_bottom_panel": { "layer": 2 } },
            { "chat_top_panel@chat.chat_header": { "layer": 2 } },
            { "autocomplete_commands_panel@chat.commands_panel": { "layer": 4 } },
            { "popup_factory@chat_settings.popup_factory": {} }
        ] }
    });
    if let Some(keys) = keys {
        out["text_edit_box"]["button_mappings"] = Json::Array(keys);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lo que se usa por su nombre existe aquí o es de los que trae el juego.
    #[test]
    fn nothing_points_to_what_does_not_exist() {
        fn names(j: &Json, out: &mut Vec<String>) {
            match j {
                Json::Object(o) => o.iter().for_each(|(k, v)| {
                    out.extend(k.split_once('@').map(|k| k.1.to_string()));
                    names(v, out);
                }),
                Json::Array(a) => a.iter().for_each(|v| names(v, out)),
                _ => {}
            }
        }
        const GAME: [&str; 10] = ["common.button", "chat.text_edit_box", "chat.send_button", "chat.chat_header", "chat.commands_panel", "chat.messages_scrolling_panel", "chat_settings.popup_factory", "chat_label", "hud.player_position", "hud.number_of_days_played"];
        for j in [hud(), chat(None)] {
            let space = j["namespace"].as_str().unwrap().to_string();
            let mut used = Vec::new();
            names(&j, &mut used);
            for name in used.iter().filter(|n| !GAME.contains(&n.as_str()) && !n.starts_with("game_tip.")) {
                let own = name.strip_prefix(&format!("{space}.")).unwrap_or(name);
                assert!(j.as_object().unwrap().keys().any(|k| k.split('@').next() == Some(own)), "{name}");
            }
        }
    }
}
