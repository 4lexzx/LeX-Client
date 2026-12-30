//! Lo que cuesta cada parte de una imagen, con lo que se lleve puesto:
//! `cargo run --example coste -- [cosméticos separados por comas]`.

use std::time::Instant;

use figura::{Show, sample, worn};

fn main() {
    let ids = std::env::args().nth(1).unwrap_or_else(|| "wings-frost,pet-icedragon,head-visor,body-blackhole,aura-frost".into());
    let mut show = Show::new(&sample::skin(), &worn(&ids));
    let (mut step, mut pose, n) = (0.0, 0.0, 2000);
    for _ in 0..n {
        let from = Instant::now();
        show.step(1.0 / 89.0);
        step += from.elapsed().as_secs_f64();
        let from = Instant::now();
        show.actor.pose(24.0, -6.0);
        pose += from.elapsed().as_secs_f64();
    }
    println!("moverse {:.3} ms, ponerse {:.3} ms, {} caras", step * 1000.0 / f64::from(n), pose * 1000.0 / f64::from(n), show.actor.quads().count());
}
