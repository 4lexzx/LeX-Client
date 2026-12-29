//! El launcher de LeX Client.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod data;
mod inject;
mod skins;
#[cfg(debug_assertions)]
mod trial;
mod work;

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use eframe::egui::{IconData, ViewportBuilder};
use eframe::{NativeOptions, Renderer};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, INVALID_HANDLE_VALUE};
use windows::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
use windows::Win32::System::Memory::{CreateFileMappingW, FILE_MAP_ALL_ACCESS, MapViewOfFile, PAGE_READWRITE};
use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MessageBoxW};
use windows::core::{HSTRING, w};

fn order(args: &[String]) -> Option<Result<String, String>> {
    match args {
        [o] if o == "--paquete" => {
            let clock = std::time::Instant::now();
            Some(
                lex_pack::Game::find()
                    .ok_or("no se encuentra Minecraft".to_string())
                    .and_then(|g| lex_pack::install::run(&g, &data::wearing(), &data::start(&g)))
                    .map(|r| format!("{} archivos, {} cambiados, sobre {:?}, en {:.1} s", r.files, r.changed, r.based_on, clock.elapsed().as_secs_f32())),
            )
        }
        [o, dll] if o == "--cargar" => {
            let dll = std::path::absolute(Path::new(dll)).unwrap_or_default();
            Some(inject::wait_and_load(&dll, Duration::from_secs(120)).map(|pid| format!("cargado en el proceso {pid}")).map_err(|e| format!("no se pudo cargar: {e:?}")))
        }
        // Lo mismo que elegir una en «Skins»: un archivo nuevo o el nombre de una guardada.
        #[cfg(debug_assertions)]
        [o, which] if o == "--piel" => {
            let mut locker = skins::Locker::new(lex_pack::Game::find());
            locker.look(false);
            let saved = locker.view.all.iter().position(|s| s.name == *which);
            let i = saved.map_or_else(|| locker.add(Path::new(which)), Ok);
            Some(i.and_then(|i| {
                locker.put_on(i, false)?;
                locker.look(false);
                Ok(format!("puesta «{}»; la que lleva el juego ahora: {:?}", locker.view.all[i].name, locker.view.on.map(|i| locker.view.all[i].name.clone())))
            }))
        }
        _ => None,
    }
}

/// Si ya hay un launcher abierto, se enseña ese. Si no, dónde apuntar la
/// ventana de este para el siguiente que se abra.
fn only_one() -> Option<&'static AtomicU64> {
    unsafe {
        // Dura lo que dure el programa: no se cierra nunca.
        let map: HANDLE = CreateFileMappingW(INVALID_HANDLE_VALUE, None, PAGE_READWRITE, 0, 8, w!("Local\\LeXLauncher")).ok()?;
        let before = GetLastError() == ERROR_ALREADY_EXISTS;
        let view = MapViewOfFile(map, FILE_MAP_ALL_ACCESS, 0, 0, 8).Value.cast::<u64>();
        if view.is_null() {
            return None;
        }
        let window = AtomicU64::from_ptr(view);
        if before {
            // Puede que el otro aún se esté abriendo.
            for _ in 0..40 {
                match window.load(Ordering::Acquire) {
                    0 => std::thread::sleep(Duration::from_millis(50)),
                    w => {
                        inject::show(HWND(w as usize as *mut _));
                        break;
                    }
                }
            }
            std::process::exit(0);
        }
        Some(window)
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(done) = order(&args) {
        // Con ventana propia no hay consola: se usa la de quien lo llamó.
        _ = unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
        match done {
            Ok(what) => println!("{what}"),
            Err(why) => {
                eprintln!("{why}");
                std::process::exit(1);
            }
        }
        return;
    }
    let slot = only_one();
    // Se puede abrir sin quitarle el sitio a lo que se esté usando.
    let quiet = args.iter().any(|a| a == "--detras");
    // Un acceso directo con esto entra al juego sin pasar por el botón.
    let play = args.iter().any(|a| a == "--jugar");
    let icon = lex_pack::Image::decode(include_bytes!("../assets/logo-mark.png")).map(|i| IconData { width: i.w as u32, height: i.h as u32, rgba: i.px.as_flattened().to_vec() });
    let mut viewport = ViewportBuilder::default().with_title(app::TITLE).with_app_id("lex.client").with_decorations(false).with_inner_size(app::SIZE).with_min_inner_size(app::LEAST).with_active(!quiet);
    if let Some(icon) = icon {
        viewport = viewport.with_icon(icon);
    }
    let options = NativeOptions { viewport, centered: true, renderer: Renderer::Glow, ..Default::default() };
    let done = eframe::run_native(
        app::TITLE,
        options,
        Box::new(move |cc| {
            let window = match cc.window_handle().map(|h| h.as_raw()) {
                Ok(RawWindowHandle::Win32(h)) => h.hwnd.get(),
                _ => 0,
            };
            if let Some(slot) = slot {
                slot.store(window as usize as u64, Ordering::Release);
            }
            Ok(Box::new(app::App::new(&cc.egui_ctx, window, play)))
        }),
    );
    if let Err(e) = done {
        let text = HSTRING::from(format!("No se pudo abrir la ventana de LeX Client.\n\n{e}\n\nActualiza los controladores de tu tarjeta gráfica y vuelve a intentarlo."));
        unsafe { MessageBoxW(None, &text, w!("LeX Client"), MB_ICONERROR) };
    }
}
