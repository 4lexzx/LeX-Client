//! Un recorrido por LeX para probarlo en un celular de verdad sin tocarlo: hace las órdenes de
//! `recorrido.txt`, apunta en `recorrido-hecho.txt` lo que ha pasado con cada una y al acabar
//! lo deja todo como estaba. Solo con la opción `dev`.
//!
//! Cada línea es `<segundos> <orden>; <orden>…`.

use std::fmt::Write;
use std::sync::Mutex;
use std::time::Duration;

use egui::{Align2, Color32, FontId};
use lex_core::Value;
use lex_cosmetics::catalog;

use super::*;

/// Lo que se ha pedido y todavía no ha empezado.
static ASKED: Mutex<Option<String>> = Mutex::new(None);

#[derive(Default)]
pub struct Tour {
    steps: Vec<(f64, String)>,
    at: usize,
    begin: f64,
    since: f64,
    pace: Pace,
    /// Los módulos que ha cambiado este paso, para mirar qué han hecho en el juego.
    touched: Vec<&'static str>,
    wrong: Vec<String>,
    before: Option<Box<Before>>,
    out: String,
    /// Con qué parte de los puntos del cristal tiene que dibujar el juego.
    pub part: f32,
    /// Las opciones del juego que se han cambiado, y cómo estaban. Ojo con las unidades: aquí
    /// `gfx_viewdistance` va en chunks, y en `options.txt`, en bloques.
    options: Vec<(String, f32)>,
}

struct Before {
    config: Config,
    worn: [Option<usize>; Slot::ALL.len()],
    view: Option<f32>,
}

/// Cómo ha ido el juego durante un paso.
#[derive(Default)]
struct Pace {
    frames: u32,
    time: f64,
    worst: (f32, f64),
    slow: [u32; 2],
    lex: f64,
    lex_worst: f32,
}

/// `todos <ranura>; <más órdenes>` es un paso con cada cosmético de la ranura.
fn each(seconds: f64, orders: &str) -> Vec<(f64, String)> {
    let slot = orders.strip_prefix("todos ").map(|rest| rest.split_once(';').unwrap_or((rest, "")));
    match slot.and_then(|(key, more)| Some((Slot::ALL.into_iter().find(|s| s.key() == key.trim())?, more))) {
        Some((slot, more)) => catalog::of(slot).iter().map(|i| (seconds, format!("pon {} {}; {more}", slot.key(), i.id))).collect(),
        None => vec![(seconds, orders.to_string())],
    }
}

pub fn listen() {
    std::thread::spawn(|| {
        let file = crate::dir().join("recorrido.txt");
        while crate::active() {
            std::thread::sleep(Duration::from_millis(250));
            if let Ok(text) = std::fs::read_to_string(&file) {
                _ = std::fs::remove_file(&file);
                *ASKED.lock().unwrap_or_else(|e| e.into_inner()) = Some(text);
            }
        }
    });
}

impl Tour {
    pub fn running(&self) -> bool {
        self.before.is_some()
    }

    /// Qué paso es, arriba a la izquierda: escrito, y con cuadros para que se pueda leer de un
    /// vídeo sin mirarlo.
    pub fn draw(&self, p: &egui::Painter, scale: f32) {
        let Some((_, text)) = self.steps.get(self.at).filter(|_| self.running()) else { return };
        let n = self.at + 1;
        for bit in 0..12 {
            let on = bit == 0 || n >> (bit - 1) & 1 == 1;
            let at = pos2((4.0 + bit as f32 * 16.0) / scale, 0.0);
            p.rect_filled(Rect::from_min_size(at, vec2(16.0, 16.0) / scale), 0.0, if on { Color32::WHITE } else { Color32::BLACK });
        }
        let r = Rect::from_min_size(pos2(204.0 / scale, 0.0), vec2(640.0, 26.0) / scale);
        p.rect_filled(r, 0.0, Color32::from_black_alpha(190));
        p.with_clip_rect(r).text(r.left_center() + vec2(4.0, 0.0), Align2::LEFT_CENTER, text, FontId::proportional(20.0 / scale), Color32::WHITE);
    }
}

impl App {
    /// Mientras LeX no hace nada en los fotogramas.
    pub fn only_the_tour(&mut self, now: f64) {
        let dt = (now - self.last) as f32;
        self.last = now;
        self.follow(now, dt, 0.0);
    }

