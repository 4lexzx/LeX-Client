//! La página de skins del launcher: las que tienes guardadas y, al lado, tu
//! personaje con la que llevas. Como la pestaña de skins del launcher de Java:
//! se añade un archivo, se pulsa y ya está puesta.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};

use egui::{Align2, Color32, ColorImage, CornerRadius, CursorIcon, Rect, ScrollArea, Sense, Shape, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui, UiBuilder, Vec2, pos2, vec2};
use lex_cosmetics::stage::{Act, Skin, mannequin};

use crate::closet::{Doll, Dress, Turn, figure, glow, image};
use crate::home::Order;
use crate::kit::{self, CARD, CARD_HI, DIM, FAINT, GREEN, HAIR, Kit, Look, SMALL, TEXT, WHITE, hex, icon, mark, mix, plain, sign, strong, text, tint};

/// Una de las guardadas.
#[derive(Clone)]
pub struct Saved {
    pub name: String,
    pub skin: Arc<Skin>,
}

/// Lo que el launcher sabe de tus skins.
#[derive(Clone, Default)]
pub struct Skins {
    pub all: Vec<Saved>,
    /// La que llevas puesta.
    pub on: Option<usize>,
    /// Si lleva los brazos finos. `None` = no se sabe, y no se pueden cambiar.
    pub slim: Option<bool>,
    /// Minecraft tiene elegida una skin propia, que es la que se puede cambiar.
    pub can: bool,
    /// El juego está abierto con la de antes.
    pub waiting: bool,
    /// Lo que salió mal, si algo salió mal.
    pub note: Option<String>,
}

const GAP: f32 = 12.0;
const FOOT: f32 = 32.0;

#[derive(Default)]
pub struct Page {
    doll: Doll,
    turn: Option<Turn>,
    /// El retrato de cada una, y de cuál es.
    seen: Vec<(Arc<Skin>, Option<TextureHandle>)>,
    size: [usize; 2],
    more: Option<Receiver<(Arc<Skin>, ColorImage)>>,
    /// La que se va a quitar si se confirma, y desde cuándo.
    leaving: Option<(usize, f64)>,
}

impl Page {
    /// Dibuja los retratos que falten, en su propio hilo.
    fn draw_missing(&mut self, ui: &Ui, all: &[Saved], size: [usize; 2]) {
        let same = self.size == size && self.seen.len() == all.len() && self.seen.iter().zip(all).all(|(a, b)| Arc::ptr_eq(&a.0, &b.skin));
        if !same {
            let mut old = std::mem::take(&mut self.seen);
            if self.size != size {
                old.clear();
            }
            self.size = size;
            self.seen = all.iter().map(|s| (s.skin.clone(), old.iter_mut().find(|o| Arc::ptr_eq(&o.0, &s.skin)).and_then(|o| o.1.take()))).collect();
            let missing: Vec<Arc<Skin>> = self.seen.iter().filter(|s| s.1.is_none()).map(|s| s.0.clone()).collect();
            let (send, more) = channel();
            self.more = Some(more);
            let ctx = ui.ctx().clone();
            _ = std::thread::Builder::new().name("lex-skins".into()).spawn(move || {
                for skin in missing {
                    let done = image(&mannequin(&skin, size));
                    if send.send((skin, done)).is_err() {
                        return;
                    }
                    ctx.request_repaint();
                }
            });
        }
        for (skin, image) in self.more.iter().flat_map(Receiver::try_iter) {
            if let Some(s) = self.seen.iter_mut().find(|s| Arc::ptr_eq(&s.0, &skin)) {
                s.1 = Some(ui.ctx().load_texture("lex-skin", image, TextureOptions::LINEAR));
            }
        }
    }

