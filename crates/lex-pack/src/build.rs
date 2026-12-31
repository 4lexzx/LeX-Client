//! El paquete de LeX: se construye sobre el jugador del paquete que lleves (o el
//! del juego) y le añade lo nuestro. Nada de lo que escribe puede dar un error
//! en el juego: cada uno se apunta en su registro en cada fotograma.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use lex_core::channel::{self, DOLL, ask};
use lex_cosmetics::catalog::{self, Slot};
use lex_cosmetics::model::Picture;
use lex_cosmetics::pets::rig::{COUNT, SIZE};
use lex_cosmetics::{capes, motion};
use serde_json::{Map, Value as Json, json};

use crate::icons::Source;
use crate::image::Image;
use crate::source::{Game, Layer, Vanilla, loose};

pub const FOLDER: &str = "LeX_Cosmetics";
pub const ID: &str = "5d1f0b7e-6c1a-4f0e-9a55-1e0c11e47a01";
const MODULE: &str = "5d1f0b7e-6c1a-4f0e-9a55-1e0c11e47a02";
/// Material del juego que recorta lo transparente y deja brillar lo casi transparente: el de
/// los letreros y las cajas de golpe.
pub(crate) const MATERIAL: &str = "spider";
/// El de todos los cosméticos: hace lo mismo y además va pasando por los dibujos de su
/// animación, que van en un solo archivo. Abrir un archivo cuesta mucho más que leerlo.
pub(crate) const FILM: &str = "lex_vivo";
/// Los nuestros, sobre otros del juego: ese, la luz que se suma a lo de detrás y la que lo
/// tiñe. La versión tiene que ir la primera.
const MATERIALS: &str = r#"{"materials":{"version":"1.0.0","lex_vivo:entity_emissive_alpha":{"+defines":["USE_UV_ANIM"]},"lex_luz:breeze_wind_charge":{"+defines":["USE_OVERLAY","USE_COLOR_MASK"],"+samplerStates":[{"samplerIndex":0,"textureFilter":"Bilinear","textureWrap":"Repeat"}]},"lex_velo:breeze_wind":{"+defines":["USE_OVERLAY","USE_COLOR_MASK"],"+samplerStates":[{"samplerIndex":0,"textureFilter":"Bilinear","textureWrap":"Repeat"}]}}}"#;
/// Cuántos dibujos de luz puede llevar como mucho un cosmético.
const LIGHTS: usize = 2;
/// Lo que LeX le añade al jugador, para poder ponerlo sobre otro sin pintar nada.
pub(crate) const OWN: &str = "lex.json";
/// La capa del paquete de debajo, si hubo que corregirla.
pub(crate) const STEADY: &str = "animations/lex_firme.animation.json";

/// Lo que lleva puesto quien juegue sin el cliente dentro.
pub type Wearing = BTreeMap<String, Option<String>>;

pub type Files = BTreeMap<String, Vec<u8>>;

pub(crate) fn text(j: &Json) -> Vec<u8> {
    serde_json::to_vec(j).unwrap_or_default()
}
pub(crate) fn list<'a>(j: &'a mut Json, key: &str) -> &'a mut Vec<Json> {
    if !j[key].is_array() {
        j[key] = json!([]);
    }
    j[key].as_array_mut().unwrap()
}
pub(crate) fn table<'a>(j: &'a mut Json, key: &str) -> &'a mut Map<String, Json> {
    if !j[key].is_object() {
        j[key] = json!({});
    }
    j[key].as_object_mut().unwrap()
}

/// El jugador sobre el que se construye, y con qué nombres de archivo existe en
/// los paquetes de debajo: el nuestro los lleva todos, para ganar siempre.
pub struct Base {
    pub(crate) entity: Json,
    pub(crate) names: Vec<String>,
    /// El paquete del que sale; `None` = el juego.
    pub from: Option<String>,
}

pub fn player(layers: &[Layer], vanilla: &Vanilla) -> Option<Base> {
    someone("minecraft:player", "entity/player.entity.json", layers, vanilla)
}

/// La ficha de alguien, o de algo, tal como la vería el juego.
pub(crate) fn someone(who: &str, file: &str, layers: &[Layer], vanilla: &Vanilla) -> Option<Base> {
    let mut names = vec![file.to_string()];
    let mut best = None;
    for layer in layers.iter().filter(|l| l.id != ID) {
        for folder in &layer.folders {
            let mut files: Vec<PathBuf> = std::fs::read_dir(folder.join("entity")).into_iter().flatten().flatten().map(|e| e.path()).collect();
            files.sort();
            for f in files {
                let Some(bytes) = std::fs::read(&f).ok().filter(|b| memchr::memmem::find(b, who.as_bytes()).is_some()) else { continue };
                let Some(j) = loose(&bytes) else { continue };
                if j["minecraft:client_entity"]["description"]["identifier"] == who {
                    let name = format!("entity/{}", f.file_name()?.to_string_lossy());
                    if !names.contains(&name) {
                        names.push(name);
                    }
                    best.get_or_insert((j, layer.id.clone()));
                }
            }
        }
    }
    let (entity, from) = match best {
        Some((j, id)) => (j, Some(id)),
        None => (loose(&vanilla.read(file)?)?, None),
    };
    Some(Base { entity, names, from })
}

