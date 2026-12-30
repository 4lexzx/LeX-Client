//! Una página que dibuja al personaje con los mismos programas que la app, para verlos en un
//! navegador: `cargo run --example web -- <salida.html> [cosméticos] [segundos] [vuelta]`.

use figura::paint::{BACK, DOTS, PAINT, ROOM, SHADE, points, source};
use figura::{Show, sample, sky, worn};
use lex_cosmetics::body::encode;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn floats<'a>(all: impl IntoIterator<Item = &'a f32>) -> String {
    hex(&all.into_iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>())
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().expect("falta dónde dejarla");
    let ids = args.next().unwrap_or_else(|| sample::CLOTHES.into());
    let [seconds, turn] = [(); 2].map(|()| args.next().and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0));
    let mut show = Show::new(&sample::skin(), &worn(&ids));
    (0..(seconds * 60.0) as usize).for_each(|_| show.step(1.0 / 60.0));
    let ([yaw, pitch], size) = (show.turn.now(), [1204.0, 540.0]);
    let yaw = yaw + turn;
    show.actor.pose(yaw, pitch);
    let camera = show.camera(size);
    let program = |p: [&str; 2]| p.map(|body| format!("{:?}", source("300", "centroid ", body))).join(",");
    let sheets: Vec<String> = show.actor.sheets().enumerate().map(|(i, all)| format!("{:?}", hex(&encode(&all[show.actor.frame(i)])))).collect();
    let counts: Vec<usize> = show.actor.faces().map(<[_]>::len).collect();
    let dots: Vec<[f32; 4]> = sky::stars(size, 1.0).chain(sky::motes(size, camera.x(), 1.0, true)).map(|d| [d.at[0], d.at[1], d.half, d.light]).collect();
    let shades: Vec<[f32; 4]> = show.shades().collect();
    let data = format!(
        "const PAINT=[{}],SHADE=[{}],BACK=[{}],DOTS=[{}],ROOM={ROOM},COUNTS={counts:?},SIZE={size:?},EYE={:?},SHADES={shades:?},LIGHTS={dots:?};\nconst POINTS={:?},BONES={:?},ART=[{}];",
        program(PAINT),
        program(SHADE),
        program(BACK),
        program(DOTS),
        camera.matrix(yaw, pitch).as_flattened(),
        floats(points(&show.actor).as_flattened().as_flattened()),
        floats(show.actor.bones.as_flattened().as_flattened()),
        sheets.join(",")
    );
    std::fs::write(out, include_str!("web.html").replace("/*DATOS*/", &data)).expect("no se puede escribir");
}
