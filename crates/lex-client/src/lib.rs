//! LeX Client: el DLL que vive dentro de Minecraft Bedrock.
#![allow(non_snake_case)]

pub mod log;
pub mod app;
pub mod careful;
pub mod game;
pub mod gfx;
pub mod hook;
pub mod input;
pub mod net;
pub mod overlay;
#[cfg(feature = "dev")]
pub mod dev;
#[cfg(feature = "dev")]
mod perfil;

use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicPtr, AtomicU32, Ordering};
use std::time::Instant;

use windows::Win32::Foundation::{HMODULE, INVALID_HANDLE_VALUE};
use windows::Win32::System::LibraryLoader::{DisableThreadLibraryCalls, GetModuleHandleW};
use windows::Win32::System::Memory::{CreateFileMappingW, FILE_MAP_ALL_ACCESS, MapViewOfFile, PAGE_READWRITE};
use windows::Win32::System::SystemServices::{DLL_PROCESS_ATTACH, DLL_PROCESS_DETACH};
use windows::core::{BOOL, HSTRING};

use crate::log::guard;

/// Carpeta de datos del cliente.
pub fn dir() -> PathBuf {
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("lex-client")
}

/// Segundos desde que se cargó el cliente: el mismo reloj para todo.
pub fn now() -> f64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

static SHARED: AtomicPtr<u32> = AtomicPtr::new(std::ptr::null_mut());
static MINE: AtomicU32 = AtomicU32::new(0);

/// Sigue siendo el cliente en uso. Si se carga uno más nuevo en el mismo juego,
/// este se aparta y deja pasar todo.
pub fn active() -> bool {
    let p = SHARED.load(Ordering::Acquire);
    !p.is_null() && unsafe { AtomicU32::from_ptr(p) }.load(Ordering::Relaxed) == MINE.load(Ordering::Relaxed)
}

fn take_over() -> bool {
    let name = HSTRING::from(format!("Local\\LeXClient-{}", std::process::id()));
    unsafe {
        let Ok(map) = CreateFileMappingW(INVALID_HANDLE_VALUE, None, PAGE_READWRITE, 0, 4096, &name) else { return false };
        let view = MapViewOfFile(map, FILE_MAP_ALL_ACCESS, 0, 0, 4096).Value.cast::<u32>();
        if view.is_null() {
            return false;
        }
        MINE.store(AtomicU32::from_ptr(view).fetch_add(1, Ordering::AcqRel) + 1, Ordering::Release);
        SHARED.store(view, Ordering::Release);
        true
    }
}

fn start() {
    let dir = dir();
    let _ = std::fs::create_dir_all(&dir);
    log::open(&dir);
    std::panic::set_hook(Box::new(|p| warning!("fallo interno: {p}")));
    if !take_over() {
        warning!("no se pudo reservar la memoria compartida");
        return;
    }
    now();
    info!("LeX Client {} (carga {})", env!("CARGO_PKG_VERSION"), MINE.load(Ordering::Relaxed));

    let base = unsafe { GetModuleHandleW(None) }.map_or(0, |m| m.0 as usize);
    let Some(image) = (unsafe { hook::scan::Image::loaded(base) }) else {
        warning!("no se pudo leer el programa del juego");
        return;
    };
    careful::open(dir.join("seguro.json"), format!("{} {:x}", env!("CARGO_PKG_VERSION"), image.stamp));
    let begin = std::time::Instant::now();
    let (offsets, saved) = game::offsets::Offsets::cached(&image, &dir.join("juego.json"), MINE.load(Ordering::Relaxed) == 1);
    info!("funciones del juego: paquetes {}, canal {} ({} en {:?})", offsets.packs.is_some(), offsets.query.is_some(), if saved { "guardadas" } else { "buscadas" }, begin.elapsed());
    let missing = offsets.missing();
    if !missing.is_empty() {
        warning!("no se encontró en el juego lo que necesita: {}", missing.join(", "));
    }
    let _ = game::offsets::LOST.set(missing);
    game::packs::load_needed(&dir);
    game::wardrobe::load(&dir);
    if let Some(p) = &offsets.packs {
        game::packs::install(base, p);
    }
    if let Some(q) = &offsets.query {
        game::molang::install(base, image.size, q);
    }
    if let Some(at) = offsets.bounds {
        game::models::install(base, at);
    }
    if let Some(p) = &offsets.poses {
        game::crowd::prepare(base, p);
    }
    if let Some(at) = offsets.attack {
        game::attack::install(base, at);
    }
    if let Some(at) = offsets.sound {
        game::sounds::install(base, at);
    }
    if let Some(h) = &offsets.hands {
        game::hands::install(base..base + image.size, h);
    }
    if let Some(i) = &offsets.items {
        game::items::install(base, i);
    }
    if let Some(h) = &offsets.held {
        game::held::install(base, h);
    }
    if let Some(o) = &offsets.outline {
        game::outline::install(base, o);
    }
    if !input::cursor::install() {
        warning!("el control del cursor quedó incompleto");
    }
    net::install();
    if let Err(e) = gfx::install() {
        warning!("sin dibujo: {e}");
    }
    input::gameinput::start();
    game::options::start(base..base + image.size);
    game::players::install(offsets.name.unwrap_or(0));
    game::tags::install(offsets.tags.unwrap_or(0));
    game::players::start(&dir, image.stamp);
    #[cfg(feature = "dev")]
    dev::start(&dir);
}

#[unsafe(no_mangle)]
extern "system" fn DllMain(module: HMODULE, reason: u32, _reserved: *mut core::ffi::c_void) -> BOOL {
    if reason == DLL_PROCESS_ATTACH {
        let _ = unsafe { DisableThreadLibraryCalls(module) };
        // Dentro de un programa que no es el juego (pruebas) no se hace nada.
        let game = std::env::current_exe().ok().and_then(|p| p.file_name().map(|n| n.eq_ignore_ascii_case("Minecraft.Windows.exe"))).unwrap_or(false);
        if game {
            std::thread::spawn(|| guard("arranque", start));
        }
    } else if reason == DLL_PROCESS_DETACH {
        careful::leave();
    }
    true.into()
}
