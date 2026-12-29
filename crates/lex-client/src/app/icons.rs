//! Los iconos de armadura y el cuadro de la barra, sacados de los paquetes de
//! texturas que tienes puestos. Se leen aparte para no parar el juego.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use egui::{ColorImage, Context, TextureOptions};
use lex_pack::{Game, Image, build, icons};
use lex_ui::kit::Kit;

use crate::game::packs::parse_uuid;
use crate::info;

type Images = Vec<(String, ColorImage)>;
/// La mira y los dos brillos, tal como los trae el paquete de LeX.
type Plain = [Option<Image>; 3];

pub struct Icons {
    found: Arc<Mutex<Option<(Images, Plain)>>>,
    pub plain: Plain,
    /// Se guardan por si hay que volver a mandarlos a la tarjeta gráfica.
    images: Images,
    asked: Option<usize>,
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
        Icons { found: Arc::default(), plain: [None, None, None], images: Vec::new(), asked: None }
    }

    /// Cada vez que el juego rehace su lista de paquetes se vuelven a leer.
    pub fn tick(&mut self, version: usize, context: &Context, kit: &mut Kit) {
        if self.asked != Some(version)
            && let Some(folder) = content()
        {
            let wait = self.asked.is_some();
            self.asked = Some(version);
            let out = self.found.clone();
            std::thread::spawn(move || {
                if wait {
                    // El juego guarda la lista un momento después de cambiarla.
                    std::thread::sleep(Duration::from_secs(2));
                }
                let images = crate::log::guard("iconos", || load(&Game::at(folder)));
                *out.lock().unwrap_or_else(|e| e.into_inner()) = images;
            });
        }
        let ready = self.found.try_lock().ok().and_then(|mut f| f.take());
        if let Some((images, plain)) = ready {
            self.plain = plain;
            if !images.is_empty() {
                self.images = images;
                self.send(context, kit);
            }
        }
    }

    pub fn send(&self, context: &Context, kit: &mut Kit) {
        kit.items = self
            .images
            .iter()
            .map(|(name, image)| {
                // Los de píxeles gordos se ven nítidos; los de más detalle, suaves.
                let how = if image.resolution()[0] <= 32 { TextureOptions::NEAREST } else { TextureOptions::LINEAR };
                (name.clone(), context.load_texture(format!("lex-{name}"), image.clone(), how))
            })
            .collect();
    }
}
