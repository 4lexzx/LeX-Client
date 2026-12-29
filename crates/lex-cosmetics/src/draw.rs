//! Un dibujante 3D pequeño, sin tarjeta gráfica: enseña los cosméticos en los
//! menús y en el launcher tal como se ven en el juego.

use std::sync::{Mutex, PoisonError};

use crate::model::{ACROSS, Face, Model, Moves, Picture, Rgba, SKELETON, Sheet, V3};
use crate::molang::Values;

mod sprites;
pub use sprites::{Mix, Sprite};

/// Matriz de 3×4: giro y escala, y al final el desplazamiento.
#[derive(Clone, Copy, Debug)]
pub struct Pose([[f32; 4]; 3]);

impl Pose {
    pub const HOME: Pose = Pose([[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]]);

    pub fn then(self, inner: Pose) -> Pose {
        let (a, b) = (self.0, inner.0);
        let mut out = [[0.0; 4]; 3];
        for (i, row) in out.iter_mut().enumerate() {
            for (j, v) in row.iter_mut().enumerate() {
                *v = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j] + if j == 3 { a[i][3] } else { 0.0 };
            }
        }
        Pose(out)
    }
    pub fn at(self, p: V3) -> V3 {
        self.0.map(|r| r[0] * p[0] + r[1] * p[1] + r[2] * p[2] + r[3])
    }
    pub fn moved(by: V3) -> Pose {
        Pose([[1.0, 0.0, 0.0, by[0]], [0.0, 1.0, 0.0, by[1]], [0.0, 0.0, 1.0, by[2]]])
    }
    pub fn scaled(by: V3) -> Pose {
        Pose([[by[0], 0.0, 0.0, 0.0], [0.0, by[1], 0.0, 0.0], [0.0, 0.0, by[2], 0.0]])
    }
    /// Giro en grados, en el orden y con los signos de Bedrock (con la X ya
    /// dada la vuelta).
    pub fn turned(by: V3) -> Pose {
        let ([sx, sy, sz], [cx, cy, cz]) = {
            let r = [-by[0], -by[1], by[2]].map(f32::to_radians);
            (r.map(f32::sin), r.map(f32::cos))
        };
        let x = Pose([[1.0, 0.0, 0.0, 0.0], [0.0, cx, -sx, 0.0], [0.0, sx, cx, 0.0]]);
        let y = Pose([[cy, 0.0, sy, 0.0], [0.0, 1.0, 0.0, 0.0], [-sy, 0.0, cy, 0.0]]);
        let z = Pose([[cz, -sz, 0.0, 0.0], [sz, cz, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]]);
        z.then(y).then(x)
    }
    /// Alrededor de un punto (ya con la X dada la vuelta).
    pub fn around(pivot: V3, inner: Pose) -> Pose {
        Pose::moved(pivot).then(inner).then(Pose::moved(pivot.map(|v| -v)))
    }
}

/// El juego mira los modelos con la X al revés.
fn flip(p: V3) -> V3 {
    [-p[0], p[1], p[2]]
}

/// Un cuadrilátero listo para pintar, en unidades del modelo.
#[derive(Clone, Debug)]
pub struct Quad {
    pub corners: [V3; 4],
    /// Píxeles de la textura en cada esquina.
    pub uv: [[f32; 2]; 4],
    pub texture: usize,
    /// No le afecta la luz.
    pub glow: bool,
}

/// Cómo están los huesos del jugador: cuánto gira y se desplaza cada uno.
pub type Stance<'a> = &'a dyn Fn(&str) -> [V3; 2];

