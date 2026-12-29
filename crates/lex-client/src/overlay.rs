//! Un fotograma de LeX: mirar el teclado, montar el HUD o el menú y dibujar.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, Instant};

use egui::{ClippedPrimitive, Event, Pos2, RawInput, Rect, TexturesDelta, Vec2};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Direct3D11::ID3D11Device;
use windows::Win32::Graphics::Direct3D12::{ID3D12CommandQueue, ID3D12Device};
use windows::Win32::Graphics::Dxgi::IDXGISwapChain;
use windows::Win32::UI::WindowsAndMessaging::{GetClientRect, IsWindowVisible};
use windows::core::{Interface, Result};

use crate::app::App;
use crate::gfx::{self, Frame, dx11::Dx11, dx12::Dx12};
use crate::input::{self, Input};
use crate::{info, warning};

pub enum Painter {
    D11(Box<Dx11>),
    D12(Box<Dx12>),
}

impl Painter {
    /// Lo que hay ahora mismo en la imagen del juego.
    pub fn capture(&mut self, chain: &IDXGISwapChain) -> Result<gfx::Picture> {
        match self {
            Painter::D11(p) => p.capture(chain),
            Painter::D12(p) => p.capture(chain),
        }
    }
}

struct Overlay {
    chain: usize,
    window: HWND,
    painter: Painter,
    context: egui::Context,
    app: App,
    input: Input,
    previous: Instant,
    last: Vec<ClippedPrimitive>,
    built: f64,
    size: [i32; 2],
    failures: u32,
}
// Solo se toca con el candado puesto.
unsafe impl Send for Overlay {}

static OVERLAY: Mutex<Option<Overlay>> = Mutex::new(None);
static REFUSED: AtomicBool = AtomicBool::new(false);

/// Medias en microsegundos: fotograma entero, parte de LeX, y de ella esperar a
/// la tarjeta gráfica.
pub static PACE: [AtomicU32; 3] = [const { AtomicU32::new(0) }; 3];
/// Lo que gastó LeX en el último fotograma, en microsegundos.
pub static LAST: AtomicU32 = AtomicU32::new(0);
pub fn pace(which: usize, time: Duration) {
    let (old, new) = (PACE[which].load(Ordering::Relaxed), time.as_micros().min(4_000_000) as u32);
    PACE[which].store((old * 15 + new) / 16, Ordering::Relaxed);
}

/// Con el menú cerrado, el HUD se vuelve a montar como mucho 120 veces por
/// segundo; entre medias se repite el último dibujo, que casi no cuesta.
const HUD_STEP: f64 = 1.0 / 120.0;

pub fn present(chain: &IDXGISwapChain) {
    // Con el juego en segundo plano se espera sin tener nada cogido.
    if let Some(rest) = draw(chain) {
        std::thread::sleep(rest);
    }
}

/// Un fotograma. Devuelve cuánto hay que esperar después.
fn draw(chain: &IDXGISwapChain) -> Option<Duration> {
    let mut held = OVERLAY.lock().unwrap_or_else(|e| e.into_inner());
    if !crate::active() {
        // Hay un cliente más nuevo: este suelta todo y no vuelve a dibujar.
        if let Some(mut old) = held.take() {
            old.app.leave();
            input::cursor::set_menu(old.window, false);
        }
        return None;
    }
    if held.as_ref().is_none_or(|o| o.chain != chain.as_raw() as usize) {
        if REFUSED.load(Ordering::Relaxed) && held.is_some() {
            return None;
        }
        match create(chain, held.take()) {
            Ok(new) => *held = new,
            Err(e) => {
                if !REFUSED.swap(true, Ordering::Relaxed) {
                    warning!("no se pudo preparar el dibujo: {e}");
                }
            }
        }
    }
    let o = held.as_mut()?;
    #[cfg(feature = "dev")]
    crate::dev::RENDER_THREAD.store(unsafe { windows::Win32::System::Threading::GetCurrentThreadId() }, Ordering::Relaxed);
    let begin = Instant::now();
    gfx::live::tick();
    pace(0, begin - o.previous);
    o.previous = begin;
    let result = o.frame(chain);
    let spent = begin.elapsed();
    pace(1, spent);
    LAST.store(spent.as_micros() as u32, Ordering::Relaxed);
    if let Err(e) = result {
        o.failures += 1;
        if o.failures < 5 {
            warning!("dibujo: {e}");
        }
    }
    let step = o.app.rest(o.input.focused)?;
    Some(Duration::from_secs_f64(step).saturating_sub(begin.elapsed()))
}

