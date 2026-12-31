//! La sección «Armas» dentro del juego: la espada, el pico, el hacha, la pala, la azada o
//! el arco que lleves de verdad, con el modelo del diseño que hayas elegido.
//!
//! Para cada objeto el juego mira si hay un modelo que lo sustituya, y el nuestro solo dice
//! que sí cuando el cliente contesta que hay un diseño puesto: sin cliente, con el módulo
//! apagado o en manos de otro sale el objeto de siempre.
//!
//! Con tus ojos va pegado a la vista y repite, giro a giro, lo que hace Java con lo que
//! llevas en la mano; desde fuera cuelga del puño.
//!
//! Abrir un archivo le cuesta al juego unas centésimas, y montar un modelo también: por eso
//! todos los diseños de una herramienta van en el mismo dibujo, uno al lado de otro, con su
//! luz debajo, y lo que brilla son huesos aparte del mismo modelo. A lo que se lleva en la
//! mano el juego no le deja mover el dibujo: usa ese hueco para el brillo de los
//! encantamientos. La luz va quieta, y lo que se mueve son sus piezas.
//!
//! Variables del arma: `lex_d` el diseño, desde 1; `lex_k` la mano (1 derecha, −1 izquierda);
//! `lex_ps` y `lex_px`, `lex_py`, `lex_pz` lo que pide «Objeto en la mano», y `lex_pe` lo que
//! baja al cambiar de objeto; `lex_t` por dónde va el golpe, y `lex_g` y `lex_j` las dos curvas
//! de Java que salen de él; `lex_l` lo tensado con la curva de Java y `lex_o` lo que tiembla.
//! Las que usan los modelos: `lex_swing`, `lex_pull`, `lex_loose` y `lex_aim`.

use lex_core::channel::{self, DOLL, ask, value};
use lex_cosmetics::arms::{self, DENSITY, Design, Display, Lamp, TIERS, Tool};
use lex_cosmetics::catalog::Slot;
use lex_cosmetics::model::{Model, Picture, Sheet, V3};
use serde_json::{Map, Value as Json, json};

use crate::build::{Files, list, png, table, text};
use crate::source::{Layer, Vanilla};

/// Un hueso por cada giro de los de Java, uno dentro de otro. Del último cuelga el arma.
const CHAIN: [&str; 6] = ["lexMandoBase", "lexMandoGira", "lexMandoBaja", "lexMandoVuelve", "lexMandoPone", "lexMandoPuno"];
/// El punto del modelo que el juego hace coincidir con el hueso del que cuelga.
const HOOK: V3 = [0.0, 24.0, 0.0];
/// Dónde tiene el jugador el hueso de lo que lleva en la mano derecha.
const FIST: V3 = [-6.0, 15.0, 1.0];
/// Tus ojos, contados desde el cuerpo, que es de donde cuelga en primera persona. Medido en
/// el juego.
const EYES: V3 = [0.0, 3.52, 0.0];
/// Unidades del modelo en un bloque.
const BLOCK: f32 = 16.0;
/// Cómo empiezan los huesos de lo que brilla.
const LIT: &str = "lexLuz_";

/// De quién es: en los retratos siempre tuya. Sin jugador detrás, preguntar por él da error.
const MINE: &str = "(query.is_in_ui ? 1 : query.is_local_player)";
/// Lo que se tensa el arco antes de que cuente como un disparo.
const ENOUGH: f32 = 0.1;

/// Un número en una fórmula, corto.
fn n(v: f32) -> String {
    let v = (v * 10000.0).round() / 10000.0;
    format!("{}", if v == 0.0 { 0.0 } else { v })
}

/// El diseño que toca, según el cliente: 0 si hay que dejar el objeto como está.
fn which(tool: Tool) -> String {
    ask(channel::EQUIPPED, &[&Slot::Arm(tool).index().to_string(), "2", MINE])
}

/// Lo que hay que saber de un diseño para meterlo en el paquete: sus dos modelos, el de lo de
/// metal y el de lo que brilla, con sus dibujos, y cómo se mueve.
struct Made {
    models: [Model; 2],
    sheets: [Sheet; 2],
    motions: Map<String, Json>,
    before: String,
}

/// Lo cuelga de la cadena de giros.
fn hung(mut m: Model) -> Model {
    let mut all = Model::new();
    let mut parent = "";
    for name in CHAIN {
        all.bone(name, parent, HOOK);
        parent = name;
    }
    arms::moved(&mut m, HOOK);
    if let Some(root) = m.bones.first_mut() {
        root.parent = parent.into();
    }
    all.bones.append(&mut m.bones);
    all
}

