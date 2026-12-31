//! El servicio que le cuenta a cada LeX lo que llevan los demás de su partida.
//!
//! Lo que decide está en `lex_link::hub`. Aquí están sus dos casas: `home`, un programa para
//! un equipo propio, y `worker`, para Cloudflare (con `worker/index.js`).

#[cfg(not(target_arch = "wasm32"))]
pub mod home;
#[cfg(target_arch = "wasm32")]
mod worker;
