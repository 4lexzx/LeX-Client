//! El paquete de LeX en el celular: de dónde salen las texturas del juego, dónde
//! guarda Minecraft sus cosas y cómo se pone el paquete antes de que las lea.
//!
//! Los cosméticos ya vienen hechos con LeX, en `cosmeticos.zip`: pintarlos en el
//! celular tardaría mucho más que abrir el juego. Aquí solo se colocan y se les
//! añade lo que depende de este Minecraft y de los otros paquetes que haya puestos.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use lex_cosmetics::body;
use lex_cosmetics::catalog::{self, Slot};
use lex_cosmetics::stage::Skin;
use lex_pack::build::{self, Files, ID, Wearing};
use lex_pack::source::{Chosen, Vanilla, loose};
use lex_pack::start::{self, Java, Look, Worn};
use lex_pack::{Game, Layer};
use serde_json::{Value as Json, json};

use crate::game::wardrobe;
use crate::hook::files;
use crate::zip::Zip;
use crate::{info, light, phone, warning};

/// Los cosméticos ya pintados, junto a la biblioteca.
pub const SHIPPED: &str = "cosmeticos.zip";
/// Dentro del paquete, sobre qué está hecho: mientras no cambie, no se toca.
const NOTE: &str = "hecho.json";

/// Lo que LeX necesita del juego, con las mismas carpetas que en PC. Se saca una
/// vez por versión de la aplicación instalada.
pub fn content() -> Option<PathBuf> {
    let at = crate::own().join("juego");
    at.join("data").is_dir().then_some(at)
}

/// Dentro de cada sitio donde puede estar la carpeta del juego.
const GAMES: &str = "games/com.mojang";

/// Un sitio donde el juego puede tener sus datos: una carpeta de dentro y otra de
/// fuera. Usa una o la otra según sus ajustes, y lee los paquetes de las dos.
type Pair = [PathBuf; 2];

/// Los sitios donde el lanzador puede tener los datos del juego.
fn places() -> Vec<Pair> {
    let Some(media) = crate::sys::media() else { return Vec::new() };
    // Uno para todas las versiones, o uno para cada una.
    let each = std::fs::read_dir(media.join("minecraft")).into_iter().flatten().flatten().map(|e| e.path());
    let each = each.map(|p| [p.join("internal"), p.join("external")]);
    each.chain(crate::sys::storage()).map(|pair| pair.map(|p| p.join(GAMES))).collect()
}

fn used(home: &Path) -> Option<std::time::SystemTime> {
    std::fs::metadata(home.join("minecraftpe").join("options.txt")).and_then(|m| m.modified()).ok()
}

/// La que se está usando: la que tiene las opciones más nuevas.
fn newest(all: &[Pair]) -> Option<PathBuf> {
    all.iter().flatten().filter_map(|p| Some((used(p)?, p))).max_by_key(|p| p.0).map(|p| p.1.clone())
}

/// Donde el juego guarda tus mundos, tus paquetes y tus opciones.
pub fn home() -> Option<PathBuf> {
    newest(&places())
}

/// Dónde poner el paquete: en las dos carpetas de los sitios donde ya se ha jugado
/// o, si aún no se ha jugado nunca, en todas las que el juego podría elegir. La que se
/// está usando, la última.
fn targets(all: &[Pair]) -> Vec<PathBuf> {
    let played: Vec<&Pair> = all.iter().filter(|pair| pair.iter().any(|p| used(p).is_some())).collect();
    let mut out: Vec<PathBuf> = Vec::new();
    for p in if played.is_empty() { all.iter().collect() } else { played }.into_iter().flatten() {
        if p.is_dir() && !out.contains(p) {
            out.push(p.clone());
        }
    }
    out.sort_by_key(|p| used(p));
    out
}

/// Dónde se guarda el paquete y con qué carpeta del juego va cada copia: una sola, en la
/// de LeX, si al juego se le puede llevar a ella; si no, una dentro de cada carpeta suya.
fn copies(homes: &[PathBuf]) -> Vec<(PathBuf, &PathBuf)> {
    match files::real() {
        Some(real) => homes.last().map(|h| (real, h)).into_iter().collect(),
        None => homes.iter().map(|h| (h.join("resource_packs").join(build::FOLDER), h)).collect(),
    }
}

/// Los paquetes puestos en una de esas carpetas, el de más arriba primero. Como en PC,
/// pero mirando solo en ese sitio: Android no deja ver lo que hay por encima.
pub fn active(home: &Path) -> Vec<Layer> {
    let mine = |pair: &Pair| pair.iter().any(|p| p == home);
    beneath(home, &places().into_iter().find(mine).unwrap_or_else(|| [home.to_path_buf(), home.to_path_buf()]))
}

fn beneath(home: &Path, pair: &Pair) -> Vec<Layer> {
    let list = std::fs::read(home.join("minecraftpe").join("global_resource_packs.json")).ok().and_then(|b| loose(&b));
    let Some(Json::Array(list)) = list else { return Vec::new() };
    let chosen: Vec<Chosen> = list.iter().filter_map(|p| Some((p["pack_id"].as_str()?.to_lowercase(), p["subpack"].as_str().map(str::to_string)))).collect();
    layers(&chosen, pair)
}