fn make(d: &Design) -> Made {
    let parts = d.parts();
    let before = parts.metal.before.join(" ");
    let (metal, light) = (hung(parts.metal), hung(parts.light));
    let tiers = if d.tool == Tool::Bow { 1 } else { TIERS.len() };
    // Los que alumbran del color del material tienen un dibujo para cada uno.
    let sheets = [metal.paint(DENSITY, tiers), light.paint(DENSITY, if d.lamp == Lamp::Tier { d.frames } else { 1 })];
    let mut motions = light.motions();
    motions.extend(metal.motions());
    // El destello al soltar la cuerda solo sale disparado con tus ojos, y eso los
    // movimientos se lo pueden preguntar al juego.
    let motions = motions.into_iter().map(|(bone, how)| (bone, asked(how))).collect();
    Made { models: [metal, light], sheets, motions, before }
}
fn asked(how: Json) -> Json {
    match how {
        Json::String(s) => json!(s.replace("variable.lex_aim", "(c.is_first_person ? 1 : 0)")),
        Json::Array(a) => a.into_iter().map(asked).collect(),
        Json::Object(o) => o.into_iter().map(|(k, v)| (k, asked(v))).collect::<Map<_, _>>().into(),
        other => other,
    }
}

/// Coloca unos dibujos uno al lado de otro: les deja apuntado el tamaño del conjunto y dónde
/// está ahora cada cara, y devuelve en qué columna empieza cada uno.
fn beside<'a>(sheets: impl Iterator<Item = &'a mut Sheet>) -> Vec<usize> {
    let mut all: Vec<&mut Sheet> = sheets.collect();
    let size = [all.iter().map(|s| s.size[0]).sum(), all.iter().map(|s| s.size[1]).max().unwrap_or(0)];
    let mut x = 0;
    all.iter_mut()
        .map(|s| {
            let at = x;
            s.places.values_mut().for_each(|p| p[0] += at);
            x += s.size[0];
            s.size = size;
            at
        })
        .collect()
}

/// Junta unos dibujos en uno, cada uno en su columna y con el momento que diga `which`.
fn joined(sheets: &[&Sheet], at: &[usize], which: impl Fn(&Sheet) -> usize) -> Picture {
    let [w, h] = sheets.first().map_or([1, 1], |s| s.size);
    let mut all = Picture::new(w, h);
    for (s, x) in sheets.iter().zip(at) {
        let p = &s.frames[which(s)];
        for (y, line) in p.px.chunks_exact(p.w).enumerate() {
            all.px[y * w + x..][..p.w].copy_from_slice(line);
        }
    }
    all
}

/// Las hojas de una herramienta: arriba lo de metal y debajo lo que brilla, una para cada
/// material. Deja apuntado en cada modelo dónde ha quedado lo suyo.
fn pages(made: &mut [Made], tiers: usize) -> Vec<Picture> {
    let columns = [0, 1].map(|c| beside(made.iter_mut().map(|m| &mut m.sheets[c])));
    let halves: Vec<[Picture; 2]> = (0..tiers).map(|tier| [0, 1].map(|c| joined(&made.iter().map(|m| &m.sheets[c]).collect::<Vec<_>>(), &columns[c], |s| tier.min(s.frames.len() - 1)))).collect();
    let [top, low] = [0, 1].map(|c| made.first().map_or([1, 1], |m| m.sheets[c].size));
    let size = [top[0].max(low[0]), top[1] + low[1]];
    for m in made {
        m.sheets[1].places.values_mut().for_each(|p| p[1] += top[1]);
        m.sheets.iter_mut().for_each(|s| s.size = size);
    }
    halves
        .into_iter()
        .map(|both| {
            let mut all = Picture::new(size[0], size[1]);
            for (p, from) in both.iter().zip([0, top[1]]) {
                for (y, line) in p.px.chunks_exact(p.w).enumerate() {
                    all.px[(from + y) * size[0]..][..p.w].copy_from_slice(line);
                }
            }
            all
        })
        .collect()
}

/// Los dos modelos de un diseño en uno: lo que brilla cuelga del hueso que lo movía.
fn whole(m: &Made, id: &str) -> Json {
    let mut shape = m.models[0].geometry(id, &m.sheets[0]);
    let light = m.models[1].geometry(id, &m.sheets[1]);
    let bones = list(&mut shape, "bones");
    for mut b in light["bones"].as_array().cloned().unwrap_or_default() {
        let (name, cubes) = (b["name"].clone(), b.as_object_mut().and_then(|b| b.remove("cubes")));
        let pivot = b["pivot"].clone();
        if !bones.iter().any(|other| other["name"] == name) {
            bones.push(b);
        }
        if let Some(cubes) = cubes {
            bones.push(json!({ "name": format!("{LIT}{}", name.as_str().unwrap_or_default()), "parent": name, "pivot": pivot, "cubes": cubes }));
        }
    }
    shape
}

