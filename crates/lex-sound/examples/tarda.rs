//! Cuánto tarda en salir un sonido desde que se pide, con el volumen a cero para no
//! molestar: `tarda`; o para oírlos todos seguidos: `tarda oir`.

use std::time::Duration;

fn main() {
    let loud = std::env::args().nth(1).is_some_and(|a| a == "oir");
    let names = ["Campana", "Pop", "Cristal", "Moneda", "Clic", "Golpe seco", "Láser", "Doble campana", "Triunfo", "Flecha", "Espadazo", "Madera", "Tambor", "Burbuja", "Crítico"];
    for (i, name) in names.iter().enumerate() {
        lex_sound::play(name, if loud { 0.6 } else { 0.0 });
        std::thread::sleep(Duration::from_millis(if loud { 900 } else if i % 3 == 0 { 3040 } else { 150 }));
        println!("{name}: {:?}", lex_sound::lag());
    }
}
