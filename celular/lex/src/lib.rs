//! LeX Client para el Minecraft Bedrock de celular: la biblioteca que vive
//! dentro del juego.
//!
//! LeviLauncher la carga como un mod antes de que el juego lea sus paquetes; por
//! eso arranca ya con los cosméticos, los módulos y el HUD puestos. Es un
//! proyecto aparte del de PC: de él solo lee lo que es común a los dos.

pub mod app;
#[path = "../../../crates/lex-client/src/careful.rs"]
pub mod careful;
pub mod chat;
pub mod cover;
#[cfg(feature = "dev")]
pub mod dev;
pub mod game;
pub mod gfx;
pub mod hook;
pub mod input;
pub mod light;
pub mod loader;
pub mod log;
pub mod net;
pub mod overlay;
pub mod pack;
pub mod phone;
pub mod sys;
pub mod ui;
pub mod update;
pub mod zip;

use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

static DIR: OnceLock<PathBuf> = OnceLock::new();
static OWN: OnceLock<PathBuf> = OnceLock::new();
/// LeX está puesto: el lanzador lo apaga al cerrar el juego.
static ACTIVE: AtomicBool = AtomicBool::new(false);

/// Carpeta de datos del cliente: la que se ve desde el explorador de archivos, con tu
/// configuración y el registro. Guardar algo en ella tarda: nunca desde el juego.
pub fn dir() -> PathBuf {
    DIR.get_or_init(|| std::env::temp_dir().join("lex-celular")).clone()
}

/// La carpeta que solo ve la aplicación, para todo lo demás: en ella se guarda al momento.
pub fn own() -> PathBuf {
    OWN.get_or_init(dir).clone()
}

/// Segundos desde que se cargó el cliente: el mismo reloj para todo.
pub fn now() -> f64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

pub fn active() -> bool {
    ACTIVE.load(Ordering::Relaxed)
}

/// Las pruebas que encienden LeX van de una en una. Al acabar cada una queda apagado.
#[cfg(test)]
fn alone() -> impl Drop {
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    struct Turn(#[allow(dead_code)] std::sync::MutexGuard<'static, ()>);
    impl Drop for Turn {
        fn drop(&mut self) {
            ACTIVE.store(false, Ordering::Relaxed);
        }
    }
    Turn(ONE.lock().unwrap_or_else(|e| e.into_inner()))
}

#[cfg(target_os = "android")]
mod entry {
    //! Lo que llama el lanzador, en este orden: cargar, encender, apagar y soltar.

    use std::ffi::{CStr, c_char, c_void};
    use std::path::PathBuf;
    use std::sync::atomic::Ordering;

    use crate::{ACTIVE, DIR, OWN, careful, game, gfx, info, input, loader, log, sys, warning};

    /// Lo que cuenta el lanzador de este mod. Solo se mira dónde está.
    #[repr(C)]
    pub struct Info {
        size: u32,
        texts: [*const c_char; 10],
    }
    /// Cuál de los textos es la carpeta del mod.
    const ROOT: usize = 9;

    impl Info {
        unsafe fn root(&self) -> Option<PathBuf> {
            let enough = self.size as usize >= size_of::<Info>();
            let text = self.texts[ROOT];
            if !enough || text.is_null() {
                return None;
            }
            Some(PathBuf::from(unsafe { CStr::from_ptr(text) }.to_str().ok()?))
        }
    }

    /// Una carpeta que se pueda escribir y que no se borre al actualizar el mod.
    fn folder(root: Option<PathBuf>) -> PathBuf {
        let media = sys::media().map(|m| m.join("lex-client"));
        let files = root.map(|r| r.join("datos"));
        media.into_iter().chain(files).find(|d| std::fs::create_dir_all(d).is_ok()).unwrap_or_else(|| std::env::temp_dir().join("lex-client"))
    }

    fn start(root: Option<PathBuf>) -> bool {
        let dir = DIR.get_or_init(|| folder(root.clone())).clone();
        let own = OWN.get_or_init(|| sys::private().filter(|d| std::fs::create_dir_all(d).is_ok()).unwrap_or_else(|| dir.clone()));
        log::open(&dir);
        std::panic::set_hook(Box::new(|p| warning!("fallo interno: {p}")));
        crate::now();
        ACTIVE.store(true, Ordering::Release);
        info!("LeX Client {} para celular, en {} y {}", env!("CARGO_PKG_VERSION"), dir.display(), own.display());
        // Antes iba todo junto en la que se ve.
        for name in ["loadout.json", "originales.json"].iter().filter(|n| !own.join(n).exists()) {
            _ = std::fs::copy(dir.join(name), own.join(name));
        }
        if !loader::attach() {
            warning!("el lanzador no ofrece lo que LeX necesita");
            return false;
        }
        // Cuanto antes, para que la app de LeX no lo abra dos veces.
        crate::update::away(|| {
            crate::cover::there(sys::tell_app(env!("CARGO_PKG_VERSION")));
            crate::cover::watch();
        });
        crate::update::begin(root.as_deref().unwrap_or(&dir));
        game::start(root.as_deref().unwrap_or(&dir), own);
        if let Err(e) = gfx::install() {
            warning!("sin dibujo: {e}");
        }
        input::install();
        true
    }

    #[unsafe(no_mangle)]
    unsafe extern "C" fn PLMod_Load(vm: *mut c_void, info: *const Info) -> bool {
        sys::java(vm);
        let root = unsafe { info.as_ref().and_then(|i| i.root()) };
        log::guard("arranque", || start(root)).unwrap_or(false)
    }

    #[unsafe(no_mangle)]
    extern "C" fn PLMod_Enable() -> bool {
        ACTIVE.store(true, Ordering::Release);
        true
    }

    #[unsafe(no_mangle)]
    extern "C" fn PLMod_Disable() -> bool {
        log::guard("apagado", || {
            crate::overlay::leave();
            careful::leave();
        });
        ACTIVE.store(false, Ordering::Release);
        true
    }

    #[unsafe(no_mangle)]
    extern "C" fn PLMod_Unload() -> bool {
        // Solo pasa al salir del juego.
        log::guard("salida", sys::back_to_app);
        true
    }
}
