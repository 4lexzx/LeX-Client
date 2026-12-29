//! Lo que se ve sobre cada jugador y no es un cosmético: sus corazones, la caja
//! en la que se le puede golpear y el color con el que brilla al recibir uno.

use std::collections::HashMap;

use lex_core::channel::{self, DOLL, PER_LINE, ask, value};
use serde_json::{Map, Value as Json, json};

use crate::Image;
use crate::build::{Files, list, table, text};
use crate::icons::Source;
use crate::source::{Layer, Vanilla, loose};

/// Lo que mide un bloque en unidades del modelo de un jugador.
const BLOCK: f32 = 16.0 / 0.9375;

/// El letrero de vida, en píxeles del juego: lo que ocupan diez corazones.
const PLATE: [usize; 2] = [81, 11];
/// Lo que mide en bloques cada píxel suyo, y a qué altura va su centro: justo
/// encima del nombre, que va de 2,26 a 2,54, y con un poco de aire.
const PLATE_PIXEL: f32 = 0.018;
const PLATE_AT: f32 = 2.64;
/// Un nombre de varias líneas crece por arriba y por abajo: lo que sube cada una.
const PLATE_LINE: f32 = 0.1375;
/// Desde más lejos no se podría leer.
const PLATE_FAR: f32 = 40.0;
/// Con el material de LeX, casi transparente quiere decir que se ve igual de día
/// que de noche.
const GLOWS: u8 = 4;

/// Dibujos del letrero: de 0 a 20 en corazones; luego, de 0 a 40 en número y
/// otra vez de 0 a 40 si la vida es calculada.
const ROWS: usize = 21;
const NUMBERS: usize = 41;

/// La caja de un jugador, en bloques, y a qué altura tiene los ojos.
const WIDE: f32 = 0.6;
const TALL: f32 = 1.8;
const EYES: f32 = 1.62;
const BOX_FAR: f32 = 64.0;
/// Lo que ocupan 2,5 píxeles a un bloque de distancia, como en Java, en una
/// pantalla de 1080 con 90 grados. El cliente dice lo exacto.
const LINE: f32 = 0.0046;
/// Lo que mira cada uno, en bloques.
const LOOK: f32 = 2.0;

fn units(blocks: f32) -> f32 {
    (blocks * BLOCK * 1000.0).round() / 1000.0
}

/// Un valor de los módulos, o el de fábrica sin el cliente.
fn given(what: u32, i: u32, or: f32) -> String {
    let v = ask(channel::VALUE, &[&what.to_string(), &i.to_string()]);
    format!("({v} > 0 ? {v} - 1 : {or:.4})")
}

/// Pinta una imagen encima de otra respetando lo transparente.
fn over(to: &mut Image, from: &Image, at: [usize; 2]) {
    for y in 0..from.h.min(to.h.saturating_sub(at[1])) {
        for x in 0..from.w.min(to.w.saturating_sub(at[0])) {
            let c = from.get(x, y);
            if c[3] >= 100 {
                to.set(at[0] + x, at[1] + y, c);
            }
        }
    }
}

/// Las letras del juego: cada una en su cuadro y lo que ocupa de ancho.
struct Letters {
    sheet: Image,
}

impl Letters {
    fn cell(&self, c: char) -> Option<(Image, usize)> {
        let side = self.sheet.w / 16;
        let (cx, cy) = (c as usize % 16 * side, c as usize / 16 * side);
        if !c.is_ascii() || side == 0 || cy + side > self.sheet.h {
            return None;
        }
        let mut cell = Image::new(side, side);
        for y in 0..side {
            for x in 0..side {
                cell.set(x, y, self.sheet.get(cx + x, cy + y));
            }
        }
        let last = (0..side).rev().find(|x| (0..side).any(|y| cell.get(*x, y)[3] >= 100))?;
        // En octavos de cuadro, que es como las mide el juego.
        Some((cell, (last + 1) * 8 / side.max(8) + usize::from((last + 1) * 8 % side.max(8) != 0)))
    }

