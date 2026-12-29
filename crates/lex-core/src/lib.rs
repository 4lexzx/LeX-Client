//! La parte de LeX Client que no depende de Windows ni del juego.

pub mod catalog;
pub mod channel;
pub mod config;
pub mod keys;
pub mod effects;
pub mod module;
pub mod value;

pub use config::Config;
pub use keys::GameKeys;
pub use module::{Category, Module, Setting, Tweak};
pub use value::{Color, Key, Kind, Value};

/// Identificador del pack de LeX, tal y como lo guarda el juego:
/// `5d1f0b7e-6c1a-4f0e-9a55-1e0c11e47a01`.
pub const PACK_ID: [u64; 2] = [0x5d1f_0b7e_6c1a_4f0e, 0x9a55_1e0c_11e4_7a01];
