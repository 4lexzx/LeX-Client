//! Hace el archivo con los cosméticos ya pintados que va dentro de LeX:
//! `cargo run --release --example cosmeticos -- <dónde/cosmeticos.zip>`.

fn main() {
    let at = std::path::PathBuf::from(std::env::args().nth(1).expect("falta dónde dejarlo"));
    let begin = std::time::Instant::now();
    let zip = lex::pack::ship();
    std::fs::write(&at, &zip).expect("no se puede escribir");
    println!("{}: {:.1} MB en {:.1?}", at.display(), zip.len() as f32 / 1e6, begin.elapsed());
}