    /// Escribe con la sombra del juego y devuelve dónde acaba.
    fn write(&self, to: &mut Image, text: &str, mut x: usize, y: usize, k: usize) -> usize {
        for c in text.chars() {
            let Some((cell, wide)) = self.cell(c) else { continue };
            let mut cell = cell.resize(8 * k, 8 * k);
            let mut shade = cell.clone();
            for p in &mut cell.px {
                *p = [255, 255, 255, p[3]];
            }
            for p in &mut shade.px {
                *p = [62, 62, 62, p[3]];
            }
            over(to, &shade, [x + k, y + k]);
            over(to, &cell, [x, y]);
            x += (wide + 1) * k;
        }
        x
    }

    fn width(&self, text: &str) -> usize {
        text.chars().filter_map(|c| self.cell(c)).map(|c| c.1 + 1).sum()
    }
}

/// Los dibujos del letrero, con los corazones y las letras que se estén usando.
fn plates(source: &Source) -> Option<Vec<Image>> {
    let heart = |name: &str| source.image(&format!("textures/ui/{name}"));
    let (back, full, half) = (heart("heart_background")?, heart("heart")?, heart("heart_half")?);
    let letters = Letters { sheet: source.image("font/default8")? };
    // Con un paquete de más detalle, el letrero también lo tiene.
    let k = ((full.w + 4) / 9).clamp(1, 4);
    let [back, full, half] = [back, full, half].map(|i| i.resize(9 * k, 9 * k));
    let blank = || Image::new(PLATE[0] * k, PLATE[1] * k);
    let mut out = Vec::with_capacity(ROWS + 2 * NUMBERS);
    for health in 0..ROWS {
        let mut i = blank();
        for h in 0..10 {
            let at = [h * 8 * k, k];
            over(&mut i, &back, at);
            match health.saturating_sub(h * 2) {
                0 => {}
                1 => over(&mut i, &half, at),
                _ => over(&mut i, &full, at),
            }
        }
        out.push(i);
    }
    for sign in ["", "~"] {
        for health in 0..NUMBERS {
            let mut i = blank();
            let number = format!("{sign}{health}");
            // El número, un píxel de hueco y el corazón, todo centrado.
            let all = letters.width(&number) + 1 + 9;
            let x = letters.write(&mut i, &number, (PLATE[0] - all.min(PLATE[0])) / 2 * k, 2 * k, k);
            over(&mut i, &back, [x + k, k]);
            over(&mut i, &full, [x + k, k]);
            out.push(i);
        }
    }
    for i in &mut out {
        for p in &mut i.px {
            *p = if p[3] >= 100 { [p[0], p[1], p[2], GLOWS] } else { [0; 4] };
        }
    }
    Some(out)
}

