//! Lo que un dedo hace de otra forma que un ratón: mantenerse quieto, y mover una
//! barra que está dentro de una lista que también se mueve.

use egui::scroll_area::{DragScroll, ScrollSource};
use egui::{Color32, Id, Pos2, Rect, Response, Sense, Ui, pos2, vec2};
use lex_ui::kit::{self, FIELD, Kit, hex};

use crate::input;

/// Hasta aquí se puede mover un dedo sin querer, en puntos.
const SLOP: f32 = 9.0;
/// Mantenerlo quieto este tiempo es como el clic derecho.
const LONG: f64 = 0.42;

/// Prepara egui para los dedos: son más gordos y menos quietos que un ratón.
pub fn tune(context: &egui::Context) {
    context.options_mut(|o| {
        o.input_options.max_click_dist = SLOP;
        // Un toque largo no se convierte en otra cosa: de eso se encarga `Hold`.
        o.input_options.max_click_duration = f64::INFINITY;
        o.input_options.max_double_click_delay = 0.35;
    });
    context.all_styles_mut(|s| s.interaction.interact_radius = 9.0);
}

/// Cómo se mueve una lista: arrastrándola con el dedo o, con un ratón, con su rueda y su barra.
/// Si también la moviera el ratón, pulsar algo llegando deprisa la lanzaría.
pub fn moves(still: bool) -> ScrollSource {
    match still {
        true => ScrollSource::NONE,
        false if input::mode() == input::MOUSE => ScrollSource { drag: DragScroll::Never, ..ScrollSource::ALL },
        false => ScrollSource::ALL,
    }
}

/// Lo que ha hecho un dedo en un sitio. El clic derecho es como mantenerlo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Touched {
    Tap,
    Long,
}

/// Distingue un toque de mantener el dedo.
#[derive(Default)]
pub struct Hold {
    on: Option<(Id, f64)>,
    /// Ya se ha avisado: al levantarlo no pasa nada más.
    done: bool,
}

impl Hold {
    pub fn read(&mut self, ui: &Ui, response: &Response) -> Option<Touched> {
        let (now, dragging) = ui.input(|i| (i.time, i.pointer.is_decidedly_dragging()));
        if response.is_pointer_button_down_on() {
            if self.on.is_none_or(|(id, _)| id != response.id) {
                (self.on, self.done) = (Some((response.id, now)), false);
            }
            if !self.done && !dragging && self.on.is_some_and(|(_, since)| now - since >= LONG) {
                self.done = true;
                return Some(Touched::Long);
            }
        } else if self.on.is_some_and(|(id, _)| id == response.id) {
            self.on = None;
            if std::mem::take(&mut self.done) {
                return None;
            }
        }
        if response.secondary_clicked() {
            return Some(Touched::Long);
        }
        response.clicked().then_some(Touched::Tap)
    }

    /// Cuánto lleva mantenido, de 0 a 1: para que se note que va a pasar algo.
    pub fn charge(&self, id: Id, now: f64) -> f32 {
        match self.on {
            Some((on, since)) if on == id && !self.done => ((now - since - 0.12) / (LONG - 0.12)).clamp(0.0, 1.0) as f32,
            _ => 0.0,
        }
    }
}

/// Las barras de una página. Solo se mueven si el dedo va de lado: hacia arriba o
/// abajo lo que se mueve es la lista.
#[derive(Default)]
pub struct Slides {
    held: Option<Held>,
}

struct Held {
    id: Id,
    from: Pos2,
    value: f32,
    /// Hacia dónde ha ido, cuando ya se sabe: de lado o no.
    sideways: Option<bool>,
}

impl Slides {
    /// Se está moviendo una: la lista tiene que quedarse quieta.
    pub fn busy(&self) -> bool {
        self.held.as_ref().is_some_and(|h| h.sideways == Some(true))
    }

    /// Una barra que ocupa `r`. Devuelve si ha cambiado.
    #[allow(clippy::too_many_arguments)]
    pub fn show(&mut self, ui: &mut Ui, kit: &Kit, r: Rect, id: impl egui::AsIdSalt, value: &mut f32, min: f32, max: f32, step: f32) -> bool {
        const KNOB: f32 = 10.0;
        let id = ui.scope_id().with(id);
        let response = ui.interact(r.expand2(vec2(0.0, 4.0)), id, Sense::click());
        let snap = |v: f32| ((v / step).round() * step).clamp(min, max);
        let (from, span) = (r.left() + KNOB, r.width() - KNOB * 2.0);
        let old = *value;
        let down = response.is_pointer_button_down_on();
        let (at, any) = ui.input(|i| (i.pointer.interact_pos(), i.pointer.any_down()));
        if down
            && let Some(at) = at
            && self.held.as_ref().is_none_or(|h| h.id != id)
        {
            self.held = Some(Held { id, from: at, value: *value, sideways: None });
        }
        if let Some(h) = self.held.as_mut().filter(|h| h.id == id) {
            if any && let Some(at) = at {
                let by = at - h.from;
                if h.sideways.is_none() && by.length() > 5.0 {
                    h.sideways = Some(by.x.abs() > by.y.abs());
                }
                if h.sideways == Some(true) {
                    // Va con el dedo desde donde estaba, sin saltar a él.
                    *value = snap(h.value + (max - min) * by.x / span);
                }
            } else {
                self.held = None;
            }
        }
        if response.clicked()
            && let Some(at) = response.interact_pointer_pos()
        {
            *value = snap(min + (max - min) * ((at.x - from) / span).clamp(0.0, 1.0));
        }
        let moving = self.held.as_ref().is_some_and(|h| h.id == id && h.sideways == Some(true));
        let hot = kit.ease(ui, id.with("cogida"), moving, 0.12);
        let t = ((*value - min) / (max - min)).clamp(0.0, 1.0);
        let t = ui.ctx().animate_value_with_time(id.with("lugar"), t, if moving { 0.0 } else { kit.time(0.10) });
        let (y, x) = (r.center().y, from + span * t);
        let light = hex(0xDCE4F0);
        let p = ui.painter();
        let line = |a: f32, b: f32| Rect::from_min_max(pos2(a, y - 2.5), pos2(b, y + 2.5));
        p.rect_filled(line(r.left(), r.right()), 2.5, FIELD);
        p.rect_filled(line(r.left(), x), 2.5, light);
        if hot > 0.0 {
            p.circle_filled(pos2(x, y), KNOB + 8.0 * hot, kit::tint(light, 0.18 * hot));
        }
        p.circle_filled(pos2(x, y + 1.0), KNOB + 0.5, Color32::from_black_alpha(70));
        p.circle_filled(pos2(x, y), KNOB, Color32::WHITE);
        *value != old
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers, PointerButton, RawInput, ScrollArea};

