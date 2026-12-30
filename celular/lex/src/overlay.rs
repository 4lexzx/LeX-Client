//! Un fotograma de LeX: mirar los toques, montar el HUD o el menú y dibujar.
#![cfg_attr(not(target_os = "android"), allow(dead_code))]

use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use egui::{ClippedPrimitive, Event, Pos2, RawInput, Rect, TexturesDelta, Vec2};

use crate::app::App;
use crate::input::{self, Input, touch, window};

/// Lo que hay que montar en cada fotograma: es igual dibuje quien dibuje.
pub struct Stage {
    context: egui::Context,
    pub app: App,
    input: Input,
    last: Vec<ClippedPrimitive>,
    built: f64,
    size: [i32; 2],
}

/// Lo que ha salido de preparar un fotograma.
pub struct Step {
    pub textures: TexturesDelta,
    /// Se ha vuelto a montar: si no, se repite el dibujo anterior.
    pub fresh: bool,
    pub scale: f32,
}

/// Medias en microsegundos: el fotograma entero y la parte de LeX.
pub static PACE: [AtomicU32; 2] = [const { AtomicU32::new(0) }; 2];
/// Lo que gastó LeX en el último fotograma, en microsegundos.
pub static LAST: AtomicU32 = AtomicU32::new(0);
/// En qué: mirar qué pasa, montar el HUD o el menú, darles forma y dibujarlos.
static PARTS: [AtomicU32; 4] = [const { AtomicU32::new(0) }; 4];
fn part(which: usize, since: Instant) -> Instant {
    let now = Instant::now();
    PARTS[which].store((now - since).as_micros() as u32, Ordering::Relaxed);
    now
}
fn pace(which: usize, time: Duration) {
    let (old, new) = (PACE[which].load(Ordering::Relaxed), time.as_micros().min(4_000_000) as u32);
    PACE[which].store((old * 15 + new) / 16, Ordering::Relaxed);
}

/// Con el menú cerrado y nada moviéndose, el HUD se vuelve a montar 30 veces por
/// segundo: entre medias se repite el último dibujo, que casi no cuesta.
const HUD_STEP: f64 = 1.0 / 30.0;

/// La pantalla, en puntos. La escala va aquí y no con `set_pixels_per_point`: así el
/// primer fotograma ya sale con su tamaño, y el HUD no busca sitio en uno que no es.
pub fn canvas(size: [i32; 2], scale: f32) -> RawInput {
    let mut raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(size[0] as f32, size[1] as f32) / scale)), ..Default::default() };
    raw.viewports.entry(raw.viewport_id).or_default().native_pixels_per_point = Some(scale);
    raw
}

impl Stage {
    pub fn new(old: Option<App>) -> Stage {
        // Las imágenes son del contexto anterior: el de egui empieza de cero.
        let context = egui::Context::default();
        let mut app = old.unwrap_or_default();
        app.prepare(&context);
        Stage { context, app, input: Input::default(), last: Vec::new(), built: -1.0, size: [0; 2] }
    }

    /// Lo que hay que dibujar ahora.
    pub fn shapes(&self) -> &[ClippedPrimitive] {
        &self.last
    }

    /// Prepara el siguiente dibujo.
    pub fn step(&mut self, size: [i32; 2], now: f64) -> Step {
        for p in &PARTS {
            p.store(0, Ordering::Relaxed);
        }
        let begin = Instant::now();
        self.input.sample(crate::game::playing(now), now);
        self.app.tick(&self.input, size, now);
        let begin = part(0, begin);
        let open = self.app.menu_open();
        window::set_open(open);

        let rebuild = self.app.moving(now) || touch::waiting() || size != self.size || now - self.built >= HUD_STEP;
        let scale = self.app.scale();
        if !rebuild {
            return Step { textures: TexturesDelta::default(), fresh: false, scale };
        }
        self.size = size;
        self.built = now;
        let mut events = window::take_events();
        if !open {
            events.clear();
        }
        if self.app.choosing() {
            events.retain(|e| !matches!(e, Event::Text(_)) && !matches!(e, Event::Key { key, .. } if *key != egui::Key::Escape));
        }
        for e in &mut events {
            if let Event::PointerMoved(at) | Event::PointerButton { pos: at, .. } | Event::Touch { pos: at, .. } = e {
                *at = (at.to_vec2() / scale).to_pos2();
            }
        }
        let raw = RawInput { time: Some(now), predicted_dt: 1.0 / 60.0, max_texture_side: Some(4096), focused: open, events, ..canvas(size, scale) };
        let (app, input) = (&mut self.app, &self.input);
        let mut output = self.context.run_ui(raw, |ui| app.show(ui, input, now));
        let begin = part(1, begin);
        for command in &output.platform_output.commands {
            if let egui::OutputCommand::CopyText(text) = command {
                input::set_clipboard(text);
            }
        }
        let textures = std::mem::take(&mut output.textures_delta);
        self.last = self.context.tessellate(output.shapes, scale);
        part(2, begin);
        Step { textures, fresh: true, scale }
    }
}

static OVERLAY: Mutex<Option<real::Overlay>> = Mutex::new(None);

/// El juego se cierra o el lanzador apaga LeX: todo se deja como estaba.
pub fn leave() {
    if let Some(mut old) = OVERLAY.lock().unwrap_or_else(|e| e.into_inner()).take() {
        old.stage.app.leave();
        window::set_open(false);
        touch::set_zones(Vec::new());
    }
}

#[cfg(target_os = "android")]
pub use real::present;

#[cfg(target_os = "android")]
mod real {
    use std::ffi::c_void;

    use super::*;
    use crate::gfx::painter::Painter;
    use crate::gfx::{self, Frame, gl};
    use crate::{info, warning};