/// Corazones encima de cada jugador.
pub fn hearts(files: &mut Files, d: &mut Json, source: &Source) -> bool {
    let Some(all) = plates(source) else { return false };
    let (w, h) = (all[0].w, all[0].h);
    let size = [units(PLATE[0] as f32 * PLATE_PIXEL), units(PLATE[1] as f32 * PLATE_PIXEL)];
    let at = units(PLATE_AT);
    let mut names = Vec::new();
    for (i, image) in all.iter().enumerate() {
        files.insert(format!("textures/lex/vida_{i}.png"), image.png());
        table(d, "textures").insert(format!("lex_vida_{i}"), json!(format!("textures/lex/vida_{i}")));
        names.push(format!("Texture.lex_vida_{i}"));
    }
    files.insert(
        "models/entity/lex_vida.geo.json".into(),
        text(&json!({ "format_version": "1.12.0", "minecraft:geometry": [{
            "description": { "identifier": "geometry.lex.vida", "texture_width": w, "texture_height": h, "visible_bounds_width": 4, "visible_bounds_height": 5, "visible_bounds_offset": [0, 1.5, 0] },
            "bones": [{ "name": "lexVida", "pivot": [0, at, 0], "cubes": [{ "origin": [-size[0] / 2.0, at - size[1] / 2.0, 0], "size": [size[0], size[1], 0], "uv": { "north": { "uv": [0, 0], "uv_size": [w, h] } } }] }],
        }] })),
    );
    files.insert(
        "animations/lex_vida.animation.json".into(),
        text(&json!({ "format_version": "1.8.0", "animations": { "animation.lex.vida": { "loop": true, "bones": { "lexVida": {
            // Hacia donde está la cámara, igual que el nombre que lleva debajo.
            "rotation": ["query.rotation_to_camera(0)", "query.rotation_to_camera(1) - query.body_y_rotation", 0],
            "position": [0, format!("variable.lex_up - query.is_sneaking * {:.3}", units(0.3)), 0],
        } } } } })),
    );
    files.insert(
        "render_controllers/lex_vida.render_controllers.json".into(),
        text(&json!({ "format_version": "1.8.0", "render_controllers": { "controller.render.lex.vida": {
            "arrays": { "textures": { "Array.lex_vida": names } },
            "geometry": "Geometry.lex_vida",
            "materials": [{ "*": "Material.lex" }],
            "textures": ["Array.lex_vida[variable.lex_hp]"],
            // Al recibir un golpe se tiñe el jugador, no su letrero.
            "is_hurt_color": untouched(), "on_fire_color": untouched(),
        } } })),
    );
    table(d, "geometry").insert("lex_vida".into(), json!("geometry.lex.vida"));
    table(d, "animations").insert("lex_vida".into(), json!("animation.lex.vida"));
    list(&mut d["scripts"], "animate").push(json!({ "lex_vida": "variable.lex_plate > 0" }));
    list(d, "render_controllers").push(json!({ "controller.render.lex.vida": "variable.lex_plate > 0" }));
    list(&mut d["scripts"], "initialize").push(json!("variable.lex_hp = 0; variable.lex_up = 0;"));
    let style = ask(channel::VALUE, &[&value::SWITCH.to_string(), "2"]);
    list(&mut d["scripts"], "pre_animation").push(json!(format!(
        "!{DOLL} && variable.lex_plate > 0 ? {{ query.distance_from_camera > {PLATE_FAR:.1} ? {{ variable.lex_plate = 0; }}; temp.lex_l = math.floor(variable.lex_plate / {PER_LINE}); variable.lex_plate = variable.lex_plate - temp.lex_l * {PER_LINE}; variable.lex_up = temp.lex_l * {:.3}; temp.lex_h = variable.lex_plate - (variable.lex_plate > 100.5 ? 101 : 1); variable.lex_hp = {style} > 1.5 ? math.clamp(temp.lex_h, 0, {}) + (variable.lex_plate > 100.5 ? {} : {ROWS}) : math.clamp(temp.lex_h, 0, {}); }};",
        units(PLATE_LINE),
        NUMBERS - 1,
        ROWS + NUMBERS,
        ROWS - 1,
    )));
    true
}

/// Un color que no tiñe nada.
fn untouched() -> Json {
    json!({ "r": 0, "g": 0, "b": 0, "a": 0 })
}