/// Los cuadriláteros de un modelo en un momento dado.
pub fn mesh(model: &Model, sheet: &Sheet, moves: &Moves, values: &Values, stance: Stance, texture: usize, out: &mut Vec<Quad>) {
    let mut body: Vec<(&str, Pose)> = Vec::with_capacity(SKELETON.len());
    for (name, up, pivot) in SKELETON {
        let parent = body.iter().find(|b| b.0 == up).map_or(Pose::HOME, |b| b.1);
        let [turn, shift] = stance(name);
        body.push((name, parent.then(Pose::moved(flip(shift))).then(Pose::around(flip(pivot), Pose::turned(turn)))));
    }
    let mut poses: Vec<Pose> = Vec::with_capacity(model.bones.len());
    for (i, bone) in model.bones.iter().enumerate() {
        let parent = model.bones[..i].iter().position(|b| b.name == bone.parent).map(|j| poses[j]).or_else(|| body.iter().find(|b| b.0 == bone.parent).map(|b| b.1)).unwrap_or(Pose::HOME);
        let [turn, shift, scale] = moves.of(i, values);
        let turn = std::array::from_fn(|k| bone.rotation[k] + turn[k]);
        let own = Pose::moved([-shift[0] * ACROSS, shift[1], shift[2]]).then(Pose::around(flip(bone.pivot), Pose::turned(turn).then(Pose::scaled(scale))));
        poses.push(parent.then(own));
        if scale.iter().any(|s| s.abs() < 0.001) {
            continue;
        }
        for (c, cube) in bone.cubes.iter().enumerate() {
            let pose = if cube.rotation == [0.0; 3] { poses[i] } else { poses[i].then(Pose::around(flip(cube.pivot), Pose::turned(cube.rotation))) };
            let (low, high) = (cube.origin.map(|v| v - cube.inflate), std::array::from_fn::<f32, 3, _>(|k| cube.origin[k] + cube.size[k] + cube.inflate));
            for face in Face::ALL {
                let Some([x, y, w, h]) = sheet.places.get(&(i, c, face)) else { continue };
                let ([x0, y0, z0], [x1, y1, z1]) = (low, high);
                // Arriba-izquierda, arriba-derecha, abajo-derecha y abajo-izquierda.
                let corners = match face {
                    Face::North => [[x0, y1, z0], [x1, y1, z0], [x1, y0, z0], [x0, y0, z0]],
                    Face::South => [[x1, y1, z1], [x0, y1, z1], [x0, y0, z1], [x1, y0, z1]],
                    Face::East => [[x1, y1, z0], [x1, y1, z1], [x1, y0, z1], [x1, y0, z0]],
                    Face::West => [[x0, y1, z1], [x0, y1, z0], [x0, y0, z0], [x0, y0, z1]],
                    Face::Up => [[x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0]],
                    Face::Down => [[x0, y0, z1], [x1, y0, z1], [x1, y0, z0], [x0, y0, z0]],
                };
                let (u0, v0, u1, v1) = (*x as f32, *y as f32, (x + w) as f32, (y + h) as f32);
                out.push(Quad { corners: corners.map(|p| pose.at(flip(p))), uv: [[u0, v0], [u1, v0], [u1, v1], [u0, v1]], texture, glow: bone.glow });
            }
        }
    }
}

/// Desde dónde se mira.
#[derive(Clone, Copy, Debug)]
pub struct View {
    /// Vuelta alrededor (0 = de frente) y cuánto se mira desde arriba, en grados.
    pub yaw: f32,
    pub pitch: f32,
    /// Punto del modelo que queda en el centro.
    pub center: V3,
    /// Píxeles por unidad del modelo a la distancia del centro.
    pub zoom: f32,
}

/// La cámara está lejos: poca perspectiva, como en los menús del juego.
const FAR: f32 = 160.0;

