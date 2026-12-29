//! Cuánto tarda cada parte de dibujar al personaje en los paneles.
//! `cargo run --release -p lex-cosmetics --example personaje [cosméticos…]`
//! Sin decir cuáles, con unos cuantos conjuntos.

use std::time::Instant;

use lex_cosmetics::catalog::{self, Slot};
use lex_cosmetics::draw::View;
use lex_cosmetics::stage::{Act, Rack, Skin, Stage};

const SIZE: [usize; 2] = [366, 580];

fn main() {
    let own: Vec<String> = std::env::args().skip(1).collect();
    let sets: Vec<Vec<&str>> = if own.is_empty() {
        vec![
            vec![],
            vec!["pet-crow"],
            vec!["pet-crow", "head-kitsune", "aura-shadow", "trail-ender", "body-katana"],
            vec!["wings-angel", "pet-blackdragon"],
            vec!["aura-dragons"],
        ]
    } else {
        std::iter::once(own.iter().map(String::as_str).collect()).chain(own.iter().map(|i| vec![i.as_str()])).collect()
    };
    for ids in sets {
        let (mut stage, mut rack) = (Stage::new(&Skin::default()), Rack::default());
        for id in &ids {
            for slot in Slot::ALL {
                if let Some(n) = catalog::of(slot).iter().position(|i| i.id == *id) {
                    stage.put(slot, rack.get(slot, n));
                }
            }
        }
        stage.run(2.5, Act::Run.at(0.0).0);
        // La misma imagen una y otra vez, como en el panel.
        let mut image = vec![0u32; SIZE[0] * SIZE[1]];
        for soft in [1, 2] {
            let mut all: Vec<[f64; 3]> = Vec::new();
            let mut quads = 0;
            for i in 0..80 {
                let ms = |t: Instant| t.elapsed().as_secs_f64() * 1000.0;
                let begin = Instant::now();
                stage.step(0.004, Act::Run.at(1.0).0, 0.0);
                stage.step(0.004, Act::Run.at(1.0).0, 0.0);
                let step = ms(begin);
                let begin = Instant::now();
                quads = stage.corners().len() / 4;
                let build = ms(begin);
                let view = View { yaw: i as f32 * 4.5, pitch: -7.0, center: stage.center(), zoom: 7.2 };
                let begin = Instant::now();
                stage.draw_to(view, SIZE, soft, true, &mut image, u32::from_le_bytes);
                std::hint::black_box(&image);
                all.push([step, build, ms(begin)]);
            }
            // El cuarto más rápido, y el décimo peor: lo que estorban otros programas.
            let of = |k: usize| {
                let mut v: Vec<f64> = all.iter().map(|a| a[k]).collect();
                v.sort_by(f64::total_cmp);
                format!("{:.2} ({:.2})", v[v.len() / 4], v[v.len() * 9 / 10])
            };
            println!("a {soft}: mover {}  caras {}  dibujar {} ms, {quads} caras, {} carteles: {}", of(0), of(1), of(2), stage.shown().count(), ids.join(" "));
        }
    }
}
