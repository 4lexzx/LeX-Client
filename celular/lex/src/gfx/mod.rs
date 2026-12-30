//! Dibujar encima del juego: el enganche al cambio de fotograma y el pintor de
//! OpenGL ES, que es con lo que dibuja Minecraft en el celular.

pub mod live;
pub mod sheet;
pub mod size;
#[cfg(target_os = "android")]
pub mod gl;
#[cfg(target_os = "android")]
pub mod painter;

use std::path::Path;
use std::sync::atomic::AtomicU8;

use egui::{ClippedPrimitive, TexturesDelta};

use crate::warning;

/// Lo que hay que dibujar en un fotograma.
pub struct Frame<'a> {
    pub textures: TexturesDelta,
    /// `None`: lo mismo que el anterior. El HUD no cambia en cada fotograma.
    pub shapes: Option<&'a [ClippedPrimitive]>,
    pub scale: f32,
}

/// Una captura: ancho, alto y colores.
pub type Picture = (u32, u32, Vec<u8>);

/// Cómo acabó la última captura guardada: 0 nada nuevo, 1 bien, 2 mal.
pub static SAVED: AtomicU8 = AtomicU8::new(0);

/// Guarda una imagen, ya entera y con su nombre: en la carpeta de las fotos Android no deja
/// poner nada que no lo sea, ni siquiera un rato.
pub fn write_png(path: &Path, (w, h, data): &Picture) -> bool {
    let write = || -> Result<(), png::EncodingError> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let mut whole = Vec::with_capacity(data.len() / 4);
        let mut e = png::Encoder::new(&mut whole, *w, *h);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        e.set_compression(png::Compression::Fast);
        e.write_header()?.write_image_data(data)?;
        Ok(std::fs::write(path, whole)?)
    };
    match write() {
        Ok(()) => true,
        Err(e) => {
            _ = std::fs::remove_file(path);
            warning!("captura en {}: {e}", path.display());
            false
        }
    }
}

/// OpenGL da la imagen de abajo arriba y con la transparencia que le quede: se
/// pone derecha y opaca.
pub fn upright(raw: &[u8], w: usize) -> Vec<u8> {
    raw.chunks_exact(w * 4).rev().flat_map(|row| row.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2], 255])).collect()
}

#[cfg(target_os = "android")]
pub use hooks::install;

#[cfg(target_os = "android")]
mod hooks {
    use std::cell::Cell;
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicBool, Ordering};

    use crate::hook::{self, Original};
    use crate::{info, loader};

    static SWAP: Original = Original::new();
    /// Está desviada la función entera, y no solo la llamada del juego.
    static WHOLE: AtomicBool = AtomicBool::new(false);

    thread_local! {
        /// Si en este hilo dibuja el juego. Android dibuja sus ventanas en otro, que
        /// pasa por la misma función.
        static GAME: Cell<Option<bool>> = const { Cell::new(None) };
    }

    fn of_android() -> bool {
        let mut name = [0u8; 16];
        unsafe { libc::prctl(libc::PR_GET_NAME, name.as_mut_ptr()) };
        name.starts_with(b"RenderThread\0") || name.starts_with(b"hwuiTask")
    }

    unsafe extern "C" fn swap(display: *mut c_void, surface: *mut c_void) -> u32 {
        let game = GAME.get().unwrap_or_else(|| {
            let game = !WHOLE.load(Ordering::Relaxed) || !of_android();
            GAME.set(Some(game));
            game
        });
        if game {
            #[cfg(feature = "dev")]
            super::painter::load::clock::turn(1);
            crate::log::guard("fotograma", || crate::overlay::present(display, surface));
            #[cfg(feature = "dev")]
            {
                super::painter::load::burn();
                super::painter::load::clock::turn(0);
            }
        }
        let f: unsafe extern "C" fn(*mut c_void, *mut c_void) -> u32 = unsafe { SWAP.get() };
        unsafe { f(display, surface) }
    }

    /// Cada vez que el juego termina una imagen pasa por aquí antes de enseñarla.
    pub fn install() -> Result<(), &'static str> {
        let detour = swap as *const ();
        // Mejor solo la llamada del juego; si no se encuentra, la función entera.
        let how = if unsafe { hook::import(hook::GAME, c"eglSwapBuffers", detour, &SWAP) } {
            "la llamada del juego"
        } else if WHOLE.swap(true, Ordering::Relaxed) {
            return Err("ya estaba enganchado");
        } else if unsafe { hook::inline(loader::symbol(c"libEGL.so", c"eglSwapBuffers"), detour, &SWAP) } {
            "la función de Android"
        } else {
            return Err("no se encontró dónde termina el juego cada imagen");
        };
        info!("dibujo enganchado a {how}");
        super::live::install();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_is_written_whole_or_not_at_all() {
        let folder = std::env::temp_dir().join(format!("lex-fotos-{}", std::process::id()));
        let path = folder.join("una.png");
        assert!(write_png(&path, &(2, 1, vec![1, 2, 3, 255, 4, 5, 6, 255])));
        let names: Vec<_> = std::fs::read_dir(&folder).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(names, ["una.png"]);
        // Con los colores que le faltan no sale ninguna.
        assert!(!write_png(&path, &(2, 1, vec![1, 2, 3])) && !path.exists());
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_picture_ends_up_the_right_way_up() {
        let raw = [[1u8, 2, 3, 0], [4, 5, 6, 0], [7, 8, 9, 40], [10, 11, 12, 90]];
        assert_eq!(upright(raw.as_flattened(), 2), [7, 8, 9, 255, 10, 11, 12, 255, 1, 2, 3, 255, 4, 5, 6, 255]);
    }
}
