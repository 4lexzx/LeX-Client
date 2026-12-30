//! Las hojas de tarjetas: una imagen muy grande y vacía que se va llenando a trozos. Si fuera
//! una sola, el controlador la copiaría entera por cada trozo que llega, y son 12 MB. Aquí cada
//! trozo es una imagen aparte, y lo que sigue vacío no ocupa nada.

use egui::epaint::{Mesh, Vertex};
use egui::{Color32, ColorImage, pos2};

/// Desde qué tamaño merece la pena, en píxeles.
const LARGE: usize = 512 * 512;

/// Es una hoja por llenar.
pub fn blank(image: &ColorImage) -> bool {
    let px = image.pixels();
    px.len() >= LARGE && px.iter().all(|c| *c == Color32::TRANSPARENT)
}

/// Cada triángulo con el trozo del que sale, ya con las medidas de ese trozo. `places`: dónde
/// está cada uno, en píxeles: izquierda, arriba, ancho y alto. Lo que da a un hueco no se dibuja.
pub fn split(mesh: &Mesh, [w, h]: [i32; 2], places: &[[i32; 4]], mut each: impl FnMut(usize, [Vertex; 3])) {
    let size = [w as f32, h as f32];
    let mut last = 0;
    for t in mesh.indices.chunks_exact(3) {
        let Some(mut v) = t.iter().map(|i| mesh.vertices.get(*i as usize).copied()).collect::<Option<Vec<_>>>().and_then(|v| <[Vertex; 3]>::try_from(v).ok()) else { continue };
        let at = [v.iter().map(|v| v.uv.x).sum::<f32>() / 3.0 * size[0], v.iter().map(|v| v.uv.y).sum::<f32>() / 3.0 * size[1]];
        let inside = |p: &[i32; 4]| (0..2).all(|i| at[i] >= p[i] as f32 && at[i] < (p[i] + p[i + 2]) as f32);
        // Los dos triángulos de una tarjeta van seguidos.
        if !places.get(last).is_some_and(inside) {
            let Some(i) = places.iter().position(inside) else { continue };
            last = i;
        }
        let [x, y, w, h] = places[last].map(|v| v as f32);
        for v in &mut v {
            v.uv = pos2((v.uv.x * size[0] - x) / w, (v.uv.y * size[1] - y) / h);
        }
        each(last, v);
    }
}

#[cfg(test)]
mod tests {
    use egui::{Rect, vec2};

    use super::*;

    #[test]
    fn each_card_is_drawn_from_its_own_picture() {
        let size = [600, 400];
        // Han llegado la segunda de la primera fila y la primera de la tercera.
        let places = [[200, 0, 200, 100], [0, 200, 200, 100]];
        let mut mesh = Mesh::default();
        let card = |i: usize| Rect::from_min_size(pos2((i % 3) as f32 / 3.0, (i / 3) as f32 / 4.0), vec2(1.0 / 3.0, 0.25));
        for i in [0, 1, 6] {
            mesh.add_rect_with_uv(Rect::from_min_size(pos2(i as f32 * 50.0, 10.0), vec2(40.0, 20.0)), card(i), Color32::WHITE);
        }
        let mut all = Vec::new();
        split(&mesh, size, &places, |place, v| all.push((place, v)));
        // La que no ha llegado no se dibuja; de las otras, sus dos triángulos.
        assert_eq!(all.iter().map(|a| a.0).collect::<Vec<_>>(), [0, 0, 1, 1]);
        for (place, x) in [(0, 50.0), (1, 300.0)] {
            let points: Vec<_> = all.iter().filter(|a| a.0 == place).flat_map(|a| a.1).collect();
            for v in points {
                // Cada esquina de la tarjeta, en la esquina de su imagen.
                let want = pos2((v.pos.x - x) / 40.0, (v.pos.y - 10.0) / 20.0);
                assert!((v.uv - want).length() < 1e-4, "{place} {:?} {want:?}", v.uv);
            }
        }
    }

    #[test]
    fn only_big_empty_pictures_are_sheets() {
        let empty = ColorImage::filled([800, 600], Color32::TRANSPARENT);
        assert!(blank(&empty));
        assert!(!blank(&ColorImage::filled([200, 100], Color32::TRANSPARENT)));
        let mut one = empty;
        one[(799, 599)] = Color32::WHITE;
        assert!(!blank(&one));
    }
}
