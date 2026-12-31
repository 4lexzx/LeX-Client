//! `lex-hub [puerto] [archivo]`: el servicio en este equipo. En el archivo recuerda de quién
//! es cada cuenta; sin él, lo olvida al cerrarse.

#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::io::Result<()> {
    let mut args = std::env::args().skip(1);
    let port = args.next().and_then(|p| p.parse().ok()).unwrap_or(19191);
    let door = std::net::TcpListener::bind(("0.0.0.0", port))?;
    println!("LeX en marcha: ws://127.0.0.1:{port}/v1");
    lex_hub::home::Home::open(door, args.next().map(Into::into)).join()
}
#[cfg(target_arch = "wasm32")]
fn main() {}