/// La caja de golpe de cada jugador, como la de F3+B en Java: blanca, con una
/// raya roja a la altura de los ojos y otra azul hacia donde mira.
pub fn boxes(files: &mut Files, d: &mut Json) {
    let (half, tall, eyes) = (units(WIDE / 2.0), units(TALL), units(EYES));
    let whole = |c: [f32; 3], size: [f32; 3]| json!({ "origin": [c[0] - size[0] / 2.0, c[1] - size[1] / 2.0, c[2] - size[2] / 2.0], "size": size, "uv": [0, 0] });
    // Cada arista mide una unidad de grueso y se estrecha según lo lejos que esté.
    let mut edges = vec![json!({ "name": "lexCaja", "pivot": [0, 0, 0] }), json!({ "name": "lexCajaAlto", "parent": "lexCaja", "pivot": [0, 0, 0] })];
    let mut marks = vec![json!({ "name": "lexCaja", "pivot": [0, 0, 0] }), json!({ "name": "lexCajaOjos", "parent": "lexCaja", "pivot": [0, 0, 0] })];
    let (mut moves, mut looks) = (Map::new(), Map::new());
    let thin = "variable.lex_bt";
    // Va con el mundo y no con el cuerpo. Solo en una de las dos animaciones: las
    // que mueven el mismo hueso se suman.
    moves.insert("lexCaja".into(), json!({ "rotation": [0, "-query.body_y_rotation", 0] }));
    moves.insert("lexCajaAlto".into(), json!({ "position": [0, format!("(variable.lex_bv - 1) * {tall:.3}"), 0] }));
    looks.insert("lexCajaOjos".into(), json!({ "position": [0, format!("variable.lex_be - {eyes:.3}"), 0] }));
    let mut n = 0;
    let mut line = |bones: &mut Vec<Json>, moves: &mut Map<String, Json>, parent: &str, center: [f32; 3], along: usize, long: f32, scale: Json| {
        let name = format!("lexCaja{n}");
        n += 1;
        let mut size = [1.0; 3];
        size[along] = long;
        bones.push(json!({ "name": name, "parent": parent, "pivot": center, "cubes": [whole(center, size)] }));
        moves.insert(name, json!({ "scale": scale }));
    };
    for s in [-1.0, 1.0] {
        for (parent, y) in [("lexCaja", 0.0), ("lexCajaAlto", tall)] {
            line(&mut edges, &mut moves, parent, [0.0, y, s * half], 0, half * 2.0, json!(["1", thin, thin]));
            line(&mut edges, &mut moves, parent, [s * half, y, 0.0], 2, half * 2.0, json!([thin, thin, "1"]));
        }
        line(&mut marks, &mut looks, "lexCajaOjos", [0.0, eyes, s * half], 0, half * 2.0, json!(["1", thin, thin]));
        line(&mut marks, &mut looks, "lexCajaOjos", [s * half, eyes, 0.0], 2, half * 2.0, json!([thin, thin, "1"]));
        for t in [-1.0, 1.0] {
            // Las verticales crecen desde el suelo.
            let name = format!("lexCajaV{}{}", if s < 0.0 { "a" } else { "b" }, if t < 0.0 { "a" } else { "b" });
            edges.push(json!({ "name": name, "parent": "lexCaja", "pivot": [s * half, 0, t * half], "cubes": [whole([s * half, tall / 2.0, t * half], [1.0, tall, 1.0])] }));
            moves.insert(name, json!({ "scale": [thin, "variable.lex_bv", thin] }));
        }
    }
    let long = units(LOOK);
    let shape = |id: &str, bones: Vec<Json>| json!({ "description": { "identifier": id, "texture_width": 16, "texture_height": 16, "visible_bounds_width": 5, "visible_bounds_height": 5, "visible_bounds_offset": [0, 1.5, 0] }, "bones": bones });
    let look = vec![json!({ "name": "lexMira", "pivot": [0, eyes, 0], "cubes": [whole([0.0, eyes, -long / 2.0], [1.0, 1.0, long])] })];
    files.insert("models/entity/lex_caja.geo.json".into(), text(&json!({ "format_version": "1.12.0", "minecraft:geometry": [shape("geometry.lex.caja", edges), shape("geometry.lex.caja_ojos", marks), shape("geometry.lex.caja_mira", look)] })));
    files.insert(
        "animations/lex_caja.animation.json".into(),
        text(&json!({ "format_version": "1.8.0", "animations": {
            "animation.lex.caja": { "loop": true, "bones": moves },
            "animation.lex.caja_ojos": { "loop": true, "bones": looks },
            "animation.lex.caja_mira": { "loop": true, "bones": { "lexMira": {
                "position": [0, format!("variable.lex_be - {eyes:.3}"), 0],
                // La cabeza de verdad: tras un golpe, lo que mira el cuerpo se queda atrás.
                "rotation": ["query.head_x_rotation(0)", "query.head_y_rotation(0) - query.body_y_rotation", 0],
                "scale": [thin, thin, "1"],
            } } },
        } })),
    );
    let mut controllers = Map::new();
    for (key, color) in [("caja", [255, 255, 255]), ("caja_ojos", [255, 0, 0]), ("caja_mira", [0, 0, 255])] {
        let mut dot = Image::new(16, 16);
        dot.px.fill([color[0], color[1], color[2], GLOWS]);
        files.insert(format!("textures/lex/{key}.png"), dot.png());
        let name = format!("lex_{key}");
        table(d, "textures").insert(name.clone(), json!(format!("textures/lex/{key}")));
        table(d, "geometry").insert(name.clone(), json!(format!("geometry.lex.{key}")));
        table(d, "animations").insert(name.clone(), json!(format!("animation.lex.{key}")));
        let mut c = json!({ "geometry": format!("Geometry.{name}"), "materials": [{ "*": "Material.lex" }], "textures": [format!("Texture.{name}")] });
        // Un golpe tampoco cambia el color de la caja.
        let own = if key == "caja" { json!({ "r": given(value::HITBOX, 0, 1.0), "g": given(value::HITBOX, 1, 1.0), "b": given(value::HITBOX, 2, 1.0), "a": 1 }) } else { untouched() };
        for when in ["overlay_color", "is_hurt_color", "on_fire_color"] {
            c[when] = own.clone();
        }
        controllers.insert(format!("controller.render.lex.{key}"), c);
        let shown = match key {
            "caja" => "variable.lex_box".to_string(),
            "caja_ojos" => "variable.lex_box && variable.lex_box_eyes".into(),
            _ => "variable.lex_box && variable.lex_box_look".into(),
        };
        list(&mut d["scripts"], "animate").push(json!({ name: shown.clone() }));
        list(d, "render_controllers").push(json!({ format!("controller.render.lex.{key}"): shown }));
    }
    files.insert("render_controllers/lex_caja.render_controllers.json".into(), text(&json!({ "format_version": "1.8.0", "render_controllers": controllers })));

    let how = |i: u32| ask(channel::VALUE, &[&value::HITBOX_HOW.to_string(), &i.to_string()]);
    let on = ask(channel::VALUE, &[&value::HITBOX.to_string(), "0"]);
    list(&mut d["scripts"], "initialize").push(json!("variable.lex_box = 0; variable.lex_box_eyes = 0; variable.lex_box_look = 0; variable.lex_bt = 0; variable.lex_bv = 1; variable.lex_be = 0;"));
    list(&mut d["scripts"], "pre_animation").push(json!(format!(
        "variable.lex_box = {DOLL} ? 0 : (!(variable.is_first_person ?? 0) && !(variable.map_face_icon ?? 0) && query.is_alive && (variable.lex_me ? {} > 1.5 : ({on} > 0 && !query.is_invisible)) && query.distance_from_camera < {BOX_FAR:.1});",
        how(0),
    )));
    // De pie, agachado, tumbado (nadando, planeando o a gatas) o durmiendo.
    list(&mut d["scripts"], "pre_animation").push(json!(format!(
        "variable.lex_box ? {{ variable.lex_box_eyes = {} > 1.5; variable.lex_box_look = {} > 1.5; temp.lex_low = query.is_swimming || query.is_gliding || query.is_crawling; \
         variable.lex_bv = query.is_sleeping ? {:.4} : (temp.lex_low ? {:.4} : (query.is_sneaking ? {:.4} : 1)); \
         variable.lex_be = query.is_sleeping ? {:.3} : (temp.lex_low ? {:.3} : (query.is_sneaking ? {:.3} : {eyes:.3})); \
         variable.lex_bt = math.clamp(query.distance_from_camera * {}, 0.006, 0.4) * {BLOCK:.3}; }};",
        how(1),
        how(2),
        0.2 / TALL,
        0.6 / TALL,
        1.5 / TALL,
        units(0.2),
        units(0.4),
        units(1.27),
        given(value::HITBOX_HOW, 3, LINE),
    )));
}

