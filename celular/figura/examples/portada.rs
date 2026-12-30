//! La portada de la app de LeX en varios momentos, dibujada con el procesador:
//! `cargo run --example portada -- <salida.png> [skin.png|-] [cosméticos separados por comas]`.

use figura::{Show, sample, worn};
use lex_cosmetics::body::{decode, encode};
use lex_cosmetics::draw::{Canvas, Scene, View};
use lex_cosmetics::model::Picture;
use lex_cosmetics::stage::Skin;

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().expect("falta dónde dejarla");
    let skin = args.next().filter(|s| s != "-").map(|s| Skin::new(decode(&std::fs::read(s).expect("no se puede leer la skin")).expect("no es una skin"))).unwrap_or_else(sample::skin);
    let ids = args.next().unwrap_or_else(|| sample::CLOTHES.into());
    let from = std::time::Instant::now();
    let mut show = Show::new(&skin, &worn(&ids));
    println!("listo en {} ms, {} caras", from.elapsed().as_millis(), show.actor.quads().count());
    // La pantalla de un celular, a un tercio, y seis momentos.
    let (w, h, across) = (802usize, 360usize, 2usize);
    let mut all = Picture::new(w * across, h * 3);
    all.px.fill([15, 20, 34, 255]);
    let camera = show.camera([w as f32, h as f32]);
    for n in 0..6 {
        match n {
            2 => show.poke(),
            3 => show.run = true,
            4 => (show.run, _) = (false, show.turn.drag(300.0, 0.0)),
            _ => {}
        }
        for _ in 0..[1, 80, 14, 60, 1, 330][n] {
            show.step(1.0 / 60.0);
        }
        let [yaw, pitch] = show.turn.now();
        show.actor.pose(yaw, pitch);
        // El que dibuja con el procesador pone en el centro el punto que se le diga: aquí va a
        // donde lo pone la cámara de la tarjeta gráfica.
        let m = camera.matrix(yaw, pitch);
        let middle: [f32; 4] = std::array::from_fn(|k| m[1][k] * 17.0 + m[3][k]);
        let at = [(1.0 + middle[0] / middle[3]) / 2.0 * w as f32, (1.0 - middle[1] / middle[3]) / 2.0 * h as f32];
        let view = View { yaw, pitch, center: [0.0, 17.0, 0.0], zoom: camera.zoom() };
        let sheets: Vec<&Picture> = show.actor.sheets().enumerate().map(|(k, all)| &all[show.actor.frame(k)]).collect();
        let mut canvas = Canvas::default();
        canvas.light = 0.55;
        let big = canvas.render(&Scene { quads: &show.actor.quads().collect::<Vec<_>>(), textures: &sheets, sprites: &[], sheet: &Picture::default(), view, size: [w * 2, h * 2], soft: 2 });
        let (dx, dy) = (at[0] as i32 - w as i32, at[1] as i32 - h as i32);
        for y in 0..h {
            for x in 0..w {
                let (fx, fy) = (x as i32 - dx, y as i32 - dy);
                if fx >= 0 && fy >= 0 && (fx as usize) < w * 2 && (fy as usize) < h * 2 {
                    let c = big.at(fx as usize, fy as usize);
                    let to = &mut all.px[(n / across * h + y) * w * across + n % across * w + x];
                    let a = u32::from(c[3]);
                    *to = std::array::from_fn(|i| if i == 3 { 255 } else { ((u32::from(c[i]) * a + u32::from(to[i]) * (255 - a)) / 255) as u8 });
                }
            }
        }
    }
    std::fs::write(out, encode(&all)).expect("no se puede escribir");
}