impl View {
    /// Dónde cae un punto: píxeles desde el centro, distancia y cuánto encoge.
    pub(crate) fn eye(self) -> impl Fn(V3) -> [f32; 4] {
        let ([sy, sp], [cy, cp]) = ([self.yaw, self.pitch].map(|a| a.to_radians().sin()), [self.yaw, self.pitch].map(|a| a.to_radians().cos()));
        move |p| {
            let [x, y, z] = [p[0] + self.center[0], p[1] - self.center[1], p[2] - self.center[2]];
            // De frente se mira hacia +Z, con el jugador mirando a −Z.
            let (x, z) = (x * cy + z * sy, z * cy - x * sy);
            let (y, z) = (y * cp - z * sp, z * cp + y * sp);
            let near = FAR / (FAR + z).max(1.0);
            [-x * self.zoom * near, -y * self.zoom * near, z, near]
        }
    }
    /// La cámara que deja todo dentro de `w`×`h` píxeles, centrado.
    pub fn around(quads: &[Quad], yaw: f32, pitch: f32, w: f32, h: f32) -> View {
        let mut view = View { yaw, pitch, center: [0.0; 3], zoom: 1.0 };
        // Primero el centro de lo que ocupa, y luego se afina con la perspectiva.
        let (mut low, mut high) = ([f32::MAX; 3], [f32::MIN; 3]);
        for p in quads.iter().flat_map(|q| q.corners) {
            for i in 0..3 {
                (low[i], high[i]) = (low[i].min(p[i]), high[i].max(p[i]));
            }
        }
        if low[0] > high[0] {
            return view;
        }
        view.center = [-(low[0] + high[0]) / 2.0, (low[1] + high[1]) / 2.0, (low[2] + high[2]) / 2.0];
        for _ in 0..3 {
            let eye = view.eye();
            let (mut a, mut b) = ([f32::MAX; 2], [f32::MIN; 2]);
            for p in quads.iter().flat_map(|q| q.corners).map(&eye) {
                for i in 0..2 {
                    (a[i], b[i]) = (a[i].min(p[i]), b[i].max(p[i]));
                }
            }
            // Mover el centro lo que se ve descentrado, deshaciendo los giros.
            let (x, y) = (-(a[0] + b[0]) / 2.0 / view.zoom, -(a[1] + b[1]) / 2.0 / view.zoom);
            let ([sy, sp], [cy, cp]) = ([yaw, pitch].map(|a| a.to_radians().sin()), [yaw, pitch].map(|a| a.to_radians().cos()));
            let (up, back) = (y * cp, -y * sp);
            view.center[0] -= x * cy - back * sy;
            view.center[1] += up;
            view.center[2] += x * sy + back * cy;
            view.zoom *= (w / (b[0] - a[0]).max(1e-3)).min(h / (b[1] - a[1]).max(1e-3));
        }
        view
    }
}

/// Donde se dibuja. Se aprovecha de un fotograma a otro.
#[derive(Default)]
pub struct Canvas {
    w: usize,
    h: usize,
    /// Luz de más, de 0 a 1.
    pub light: f32,
    color: Vec<Rgba>,
    /// Lo cerca que está lo último pintado en cada punto; 0 nada.
    near: Vec<f32>,
    /// De qué columna a qué columna hay algo en cada fila. Lo demás, que es casi
    /// toda la imagen, no hay que borrarlo ni mirarlo.
    spans: Vec<[u32; 2]>,
}

/// Una fila sin nada.
const EMPTY: [u32; 2] = [u32::MAX, 0];

/// Un cuadrilátero ya en la imagen.
struct Placed<'a> {
    /// Píxel y cercanía de cada esquina.
    at: [[f32; 3]; 4],
    uv: [[f32; 2]; 4],
    /// De dónde a dónde de la textura puede leer.
    limit: [[f32; 2]; 2],
    /// De qué fila a qué fila.
    rows: [f32; 2],
    texture: &'a Picture,
    light: f32,
}

/// Unas filas de la imagen: cada hilo pinta las suyas.
struct Band<'a> {
    w: usize,
    /// La primera.
    top: usize,
    color: &'a mut [Rgba],
    near: &'a mut [f32],
    spans: &'a mut [[u32; 2]],
    out: &'a mut [Rgba],
}

/// Filas de cada trozo, ya con los puntos de más.
const ROWS: usize = 48;
/// Puntos que merecen un hilo más.
const LANE: f32 = 400_000.0;

impl Canvas {
    /// Dibuja cuadriláteros con sus texturas. `soft` puntos por píxel en cada eje.
    pub fn render(&mut self, quads: &[Quad], textures: &[&Picture], view: View, w: usize, h: usize, soft: usize) -> Picture {
        self.render_with(quads, textures, &[], &Picture::default(), view, w, h, soft)
    }