/// Dónde están esos paquetes y sus variantes. Los que no estén se saltan.
fn layers(chosen: &[Chosen], pair: &Pair) -> Vec<Layer> {
    let folders = |p: &Path| -> Vec<PathBuf> { std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect() };
    let mut there: HashMap<String, (PathBuf, String)> = HashMap::new();
    let mut add = |folder: &Path| {
        let folder = files::seen(folder);
        let Some(j) = std::fs::read(folder.join("manifest.json")).ok().and_then(|b| loose(&b)) else { return false };
        if let Some(id) = j["header"]["uuid"].as_str() {
            there.insert(id.to_lowercase(), (folder, j["header"]["name"].as_str().unwrap_or_default().to_string()));
        }
        true
    };
    for folder in pair.iter().flat_map(|p| ["resource_packs", "development_resource_packs"].map(|k| p.join(k))).flat_map(|p| folders(&p)) {
        // Algunos vienen dentro de otra carpeta.
        if !add(&folder) {
            folders(&folder).iter().for_each(|f| _ = add(f));
        }
    }
    let layer = |(id, variant): &Chosen| -> Option<Layer> {
        let (folder, name) = there.get(id)?;
        // La variante elegida, si el paquete trae varias.
        let variant = variant.as_ref().map(|s| (s.clone(), folder.join("subpacks").join(s))).filter(|v| v.1.is_dir());
        let folders = variant.iter().map(|v| v.1.clone()).chain([folder.clone()]).collect();
        Some(Layer { id: id.clone(), name: name.clone(), variant: variant.map(|v| v.0), folders })
    };
    chosen.iter().filter_map(layer).collect()
}

/// Los recursos del juego, sacados de su aplicación.
pub fn vanilla(content: &Path) -> Vanilla {
    Game { content: content.to_path_buf(), users: PathBuf::new() }.vanilla()
}

/// Lo que se guarda del juego: el jugador, sus movimientos y los dibujos que LeX
/// enseña o repinta. `path` es dentro de la carpeta de recursos del juego.
fn wanted(path: &str) -> bool {
    if matches!(path, "fonts/Mojangles.ttf" | "skin_packs/vanilla/steve.png") {
        return true;
    }
    let Some((layer, file)) = path.strip_prefix("resource_packs/").and_then(|p| p.split_once('/')) else { return false };
    if !(matches!(layer, "vanilla" | "vanilla_base") || layer.strip_prefix("vanilla_").is_some_and(|v| v.starts_with(|c: char| c.is_ascii_digit()))) {
        return false;
    }
    if let Some(all) = file.strip_prefix("__brarchive/").and_then(|f| f.strip_suffix(".brarchive")) {
        return ["entity", "render_controllers", "attachables", "animations", "textures", "textures/items", "textures/entity", "textures/misc", "textures/ui", "font", "ui"].contains(&all);
    }
    let Some((folder, name)) = file.rsplit_once('/') else { return false };
    match folder {
        "render_controllers" | "attachables" | "animations" | "textures/items" => true,
        "entity" => name == "player.entity.json",
        "ui" => name == "chat_screen.json",
        "textures" => name == "item_texture.json",
        "textures/entity" => name.starts_with("shield."),
        "textures/misc" => name.starts_with("enchanted_"),
        "textures/ui" => name.contains("heart") || name.starts_with("hotbar_") || name.starts_with("cross_hair") || name.contains("_effect."),
        "font" => name.starts_with("default8."),
        _ => false,
    }
}

