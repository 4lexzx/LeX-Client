//! Un dibujante 3D pequeño, sin tarjeta gráfica: enseña los cosméticos en los
//! menús y en el launcher tal como se ven en el juego.

use std::sync::{Mutex, PoisonError};

use crate::model::{Picture, Rgba, V3};

mod faces;
mod figure;
mod join;
mod plot;
mod sprites;
use faces::Placed;
pub use faces::Look;
pub use figure::Figure;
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
    /// Cuatro puntos de una vez.
    fn four(&self, [x, y, z]: &Four) -> Four {
        self.0.map(|r| std::array::from_fn(|i| r[0] * x[i] + r[1] * y[i] + r[2] * z[i] + r[3]))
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
    /// Lo deja del revés, como en un espejo.
    fn mirrored(self) -> bool {
        let [a, b, c] = self.0;
        a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0]) < 0.0
    }
    /// Alrededor de un punto (ya con la X dada la vuelta).
    pub fn around(pivot: V3, inner: Pose) -> Pose {
        Pose::moved(pivot).then(inner).then(Pose::moved(pivot.map(|v| -v)))
    }
}

/// Cuatro puntos: sus X, sus Y y sus Z.
type Four = [[f32; 4]; 3];

/// El juego mira los modelos con la X al revés.
fn flip(p: V3) -> V3 {
    [-p[0], p[1], p[2]]
}

/// Un cuadrilátero listo para pintar, en unidades del modelo.
#[derive(Clone, Debug)]
pub struct Quad {
    /// Sus esquinas, con las X, las Y y las Z cada una por su lado. Van arriba a la
    /// izquierda, arriba a la derecha, abajo a la derecha y abajo a la izquierda,
    /// vista desde fuera.
    pub at: Four,
    /// Su dibujo en la textura: de dónde a dónde, en píxeles.
    pub uv: [f32; 4],
    pub texture: usize,
    /// No le afecta la luz.
    pub glow: bool,
    pub look: Look,
    /// Es de algo cerrado y sin agujeros, y por detrás no se ve nunca: 1, o -1 si
    /// está del revés. Con 0 se ve por los dos lados.
    pub closed: i8,
}

impl Quad {
    pub fn corners(&self) -> [V3; 4] {
        let [x, y, z] = &self.at;
        std::array::from_fn(|i| [x[i], y[i], z[i]])
    }
    /// Las esquinas, como se guardan aquí.
    pub(crate) fn sides(corners: [V3; 4]) -> Four {
        std::array::from_fn(|k| corners.map(|c| c[k]))
    }
}

/// Cómo están los huesos del jugador: cuánto gira y se desplaza cada uno.
pub type Stance<'a> = &'a dyn Fn(&str) -> [V3; 2];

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

/// Lo mismo, con las cuentas hechas.
struct Lens {
    turn: [f32; 4],
    center: V3,
    zoom: f32,
    /// Dónde queda el centro en la imagen.
    middle: [f32; 2],
}

impl Lens {
    /// Columna, fila y cercanía de cuatro puntos, y lo lejos que están.
    fn four(&self, [x, y, z]: &Four) -> (Four, [f32; 4]) {
        let ([sy, cy, sp, cp], [cx, up, cz]) = (self.turn, self.center);
        let mut out = [[0.0; 4]; 4];
        for i in 0..4 {
            let (x, y, z) = (x[i] + cx, y[i] - up, z[i] - cz);
            // De frente se mira hacia +Z, con el jugador mirando a −Z.
            let (x, z) = (x * cy + z * sy, z * cy - x * sy);
            let (y, z) = (y * cp - z * sp, z * cp + y * sp);
            let near = FAR / (FAR + z).max(1.0);
            (out[0][i], out[1][i]) = (self.middle[0] - x * self.zoom * near, self.middle[1] - y * self.zoom * near);
            (out[2][i], out[3][i]) = (near, z);
        }
        ([out[0], out[1], out[2]], out[3])
    }
}