    pub fn show(&mut self, ui: &mut Ui, kit: &mut Kit, dress: &Dress, skins: &Skins, r: Rect) -> Option<Order> {
        let wide = (r.width() * 0.40).clamp(280.0, 420.0).round();
        let side = Rect::from_min_max(pos2(r.right() - 20.0 - wide, r.top()), r.max - vec2(20.0, 20.0));
        let left = Rect::from_min_max(pos2(r.left() + 20.0, r.top()), pos2(side.left() - 16.0, r.bottom()));
        let picked = self.cards(ui, kit, skins, left);
        let changed = self.you(ui, kit, dress, skins, side);
        kit.flow(ui.ctx());
        picked.or(changed)
    }

    fn cards(&mut self, ui: &mut Ui, kit: &mut Kit, skins: &Skins, r: Rect) -> Option<Order> {
        let width = r.width() - 14.0;
        let columns = ((width + GAP) / (132.0 + GAP)).round().max(1.0);
        let w = ((width - GAP * (columns - 1.0)) / columns).floor();
        let h = (w * 1.36).round() + FOOT;
        let ppp = ui.ctx().pixels_per_point();
        self.draw_missing(ui, &skins.all, [(w * ppp).round() as usize, ((h - FOOT) * ppp).round() as usize]);
        let now = ui.input(|i| i.time);
        self.leaving = self.leaving.filter(|l| now - l.1 < 3.0);
        let mut out = None;
        let mut child = ui.new_child(UiBuilder::new().max_rect(Rect::from_min_max(r.min, pos2(r.right() + 4.0, r.bottom()))).id_salt("cuadro-skins"));
        ScrollArea::vertical().auto_shrink(false).id_salt("skins").show(&mut child, |ui| {
            let n = skins.all.len() + 1;
            let (_, space) = ui.allocate_space(vec2(width, 1.0 + n.div_ceil(columns as usize) as f32 * (h + GAP) + 8.0));
            for i in 0..n {
                let (column, row) = ((i % columns as usize) as f32, (i / columns as usize) as f32);
                let card = kit::snap(ui, Rect::from_min_size(space.min + vec2(column * (w + GAP), 1.0 + row * (h + GAP)), vec2(w, h)));
                if !ui.is_rect_visible(card) {
                    continue;
                }
                // La primera es para añadir otra.
                let order = if i == 0 { add_card(ui, kit, card).then_some(Order::AddSkin) } else { self.card(ui, kit, skins, card, i - 1, now) };
                out = out.or(order);
            }
        });
        let clear = Color32::from_rgba_unmultiplied(kit::BACK.r(), kit::BACK.g(), kit::BACK.b(), 0);
        let fade = Rect::from_min_max(pos2(r.left() - 2.0, r.bottom() - 30.0), pos2(r.right() - 10.0, r.bottom()));
        kit::gradient(ui.painter(), fade, [clear, clear, kit::BACK, kit::BACK]);
        out
    }