/// Cómo la coloca Java con tus ojos: quieta y golpeando. Con «Objeto en la mano» encoge
/// hacia el sitio de la mano y se aparta, igual que los objetos del juego.
fn seen() -> Json {
    let d = arms::SEEN;
    let (k, size) = ("variable.lex_k", "variable.lex_ps");
    let at = |i: usize, more: String| format!("{} + {more}", n(EYES[i]));
    json!({
        CHAIN[0]: {
            "position": [
                at(0, format!("{k} * ({} - {} * {size} * variable.lex_g) + variable.lex_px", n(0.56 * BLOCK), n(0.4 * BLOCK))),
                at(1, format!("{size} * ({} * math.sin(math.sqrt(variable.lex_t) * 360) - variable.lex_pe) - {} + variable.lex_py", n(0.2 * BLOCK), n(0.52 * BLOCK))),
                at(2, format!("{size} * {} * math.sin(variable.lex_t * 180) + {} + variable.lex_pz", n(0.2 * BLOCK), n(0.72 * BLOCK))),
            ],
            "scale": size,
        },
        CHAIN[1]: { "rotation": [0, format!("{k} * (20 * variable.lex_j - 45)"), 0] },
        CHAIN[2]: { "rotation": ["-80 * variable.lex_g", 0, format!("20 * {k} * variable.lex_g")] },
        CHAIN[3]: { "rotation": [0, format!("45 * {k}"), 0] },
        CHAIN[4]: { "position": [format!("{} * {k}", n(d.shift[0])), d.shift[1], -d.shift[2]], "rotation": [0, 90, 0] },
        // En el dibujo del juego va en diagonal; el modelo está de pie.
        CHAIN[5]: { "rotation": [0, 0, 45.0 - d.turn[2]], "scale": d.size },
    })
}

/// Lo mismo, tensando el arco.
fn drawn() -> Json {
    let d = arms::SEEN;
    let (k, size) = ("variable.lex_k", "variable.lex_ps");
    let l = "variable.lex_l";
    let at = |i: usize, more: String| format!("{} + {more}", n(EYES[i]));
    json!({
        CHAIN[0]: {
            "position": [
                at(0, format!("{k} * ({} - {} * {size}) + variable.lex_px", n(0.56 * BLOCK), n(0.2785682 * BLOCK))),
                at(1, format!("{size} * ({} - variable.lex_pe) - {} + variable.lex_py", n(0.18344387 * BLOCK), n(0.52 * BLOCK))),
                at(2, format!("{} - {} * {size} + variable.lex_pz", n(0.72 * BLOCK), n(0.15731531 * BLOCK))),
            ],
            "rotation": [-13.935, 0, 0],
            "scale": size,
        },
        CHAIN[1]: { "rotation": [0, format!("-35.3 * {k}"), 0] },
        CHAIN[2]: { "rotation": [0, 0, format!("9.785 * {k}")], "scale": [1, 1, format!("1 + 0.2 * {l}")] },
        CHAIN[3]: { "position": [0, format!("{} * variable.lex_o", n(0.004 * BLOCK)), format!("{} * {l} / (1 + 0.2 * {l})", n(-0.04 * BLOCK))], "rotation": [0, format!("45 * {k}"), 0] },
        CHAIN[4]: { "position": [format!("{} * {k}", n(d.shift[0])), d.shift[1], -d.shift[2]], "rotation": [0, 90, 0] },
        CHAIN[5]: { "rotation": [0, 0, 45.0 - d.turn[2]], "scale": d.size },
    })
}

/// En el puño, vista desde fuera.
fn carried(tool: Tool) -> Json {
    let d = Display::of(tool);
    let (right, left) = (arms::grip(&d), arms::grip_left(&d));
    // En la otra mano el hueso está al otro lado.
    let from = |(at, turn): (V3, V3), fist: V3| ([at[0] - fist[0], at[1] - fist[1], at[2] - fist[2]], turn);
    let (a, b) = (from(right, FIST), from(left, [-FIST[0], FIST[1], FIST[2]]));
    let pick = |a: V3, b: V3| -> Json { (0..3).map(|i| if (a[i] - b[i]).abs() < 1e-3 { json!(n(a[i]).parse::<f32>().unwrap_or(0.0)) } else { json!(format!("variable.lex_k > 0 ? {} : {}", n(a[i]), n(b[i]))) }).collect() };
    json!({ CHAIN[5]: { "position": pick(a.0, b.0), "rotation": pick(a.1, b.1), "scale": d.size } })
}