    struct Bed {
        context: egui::Context,
        slides: Slides,
        hold: Hold,
        value: f32,
        offset: f32,
        seen: Vec<Touched>,
        time: f64,
    }

    impl Bed {
        fn new() -> Bed {
            let context = egui::Context::default();
            tune(&context);
            let mut b = Bed { context, slides: Slides::default(), hold: Hold::default(), value: 0.5, offset: 0.0, seen: Vec::new(), time: 0.0 };
            b.frame(Vec::new());
            b.frame(Vec::new());
            b
        }

        /// Una lista larga con una barra arriba y una tarjeta debajo.
        fn frame(&mut self, events: Vec<Event>) {
            self.time += 1.0 / 60.0;
            let kit = Kit::new(&self.context);
            let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(300.0, 200.0))), time: Some(self.time), events, ..Default::default() };
            let (slides, hold, value, seen) = (&mut self.slides, &mut self.hold, &mut self.value, &mut self.seen);
            let mut offset = 0.0;
            let mut drawn = self.context.run_ui(raw, |ui| {
                let how = if slides.busy() { ScrollSource::NONE } else { ScrollSource::ALL };
                let out = ScrollArea::vertical().scroll_source(how).show(ui, |ui| {
                    let (_, space) = ui.allocate_space(vec2(280.0, 900.0));
                    slides.show(ui, &kit, Rect::from_min_size(space.min, vec2(220.0, 30.0)), "barra", value, 0.0, 1.0, 0.01);
                    let card = ui.interact(Rect::from_min_size(space.min + vec2(0.0, 60.0), vec2(120.0, 80.0)), Id::unique("tarjeta"), Sense::click());
                    seen.extend(hold.read(ui, &card));
                });
                offset = out.state.clamped_offset().y;
            });
            drawn.textures_delta.clear();
            self.offset = offset;
        }

        fn finger(&mut self, path: &[(f32, f32)], still: usize) {
            self.press(PointerButton::Primary, path, still);
        }

        fn press(&mut self, with: PointerButton, path: &[(f32, f32)], still: usize) {
            let button = |at: (f32, f32), pressed| Event::PointerButton { pos: at.into(), button: with, pressed, modifiers: Modifiers::NONE };
            self.frame(vec![Event::PointerMoved(path[0].into()), button(path[0], true)]);
            for at in &path[1..] {
                self.frame(vec![Event::PointerMoved((*at).into())]);
            }
            for _ in 0..still {
                self.frame(Vec::new());
            }
            self.frame(vec![button(path[path.len() - 1], false)]);
            self.frame(vec![Event::PointerGone]);
        }
    }

    fn line(from: (f32, f32), to: (f32, f32)) -> Vec<(f32, f32)> {
        (0..=12).map(|i| i as f32 / 12.0).map(|t| (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t)).collect()
    }

    #[test]
    fn a_bar_moves_sideways_and_the_list_up_and_down() {
        let mut b = Bed::new();
        // De lado: cambia la barra y la lista se queda.
        b.finger(&line((110.0, 15.0), (160.0, 18.0)), 0);
        assert!((b.value - 0.75).abs() < 0.02 && b.offset.abs() < 4.0, "{} {}", b.value, b.offset);
        // Hacia arriba, empezando encima de la barra: se mueve la lista y la barra no.
        let before = b.value;
        b.finger(&line((110.0, 15.0), (112.0, -60.0)), 0);
        assert!(b.value == before && b.offset > 40.0, "{} {}", b.value, b.offset);
    }

    #[test]
    fn holding_is_not_a_tap() {
        let mut b = Bed::new();
        b.finger(&[(50.0, 100.0)], 3);
        assert_eq!(b.seen, [Touched::Tap]);
        b.seen.clear();
        b.finger(&[(50.0, 100.0)], 60);
        assert_eq!(b.seen, [Touched::Long]);
        // Y el clic derecho de un ratón, sin esperar.
        b.seen.clear();
        b.press(PointerButton::Secondary, &[(60.0, 100.0)], 1);
        assert_eq!(b.seen, [Touched::Long]);
        // Y arrastrar la lista no es ninguna de las dos cosas.
        b.seen.clear();
        b.finger(&line((50.0, 100.0), (52.0, 20.0)), 60);
        assert!(b.seen.is_empty(), "{:?}", b.seen);
    }
}
