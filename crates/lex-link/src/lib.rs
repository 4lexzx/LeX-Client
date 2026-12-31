//! Los LeX de una misma partida se ven los cosméticos unos a otros.
//!
//! Ni el servidor de Minecraft ni el juego saben nada de los cosméticos, así que cada cliente
//! se lo cuenta a un servicio aparte, como hacen los clientes de Java: quién es, qué lleva y a
//! quién tiene delante. El servicio empareja a los que se tienen delante y le dice a cada uno
//! lo que llevan los demás. En una red local además se lo dicen entre ellos, sin internet.
//!
//! Lo usan igual Bedrock, Java y el móvil: `Party` es todo lo que hace falta.

pub mod hash;
pub mod hub;
mod key;
pub mod lan;
pub mod link;
pub mod party;
pub mod socket;
#[cfg(feature = "tls")]
mod tls;
#[cfg(windows)]
pub mod windows;
pub mod wire;

pub use key::{Key, Kind};
pub use party::{Options, Party};
pub use wire::{Act, Look};

/// Dónde está el servicio de todos. Sin él, solo se ven los de una misma red.
pub const ADDRESS: Option<&str> = Some("wss://lexclient.pages.dev/v1");