/// Una pieza del paquete por ranura: sus modelos, dibujos, movimientos y cuándo
/// se ve cada uno.
fn slot(files: &mut Files, d: &mut Json, slot: Slot, wearing: &Wearing) {
    let items = catalog::of(slot);
    let n = slot.index();
    // Cuál, a qué altura de su archivo está el dibujo de ahora y cuánto ocupa cada uno.
    let (which, picture, film) = (format!("variable.lex_i{n}"), format!("variable.lex_x{n}"), format!("variable.lex_film{n}"));
    let baked = wearing.get(slot.key()).and_then(|w| w.as_deref()).and_then(|w| catalog::find(slot, w));

    // Pintar es lo más lento: cada uno en su hilo.
    let built: Vec<(catalog::Built, Vec<u8>)> = lex_cosmetics::spread(items.len(), |i| {
        let b = items[i].build();
        let film = png(&b.sheet.film());
        (b, film)
    });

    // Las primeras pueden compartir la forma y el movimiento; las demás llevan los suyos.
    let alike = items.iter().take_while(|i| i.shares_model()).count();
    let (mut geometry, mut shapes, mut textures, mut moves) = (Vec::new(), Vec::new(), Vec::new(), Map::new());
    let mut states = Map::new();
    let mut out_of_rest = Vec::new();
    let mut accounts = Vec::new();
    for (i, (item, (b, film))) in items.iter().zip(&built).enumerate() {
        if !b.model.before.is_empty() {
            accounts.push(format!("{which} == {} ? {{ {} }};", i + 1, b.model.before.join(" ")));
        }
        let shared = item.shares_model();
        let key = if shared { slot.key().to_string() } else { item.key() };
        if !shared || i == 0 {
            shapes.push(b.model.geometry(&format!("geometry.lex.{key}"), &b.sheet));
            table(d, "geometry").insert(format!("lex_{key}"), json!(format!("geometry.lex.{key}")));
            moves.insert(format!("animation.lex.{key}"), json!({ "loop": true, "bones": b.model.motions() }));
            table(d, "animations").insert(format!("lex_m_{key}"), json!(format!("animation.lex.{key}")));
        }
        geometry.push(json!(format!("Geometry.lex_{key}")));
        let name = item.key();
        files.insert(format!("textures/lex/{name}.png"), film.clone());
        table(d, "textures").insert(format!("lex_{name}"), json!(format!("textures/lex/{name}")));
        textures.push(json!(format!("Texture.lex_{name}")));
        if !shared {
            out_of_rest.push(json!({ format!("s{}", i + 1): format!("{which} == {}", i + 1) }));
            states.insert(format!("s{}", i + 1), json!({ "animations": [format!("lex_m_{key}")], "transitions": [{ "rest": format!("{which} != {}", i + 1) }] }));
        } else if i == 0 {
            out_of_rest.push(json!({ "on": format!("{which} > 0 && {which} <= {alike}") }));
            states.insert("on".into(), json!({ "animations": [format!("lex_m_{key}")], "transitions": [{ "rest": format!("{which} == 0 || {which} > {alike}") }] }));
        }
    }
    files.insert(format!("models/entity/lex_{}.geo.json", slot.key()), text(&json!({ "format_version": "1.12.0", "minecraft:geometry": shapes })));
    movements(files, d, slot, moves, out_of_rest, states);
    files.insert(
        format!("render_controllers/lex_{}.render_controllers.json", slot.key()),
        text(&json!({ "format_version": "1.8.0", "render_controllers": { format!("controller.render.lex.{}", slot.key()): {
            "arrays": { "geometries": { format!("Array.lex_g{n}"): geometry }, "textures": { format!("Array.lex_t{n}"): textures } },
            "geometry": format!("Array.lex_g{n}[{which} - 1]"),
            "materials": [{ "*": format!("Material.{FILM}") }],
            "textures": [format!("Array.lex_t{n}[{which} - 1]")],
            "uv_anim": { "offset": ["0.0", picture], "scale": ["1.0", film] },
            // Al recibir un golpe, del mismo color que el cuerpo.
            "is_hurt_color": crate::bodies::hurt(&Json::Null),
        } } })),
    );
    // La mascota no sale en los retratos, ni sin el cliente que la mueve.
    let on = seen(slot);
    let shown = if slot == Slot::Pet { format!("{on} && {which} > 0 && !{DOLL} && variable.lex_q{SIZE} > 0.01") } else { format!("{on} && {which} > 0") };
    list(d, "render_controllers").push(json!({ format!("controller.render.lex.{}", slot.key()): shown }));

    lights(files, d, slot, items, &built, &mut accounts);

    // Qué hay puesto: lo dice el cliente; sin él, lo que se eligió al jugar. Los dibujos
    // llegan juntos: las centenas, cuántos son, y el resto, cuál toca.
    let (own, frames, fps) = baked.map_or((0, 1, 0.0), |i| (i + 1, items[i].frames, items[i].fps));
    let at = n.to_string();
    let asks = format!(
        "temp.lex_a = {}; {which} = temp.lex_a > 0 ? temp.lex_a - 1 : {own}; temp.lex_b = temp.lex_a > 0 ? {} : {} + math.mod(math.floor(query.life_time * {fps:.1}), {frames}); {film} = temp.lex_b > 99 ? 1 / math.floor(temp.lex_b / 100) : 1; {picture} = math.mod(temp.lex_b, 100) * {film};",
        ask(channel::EQUIPPED, &[&at, "0"]),
        ask(channel::EQUIPPED, &[&at, "1", "query.life_time"]),
        frames * 100,
    );
    list(&mut d["scripts"], "initialize").push(json!(format!("{which} = 0; {picture} = 0; {film} = 1;")));
    list(&mut d["scripts"], "pre_animation").push(json!(format!("{on} ? {{ {asks} }};")));
    if slot == Slot::Pet {
        let zero: Vec<String> = (0..COUNT).map(|i| format!("variable.lex_q{i} = 0;")).collect();
        list(&mut d["scripts"], "initialize").push(json!(zero.join(" ")));
        let pose: Vec<String> = (0..COUNT).map(|i| format!("variable.lex_q{i} = {};", ask(channel::POSE, &[&i.to_string()]))).collect();
        list(&mut d["scripts"], "pre_animation").push(json!(format!("!{DOLL} && {on} && {which} > 0 ? {{ {} }};", pose.join(" "))));
        list(&mut d["scripts"], "initialize").push(json!(LENS.map(|v| format!("variable.lex_n{v} = 0;")).join(" ")));
        list(&mut d["scripts"], "pre_animation").push(json!(lens(&which)));
    }
    // Las cuentas propias de lo que se lleva, una vez por fotograma; delante, las
    // que comparten todas las de su ranura.
    let shared = catalog::each_frame(slot);
    if !shared.is_empty() {
        list(&mut d["scripts"], "initialize").push(json!(catalog::start(slot).join(" ")));
        accounts.insert(0, format!("{which} > 0 ? {{ {} }};", shared.join(" ")));
    }
    if !accounts.is_empty() {
        if slot == Slot::Wings {
            // Recién puestas, enseguida hacen lo suyo.
            list(&mut d["scripts"], "initialize").push(json!(format!("variable.lex_w{n} = 0;")));
            accounts.insert(0, format!("variable.lex_w{n} != {which} ? {{ variable.lex_w{n} = {which}; variable.lex_st = -2; }};"));
        }
        list(&mut d["scripts"], "pre_animation").push(json!(format!("!{DOLL} && {on} ? {{ {} }};", accounts.join(" "))));
    }
}

