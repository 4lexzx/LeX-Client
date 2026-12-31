//! Dibuja láminas para revisar los cosméticos.
//! lamina <skin.png> <salida.png> capas | alas [ids…] | cine <id>
//!   cabezas | cuerpo [casco] [pelo] [solo] [ids…]   gestos <cabeza|cuerpo> [ids…]
//!   conjuntos <id+id+id>…

use lex_cosmetics::arms::{self, Tool};
use lex_cosmetics::body::{decode, encode};
use lex_cosmetics::catalog::{self, Built, Slot};
use lex_cosmetics::draw::View;
use lex_cosmetics::model::{Face, Model, Paint, Picture, V3};
use lex_cosmetics::sparks::{TRAILS, art};
use lex_cosmetics::pets::{self, Pet, brain::{Act, Nature}, rig::{COUNT, WING}};
use lex_cosmetics::paint::mix;
use lex_cosmetics::stage::{Doing, Hold, Portrait, Skin, Stage, standing};
use lex_cosmetics::wings;

/// Alguien con unas alas puestas y, detrás, una capa.
fn wearing(skin: &Skin, id: &str) -> Stage {
    let mut s = Stage::new(skin);
    s.wear(Slot::Cape, Some(0));
    s.wear(Slot::Wings, catalog::find(Slot::Wings, id));
    s
}

/// Alguien con un aura.
fn around(skin: &Skin, i: usize) -> Stage {
    let mut s = Stage::new(skin);
    s.wear(Slot::Aura, Some(i));
    s
}

/// Una mascota con su dueño, que hace lo que se le diga.
struct Walk {
    stage: Stage,
}
impl Walk {
    /// Con su dueño si se da una skin.
    fn new(pet: &'static Pet, skin: Option<&Skin>) -> Walk {
        let mut stage = Stage::new(&skin.cloned().unwrap_or_default());
        if skin.is_none() {
            stage.nobody();
        }
        stage.wear(Slot::Pet, catalog::find(Slot::Pet, pet.id));
        Walk { stage }
    }
    /// `act` obliga a hacer algo.
    fn run(&mut self, seconds: f32, d: Doing, act: Option<Act>) {
        if let (Some(a), Some(f)) = (act, self.stage.friend()) {
            f.brain.play(a);
        }
        self.stage.run(seconds, d);
    }
    /// Que no se aburra: quieta hasta que se le diga otra cosa.
    fn hold(&mut self) {
        if let Some(f) = self.stage.friend() {
            f.brain.play(Act::Stand);
            f.brain.long = 999.0;
        }
    }
    /// A tus pies y mirando hacia delante, para verla bien.
    fn center(&mut self) -> f32 {
        // Las que vuelan, todas a la misma altura. Devuelve a cuál.
        let y = self.shown()[1];
        let up = if y > 6.0 { 18.0 } else { y.min(0.0) };
        for (n, v) in [(0, 0.0), (1, if y > 6.0 { up } else { y }), (2, 0.0), (3, 0.0), (4, 1.0)] {
            self.stage.set(&format!("variable.lex_q{n}"), v);
        }
        up
    }
    /// Lo que cuesta dibujarla.
    fn weight(&self, pet: &Pet) -> String {
        let m = (pet.model)();
        let sheet = m.paint(pets::DENSITY, pet.frames);
        format!("{} huesos {} cubos {} textura {}x{}x{}", pet.id, m.bones.len(), m.cubes(), sheet.frames[0].w, sheet.frames[0].h, pet.frames)
    }
    fn shown(&mut self) -> [f32; COUNT] {
        self.stage.friend().map_or([0.0; COUNT], |f| f.shown)
    }
}

/// Un casco de hierro encima, para ver si lo de la cabeza le hace sitio.
fn helmet() -> std::sync::Arc<Built> {
    let mut m = Model::new();
    let iron: Paint = std::sync::Arc::new(|s| {
        let open = s.face == Face::North && s.y > 9 && (3..s.w - 3).contains(&s.x);
        let low = s.face.side() && s.y > 12 && s.face != Face::North;
        if open || low || s.face == Face::Down { [0; 4] } else { [198, 200, 206, 255].map(|v: u8| if v == 255 { v } else { v - (s.x * 7 + s.y * 5) as u8 % 26 }) }
    });
    m.bone("casco", "head", [0.0; 3]).cube([-4.0, 24.0, -4.0], [8.0; 3], &iron).inflated(1.0);
    let sheet = m.paint(2.0, 1);
    std::sync::Arc::new(Built::new(m, sheet, 1.0))
}
/// Un peto de hierro, para ver si la ropa va por encima.
fn plate() -> std::sync::Arc<Built> {
    let mut m = Model::new();
    let iron: Paint = std::sync::Arc::new(|s| if s.face.side() && s.at[0].abs() > 4.0 && s.at[1] < 17.0 { [0; 4] } else { [198, 200, 206, 255].map(|v: u8| if v == 255 { v } else { v - (s.x * 7 + s.y * 5) as u8 % 26 }) });
    m.bone("peto", "body", [0.0; 3]).cube([-4.0, 12.0, -2.0], [8.0, 12.0, 4.0], &iron).inflated(1.0);
    m.bone("petoI", "leftArm", [0.0; 3]).cube([4.0, 12.0, -2.0], [4.0, 12.0, 4.0], &iron).inflated(1.0);
    m.bone("petoD", "rightArm", [0.0; 3]).cube([-8.0, 12.0, -2.0], [4.0, 12.0, 4.0], &iron).inflated(1.0);
    let sheet = m.paint(2.0, 1);
    std::sync::Arc::new(Built::new(m, sheet, 1.0))
}
/// Lo que dura lo suyo; nada, si es de lo que se queda quieto.
fn lasts(b: &Built) -> Option<f32> {
    b.model.before.get(2)?.split(" > ").nth(1)?.split(' ').next()?.parse().ok()
}
/// La misma skin con pelo en la capa de fuera.
fn hairy(skin: &Skin) -> Skin {
    let mut s = skin.clone();
    for y in 0..16 {
        for x in 32..64 {
            let front = (40..48).contains(&x) && y >= 8;
            if (8..13).contains(&y) && (!front || y < 10) || y < 8 && (40..48).contains(&x) || (13..15).contains(&y) && x >= 50 {
                let v = 40 + ((x * 13 + y * 29) % 30) as u8;
                s.picture.px[y * s.picture.w + x] = [150 + v, 60 + v / 2, 30, 255];
            }
        }
    }
    s
}
/// El reloj de cada ranura.
fn clock(slot: Slot) -> &'static str {
    match slot {
        Slot::Head => "variable.lex_cab",
        Slot::Hands => "variable.lex_man",
        Slot::Torso => "variable.lex_tor",
        _ => "variable.lex_cue",
    }
}
/// Quieto, sin que haga lo suyo.
fn quiet(s: &mut Stage, slot: Slot) {
    s.run(1.0 / 60.0, Doing::default());
    s.set(&format!("{}_t", clock(slot)), -60.0);
    s.run(2.2, Doing::default());
}

