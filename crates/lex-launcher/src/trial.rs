//! Solo en la versión de desarrollo: maneja la ventana con órdenes escritas en
//! un archivo, como si fueran el ratón y el teclado, aunque esté tapada por otra.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{Context, DroppedFile, Event, Key, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Pos2, RawInput, TouchPhase, pos2, vec2};

/// Lo que pasa en un solo dibujado.
enum Step {
    Events(Vec<Event>),
    Wait(Duration),
    Drop(PathBuf),
    Picture(PathBuf),
}

pub struct Trial {
    file: PathBuf,
    steps: VecDeque<Step>,
    until: Option<Instant>,
}

#[derive(Debug)]
struct Fallen(PathBuf);

impl DroppedFile for Fallen {
    fn path(&self) -> &Path {
        &self.0
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|e| e.to_string())
    }
}

impl Trial {
    /// Se pide con `--ensayo <archivo>`.
    pub fn asked() -> Option<Trial> {
        let mut args = std::env::args().skip_while(|a| a != "--ensayo").skip(1);
        args.next().map(|file| Trial { file: file.into(), steps: VecDeque::new(), until: None })
    }

    fn click(&mut self, at: Pos2, button: PointerButton) {
        let press = |pressed| Event::PointerButton { pos: at, button, pressed, modifiers: Modifiers::NONE };
        self.steps.extend([Step::Events(vec![Event::PointerMoved(at)]), Step::Wait(Duration::from_millis(60)), Step::Events(vec![press(true)]), Step::Events(vec![press(false)])]);
    }

    fn read(&mut self, text: &str) {
        for line in text.lines() {
            let (name, rest) = line.trim().split_once(' ').unwrap_or((line.trim(), ""));
            let n: Vec<f32> = rest.split_whitespace().filter_map(|v| v.parse().ok()).collect();
            match (name, n.as_slice()) {
                ("mover", &[x, y]) => self.steps.push_back(Step::Events(vec![Event::PointerMoved(pos2(x, y))])),
                ("clic", &[x, y]) => self.click(pos2(x, y), PointerButton::Primary),
                ("derecho", &[x, y]) => self.click(pos2(x, y), PointerButton::Secondary),
                ("arrastrar", &[x, y, u, v]) => {
                    let (a, b) = (pos2(x, y), pos2(u, v));
                    let press = |pos, pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
                    self.steps.extend([Step::Events(vec![Event::PointerMoved(a)]), Step::Events(vec![press(a, true)])]);
                    self.steps.extend((1..=12).map(|i| Step::Events(vec![Event::PointerMoved(a.lerp(b, i as f32 / 12.0))])));
                    self.steps.push_back(Step::Events(vec![press(b, false)]));
                }
                ("rueda", &[x, y, d]) => {
                    self.steps.push_back(Step::Events(vec![Event::PointerMoved(pos2(x, y))]));
                    self.steps.push_back(Step::Events(vec![Event::MouseWheel { unit: MouseWheelUnit::Line, delta: vec2(0.0, d), phase: TouchPhase::Move, source: MouseWheelSource::Wheel, modifiers: Modifiers::NONE }]));
                }
                ("esperar", &[ms]) => self.steps.push_back(Step::Wait(Duration::from_millis(ms as u64))),
                ("escribir", _) => self.steps.push_back(Step::Events(vec![Event::Text(rest.into())])),
                ("tecla", _) => {
                    if let Some(key) = Key::from_name(rest) {
                        let event = |pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE };
                        self.steps.extend([Step::Events(vec![event(true)]), Step::Events(vec![event(false)])]);
                    }
                }
                ("soltar", _) => self.steps.push_back(Step::Drop(rest.into())),
                ("foto", _) => self.steps.push_back(Step::Picture(rest.into())),
                _ => {}
            }
        }
    }

    /// Mete en este dibujado lo que toque.
    pub fn run(&mut self, ctx: &Context, input: &mut RawInput) {
        ctx.request_repaint_after(Duration::from_millis(if self.steps.is_empty() { 100 } else { 1 }));
        if self.steps.is_empty() {
            if let Ok(text) = std::fs::read_to_string(&self.file) {
                _ = std::fs::remove_file(&self.file);
                self.read(&text);
            }
            return;
        }
        // Mientras dura, el ratón de verdad no cuenta y la ventana se cree delante.
        input.events.retain(|e| !matches!(e, Event::PointerMoved(_) | Event::PointerGone | Event::PointerButton { .. } | Event::MouseWheel { .. }));
        input.focused = true;
        let id = input.viewport_id;
        if let Some(v) = input.viewports.get_mut(&id) {
            v.focused = Some(true);
        }
        match self.steps.front_mut() {
            Some(Step::Wait(time)) => {
                let until = *self.until.get_or_insert_with(|| Instant::now() + *time);
                if Instant::now() < until {
                    return;
                }
                self.until = None;
            }
            Some(Step::Events(events)) => input.events.append(events),
            Some(Step::Drop(file)) => input.dropped_files.push(Arc::new(Fallen(std::mem::take(file)))),
            Some(Step::Picture(file)) => {
                let file = std::mem::take(file);
                ctx.request_screenshot(move |image| {
                    let px = image.pixels().iter().map(|c| c.to_array()).collect();
                    let image = lex_pack::Image { w: image.width(), h: image.height(), px };
                    _ = std::fs::write(file, image.png());
                });
            }
            None => {}
        }
        self.steps.pop_front();
        if self.steps.is_empty() {
            _ = std::fs::write(self.file.with_extension("hecho"), "");
        }
    }
}
