//! Cuánto cuesta dibujar la tarjeta de cada cosmético.
//! `cargo run --release -p lex-cosmetics --example tiempos [ancho alto] [vivas]`
//! Con «vivas», lo que cuesta prepararlos con toda su animación.
use std::time::Instant;

use lex_cosmetics::catalog::{self, Slot};
use lex_cosmetics::stage::Portrait;

fn main() {
    let args: Vec<usize> = std::env::args().skip(1).filter_map(|a| a.parse().ok()).collect();
    let size = [args.first().copied().unwrap_or(142), args.get(1).copied().unwrap_or(108)];
    let live = std::env::args().any(|a| a == "vivas");
    let mut whole = 0.0;
    for slot in Slot::ALL {
        let mut all = Vec::new();
        for (i, item) in catalog::of(slot).iter().enumerate() {
            let t = Instant::now();
            drop(if live { item.build() } else { item.still() });
            let made = t.elapsed().as_secs_f32() * 1000.0;
            let t = Instant::now();
            let p = Portrait::new(slot, i, live, size);
            let placed = t.elapsed().as_secs_f32() * 1000.0 - made;
            let t = Instant::now();
            if let Some(mut p) = p {
                std::hint::black_box(p.draw());
            }
            all.push((made + placed + t.elapsed().as_secs_f32() * 1000.0, item.id, made, placed, t.elapsed().as_secs_f32() * 1000.0));
        }
        let sum: f32 = all.iter().map(|a| a.0).sum();
        whole += sum;
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!("{:<9} {:>3} tarjetas, {:>7.0} ms; las que más:", slot.name(), all.len(), sum);
        for (t, id, made, placed, drawn) in all.iter().take(4) {
            println!("    {id:<22} {t:>6.0} ms = hacerla {made:.0} + ponerla {placed:.0} + dibujarla {drawn:.0}");
        }
    }
    println!("en total {whole:.0} ms");
}