/// El juego va a cambiar el tamaño de la imagen.
pub fn before_resize(chain: usize) {
    if let Some(o) = OVERLAY.lock().unwrap_or_else(|e| e.into_inner()).as_mut()
        && o.chain == chain
        && let Painter::D12(p) = &mut o.painter
    {
        p.idle();
    }
}

fn create(chain: &IDXGISwapChain, old: Option<Overlay>) -> Result<Option<Overlay>> {
    unsafe {
        let window = chain.GetDesc()?.OutputWindow;
        if window.is_invalid() || !IsWindowVisible(window).as_bool() {
            return Ok(old);
        }
        let painter = if let Ok(device) = chain.GetDevice::<ID3D12Device>() {
            // La cola buena la da la propia cadena; si no, la que usa el juego.
            let Some(queue) = chain.GetDevice::<ID3D12CommandQueue>().ok().or_else(gfx::game_queue) else { return Ok(old) };
            Painter::D12(Box::new(Dx12::new(chain, &device, queue)?))
        } else {
            Painter::D11(Box::new(Dx11::new(&chain.GetDevice::<ID3D11Device>()?)?))
        };
        input::window::attach(window);
        info!("dibujando con Direct3D {}", if matches!(painter, Painter::D12(_)) { 12 } else { 11 });
        // Las texturas son del dispositivo anterior: el contexto empieza de cero.
        let context = egui::Context::default();
        let mut app = match old {
            Some(o) => o.app,
            None => App::new(),
        };
        app.prepare(&context);
        Ok(Some(Overlay {
            chain: chain.as_raw() as usize,
            window,
            painter,
            context,
            app,
            input: Input::default(),
            previous: Instant::now(),
            last: Vec::new(),
            built: -1.0,
            size: [0; 2],
            failures: 0,
        }))
    }
}

impl Overlay {
    fn frame(&mut self, chain: &IDXGISwapChain) -> Result<()> {
        let now = crate::now();
        let mut rect = RECT::default();
        unsafe { GetClientRect(self.window, &mut rect)? };
        let size = [rect.right, rect.bottom];
        if size[0] <= 0 || size[1] <= 0 {
            return Ok(());
        }
        self.input.sample(self.window, now, self.app.keys());
        self.app.tick(&self.input, size, now);
        let open = self.app.menu_open();
        if open != input::cursor::menu_open() {
            input::cursor::set_menu(self.window, open);
        }

        let rebuild = self.app.moving(now) || size != self.size || now - self.built >= HUD_STEP;
        let scale = self.app.scale();
        let mut textures = TexturesDelta::default();
        if rebuild {
            self.size = size;
            self.built = now;
            let mut events = input::window::take_events();
            if !open {
                events.clear();
            }
            for e in &mut events {
                match e {
                    Event::PointerMoved(at) | Event::PointerButton { pos: at, .. } => *at = (at.to_vec2() / scale).to_pos2(),
                    _ => {}
                }
            }
            self.context.set_pixels_per_point(scale);
            let raw = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(size[0] as f32, size[1] as f32) / scale)),
                time: Some(now),
                predicted_dt: 1.0 / 120.0,
                max_texture_side: Some(8192),
                focused: open,
                events,
                ..Default::default()
            };
            let (app, input) = (&mut self.app, &self.input);
            let mut output = self.context.run_ui(raw, |ui| app.show(ui, input, now));
            textures = std::mem::take(&mut output.textures_delta);
            for command in &output.platform_output.commands {
                if let egui::OutputCommand::CopyText(text) = command {
                    input::set_clipboard(text);
                }
            }
            self.last = self.context.tessellate(output.shapes, scale);
        }
        let shapes = rebuild.then_some(self.last.as_slice());
        let frame = Frame { textures, shapes, scale };
        // Sin el HUD de LeX, la captura se hace antes de dibujarlo.
        let shot = self.app.take_shot();
        let mut picture = shot.as_ref().filter(|s| s.clean).map(|_| self.painter.capture(chain));
        match &mut self.painter {
            Painter::D11(p) => p.paint(chain, frame)?,
            Painter::D12(p) => p.paint(chain, frame)?,
        }
        if let Some(shot) = shot {
            match picture.take().unwrap_or_else(|| self.painter.capture(chain)) {
                Ok(picture) => _ = std::thread::spawn(move || gfx::SAVED.store(if gfx::write_png(&shot.path, &picture) { 1 } else { 2 }, Ordering::Relaxed)),
                Err(e) => {
                    warning!("captura: {e}");
                    gfx::SAVED.store(2, Ordering::Relaxed);
                }
            }
        }
        #[cfg(feature = "dev")]
        crate::dev::after_paint(chain, &mut self.painter);
        Ok(())
    }
}