    /// Los cuadriláteros y, encima, las partículas con su hoja de dibujos.
    #[allow(clippy::too_many_arguments)]
    pub fn render_with(&mut self, quads: &[Quad], textures: &[&Picture], sprites: &[Sprite], sheet: &Picture, view: View, w: usize, h: usize, soft: usize) -> Picture {
        if (self.w, self.h) != (w * soft, h * soft) {
            (self.w, self.h) = (w * soft, h * soft);
            let n = self.w * self.h;
            (self.color, self.near, self.spans) = (vec![[0; 4]; n], vec![0.0; n], vec![EMPTY; self.h]);
        }
        let mut out = Picture::new(w, h);
        if self.color.is_empty() {
            return out;
        }
        let view = View { zoom: view.zoom * soft as f32, ..view };
        let eye = view.eye();
        let middle = [self.w as f32 / 2.0, self.h as f32 / 2.0];
        let placed: Vec<Placed> = quads
            .iter()
            .filter_map(|q| {
                let at = q.corners.map(&eye).map(|[x, y, _, near]| [middle[0] + x, middle[1] + y, near]);
                let light = if q.glow { 1.0 } else { shade(q) };
                let (low, high) = q.uv.iter().fold(([f32::MAX; 2], [f32::MIN; 2]), |(l, h), t| ([l[0].min(t[0]), l[1].min(t[1])], [h[0].max(t[0]), h[1].max(t[1])]));
                Some(Placed {
                    at,
                    uv: q.uv,
                    // Un pelo hacia dentro: el borde exacto caería en el dibujo de al lado.
                    limit: [low, [0, 1].map(|i| (high[i] - 0.01).max(low[i]))],
                    rows: at.iter().fold([f32::MAX, f32::MIN], |[l, h], p| [l.min(p[1]), h.max(p[1])]),
                    texture: textures.get(q.texture)?,
                    light: light + (1.0 - light) * self.light,
                })
            })
            .collect();
        let ready = self.ready(sprites, view);
        // Con poco que pintar, repartirlo cuesta más que hacerlo.
        let whole = (self.w * self.h) as f32;
        let work = placed.iter().map(|q| q.area().min(whole)).sum::<f32>() + ready.iter().map(|r| r.area().min(whole)).sum::<f32>();
        let lanes = 1 + (work / LANE) as usize;
        // Cada trozo, de un hilo: ninguno toca lo de otro.
        let (w, rows) = (self.w, ROWS.next_multiple_of(soft));
        let parts = self.color.chunks_mut(rows * w).zip(self.near.chunks_mut(rows * w)).zip(self.spans.chunks_mut(rows)).zip(out.px.chunks_mut(rows / soft * (w / soft)));
        let bands: Vec<_> = parts.enumerate().map(|(i, (((color, near), spans), out))| Mutex::new(Band { w, top: i * rows, color, near, spans, out })).collect();
        crate::spread_over(lanes, bands.len(), |i| {
            let mut band = bands[i].lock().unwrap_or_else(PoisonError::into_inner);
            band.clear();
            let (top, end) = (band.top as f32, (band.top + band.spans.len()) as f32);
            let here = |rows: [f32; 2]| rows[0] < end + 1.0 && rows[1] > top - 1.0;
            for q in placed.iter().filter(|q| here(q.rows)) {
                for tri in [[0, 1, 2], [0, 2, 3]] {
                    band.triangle(tri.map(|i| q.at[i]), tri.map(|i| q.uv[i]), q);
                }
            }
            for r in ready.iter().filter(|r| here(r.rows)) {
                r.paint(sheet, &mut band);
            }
            match soft {
                1 => band.shrink::<1>(),
                2 => band.shrink::<2>(),
                3 => band.shrink::<3>(),
                4 => band.shrink::<4>(),
                _ => unreachable!("como mucho, 4 puntos por píxel"),
            }
        });
        drop(bands);
        out
    }
}

impl Placed<'_> {
    /// Cuántos puntos ocupa.
    fn area(&self) -> f32 {
        let [a, b, c, d] = self.at;
        ((c[0] - a[0]) * (d[1] - b[1]) - (c[1] - a[1]) * (d[0] - b[0])).abs() / 2.0
    }
}

