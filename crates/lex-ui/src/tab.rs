//! La lista de jugadores que sale mientras se mantiene la tecla: quién está en
//! tu partida, con su cara y sin tapar el juego.

use egui::{Align2, Color32, Painter, Rect, TextureId, Vec2, pos2, vec2};

use crate::kit::{self, DIM, FAINT, Kit, WHITE};

pub struct Person {
    pub name: String,
    /// Su cara, si se quieren ver.
    pub head: Option<TextureId>,
    /// Juega con LeX.
    pub lex: bool,
    pub me: bool,
}

/// Alto de cada fila, lado de la cara y letra, sin escalar.
const ROW: f32 = 19.0;
const FACE: f32 = 14.0;
const TEXT: f32 = 12.0;
/// Los nombres más largos se cortan aquí.
const LONGEST: f32 = 112.0;

/// Cuántas columnas y filas: bajita con pocos y sin pasarse de ancha.
fn shape(people: usize, fit: usize) -> (usize, usize) {
    let across = people.div_ceil(10).clamp(1, 5);
    (across, people.div_ceil(across).min(fit.max(1)))
}

/// El nombre, cortado si no cabe.
fn short(p: &Painter, name: &str, size: f32, most: f32) -> String {
    let wide = |s: &str| p.layout_no_wrap(s.into(), kit::plain(size), WHITE).size().x;
    if wide(name) <= most {
        return name.into();
    }
    let letters: Vec<char> = name.chars().collect();
    let fit = (1..letters.len()).rev().map(|n| letters[..n].iter().collect::<String>() + "…").find(|s| wide(s) <= most);
    fit.unwrap_or_else(|| "…".into())
}

pub fn draw(p: &Painter, kit: &Kit, screen: Rect, title: &str, people: &[Person], k: f32, back: Color32) {
    let faces = people.iter().any(|p| p.head.is_some());
    let logos = people.iter().any(|p| p.lex);
    let names: Vec<String> = people.iter().map(|o| short(p, &o.name, TEXT * k, LONGEST * k)).collect();
    let before = (if faces { FACE + 6.0 } else { 0.0 }) * k;
    let after = (if logos { FACE + 3.0 } else { 0.0 }) * k;
    let widest = names.iter().map(|n| p.layout_no_wrap(n.clone(), kit::plain(TEXT * k), WHITE).size().x).fold(64.0 * k, f32::max);
    let w = (before + widest + after + 8.0 * k).ceil();
    let gap = 8.0 * k;
    let (across, down) = shape(people.len(), (screen.height() * 0.5 / (ROW * k)) as usize);
    let shown = (across * down).min(people.len());
    let count = people.len().to_string();
    let head = [(title, kit::strong(11.5 * k), WHITE), (count.as_str(), kit::plain(11.5 * k), DIM)].map(|(s, font, tone)| (p.layout_no_wrap(s.into(), font, tone), tone));
    let grid = vec2(across as f32 * (w + gap) - gap, down as f32 * ROW * k);
    let rest = people.len() - shown;
    let size = vec2(grid.x.max(head[0].0.size().x + head[1].0.size().x + 18.0 * k), 24.0 * k + grid.y + if rest > 0 { 16.0 * k } else { 0.0 }) + vec2(16.0, 10.0) * k;
    let r = Rect::from_min_size(pos2(screen.center().x - size.x / 2.0, screen.top() + 10.0 * k).round(), size.round());
    p.rect_filled(r, 9.0 * k, back);
    let inner = r.shrink2(vec2(8.0, 0.0) * k);
    let y = r.top() + 14.0 * k;
    for ((g, tone), x) in head.into_iter().zip([inner.left() + 1.0, inner.right() - 1.0]) {
        let at = pos2(if x > r.center().x { x - g.size().x } else { x }, y - g.size().y / 2.0);
        p.galley(at, g, tone);
    }
    p.hline(inner.x_range(), r.top() + 24.0 * k, egui::Stroke::new(1.0, Color32::from_white_alpha(26)));
    let start = pos2(r.center().x - grid.x / 2.0, r.top() + 27.0 * k);
    for (i, (o, name)) in people.iter().zip(&names).take(shown).enumerate() {
        let b = Rect::from_min_size(start + vec2((i / down) as f32 * (w + gap), (i % down) as f32 * ROW * k), vec2(w, ROW * k));
        let y = b.center().y;
        let square = |x: f32, side: f32| Rect::from_min_size(pos2(x, y - side * k / 2.0).round(), Vec2::splat((side * k).round()));
        if faces {
            if let Some(t) = o.head {
                kit::quad(p, t, square(b.left() + 2.0 * k, FACE), kit::FULL, Color32::WHITE);
            }
        }
        kit::text(p, pos2(b.left() + 2.0 * k + before, y), Align2::LEFT_CENTER, name, if o.me { kit::strong(TEXT * k) } else { kit::plain(TEXT * k) }, if o.me { kit.accent } else { WHITE });
        if o.lex {
            kit.badge(p, square(b.right() - (FACE + 2.0) * k, FACE + 2.0), 1.0);
        }
    }
    if rest > 0 {
        kit::text(p, pos2(inner.left() + 2.0 * k, r.bottom() - 10.0 * k), Align2::LEFT_CENTER, &format!("y {rest} más"), kit::plain(11.0 * k), FAINT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_stays_small() {
        assert_eq!([0, 1, 8, 12, 24, 40, 60].map(|n| shape(n, 26)), [(1, 0), (1, 1), (1, 8), (2, 6), (3, 8), (4, 10), (5, 12)]);
        // Una multitud no llena la pantalla.
        assert_eq!(shape(400, 26), (5, 26));
    }
}