/// Cuándo se ve lo de una ranura: con tus ojos, solo la mascota, que va a tu lado.
fn seen(slot: Slot) -> &'static str {
    if slot == Slot::Pet { "variable.lex_pet" } else { "variable.lex_on" }
}

/// Lo que deshace tu vista: `s` lo que se encoge, `a` y `b` lo que gira, arriba y a los
/// lados, y `y` lo que sube.
const LENS: [&str; 4] = ["s", "a", "b", "y"];

/// Con tus ojos el juego te dibuja de espaldas a ti mismo y te pega a la vista. La mascota
/// tiene que quedarse donde está: se le da la vuelta, sube lo que tú miras hacia abajo y lo que
/// te agachas, y se encoge porque lo que se dibuja con la mano se ve con otra lente. Hacia los
/// lados no hace falta nada: su sitio ya va contado desde hacia donde miras.
fn lens(which: &str) -> String {
    let tell = |v: &str, what: String| format!("variable.lex_n{v} = {what};");
    let seen = |i: usize| ask(channel::POSE, &[&i.to_string()]);
    let near = [tell("s", seen(channel::POSE_LENS)), tell("a", seen(channel::POSE_TILT)), tell("b", "180".into()), tell("y", seen(channel::POSE_DROP))];
    let far = LENS.map(|v| tell(v, "0".into()));
    format!("variable.lex_pet && {which} > 0 ? {{ variable.lex_on ? {{ {} }} : {{ {} }}; }};", far.join(" "), near.join(" "))
}

/// Los movimientos de una ranura: un estado por cada cosa que se puede llevar, y del reposo se
/// sale hacia el que toque.
fn movements(files: &mut Files, d: &mut Json, slot: Slot, moves: Map<String, Json>, out_of_rest: Vec<Json>, states: Map<String, Json>) {
    let mut all = Map::new();
    all.insert("rest".into(), json!({ "transitions": out_of_rest }));
    all.extend(states);
    files.insert(format!("animations/lex_{}.animation.json", slot.key()), text(&json!({ "format_version": "1.8.0", "animations": moves })));
    files.insert(
        format!("animation_controllers/lex_{}.animation_controllers.json", slot.key()),
        text(&json!({ "format_version": "1.10.0", "animation_controllers": { format!("controller.animation.lex.{}", slot.key()): { "initial_state": "rest", "states": all } } })),
    );
    table(d, "animations").insert(format!("lex_c{}", slot.index()), json!(format!("controller.animation.lex.{}", slot.key())));
}

/// Las estelas que, además de partículas, dejan una cinta de luz: solo llevan sus capas y lo
/// que las mueve. Va detrás de las partículas, que son las que preguntan cuál llevas.
fn ribbons(files: &mut Files, d: &mut Json) {
    let (slot, items) = (Slot::Trail, catalog::of(Slot::Trail));
    let which = format!("variable.lex_i{}", slot.index());
    let built: Vec<(catalog::Built, Vec<u8>)> = items.iter().map(|i| (i.build(), Vec::new())).collect();
    let (mut moves, mut out_of_rest, mut states, mut accounts) = (Map::new(), Vec::new(), Map::new(), Vec::new());
    for (i, item) in items.iter().enumerate().filter(|(i, _)| !built[*i].0.model.lights.is_empty()) {
        let (model, key, n) = (&built[i].0.model, item.key(), i + 1);
        accounts.push(format!("{which} == {n} ? {{ {} }};", model.before.join(" ")));
        moves.insert(format!("animation.lex.{key}"), json!({ "loop": true, "bones": model.motions() }));
        table(d, "animations").insert(format!("lex_m_{key}"), json!(format!("animation.lex.{key}")));
        out_of_rest.push(json!({ format!("s{n}"): format!("{which} == {n}") }));
        states.insert(format!("s{n}"), json!({ "animations": [format!("lex_m_{key}")], "transitions": [{ "rest": format!("{which} != {n}") }] }));
    }
    movements(files, d, slot, moves, out_of_rest, states);
    lights(files, d, slot, items, &built, &mut accounts);
    list(&mut d["scripts"], "initialize").push(json!(catalog::start(slot).join(" ")));
    list(&mut d["scripts"], "pre_animation").push(json!(format!("!{DOLL} && variable.lex_on ? {{ {} }};", accounts.join(" "))));
}