/// Lo que calcula cada arma antes de moverse. Sin diseño puesto, nada. Aquí el juego aún no
/// sabe decir si la miras con tus ojos: eso solo lo contesta al moverla y al dibujarla.
fn accounts(tool: Tool, before: &[&str]) -> Vec<String> {
    let side = |right: &str, left: &str| format!("(variable.lex_k > 0 ? {right} : {left})");
    let hand = |i: &str| side(&ask(channel::VALUE, &[&value::HAND_RIGHT.to_string(), i]), &ask(channel::VALUE, &[&value::HAND_LEFT.to_string(), i]));
    let owner = |name: &str, or: &str| format!("(query.is_in_ui ? {or} : c.owning_entity->v.{name})");
    // Al ir andando se mueve con la mano, como los del juego.
    let moved = |i: &str, axis: &str, extra: &str| format!("temp.lex_h = {}; variable.lex_p{axis} = (temp.lex_h > 0 ? temp.lex_h - {} : 0){extra};", hand(i), n(1.0 + value::HAND_ZERO));
    let mut own = vec![
        "variable.lex_k = c.item_slot == 'off_hand' ? -1 : 1;".into(),
        format!("temp.lex_h = {}; variable.lex_ps = temp.lex_h > 0 ? temp.lex_h - 1 : 1;", hand("0")),
        moved("1", "x", &format!(" + {}", owner("lex_bx", "0"))),
        moved("2", "y", &format!(" + {}", owner("lex_by", "0"))),
        moved("3", "z", ""),
        format!("variable.lex_pe = {} * (1 - {});", n(0.6 * BLOCK), owner("lex_pa", "1")),
    ];
    if tool == Tool::Bow {
        // Los tics que llevas tensándolo, y de ahí las curvas de Java. Al soltarlo de golpe
        // queda apuntado cuándo.
        own.push("temp.lex_u = query.main_hand_item_use_duration;".into());
        own.push("temp.lex_r = temp.lex_u > 0 ? query.main_hand_item_max_duration - (temp.lex_u - query.frame_alpha + 1.0) : 0;".into());
        own.push("temp.lex_p = math.max(temp.lex_r, 0) / 20;".into());
        own.push("temp.lex_p = math.min((temp.lex_p * temp.lex_p + temp.lex_p * 2) / 3, 1);".into());
        own.push(format!("(variable.lex_pull > {ENOUGH} && temp.lex_u <= 0) ? {{ variable.lex_shot = query.life_time; }};"));
        own.push("variable.lex_draw = temp.lex_u > 0 ? 1 : 0; variable.lex_pull = temp.lex_p; variable.lex_l = temp.lex_p;".into());
        own.push("variable.lex_loose = query.life_time - variable.lex_shot;".into());
        own.push(format!("variable.lex_o = temp.lex_p > {ENOUGH} ? math.sin((temp.lex_r - 0.1) * {}) * (temp.lex_p - {ENOUGH}) : 0;", n(1.3f32.to_degrees())));
    } else {
        own.push(format!("variable.lex_t = {};", owner("lex_at", "0")));
        own.push("variable.lex_g = math.sin(math.sqrt(variable.lex_t) * 180); variable.lex_j = math.sin(variable.lex_t * variable.lex_t * 180);".into());
        own.push(format!("variable.lex_swing = {} > 1.5 ? variable.lex_t : 0;", ask(channel::VALUE, &[&value::WEAPON.to_string(), "0"])));
    }
    // Las cuentas propias de cada modelo.
    own.extend(before.iter().enumerate().filter(|(_, b)| !b.is_empty()).map(|(i, b)| format!("variable.lex_d == {} ? {{ {b} }};", i + 1)));
    vec![format!("variable.lex_d = {};", which(tool)), format!("variable.lex_d > 0.5 ? {{ {} }};", own.join(" "))]
}

/// Todas las variables que usan, con lo que valen antes de calcular nada.
fn start(tool: Tool) -> Vec<String> {
    let mut out = vec![
        "variable.lex_d = 0; variable.lex_k = 1; variable.lex_t = 0; variable.lex_g = 0; variable.lex_j = 0;".to_string(),
        "variable.lex_px = 0; variable.lex_py = 0; variable.lex_pz = 0; variable.lex_ps = 1; variable.lex_pe = 0;".into(),
        "variable.lex_swing = 0; variable.lex_pull = 0; variable.lex_loose = 99;".into(),
    ];
    if tool == Tool::Bow {
        out.push("variable.lex_draw = 0; variable.lex_shot = -99; variable.lex_l = 0; variable.lex_o = 0;".into());
        out.push(["p", "xa", "ya", "ra", "la", "xb", "yb", "rb", "lb"].map(|v| format!("variable.lex_bow_{v} = {};", u8::from(v.starts_with('l')))).join(" "));
    }
    out
}

/// Cada objeto del juego que cambia: el nombre del suyo y de qué material es.
fn items(tool: Tool) -> Vec<(String, usize)> {
    match tool {
        Tool::Bow => vec![("bow".into(), 0)],
        t => TIERS.iter().enumerate().map(|(i, tier)| (format!("{}_{}", tier.key, t.key()), i)).collect(),
    }
}