/// Todos los controles de dibujo que hay ahora, cada uno como lo define el
/// paquete de más arriba.
fn controllers(layers: &[Layer], vanilla: &Vanilla) -> HashMap<String, Json> {
    let mut out = HashMap::new();
    let mut add = |bytes: &[u8]| {
        if let Some(Json::Object(all)) = loose(bytes).map(|mut j| j["render_controllers"].take()) {
            for (name, c) in all {
                out.entry(name).or_insert(c);
            }
        }
    };
    for l in layers.iter().filter(|l| l.id != crate::build::ID) {
        l.every("render_controllers").iter().for_each(|b| add(b));
    }
    vanilla.folder("render_controllers").iter().for_each(|b| add(b));
    out
}

/// Con qué controles se dibuja una armadura puesta.
fn armor(layers: &[Layer], vanilla: &Vanilla) -> Vec<String> {
    const PIECES: [&[u8]; 4] = [b"_helmet\"", b"_chestplate\"", b"_leggings\"", b"_boots\""];
    let mut out = Vec::new();
    let mut look = |bytes: &[u8]| {
        if !PIECES.iter().any(|p| memchr::memmem::find(bytes, p).is_some()) {
            return;
        }
        let Some(j) = loose(bytes) else { return };
        for c in j["minecraft:attachable"]["description"]["render_controllers"].as_array().into_iter().flatten() {
            let names: Vec<String> = c.as_str().map(|s| vec![s.to_string()]).or_else(|| Some(c.as_object()?.keys().cloned().collect())).unwrap_or_default();
            for n in names {
                if !out.contains(&n) {
                    out.push(n);
                }
            }
        }
    };
    for l in layers.iter().filter(|l| l.id != crate::build::ID) {
        l.every("attachables").iter().for_each(|b| look(b));
    }
    vanilla.folder("attachables").iter().for_each(|b| look(b));
    out
}