    fn card(&mut self, ui: &mut Ui, kit: &mut Kit, skins: &Skins, r: Rect, i: usize, now: f64) -> Option<Order> {
        let saved = &skins.all[i];
        let worn = skins.on == Some(i);
        let id = ui.scope_id().with(("skin", i));
        let response = ui.interact(r, id, Sense::click());
        let bin = Rect::from_min_size(pos2(r.right() - 36.0, r.top() + 8.0), Vec2::splat(28.0));
        let over = ui.rect_contains_pointer(r);
        let hot = kit.hover(ui, id, over);
        let on = kit.ease(ui, id.with("puesta"), worn, 0.16);
        if response.hovered() && !worn && skins.can {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let art = Rect::from_min_max(r.min, pos2(r.right(), r.bottom() - FOOT));
        let p = ui.painter();
        p.rect_filled(r, 13.0, mix(CARD, CARD_HI, hot));
        glow(p, art, art.center() - vec2(0.0, art.height() * 0.08), art.width() * 0.70, mix(hex(0x3B4860), hex(0x4C5C7A), hot));
        kit::soften(p, r, 13.0, kit::BACK);
        if let Some(t) = &self.seen.get(i).and_then(|s| s.1.as_ref()) {
            p.add(Shape::image(t.id(), art, kit::FULL, Color32::WHITE));
        }
        let foot = Rect::from_min_max(pos2(r.left(), art.bottom()), r.max);
        p.rect_filled(foot, CornerRadius { nw: 0, ne: 0, sw: 13, se: 13 }, mix(Color32::from_black_alpha(70), tint(GREEN, 0.16), on));
        let hint = !worn && skins.can && hot > 0.5;
        let name = if hint { "Ponérmela" } else { saved.name.as_str() };
        let room = if worn { 16.0 } else { 0.0 };
        let mut job = egui::text::LayoutJob::single_section(name.into(), egui::TextFormat::simple(strong(12.5), mix(mix(DIM, WHITE, hot), WHITE, on)));
        job.wrap = egui::text::TextWrapping { max_width: foot.width() - 18.0 - room, max_rows: 1, break_anywhere: true, ..Default::default() };
        let g = p.layout_job(job);
        let left = foot.center().x - (g.size().x + room) / 2.0;
        if worn {
            mark(p, pos2(left + 5.0, foot.center().y), 12.0, sign::CHECK, GREEN);
        }
        p.galley(pos2(left + room, foot.center().y - g.size().y / 2.0).round(), g, WHITE);
        p.rect_stroke(r, 13.0, Stroke::new(kit::line(ui, 1.0 + 0.6 * on), mix(mix(HAIR, Color32::from_white_alpha(34), hot), GREEN, on)), StrokeKind::Inside);
        // La que llevas no se puede quitar. Las demás, con dos clics.
        if !worn && over {
            let sure = self.leaving.is_some_and(|l| l.0 == i);
            let b = kit.button(ui, bin, ("quitar", i), Some(sign::TRASH), "", if sure { Look::Danger } else { Look::Ghost });
            if b.hovered() {
                kit.tip(bin, if sure { "Pulsa otra vez para quitarla" } else { "Quitar de la lista" });
            }
            if b.clicked() {
                if sure {
                    self.leaving = None;
                    return Some(Order::DropSkin(i));
                }
                self.leaving = Some((i, now));
                return None;
            }
            if b.hovered() {
                return None;
            }
        }
        (response.clicked() && !worn && skins.can).then_some(Order::Skin(i))
    }

    /// Tu personaje solo con la skin: es lo que se está eligiendo.
    fn you(&mut self, ui: &mut Ui, kit: &mut Kit, dress: &Dress, skins: &Skins, r: Rect) -> Option<Order> {
        const FRONT: f32 = 336.0;
        let low = 104.0;
        let turn = self.turn.get_or_insert_with(|| Turn::new(FRONT));
        let bare = Dress { skin: dress.skin.clone(), ..Default::default() };
        figure(ui, kit, &mut self.doll, turn, &bare, Act::Still, FRONT, r, low);
        let foot = Rect::from_min_max(pos2(r.left(), r.bottom() - low), r.max);
        let y = foot.top() + 22.0;
        let mut out = None;
        let can = skins.can && skins.slim.is_some();
        let slim = skins.slim.unwrap_or_else(|| dress.skin.as_ref().is_some_and(|s| s.slim));
        let label = text(ui.painter(), pos2(foot.left() + 20.0, y), Align2::LEFT_CENTER, "Brazos", plain(TEXT), DIM).right();
        let bar = kit::snap(ui, Rect::from_min_max(pos2((label + 16.0).max(foot.right() - 220.0), y - 17.0), pos2(foot.right() - 16.0, y + 17.0)));
        ui.painter().rect(bar, 10.0, Color32::from_black_alpha(70), Stroke::new(1.0, HAIR), StrokeKind::Inside);
        for (k, name) in ["Normales", "Finos"].into_iter().enumerate() {
            let w = bar.width() / 2.0;
            let b = Rect::from_min_size(bar.min + vec2(k as f32 * w, 0.0), vec2(w, bar.height()));
            let id = ui.scope_id().with(("brazos", k));
            let response = ui.interact(b, id, if can { Sense::click() } else { Sense::hover() });
            let hot = kit.hover(ui, id, response.hovered() && can);
            let lit = kit.ease(ui, id.with("elegido"), slim == (k == 1), 0.14);
            let p = ui.painter();
            p.rect_filled(b.shrink(3.0), 8.0, Color32::from_white_alpha((12.0 * hot + 26.0 * lit) as u8));
            text(p, b.center(), Align2::CENTER_CENTER, name, if lit > 0.5 { strong(12.5) } else { plain(12.5) }, mix(mix(FAINT, DIM, hot), WHITE, lit));
            if response.hovered() && can {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if response.clicked() && slim != (k == 1) {
                out = Some(Order::Arms(k == 1));
            }
        }
        let (tone, line) = if let Some(why) = &skins.note {
            (kit::RED, why.as_str())
        } else if !skins.can {
            (kit::GOLD, "Elige una vez cualquier skin tuya en el vestidor de Minecraft. Desde entonces la cambias aquí.")
        } else if skins.waiting {
            (kit::GOLD, "Minecraft está abierto con la de antes. Al volver a abrirlo saldrá esta.")
        } else {
            (GREEN, "Minecraft se abrirá con esta skin.")
        };
        let p = ui.painter();
        let at = pos2(foot.left() + 24.0, y + 40.0);
        p.circle_filled(at, 3.5, tone);
        kit::paragraph(p, pos2(at.x + 13.0, at.y - 8.0), foot.width() - 60.0, line, SMALL, mix(DIM, WHITE, 0.25));
        out
    }
}

/// La tarjeta para añadir una.
fn add_card(ui: &mut Ui, kit: &mut Kit, r: Rect) -> bool {
    let id = ui.scope_id().with("nueva-skin");
    let response = ui.interact(r, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    let hot = kit.hover(ui, id, response.hovered());
    let p = ui.painter();
    p.rect_filled(r, 13.0, Color32::from_white_alpha((5.0 + 9.0 * hot) as u8));
    let line = Stroke::new(kit::line(ui, 1.4), mix(hex(0x3A4458), mix(kit.accent, WHITE, 0.2), hot));
    let b = r.shrink(1.0);
    let k = 13.0;
    // Un borde a rayas: aquí falta algo.
    for (a, c) in [(b.left_top() + vec2(k, 0.0), b.right_top() - vec2(k, 0.0)), (b.left_bottom() + vec2(k, 0.0), b.right_bottom() - vec2(k, 0.0)), (b.left_top() + vec2(0.0, k), b.left_bottom() - vec2(0.0, k)), (b.right_top() + vec2(0.0, k), b.right_bottom() - vec2(0.0, k))] {
        p.extend(Shape::dashed_line(&[a, c], line, 6.0, 5.0));
    }
    for (c, from) in [(pos2(b.right() - k, b.top() + k), -0.25), (pos2(b.right() - k, b.bottom() - k), 0.0), (pos2(b.left() + k, b.bottom() - k), 0.25), (pos2(b.left() + k, b.top() + k), 0.5)] {
        let arc: Vec<_> = (0..=8).map(|i| c + Vec2::angled((from + i as f32 / 32.0) * std::f32::consts::TAU) * k).collect();
        p.extend(Shape::dashed_line(&arc, line, 6.0, 5.0));
    }
    let c = r.center() - vec2(0.0, 22.0);
    p.circle_filled(c, 24.0, mix(hex(0x232C3B), kit::deep(kit.accent), hot));
    icon(p, c, 22.0, sign::PLUS, WHITE);
    text(p, c + vec2(0.0, 44.0), Align2::CENTER_CENTER, "Añadir skin", strong(13.0), WHITE);
    text(p, c + vec2(0.0, 63.0), Align2::CENTER_CENTER, "Un archivo PNG", plain(SMALL), FAINT);
    response.clicked()
}