    pub(super) fn follow(&mut self, now: f64, dt: f32, lex: f32) {
        if let Some(text) = ASKED.lock().unwrap_or_else(|e| e.into_inner()).take().filter(|_| !self.tour.running()) {
            let steps = text.lines().filter_map(|l| l.trim().split_once(' ')).filter_map(|(s, o)| Some(each(s.parse().ok()?, o))).flatten().collect::<Vec<_>>();
            info!("recorrido de {} pasos", steps.len());
            let before = Before { config: std::mem::replace(&mut self.config, phone::load(&self.path)), worn: Slot::ALL.map(wardrobe::worn), view: options::get(tweaks::VIEW) };
            self.tour = Tour { steps, part: 0.0, begin: now, since: now, before: Some(Box::new(before)), ..Tour::default() };
            self.orders(now);
            return;
        }
        if !self.tour.running() {
            return;
        }
        let t = &mut self.tour;
        let p = &mut t.pace;
        (p.frames, p.time, p.lex) = (p.frames + 1, p.time + f64::from(dt), p.lex + f64::from(lex));
        p.lex_worst = p.lex_worst.max(lex);
        if dt > p.worst.0 {
            p.worst = (dt, now - t.since);
        }
        for (n, most) in p.slow.iter_mut().zip([0.034, 0.05]) {
            *n += u32::from(dt > most);
        }
        if now - t.since < t.steps.get(t.at).map_or(0.0, |s| s.0) {
            return;
        }
        self.tell(now);
        self.tour.at += 1;
        if self.tour.at < self.tour.steps.len() {
            self.tour.since = now;
            self.orders(now);
            return;
        }
        // Todo como estaba.
        self.tour.part = 0.0;
        #[cfg(target_os = "android")]
        {
            gfx::painter::load::TURNS.store(0, Ordering::Relaxed);
            gfx::painter::load::WITHOUT.store(0, Ordering::Relaxed);
            gfx::painter::load::clock::ON.store(false, Ordering::Relaxed);
        }
        if let Some(old) = self.tour.before.take() {
            self.config = old.config;
            self.dirty = None;
            for (slot, on) in Slot::ALL.into_iter().zip(old.worn) {
                wardrobe::try_on(slot, on);
            }
            if let Some(v) = old.view {
                options::set(tweaks::VIEW, v);
            }
            for (tag, was) in std::mem::take(&mut self.tour.options) {
                options::change(&tag, was);
            }
            self.turn(View::Closed, now);
            self.applied();
        }
        let out = std::mem::take(&mut self.tour.out);
        std::thread::spawn(move || {
            _ = std::fs::write(crate::dir().join("recorrido-hecho.txt"), out);
            info!("recorrido hecho");
        });
    }

    /// Lo que ha pasado en este paso.
    fn tell(&mut self, now: f64) {
        let t = &mut self.tour;
        let mut notes = std::mem::take(&mut t.wrong);
        for id in std::mem::take(&mut t.touched) {
            let m = self.config.module(id);
            for (tag, wanted) in m.wants() {
                let real: Vec<String> = options::each(tag).iter().map(|t| options::get(t).map_or("no está".into(), |v| v.to_string())).collect();
                notes.push(format!("{tag}={} ({}{wanted})", real.join("/"), if m.enabled { "pide " } else { "apagado, pedía " }));
            }
        }
        let off = careful::off();
        if !off.is_empty() {
            notes.push(format!("apagado por seguridad: {}", off.join(", ")));
        }
        #[cfg(target_os = "android")]
        if gfx::painter::load::clock::ON.load(Ordering::Relaxed) {
            let [game, lex] = gfx::painter::load::clock::take();
            notes.push(format!("tarjeta: juego {game:.2} ms, LeX y carga {lex:.2} ms"));
        }
        let (p, step) = (std::mem::take(&mut t.pace), &t.steps[t.at]);
        let n = f64::from(p.frames.max(1));
        _ = writeln!(
            t.out,
            "{}\t{:.2}\t{:.2}\t{:.1}\t{:.0}\t{:.0}\t{}\t{}\t{:.2}\t{:.1}\t{}\t{}",
            t.at + 1,
            t.since - t.begin,
            now - t.since,
            n / p.time.max(0.001),
            p.worst.0 * 1000.0,
            p.worst.1 * 1000.0,
            p.slow[0],
            p.slow[1],
            p.lex / n * 1000.0,
            p.lex_worst * 1000.0,
            step.1,
            notes.join(", ")
        );
    }