/// La luz de verdad de los cosméticos de una ranura: va en capas aparte, porque la ponen otros
/// materiales. Lo que se corre, lo que alumbra y su color se calculan con lo demás del que se
/// lleve.
fn lights(files: &mut Files, d: &mut Json, slot: Slot, items: &[catalog::Item], built: &[(catalog::Built, Vec<u8>)], accounts: &mut Vec<String>) {
    let which = format!("variable.lex_i{}", slot.index());
    for layer in 0..LIGHTS {
        let lit: Vec<usize> = (0..items.len()).filter(|i| built[*i].0.model.lights.len() > layer).collect();
        if lit.is_empty() {
            continue;
        }
        let tag = format!("{}{layer}", slot.index());
        let own = |v: &str| format!("variable.lex_luz{tag}_{v}");
        // Una lista con todos: los que no llevan luz no llegan a mirarla.
        let (mut geometry, mut textures) = (Vec::new(), Vec::new());
        let mut shapes = Vec::new();
        for i in 0..items.len() {
            // Los que no llevan repiten el primero que sí.
            let i = if lit.contains(&i) { i } else { lit[0] };
            let key = format!("lex_{}_luz{layer}", items[i].key());
            geometry.push(json!(format!("Geometry.{key}")));
            textures.push(json!(format!("Texture.{key}")));
        }
        let pictures = lex_cosmetics::spread(lit.len(), |k| png(&built[lit[k]].0.model.lights[layer].picture()));
        for (i, bytes) in lit.iter().zip(pictures) {
            let (model, key) = (&built[*i].0.model, format!("{}_luz{layer}", items[*i].key()));
            shapes.push(model.panes(&format!("geometry.lex.{key}"), layer));
            files.insert(format!("textures/lex/{key}.png"), bytes);
            table(d, "geometry").insert(format!("lex_{key}"), json!(format!("geometry.lex.{key}")));
            table(d, "textures").insert(format!("lex_{key}"), json!(format!("textures/lex/{key}")));
            let g = &model.lights[layer];
            let or = |t: &str, or: &str| if t.is_empty() { or.to_string() } else { t.to_string() };
            let [r, gr, b] = &g.hue;
            let live = u8::from(g.hue.iter().any(|t| !t.is_empty()));
            let all = [("u", or(&g.slide[0], "0")), ("v", or(&g.slide[1], "0")), ("p", or(&g.power, "1")), ("r", or(r, "1")), ("g", or(gr, "1")), ("b", or(b, "1")), ("h", live.to_string())];
            accounts.push(format!("{which} == {} ? {{ {} }};", i + 1, all.iter().map(|(v, sum)| format!("{} = {sum};", own(v))).collect::<Vec<_>>().join(" ")));
        }
        files.insert(format!("models/entity/lex_{}_luz{layer}.geo.json", slot.key()), text(&json!({ "format_version": "1.12.0", "minecraft:geometry": shapes })));
        // Las que se suman llevan un material y las que tiñen, el otro.
        let is = |all: &[usize]| all.iter().map(|i| format!("{which} == {}", i + 1)).collect::<Vec<_>>().join(" || ");
        let (adds, tints): (Vec<usize>, Vec<usize>) = lit.iter().partition(|i| built[**i].0.model.lights[layer].adds);
        let material = match (adds.is_empty(), tints.is_empty()) {
            (_, true) => "Material.lex_luz".to_string(),
            (true, _) => "Material.lex_velo".to_string(),
            _ => format!("({}) ? Material.lex_velo : Material.lex_luz", is(&tints)),
        };
        let name = format!("controller.render.lex.{}_luz{layer}", slot.key());
        files.insert(
            format!("render_controllers/lex_{}_luz{layer}.render_controllers.json", slot.key()),
            text(&json!({ "format_version": "1.8.0", "render_controllers": { &name: {
                "arrays": { "geometries": { format!("Array.lex_lg{tag}"): geometry }, "textures": { format!("Array.lex_lt{tag}"): textures } },
                "geometry": format!("Array.lex_lg{tag}[{which} - 1]"),
                "materials": [{ "*": material }],
                "textures": [format!("Array.lex_lt{tag}[{which} - 1]")],
                "ignore_lighting": true,
                "uv_anim": { "offset": [own("u"), own("v")], "scale": ["1.0", "1.0"] },
                "color": { "r": "1.0", "g": "1.0", "b": "1.0", "a": own("p") },
                "overlay_color": { "r": own("r"), "g": own("g"), "b": own("b"), "a": own("h") },
                "is_hurt_color": { "r": "0.0", "g": "0.0", "b": "0.0", "a": "0.0" },
            } } })),
        );
        list(&mut d["scripts"], "initialize").push(json!([("u", 0), ("v", 0), ("p", 1), ("r", 1), ("g", 1), ("b", 1), ("h", 0)].map(|(v, x)| format!("{} = {x};", own(v))).join(" ")));
        let friend = if slot == Slot::Pet { format!(" && !{DOLL} && variable.lex_q{SIZE} > 0.01") } else { String::new() };
        list(d, "render_controllers").push(json!({ name: format!("{} && ({}){friend}", seen(slot), is(&lit)) }));
    }
}

/// Imágenes del juego que el cliente repinta en vivo: la mira y el brillo de los
/// encantamientos. Las reconoce por su tamaño, que no usa nadie más.
pub const LIVE: [(&str, usize); 3] = [("textures/ui/cross_hair", 67), ("textures/misc/enchanted_item_glint", 139), ("textures/misc/enchanted_actor_glint", 141)];