    /// Más de esto en un fotograma ya se nota.
    const SLOW: Duration = Duration::from_millis(12);

    pub struct Overlay {
        place: usize,
        painter: Painter,
        pub stage: Stage,
        previous: Instant,
        /// Dónde va la captura que se está copiando.
        shot: Option<std::path::PathBuf>,
    }

    /// El juego ha terminado una imagen y está a punto de enseñarla.
    pub fn present(display: *mut c_void, surface: *mut c_void) {
        let size = [gl::EGL_WIDTH, gl::EGL_HEIGHT].map(|what| gl::surface(display, surface, what).unwrap_or(0));
        // Lo que no es la pantalla del juego no interesa.
        if !crate::active() || size[0] < 480 || size[1] < 240 {
            return;
        }
        gfx::size::seen(size);
        #[cfg(feature = "dev")]
        if gfx::painter::load::without(16) {
            // El recorrido tiene que seguir.
            if let Some(o) = OVERLAY.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
                o.previous = Instant::now();
                o.stage.app.only_the_tour(crate::now());
            }
            return;
        }
        let place = unsafe { gl::eglGetCurrentContext() } as usize;
        let mut held = OVERLAY.lock().unwrap_or_else(|e| e.into_inner());
        if held.as_ref().is_none_or(|o| o.place != place) {
            match create(place, display, surface, held.take()) {
                Ok(new) => *held = Some(new),
                Err(e) => {
                    static ONCE: std::sync::Once = std::sync::Once::new();
                    ONCE.call_once(|| warning!("no se pudo preparar el dibujo: {e}"));
                }
            }
        }
        if let Some(o) = held.as_mut() {
            let begin = Instant::now();
            pace(0, begin - o.previous);
            o.previous = begin;
            o.frame(size);
            let spent = begin.elapsed();
            pace(1, spent);
            LAST.store(spent.as_micros() as u32, Ordering::Relaxed);
            if spent > SLOW {
                static TOLD: AtomicU32 = AtomicU32::new(0);
                if TOLD.fetch_add(1, Ordering::Relaxed) < 60 {
                    let [look, build, shape, paint] = PARTS.each_ref().map(|p| p.load(Ordering::Relaxed) as f32 / 1000.0);
                    info!("LeX ha tardado {:.1} ms en un fotograma: mirar {look:.1}, montar {build:.1}, dar forma {shape:.1}, dibujar {paint:.1}", spent.as_secs_f32() * 1000.0);
                }
            }
        }
    }

    fn create(place: usize, display: *mut c_void, surface: *mut c_void, old: Option<Overlay>) -> Result<Overlay, String> {
        let version = unsafe { gl::glGetString(gl::VERSION).as_ref() }.map(|v| unsafe { std::ffi::CStr::from_ptr(v) }.to_string_lossy().into_owned()).unwrap_or_default();
        let srgb = gl::surface(display, surface, gl::EGL_GL_COLORSPACE) == Some(gl::EGL_GL_COLORSPACE_SRGB);
        let painter = Painter::new(srgb).map_err(|e| format!("{e} ({version})"))?;
        gfx::live::forget();
        crate::input::window::forget();
        info!("dibujando con {version}{}", if srgb { ", en sRGB" } else { "" });
        Ok(Overlay { place, painter, stage: Stage::new(old.map(|o| o.stage.app)), previous: Instant::now(), shot: None })
    }

    impl Overlay {
        fn frame(&mut self, size: [i32; 2]) {
            let Step { textures, fresh, scale } = self.stage.step(size, crate::now());
            if let Some(path) = self.shot.take() {
                self.collect(path);
            }
            // Sin el HUD de LeX, la captura se hace antes de dibujarlo.
            let shot = if self.shot.is_none() { self.stage.app.take_shot() } else { None };
            if shot.as_ref().is_some_and(|s| s.clean) {
                self.painter.capture(size);
            }
            let begin = Instant::now();
            self.painter.paint(Frame { textures, shapes: fresh.then_some(self.stage.shapes()), scale }, size);
            part(3, begin);
            if let Some(shot) = shot {
                if !shot.clean {
                    self.painter.capture(size);
                }
                self.shot = Some(shot.path);
            }
        }

        /// Si la captura ya está copiada, se guarda sin prisa en otro hilo.
        fn collect(&mut self, path: std::path::PathBuf) {
            let Some(([w, h], raw)) = self.painter.captured() else {
                self.shot = Some(path);
                return;
            };
            std::thread::spawn(move || {
                let ok = !raw.is_empty() && gfx::write_png(&path, &(w as u32, h as u32, gfx::upright(&raw, w as usize)));
                if ok {
                    crate::sys::show_in_gallery(&path);
                }
                gfx::SAVED.store(if ok { 1 } else { 2 }, Ordering::Relaxed);
            });
        }
    }
}

#[cfg(not(target_os = "android"))]
mod real {
    pub struct Overlay {
        pub stage: super::Stage,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_frame_of_every_scale_has_the_right_size() {
        let context = egui::Context::default();
        for (size, scale) in [([2340, 1080], 2.31), ([2340, 1080], 2.31), ([2340, 1080], 3.0), ([1080, 2340], 2.0), ([1600, 720], 1.5)] {
            let mut seen = None;
            let mut out = context.run_ui(canvas(size, scale), |ui| seen = Some((ui.max_rect().size(), ui.ctx().pixels_per_point())));
            out.textures_delta.clear();
            let (area, ppp) = seen.unwrap();
            assert!((area * scale - Vec2::new(size[0] as f32, size[1] as f32)).length() < 0.1 && ppp == scale, "{size:?} a {scale}: {area:?}, {ppp}");
        }
    }
}