    fn orders(&mut self, now: f64) {
        let Some((_, all)) = self.tour.steps.get(self.tour.at).cloned() else { return };
        for one in all.split(';').map(str::trim).filter(|o| !o.is_empty()) {
            if self.order(one, now).is_none() {
                self.tour.wrong.push(format!("no se entiende «{one}»"));
            }
        }
    }

    fn order(&mut self, line: &str, now: f64) -> Option<()> {
        let (name, rest) = line.split_once(' ').unwrap_or((line, ""));
        let numbers: Vec<f32> = rest.split_whitespace().filter_map(|w| w.parse().ok()).collect();
        let place = || Some([*numbers.first()?, *numbers.get(1)?, *numbers.get(2)?]);
        match name {
            "nada" => {}
            "pon" => {
                let (slot, id) = rest.split_once(' ')?;
                let slot = Slot::ALL.into_iter().find(|s| s.key() == slot)?;
                wardrobe::try_on(slot, if id == "-" { None } else { Some(catalog::find(slot, id)?) });
            }
            // `id|si`, `id|no` o `id|Ajuste=valor`.
            "modulo" => {
                let (id, how) = rest.split_once('|')?;
                let m = self.config.modules.iter_mut().find(|m| m.id == id)?;
                match how.split_once('=') {
                    None => m.enabled = how == "si",
                    Some((name, v)) => {
                        let s = m.setting_mut(name)?;
                        let number = || v.parse::<f32>().ok();
                        s.value = match s.value {
                            Value::Bool(_) => Value::Bool(v == "si"),
                            Value::Float(_) => Value::Float(number()?),
                            Value::Int(_) => Value::Int(number()? as i32),
                            Value::Choice(_) => Value::Choice(number()? as usize),
                            Value::Color(_) => Value::Color(Color::from_argb(u32::from_str_radix(v, 16).ok()?)),
                            Value::Key(_) => Value::Key(Key::new(number()? as u16)),
                        };
                    }
                }
                self.tour.touched.push(m.id);
                self.lately = ("cambiar un módulo", now);
                self.applied();
            }
            "vista" => _ = options::set(tweaks::VIEW, *numbers.first()?),
            "opcion" => {
                let tag = rest.split_whitespace().next()?;
                let was = options::get(tag)?;
                if !self.tour.options.iter().any(|o| o.0 == tag) {
                    self.tour.options.push((tag.into(), was));
                }
                options::change(tag, *numbers.first()?);
            }
            // Con cuántos puntos dibuja el juego, por ciento. 0: lo que digan los módulos.
            "puntos" => self.tour.part = numbers.first()? / 100.0,
            // Cuánto tarda la tarjeta gráfica en cada imagen.
            #[cfg(target_os = "android")]
            "reloj" => gfx::painter::load::clock::ON.store(rest == "si", Ordering::Relaxed),
            // Lo que LeX deja de hacer al dibujar.
            #[cfg(target_os = "android")]
            "quita" => gfx::painter::load::WITHOUT.store(*numbers.first()? as u32, Ordering::Relaxed),
            // Trabajo de más para la tarjeta gráfica.
            #[cfg(target_os = "android")]
            "carga" => gfx::painter::load::TURNS.store(*numbers.first()? as u32, Ordering::Relaxed),
            "menu" => self.turn(if rest == "si" { View::Menu } else { View::Closed }, now),
            "editor" => {
                self.editor = Editor::with(None, &self.config.modules);
                self.turn(View::Editor, now);
            }
            "golpe" => {
                let at = place()?;
                world::with(|w| {
                    w.pretend_hit(at);
                    let c = &mut w.combat;
                    (c.combo, c.hit_at, c.strike_at, c.reach) = (c.combo + 1, now, now, Some((3.0, now)));
                    c.fight = Some((c.fight.map_or(now, |f| f.0), now));
                    w.events.push(Event::Strike);
                });
            }
            "baja" => {
                let at = place()?;
                world::with(|w| {
                    w.pretend_kill(now, at);
                    w.combat.kills += 1;
                });
            }
            "muerte" => world::with(|w| w.combat.fell += 1),
            _ => return None,
        }
        Some(())
    }
}
