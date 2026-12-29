//! Los iconos de armadura y el cuadro de la barra de objetos, tal como los ve
//! el jugador con sus paquetes puestos.

use std::collections::HashMap;

use serde_json::Value as Json;

use crate::source::{Layer, Vanilla, loose};
use crate::Image;

/// Nombre en LeX, nombre en el juego y sitio en la lista antigua del juego.
const MATERIALS: [(&str, &str, Option<usize>); 8] =
    [("cuero", "leather", Some(0)), ("malla", "chainmail", Some(1)), ("hierro", "iron", Some(2)), ("oro", "gold", Some(3)), ("diamante", "diamond", Some(4)), ("tortuga", "turtle", None), ("netherita", "netherite", None), ("cobre", "copper", None)];
const PIECES: [(&str, &str); 4] = [("casco", "helmet"), ("peto", "chestplate"), ("pantalon", "leggings"), ("botas", "boots")];

/// Color del cuero sin teñir.
const LEATHER: [u32; 3] = [160, 101, 64];

pub struct Source<'a> {
    pub layers: &'a [Layer],
    pub vanilla: &'a Vanilla,
    /// Qué imagen usa cada objeto.
    paths: HashMap<String, Json>,
}

impl<'a> Source<'a> {
    pub fn new(layers: &'a [Layer], vanilla: &'a Vanilla) -> Source<'a> {
        const MAP: &str = "textures/item_texture.json";
        let mut paths = HashMap::new();
        // De abajo arriba: manda el último que escribe.
        let maps = vanilla.every(MAP).into_iter().rev().chain(layers.iter().rev().filter_map(|l| l.read(MAP)));
        for j in maps.filter_map(|b| loose(&b)) {
            if let Some(all) = j["texture_data"].as_object() {
                paths.extend(all.iter().map(|(k, v)| (k.clone(), v["textures"].clone())));
            }
        }
        Source { layers, vanilla, paths }
    }

    /// Una imagen por su ruta sin extensión. Los paquetes protegidos no se
    /// pueden leer: se pasa al siguiente.
    pub fn image(&self, path: &str) -> Option<Image> {
        let path = path.strip_suffix(".png").or(path.strip_suffix(".tga")).unwrap_or(path);
        let names = [format!("{path}.png"), format!("{path}.tga")];
        let packs = self.layers.iter().find_map(|l| names.iter().find_map(|n| Image::decode(&l.read(n)?)));
        packs.or_else(|| names.iter().find_map(|n| Image::decode(&self.vanilla.read(n)?)))
    }

    fn item(&self, key: &str, index: Option<usize>) -> Option<Image> {
        let path = |v: &Json| v.as_str().or(v["path"].as_str()).map(str::to_string);
        let found = self.paths.get(key).and_then(|v| match index {
            Some(i) => path(v.get(i)?),
            None => path(v).or_else(|| path(v.get(0)?)),
        });
        self.image(&found?)
    }
}

/// El cuero viene en gris y el juego lo tiñe donde no es opaco del todo.
fn dye(mut i: Image) -> Image {
    if i.px.iter().any(|p| p[3] > 0 && p[3] < 255) {
        for p in &mut i.px {
            if p[3] > 0 && p[3] < 255 {
                for (c, tint) in p.iter_mut().zip(LEATHER) {
                    *c = (u32::from(*c) * tint / 255) as u8;
                }
                p[3] = 255;
            }
        }
    }
    i
}

/// Cada pieza (`diamante_casco`…), los élitros (`elytra`), los efectos de poción
/// (`effect_speed`…) y el cuadro (`cuadro`).
pub fn all(source: &Source) -> Vec<(String, Image)> {
    let mut out = Vec::new();
    for (name, english, old) in MATERIALS {
        for (piece, kind) in PIECES {
            let own = format!("{english}_{kind}");
            let found = source.item(&own, None).or_else(|| old.and_then(|i| source.item(kind, Some(i)))).or_else(|| source.image(&format!("textures/items/{own}")));
            if let Some(i) = found {
                out.push((format!("{name}_{piece}"), if english == "leather" { dye(i) } else { i }));
            }
        }
    }
    out.extend(tools(source));
    // Los de los efectos de poción miden 18 píxeles.
    out.extend(lex_core::effects::ALL.iter().filter_map(|e| {
        // El veneno mortal se enseña como el normal.
        let shown = if e.id == "fatal_poison" { "poison" } else { e.id };
        Some((format!("effect_{}", e.id), source.image(&format!("textures/ui/{shown}_effect"))?))
    }));
    out.extend(source.item("elytra", Some(0)).or_else(|| source.image("textures/items/elytra")).map(|i| ("elytra".into(), i)));
    out.extend(slot(source).map(|i| ("cuadro".into(), i)));
    for (_, i) in &mut out {
        // Con más detalle del que cabe en pantalla solo se ganaría ruido.
        while i.w.min(i.h) >= 128 {
            *i = i.half();
        }
    }
    out
}