/// Una de ellas tal como la trae el paquete que lleves, ya de su tamaño.
pub fn plain(source: &Source, (path, side): (&str, usize)) -> Option<Image> {
    let i = source.image(path)?;
    // Si trae varias imágenes seguidas, vale la primera.
    let first = if i.h > i.w { Image { w: i.w, h: i.w, px: i.px[..i.w * i.w].to_vec() } } else { i };
    Some(first.resize(side, side))
}

/// Se ven como las del paquete que lleves hasta que el cliente las cambia.
fn live(files: &mut Files, layers: &[Layer], vanilla: &Vanilla) {
    let below: Vec<Layer> = layers.iter().filter(|l| l.id != ID).cloned().collect();
    let source = Source::new(&below, vanilla);
    for one in LIVE {
        if let Some(image) = plain(&source, one) {
            files.insert(format!("{}.png", one.0), image.png());
        }
    }
}

pub(crate) fn png(p: &Picture) -> Vec<u8> {
    Image { w: p.w, h: p.h, px: p.px.clone() }.png()
}

/// Todos los archivos del paquete.
pub fn build(base: Base, layers: &[Layer], vanilla: &Vanilla, wearing: &Wearing, start: &crate::start::Look, version: u32) -> Files {
    let (mut files, own) = ours(wearing);
    files.insert(OWN.into(), note(&own, layers));
    files.extend(dress(base, &own, layers, vanilla));
    for (name, j) in crate::chat::files(vanilla) {
        files.insert(name, text(&j));
    }
    files.extend(crate::start::files(start));
    files.insert("pack_icon.png".into(), include_bytes!("../../lex-ui/assets/logo.png").to_vec());
    stamp(&mut files, version);
    files
}

/// Los paquetes sobre los que está hecho y lo que se añade a su jugador.
fn note(own: &Json, layers: &[Layer]) -> Vec<u8> {
    text(&json!({ "on": over(layers), "own": own }))
}
fn over(layers: &[Layer]) -> Json {
    layers.iter().filter(|l| l.id != ID).map(|l| json!([l.id, l.variant])).collect()
}

/// Lo que contesta el canal, antes de preguntar nada.
const START: &str = "variable.lex_on = 0; variable.lex_pet = 0; variable.lex_c = 0; variable.lex_plate = 0; variable.lex_hu = 0; variable.lex_ar = 0; variable.lex_he = 0; variable.lex_ey = 0;";

/// Los archivos que son iguales con cualquier paquete, y lo que se le añade al
/// jugador: solo cosas nuevas, nunca cambia las que trae.
fn ours(wearing: &Wearing) -> (Files, Json) {
    let mut files = Files::new();
    let mut own = json!({ "scripts": {} });
    let d = &mut own;
    files.insert("materials/entity.material".into(), MATERIALS.as_bytes().to_vec());
    table(d, "materials").extend([("lex", MATERIAL), (FILM, FILM), ("lex_luz", "lex_luz"), ("lex_velo", "lex_velo")].map(|(name, it)| (name.to_string(), json!(it))));

    // El canal: saludo, cada jugador que se dibuja y lo que solo se sabe de ti.
    let me = format!("variable.lex_me = {DOLL} ? 1 : query.is_local_player;");
    let start = [me.clone(), START.into()].into_iter().chain(motion::start()).chain(capes::start());
    list(&mut d["scripts"], "initialize").extend(start.map(Json::from));
    // Con el módulo apagado llega un 1 justo; sin cliente, nada.
    let cloth = format!("temp.lex_t = {}; variable.lex_tela = (temp.lex_t > 0.5 && temp.lex_t < 1.5) ? 0 : 1;", ask(channel::VALUE, &[&channel::value::SWITCH.to_string(), "0"]));
    let body = std::iter::once(cloth).chain(motion::each_frame()).chain(capes::physics()).collect::<Vec<_>>().join(" ");
    let lines = [
        me,
        "variable.lex_on = variable.lex_me && !(variable.is_first_person ?? 0) && !(variable.map_face_icon ?? 0);".into(),
        "variable.lex_pet = variable.lex_me && !(variable.map_face_icon ?? 0);".into(),
        format!("variable.lex_c = {};", ask(channel::HELLO, &[&channel::VERSION.to_string(), &catalog::stamp().to_string()])),
        format!("variable.lex_plate = {DOLL} ? 0 : {};", ask(channel::PLAYER, &channel::PLAYER_ARGS)),
        // Lo de las manos se ajusta a tus brazos y lo de los ojos, a tu cara; también en el
        // muñeco. Todo llega con uno de más: un cero es que no hay cliente.
        format!(
            "variable.lex_me ? {{ temp.lex_t = {}; variable.lex_slim = temp.lex_t > 1.5 ? 1 : 0; temp.lex_t = {}; variable.lex_ey = temp.lex_t > 0.5 ? temp.lex_t - {} : 0; }};",
            ask(channel::VALUE, &[&channel::value::ARMS.to_string(), "0"]),
            ask(channel::VALUE, &[&channel::value::ARMS.to_string(), "1"]),
            channel::value::EYES_ZERO + 1.0
        ),
        // El muñeco del inventario usa lo que se movió en el mundo. `lex_hu` es lo que
        // te queda de estar rojo por un golpe: la consulta del juego da siempre cero.
        // `lex_ar`: con peto puesto, la ropa se ensancha para ir por encima; `lex_he`, lo
        // mismo con el casco y lo que va pegado a la cara.
        format!("!{DOLL} && variable.lex_me ? {{ variable.lex_hu = {}; variable.lex_ar = query.armor_texture_slot(1) > -0.5 ? 1 : 0; variable.lex_he = query.armor_texture_slot(0) > -0.5 ? 1 : 0; {body} }};", ask(channel::LOCAL, &channel::LOCAL_ARGS)),
    ];
    list(&mut d["scripts"], "pre_animation").extend(lines.map(Json::from));
    crate::bodies::boxes(&mut files, d);
    crate::hand::add(&mut files, d);

    // Las armas van aparte: no cuelgan del jugador, sino de lo que lleva en la mano.
    let worn = || Slot::ALL.into_iter().filter(|s| !s.sparks() && s.tool().is_none());
    for s in worn() {
        slot(&mut files, d, s, wearing);
    }
    crate::sparks::add(&mut files, d, wearing);
    ribbons(&mut files, d);
    crate::arms::add(&mut files, d);
    list(&mut d["scripts"], "pre_animation").push(json!(format!("variable.lex_cape = variable.lex_i{};", Slot::Cape.index())));
    // Un solo controlador lleva los de todas las ranuras: los demás jugadores
    // no gastan nada en ellos.
    let all: Vec<String> = worn().chain([Slot::Trail]).filter(|s| *s != Slot::Pet).map(|s| format!("lex_c{}", s.index())).collect();
    files.insert(
        "animation_controllers/lex.animation_controllers.json".into(),
        text(&json!({ "format_version": "1.10.0", "animation_controllers": { "controller.animation.lex": { "initial_state": "on", "states": { "on": { "animations": all } } } } })),
    );
    table(d, "animations").insert("lex".into(), json!("controller.animation.lex"));
    list(&mut d["scripts"], "animate").push(json!({ "lex": "variable.lex_on" }));
    // La mascota va aparte: es lo único que se ve también con tus ojos.
    list(&mut d["scripts"], "animate").push(json!({ format!("lex_c{}", Slot::Pet.index()): "variable.lex_pet" }));
    (files, own)
}