impl Band<'_> {
    /// En esa fila se pinta de una columna a otra.
    fn mark(&mut self, row: usize, from: usize, to: usize) {
        let span = &mut self.spans[row];
        *span = [span[0].min(from as u32), span[1].max(to as u32)];
    }

    /// Quita lo del dibujo anterior, que es solo donde hubo algo.
    fn clear(&mut self) {
        for (y, span) in self.spans.iter_mut().enumerate() {
            let [from, to] = std::mem::replace(span, EMPTY).map(|x| x as usize);
            if from < to {
                self.color[y * self.w + from..y * self.w + to].fill([0; 4]);
                self.near[y * self.w + from..y * self.w + to].fill(0.0);
            }
        }
    }

    /// Junta los puntos de más en píxeles: `S` por `S` en cada uno. El color de un
    /// punto ya va multiplicado por lo que tapa.
    fn shrink<const S: usize>(&mut self) {
        let (all, w) = ((S * S) as u32, self.w / S);
        for ((line, spans), color) in self.out.chunks_mut(w).zip(self.spans.chunks(S)).zip(self.color.chunks(S * self.w)) {
            let [from, to] = spans.iter().fold(EMPTY, |a, s| [a[0].min(s[0]), a[1].max(s[1])]).map(|x| x as usize);
            if from >= to {
                continue;
            }
            for (x, px) in line.iter_mut().enumerate().take(to.div_ceil(S)).skip(from / S) {
                // Dos colores en cada número: se suman de dos en dos.
                let (mut rb, mut ga) = (0u32, 0u32);
                for row in color.chunks_exact(self.w) {
                    for c in &row[x * S..x * S + S] {
                        let c = u32::from_le_bytes(*c);
                        rb += c & 0x00FF_00FF;
                        ga += c >> 8 & 0x00FF_00FF;
                    }
                }
                let (sum, a) = ([rb & 0xFFFF, ga & 0xFFFF, rb >> 16], ga >> 16);
                if a == 255 * all {
                    let [r, g, b] = sum.map(|v| (v / all) as u8);
                    *px = [r, g, b, 255];
                } else if a > 0 {
                    let [r, g, b] = sum.map(|v| (v * 255 / a).min(255) as u8);
                    *px = [r, g, b, (a / all) as u8];
                }
            }
        }
    }

    /// Fila a fila, solo de borde a borde.
    fn triangle(&mut self, p: [[f32; 3]; 3], uv: [[f32; 2]; 3], q: &Placed) {
        let area = (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[2][0] - p[0][0]) * (p[1][1] - p[0][1]);
        if area.abs() < 1e-3 {
            return;
        }
        let range = |i: usize, least: usize, most: usize| {
            let (low, high) = p.iter().fold((f32::MAX, f32::MIN), |(l, h), v| (l.min(v[i]), h.max(v[i])));
            ((low - 0.5).ceil().max(least as f32) as usize, (high + 0.5).floor().clamp(0.0, most as f32) as usize)
        };
        let ((x0, x1), (y0, y1)) = (range(0, 0, self.w), range(1, self.top, self.top + self.spans.len()));
        // El peso de cada esquina es un plano: valor en el origen y por píxel.
        let weight = |a: usize, b: usize| [(p[a][0] * p[b][1] - p[b][0] * p[a][1]) / area, (p[a][1] - p[b][1]) / area, (p[b][0] - p[a][0]) / area];
        let w = [weight(1, 2), weight(2, 0), weight(0, 1)];
        // Lo que cambia por la imagen: cercanía, y la textura por la cercanía.
        let plane = |v: [f32; 3]| -> [f32; 3] { std::array::from_fn(|k| w[0][k] * v[0] + w[1][k] * v[1] + w[2][k] * v[2]) };
        let near = plane([p[0][2], p[1][2], p[2][2]]);
        let u = plane([0, 1, 2].map(|i| uv[i][0] * p[i][2]));
        let v = plane([0, 1, 2].map(|i| uv[i][1] * p[i][2]));
        let Placed { limit, texture, light, .. } = q;
        for y in y0..y1 {
            let py = y as f32 + 0.5;
            let (mut from, mut to) = (x0 as f32, x1 as f32);
            for [c, dx, dy] in w {
                // Con algo de margen: si no, en la diagonal quedarían grietas.
                let at = c + dy * py + 1e-4;
                if dx > 0.0 {
                    from = from.max(-at / dx - 0.5);
                } else if dx < 0.0 {
                    to = to.min(-at / dx + 0.5);
                } else if at < 0.0 {
                    to = from;
                }
            }
            let (a, b) = (from.ceil().max(0.0) as usize, to.floor().clamp(0.0, self.w as f32) as usize);
            if a >= b {
                continue;
            }
            self.mark(y - self.top, a, b);
            let row = (y - self.top) * self.w;
            for x in a..b {
                let px = x as f32 + 0.5;
                let here = near[0] + near[1] * px + near[2] * py;
                let at = row + x;
                if here <= self.near[at] {
                    continue;
                }
                let (tu, tv) = ((u[0] + u[1] * px + u[2] * py) / here, (v[0] + v[1] * px + v[2] * py) / here);
                let [r, g, b, alpha] = texture.at(tu.clamp(limit[0][0], limit[1][0]) as usize, tv.clamp(limit[0][1], limit[1][1]) as usize);
                if alpha == 0 {
                    continue;
                }
                // Como en el juego: cuanto menos opaco, más luz propia tiene el píxel.
                let l = light + (1.0 - light) * (1.0 - f32::from(alpha) / 255.0);
                self.color[at] = [(f32::from(r) * l) as u8, (f32::from(g) * l) as u8, (f32::from(b) * l) as u8, 255];
                self.near[at] = here;
            }
        }
    }
}