/// Armas y herramientas, con el nombre que les da el juego (`diamond_sword`…).
fn tools(source: &Source) -> Vec<(String, Image)> {
    // El sitio de cada material en las listas del juego y cómo lo llama en ellas.
    const KINDS: [&str; 5] = ["sword", "pickaxe", "axe", "shovel", "hoe"];
    const MADE_OF: [(&str, &str); 7] = [("wooden", "wood"), ("stone", "stone"), ("iron", "iron"), ("golden", "gold"), ("diamond", "diamond"), ("netherite", "netherite"), ("copper", "copper")];
    const OTHERS: [(&str, &str); 10] = [
        ("bow", "bow_standby"),
        ("crossbow", "crossbow_standby"),
        ("trident", "trident"),
        ("mace", "mace"),
        ("fishing_rod", "fishing_rod"),
        ("shears", "shears"),
        ("flint_and_steel", "flint_and_steel"),
        ("brush", "brush"),
        ("carrot_on_a_stick", "carrot_on_a_stick"),
        ("warped_fungus_on_a_stick", "warped_fungus_on_a_stick"),
    ];
    let mut out = Vec::new();
    for (i, (name, short)) in MADE_OF.into_iter().enumerate() {
        for kind in KINDS {
            let found = source.item(kind, Some(i)).or_else(|| source.image(&format!("textures/items/{short}_{kind}")));
            out.extend(found.map(|i| (format!("{name}_{kind}"), i)));
        }
        out.extend(source.item(&format!("{short}_spear"), None).map(|i| (format!("{name}_spear"), i)));
    }
    for (name, key) in OTHERS {
        out.extend(source.item(key, None).map(|i| (name.into(), i)));
    }
    // El escudo no tiene icono propio: se recorta su cara de delante.
    if let Some(all) = source.image("textures/entity/shield").filter(|i| i.w >= 64) {
        let k = all.w / 64;
        let mut icon = Image::new(24 * k, 24 * k);
        for y in 0..22 * k {
            for x in 0..12 * k {
                icon.set(6 * k + x, k + y, all.get(k + x, k + y));
            }
        }
        out.push(("shield".into(), icon));
    }
    out
}

