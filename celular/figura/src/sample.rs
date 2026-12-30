//! El personaje de muestra, hasta que se sabe cómo vas tú.

use lex_cosmetics::model::Picture;
use lex_cosmetics::stage::Skin;

/// Lo que lleva puesto.
pub const CLOTHES: &str = "wings-frost,pet-icedragon,head-hornsice,body-katana";

const CLOTH: [u8; 4] = [24, 28, 40, 255];
const DARK: [u8; 4] = [15, 17, 26, 255];
const BLUE: [u8; 4] = [70, 172, 255, 255];
const PANTS: [u8; 4] = [36, 40, 54, 255];
const HAIR: [u8; 4] = [30, 32, 42, 255];
const FACE: [u8; 4] = [226, 178, 146, 255];

/// La skin de LeX: sudadera oscura con ribetes azules.
pub fn skin() -> Skin {
    let mut p = Picture::new(64, 64);
    let mut fill = |x: usize, y: usize, w: usize, h: usize, c: [u8; 4]| {
        for (x, y) in (y..y + h).flat_map(|y| (x..x + w).map(move |x| (x, y))) {
            // Un poco de grano, como el que se pinta a mano.
            let grain = ((x * 37 + y * 91) % 7) as i16 - 3;
            let [r, g, b, a] = c;
            let [r, g, b] = [r, g, b].map(|v| (i16::from(v) + grain).clamp(0, 255) as u8);
            p.px[y * 64 + x] = [r, g, b, a];
        }
    };
    // Cabeza: pelo por todas partes y la cara delante.
    fill(0, 0, 32, 16, HAIR);
    fill(8, 10, 8, 6, FACE);
    fill(16, 0, 8, 8, [198, 152, 122, 255]);
    for (x, y) in [(8, 10), (15, 10), (9, 9), (10, 10), (13, 10), (8, 11), (15, 11)] {
        fill(x, y, 1, 1, HAIR);
    }
    for x in [9, 13] {
        fill(x, 12, 1, 1, [245, 248, 255, 255]);
        fill(x + 1, 12, 1, 1, BLUE);
    }
    fill(11, 14, 2, 1, [186, 132, 108, 255]);
    // Cuerpo.
    fill(16, 16, 24, 16, CLOTH);
    fill(20, 20, 8, 1, DARK);
    fill(23, 21, 1, 11, DARK);
    fill(24, 21, 1, 11, DARK);
    fill(20, 30, 8, 2, DARK);
    // El rayo de LeX en el pecho.
    for (x, y) in [(26, 22), (25, 23), (26, 23), (25, 24), (26, 24), (25, 25)] {
        fill(x, y, 1, 1, BLUE);
    }
    for at in [[40, 16], [32, 48]] {
        fill(at[0], at[1], 16, 16, CLOTH);
        fill(at[0], at[1] + 11, 16, 1, BLUE);
        fill(at[0], at[1] + 13, 16, 3, FACE);
        fill(at[0] + 8, at[1], 4, 4, FACE);
    }
    for at in [[0, 16], [16, 48]] {
        fill(at[0], at[1], 16, 16, PANTS);
        fill(at[0], at[1] + 12, 16, 1, BLUE);
        fill(at[0], at[1] + 13, 16, 3, DARK);
    }
    Skin::new(p)
}