pub fn add(files: &mut Files, d: &mut Json) {
    // Lo que las armas miran de quien las lleva.
    let bob = |f: &str| format!("(variable.bob_animation ?? 0) ? {f} * (variable.hand_bob ?? 0) : 0");
    let public: Map<String, Json> = ["lex_at", "lex_pa", "lex_bx", "lex_by"].map(|v| (format!("variable.{v}"), json!("public"))).into_iter().collect();
    table(&mut d["scripts"], "variables").extend(public);
    list(&mut d["scripts"], "initialize").push(json!("variable.lex_at = 0; variable.lex_pa = 1; variable.lex_bx = 0; variable.lex_by = 0;"));
    list(&mut d["scripts"], "pre_animation").push(json!(format!(
        "!{DOLL} ? {{ variable.lex_at = variable.attack_time ?? 0; (variable.is_first_person ?? 0) ? {{ variable.lex_pa = variable.player_arm_height ?? 1; variable.lex_bx = {}; variable.lex_by = {}; }}; }};",
        bob("math.sin(-query.walk_distance * 180) * 9.75"),
        bob("-math.abs(math.cos(-query.walk_distance * 180)) * 15"),
    )));

    let all: Vec<&Design> = Tool::ALL.into_iter().flat_map(arms::of).collect();
    let mut made = lex_cosmetics::spread(all.len(), |i| make(all[i]));
    let (mut shapes, mut moves, mut draws) = (Vec::new(), Map::new(), Map::new());
    for (name, bones) in [("vista", seen()), ("tensa", drawn()), ("lleva", carried(Tool::Sword)), ("lleva_arco", carried(Tool::Bow))] {
        moves.insert(format!("animation.lex.arma.{name}"), json!({ "loop": true, "bones": bones }));
    }
    let mut from = 0;
    for tool in Tool::ALL {
        let bow = tool == Tool::Bow;
        let own: Vec<&Design> = arms::of(tool).collect();
        let parts = &mut made[from..from + own.len()];
        from += own.len();
        // Todos los diseños, juntos: un archivo por material.
        let list = items(tool);
        for ((_, tier), page) in list.iter().zip(pages(parts, list.len())) {
            files.insert(format!("{}.png", sheet(tool, *tier)), png(&page));
        }

        let (mut geometry, mut plays, mut animate) = (Map::new(), Map::new(), vec![json!({ "lleva": "!c.is_first_person" })]);
        plays.insert("vista".into(), json!("animation.lex.arma.vista"));
        plays.insert("lleva".into(), json!(if bow { "animation.lex.arma.lleva_arco" } else { "animation.lex.arma.lleva" }));
        if bow {
            plays.insert("tensa".into(), json!("animation.lex.arma.tensa"));
            animate.push(json!({ "vista": "c.is_first_person && variable.lex_draw < 0.5" }));
            animate.push(json!({ "tensa": "c.is_first_person && variable.lex_draw > 0.5" }));
        } else {
            animate.push(json!({ "vista": "c.is_first_person" }));
        }
        for (i, (d, m)) in own.iter().zip(parts.iter()).enumerate() {
            let key = d.id.replace('-', "_");
            let id = format!("geometry.lex.arma.{key}");
            let mut shape = whole(m, &id);
            shape["bones"][0]["binding"] = json!("c.is_first_person ? 'body' : q.item_slot_to_bone_name(c.item_slot)");
            shapes.push(shape);
            geometry.insert(format!("arma{i}"), json!(id));
            moves.insert(format!("animation.lex.arma.{key}"), json!({ "loop": true, "bones": m.motions }));
            plays.insert(format!("d{i}"), json!(format!("animation.lex.arma.{key}")));
            animate.push(json!({ format!("d{i}"): format!("variable.lex_d == {}", i + 1) }));
        }
        let several: Vec<String> = (0..own.len()).map(|i| format!("Geometry.arma{i}")).collect();
        draws.insert(
            format!("controller.render.lex.arma.{}", tool.key()),
            json!({
                "arrays": { "geometries": { "Array.lex_g": several } },
                "geometry": "Array.lex_g[variable.lex_d - 1]",
                "materials": [{ "*": "variable.is_enchanted ? Material.enchanted : Material.default" }, { format!("{LIT}*"): "Material.lex" }],
                "textures": ["Texture.default", "Texture.enchanted"],
                // Sin diseño puesto no se dibuja nada: queda el objeto del juego.
                "part_visibility": [{ "*": "variable.lex_d > 0.5" }],
            }),
        );
        let before: Vec<&str> = parts.iter().map(|m| m.before.as_str()).collect();
        for (item, tier) in list {
            files.insert(
                format!("attachables/lex_{item}.json"),
                text(&json!({ "format_version": "1.10.0", "minecraft:attachable": { "description": {
                    "identifier": format!("lex:{item}"),
                    // En manos de cualquier jugador. El juego se guarda esta respuesta y la usa
                    // para todos: si hay un diseño puesto se mira después, en cada uno.
                    "item": { format!("minecraft:{item}"): "query.owner_identifier == 'minecraft:player'" },
                    "materials": { "default": "entity_alphatest", "enchanted": "entity_alphatest_glint", "lex": crate::build::MATERIAL },
                    "textures": { "default": sheet(tool, tier), "enchanted": "textures/misc/enchanted_item_glint" },
                    "geometry": geometry,
                    "animations": plays,
                    "scripts": { "initialize": start(tool), "pre_animation": accounts(tool, &before), "animate": animate },
                    "render_controllers": [format!("controller.render.lex.arma.{}", tool.key())],
                } } })),
            );
        }
    }
    files.insert("models/entity/lex_armas.geo.json".into(), text(&json!({ "format_version": "1.16.0", "minecraft:geometry": shapes })));
    files.insert("animations/lex_armas.animation.json".into(), text(&json!({ "format_version": "1.8.0", "animations": moves })));
    flights(files, &mut draws);
    files.insert("render_controllers/lex_armas.render_controllers.json".into(), text(&json!({ "format_version": "1.10.0", "render_controllers": draws })));
}