/// Lo que hace una fórmula antes de dar su resultado: algunos paquetes
/// aprovechan el color de golpe para saber que hubo uno.
fn before(formula: &Json) -> String {
    let Some(f) = formula.as_str().map(str::trim) else { return String::new() };
    match f.rfind("return ") {
        Some(at) => f[..at].to_string(),
        None if f.contains(';') => f.to_string(),
        None => String::new(),
    }
}

/// El color de golpe elegido en lugar del rojo. Lo que un paquete no quiere
/// teñir se queda sin teñir, y si lo va apagando poco a poco, también.
pub fn hurt(old: &Json) -> Option<Json> {
    if old["a"].as_f64() == Some(0.0) {
        return None;
    }
    let mine = |i: u32, or: f32| given(value::HIT, i, or);
    let wrap = |i: usize, key: &str, or: f32| {
        let first = before(&old[key]);
        let v = mine(i as u32, or);
        if first.is_empty() { v } else { format!("{first}return {v};") }
    };
    // Los que se apagan van de medio a nada.
    let strength = ask(channel::VALUE, &[&value::HIT.to_string(), "3"]);
    let a = match &old["a"] {
        Json::String(s) if !s.contains(';') => format!("({strength} > 0 ? ({strength} - 1) * math.clamp(({s}) * 2, 0, 1) : ({s}))"),
        Json::Number(n) => given(value::HIT, 3, n.as_f64().unwrap_or(0.6) as f32),
        _ => mine(3, 0.6),
    };
    Some(json!({ "r": wrap(0, "r", 1.0), "g": wrap(1, "g", 0.0), "b": wrap(2, "b", 0.0), "a": a }))
}

