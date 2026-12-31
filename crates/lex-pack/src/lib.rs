//! Los paquetes de recursos: leer los del juego y los del usuario, y crear el
//! de LeX.

pub mod archive;
pub mod arms;
pub mod bodies;
pub mod build;
pub mod chat;
pub mod hand;
pub mod icons;
pub mod image;
pub mod install;
pub mod neck;
pub mod panorama;
pub mod source;
pub mod sparks;
pub mod speed;
pub mod start;

pub use image::Image;
pub use source::{Game, Layer, Vanilla};