/// Un dibujo suelto.
pub fn render(quads: &[Quad], textures: &[&Picture], view: View, w: usize, h: usize, soft: usize) -> Picture {
    Canvas::default().render(quads, textures, view, w, h, soft)
}

/// Luz del juego: más por arriba, menos por los lados y por debajo.
fn shade(q: &Quad) -> f32 {
    let [a, b, _, d] = q.corners;
    let (u, v): (V3, V3) = (std::array::from_fn(|i| b[i] - a[i]), std::array::from_fn(|i| d[i] - a[i]));
    let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    let len = n.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-6);
    let n = n.map(|v| v / len);
    // Dos luces, como las del juego: una por delante y otra por detrás.
    let lit = |l: V3| (n[0] * l[0] + n[1] * l[1] + n[2] * l[2]).max(0.0);
    let up = |s: f32| s.abs();
    let (one, two) = (lit([0.2, 0.86, -0.47]), lit([-0.2, 0.86, 0.47]));
    (0.46 + 0.6 * (one + two)).min(1.0).max(0.46 + 0.12 * up(n[0]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    use crate::model::Paint;
    use crate::molang::Names;

    #[test]
    fn a_box_shows_the_right_faces() {
        // Cada cara de un color; de frente se ve la del norte.
        let paint: Paint = Arc::new(|s| match s.face {
            Face::North => [200, 0, 0, 255],
            Face::South => [0, 200, 0, 255],
            Face::East => [0, 0, 200, 255],
            Face::West => [200, 200, 0, 255],
            _ => [200, 200, 200, 255],
        });
        let mut m = Model::new();
        m.bone("a", "root", [0.0; 3]).cube([-4.0, 0.0, -4.0], [8.0; 3], &paint);
        let sheet = m.paint(1.0, 1);
        let moves = Moves::new(&m, &mut Names::default()).unwrap();
        let mut quads = Vec::new();
        mesh(&m, &sheet, &moves, &Values::default(), &|_| [[0.0; 3]; 2], 0, &mut quads);
        let look = |yaw: f32| {
            let p = render(&quads, &[&sheet.frames[0]], View { yaw, pitch: 0.0, center: [0.0, 4.0, 0.0], zoom: 2.0 }, 32, 32, 1);
            let c = p.at(16, 16);
            (c[0] > 60, c[1] > 60, c[2] > 60)
        };
        assert_eq!(look(0.0), (true, false, false), "de frente");
        assert_eq!(look(180.0), (false, true, false), "por detrás");
        // Al girar a la derecha se ve su lado izquierdo (+X) o el derecho.
        let (a, b) = (look(90.0), look(-90.0));
        assert!(a != b && [a, b].contains(&(false, false, true)) && [a, b].contains(&(true, true, false)), "{a:?} {b:?}");
    }

    #[test]
    fn turning_a_bone_moves_its_children() {
        let mut m = Model::new();
        let paint: Paint = Arc::new(|_| [255; 4]);
        m.bone("a", "root", [0.0; 3]).rotates("", "", "90");
        m.bone("b", "a", [0.0; 3]).cube([0.0, 9.0, 0.0], [1.0; 3], &paint);
        let sheet = m.paint(1.0, 1);
        let moves = Moves::new(&m, &mut Names::default()).unwrap();
        let mut quads = Vec::new();
        mesh(&m, &sheet, &moves, &Values::default(), &|_| [[0.0; 3]; 2], 0, &mut quads);
        // De estar arriba pasa a estar a un lado.
        assert!(quads.iter().flat_map(|q| q.corners).all(|p| p[1].abs() < 1.01 && p[0].abs() > 8.9), "{:?}", quads[0].corners);
    }
}