fn stamp_of(p: &Path) -> String {
    let m = std::fs::metadata(p).ok();
    let when = m.as_ref().and_then(|m| m.modified().ok()?.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    format!("{} {} {when}", p.display(), m.map_or(0, |m| m.len()))
}

/// Saca de la aplicación del juego lo que LeX lee, si no estaba ya sacado de esa
/// misma. Devuelve de cuál es.
fn unpack(apps: &[PathBuf], to: &Path) -> Result<String, String> {
    let mark = apps.iter().map(|p| stamp_of(p)).chain([env!("CARGO_PKG_VERSION").to_string()]).collect::<Vec<_>>().join("\n");
    let note = to.join("de.txt");
    if std::fs::read_to_string(&note).is_ok_and(|t| t == mark) {
        return Ok(mark);
    }
    // En otra carpeta, para que nunca quede a medias.
    let part = to.with_extension("nuevo");
    _ = std::fs::remove_dir_all(&part);
    let mut count = 0;
    for app in apps {
        let zip = Zip::open(app).map_err(|e| format!("no se puede leer {}: {e}", app.display()))?;
        for e in &zip.entries {
            // Todo cuelga de una carpeta de la aplicación: `assets/assets/`.
            let Some(path) = ["resource_packs/", "fonts/", "skin_packs/"].iter().find_map(|k| e.name.strip_prefix("assets/").and_then(|n| Some(&n[n.find(k)?..]))).filter(|p| wanted(p)) else { continue };
            let at = part.join("data").join(path);
            std::fs::create_dir_all(at.parent().unwrap_or(&part)).map_err(|e| e.to_string())?;
            std::fs::write(&at, zip.read(e).map_err(|x| format!("{}: {x}", e.name))?).map_err(|e| e.to_string())?;
            count += 1;
        }
    }
    if count == 0 {
        return Err("la aplicación del juego no trae sus recursos donde siempre".into());
    }
    std::fs::write(part.join("de.txt"), &mark).map_err(|e| e.to_string())?;
    _ = std::fs::remove_dir_all(to);
    std::fs::rename(&part, to).map_err(|e| e.to_string())?;
    info!("sacados {count} archivos del juego");
    Ok(mark)
}

/// Escribe un archivo de forma que nunca quede a medias.
fn save(at: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let part = at.with_extension("lex-parte");
    std::fs::write(&part, bytes)?;
    std::fs::rename(&part, at)
}

/// LeX el primero de la lista, con su versión de ahora; lo demás, igual que estaba.
/// La primera vez se guarda una copia de la lista original.
fn on_top(home: &Path, version: &Json) -> std::io::Result<()> {
    let folder = home.join("minecraftpe");
    let at = folder.join("global_resource_packs.json");
    let Ok(old) = std::fs::read(&at) else {
        std::fs::create_dir_all(&folder)?;
        return save(&at, json!([{ "pack_id": ID, "version": version }]).to_string().as_bytes());
    };
    // Si no se entiende, no se toca: es del usuario.
    let Some(Json::Array(mut all)) = loose(&old) else { return Ok(()) };
    if all.first().is_some_and(|p| p["pack_id"] == ID && p["version"] == *version) {
        return Ok(());
    }
    let copy = at.with_extension("json.lex-backup");
    if !copy.exists() {
        std::fs::write(&copy, &old)?;
    }
    all.retain(|p| p["pack_id"].as_str().is_none_or(|i| !i.eq_ignore_ascii_case(ID)));
    all.insert(0, json!({ "pack_id": ID, "version": version }));
    save(&at, &serde_json::to_vec_pretty(&all).unwrap_or_default())
}

/// Deja escrito lo que llevas puesto, para que se vea aunque LeX no consiga hablar
/// con el juego. Normalmente lo dice LeX en vivo y esto no se usa.
fn wear(own: &mut Json, wearing: &Wearing) {
    let Some(lines) = own["scripts"]["pre_animation"].as_array_mut() else { return };
    for slot in Slot::ALL {
        let Some(i) = wearing.get(slot.key()).and_then(|w| w.as_deref()).and_then(|w| catalog::find(slot, w)) else { continue };
        let n = slot.index();
        let which = format!("variable.lex_i{n} = temp.lex_a > 0 ? temp.lex_a - 1 : ");
        let item = &catalog::of(slot)[i];
        let (start, frames, fps) = (catalog::picture(slot, i, 0.0), item.frames, item.fps);
        for line in lines.iter_mut() {
            let Some(text) = line.as_str().filter(|t| t.contains(&which)) else { continue };
            let mut new = text.replace(&format!("{which}0;"), &format!("{which}{};", i + 1));
            // Los efectos sueltos no tienen dibujo que elegir.
            if let Some(at) = new.find(&format!("variable.lex_x{n} = ")) {
                new = new[..at].to_string() + &new[at..].replacen(": 0 + math.mod(math.floor(query.life_time * 0.0), 1);", &format!(": {start} + math.mod(math.floor(query.life_time * {fps:.1}), {frames});"), 1);
            }
            *line = Json::String(new);
        }
    }
}

/// Cómo quieres el inicio del juego. `dir`: la carpeta privada de LeX; `home`: donde el
/// juego guarda sus opciones.
fn wanted_start(dir: &Path, home: &Path) -> Look {
    // Leerlo a mano: si el archivo está dañado, apartarlo le toca a LeX al abrirse.
    let raw = std::fs::read(crate::dir().join("client.json")).ok().and_then(|b| serde_json::from_slice(lex_core::config::strip_bom(&b)).ok());
    let config = raw.map(lex_core::Config::from_json).unwrap_or_default();
    let m = config.module(phone::START);
    let offset = Game::options(home).get("gfx_guiscale_offset").and_then(|v| v.parse().ok()).unwrap_or(0);
    Look {
        java: crate::sys::screen().filter(|_| m.enabled).map(|s| phone::start(s, offset, m.on("Tu personaje"))),
        // La que llevabas la última vez que jugaste.
        skin: std::fs::read(dir.join("skin.png")).ok().and_then(|b| body::decode(&b)).map(|p| Worn(Skin::new(p))),
    }
}

/// Cambia cuando el inicio se coloca de otra forma, para que se haga otra vez.
const PLACED: u32 = 3;

/// El inicio, con los botones del tamaño que pide un dedo y tu personaje algo más
/// pequeño: igual de grande, el nombre se mete debajo de los botones del juego.
fn title(look: &Look) -> Vec<(String, Vec<u8>)> {
    const PAGE: &str = "ui/start_screen.json";
    let Some(java) = look.java.filter(|j| j.doll && j.dots > 1 && look.skin.is_some()) else { return start::files(look) };
    let dots = java.dots * 3 / 4;
    let doll = Java { scale: java.scale * dots as f32 / java.dots as f32, dots, doll: true };
    let (mut files, small) = (start::files(&Look { java: Some(java), skin: None }), start::files(&Look { java: Some(doll), skin: look.skin.clone() }));
    let read = |files: &[(String, Vec<u8>)]| files.iter().find(|f| f.0 == PAGE).and_then(|f| serde_json::from_slice::<Json>(&f.1).ok());
    let (Some(mut page), Some(from)) = (read(&files), read(&small)) else { return start::files(look) };
    for (name, v) in from.as_object().into_iter().flatten().filter(|(n, _)| *n == "lex_viewer" || n.starts_with("lex_yo_")) {
        page[name] = v.clone();
    }
    // El nombre, con la letra de su tamaño.
    if let Some(name) = page.pointer_mut("/lex_viewer/controls/0/all/controls/0/name/controls/0/label@start.lex_text") {
        name["font_scale_factor"] = from["lex_text"]["font_scale_factor"].clone();
    }
    // Y un poco más abajo, donde no llega la frase amarilla del logo cuando es larga.
    let step = page.pointer("/lex_viewer/controls/0/all/controls/1/space/size/1").and_then(Json::as_f64);
    if let (Some(all), Some(step)) = (page.pointer_mut("/lex_viewer/controls/0/all"), step) {
        all["offset"] = json!([0, step * 5.0]);
    }
    files.retain(|f| f.0 != PAGE);
    files.push((PAGE.into(), serde_json::to_vec(&page).unwrap_or_default()));
    files.extend(small.into_iter().filter(|f| f.0.contains("/yo_")));
    files
}

/// Los paquetes que hay debajo, para saber si han cambiado.
fn below(layers: &[Layer]) -> Json {
    layers.iter().filter(|l| l.id != ID).map(|l| json!([l.id, l.variant, l.folders.iter().map(|f| stamp_of(&f.join("manifest.json"))).collect::<Vec<_>>()])).collect()
}

/// El paquete, ya guardado.
#[derive(PartialEq, Debug)]
struct Made {
    /// Los paquetes que necesita debajo.
    needs: Vec<String>,
    version: Json,
    /// Ha habido que hacer algo.
    changed: bool,
}

/// El juego lo encuentra en una de sus carpetas, y el primero de la lista.
fn show(home: &Path, made: &Made) -> Result<(), String> {
    std::fs::create_dir_all(home.join("resource_packs").join(build::FOLDER)).and_then(|()| on_top(home, &made.version)).map_err(|e| format!("no se puede poner en {}: {e}", home.display()))
}

/// Guarda el paquete en esa carpeta, hecho sobre los que tiene debajo.
fn put(folder: &Path, layers: &[Layer], content: &Path, shipped: &Path, from: &str, wearing: &Wearing, look: &Look) -> Result<Made, String> {
    let ours = json!([env!("CARGO_PKG_VERSION"), catalog::stamp(), stamp_of(shipped).rsplit_once(' ').map(|s| s.0.to_string())]);
    let mut note = json!({ "lex": ours, "juego": from, "debajo": below(layers), "puesto": wearing, "inicio": format!("{PLACED} {look:?}") });
    let read = |name: &str| std::fs::read(folder.join(name)).ok().and_then(|b| loose(&b));
    let (old, manifest) = (read(NOTE).unwrap_or_default(), read("manifest.json").unwrap_or_default());
    let version = manifest["header"]["version"][2].as_u64();
    let needed = |j: &Json| j["necesita"].as_array().into_iter().flatten().filter_map(|i| i.as_str().map(str::to_string)).collect::<Vec<_>>();
    let same = |keys: &[&str]| keys.iter().all(|k| old[*k] == note[*k]);
    if same(&["lex", "juego", "debajo", "puesto", "inicio"]) && version.is_some() {
        return Ok(Made { needs: needed(&old), version: manifest["header"]["version"].clone(), changed: false });
    }
    let failed = |e: std::io::Error| format!("no se puede escribir en {}: {e}", folder.display());
    let zip = Zip::open(shipped).map_err(|e| format!("faltan los cosméticos de LeX: {e}"))?;
    let vanilla = vanilla(content);
    // Los cosméticos solo se escriben otra vez si son otros.
    let fresh = !same(&["lex"]) || version.is_none();
    let mut files = Files::new();
    for e in zip.entries.iter().filter(|e| fresh || e.name == "lex.json") {
        files.insert(e.name.clone(), zip.read(e).map_err(|x| format!("{}: {x}", e.name))?);
    }
    let mut own = files.get("lex.json").and_then(|b| loose(b)).ok_or("los cosméticos de LeX están incompletos")?;
    if own["sello"] != catalog::stamp() {
        return Err("los cosméticos son de otra versión de LeX".into());
    }
    wear(&mut own["own"], wearing);
    files.insert("lex.json".into(), serde_json::to_vec(&own).unwrap_or_default());
    files.extend(crate::chat::files(&vanilla));
    files.extend(title(look));
    if fresh {
        build::write(folder, &files).map_err(failed)?;
    } else {
        // Mientras se cambia, el paquete no vale: si esto se corta, se rehace entero.
        _ = std::fs::remove_file(folder.join(NOTE));
        // El inicio de antes puede llevar más piezas que el de ahora.
        _ = std::fs::remove_file(folder.join("ui/start_screen.json"));
        _ = std::fs::remove_dir_all(folder.join("textures/ui/lex"));
        for (name, bytes) in &files {
            let at = folder.join(name);
            std::fs::create_dir_all(at.parent().unwrap_or(folder)).and_then(|()| std::fs::write(&at, bytes)).map_err(failed)?;
        }
    }
    let base = build::move_over(folder, layers, &vanilla)?.flatten();
    let needs: Vec<String> = base.into_iter().collect();
    let next = version.map_or(0, |v| v as u32 + 1);
    let mut last = Files::new();
    build::stamp(&mut last, next);
    for (name, bytes) in &last {
        save(&folder.join(name), bytes).map_err(failed)?;
    }
    note["necesita"] = json!(needs);
    save(&folder.join(NOTE), note.to_string().as_bytes()).map_err(failed)?;
    Ok(Made { needs, version: json!([1, 1, next]), changed: true })
}

/// Has cambiado de paquetes con el juego abierto: el de LeX pasa a estar hecho sobre los
/// de ahora. Se llama justo antes de que el juego los lea. Devuelve los que necesita
/// debajo, o `None` si no había nada que hacer.
pub fn follow(chosen: &[Chosen]) -> Result<Option<Vec<String>>, String> {
    let Some(content) = content() else { return Ok(None) };
    let (all, vanilla) = (places(), vanilla(&content));
    let mut needed = None;
    for (folder, home) in copies(&targets(&all)) {
        let Some(pair) = all.iter().find(|pair| pair.contains(home)) else { continue };
        needed = move_over(&folder, &layers(chosen, pair), &vanilla)?.or(needed);
    }
    if let Some(n) = &needed {
        light::follow();
        save(&crate::own().join("paquetes-base.json"), json!(n).to_string().as_bytes()).map_err(|e| e.to_string())?;
    }
    Ok(needed)
}

/// Lo mismo en una sola copia. Queda apuntado, para no repetirlo al abrir el juego.
fn move_over(folder: &Path, layers: &[Layer], vanilla: &Vanilla) -> Result<Option<Vec<String>>, String> {
    let note = folder.join(NOTE);
    // Sin esa nota, el paquete no está entero: se rehace al abrir el juego.
    let Some(mut old) = std::fs::read(&note).ok().and_then(|b| loose(&b)) else { return Ok(None) };
    let Some(from) = build::move_over(folder, layers, vanilla)? else { return Ok(None) };
    let needs: Vec<String> = from.into_iter().collect();
    (old["debajo"], old["necesita"]) = (below(layers), json!(needs));
    save(&note, old.to_string().as_bytes()).map_err(|e| format!("no se puede escribir en {}: {e}", folder.display()))?;
    Ok(Some(needs))
}

/// Deja el paquete puesto en el juego, el primero de la lista. Lo llama LeX al
/// cargarse, que es antes de que el juego lea sus paquetes. `alone`: LeX no va a
/// poder decirle al paquete qué llevas, así que se deja escrito en él.
pub fn install(root: &Path, dir: &Path, alone: bool) -> Result<(), String> {
    let begin = std::time::Instant::now();
    let apps = crate::sys::game_files();
    if apps.is_empty() {
        return Err("no se encuentra la aplicación del juego".into());
    }
    let from = unpack(&apps, &dir.join("juego"))?;
    let read = begin.elapsed();
    let wearing: Wearing = if alone { std::fs::read(dir.join("loadout.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() } else { Wearing::new() };
    let homes = targets(&places());
    if homes.is_empty() {
        return Err("no se encuentra dónde guarda sus datos el juego".into());
    }
    if !files::install(&dir.join("paquete")) {
        warning!("el juego no se deja llevar a la carpeta de LeX: el paquete va en las suyas");
    }
    // La que se está usando va la última: manda lo que necesite esa.
    let mut needed = None;
    for (folder, home) in copies(&homes) {
        match put(&folder, &active(home), &dir.join("juego"), &root.join(SHIPPED), &from, &wearing, &wanted_start(dir, home)) {
            Ok(made) => {
                for home in homes.iter().filter(|h| files::real().is_some() || *h == home) {
                    if let Err(e) = show(home, &made) {
                        warning!("{e}");
                    }
                }
                info!("cosméticos {} en {} (juego {read:.0?}, todo {:.0?})", if made.changed { "puestos" } else { "ya puestos" }, folder.display(), begin.elapsed());
                needed = Some(made.needs);
            }
            Err(e) => warning!("sin cosméticos en {}: {e}", folder.display()),
        }
    }
    let needed = needed.ok_or("no se pudieron poner los cosméticos")?;
    if let Some(full) = files::real() {
        light::install(&full, dir, Slot::ALL.map(wardrobe::worn));
    }
    save(&dir.join("paquetes-base.json"), json!(needed).to_string().as_bytes()).map_err(|e| e.to_string())
}

/// Hace `cosmeticos.zip`. Se usa al preparar LeX, no en el celular.
pub fn ship() -> Vec<u8> {
    let dir = std::env::temp_dir().join(format!("lex-cosmeticos-{}", std::process::id()));
    let entity = dir.join("data/resource_packs/vanilla/entity");
    // Un juego vacío: lo que dependa del de verdad se hace en cada celular, y de
    // Minecraft no sale nada con LeX.
    std::fs::create_dir_all(&entity).expect("la carpeta temporal se puede escribir");
    let empty = json!({ "minecraft:client_entity": { "description": { "identifier": "minecraft:player" } } });
    std::fs::write(entity.join("player.entity.json"), empty.to_string()).expect("la carpeta temporal se puede escribir");
    let vanilla = vanilla(&dir);
    let base = build::player(&[], &vanilla).expect("se acaba de escribir");
    let mut files = build::build(base, &[], &vanilla, &Wearing::new(), &Look::default(), 0);
    _ = std::fs::remove_dir_all(&dir);
    files.retain(|name, _| !name.starts_with("entity/") && !name.starts_with("ui/") && name != "manifest.json");
    let mut own: Json = serde_json::from_slice(&files["lex.json"]).expect("lo acaba de escribir");
    // Nunca está hecho sobre esto: al colocarlo siempre se le pone lo del juego.
    own["on"] = Json::Null;
    own["sello"] = json!(catalog::stamp());
    files.insert("lex.json".into(), serde_json::to_vec(&own).unwrap_or_default());
    crate::zip::pack(files.iter().map(|(n, b)| (n.as_str(), b.as_slice())))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Los botones, al tamaño del dedo; tu personaje, a tres cuartos, y con sus dibujos.
    #[test]
    fn the_doll_is_smaller_than_the_buttons() {
        let look = |skin: bool| Look { java: Some(phone::start([2408, 1080], -1, true)), skin: skin.then(|| Worn(Skin::default())) };
        let page = |files: &[(String, Vec<u8>)]| serde_json::from_slice::<Json>(&files.iter().find(|f| f.0 == "ui/start_screen.json").unwrap().1).unwrap();
        let (whole, ours) = (start::files(&look(true)), title(&look(true)));
        let (big, small) = (page(&whole), page(&ours));
        let who = "/lex_viewer/controls/0/all/controls/2/row/controls/0/who/size/1";
        let tall = [&big, &small].map(|p| p.pointer(who).unwrap().as_f64().unwrap());
        assert!((tall[1] / tall[0] - 0.75).abs() < 0.001, "{tall:?}");
        let name = small.pointer("/lex_viewer/controls/0/all/controls/0/name/controls/0/label@start.lex_text/font_scale_factor").unwrap().as_f64().unwrap();
        assert!((name / big["lex_text"]["font_scale_factor"].as_f64().unwrap() - 0.75).abs() < 0.01, "{name}");
        assert!(small.pointer("/lex_viewer/controls/0/all/offset/1").unwrap().as_f64().unwrap() > 0.0);
        assert_eq!((&big["lex_text"], &big["start_screen_content"], &big["lex_yo_1"]), (&small["lex_text"], &small["start_screen_content"], &small["lex_yo_1"]));
        // No falta ningún archivo de los de antes, ni hay dos con el mismo nombre.
        let names = |files: &[(String, Vec<u8>)]| {
            let mut n: Vec<String> = files.iter().map(|f| f.0.clone()).collect();
            n.sort();
            n
        };
        assert_eq!(names(&whole), names(&ours));
        assert_eq!(title(&look(false)).len(), start::files(&look(false)).len());
    }

    #[test]
    fn the_folder_in_use_is_the_one_last_written() {
        let root = std::env::temp_dir().join(format!("lex-casas-{}", std::process::id()));
        let all = [["a", "b"], ["c", "b"], ["d", "e"]].map(|pair| pair.map(|n| root.join(n)));
        let [[a, b], [c, _], [d, _]] = &all;
        for h in [a, b, d] {
            std::fs::create_dir_all(h.join("minecraftpe")).unwrap();
        }
        // Sin haber jugado, en todas las que existan, y una sola vez en cada una.
        assert_eq!(targets(&all), [a.clone(), b.clone(), d.clone()]);
        for h in [a, d] {
            std::fs::write(h.join("minecraftpe/options.txt"), "x:1").unwrap();
            std::thread::sleep(std::time::Duration::from_millis(30));
        }
        assert_eq!(newest(&all), Some(d.clone()));
        std::fs::write(a.join("minecraftpe/options.txt"), "x:2").unwrap();
        assert_eq!(newest(&all), Some(a.clone()));
        assert_eq!(newest(&[[b.clone(), c.clone()]]), None);
        // Donde se ha jugado va en las dos: el juego puede leerlo de cualquiera. La que se
        // usa, la última.
        std::fs::remove_file(d.join("minecraftpe/options.txt")).unwrap();
        assert_eq!(targets(&all), [b.clone(), a.clone()]);
        std::fs::remove_dir_all(root).unwrap();
    }

    /// Lee los paquetes igual que en PC.
    #[test]
    fn the_packs_below_are_the_same_as_on_the_pc() {
        let root = std::env::temp_dir().join(format!("lex-capas-{}", std::process::id()));
        let users = root.join("minecraft/_shared");
        let pair = ["internal", "external"].map(|k| users.join(k).join(GAMES));
        let write = |at: PathBuf, text: &str| {
            std::fs::create_dir_all(at.parent().unwrap()).unwrap();
            std::fs::write(at, text).unwrap();
        };
        let manifest = |id: &str| format!(r#"{{"header":{{"uuid":"{id}","name":"Paquete {id}"}}}}"#);
        write(pair[0].join("resource_packs/uno/manifest.json"), &manifest("AAAA"));
        write(pair[0].join("resource_packs/uno/subpacks/corto/a.json"), "{}");
        write(pair[1].join("resource_packs/fuera/dentro/manifest.json"), &manifest("bbbb"));
        write(pair[1].join("development_resource_packs/tres/manifest.json"), &manifest("cccc"));
        write(pair[0].join("minecraftpe/global_resource_packs.json"), r#"[{"pack_id":"bbbb"},{"pack_id":"no-esta"},{"pack_id":"aaaa","subpack":"corto"},{"pack_id":"cccc","subpack":"otro"}]"#);
        let mine = beneath(&pair[0], &pair);
        assert_eq!(mine.iter().map(|l| l.id.as_str()).collect::<Vec<_>>(), ["bbbb", "aaaa", "cccc"]);
        assert_eq!((mine[1].variant.as_deref(), mine[1].folders.len(), mine[2].variant.as_deref()), (Some("corto"), 2, None));
        assert_eq!(mine, Game { content: root.clone(), users }.active(&pair[0]));
        assert!(beneath(&pair[1], &pair).is_empty());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn only_what_is_read_comes_out_of_the_game() {
        for yes in ["fonts/Mojangles.ttf", "skin_packs/vanilla/steve.png", "resource_packs/vanilla/entity/player.entity.json", "resource_packs/vanilla_1.21.90/__brarchive/textures/items.brarchive", "resource_packs/vanilla/textures/ui/hotbar_0.png", "resource_packs/vanilla_base/textures/ui/heart_half.png"] {
            assert!(wanted(yes), "{yes}");
        }
        for no in ["resource_packs/vanilla_music/sounds/a.fsb", "resource_packs/vanilla/__brarchive/font/smooth.brarchive", "resource_packs/vanilla/textures/ui/panorama_0.png", "resource_packs/chemistry/entity/player.entity.json", "skin_packs/vanilla/skins.json"] {
            assert!(!wanted(no), "{no}");
        }
    }

    /// De principio a fin con el juego de este PC, si está: se coloca, no se repite, y
    /// al cambiar de paquetes o de juego se rehace lo justo.
    #[test]
    fn it_goes_into_the_game_and_stays_first() {
        let Some(real) = Game::find() else { return };
        let root = std::env::temp_dir().join(format!("lex-colocar-{}", std::process::id()));
        let home = root.join("minecraft/_shared/external/games/com.mojang");
        let pack = home.join("resource_packs/pvp");
        std::fs::create_dir_all(pack.join("entity")).unwrap();
        std::fs::create_dir_all(home.join("minecraftpe")).unwrap();
        std::fs::write(pack.join("manifest.json"), r#"{"header":{"uuid":"AAAA","name":"PvP","version":[1,0,0]}}"#).unwrap();
        let list = home.join("minecraftpe/global_resource_packs.json");
        std::fs::write(&list, r#"[{"pack_id":"aaaa","version":[1,0,0]}]"#).unwrap();
        let shipped = root.join(SHIPPED);
        std::fs::write(&shipped, ship()).unwrap();
        let nothing = Wearing::new();
        let folder = home.join("resource_packs").join(build::FOLDER);
        let look = |on: bool| Look { java: on.then(|| phone::start([2400, 1080], -1, true)), skin: Some(Worn(Skin::default())) };
        let with = |from: &str, on: bool| -> Result<(Vec<String>, bool), String> {
            let made = put(&folder, &active(&home), &real.content, &shipped, from, &nothing, &look(on))?;
            show(&home, &made)?;
            Ok((made.needs, made.changed))
        };
        let put = |from: &str| with(from, true);
        let read = |p: &str| loose(&std::fs::read(home.join(p)).unwrap()).unwrap();
        let version = || read("resource_packs/LeX_Cosmetics/manifest.json")["header"]["version"][2].as_u64().unwrap();

        assert_eq!(put("uno"), Ok((vec![], true)));
        let entity = read("resource_packs/LeX_Cosmetics/entity/player.entity.json");
        let d = &entity["minecraft:client_entity"]["description"];
        assert!(d["geometry"]["default"].is_string() && d["animations"]["lex"].is_string());
        assert!(home.join("resource_packs/LeX_Cosmetics/ui/chat_screen.json").exists());
        let now = read("minecraftpe/global_resource_packs.json");
        assert_eq!((now[0]["pack_id"].as_str(), now[1]["pack_id"].as_str(), now.as_array().unwrap().len()), (Some(ID), Some("aaaa"), 2));
        // La segunda vez no hay nada que hacer.
        let first = version();
        assert_eq!(put("uno"), Ok((vec![], false)));
        assert_eq!(version(), first);
        // Quitas el inicio de Java: solo queda tu personaje, y no lo que sobra.
        let there = |name: &str| folder.join(name).exists();
        assert!(there("ui/start_screen.json") && there("textures/ui/lex/ancho.png") && there("textures/ui/lex/yo_0.png"));
        assert_eq!((with("uno", false), with("uno", false)), (Ok((vec![], true)), Ok((vec![], false))));
        assert!(there("ui/start_screen.json") && !there("textures/ui/lex/ancho.png") && there("textures/ui/lex/yo_0.png"));
        assert_eq!(put("uno"), Ok((vec![], true)));
        assert!(there("textures/ui/lex/ancho.png"));
        let first = version();
        // El juego se actualiza, o un paquete trae su propio jugador.
        assert_eq!(put("dos"), Ok((vec![], true)));
        assert_eq!(version(), first + 1);
        std::fs::write(pack.join("entity/player.entity.json"), entity.to_string().replace("lex", "otro")).unwrap();
        std::fs::write(pack.join("manifest.json"), r#"{"header":{"uuid":"AAAA","name":"PvP con jugador","version":[1,0,1]}}"#).unwrap();
        assert_eq!(put("dos"), Ok((vec!["aaaa".to_string()], true)));
        assert_eq!(put("dos"), Ok((vec!["aaaa".to_string()], false)));
        // Lo quitas jugando y lo vuelves a poner: se adapta y al abrir ya está hecho.
        let pair = [home.clone(), home.clone()];
        let vanilla = vanilla(&real.content);
        let change = |ids: &[&str]| move_over(&folder, &layers(&ids.iter().map(|i| (i.to_string(), None)).collect::<Vec<_>>(), &pair), &vanilla);
        assert_eq!((change(&["aaaa"]), change(&[]), change(&[])), (Ok(None), Ok(Some(vec![])), Ok(None)));
        std::fs::write(&list, format!(r#"[{{"pack_id":"{ID}","version":[1,1,{}]}}]"#, version())).unwrap();
        assert_eq!(put("dos"), Ok((vec![], false)));
        assert_eq!(change(&["aaaa"]), Ok(Some(vec!["aaaa".to_string()])));
        std::fs::remove_dir_all(&root).unwrap();
    }

    /// Con la aplicación de un celular de verdad: `LEX_APKS`, la carpeta con sus `.apk`.
    #[test]
    fn a_real_phone_app_has_all_it_needs() {
        let Some(from) = std::env::var_os("LEX_APKS") else { return };
        let apps: Vec<PathBuf> = std::fs::read_dir(from).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "apk")).collect();
        let root = std::env::temp_dir().join(format!("lex-apks-{}", std::process::id()));
        let (content, home) = (root.join("juego"), root.join("casa").join(GAMES));
        std::fs::create_dir_all(home.join("minecraftpe")).unwrap();
        let shipped = root.join(SHIPPED);
        std::fs::write(&shipped, ship()).unwrap();
        let begin = std::time::Instant::now();
        let mark = unpack(&apps, &content).unwrap();
        let out = begin.elapsed();
        assert_eq!(unpack(&apps, &content), Ok(mark.clone()));
        let again = begin.elapsed() - out;
        assert_eq!(put(&home.join("resource_packs").join(build::FOLDER), &[], &content, &shipped, &mark, &Wearing::new(), &Look::default()), Ok(Made { needs: vec![], version: json!([1, 1, 0]), changed: true }));
        println!("sacarlo del juego {out:?}, comprobarlo {again:?}, colocarlo {:?}", begin.elapsed() - out - again);
        let pack = home.join("resource_packs").join(build::FOLDER);
        for name in ["entity/player.entity.json", "ui/chat_screen.json", "manifest.json", NOTE] {
            assert!(pack.join(name).metadata().is_ok_and(|m| m.len() > 60), "{name}");
        }
        let v = vanilla(&content);
        for name in ["textures/ui/heart", "textures/ui/heart_half", "textures/ui/hotbar_0", "textures/ui/cross_hair", "textures/items/diamond_sword", "textures/items/netherite_helmet", "textures/entity/shield"] {
            assert!(v.read(&format!("{name}.png")).is_some(), "{name}");
        }
        std::fs::remove_dir_all(&root).unwrap();
    }

    /// Lo que se escribe al colocarlo es igual que hacerlo entero con eso puesto.
    #[test]
    fn what_you_wear_is_written_like_on_the_pc() {
        let wearing: Wearing = Slot::ALL.into_iter().map(|s| (s.key().to_string(), catalog::of(s).last().map(|i| i.id.to_string()))).collect();
        let dir = std::env::temp_dir().join(format!("lex-puesto-{}", std::process::id()));
        let entity = dir.join("data/resource_packs/vanilla/entity");
        std::fs::create_dir_all(&entity).unwrap();
        std::fs::write(entity.join("player.entity.json"), r#"{"minecraft:client_entity":{"description":{"identifier":"minecraft:player"}}}"#).unwrap();
        let vanilla = vanilla(&dir);
        let made = |w: &Wearing| -> Json { serde_json::from_slice(&build::build(build::player(&[], &vanilla).unwrap(), &[], &vanilla, w, &Look::default(), 0)["lex.json"]).unwrap() };
        let (mut mine, theirs) = (made(&Wearing::new()), made(&wearing));
        assert_ne!(mine["own"], theirs["own"]);
        wear(&mut mine["own"], &wearing);
        assert_eq!(mine["own"], theirs["own"]);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