/// Un cuadro de la barra con sus dos bordes.
fn slot(source: &Source) -> Option<Image> {
    let get = |name: &str| source.image(&format!("textures/ui/{name}"));
    let (start, middle, end) = (get("hotbar_start_cap")?, get("hotbar_0")?, get("hotbar_end_cap")?);
    // Los bordes pueden venir a otro tamaño que el centro.
    let fit = |i: &Image| {
        let w = (i.w * middle.h).div_ceil(i.h.max(1)).max(1);
        let mut out = Image::new(w, middle.h);
        for y in 0..out.h {
            for x in 0..w {
                out.set(x, y, i.get(x * i.w / w, y * i.h / out.h));
            }
        }
        out
    };
    let (start, end) = (fit(&start), fit(&end));
    let mut out = Image::new(start.w + middle.w + end.w, middle.h);
    out.paste(&start, 0, 0);
    out.paste(&middle, start.w, 0);
    out.paste(&end, start.w + middle.w, 0);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive::build;

    fn flat(w: usize, h: usize, c: [u8; 4]) -> Vec<u8> {
        Image { w, h, px: vec![c; w * h] }.png()
    }

    #[test]
    fn the_users_pack_goes_before_the_game() {
        let root = std::env::temp_dir().join(format!("lex-iconos-{}", std::process::id()));
        let put = |path: &str, bytes: &[u8]| {
            let p = root.join(path);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, bytes).unwrap();
        };
        let (gray, blue, green, red) = ([90, 90, 90, 255], [0, 0, 255, 255], [0, 255, 0, 255], [255, 0, 0, 255]);
        let old = br#"{"texture_data":{"helmet":{"textures":["a","b","textures/items/iron_helmet","c","textures/items/diamond_helmet"]}}}"#;
        put("juego/data/resource_packs/vanilla/__brarchive/textures.brarchive", &build(&[("item_texture.json", old)]));
        put("juego/data/resource_packs/vanilla/__brarchive/textures/items.brarchive", &build(&[("iron_helmet.png", &flat(16, 16, gray)), ("diamond_helmet.png", &flat(16, 16, blue)), ("elytra.png", &flat(16, 16, gray))]));
        put("juego/data/resource_packs/vanilla/__brarchive/textures/ui.brarchive", &build(&[("hotbar_start_cap.png", &flat(1, 22, gray)), ("hotbar_0.png", &flat(20, 22, blue)), ("hotbar_end_cap.png", &flat(1, 22, gray))]));
        put("usuarios/1/games/com.mojang/resource_packs/pvp/manifest.json", br#"{"header":{"uuid":"AAAA","name":"PvP"}}"#);
        put("usuarios/1/games/com.mojang/resource_packs/pvp/textures/items/diamond_helmet.png", &flat(32, 32, green));
        put("usuarios/1/games/com.mojang/resource_packs/pvp/subpacks/hd/textures/items/elytra.png", &flat(256, 256, red));
        put("usuarios/1/games/com.mojang/minecraftpe/global_resource_packs.json", br#"[{"pack_id":"aaaa","subpack":"hd","version":[1,0,0]},{"pack_id":"no-instalado"}]"#);
        put("usuarios/1/games/com.mojang/minecraftpe/options.txt", b"gfx_guiscale_offset:-2\n");
        let game = crate::Game { content: root.join("juego"), users: root.join("usuarios") };
        let home = game.current().unwrap();
        assert_eq!(crate::Game::options(&home)["gfx_guiscale_offset"], "-2");
        let layers = game.active(&home);
        assert_eq!(layers.iter().map(|l| l.name.as_str()).collect::<Vec<_>>(), ["PvP"]);
        let vanilla = game.vanilla();
        let all: HashMap<String, Image> = all(&Source::new(&layers, &vanilla)).into_iter().collect();
        assert_eq!((all["diamante_casco"].w, all["diamante_casco"].get(0, 0)), (32, green));
        assert_eq!(all["hierro_casco"].get(0, 0), gray);
        assert_eq!((all["elytra"].w, all["elytra"].get(3, 3)), (64, red));
        assert_eq!((all["cuadro"].w, all["cuadro"].h, all["cuadro"].get(0, 5), all["cuadro"].get(1, 5)), (22, 22, gray, blue));
        assert!(!all.contains_key("oro_botas"));
        std::fs::remove_dir_all(root).unwrap();
    }

    /// Con el juego de verdad, si está instalado en este PC.
    #[test]
    fn the_installed_game_has_every_piece() {
        let Some(game) = crate::Game::find() else { return };
        let vanilla = game.vanilla();
        let found = all(&Source::new(&[], &vanilla));
        // Armaduras: siete materiales enteros y la tortuga, que solo tiene casco.
        // Herramientas: siete materiales por seis. Doce cosas sueltas más (arco,
        // tridente, escudo…) y el cuadro. Efectos de poción: todos menos los tres que
        // el juego no llega a enseñar, porque duran un instante.
        assert_eq!(found.len(), 7 * 4 + 1 + 7 * 6 + 12 + 1 + (38 - 3), "{:?}", found.iter().map(|f| &f.0).collect::<Vec<_>>());
        for e in ["speed", "strength", "fatal_poison", "breath_of_the_nautilus"] {
            assert!(found.iter().any(|(n, i)| *n == format!("effect_{e}") && i.w >= 16), "{e}");
        }
        assert!(found.iter().all(|(_, i)| i.px.iter().any(|p| p[3] > 0)));
    }
}
