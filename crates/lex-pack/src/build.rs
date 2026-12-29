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
/// Material del juego que recorta lo transparente y deja brillar lo casi
/// transparente: sirve para todos los cosméticos.
const MATERIAL: &str = "spider";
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
    entity: Json,
    names: Vec<String>,
    /// El paquete del que sale; `None` = el juego.
    pub from: Option<String>,
}

pub fn player(layers: &[Layer], vanilla: &Vanilla) -> Option<Base> {
    let mut names = vec!["entity/player.entity.json".to_string()];
    let mut best = None;
    for layer in layers.iter().filter(|l| l.id != ID) {
        for folder in &layer.folders {
            let mut files: Vec<PathBuf> = std::fs::read_dir(folder.join("entity")).into_iter().flatten().flatten().map(|e| e.path()).collect();
            files.sort();
            for f in files {
                let Some(bytes) = std::fs::read(&f).ok().filter(|b| memchr::memmem::find(b, b"minecraft:player").is_some()) else { continue };
                let Some(j) = loose(&bytes) else { continue };
                if j["minecraft:client_entity"]["description"]["identifier"] == "minecraft:player" {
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
        None => (loose(&vanilla.read("entity/player.entity.json")?)?, None),
    };
    Some(Base { entity, names, from })
}

/// Una pieza del paquete por ranura: sus modelos, dibujos, movimientos y cuándo
/// se ve cada uno.
fn slot(files: &mut Files, d: &mut Json, slot: Slot, wearing: &Wearing) {
    let items = catalog::of(slot);
    let n = slot.index();
    let (which, picture) = (format!("variable.lex_i{n}"), format!("variable.lex_x{n}"));
    let baked = wearing.get(slot.key()).and_then(|w| w.as_deref()).and_then(|w| catalog::find(slot, w));

    // Pintar es lo más lento: cada uno en su hilo.
    let built: Vec<(catalog::Built, Vec<Vec<u8>>)> = lex_cosmetics::spread(items.len(), |i| {
        let b = items[i].build();
        let pngs = b.sheet.frames.iter().map(png).collect();
        (b, pngs)
    });

    let (mut geometry, mut shapes, mut textures, mut moves) = (Vec::new(), Vec::new(), Vec::new(), Map::new());
    let mut states = Map::new();
    let mut out_of_rest = Vec::new();
    let mut accounts = Vec::new();
    for (i, (item, (b, pngs))) in items.iter().zip(&built).enumerate() {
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
        for (f, png) in pngs.iter().enumerate() {
            let name = format!("{}_{f}", item.key());
            files.insert(format!("textures/lex/{name}.png"), png.clone());
            table(d, "textures").insert(format!("lex_{name}"), json!(format!("textures/lex/{name}")));
            textures.push(json!(format!("Texture.lex_{name}")));
        }
        if !shared {
            out_of_rest.push(json!({ format!("s{}", i + 1): format!("{which} == {}", i + 1) }));
            states.insert(format!("s{}", i + 1), json!({ "animations": [format!("lex_m_{key}")], "transitions": [{ "rest": format!("{which} != {}", i + 1) }] }));
        } else if i == 0 {
            out_of_rest.push(json!({ "on": format!("{which} > 0") }));
            states.insert("on".into(), json!({ "animations": [format!("lex_m_{key}")], "transitions": [{ "rest": format!("{which} == 0") }] }));
        }
    }
    let mut all = Map::new();
    all.insert("rest".into(), json!({ "transitions": out_of_rest }));
    all.extend(states);
    files.insert(format!("models/entity/lex_{}.geo.json", slot.key()), text(&json!({ "format_version": "1.12.0", "minecraft:geometry": shapes })));
    files.insert(format!("animations/lex_{}.animation.json", slot.key()), text(&json!({ "format_version": "1.8.0", "animations": moves })));
    files.insert(
        format!("animation_controllers/lex_{}.animation_controllers.json", slot.key()),
        text(&json!({ "format_version": "1.10.0", "animation_controllers": { format!("controller.animation.lex.{}", slot.key()): { "initial_state": "rest", "states": all } } })),
    );
    files.insert(
        format!("render_controllers/lex_{}.render_controllers.json", slot.key()),
        text(&json!({ "format_version": "1.8.0", "render_controllers": { format!("controller.render.lex.{}", slot.key()): {
            "arrays": { "geometries": { format!("Array.lex_g{n}"): geometry }, "textures": { format!("Array.lex_t{n}"): textures } },
            "geometry": format!("Array.lex_g{n}[{which} - 1]"),
            "materials": [{ "*": "Material.lex" }],
            "textures": [format!("Array.lex_t{n}[{picture}]")],
            // Al recibir un golpe, del mismo color que el cuerpo.
            "is_hurt_color": crate::bodies::hurt(&Json::Null),
        } } })),
    );
    table(d, "animations").insert(format!("lex_c{n}"), json!(format!("controller.animation.lex.{}", slot.key())));
    // La mascota no sale en los retratos, ni sin el cliente que la mueve.
    let shown = if slot == Slot::Pet { format!("variable.lex_on && {which} > 0 && !{DOLL} && variable.lex_q{SIZE} > 0.01") } else { format!("variable.lex_on && {which} > 0") };
    list(d, "render_controllers").push(json!({ format!("controller.render.lex.{}", slot.key()): shown }));

    // Qué hay puesto: lo dice el cliente; sin él, lo que se eligió al jugar.
    let (own, start, frames, fps) = baked.map_or((0, 0, 1, 0.0), |i| (i + 1, catalog::picture(slot, i, 0.0), items[i].frames, items[i].fps));
    let at = n.to_string();
    let asks = format!(
        "temp.lex_a = {}; {which} = temp.lex_a > 0 ? temp.lex_a - 1 : {own}; {picture} = temp.lex_a > 0 ? {} : {start} + math.mod(math.floor(query.life_time * {fps:.1}), {frames});",
        ask(channel::EQUIPPED, &[&at, "0"]),
        ask(channel::EQUIPPED, &[&at, "1", "query.life_time"]),
    );
    list(&mut d["scripts"], "initialize").push(json!(format!("{which} = 0; {picture} = 0;")));
    list(&mut d["scripts"], "pre_animation").push(json!(format!("variable.lex_on ? {{ {asks} }};")));
    if slot == Slot::Pet {
        let zero: Vec<String> = (0..COUNT).map(|i| format!("variable.lex_q{i} = 0;")).collect();
        list(&mut d["scripts"], "initialize").push(json!(zero.join(" ")));
        let pose: Vec<String> = (0..COUNT).map(|i| format!("variable.lex_q{i} = {};", ask(channel::POSE, &[&i.to_string()]))).collect();
        list(&mut d["scripts"], "pre_animation").push(json!(format!("!{DOLL} && variable.lex_on && {which} > 0 ? {{ {} }};", pose.join(" "))));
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
        list(&mut d["scripts"], "pre_animation").push(json!(format!("!{DOLL} && variable.lex_on ? {{ {} }};", accounts.join(" "))));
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

fn png(p: &Picture) -> Vec<u8> {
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
const START: &str = "variable.lex_on = 0; variable.lex_c = 0; variable.lex_plate = 0; variable.lex_hu = 0;";

/// Los archivos que son iguales con cualquier paquete, y lo que se le añade al
/// jugador: solo cosas nuevas, nunca cambia las que trae.
fn ours(wearing: &Wearing) -> (Files, Json) {
    let mut files = Files::new();
    let mut own = json!({ "scripts": {} });
    let d = &mut own;
    table(d, "materials").insert("lex".into(), json!(MATERIAL));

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
        format!("variable.lex_c = {};", ask(channel::HELLO, &[&channel::VERSION.to_string(), &catalog::stamp().to_string()])),
        format!("variable.lex_plate = {DOLL} ? 0 : {};", ask(channel::PLAYER, &channel::PLAYER_ARGS)),
        // El muñeco del inventario usa lo que se movió en el mundo. `lex_hu` es lo que
        // te queda de estar rojo por un golpe: la consulta del juego da siempre cero.
        format!("!{DOLL} && variable.lex_me ? {{ variable.lex_hu = {}; {body} }};", ask(channel::LOCAL, &channel::LOCAL_ARGS)),
    ];
    list(&mut d["scripts"], "pre_animation").extend(lines.map(Json::from));
    crate::bodies::boxes(&mut files, d);
    crate::hand::add(&mut files, d);

    let worn = || Slot::ALL.into_iter().filter(|s| !s.sparks());
    for s in worn() {
        slot(&mut files, d, s, wearing);
    }
    crate::sparks::add(&mut files, d, wearing);
    list(&mut d["scripts"], "pre_animation").push(json!(format!("variable.lex_cape = variable.lex_i{};", Slot::Cape.index())));
    // Un solo controlador lleva los de todas las ranuras: los demás jugadores
    // no gastan nada en ellos.
    let all: Vec<String> = worn().map(|s| format!("lex_c{}", s.index())).collect();
    files.insert(
        "animation_controllers/lex.animation_controllers.json".into(),
        text(&json!({ "format_version": "1.10.0", "animation_controllers": { "controller.animation.lex": { "initial_state": "on", "states": { "on": { "animations": all } } } } })),
    );
    table(d, "animations").insert("lex".into(), json!("controller.animation.lex"));
    list(&mut d["scripts"], "animate").push(json!({ "lex": "variable.lex_on" }));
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

    /// Al cambiar de paquetes con el juego abierto queda igual que hecho de nuevo
    /// sobre los de ahora, y no sobra nada de los de antes.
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
