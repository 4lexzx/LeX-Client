//! Lo que llevas en la mano: más grande o más pequeño, y más separado, más alto
//! o más lejos en primera persona. Lo que toca en cada momento lo dice el
//! cliente; sin él, todo queda como lo trae el paquete.

use lex_core::channel::{self, DOLL, ask, value};
use serde_json::{Map, Value as Json, json};

use crate::build::{Files, list, table, text};

const NAME: &str = "animation.lex.mano";
/// Los dos lados, con sus huesos y la consulta que dice si lleva algo.
const SIDES: [(&str, &str, &str, u32); 2] = [
    ("rightArm", "rightItem", "query.is_item_equipped('main_hand')", value::HAND_RIGHT),
    ("leftArm", "leftItem", "query.is_item_equipped('off_hand')", value::HAND_LEFT),
];

pub fn add(files: &mut Files, d: &mut Json) {
    // Los huesos se buscan sin mirar mayúsculas: valen los de cualquier paquete.
    let mut bones = Map::new();
    let (mut zero, mut asks) = (String::new(), String::new());
    for (side, (arm, item, held, which)) in SIDES.into_iter().enumerate() {
        let name = |i: usize| format!("variable.lex_hand{}", side * 4 + i);
        let get = |which: u32, part: usize| ask(channel::VALUE, &[&which.to_string(), &part.to_string()]);
        bones.insert(item.into(), json!({ "scale": name(0) }));
        // El brazo solo se mueve si lleva algo, y nunca visto desde fuera.
        bones.insert(arm.into(), json!({ "position": [name(1), name(2), name(3)] }));
        zero += &format!("{} = 1; {} = 0; {} = 0; {} = 0; ", name(0), name(1), name(2), name(3));
        let first = "(variable.is_first_person ?? 0)";
        asks += &format!("temp.lex_h = {first} ? {} : {}; {} = temp.lex_h > 0 ? temp.lex_h - 1 : 1; ", get(which, 0), get(value::HAND_OUT, side), name(0));
        let moves: Vec<String> = (1..4).map(|i| format!("temp.lex_h = {}; {} = temp.lex_h > 0 ? temp.lex_h - {} : 0;", get(which, i), name(i), 1.0 + value::HAND_ZERO)).collect();
        let still: Vec<String> = (1..4).map(|i| format!("{} = 0;", name(i))).collect();
        asks += &format!("{first} && {held} ? {{ {} }} : {{ {} }}; ", moves.join(" "), still.join(" "));
    }
    files.insert(
        "animations/lex_mano.animation.json".into(),
        text(&json!({ "format_version": "1.8.0", "animations": { NAME: { "loop": true, "bones": bones } } })),
    );
    table(d, "animations").insert("lex_mano".into(), json!(NAME));
    list(&mut d["scripts"], "initialize").push(json!(zero.trim_end()));
    list(&mut d["scripts"], "pre_animation").push(json!(format!("variable.lex_me && !{DOLL} ? {{ {} }};", asks.trim_end())));
    list(&mut d["scripts"], "animate").push(json!({ "lex_mano": format!("variable.lex_me && !{DOLL}") }));
}