/// Añade a una ficha todo lo de otra: las listas detrás de las que haya.
fn join(d: &mut Json, own: &Json) {
    for (key, value) in own.as_object().into_iter().flatten() {
        match value {
            Json::Array(a) => list(d, key).extend(a.iter().cloned()),
            Json::Object(o) if o.values().any(Json::is_array) => {
                table(d, key);
                join(&mut d[key], value);
            }
            Json::Object(o) => table(d, key).extend(o.clone()),
            _ => d[key] = value.clone(),
        }
    }
}

/// Lo que cambia con los paquetes de debajo: el jugador, los corazones, el color
/// de golpe, la mira y los brillos.
fn dress(base: Base, own: &Json, layers: &[Layer], vanilla: &Vanilla) -> Files {
    let Base { mut entity, names, .. } = base;
    let mut files = Files::new();
    let d = &mut entity["minecraft:client_entity"]["description"];
    table(d, "scripts");
    crate::neck::steady(&mut files, d, layers, vanilla);
    crate::bodies::glow(&mut files, d, layers, vanilla);
    join(d, own);
    crate::bodies::hearts(&mut files, d, &Source::new(layers, vanilla));
    for name in names {
        files.insert(name, text(&entity));
    }
    crate::arms::arrows(&mut files, layers, vanilla);
    live(&mut files, layers, vanilla);
    files
}

/// Pasa el paquete ya hecho a otros paquetes de debajo, sin pintar nada: tarda
/// lo que tarda en leerlos. `None` = ya estaba sobre ellos.
pub fn move_over(folder: &Path, layers: &[Layer], vanilla: &Vanilla) -> Result<Option<Option<String>>, String> {
    let made = std::fs::read(folder.join(OWN)).ok().and_then(|b| serde_json::from_slice::<Json>(&b).ok()).ok_or("el paquete de LeX es de otra versión")?;
    if made["on"] == over(layers) {
        return Ok(None);
    }
    let base = player(layers, vanilla).ok_or("no se encuentra el jugador del juego")?;
    let from = base.from.clone();
    let mut files = dress(base, &made["own"], layers, vanilla);
    files.insert(OWN.into(), note(&made["own"], layers));
    // Los nombres que tenía el jugador en los paquetes de antes ya no hacen falta.
    let old = std::fs::read_dir(folder.join("entity")).into_iter().flatten().flatten().map(|e| format!("entity/{}", e.file_name().to_string_lossy())).chain([STEADY.to_string()]);
    for name in old.filter(|n| !files.contains_key(n)) {
        _ = std::fs::remove_file(folder.join(name));
    }
    put(folder, &files).map_err(|e| format!("no se puede escribir en {}: {e}", folder.display()))?;
    Ok(Some(from))
}

/// La ficha del paquete, con su versión.
pub fn stamp(files: &mut Files, version: u32) {
    files.insert(
        "manifest.json".into(),
        text(&json!({
            "format_version": 2,
            "header": { "name": "LeX Client", "description": "Cosméticos y efectos de LeX. Déjalo arriba del todo.", "uuid": ID, "version": [1, 1, version], "min_engine_version": [1, 21, 0] },
            "modules": [{ "type": "resources", "uuid": MODULE, "version": [1, 1, version] }],
        })),
    );
}

/// Deja la carpeta exactamente con esos archivos, escribiendo solo los que
/// cambian. Devuelve cuántos.
pub fn write(folder: &Path, files: &Files) -> std::io::Result<usize> {
    let mut changed = 0;
    let wanted: HashSet<PathBuf> = files.keys().map(|k| folder.join(k)).collect();
    let mut open = vec![folder.to_path_buf()];
    while let Some(dir) = open.pop() {
        for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                open.push(p);
            } else if !wanted.contains(&p) {
                std::fs::remove_file(&p)?;
                changed += 1;
            }
        }
    }
    Ok(changed + put(folder, files)?)
}