/// Dónde está cada hoja, sin la terminación.
fn sheet(tool: Tool, tier: usize) -> String {
    format!("textures/lex/armas/{}_{tier}", tool.key())
}

/// Los modelos de las flechas que tiras con cada arco.
fn flights(files: &mut Files, draws: &mut Map<String, Json>) {
    let bows: Vec<&Design> = arms::of(Tool::Bow).collect();
    let mut made = lex_cosmetics::spread(bows.len(), |i| {
        let parts = bows[i].arrow();
        let sheets = [parts.metal.paint(DENSITY, 1), parts.light.paint(DENSITY, 1)];
        ([parts.metal, parts.light], sheets)
    });
    let mut shapes = Vec::new();
    for (c, (name, material)) in [("flecha", "Material.lex_flecha"), ("vuelo", "Material.lex_luz")].into_iter().enumerate() {
        let at = beside(made.iter_mut().map(|m| &mut m.1[c]));
        files.insert(format!("textures/lex/armas/{name}.png"), png(&joined(&made.iter().map(|m| &m.1[c]).collect::<Vec<_>>(), &at, |_| 0)));
        shapes.extend(made.iter().enumerate().map(|(i, (models, sheets))| models[c].geometry(&format!("geometry.lex.{name}.{i}"), &sheets[c])));
        let several: Vec<String> = (0..bows.len()).map(|i| format!("Geometry.lex_{name}{i}")).collect();
        draws.insert(
            format!("controller.render.lex.{name}"),
            json!({
                "arrays": { "geometries": { "Array.lex_g": several } },
                "geometry": "Array.lex_g[variable.lex_a - 1]",
                "materials": [{ "*": material }],
                "textures": [format!("Texture.lex_{name}")],
            }),
        );
    }
    // Se mueven todas igual.
    let moves = made.first().map(|m| m.0[1].motions()).unwrap_or_default();
    files.insert("models/entity/lex_flechas.geo.json".into(), text(&json!({ "format_version": "1.16.0", "minecraft:geometry": shapes })));
    files.insert("animations/lex_flechas.animation.json".into(), text(&json!({ "format_version": "1.8.0", "animations": { "animation.lex.flecha": { "loop": true, "bones": moves } } })));
}

