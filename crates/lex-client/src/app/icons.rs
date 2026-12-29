//! Los iconos de armadura y el cuadro de la barra, sacados de los paquetes de
//! texturas que tienes puestos. Se leen aparte para no parar el juego.

use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use egui::{ColorImage, Context, TextureOptions};
use lex_pack::{Game, Image, build, icons};
use lex_ui::kit::Kit;

use crate::game::packs::parse_uuid;
use crate::info;

type Images = HashMap<String, ColorImage>;
/// La mira y los dos brillos, tal como los trae el paquete de LeX.
type Plain = [Option<Image>; 3];

/// Lo que se ha leído, y los nombres de los que han cambiado.
type Found = (Images, Vec<String>, Plain);

pub struct Icons {
    found: Arc<Mutex<Option<Found>>>,
    pub plain: Plain,
    /// Se guardan por si hay que volver a mandarlos a la tarjeta gráfica.
    images: Arc<Images>,
    /// Los que faltan por mandar.
    waiting: VecDeque<String>,
    asked: Option<usize>,
}

/// Los que se mandan en cada fotograma: son más de cien, y todos de golpe se nota.
const EACH: usize = 4;

/// Los que no estaban o ya no son iguales.
fn changed(old: &Images, new: &Images) -> Vec<String> {
    let mut out: Vec<String> = new.iter().filter(|(name, image)| old.get(*name) != Some(*image)).map(|(name, _)| name.clone()).collect();
    out.sort();
    out
}

fn load(game: &Game) -> (Images, Plain) {
    let layers = game.current().map(|h| game.active(&h)).unwrap_or_default();
    let vanilla = game.vanilla();
    let source = icons::Source::new(&layers, &vanilla);
    let all = icons::all(&source);
    info!("iconos: {} con {} paquetes puestos", all.len(), layers.len());
    let own = layers.iter().find(|l| parse_uuid(&l.id) == Some(lex_core::PACK_ID));
    // Si el de LeX no está en la lista, las de los tuyos: al apagar un módulo
    // siempre hay con qué volver a pintarlas.
    let plain = build::LIVE.map(|one| own.and_then(|l| l.read(&format!("{}.png", one.0))).and_then(|b| Image::decode(&b)).or_else(|| build::plain(&source, one)));
    (all.into_iter().map(|(name, i)| (name, ColorImage::from_rgba_unmultiplied([i.w, i.h], i.px.as_flattened()))).collect(), plain)
}

/// La letra del juego.
pub fn font() -> Option<Vec<u8>> {
    std::fs::read(content()?.join("data").join("fonts").join("Mojangles.ttf")).ok()
}

/// Carpeta del programa del juego.
pub fn content() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.to_path_buf())
}

impl Icons {
    pub fn new() -> Icons {
        Icons { found: Arc::default(), plain: [None, None, None], images: Arc::default(), waiting: VecDeque::new(), asked: None }
    }

    /// Cada vez que el juego rehace su lista de paquetes se vuelven a leer.
    pub fn tick(&mut self, version: usize, context: &Context, kit: &mut Kit) {
        if self.asked != Some(version)
            && let Some(folder) = content()
        {
            let wait = self.asked.is_some();
            self.asked = Some(version);
            let (out, old) = (self.found.clone(), self.images.clone());
            std::thread::spawn(move || {
                if wait {
                    // El juego guarda la lista un momento después de cambiarla.
                    std::thread::sleep(Duration::from_secs(2));
                }
                let found = crate::log::guard("iconos", || {
                    let (images, plain) = load(&Game::at(folder));
                    let new = changed(&old, &images);
                    (images, new, plain)
                });
                *out.lock().unwrap_or_else(|e| e.into_inner()) = found;
            });
        }
        let ready = self.found.try_lock().ok().and_then(|mut f| f.take());
        if let Some((images, new, plain)) = ready {
            self.plain = plain;
            if !images.is_empty() {
                kit.items.retain(|name, _| images.contains_key(name));
                self.images = Arc::new(images);
                self.waiting.extend(new);
            }
        }
        for _ in 0..EACH {
            let Some(name) = self.waiting.pop_front() else { break };
            if let Some(image) = self.images.get(&name) {
                // Los de píxeles gordos se ven nítidos; los de más detalle, suaves.
                let how = if image.resolution()[0] <= 32 { TextureOptions::NEAREST } else { TextureOptions::LINEAR };
                let texture = context.load_texture(format!("lex-{name}"), image.clone(), how);
                kit.items.insert(name, texture);
            }
        }
    }

    /// Otra tarjeta gráfica: hay que mandarlos todos.
    pub fn again(&mut self) {
        self.waiting = self.images.keys().cloned().collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Color32;

    #[test]
    fn only_what_is_different_is_sent_again() {
        let one = |c: Color32| ColorImage::filled([2, 2], c);
        let old = Images::from([("casco".into(), one(Color32::RED)), ("peto".into(), one(Color32::RED))]);
        let new = Images::from([("casco".into(), one(Color32::RED)), ("peto".into(), one(Color32::BLUE)), ("botas".into(), one(Color32::RED))]);
        assert_eq!(changed(&old, &new), ["botas", "peto"]);
        assert!(changed(&new, &new).is_empty());
        assert_eq!(changed(&Images::new(), &old).len(), 2);
    }
}