impl View {
    fn lens(self, middle: [f32; 2]) -> Lens {
        let ([sy, cy], [sp, cp]) = (<[f32; 2]>::from(self.yaw.to_radians().sin_cos()), <[f32; 2]>::from(self.pitch.to_radians().sin_cos()));
        Lens { turn: [sy, cy, sp, cp], center: self.center, zoom: self.zoom, middle }
    }
    /// Dónde cae un punto: píxeles desde el centro, distancia y cuánto encoge.
    pub(crate) fn eye(self) -> impl Fn(V3) -> [f32; 4] {
        let lens = self.lens([0.0; 2]);
        move |p| {
            let ([x, y, near], far) = lens.four(&p.map(|v| [v; 4]));
            [x[0], y[0], far[0], near[0]]
        }
    }
    /// La cámara que deja todo dentro de `w`×`h` píxeles, centrado.
    pub fn around(quads: &[Quad], yaw: f32, pitch: f32, w: f32, h: f32) -> View {
        let mut view = View { yaw, pitch, center: [0.0; 3], zoom: 1.0 };
        // Primero el centro de lo que ocupa, y luego se afina con la perspectiva.
        let (mut low, mut high) = ([f32::MAX; 3], [f32::MIN; 3]);
        for p in quads.iter().flat_map(Quad::corners) {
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
            for p in quads.iter().flat_map(Quad::corners).map(&eye) {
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

/// Lo que hay que dibujar.
pub struct Scene<'a> {
    pub quads: &'a [Quad],
    pub textures: &'a [&'a Picture],
    /// Las partículas y la luz, con sus hojas de dibujos.
    pub sprites: &'a [Sprite],
    pub sheets: &'a [&'a Picture],
    pub view: View,
    pub size: [usize; 2],
    /// Puntos por píxel en cada eje, hasta cuatro.
    pub soft: usize,
}

/// Quien dibuja. Lo que necesita se aprovecha de una imagen a otra.
#[derive(Default)]
pub struct Canvas {
    /// Luz de más, de 0 a 1.
    pub light: f32,
    /// Los colores salen ya multiplicados por lo que tapan, que es como los quiere
    /// quien va a ponerlos encima de otra cosa.
    pub over: bool,
    /// Lo más lejos del centro que ha caído algo, hacia los lados, en unidades del
    /// modelo.
    pub(crate) wide: f32,
    slates: Vec<Slate>,
}

/// Donde pinta cada hilo: unas pocas filas, siempre en el mismo sitio, que así no
/// salen de la memoria rápida del procesador.
#[derive(Default)]
struct Slate {
    w: usize,
    /// Puntos de cada fila en la memoria: unos cuantos más, para poder ir de cuatro
    /// en cuatro hasta el final.
    stride: usize,
    /// Qué filas de la imagen tiene ahora: la primera y cuántas.
    top: usize,
    rows: usize,
    color: Vec<Rgba>,
    /// Lo cerca que está lo último pintado en cada punto; 0 nada.
    near: Vec<f32>,
    /// De qué columna a qué columna hay algo en cada fila. Lo demás, que es casi
    /// toda la imagen, no hay que borrarlo ni mirarlo.
    spans: Vec<[u32; 2]>,
}

/// Una fila sin nada.
const EMPTY: [u32; 2] = [u32::MAX, 0];

impl Slate {
    /// Vacía y en su sitio.
    fn clear(&mut self, w: usize, top: usize, rows: usize) {
        if self.w != w || self.spans.len() < rows {
            (self.w, self.stride) = (w, w.next_multiple_of(4) + 4);
            let n = self.stride * rows;
            (self.color, self.near, self.spans) = (vec![[0; 4]; n], vec![0.0; n], vec![EMPTY; rows]);
        }
        for (y, span) in self.spans.iter_mut().enumerate() {
            let [from, to] = std::mem::replace(span, EMPTY).map(|x| x as usize);
            if from < to {
                self.color[y * self.stride + from..y * self.stride + to].fill([0; 4]);
                self.near[y * self.stride + from..y * self.stride + to].fill(0.0);
            }
        }
        (self.top, self.rows) = (top, rows);
    }
}

/// Filas de cada trozo, ya con los puntos de más.
const ROWS: usize = 48;
/// Puntos que merecen un hilo más.
const LANE: f32 = 1_600_000.0;

impl Canvas {
    /// Lo mismo en una imagen suelta.
    pub fn render(&mut self, scene: &Scene) -> Picture {
        let mut out = Picture::new(scene.size[0], scene.size[1]);
        self.render_to(scene, &mut out.px, |c| c);
        out
    }