/// La flecha del juego (o del paquete que lleves) con las tuyas al lado: se dibuja una u
/// otra según diga el cliente de quién es.
pub(crate) fn arrows(files: &mut Files, layers: &[Layer], vanilla: &Vanilla) {
    let Some(base) = crate::build::someone("minecraft:arrow", "entity/arrow.entity.json", layers, vanilla) else { return };
    let mut entity = base.entity;
    let d = &mut entity["minecraft:client_entity"]["description"];
    if !d.is_object() {
        return;
    }
    let theirs = list(d, "render_controllers");
    for c in theirs.iter_mut() {
        const NOT: &str = "variable.lex_a < 0.5";
        *c = match &*c {
            Json::Object(o) => o.iter().map(|(name, test)| (name.clone(), json!(format!("({}) && {NOT}", test.as_str().unwrap_or("1"))))).collect(),
            name => json!({ name.as_str().unwrap_or_default(): NOT }),
        };
    }
    theirs.extend(["flecha", "vuelo"].map(|name| json!({ format!("controller.render.lex.{name}"): "variable.lex_a > 0.5" })));
    table(d, "materials").extend([("lex_flecha".to_string(), json!("entity_alphatest")), ("lex_luz".into(), json!("spider"))]);
    for name in ["flecha", "vuelo"] {
        table(d, "textures").insert(format!("lex_{name}"), json!(format!("textures/lex/armas/{name}")));
        for i in 0..arms::of(Tool::Bow).count() {
            table(d, "geometry").insert(format!("lex_{name}{i}"), json!(format!("geometry.lex.{name}.{i}")));
        }
    }
    table(d, "animations").insert("lex_flecha".into(), json!("animation.lex.flecha"));
    table(d, "scripts");
    let s = &mut d["scripts"];
    list(s, "initialize").push(json!("variable.lex_a = 0; variable.lex_av = 0;"));
    let at: Vec<String> = (0..3).map(|i| format!("query.position({i})")).collect();
    list(s, "pre_animation").push(json!(format!(
        "variable.lex_a = {}; variable.lex_av = variable.lex_a > 0.5 ? {} : 0;",
        ask(channel::ARROW, &["0", &at[0], &at[1], &at[2]]),
        ask(channel::ARROW, &["1"])
    )));
    list(s, "animate").push(json!({ "lex_flecha": "variable.lex_a > 0.5" }));
    for name in base.names {
        files.insert(name, text(&entity));
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use lex_cosmetics::molang::{Names, Script};

    use super::*;

    fn read(files: &Files, name: &str) -> Json {
        serde_json::from_slice(&files[name]).unwrap()
    }
    fn texts<'a>(j: &'a Json, out: &mut Vec<&'a str>) {
        match j {
            Json::String(s) if s.contains("variable.") => out.push(s),
            Json::Array(a) => a.iter().for_each(|j| texts(j, out)),
            Json::Object(o) => o.values().for_each(|j| texts(j, out)),
            _ => {}
        }
    }
    fn variables(text: &str) -> impl Iterator<Item = &str> {
        text.split(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '.').filter(|w| w.starts_with("variable.lex_"))
    }

    /// Cada objeto encuentra sus modelos, dibujos y movimientos, y no lee nada que no
    /// exista desde el principio: el juego lo apunta en cada fotograma.
    #[test]
    fn every_weapon_finds_what_it_needs() {
        let (mut files, mut d) = (Files::new(), json!({ "scripts": {} }));
        add(&mut files, &mut d);
        let shapes: HashSet<String> = read(&files, "models/entity/lex_armas.geo.json")["minecraft:geometry"].as_array().unwrap().iter().map(|g| g["description"]["identifier"].as_str().unwrap().to_string()).collect();
        let moves = read(&files, "animations/lex_armas.animation.json");
        let draws = read(&files, "render_controllers/lex_armas.render_controllers.json");
        let all: Vec<&String> = files.keys().filter(|k| k.starts_with("attachables/")).collect();
        assert_eq!(all.len(), 5 * 7 + 1);
        let mut names = Names::default();
        for name in all {
            let j = read(&files, name);
            let a = &j["minecraft:attachable"]["description"];
            for g in a["geometry"].as_object().unwrap().values() {
                assert!(shapes.contains(g.as_str().unwrap()), "{name}: {g}");
            }
            for (key, t) in a["textures"].as_object().unwrap() {
                assert!(key == "enchanted" || files.contains_key(&format!("{}.png", t.as_str().unwrap())), "{name}: {t}");
            }
            let known: HashSet<&str> = a["scripts"]["initialize"].as_array().unwrap().iter().flat_map(|l| variables(l.as_str().unwrap())).collect();
            let mut used = Vec::new();
            for key in a["animations"].as_object().unwrap().values() {
                let one = &moves["animations"][key.as_str().unwrap()];
                assert!(one.is_object(), "{name}: {key}");
                texts(one, &mut used);
            }
            for line in &used {
                Script::new(line, &mut names).unwrap_or_else(|e| panic!("{name}: {e} en «{line}»"));
            }
            texts(&a["scripts"]["pre_animation"], &mut used);
            texts(&a["scripts"]["animate"], &mut used);
            for c in a["render_controllers"].as_array().unwrap() {
                let c = &draws["render_controllers"][c.as_str().unwrap()];
                texts(c, &mut used);
                // Lo que nombra lo tiene este objeto.
                let has = |short: &str, one: &Json| assert!(a[short].get(one.as_str().unwrap().split_once('.').unwrap().1).is_some(), "{name}: {one}");
                c["arrays"]["geometries"].as_object().unwrap().values().flat_map(|a| a.as_array().unwrap()).for_each(|one| has("geometry", one));
                c["textures"].as_array().unwrap().iter().for_each(|one| has("textures", one));
            }
            for word in used.iter().flat_map(|l| variables(l)) {
                assert!(known.contains(word), "{name}: {word} no existe al principio");
            }
        }
        // Y lo que miran de quien las lleva se lo deja ver.
        for v in ["lex_at", "lex_pa", "lex_bx", "lex_by"] {
            assert_eq!(d["scripts"]["variables"][format!("variable.{v}")], "public");
        }
    }

    /// Al juntarlos, cada uno conserva sus colores en el sitio que le dice a su modelo: lo de
    /// metal y lo que brilla, en cada material.
    #[test]
    fn together_they_keep_their_colours() {
        for tool in [Tool::Sword, Tool::Bow] {
            // Tres que se muevan y, si hay, uno de los que alumbran del color del material.
            let (own, moved): (Vec<&Design>, Vec<&Design>) = arms::of(tool).partition(|d| d.lamp == Lamp::Tier);
            let some: Vec<&Design> = moved.into_iter().take(3).chain(own.into_iter().take(1)).collect();
            let mut made: Vec<Made> = some.iter().map(|d| make(d)).collect();
            let old: Vec<[_; 2]> = made.iter().map(|m| m.sheets.each_ref().map(|s| s.places.clone())).collect();
            let tiers = items(tool).len();
            let all = pages(&mut made, tiers);
            assert_eq!(all.len(), tiers);
            for (m, places) in made.iter().zip(&old) {
                for (s, places) in m.sheets.iter().zip(places) {
                    assert_eq!(s.size, [all[0].w, all[0].h]);
                    for (key, [x, y, w, h]) in &s.places {
                        let before = places[key];
                        for (dx, dy) in [(0, 0), (w - 1, h - 1)] {
                            for (tier, page) in all.iter().enumerate() {
                                let from = &s.frames[tier.min(s.frames.len() - 1)];
                                assert_eq!(page.at(x + dx, y + dy), from.at(before[0] + dx, before[1] + dy));
                            }
                        }
                    }
                }
            }
        }
    }

    /// Lo que brilla se queda en su hueso, y no se pierde ningún cubo por el camino.
    #[test]
    fn its_light_hangs_from_what_moves_it() {
        let d = arms::of(Tool::Sword).next().unwrap();
        let mut made = vec![make(d)];
        pages(&mut made, TIERS.len());
        let shape = whole(&made[0], "geometry.lex.arma.una");
        let bones = shape["bones"].as_array().unwrap();
        let count = |lit: bool| bones.iter().filter(|b| b["name"].as_str().unwrap().starts_with(LIT) == lit).filter_map(|b| b["cubes"].as_array()).map(Vec::len).sum::<usize>();
        let painted = |c: usize| made[0].models[c].geometry("x", &made[0].sheets[c])["bones"].as_array().unwrap().iter().filter_map(|b| b["cubes"].as_array()).map(Vec::len).sum::<usize>();
        assert_eq!([count(false), count(true)], [painted(0), painted(1)]);
        assert!(count(true) > 0);
        let mut known = HashSet::new();
        for b in bones {
            let (name, parent) = (b["name"].as_str().unwrap(), b["parent"].as_str().unwrap_or_default());
            assert!(parent.is_empty() || known.contains(parent), "{name} cuelga de {parent}, que aún no está");
            assert!(known.insert(name), "{name} está dos veces");
        }
    }

    /// La flecha normal se queda como estaba si no es tuya, venga de donde venga.
    #[test]
    fn other_arrows_stay_the_same() {
        let dir = std::env::temp_dir().join(format!("lex-flecha-{}", std::process::id()));
        let at = dir.join("entity");
        std::fs::create_dir_all(&at).unwrap();
        let theirs = json!({ "minecraft:client_entity": { "description": { "identifier": "minecraft:arrow", "materials": { "default": "arrow" }, "render_controllers": ["controller.render.uno", { "controller.render.dos": "query.is_on_ground" }] } } });
        std::fs::write(at.join("mi_flecha.json"), theirs.to_string()).unwrap();
        let layer = Layer { id: "uno".into(), name: "Uno".into(), variant: None, folders: vec![dir.clone()] };
        let mut files = Files::new();
        arrows(&mut files, &[layer], &crate::source::Game::at(dir.join("juego")).vanilla());
        std::fs::remove_dir_all(&dir).unwrap();
        let j = read(&files, "entity/mi_flecha.json");
        assert_eq!(j, read(&files, "entity/arrow.entity.json"));
        let d = &j["minecraft:client_entity"]["description"];
        assert_eq!(d["render_controllers"][0], json!({ "controller.render.uno": "variable.lex_a < 0.5" }));
        assert_eq!(d["render_controllers"][1], json!({ "controller.render.dos": "(query.is_on_ground) && variable.lex_a < 0.5" }));
        assert_eq!((&d["materials"]["default"], d["render_controllers"].as_array().unwrap().len()), (&json!("arrow"), 4));
    }
}
