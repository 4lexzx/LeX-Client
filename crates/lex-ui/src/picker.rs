//! Selector de color.

use egui::{Color32, CursorIcon, Id, Painter, Rect, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use lex_core::Color;

use crate::kit::{self, HAIR, Kit, WHITE, float, gradient, paint_color};

pub struct Picker {
    hsv: [f32; 3],
    alpha: f32,
    hex: String,
    at: Rect,
}

const READY: [u32; 10] = [0xFFFFFF, 0x61BFFF, 0x2B7FFF, 0x9E73FF, 0xFF6FD8, 0xFF4D5E, 0xFF9A3C, 0xFFD84A, 0x3ED98A, 0x2FD6C4];

impl Picker {
    /// `at` es la muestra que se ha pulsado.
    pub fn new(c: Color, at: Rect) -> Self {
        let mut p = Picker { hsv: [0.0; 3], alpha: 1.0, hex: String::new(), at };
        p.set(c);
        p
    }

    fn set(&mut self, c: Color) {
        let [r, g, b, a] = c.0.map(f32::from);
        let (max, min) = (r.max(g).max(b), r.min(g).min(b));
        let d = max - min;
        // Un gris no tiene tono: se conserva el que había.
        if d > 0.0 {
            let h = if max == r { (g - b) / d } else if max == g { 2.0 + (b - r) / d } else { 4.0 + (r - g) / d };
            self.hsv[0] = (h / 6.0).rem_euclid(1.0);
        }
        self.hsv[1] = if max > 0.0 { d / max } else { 0.0 };
        self.hsv[2] = max / 255.0;
        self.alpha = a / 255.0;
        self.hex = show_hex(c);
    }

    pub fn color(&self) -> Color {
        Color::from_hsv(self.hsv[0], self.hsv[1], self.hsv[2]).with_alpha((self.alpha * 255.0).round() as u8)
    }

    /// Lo dibuja y devuelve si sigue abierto. `opacity` = se puede hacer transparente.
    pub fn show(&mut self, ui: &mut Ui, kit: &mut Kit, id: Id, opacity: bool) -> bool {
        let size = vec2(248.0, if opacity { 270.0 } else { 246.0 });
        let anchor = self.at;
        float(ui, id, anchor, size, |ui, r| {
            let drag = |ui: &Ui, area: Rect, name: &str| -> Option<Vec2> {
                let response = ui.interact(area.expand(3.0), ui.scope_id().with(name), Sense::click_and_drag()).on_hover_cursor(CursorIcon::Crosshair);
                if !(response.dragged() || response.is_pointer_button_down_on() || response.clicked()) {
                    return None;
                }
                let at = response.interact_pointer_pos()?;
                Some(((at - area.min) / area.size()).clamp(Vec2::ZERO, Vec2::splat(1.0)))
            };
            let w = size.x - 24.0;
            let square = Rect::from_min_size(r.min + vec2(12.0, 12.0), vec2(w, 126.0));
            if let Some(v) = drag(ui, square, "cuadro") {
                self.hsv[1] = v.x;
                self.hsv[2] = 1.0 - v.y;
            }
            let hue = Rect::from_min_size(square.left_bottom() + vec2(0.0, 14.0), vec2(w, 10.0));
            if let Some(v) = drag(ui, hue, "tono") {
                self.hsv[0] = v.x.min(0.9999);
            }
            let alpha = hue.translate(vec2(0.0, 24.0));
            if opacity && let Some(v) = drag(ui, alpha, "opacidad") {
                self.alpha = v.x;
            }
            let p = ui.painter();
            let [h, s, v] = self.hsv;
            let pure = paint_color(Color::from_hsv(h, 1.0, 1.0));
            gradient(p, square, [Color32::WHITE, pure, pure, Color32::WHITE]);
            gradient(p, square, [Color32::TRANSPARENT, Color32::TRANSPARENT, Color32::BLACK, Color32::BLACK]);
            kit::soften(p, square, 8.0, kit::FLOAT);
            let solid = paint_color(Color::from_hsv(h, s, v));
            knob(p, square.min + vec2(s, 1.0 - v) * square.size(), solid);
            for i in 0..6 {
                let (a, b) = (paint_color(Color::from_hsv(i as f32 / 6.0, 1.0, 1.0)), paint_color(Color::from_hsv((i + 1) as f32 / 6.0, 1.0, 1.0)));
                gradient(p, Rect::from_min_size(hue.min + vec2(w * i as f32 / 6.0, 0.0), vec2(w / 6.0, hue.height())), [a, b, b, a]);
            }
            kit::soften(p, hue, 5.0, kit::FLOAT);
            knob(p, pos2(hue.left() + w * h, hue.center().y), pure);
            let mut y = hue.bottom() + 14.0;
            if opacity {
                checker(p, alpha, 5.0);
                gradient(p, alpha, [Color32::TRANSPARENT, solid, solid, Color32::TRANSPARENT]);
                kit::soften(p, alpha, 5.0, kit::FLOAT);
                knob(p, pos2(alpha.left() + w * self.alpha, alpha.center().y), solid);
                y = alpha.bottom() + 14.0;
            }
            let step = w / READY.len() as f32;
            for (i, c) in READY.into_iter().enumerate() {
                let color = Color::from_argb(0xFF00_0000 | c);
                let center = pos2(r.left() + 12.0 + step * (i as f32 + 0.5), y + 8.0);
                let response = ui.interact(Rect::from_center_size(center, vec2(step, 20.0)), ui.scope_id().with(("hecho", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                ui.painter().circle(center, if response.hovered() { 9.0 } else { 8.0 }, paint_color(color), Stroke::new(1.0, HAIR));
                if response.clicked() {
                    let keep = self.alpha;
                    self.set(color);
                    self.alpha = keep;
                    self.hex = show_hex(self.color());
                }
            }
            let field = Rect::from_min_size(pos2(r.left() + 12.0, y + 28.0), vec2(w, 32.0));
            let response = kit.field(ui, field, "hex", &mut self.hex, "RRGGBB", None);
            if response.changed() {
                if let Some(c) = parse_hex(&self.hex) {
                    let typed = std::mem::take(&mut self.hex);
                    self.set(c);
                    self.hex = typed;
                }
            } else if !response.has_focus() {
                self.hex = show_hex(self.color());
            }
        })
    }
}

fn knob(p: &Painter, at: egui::Pos2, color: Color32) {
    p.circle_filled(at + vec2(0.0, 1.0), 8.5, Color32::from_black_alpha(80));
    p.circle(at, 7.5, color.to_opaque(), Stroke::new(2.0, Color32::WHITE));
}

pub fn checker(p: &Painter, r: Rect, s: f32) {
    let p = p.with_clip_rect(r);
    p.rect_filled(r, 0.0, Color32::from_gray(150));
    for y in 0..(r.height() / s).ceil() as i32 {
        for x in 0..(r.width() / s).ceil() as i32 {
            if (x + y) % 2 == 0 {
                p.rect_filled(Rect::from_min_size(r.min + vec2(x as f32, y as f32) * s, Vec2::splat(s)), 0.0, Color32::from_gray(100));
            }
        }
    }
}

/// Muestra de un color. Se pulsa para abrir el selector.
pub fn swatch(ui: &Ui, kit: &Kit, right: egui::Pos2, id: impl egui::AsIdSalt, c: Color) -> Option<Rect> {
    let r = Rect::from_min_size(pos2(right.x - 38.0, right.y - 11.0), vec2(38.0, 22.0));
    let id = ui.scope_id().with(id);
    let response = ui.interact(r.expand(4.0), id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    let hot = kit.hover(ui, id, response.hovered());
    let p = ui.painter();
    let round = 7.0;
    // La mitad derecha enseña el color sin transparencia.
    p.rect_filled(r, round, paint_color(c.with_alpha(255)));
    if c.0[3] < 255 {
        let half = Rect::from_min_max(r.min, pos2(r.center().x, r.bottom()));
        let left = egui::CornerRadius { nw: round as u8, sw: round as u8, ne: 0, se: 0 };
        p.rect_filled(half, left, Color32::from_gray(120));
        p.rect_filled(half, left, paint_color(c));
    }
    p.rect_stroke(r, round, Stroke::new(1.0 + hot, kit::mix(Color32::from_white_alpha(50), WHITE, hot)), StrokeKind::Inside);
    response.clicked().then_some(r)
}

pub fn show_hex(c: Color) -> String {
    let [r, g, b, a] = c.0;
    if a == 255 { format!("{r:02X}{g:02X}{b:02X}") } else { format!("{r:02X}{g:02X}{b:02X}{a:02X}") }
}

pub fn parse_hex(s: &str) -> Option<Color> {
    let s = s.trim().trim_start_matches('#');
    let v = u32::from_str_radix(s, 16).ok()?;
    match s.len() {
        6 => Some(Color::from_argb(0xFF00_0000 | v)),
        8 => Some(Color(v.to_be_bytes())),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_survive_the_picker() {
        for c in [Color::rgb(0x61, 0xBF, 0xFF), Color::rgba(3, 200, 77, 90), Color::rgb(0, 0, 0), Color::WHITE] {
            let p = Picker::new(c, Rect::ZERO);
            let back = p.color();
            for i in 0..4 {
                assert!(back.0[i].abs_diff(c.0[i]) <= 1, "{c:?} -> {back:?}");
            }
            assert_eq!(parse_hex(&p.hex), Some(c));
        }
        assert_eq!(parse_hex("#12"), None);
    }
}