/// El brillo del golpe con tu color, en el cuerpo y en la armadura. Va antes que
/// lo nuestro: así lo que se tiñe es solo lo que ya traía el jugador.
pub fn glow(files: &mut Files, d: &Json, layers: &[Layer], vanilla: &Vanilla) {
    let all = controllers(layers, vanilla);
    let mut names: Vec<String> = d["render_controllers"].as_array().into_iter().flatten().filter_map(|c| c.as_str().map(str::to_string).or_else(|| c.as_object()?.keys().next().cloned())).collect();
    names.extend(armor(layers, vanilla));
    let mut out = Map::new();
    for name in names {
        if let Some(mut c) = all.get(&name).cloned()
            && let Some(color) = hurt(&c["is_hurt_color"])
        {
            c["is_hurt_color"] = color;
            out.insert(name, c);
        }
    }
    files.insert("render_controllers/lex_golpe.render_controllers.json".into(), text(&json!({ "format_version": "1.8.0", "render_controllers": out })));
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hit_color_keeps_what_the_pack_did() {
        // Un paquete que apunta el golpe y lo va apagando.
        let old = json!({ "r": "v.tsrqrd=1;return 1;", "g": 0, "b": 0, "a": "Math.lerp(0.5,0,v.x)" });
        let new = hurt(&old).unwrap();
        let r = new["r"].as_str().unwrap();
        assert!(r.starts_with("v.tsrqrd=1;return (query.approx_eq(") && r.ends_with(" : 1.0000);"), "{r}");
        assert!(new["a"].as_str().unwrap().contains("math.clamp((Math.lerp(0.5,0,v.x)) * 2, 0, 1)"));
        // El que no quería teñirse sigue sin hacerlo; el que no decía nada, sí.
        assert!(hurt(&json!({ "r": "v.tsrqrd=1;", "g": 0, "b": 0, "a": 0 })).is_none());
        assert!(hurt(&Json::Null).is_some());
    }

    /// Con el juego de verdad, si está instalado en este PC.
    #[test]
    fn hearts_come_from_the_game() {
        let Some(game) = crate::Game::find() else { return };
        let vanilla = game.vanilla();
        let all = plates(&Source::new(&[], &vanilla)).expect("faltan los corazones o las letras");
        assert_eq!(all.len(), ROWS + 2 * NUMBERS);
        assert!(all.iter().all(|i| [i.w, i.h] == PLATE && i.px.iter().all(|p| p[3] == 0 || p[3] == GLOWS)));
        // Cada uno se distingue del anterior.
        assert!(all.windows(2).all(|w| w[0] != w[1]));
        let red = |i: &Image| i.px.iter().filter(|p| p[0] > 200 && p[1] < 60 && p[3] > 0).count();
        assert_eq!(red(&all[0]), 0);
        assert!(red(&all[20]) > red(&all[19]) && red(&all[19]) > red(&all[10]));
    }

    #[test]
    fn the_player_and_its_armor_glow() {
        let Some(game) = crate::Game::find() else { return };
        let vanilla = game.vanilla();
        let base: Json = loose(&vanilla.read("entity/player.entity.json").unwrap()).unwrap();
        let mut files = Files::new();
        glow(&mut files, &base["minecraft:client_entity"]["description"], &[], &vanilla);
        let j: Json = serde_json::from_slice(&files["render_controllers/lex_golpe.render_controllers.json"]).unwrap();
        let all = j["render_controllers"].as_object().unwrap();
        assert!(all.contains_key("controller.render.player.third_person"), "{:?}", all.keys());
        assert!(all.keys().any(|k| k.contains("armor")), "{:?}", all.keys());
        assert!(all.values().all(|c| c["is_hurt_color"]["a"].is_string() && c["geometry"].is_string()));
    }
}