/// Desde dónde se mira mejor cada cosa: las bandanas, por detrás, y lo que va por
/// delante del cuerpo, de frente.
fn facing(id: &str, look: [f32; 3]) -> [f32; 3] {
    let other = id.starts_with("head-band");
    if other { [look[2], look[1], look[0]] } else { look }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let skin = std::fs::read(&a[1]).ok().and_then(|b| decode(&b)).expect("skin");
    let skin = Skin::new(skin);
    let mut cells: Vec<Picture> = Vec::new();
    let what = a.get(3).map_or("capas", String::as_str);
    let mut numbers = a.iter().skip(4).filter_map(|s| s.parse::<f32>().ok());
    // El aumento y, en las mascotas, la altura a la que se mira.
    let (number, height) = (numbers.next(), numbers.next());
    let some: Vec<&str> = a.iter().skip(4).map(String::as_str).filter(|s| s.parse::<f32>().is_err()).collect();
    let (cw, ch, across);
    match what {
        "capas" => {
            (cw, ch, across) = (200, 270, 11);
            for i in 0..catalog::of(Slot::Cape).len() {
                let mut s = Stage::new(&skin);
                s.wear(Slot::Cape, Some(i));
                s.run(4.0, Doing { speed: 3.0, ..Default::default() });
                cells.push(s.draw(View { yaw: 196.0, pitch: 6.0, center: [0.0, 16.0, 0.0], zoom: 8.6 }, cw, ch, 2));
            }
        }
        // Las que tienen relieve, en grande: por detrás, a los lados, de frente y corriendo.
        "relieve" => {
            let side: usize = std::env::var("LADO").ok().and_then(|v| v.parse().ok()).unwrap_or(400);
            (cw, ch, across) = (side, side * 5 / 4, 5);
            for (i, item) in catalog::of(Slot::Cape).iter().enumerate().filter(|(_, c)| some.contains(&c.id)) {
                let b = item.build();
                println!("{}: {} piezas, textura de {:?} x{}", item.id, b.model.cubes(), b.sheet.size, b.sheet.frames.len());
                let mut s = Stage::new(&skin);
                s.wear(Slot::Cape, Some(i));
                s.run(4.0, Doing::default());
                let zoom = side as f32 / 23.0;
                for (yaw, pitch) in [(180.0, 2.0), (212.0, 6.0), (262.0, 4.0), (24.0, 4.0)] {
                    cells.push(s.draw(View { yaw, pitch, center: [0.0, 17.0, 1.0], zoom }, cw, ch, 2));
                }
                s.run(3.0, Doing { speed: 5.6, ..Default::default() });
                cells.push(s.draw(View { yaw: 218.0, pitch: 10.0, center: [0.0, 17.0, 4.0], zoom: zoom * 0.9 }, cw, ch, 2));
            }
        }
        // Las tarjetas del menú.
        "tarjetas" => {
            (cw, ch, across) = (150, 116, 12);
            let only = |s: Slot| some.is_empty() || some.contains(&s.tab().key());
            if some.contains(&"sword") {
                cells.extend((0..arms::SETS.len()).map(|i| Portrait::set(i, false, [cw, ch]).unwrap().draw()));
            }
            for slot in Slot::ALL.into_iter().filter(|s| only(*s)) {
                for i in 0..catalog::of(slot).len() {
                    cells.push(Portrait::new(slot, i, false, [cw, ch]).unwrap().draw());
                }
            }
        }
        // El del inicio del juego, con sus piezas una encima de otra.
        "inicio" => {
            (cw, ch, across) = (288, 528, 6);
            let pieces = standing(&skin, [cw, ch], 12);
            for p in &pieces {
                println!("{:?} {:?} x{}", p.at, p.size, p.frames.len());
            }
            for k in 0..6 {
                let mut out = Picture::new(cw, ch);
                for p in &pieces {
                    let f = &p.frames[(p.frames.len() - 1) * k / 5];
                    for (i, c) in f.px.iter().enumerate().filter(|c| c.1[3] > 0) {
                        let to = &mut out.px[(p.at[1] + i / f.w) * cw + p.at[0] + i % f.w];
                        *to = if c[3] == 255 || to[3] == 0 { *c } else { mix(*to, *c, f32::from(c[3]) / 255.0) };
                    }
                }
                cells.push(out);
            }
        }
        // La flecha de cada arco, quieta y volando, vista de lado, desde detrás y desde delante.
        "flechas" => {
            (cw, ch, across) = (420, 200, 4);
            for d in arms::of(Tool::Bow).filter(|d| some.is_empty() || some.contains(&d.id)) {
                let arms::Arm { mut metal, light } = d.arrow();
                for b in light.bones {
                    metal.bones.iter_mut().find(|m| m.name == b.name).unwrap().cubes.extend(b.cubes);
                }
                let sheet = metal.paint(arms::DENSITY, 1);
                let built = std::sync::Arc::new(Built::new(metal, sheet, 1.0));
                for (speed, yaw, pitch) in [(0.0, 90.0, 0.0), (1.0, 90.0, 0.0), (1.0, 150.0, -20.0), (1.0, 30.0, -20.0)] {
                    let mut s = Stage::new(&skin);
                    s.nobody();
                    s.put(Slot::Hands, Some(built.clone()));
                    s.run(0.1, Doing::default());
                    s.set("variable.lex_av", speed);
                    cells.push(s.draw(View { yaw, pitch, center: [0.0, 1.0, 14.0], zoom: 6.6 }, cw, ch, 2));
                }
            }
        }
        // Cómo se enseña un arma en el menú: seis momentos de lo que hace con ella.
        "vitrina" => {
            (cw, ch, across) = (300, 380, 6);
            for slot in Tool::ALL.map(Slot::Arm) {
                for (i, item) in catalog::of(slot).iter().enumerate().filter(|(_, d)| some.contains(&d.id) || some.contains(&d.id.split('-').nth(1).unwrap_or(""))) {
                    let mut s = Stage::new(&skin);
                    s.wear(slot, Some(i));
                    s.focus = Some(slot);
                    let bow = item.id.starts_with("bow");
                    let mut last = 0.0;
                    for t in if bow { [0.3, 1.0, 1.9, 1.98, 2.15, 2.4] } else { [0.5, 2.02, 2.08, 2.14, 2.25, 2.4] } {
                        s.run(t + 3.0 - last, Doing::default());
                        last = t + 3.0;
                        cells.push(s.draw(View { yaw: 56.0, pitch: -7.0, center: s.center(), zoom: 7.4 }, cw, ch, 2));
                    }
                }
            }
        }
        // La tarjeta de una mascota, en grande, y lo que hace mientras se mira.
        "retratos" => {
            (cw, ch, across) = (225, 174, 8);
            for (i, _) in pets::all().enumerate().filter(|p| some.is_empty() || some.contains(&p.1.id)) {
                let mut p = Portrait::new(Slot::Pet, i, true, [cw, ch]).unwrap();
                for _ in 0..8 {
                    cells.push(p.draw());
                    for _ in 0..(number.unwrap_or(0.35) * 60.0) as usize {
                        p.step(1.0 / 60.0);
                    }
                }
            }
        }
        // Las armas: sueltas (de frente, a los lados y de canto) y en la mano; el arco, además,
        // tensándose. El número dice el material, de la madera (0) a la netherita (6).
        "armas" | "tajos" => {
            // `LADO`: lo que mide cada dibujo; más grande, solo sueltas y menos por fila.
            let side: usize = std::env::var("LADO").ok().and_then(|v| v.parse().ok()).unwrap_or(320);
            let big = side as f32 / 320.0;
            (cw, ch, across) = (side, side, if side > 400 { 4 } else { 6 });
            let tier = number.map_or(arms::DIAMOND, |n| n as usize);
            for d in Tool::ALL.into_iter().flat_map(arms::of).filter(|d| some.is_empty() || some.iter().any(|s| d.id == *s || d.id.split('-').nth(1) == Some(s))) {
                let built = |m: Model| {
                    let sheet = m.paint(std::env::var("DENS").ok().and_then(|v| v.parse().ok()).unwrap_or(arms::DENSITY), d.frames);
                    std::sync::Arc::new(Built::new(m, sheet, d.fps))
                };
                let loose = built(arms::icon(d.whole(tier)));
                eprintln!("{} huesos {} cubos {} textura {:?}×{}", d.id, loose.model.bones.len(), loose.model.cubes(), loose.sheet.size, loose.sheet.frames.len());
                let held = built(arms::held(d.tool, d.whole(tier)));
                let mut one = |loose: &std::sync::Arc<Built>, hold: Hold, yaw: f32, pitch: f32, zoom: f32| {
                    let mut s = Stage::new(&skin);
                    s.nobody();
                    s.put(Slot::Hands, Some(loose.clone()));
                    s.hold = hold;
                    s.run(0.1, Doing::default());
                    cells.push(s.draw(View { yaw, pitch, center: [0.0; 3], zoom: zoom * big }, cw, ch, 2));
                };
                let hold = Hold::of(d.tool);
                if what == "armas" {
                    one(&loose, hold, 0.0, 0.0, 12.6);
                    one(&loose, hold, 38.0, 12.0, 12.6);
                    if d.tool == Tool::Bow {
                        for pull in [0.5, 1.0] {
                            one(&loose, Hold { pull, ..hold }, 0.0, 0.0, 11.0);
                        }
                    } else {
                        one(&loose, hold, -52.0, -14.0, 12.6);
                        one(&loose, hold, 84.0, 0.0, 12.6);
                    }
                }
                let mut hand = |hold: Hold, yaw: f32, pitch: f32, center: V3, zoom: f32| {
                    let mut s = Stage::new(&skin);
                    s.put(Slot::Hands, Some(held.clone()));
                    s.hold = hold;
                    s.run(0.5, Doing::default());
                    cells.push(s.draw(View { yaw, pitch, center, zoom }, cw, ch, 2));
                };
                if what == "armas" && side > 400 {
                } else if what == "armas" {
                    let hold = if d.tool == Tool::Bow { Hold { pull: 1.0, ..hold } } else { hold };
                    hand(hold, 40.0, 8.0, [0.0, 17.0, -4.0], 8.4);
                    hand(hold, 216.0, 24.0, [0.0, 17.0, -4.0], 8.4);
                } else {
                    for i in 1..7 {
                        hand(Hold { swing: i as f32 / 7.0, ..hold }, 60.0, 8.0, [-2.0, 18.0, -6.0], 7.0);
                    }
                }
            }
        }
        // Cada una de pie; con más nombres, solo esas, en grande y desde varios lados.
        "alas" => {
            let big = !some.is_empty();
            (cw, ch, across) = if big { (420, 430, 4) } else { (212, 200, 9) };
            for w in wings::ALL.iter().filter(|w| !big || some.contains(&w.id)) {
                let m = (w.model)();
                eprintln!("{} huesos {} cubos {}", w.id, m.bones.len(), m.cubes());
                let walk = Doing { speed: 4.3, ..Default::default() };
                // En la lámina general: por detrás, por delante y corriendo de lado.
                let few = [(Doing::default(), 180.0, 4.0), (Doing::default(), 0.0, 4.0), (Doing { speed: 5.6, ..walk }, 28.0, 6.0)];
                let all = [(Doing::default(), 180.0, 4.0), (Doing::default(), 222.0, 14.0), (Doing { speed: 5.6, ..walk }, 215.0, 8.0), (Doing { up: -9.0, air: true, ..Default::default() }, 186.0, 0.0)];
                for (d, yaw, pitch) in if big { all.to_vec() } else { few.to_vec() } {
                    let mut s = wearing(&skin, w.id);
                    s.run(2.2, d);
                    cells.push(s.draw(View { yaw, pitch, center: [0.0, if big { 19.0 } else { 18.0 }, 0.0], zoom: if big { 8.0 } else { 4.2 } }, cw, ch, 2));
                }
            }
        }
        // Un aleteo entero de pie y otro corriendo, de las que se digan.
        "aleteo" => {
            (cw, ch, across) = (190, 176, 12);
            for w in wings::ALL.iter().filter(|w| some.is_empty() || some.contains(&w.id)) {
                let mut s = wearing(&skin, w.id);
                s.run(3.0, Doing::default());
                for _ in 0..7 {
                    s.run(0.3, Doing::default());
                    cells.push(s.draw(View { yaw: 196.0, pitch: 8.0, center: [0.0, 19.0, 0.0], zoom: 3.9 }, cw, ch, 2));
                }
                let run = Doing { speed: 5.6, ..Default::default() };
                s.run(1.5, run);
                for _ in 0..5 {
                    s.run(0.21, run);
                    cells.push(s.draw(View { yaw: 196.0, pitch: 8.0, center: [0.0, 19.0, 0.0], zoom: 3.9 }, cw, ch, 2));
                }
            }
        }
        // Lo que hace cada una: aleteando (4) y haciendo lo suyo (8); corriendo
        // (4), saltando y cayendo (4), agachada (2) y nadando (2). Dos filas por ala.
        "baile" => {
            // Con una o dos, en grande.
            let big = (1..3).contains(&some.len());
            let size = if big { 2.0 } else { 1.0 };
            (cw, ch, across) = if big { (320, 300, 6) } else { (160, 150, 12) };
            for w in wings::ALL.iter().filter(|w| some.is_empty() || some.contains(&w.id)) {
                let mut s = wearing(&skin, w.id);
                let (still, run, jump) = (Doing::default(), Doing { speed: 5.6, ..Default::default() }, Doing { speed: 5.6, air: true, ..Default::default() });
                let (sneak, swim) = (Doing { sneak: true, ..Default::default() }, Doing { speed: 4.0, swim: true, ..Default::default() });
                s.set("variable.lex_st", -60.0);
                s.run(4.0, still);
                let mut plan = vec![(0.45, still); 4];
                plan.extend([(0.0, still); 8]);
                plan.extend([(1.0, run), (0.27, run), (0.27, run), (0.27, run), (0.1, Doing { up: 7.5, ..jump }), (0.14, Doing { up: 5.0, ..jump }), (0.2, Doing { up: -4.0, ..jump }), (0.1, still), (0.8, sneak), (0.6, sneak), (1.0, swim), (0.4, swim)]);
                for (i, (mut t, d)) in plan.into_iter().enumerate() {
                    if i == 4 {
                        s.set("variable.lex_st", 0.0);
                    }
                    if (4..12).contains(&i) {
                        t = s.get("variable.lex_sl") / 8.6;
                    }
                    if i == 12 {
                        s.set("variable.lex_st", -60.0);
                    }
                    s.run(t, d);
                    let view = if d.swim { View { yaw: 196.0, pitch: 20.0, center: [0.0, 4.0, -14.0], zoom: 3.6 * size } } else { View { yaw: 196.0, pitch: 8.0, center: [0.0, 19.0, 0.0], zoom: 3.6 * size } };
                    cells.push(s.draw(view, cw, ch, 2));
                }
            }
        }
        // Agachado (de frente, de lado y por detrás) y nadando (como en F5 y de lado).
        "recogidas" => {
            (cw, ch, across) = (128, 130, 15);
            for w in wings::ALL.iter().filter(|w| some.is_empty() || some.contains(&w.id)) {
                let mut s = wearing(&skin, w.id);
                s.run(1.0, Doing::default());
                s.run(1.3, Doing { sneak: true, ..Default::default() });
                for yaw in [16.0, 100.0, 190.0] {
                    cells.push(s.draw(View { yaw, pitch: 6.0, center: [0.0, 18.0, 0.0], zoom: 3.0 }, cw, ch, 2));
                }
                s.run(1.5, Doing { speed: 4.0, swim: true, ..Default::default() });
                for (yaw, pitch) in [(182.0, 12.0), (110.0, 14.0)] {
                    cells.push(s.draw(View { yaw, pitch, center: [0.0, 4.0, -14.0], zoom: 3.0 }, cw, ch, 2));
                }
            }
        }
        // Auras de pie: por delante, por detrás y haciendo lo suyo.
        "auras" => {
            let big = !some.is_empty();
            (cw, ch, across) = if big { (330, 330, 6) } else { (250, 250, 8) };
            for (i, item) in catalog::of(Slot::Aura).iter().enumerate().filter(|a| !big || some.contains(&a.1.id)) {
                let (b, mut s) = (item.build(), around(&skin, i));
                eprintln!("{} huesos {} cubos {} hoja {:?} x{}, fórmulas {} letras", item.id, b.model.bones.len(), b.model.cubes(), b.sheet.size, b.sheet.frames.len(), b.model.motions().values().map(|v| v.to_string().len()).sum::<usize>());
                s.set("variable.lex_mt", -60.0);
                s.run(2.0, Doing::default());
                let mut plan = vec![(0.0, 22.0), (0.35, 22.0), (0.35, 200.0)];
                if big {
                    plan = vec![(0.0, 22.0), (0.3, 22.0), (0.3, 22.0), (0.3, 110.0), (0.3, 200.0), (0.3, 200.0)];
                }
                for (t, yaw) in plan {
                    s.run(t, Doing::default());
                    cells.push(s.draw(View { yaw, pitch: 9.0, center: [0.0, 16.5, 0.0], zoom: cw as f32 / 48.0 }, cw, ch, 2));
                }
                s.set("variable.lex_mt", 0.0);
                let n = if big { 6 } else { 5 };
                for _ in 0..n {
                    let long = s.get("variable.lex_ml");
                    s.run(long / (n as f32 + 0.6), Doing::default());
                    cells.push(s.draw(View { yaw: 22.0, pitch: 9.0, center: [0.0, 16.5, 0.0], zoom: cw as f32 / 48.0 }, cw, ch, 2));
                }
            }
        }
        // Cada postura: de lado y como se ve en F5 (corriendo, saltando, cayendo,
        // agachado y nadando).
        "posturas" => {
            (cw, ch, across) = (300, 210, 10);
            for (i, _) in catalog::of(Slot::Aura).iter().enumerate().filter(|a| some.is_empty() || some.contains(&a.1.id)) {
                let run = Doing { speed: 5.6, ..Default::default() };
                let air = Doing { air: true, ..run };
                for (first, d) in [(1.6, run), (0.16, Doing { up: 6.0, ..air }), (0.5, Doing { up: -11.0, ..air }), (1.5, Doing { sneak: true, ..Default::default() }), (1.8, Doing { speed: 4.0, swim: true, ..Default::default() })] {
                    let mut s = around(&skin, i);
                    s.set("variable.lex_mt", -60.0);
                    s.run(1.2, if d.air { run } else { Doing::default() });
                    s.run(first, d);
                    let center = if d.swim { [0.0, 6.0, -2.0] } else { [0.0, 16.0, 5.0] };
                    cells.push(s.draw(View { yaw: 118.0, pitch: 8.0, center, zoom: 4.6 }, cw, ch, 2));
                    s.run(0.2, d);
                    cells.push(s.f5(false, cw, ch));
                }
            }
        }
        // Todos los dibujos de las partículas, uno a uno.
        "dibujos" => {
            let zoom = if some.is_empty() { 2 } else { 6 };
            (cw, ch, across) = if some.is_empty() { (130, 230, 14) } else { (400, 420, 5) };
            for a in art::ALL.iter().filter(|a| some.is_empty() || some.contains(&a.name)) {
                for f in 0..a.frames {
                    let (p, mut c) = (a.frame(f), Picture::new(cw, ch));
                    let (x0, y0) = ((cw / zoom).saturating_sub(a.w) / 2, (ch / zoom).saturating_sub(a.h) / 2);
                    for y in 0..a.h.min(ch / zoom) * zoom {
                        for x in 0..a.w.min(cw / zoom) * zoom {
                            c.px[(y0 * zoom + y) * cw + x0 * zoom + x] = p.at(x / zoom, y / zoom);
                        }
                    }
                    cells.push(c);
                }
            }
        }
        // Estelas: quieto, corriendo (dos momentos y por detrás), saltando, al
        // caer, nadando, y como se ven en F5 corriendo y nadando.
        "estelas" => {
            let big = !some.is_empty();
            (cw, ch, across) = if big { (420, 300, 4) } else { (230, 170, 8) };
            let (run, still) = (Doing { speed: 5.6, ..Default::default() }, Doing::default());
            let swim = Doing { speed: 4.6, swim: true, ..still };
            for (i, _) in TRAILS.iter().enumerate().filter(|t| !big || some.contains(&t.1.id)) {
                let mut s = Stage::new(&skin);
                s.wear(Slot::Trail, Some(i));
                let k = cw as f32 / 230.0;
                let side = View { yaw: 74.0, pitch: 12.0, center: [0.0, 13.0, 13.0], zoom: 3.6 * k };
                s.run(2.0, still);
                cells.push(s.draw(View { center: [0.0, 14.0, 0.0], yaw: 30.0, ..side }, cw, ch, 2));
                s.run(1.5, run);
                cells.push(s.draw(side, cw, ch, 2));
                s.run(0.3, run);
                cells.push(s.draw(View { yaw: 140.0, pitch: 18.0, ..side }, cw, ch, 2));
                cells.push(s.f5(false, cw, ch));
                for k in 0..12 {
                    let t = k as f32 / 12.0 * 0.3;
                    s.step(0.025, Doing { up: 8.4 - 30.0 * t, air: true, ..run }, 8.4 * t - 15.0 * t * t);
                }
                cells.push(s.draw(View { center: [0.0, 20.0, 13.0], ..side }, cw, ch, 2));
                for k in 0..10 {
                    let t = 0.3 + k as f32 / 10.0 * 0.26;
                    s.step(0.026, Doing { up: 8.4 - 30.0 * t, air: true, ..run }, (8.4 * t - 15.0 * t * t).max(0.0));
                }
                s.run(0.13, still);
                cells.push(s.draw(View { center: [0.0, 14.0, 6.0], yaw: 40.0, pitch: 16.0, ..side }, cw, ch, 2));
                s.run(1.4, swim);
                cells.push(s.draw(View { center: [0.0, 6.0, 12.0], ..side }, cw, ch, 2));
                cells.push(s.f5(false, cw, ch));
            }
        }
        // Golpes, bajas y muertes: ocho momentos de cada uno; con nombres, más
        // grandes y más seguidos.
        "golpes" | "bajas" | "muertes" => {
            let slot = match what {
                "golpes" => Slot::Hit,
                "bajas" => Slot::Kill,
                _ => Slot::Death,
            };
            let big = !some.is_empty();
            let n = if big { 14 } else { 9 };
            (cw, ch, across) = if big { (330, 330, 7) } else { (200, 200, 9) };
            for (i, item) in catalog::of(slot).iter().enumerate().filter(|a| !big || some.contains(&a.1.id)) {
                let spark = item.spark().unwrap();
                let mut s = Stage::new(&skin);
                s.wear(slot, Some(i));
                s.focus = Some(slot);
                s.run(0.3, Doing::default());
                s.strike();
                s.run(0.034, Doing::default());
                let room = spark.room.map(|v| v * 17.07);
                let zoom = (cw as f32 / room[0]).min(ch as f32 / room[1]) * 0.94;
                for _ in 0..n {
                    cells.push(s.draw(View { yaw: 24.0, pitch: if slot == Slot::Hit { 8.0 } else { 18.0 }, center: [0.0, room[1] * 0.5 - 1.6, 0.0], zoom }, cw, ch, 2));
                    s.run((spark.lasts - 0.05) / n as f32, Doing::default());
                }
            }
        }
        // Mascotas: cada una de cerca; con nombres, desde varios lados. Un número
        // entre los nombres es el tamaño.
        "mascotas" => {
            let big = !some.is_empty();
            (cw, ch, across) = if big { (430, 400, 4) } else { (300, 270, 6) };
            for p in pets::all().filter(|p| !big || some.contains(&p.id)) {
                let mut w = Walk::new(p, None);
                eprintln!("{}", w.weight(p));
                w.stage.floor();
                w.stage.light = 0.4;
                w.hold();
                w.run(1.6, Doing::default(), None);
                // Las que vuelan, con las alas en alto.
                let flying = w.shown()[1] > 6.0;
                for _ in 0..120 {
                    if !flying || w.shown()[WING] > 34.0 {
                        break;
                    }
                    w.run(1.0 / 60.0, Doing::default(), None);
                }
                let up = w.center();
                let views: &[(f32, f32)] = if big { &[(-32.0, -10.0), (90.0, -4.0), (0.0, -6.0), (212.0, -24.0)] } else { &[(-38.0, -12.0)] };
                for &(yaw, pitch) in views {
                    let zoom = number.unwrap_or(13.0) * if big { 1.0 } else { 0.68 };
                    cells.push(w.stage.draw(View { yaw, pitch, center: [0.0, up + height.unwrap_or(9.5), if height.is_some() { -3.0 } else { 1.0 }], zoom }, cw, ch, 2));
                }
            }
        }
        // Lo que hace cada una: tira de momentos de cada cosa.
        "actos" => {
            (cw, ch, across) = (250, 230, 8);
            let p = pets::all().find(|p| some.contains(&p.id)).expect("qué mascota");
            let only: Vec<Act> = Act::ALL.into_iter().filter(|a| some.iter().any(|s| format!("{a:?}") == *s)).collect();
            let list = if only.is_empty() { p.temper.acts.iter().map(|a| a.0).filter(|a| !matches!(a, Act::Stand | Act::Stroll | Act::Chase | Act::Circle)).collect() } else { only };
            for act in list {
                let mut w = Walk::new(p, None);
                w.stage.floor();
                w.stage.light = 0.4;
                w.hold();
                w.run(1.5, Doing::default(), None);
                w.run(0.02, Doing::default(), Some(act));
                let long = w.stage.friend().map_or(1.0, |f| f.brain.long).min(5.5);
                eprintln!("{act:?} {long:.1} s");
                for _ in 0..8 {
                    w.run(long / 8.5, Doing::default(), None);
                    let c = w.shown();
                    cells.push(w.stage.draw(View { yaw: -52.0, pitch: -12.0, center: [c[0], c[1] * 0.75 + 9.0, c[2]], zoom: number.unwrap_or(8.0) }, cw, ch, 2));
                }
            }
        }
        // Una vuelta entera de lado y con la cámara quieta: vuelta <ids> [Acto] [aumento].
        "vuelta" => {
            (cw, ch, across) = (250, 260, 8);
            let act = Act::ALL.into_iter().find(|a| some.iter().any(|s| format!("{a:?}") == *s)).unwrap_or(Act::Loop);
            for p in pets::all().filter(|p| some.contains(&p.id)) {
                let mut w = Walk::new(p, None);
                w.stage.floor();
                w.stage.light = 0.4;
                w.hold();
                w.run(1.5, Doing::default(), None);
                w.run(0.02, Doing::default(), Some(act));
                let since = |w: &mut Walk| w.stage.friend().map_or(1.0, |f| f.brain.since);
                for _ in 0..240 {
                    if since(&mut w) > 0.03 {
                        break;
                    }
                    w.run(1.0 / 60.0, Doing::default(), None);
                }
                let long = w.stage.friend().map_or(1.0, |f| f.brain.long);
                let c = w.shown();
                for _ in 0..16 {
                    w.run(long / 16.0, Doing::default(), None);
                    cells.push(w.stage.draw(View { yaw: -80.0, pitch: -5.0, center: [c[0], c[1] + 11.0, c[2]], zoom: number.unwrap_or(7.0) }, cw, ch, 2));
                }
            }
        }
        // Un momento de un acto, de cerca y desde cuatro lados: momento <id> <Acto>
        // <segundo> [aumento]. Con «con», también tú; con «agachado», te agachas.
        "momento" => {
            (cw, ch, across) = (430, 400, 4);
            let p = pets::all().find(|p| some.contains(&p.id)).expect("qué mascota");
            let act = Act::ALL.into_iter().find(|a| some.iter().any(|s| format!("{a:?}") == *s)).unwrap_or(Act::Star);
            for (yaw, pitch) in [(-32.0, -12.0), (90.0, -5.0), (0.0, -8.0), (205.0, -32.0)] {
                let mut w = Walk::new(p, some.contains(&"con").then_some(&skin));
                w.stage.floor();
                w.stage.light = 0.4;
                w.run(2.0, Doing::default(), None);
                w.run(0.02, Doing::default(), Some(act));
                w.run(number.unwrap_or(1.0), Doing::default(), None);
                if some.contains(&"agachado") {
                    w.run(0.8, Doing { sneak: true, ..Default::default() }, None);
                }
                let c = w.shown();
                cells.push(w.stage.draw(View { yaw, pitch, center: [c[0], c[1] + if c[1] > 6.0 { 2.0 } else { 7.0 }, c[2]], zoom: height.unwrap_or(11.0) }, cw, ch, 2));
            }
        }
        // Una sola vista sin fondo, para ponerla al lado de otra: ficha <id> <vuelta>
        // <altura de la cámara> <aumento> <altura del centro> [luz] [alto] [Acto segundo].
        "ficha" => {
            let p = pets::all().find(|p| some.contains(&p.id)).expect("qué mascota");
            let act = Act::ALL.into_iter().find(|a| some.iter().any(|s| format!("{a:?}") == *s));
            let pitch = height.unwrap_or(-10.0);
            let [zoom, y, light, tall, at] = [16.0, 9.0, 0.4, 610.0, 0.0].map(|v| numbers.next().unwrap_or(v));
            let tall = tall as usize;
            let mut w = Walk::new(p, None);
            w.stage.light = light;
            w.hold();
            w.run(1.6, Doing::default(), None);
            for _ in 0..120 {
                if w.shown()[1] < 6.0 || w.shown()[WING] > 34.0 {
                    break;
                }
                w.run(1.0 / 60.0, Doing::default(), None);
            }
            if let Some(act) = act {
                w.run(0.02, Doing::default(), Some(act));
                w.run(at, Doing::default(), None);
            }
            let up = w.center();
            let pic = w.stage.draw(View { yaw: number.unwrap_or(35.0), pitch, center: [0.0, up + y, 0.0], zoom }, tall * 270 / 305, tall, 2);
            std::fs::write(&a[2], encode(&pic)).unwrap();
            return;
        }
        // Contigo: quieto, andando, corriendo, saltando, girando y parando.
        "paseo" => {
            (cw, ch, across) = (330, 260, 6);
            let p = pets::all().find(|p| some.contains(&p.id)).expect("qué mascota");
            let mut w = Walk::new(p, Some(&skin));
            w.stage.floor();
            let (walk, jump) = (Doing { speed: 4.3, ..Default::default() }, Doing { speed: 5.6, air: true, ..Default::default() });
            let run = Doing { speed: 5.6, ..walk };
            w.run(2.5, Doing::default(), None);
            for (t, d) in [(0.1, Doing::default()), (0.2, walk), (0.2, walk), (0.3, walk), (0.13, walk), (0.13, walk), (0.4, run), (0.1, run), (0.1, run), (0.6, run), (0.07, run), (0.07, run), (0.1, Doing { up: 7.0, ..jump }), (0.12, Doing { up: 3.0, ..jump }), (0.12, Doing { up: -3.0, ..jump }), (0.1, Doing { up: -7.0, ..jump }), (0.15, run), (0.2, run), (0.3, Doing { yaw: 240.0, ..run }), (0.3, Doing { yaw: 240.0, ..run }), (0.4, run), (0.5, run), (0.3, Doing::default()), (0.3, Doing::default()), (0.5, Doing::default()), (0.7, Doing::default()), (1.0, Doing::default()), (1.5, Doing::default()), (2.0, Doing::default()), (2.0, Doing::default()), (0.5, Doing { sneak: true, ..Default::default() }), (0.8, Doing { sneak: true, speed: 1.3, ..Default::default() }), (0.8, Doing { speed: 4.0, swim: true, ..Default::default() }), (0.6, Doing { speed: 4.0, swim: true, ..Default::default() }), (0.6, Doing { speed: 4.0, swim: true, ..Default::default() }), (0.6, Doing { speed: 4.0, swim: true, ..Default::default() })] {
                w.run(t, d, None);
                cells.push(w.stage.draw(View { yaw: 212.0, pitch: -14.0, center: [-8.0, 15.0, 0.0], zoom: number.unwrap_or(5.2) }, cw, ch, 2));
            }
        }
        // Nadando contigo: cuatro momentos de cada una.
        "nadar" => {
            (cw, ch, across) = (250, 210, 8);
            for p in pets::all().filter(|p| some.is_empty() || some.contains(&p.id)) {
                let mut w = Walk::new(p, Some(&skin));
                w.stage.floor();
                w.stage.light = 0.3;
                w.run(2.0, Doing::default(), None);
                for t in [2.4, 0.7, 0.7, 1.1] {
                    w.run(t, Doing { speed: 2.2, swim: true, ..Default::default() }, None);
                    cells.push(w.stage.draw(View { yaw: 212.0, pitch: -16.0, center: [0.0, 13.0, 0.0], zoom: number.unwrap_or(4.4) }, cw, ch, 2));
                }
            }
        }
        // Contigo de pie, su animación propia: dieciséis momentos; un segundo
        // número es hacia dónde se mira.
        "estrella" => {
            (cw, ch, across) = (300, 300, 8);
            for p in pets::all().filter(|p| some.contains(&p.id)) {
                let start = || {
                    let mut w = Walk::new(p, Some(&skin));
                    w.stage.floor();
                    w.stage.light = 0.3;
                    w.run(2.0, Doing::default(), None);
                    w.run(0.02, Doing::default(), Some(Act::Star));
                    w
                };
                // La que se posa sigue un rato después.
                let long = p.temper.star.long() * if p.temper.nature == Nature::Percher { 1.0 } else { 1.06 };
                // Primero se mira por dónde anda, para encuadrarla con su dueño.
                let yaw = height.unwrap_or(-26.0);
                let (sy, cy) = yaw.to_radians().sin_cos();
                let (mut low, mut high, r) = ([-9.0f32, 0.0f32], [9.0f32, 33.0f32], p.temper.room * 7.5);
                let mut w = start();
                for _ in 0..40 {
                    w.run(long / 40.0, Doing::default(), None);
                    let c = w.shown();
                    for (i, v) in [c[0] * cy - c[2] * sy, c[1] + 6.0].into_iter().enumerate() {
                        (low[i], high[i]) = (low[i].min(v - r), high[i].max(v + r));
                    }
                }
                let mid = (low[0] + high[0]) / 2.0;
                let zoom = number.filter(|z| *z > 0.0).unwrap_or(290.0 / (high[0] - low[0]).max(high[1] - low[1]));
                let mut w = start();
                for _ in 0..16 {
                    w.run(long / 16.0, Doing::default(), None);
                    cells.push(w.stage.draw(View { yaw, pitch: -12.0, center: [mid * cy, (low[1] + high[1]) / 2.0, -mid * sy], zoom }, cw, ch, 2));
                }
            }
        }
        // Un paso entero de lado, fotograma a fotograma: quieta, al paso y a la carrera.
        "pasos" => {
            (cw, ch, across) = (250, 230, 8);
            for p in pets::all().filter(|p| some.contains(&p.id)) {
                for (speed, dt) in [(0.0, 0.16), (2.4, 0.09), (5.6, 0.06)] {
                    let mut w = Walk::new(p, None);
                    w.stage.floor();
                    w.stage.light = 0.4;
                    w.hold();
                    let d = Doing { speed, ..Default::default() };
                    w.run(2.5, d, None);
                    for _ in 0..8 {
                        w.run(dt, d, None);
                        let c = w.shown();
                        cells.push(w.stage.draw(View { yaw: -78.0, pitch: -6.0, center: [c[0], c[1] * 0.8 + 9.0, c[2] + 1.0], zoom: number.unwrap_or(8.0) }, cw, ch, 2));
                    }
                }
            }
        }
        // Lo de la cabeza y lo del cuerpo, puesto. Con nombres: en grande, por los
        // cuatro lados y cuatro momentos de lo suyo.
        "cabezas" | "cuerpo" | "torso" | "manos" => {
            let (slot, tall, look) = match what {
                "cabezas" => (Slot::Head, 32.0, [-30.0, 90.0, 152.0]),
                "manos" => (Slot::Hands, 15.0, [28.0, 270.0, 204.0]),
                "torso" => (Slot::Torso, 19.0, [-28.0, 90.0, 152.0]),
                _ => (Slot::Body, 17.0, [208.0, 270.0, 24.0]),
            };
            let mark = |n: &str| some.contains(&n);
            let ids: Vec<&str> = some.iter().copied().filter(|n| !["casco", "peto", "pelo", "solo", "capa", "alas", "arriba", "abajo", "otro", "atras"].contains(n)).collect();
            let big = !ids.is_empty();
            let zoom = match slot { Slot::Head => [7.2, 13.0], Slot::Hands => [6.6, 11.0], _ => [5.6, 9.6] }[usize::from(big)];
            (cw, ch, across) = if big { (330, 330, 4) } else { (190, 190, 9) };
            let skin = if mark("pelo") { hairy(&skin) } else { skin.clone() };
            for (i, item) in catalog::of(slot).iter().enumerate().filter(|(_, t)| !big || ids.contains(&t.id)) {
                let mut s = Stage::new(&skin);
                s.wear(slot, Some(i));
                if mark("casco") {
                    s.put(Slot::Pet, Some(helmet()));
                    s.set("variable.lex_he", 1.0);
                }
                if mark("peto") {
                    s.put(Slot::Pet, Some(plate()));
                    s.set("variable.lex_ar", 1.0);
                }
                if mark("capa") {
                    s.wear(Slot::Cape, Some(0));
                }
                if mark("alas") {
                    s.wear(Slot::Wings, Some(0));
                }
                let b = item.build();
                eprintln!("{} huesos {} cubos {} textura {:?}×{}", item.id, b.model.bones.len(), b.model.cubes(), b.sheet.size, b.sheet.frames.len());
                // Mirando al cielo o a los pies.
                s.look = [if mark("arriba") { -60.0 } else if mark("abajo") { 60.0 } else { 0.0 }, 0.0];
                quiet(&mut s, slot);
                let look = facing(item.id, look);
                let sides: Vec<(f32, f32)> = if big { vec![(0.0, 3.0), (look[0], 9.0), (look[1], 3.0), (180.0, 6.0)] } else { look.map(|y| (y, 8.0)).to_vec() };
                for (yaw, pitch) in sides {
                    cells.push(s.draw(View { yaw, pitch, center: [0.0, tall, 0.0], zoom }, cw, ch, 2));
                }
                if big && !mark("solo") && lasts(&b).is_none() {
                    // La ropa: andando, corriendo, en el aire, agachado y nadando.
                    let run = Doing { speed: 5.6, ..Default::default() };
                    let back = look[2];
                    for (t, d, yaw) in [(0.9, Doing { speed: 3.0, ..Default::default() }, look[0]), (0.8, run, look[0]), (0.17, run, look[1]), (0.17, run, back), (0.2, Doing { up: 5.0, air: true, ..run }, look[0]), (0.3, Doing { up: -9.0, air: true, ..run }, back), (0.9, Doing { sneak: true, ..Default::default() }, look[0]), (0.4, Doing { sneak: true, ..Default::default() }, back)] {
                        s.run(t, d);
                        cells.push(s.draw(View { yaw, pitch: 9.0, center: [0.0, tall, 0.0], zoom }, cw, ch, 2));
                    }
                } else if big && !mark("solo") {
                    s.set(&format!("{}_t", clock(slot)), 0.0);
                    if mark("otro") {
                        // Lo que hace la otra vez, si por turnos hace dos cosas.
                        s.set(&format!("{}_o7", clock(slot)), 1.0);
                        s.set(&format!("{}_o6", clock(slot)), 0.0);
                    }
                    let long = lasts(&b).unwrap_or(4.0);
                    for _ in 0..8 {
                        s.run(long / 8.7, Doing::default());
                        // Desde atrás: como te ves tú en F5.
                        let yaw = if mark("atras") { 204.0 } else { look[0] };
                        cells.push(s.draw(View { yaw, pitch: 9.0, center: [0.0, tall, 0.0], zoom }, cw, ch, 2));
                    }
                }
            }
        }
        // Lo que hace cada cosa: de normal (4) y lo suyo (8); corriendo (4),
        // saltando y cayendo (4), agachado (2) y nadando (2). Dos filas por cosa.
        "gestos" => {
            (cw, ch, across) = (160, 160, 12);
            let slot = match some.first() { Some(&"cuerpo") => Slot::Body, Some(&"manos") => Slot::Hands, Some(&"torso") => Slot::Torso, _ => Slot::Head };
            let (tall, look, zoom) = match slot { Slot::Head => (31.0, [-34.0, 0.0, 148.0], 5.2), Slot::Hands => (15.0, [28.0, 0.0, 204.0], 4.6), Slot::Torso => (17.0, [-30.0, 0.0, 150.0], 4.4), _ => (17.0, [212.0, 0.0, 30.0], 4.2) };
            let mark = |n: &str| some.contains(&n);
            let some: Vec<&str> = some.iter().copied().filter(|n| !["casco", "capa", "alas"].contains(n)).collect();
            let clock = &format!("{}_t", clock(slot));
            for (i, item) in catalog::of(slot).iter().enumerate().filter(|(_, t)| some.len() < 2 || some.contains(&t.id)) {
                let mut s = Stage::new(&skin);
                s.wear(slot, Some(i));
                for (word, other) in [("capa", Slot::Cape), ("alas", Slot::Wings)] {
                    if mark(word) {
                        s.wear(other, Some(0));
                    }
                }
                quiet(&mut s, slot);
                let yaw = facing(item.id, look)[0];
                let (still, run, jump) = (Doing::default(), Doing { speed: 5.6, ..Default::default() }, Doing { speed: 5.6, air: true, ..Default::default() });
                let (sneak, swim) = (Doing { sneak: true, ..Default::default() }, Doing { speed: 4.0, swim: true, ..Default::default() });
                let long = lasts(&item.build()).unwrap_or(4.0);
                let mut plan = vec![(0.5, still, 0.0); 4];
                plan.extend([(long / 8.6, still, 0.0); 8]);
                plan.extend([(1.2, run, 0.0), (0.2, run, 0.0), (0.2, run, 0.0), (0.2, run, 0.0), (0.12, Doing { up: 7.5, ..jump }, 12.0), (0.16, Doing { up: 2.0, ..jump }, 18.0), (0.25, Doing { up: -8.0, ..jump }, 8.0), (0.09, still, 0.0), (0.9, sneak, 0.0), (0.7, sneak, 0.0), (1.2, swim, 0.0), (0.4, swim, 0.0)]);
                for (j, (t, d, _)) in plan.into_iter().enumerate() {
                    if j == 4 {
                        s.set(clock, 0.0);
                    }
                    if j == 12 {
                        s.set(clock, -60.0);
                    }
                    s.run(t, d);
                    let view = if d.swim { View { yaw: if slot == Slot::Head { -50.0 } else { yaw }, pitch: 18.0, center: [0.0, 6.0, -18.0], zoom: zoom * 0.9 } } else { View { yaw, pitch: 9.0, center: [0.0, tall, 0.0], zoom } };
                    cells.push(s.draw(view, cw, ch, 2));
                }
            }
        }
        // Varias cosas a la vez, de todas las ranuras que se nombren: por los cuatro
        // lados, corriendo, agachado y nadando.
        "conjuntos" => {
            (cw, ch, across) = (240, 280, 8);
            for outfit in &some {
                let mut s = Stage::new(&skin);
                for id in outfit.split('+') {
                    let slot = Slot::ALL.into_iter().find(|s| catalog::find(*s, id).is_some()).unwrap_or_else(|| panic!("no hay {id}"));
                    s.wear(slot, catalog::find(slot, id));
                }
                for clock in ["variable.lex_cab_t", "variable.lex_cue_t", "variable.lex_st"] {
                    s.run(1.0 / 60.0, Doing::default());
                    s.set(clock, -60.0);
                }
                s.run(1.6, Doing::default());
                let mut shot = |s: &mut Stage, yaw: f32, pitch: f32, center: V3| cells.push(s.draw(View { yaw, pitch, center, zoom: 5.4 }, cw, ch, 2));
                for (yaw, pitch) in [(0.0, 4.0), (-34.0, 9.0), (90.0, 4.0), (208.0, 9.0), (180.0, 6.0)] {
                    shot(&mut s, yaw, pitch, [0.0, 21.0, 0.0]);
                }
                s.run(1.3, Doing { speed: 5.6, ..Default::default() });
                shot(&mut s, 212.0, 9.0, [0.0, 21.0, 0.0]);
                s.run(1.2, Doing { sneak: true, ..Default::default() });
                shot(&mut s, 212.0, 9.0, [0.0, 21.0, 0.0]);
                s.run(1.4, Doing { speed: 4.0, swim: true, ..Default::default() });
                shot(&mut s, 212.0, 18.0, [0.0, 6.0, -8.0]);
            }
        }
        // Una escena seguida: quieto, andar, correr, saltar, caer, aterrizar y girar.
        _ => {
            (cw, ch, across) = (270, 270, 7);
            let w = wings::ALL.iter().find(|w| some.contains(&w.id)).expect("qué ala");
            let mut s = wearing(&skin, w.id);
            let (walk, jump) = (Doing { speed: 4.3, ..Default::default() }, Doing { speed: 5.6, air: true, ..Default::default() });
            let run = Doing { speed: 5.6, ..walk };
            let script = [(1.0, Doing::default()), (0.2, Doing::default()), (0.7, walk), (0.15, walk), (0.7, run), (0.12, run), (0.07, Doing { up: 7.5, ..jump }), (0.08, Doing { up: 5.0, ..jump }), (0.08, Doing { up: 3.0, ..jump }), (0.12, Doing { up: 0.5, ..jump }), (0.15, Doing { up: -5.0, ..jump }), (0.15, Doing { up: -9.0, ..jump }), (0.08, run), (0.1, run), (0.25, Doing { yaw: 260.0, ..walk }), (0.2, Doing { yaw: 260.0, ..walk }), (0.4, Doing { sneak: true, ..Default::default() }), (0.8, Doing { up: 0.0, air: true, ..Default::default() }), (0.5, Doing { air: true, ..Default::default() }), (0.2, Doing { air: true, ..Default::default() }), (0.2, Doing { air: true, ..Default::default() })];
            for (t, d) in script {
                s.run(t, d);
                cells.push(s.draw(View { yaw: 205.0, pitch: 8.0, center: [0.0, 19.0, 0.0], zoom: 5.0 }, cw, ch, 2));
            }
        }
    }
    let rows = cells.len().div_ceil(across);
    let mut out = Picture::new(cw * across.min(cells.len()), ch * rows);
    for (i, c) in cells.iter().enumerate() {
        let (x0, y0) = ((i % across) * cw, (i / across) * ch);
        for y in 0..ch {
            for x in 0..cw {
                let p = c.at(x, y);
                let back = [92.0, 116.0, 150.0].map(|v| v + 40.0 * (1.0 - y as f32 / ch as f32) - if x == 0 || y == 0 { 30.0 } else { 0.0 });
                let k = f32::from(p[3]) / 255.0;
                let at = (y0 + y) * out.w + x0 + x;
                let [r, g, b] = [0, 1, 2].map(|i| (f32::from(p[i]) * k + back[i] * (1.0 - k)) as u8);
                out.px[at] = [r, g, b, 255];
            }
        }
    }
    std::fs::write(&a[2], encode(&out)).unwrap();
    println!("{} dibujos, {}x{}", cells.len(), out.w, out.h);
}
