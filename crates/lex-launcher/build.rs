//! El icono y la ficha del programa, y el cliente que lleva dentro.

use std::path::{Path, PathBuf};

fn main() {
    let here = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let root = here.parent().and_then(Path::parent).unwrap();
    let icon = here.join("assets").join("icon.ico");
    println!("cargo:rerun-if-changed={}", icon.display());
    let mut res = winresource::WindowsResource::new();
    res.set_icon(&icon.to_string_lossy()).set("ProductName", "LeX Client").set("FileDescription", "LeX Client").set("OriginalFilename", "LeX Client.exe").set("InternalName", "LeX Client");
    if let Err(e) = res.compile() {
        println!("cargo:warning=sin icono: {e}");
    }

    // El cliente se compila antes: `cargo build --release -p lex-client`. Al
    // desarrollar no va dentro: se usa el que haya al lado.
    let dll = root.join("target").join("release").join("LeXClient.dll");
    println!("cargo:rerun-if-changed={}", dll.display());
    let inside = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("cliente.dll");
    if std::env::var("PROFILE").as_deref() == Ok("release") {
        std::fs::copy(&dll, &inside).expect("falta el cliente: cargo build --release -p lex-client");
    } else {
        std::fs::write(&inside, []).unwrap();
    }
}