    /// Llena `out`, que tiene un sitio por píxel. `make`: lo que se guarda de cada
    /// color.
    pub fn render_to<T: Copy + Send>(&mut self, scene: &Scene, out: &mut [T], make: impl Fn(Rgba) -> T + Sync) {
        let (soft, [w, h]) = (scene.soft.clamp(1, 4), scene.size);
        self.wide = 0.0;
        if w * h == 0 {
            return;
        }
        let view = View { zoom: scene.view.zoom * soft as f32, ..scene.view };
        let size = [w * soft, h * soft];
        let middle = size.map(|v| v as f32 / 2.0);
        let lens = view.lens(middle);
        let mut wide = 0.0f32;
        let mut placed: Vec<Placed> = Vec::with_capacity(scene.quads.len());
        for q in scene.quads {
            let (at, far) = lens.four(&q.at);
            wide = at[0].iter().fold(wide, |m, x| m.max((x - middle[0]).abs()));
            // Pegado a la cámara, o detrás de ella: no se ve.
            if q.look != Look::Empty && far.iter().all(|z| *z > FAR * -0.97) && let Some(art) = scene.textures.get(q.texture) {
                placed.extend(Placed::new(q, &at, art, size, self.light));
            }
        }
        self.wide = wide / view.zoom.max(0.01);
        // Primero las de delante: lo que tapan ya no hay que pintarlo.
        let mut order: Vec<u64> = placed.iter().zip(0u64..).map(|(p, i)| u64::from(!p.plot.front.max(0.0).to_bits()) << 32 | i).collect();
        order.sort_unstable();
        let order: Vec<([u16; 2], u32)> = order.into_iter().map(|k| (placed[k as u32 as usize].plot.rows, k as u32)).collect();
        let ready = sprites::ready(scene.sprites, scene.sheets, &lens, size);
        // Con poco que pintar, repartirlo cuesta más que hacerlo.
        let whole = (size[0] * size[1]) as f32;
        let work = placed.iter().map(|p| &p.plot).chain(ready.iter().map(|r| &r.plot)).map(|p| p.area().min(whole)).sum::<f32>();
        let lanes = 1 + (work / LANE) as usize;
        // Cada trozo, de un hilo: ninguno toca lo de otro.
        let (rows, over) = (ROWS.next_multiple_of(soft), self.over);
        let slates = Mutex::new(std::mem::take(&mut self.slates));
        let parts: Vec<_> = out.chunks_mut(rows / soft * w).map(Mutex::new).collect();
        crate::spread_over(lanes, parts.len(), |i| {
            let lock = |m: &Mutex<Vec<Slate>>| -> Option<Slate> { m.lock().unwrap_or_else(PoisonError::into_inner).pop() };
            let mut slate = lock(&slates).unwrap_or_default();
            let mut out = parts[i].lock().unwrap_or_else(PoisonError::into_inner);
            let (top, end) = (i * rows, (i * rows + rows).min(size[1]));
            slate.clear(size[0], top, end - top);
            let here = |r: [u16; 2]| usize::from(r[0]) < end && usize::from(r[1]) > top;
            for (_, which) in order.iter().filter(|t| here(t.0)) {
                placed[*which as usize].paint(&mut slate);
            }
            for r in ready.iter().filter(|r| here(r.plot.rows)) {
                r.paint(scene.sheets, &mut slate);
            }
            match soft {
                1 => slate.join::<1, T>(&mut out, over, &make),
                2 => slate.join::<2, T>(&mut out, over, &make),
                3 => slate.join::<3, T>(&mut out, over, &make),
                _ => slate.join::<4, T>(&mut out, over, &make),
            }
            slates.lock().unwrap_or_else(PoisonError::into_inner).push(slate);
        });
        self.slates = slates.into_inner().unwrap_or_else(PoisonError::into_inner);
    }
}

/// Luz del juego: más por arriba, menos por los lados y por debajo.
fn shade(q: &Quad) -> f32 {
    let [a, b, _, d] = q.corners();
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

    use crate::model::{Face, Model, Moves, Paint, Sheet};
    use crate::molang::{Names, Values};

    fn faces(m: &Model, sheet: &Sheet) -> Vec<Quad> {
        let (mut names, mut quads) = (Names::default(), Vec::new());
        Figure::new(m, sheet, Moves::new(m, &mut names).unwrap()).pose(&Values::default(), &|_| [[0.0; 3]; 2], [0, 0], &mut quads, &mut Vec::new());
        quads
    }

    fn render(quads: &[Quad], textures: &[&Picture], view: View, size: [usize; 2], soft: usize) -> Picture {
        Canvas::default().render(&Scene { quads, textures, sprites: &[], sheets: &[], view, size, soft })
    }

    /// El mismo dibujo sin ningún atajo: punto a punto y todas las caras.
    fn slow(quads: &[Quad], textures: &[&Picture], view: View, w: usize, h: usize) -> Vec<Rgba> {
        let eye = view.eye();
        let (mut out, mut nears) = (vec![[0; 4]; w * h], vec![0.0f64; w * h]);
        for q in quads {
            let c = q.corners().map(&eye).map(|[x, y, _, near]| [w as f64 / 2.0 + f64::from(x), h as f64 / 2.0 + f64::from(y), f64::from(near)]);
            let (light, art) = (if q.glow { 1.0 } else { shade(q) }, textures[q.texture]);
            let [u0, v0, u1, v1] = q.uv.map(f64::from);
            for (tri, uv) in [([0, 1, 2], [[u0, v0], [u1, v0], [u1, v1]]), ([0, 2, 3], [[u0, v0], [u1, v1], [u0, v1]])] {
                let p = tri.map(|i| c[i]);
                let area = (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[2][0] - p[0][0]) * (p[1][1] - p[0][1]);
                if area.abs() < 1e-3 {
                    continue;
                }
                let side = |i: usize| p.iter().fold([f64::MAX, f64::MIN], |[l, h], v| [l.min(v[i]), h.max(v[i])]);
                let ([x0, x1], [y0, y1]) = (side(0), side(1));
                for y in y0.max(0.0) as usize..(y1.max(0.0) as usize + 1).min(h) {
                    for x in x0.max(0.0) as usize..(x1.max(0.0) as usize + 1).min(w) {
                        let at = [x as f64 + 0.5, y as f64 + 0.5];
                        let part = |a: usize, b: usize| ((p[a][0] - at[0]) * (p[b][1] - at[1]) - (p[b][0] - at[0]) * (p[a][1] - at[1])) / area;
                        let k = [part(1, 2), part(2, 0), part(0, 1)];
                        let near = (0..3).map(|i| k[i] * p[i][2]).sum::<f64>();
                        if k.iter().any(|k| *k < 0.0) || near <= nears[y * w + x] {
                            continue;
                        }
                        let [u, v] = [0, 1].map(|j| (0..3).map(|i| k[i] * p[i][2] * uv[i][j]).sum::<f64>() / near);
                        let [r, g, b, a] = art.at(u.clamp(u0, u1 - 0.01) as usize, v.clamp(v0, v1 - 0.01) as usize);
                        if a > 0 {
                            let l = light + (1.0 - light) * (1.0 - f32::from(a) / 255.0);
                            out[y * w + x] = [(f32::from(r) * l) as u8, (f32::from(g) * l) as u8, (f32::from(b) * l) as u8, 255];
                            nears[y * w + x] = near;
                        }
                    }
                }
            }
        }
        out
    }

    /// Los atajos no cambian lo que se ve, desde ningún lado.
    #[test]
    fn it_looks_the_same_as_the_slow_way() {
        use crate::catalog::{self, Slot};
        use crate::stage::{Act, Skin, Stage};
        for (slot, id) in [(Slot::Pet, "pet-crow"), (Slot::Pet, "pet-blackdragon"), (Slot::Head, "head-kitsune"), (Slot::Body, "body-katana"), (Slot::Aura, "aura-shadow"), (Slot::Wings, "wings-angel")] {
            let mut stage = Stage::new(&Skin::default());
            stage.wear(slot, catalog::find(slot, id));
            stage.run(2.0, Act::Run.at(0.0).0);
            let (quads, art) = stage.scene();
            let art: Vec<&Picture> = art.iter().collect();
            assert!(quads.iter().any(|q| q.closed != 0), "{id}: nada cerrado");
            for (yaw, pitch) in [(0.0, 0.0), (47.0, 21.0), (163.0, -34.0), (270.0, 8.0)] {
                let view = View::around(&quads, yaw, pitch, 150.0, 150.0);
                let (fast, slow) = (render(&quads, &art, view, [161, 158], 1).px, slow(&quads, &art, view, 161, 158));
                let seen = slow.iter().filter(|c| c[3] > 0).count();
                let far = fast.iter().zip(&slow).filter(|(a, b)| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 6)).count();
                assert!(seen > 1500 && far * 100 < seen, "{id} a {yaw} y {pitch}: {far} distintos de {seen}");
            }
        }
    }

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
        let quads = faces(&m, &sheet);
        let look = |yaw: f32| {
            let p = render(&quads, &[&sheet.frames[0]], View { yaw, pitch: 0.0, center: [0.0, 4.0, 0.0], zoom: 2.0 }, [32, 32], 1);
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
        let quads = faces(&m, &sheet);
        // De estar arriba pasa a estar a un lado.
        assert!(quads.iter().flat_map(Quad::corners).all(|p| p[1].abs() < 1.01 && p[0].abs() > 8.9), "{:?}", quads[0].corners());
    }
}
