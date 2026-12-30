//! Prepara LeX para llevarlo a un celular:
//! `cargo run --release --example instalable -- <liblex.so> <LeX-Client.mcmod> [cosmeticos.zip|-] [novedad]…`.
//!
//! Sale un solo archivo, que se abre con LeviLauncher, y a su lado la carpeta `publicar`:
//! lo que hay que subir para que quien ya tiene LeX reciba esta versión sin hacer nada.

use std::path::Path;

/// Las versiones de Minecraft con las que se abre: la que se ha probado y las siguientes. Con
/// una que no conoce, LeX deja apagado lo que no encuentra, y así puede avisar de que ya hay
/// un LeX nuevo para ella.
const GAME: &[&str] = &["1.26.71*", ">=1.26.71"];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [library, out, rest @ ..] = &args[..] else { panic!("falta la biblioteca o dónde dejar el resultado") };
    let read = |p: &str| std::fs::read(p).unwrap_or_else(|e| panic!("{p}: {e}"));
    let library = read(library);
    // ELF de 64 bits para ARM: lo que lleva un celular.
    assert!(library.starts_with(b"\x7fELF\x02") && library[18] == 0xB7, "esa biblioteca no es de celular");
    let cosmetics = rest.first().filter(|p| *p != "-").map_or_else(lex::pack::ship, |p| read(p));
    let manifest = serde_json::json!({
        "type": "preload-native",
        // También es el nombre de su carpeta: sin espacios.
        "name": "LeX-Client",
        "author": "4lexzx",
        "description": "Cosméticos, módulos, HUD y menú de LeX",
        "version": env!("CARGO_PKG_VERSION"),
        "minecraft_versions": GAME,
        "entry": "liblex.so",
        "icon": "icon.png",
        // Al actualizar LeX, lo suyo se cambia sin preguntar por cada archivo.
        "overwrite_files": ["liblex.so", "cosmeticos.zip", "icon.png"],
    });
    let manifest = serde_json::to_vec_pretty(&manifest).expect("es JSON");
    let icon = include_bytes!("../../../crates/lex-ui/assets/logo.png");
    let files: [(&str, &[u8]); 4] = [("manifest.json", &manifest), ("icon.png", icon), ("liblex.so", &library), ("cosmeticos.zip", &cosmetics)];
    let zip = lex::zip::pack(files);
    let folder = Path::new(out).parent().unwrap_or(Path::new("."));
    let ready = folder.join("publicar");
    std::fs::create_dir_all(&ready).unwrap_or_else(|e| panic!("{}: {e}", ready.display()));
    let write = |to: &Path, b: &[u8]| std::fs::write(to, b).unwrap_or_else(|e| panic!("{}: {e}", to.display()));
    write(Path::new(out), &zip);
    println!("{out}: {:.1} MB", zip.len() as f32 / 1e6);
    for (name, b) in files {
        write(&ready.join(name), b);
    }
    let list = lex::update::list(&ready, env!("CARGO_PKG_VERSION"), rest.get(1..).unwrap_or_default()).unwrap_or_else(|e| panic!("{e}"));
    write(&ready.join("novedades.json"), &serde_json::to_vec_pretty(&list).expect("es JSON"));
    println!("{}: {}", ready.display(), list["novedades"]);
}