/// Escribe los que cambian y no toca los demás.
fn put(folder: &Path, files: &Files) -> std::io::Result<usize> {
    let mut changed = 0;
    for (name, bytes) in files {
        let at = folder.join(name);
        if std::fs::read(&at).is_ok_and(|b| b == *bytes) {
            continue;
        }
        std::fs::create_dir_all(at.parent().unwrap_or(folder))?;
        std::fs::write(&at, bytes)?;
        changed += 1;
    }
    Ok(changed)
}

/// Dónde vive el paquete.
pub fn home(game: &Game) -> PathBuf {
    game.users.join("Shared").join("games").join("com.mojang").join("development_resource_packs").join(FOLDER)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Toda fórmula del paquete la entiende también nuestro propio intérprete.
    #[test]
    fn every_formula_can_be_read() {
        let mut names = lex_cosmetics::molang::Names::default();
        for s in Slot::ALL {
            for item in catalog::of(s) {
                let b = item.still();
                lex_cosmetics::model::Moves::new(&b.model, &mut names).unwrap_or_else(|e| panic!("{}: {e}", item.id));
            }
        }
    }

    /// Las fórmulas de un texto, también las de dentro de un «si… { … }».
    fn formulas<'a>(text: &'a str, out: &mut Vec<&'a str>) {
        let (mut depth, mut from) = (0, 0);
        let ends = text.char_indices().filter(|(_, c)| {
            depth += i32::from(*c == '{') - i32::from(*c == '}');
            *c == ';' && depth == 0
        });
        let ends: Vec<usize> = ends.map(|e| e.0).chain([text.len()]).collect();
        for end in ends {
            let line = text[from..end].trim();
            from = end + 1;
            match line.split_once(" ? {") {
                Some((test, inside)) => {
                    out.push(test);
                    formulas(inside.strip_suffix('}').unwrap(), out);
                }
                None if !line.is_empty() => out.push(line),
                None => {}
            }
        }
    }

    /// Leer algo que no existe es un error, y el juego lo apunta entero en cada
    /// fotograma: todo lo que se usa tiene un valor desde el principio.
    #[test]
    fn everything_used_exists_from_the_start() {
        fn texts<'a>(j: &'a Json, out: &mut Vec<&'a str>) {
            match j {
                Json::String(s) if s.contains("variable.") => out.push(s),
                Json::Array(a) => a.iter().for_each(|j| texts(j, out)),
                Json::Object(o) => o.values().for_each(|j| texts(j, out)),
                _ => {}
            }
        }
        let start: Vec<String> = motion::start().into_iter().chain(capes::start()).chain(["variable.lex_me = 0;".into(), START.into()]).collect();
        let (mut files, mut d) = (Files::new(), json!({ "scripts": { "initialize": start } }));
        slot(&mut files, &mut d, Slot::Aura, &Wearing::new());
        crate::sparks::add(&mut files, &mut d, &Wearing::new());
        let (mut names, mut known) = (lex_cosmetics::molang::Names::default(), HashSet::new());
        for s in d["scripts"]["initialize"].as_array().unwrap() {
            known.extend(s.as_str().unwrap().split(';').filter_map(|l| Some(l.split_once('=')?.0.trim().to_string())));
        }
        let all: Vec<Json> = files.iter().filter(|f| f.0.starts_with("animation") || f.0.starts_with("render")).map(|f| serde_json::from_slice(f.1).unwrap()).collect();
        let mut used = Vec::new();
        for j in all.iter().chain([&d["scripts"]["pre_animation"], &d["scripts"]["animate"], &d["render_controllers"]]) {
            texts(j, &mut used);
        }
        assert!(used.len() > 500, "{}", used.len());
        for text in used {
            let mut lines = Vec::new();
            // Al lanzar un efecto se escribe dónde: son cuentas suyas, no del jugador.
            let own = text.starts_with("variable.lex_k");
            formulas(text, &mut lines);
            for line in lines.into_iter().filter(|l| !l.starts_with("Array.")) {
                lex_cosmetics::molang::Script::new(line, &mut names).unwrap_or_else(|e| panic!("{e} en «{line}»"));
                for word in line.split(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '.').filter(|w| w.starts_with("variable.lex_")) {
                    assert!(own || known.contains(word), "{word} no existe al principio: «{line}»");
                }
            }
        }
    }

    /// Un solo número roto y el juego tira el archivo entero: sin los modelos de las cabezas
    /// no dibujaba ni la skin.
    #[test]
    fn no_number_is_broken() {
        fn broken(j: &Json) -> bool {
            match j {
                Json::Null => true,
                Json::Array(a) => a.iter().any(broken),
                Json::Object(o) => o.values().any(broken),
                Json::String(s) => s.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').any(|w| w == "NaN" || w == "inf"),
                _ => false,
            }
        }
        let (files, own) = ours(&Wearing::new());
        assert!(!broken(&own));
        for (name, bytes) in files.iter().filter(|f| f.0.ends_with(".json")) {
            assert!(!broken(&serde_json::from_slice(bytes).unwrap()), "{name}");
        }
        assert!(serde_json::from_slice::<Json>(&files["materials/entity.material"]).unwrap()["materials"]["lex_vivo:entity_emissive_alpha"].is_object());
        // Con todos los dibujos de una animación en un archivo, que ninguno sea más alto de lo
        // que admite cualquier tarjeta gráfica.
        for (name, bytes) in files.iter().filter(|f| f.0.ends_with(".png")) {
            let side = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
            assert!(side(16) <= 8192 && side(20) <= 8192, "{name}: {}x{}", side(16), side(20));
        }
        // Y ninguna pieza deja cubos fuera por eso.
        for item in Slot::ALL.into_iter().flat_map(lex_cosmetics::catalog::of) {
            let m = item.build().model;
            assert!(m.lights.len() <= LIGHTS, "{}: {} luces", item.id, m.lights.len());
            for b in &m.bones {
                assert!(b.pivot.iter().chain(&b.rotation).all(|v| v.is_finite()), "{}: {}", item.id, b.name);
                assert!(b.cubes.iter().all(|c| c.sound()), "{}: {}", item.id, b.name);
            }
        }
    }

    /// Dos partes del paquete con el mismo nombre se pisarían la una a la otra.
    #[test]
    fn nobody_shares_a_name() {
        let (_, own) = ours(&Wearing::new());
        let mut seen = std::collections::BTreeMap::new();
        for (i, line) in own["scripts"]["initialize"].as_array().unwrap().iter().enumerate() {
            for part in line.as_str().unwrap().split(';').filter_map(|p| p.split_once('=')) {
                let name = part.0.trim().to_string();
                assert_eq!(*seen.entry(name.clone()).or_insert(i), i, "{name}");
            }
        }
        assert!(seen.len() > 200, "{}", seen.len());
    }

    /// Al cambiar de paquetes con el juego abierto queda igual que hecho de nuevo
    /// sobre los de ahora, y no sobra nada de los de antes.
    #[test]
    fn moves_over_to_other_packs() {
        let dir = std::env::temp_dir().join(format!("lex-mudanza-{}", std::process::id()));
        let put_file = |path: &str, j: Json| {
            let at = dir.join(path);
            std::fs::create_dir_all(at.parent().unwrap()).unwrap();
            std::fs::write(at, text(&j)).unwrap();
        };
        let who = |mark: &str| {
            json!({ "minecraft:client_entity": { "description": {
                "identifier": "minecraft:player", "materials": { "default": mark }, "animations": { "cape": format!("animation.{mark}.cape") },
                "scripts": { "animate": [mark] }, "render_controllers": [format!("controller.render.{mark}")],
            } } })
        };
        let vanilla = "juego/data/resource_packs/vanilla";
        put_file(&format!("{vanilla}/entity/player.entity.json"), who("juego"));
        put_file(&format!("{vanilla}/render_controllers/player.json"), json!({ "render_controllers": { "controller.render.juego": {} } }));
        let pack = "Users/Shared/games/com.mojang/resource_packs/uno";
        put_file(&format!("{pack}/manifest.json"), json!({ "header": { "uuid": "AAAA", "name": "Uno" } }));
        put_file(&format!("{pack}/subpacks/alto/entity/otro.json"), who("uno"));
        put_file(&format!("{pack}/animations/capa.json"), json!({ "animations": { "animation.uno.cape": { "bones": { "cape": { "position": [0, "q.get_root_locator_offset('cuello', 1)", 0] } } } } }));
        let mut game = Game::at(dir.join("juego"));
        game.users = dir.join("Users");

        let own = json!({
            "materials": { "lex": MATERIAL }, "animations": { "lex": "controller.animation.lex" }, "render_controllers": [{ "controller.render.lex.cape": "variable.lex_on" }],
            "scripts": { "initialize": ["variable.lex_on = 0;"], "animate": [{ "lex": "variable.lex_on" }] },
        });
        let folder = home(&game);
        let (none, one) = (game.layers(&[]), game.layers(&[("aaaa".into(), Some("alto".into()))]));
        assert_eq!(one[0].variant.as_deref(), Some("alto"));
        let vanilla = game.vanilla();
        put(&folder, &Files::from([(OWN.to_string(), note(&own, &none))])).unwrap();
        assert_eq!(move_over(&folder, &none, &vanilla), Ok(None));
        let read = |name: &str| std::fs::read(folder.join(name)).ok().and_then(|b| loose(&b)).map(|mut j| j["minecraft:client_entity"]["description"].take());
        for (layers, mark, from) in [(&one, "uno", Some("aaaa")), (&none, "juego", None), (&one, "uno", Some("aaaa"))] {
            assert_eq!(move_over(&folder, layers, &vanilla), Ok(Some(from.map(str::to_string))));
            assert_eq!(move_over(&folder, layers, &vanilla), Ok(None));
            let d = read("entity/player.entity.json").unwrap();
            assert_eq!(d["materials"], json!({ "default": mark, "lex": MATERIAL }));
            assert_eq!(d["render_controllers"], json!([format!("controller.render.{mark}"), { "controller.render.lex.cape": "variable.lex_on" }]));
            assert_eq!(d["scripts"]["animate"], json!([mark, { "lex": "variable.lex_on" }]));
            assert_eq!(read("entity/otro.json").is_some(), from.is_some());
            assert_eq!(folder.join(STEADY).exists(), from.is_some());
            let again = dress(player(layers, &vanilla).unwrap(), &own, layers, &vanilla);
            assert!(again.iter().all(|(name, bytes)| std::fs::read(folder.join(name)).unwrap() == *bytes));
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn writes_only_what_changes() {
        let dir = std::env::temp_dir().join(format!("lex-pack-{}", std::process::id()));
        let mut files = Files::from([("a/b.json".to_string(), b"1".to_vec()), ("c.json".to_string(), b"2".to_vec())]);
        assert_eq!(write(&dir, &files).unwrap(), 2);
        assert_eq!(write(&dir, &files).unwrap(), 0);
        files.remove("c.json");
        files.insert("a/b.json".into(), b"3".to_vec());
        assert_eq!(write(&dir, &files).unwrap(), 2);
        assert!(!dir.join("c.json").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
