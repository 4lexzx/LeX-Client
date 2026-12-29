//! Carteles con transparencia y brillo: con ellos se ven las partículas.

use super::{Canvas, FAR, Quad, View};
use crate::model::{Picture, Rgba, V3};

/// Cómo se junta con lo que tiene detrás.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mix {
    /// O se ve o no se ve.
    Cut,
    /// Con transparencia.
    Soft,
    /// Suma luz.
    Glow,
}

/// Uno, ya colocado.
#[derive(Clone, Debug)]
pub struct Sprite {
    /// Arriba a la izquierda, arriba a la derecha, abajo a la derecha y abajo a
    /// la izquierda, como los cuadriláteros.
    pub corners: [V3; 4],
    /// Su dibujo en la hoja: de dónde a dónde, en píxeles.
    pub uv: [f32; 4],
    pub tint: [f32; 4],
    pub mix: Mix,
}

impl View {
    /// Hacia la derecha y hacia arriba de la pantalla, y hacia el fondo.
    pub fn axes(self) -> [V3; 3] {
        let ([sy, sp], [cy, cp]) = ([self.yaw, self.pitch].map(|a| a.to_radians().sin()), [self.yaw, self.pitch].map(|a| a.to_radians().cos()));
        [[-cy, 0.0, -sy], [sy * sp, cp, -cy * sp], [-sy * cp, sp, cy * cp]]
    }
}

/// Uno, listo para pintar. En cada punto de la imagen, lo cerca que está y su
/// sitio en el dibujo son planos: valor en el origen, por columna y por fila.
struct Ready {
    /// De qué fila a qué fila.
    rows: [f32; 2],
    near: [f32; 3],
    /// Píxel del dibujo, por lo cerca que está.
    u: [f32; 3],
    v: [f32; 3],
    /// Está igual de cerca por todas partes: casi todos, que miran de frente.
    flat: bool,
    /// Sus píxeles en la hoja: el primero y cuántos.
    from: [usize; 2],
    size: [f32; 2],
    /// De 0 a 256.
    tint: [u32; 4],
    mix: Mix,
}

impl Ready {
    /// `c`: arriba a la izquierda, arriba a la derecha y abajo a la derecha, ya en
    /// la imagen.
    fn new(s: &Sprite, c: [[f32; 3]; 4]) -> Option<Ready> {
        let (p, size) = ([c[0], c[1], c[2]], [s.uv[2] - s.uv[0], s.uv[3] - s.uv[1]]);
        let area = (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[2][0] - p[0][0]) * (p[1][1] - p[0][1]);
        if area.abs() < 1e-3 {
            return None;
        }
        // El peso de cada esquina también es un plano.
        let weight = |a: usize, b: usize| [(p[a][0] * p[b][1] - p[b][0] * p[a][1]) / area, (p[a][1] - p[b][1]) / area, (p[b][0] - p[a][0]) / area];
        let w = [weight(1, 2), weight(2, 0), weight(0, 1)];
        let plane = |v: [f32; 3]| -> [f32; 3] { std::array::from_fn(|k| w[0][k] * v[0] + w[1][k] * v[1] + w[2][k] * v[2]) };
        let (low, high) = c.iter().fold((f32::MAX, f32::MIN), |(l, h), c| (l.min(c[2]), h.max(c[2])));
        Some(Ready {
            rows: c.iter().fold([f32::MAX, f32::MIN], |[l, h], c| [l.min(c[1]), h.max(c[1])]),
            near: plane([p[0][2], p[1][2], p[2][2]]),
            u: plane([0.0, size[0] * p[1][2], size[0] * p[2][2]]),
            v: plane([0.0, 0.0, size[1] * p[2][2]]),
            flat: high - low < high * 1e-4,
            from: [s.uv[0] as usize, s.uv[1] as usize],
            size,
            tint: s.tint.map(|v| (v.clamp(0.0, 1.0) * 256.0) as u32),
            mix: s.mix,
        })
    }

    /// Cuántos puntos ocupa, más o menos.
    fn area(&self, w: f32, h: f32) -> f32 {
        let k = (self.u[1] * self.v[2] - self.u[2] * self.v[1]).abs() / (self.near[0] * self.near[0]).max(1e-6);
        (self.size[0] * self.size[1] / k.max(1e-9)).min(w * h)
    }

    /// La parte que cae en unas filas, de las que `top` es la primera.
    fn paint(&self, sheet: &Picture, w: usize, top: usize, color: &mut [Rgba], near: &[f32]) {
        let first = top.max(self.rows[0].max(0.0) as usize);
        let last = (top + color.len() / w).min(self.rows[1].max(0.0) as usize + 1);
        for y in first..last {
            let py = y as f32 + 0.5;
            let at = |p: [f32; 3]| [p[0] + p[2] * py, p[1]];
            let (n, u, v) = (at(self.near), at(self.u), at(self.v));
            // De qué columna a qué columna está dentro del dibujo.
            let (mut from, mut to) = (0.0f32, w as f32);
            let [wide, tall] = self.size;
            for [k, by] in [u, [n[0] * wide - u[0], n[1] * wide - u[1]], v, [n[0] * tall - v[0], n[1] * tall - v[1]]] {
                if by.abs() < 1e-9 {
                    if k < 0.0 {
                        to = from;
                    }
                } else if by > 0.0 {
                    from = from.max(-k / by);
                } else {
                    to = to.min(-k / by);
                }
            }
            let (a, b) = ((from - 0.5).ceil().max(0.0) as usize, (to - 0.5).ceil().clamp(0.0, w as f32) as usize);
            if a >= b {
                continue;
            }
            let row = (y - top) * w;
            let still = if self.flat { 1.0 / (n[0] + n[1] * (a + b) as f32 * 0.5) } else { 0.0 };
            for (x, (old, &before)) in (a..b).zip(color[row + a..row + b].iter_mut().zip(&near[row + a..row + b])) {
                let px = x as f32 + 0.5;
                let here = n[0] + n[1] * px;
                if here <= before {
                    continue;
                }
                let k = if self.flat { still } else { 1.0 / here };
                let (i, j) = (((u[0] + u[1] * px) * k).min(wide - 0.01) as usize, ((v[0] + v[1] * px) * k).min(tall - 0.01) as usize);
                let from = sheet.px[(self.from[1] + j) * sheet.w + self.from[0] + i];
                if from[3] > 0 {
                    self.blend(from, old);
                }
            }
        }
    }

    fn blend(&self, px: Rgba, old: &mut Rgba) {
        let mut a = (u32::from(px[3]) * self.tint[3] + 128) >> 8;
        if a == 0 || (self.mix == Mix::Cut && a < 128) {
            return;
        }
        if self.mix == Mix::Cut {
            a = 255;
        }
        let lit = |i: usize| (u32::from(px[i]) * self.tint[i] >> 8) * a;
        // La luz que se suma también tiene que verse donde no hay nada.
        let cover = if self.mix == Mix::Glow {
            let mut most = 0;
            for i in 0..3 {
                let v = (lit(i) + 127) / 255;
                most = most.max(v);
                old[i] = (u32::from(old[i]) + v).min(255) as u8;
            }
            most
        } else {
            for i in 0..3 {
                old[i] = ((lit(i) + u32::from(old[i]) * (255 - a) + 127) / 255) as u8;
            }
            a
        };
        old[3] += (((255 - u32::from(old[3])) * cover + 127) / 255) as u8;
    }
}

impl Canvas {
    /// Los cuadriláteros y, encima, las partículas con su hoja de dibujos.
    #[allow(clippy::too_many_arguments)]
    pub fn render_with(&mut self, quads: &[Quad], textures: &[&Picture], sprites: &[Sprite], sheet: &Picture, view: View, w: usize, h: usize, soft: usize) -> Picture {
        let mut out = self.render(quads, textures, view, w, h, soft);
        let ready = self.ready(sprites, View { zoom: view.zoom * soft as f32, ..view });
        // Las filas en las que hay alguna, enteras, y cuánto hay que pintar.
        let edge = |v: f32| (v.clamp(0.0, self.h as f32) as usize).div_ceil(soft).min(h);
        let (low, high) = ready.iter().fold((f32::MAX, f32::MIN), |(l, h), r| (l.min(r.rows[0]), h.max(r.rows[1])));
        let (first, last) = (edge(low).saturating_sub(1), edge(high + 1.0));
        if ready.is_empty() || first >= last || w == 0 {
            return out;
        }
        let work: f32 = ready.iter().map(|r| r.area(self.w as f32, self.h as f32)).sum();
        // En trozos de unas filas, repartidos si hay mucho: ninguno toca lo de otro.
        const ROWS: usize = 12;
        let wide = self.w * ROWS * soft;
        let skip = first * soft * self.w;
        let parts = self.color[skip..last * soft * self.w].chunks_mut(wide).zip(self.near[skip..].chunks(wide)).zip(out.px[first * w..last * w].chunks_mut(ROWS * w));
        let lanes = ((work / 200_000.0) as usize).clamp(1, std::thread::available_parallelism().map_or(1, |n| (n.get() / 2).clamp(1, 4)));
        let mut hands: Vec<Vec<_>> = (0..lanes).map(|_| Vec::new()).collect();
        for (i, part) in parts.enumerate() {
            hands[i % lanes].push((i, part));
        }
        let (ready, wide) = (&ready, self.w);
        let work = |parts: Vec<(usize, ((&mut [Rgba], &[f32]), &mut [Rgba]))>| {
            for (i, ((color, near), out)) in parts {
                let top = (first + i * ROWS) * soft;
                for r in ready {
                    r.paint(sheet, wide, top, color, near);
                }
                shrink(color, wide, out, soft);
            }
        };
        let mine = hands.pop().unwrap_or_default();
        std::thread::scope(|s| {
            for h in hands {
                s.spawn(|| work(h));
            }
            work(mine);
        });
        out
    }

    /// Los que se ven, del más lejano al más cercano.
    fn ready(&self, all: &[Sprite], view: View) -> Vec<Ready> {
        let eye = view.eye();
        let middle = [self.w as f32 / 2.0, self.h as f32 / 2.0];
        let mut order: Vec<(f32, Ready)> = all
            .iter()
            .filter(|s| s.tint[3] > 0.004)
            .filter_map(|s| {
                let c = s.corners.map(&eye);
                // Pegado a la cámara, o detrás de ella: no se ve.
                if c.iter().any(|c| c[2] < FAR * -0.97) {
                    return None;
                }
                Some((c.iter().map(|c| c[2]).sum::<f32>(), Ready::new(s, c.map(|[x, y, _, near]| [middle[0] + x, middle[1] + y, near]))?))
            })
            .collect();
        order.sort_by(|a, b| b.0.total_cmp(&a.0));
        order.into_iter().map(|o| o.1).collect()
    }
}

/// Junta los puntos de más en píxeles. Lo que hay en cada punto ya va
/// multiplicado por lo que tapa.
fn shrink(from: &[Rgba], wide: usize, out: &mut [Rgba], soft: usize) {
    let (all, w) = ((soft * soft) as u32, wide / soft);
    for (y, line) in out.chunks_mut(w).enumerate() {
        for (x, px) in line.iter_mut().enumerate() {
            let mut sum = [0u32; 4];
            for j in 0..soft {
                let at = (y * soft + j) * wide + x * soft;
                for c in &from[at..at + soft] {
                    for i in 0..4 {
                        sum[i] += u32::from(c[i]);
                    }
                }
            }
            if sum[3] > 0 {
                let c = |i: usize| (sum[i] * 255 / sum[3]).min(255) as u8;
                *px = [c(0), c(1), c(2), (sum[3] / all) as u8];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(mix: Mix, alpha: f32, back: bool) -> [u8; 4] {
        let mut sheet = Picture::new(4, 4);
        sheet.px.fill([200, 100, 0, 255]);
        let view = View { yaw: 0.0, pitch: 0.0, center: [0.0; 3], zoom: 1.0 };
        let [r, u, f] = view.axes();
        let at = |x: f32, y: f32, z: f32| std::array::from_fn(|i| r[i] * x + u[i] * y + f[i] * z);
        let s = Sprite { corners: [at(-8.0, 8.0, 0.0), at(8.0, 8.0, 0.0), at(8.0, -8.0, 0.0), at(-8.0, -8.0, 0.0)], uv: [0.0, 0.0, 4.0, 4.0], tint: [1.0, 1.0, 1.0, alpha], mix };
        let mut far = s.clone();
        far.corners = far.corners.map(|c| std::array::from_fn(|i| c[i] + f[i] * 3.0));
        far.tint = [0.0, 0.0, 1.0, 1.0];
        far.mix = Mix::Cut;
        let all = if back { vec![s, far] } else { vec![s] };
        Canvas::default().render_with(&[], &[], &all, &sheet, view, 9, 9, 2).at(4, 4)
    }

    /// Da igual en qué orden lleguen, y sobre la nada no se oscurecen.
    #[test]
    fn they_blend_with_what_is_behind() {
        let near = |a: [u8; 4], b: [u8; 4]| a.iter().zip(b).all(|(a, b)| a.abs_diff(b) < 4);
        assert!(near(one(Mix::Soft, 0.5, false), [200, 100, 0, 128]), "{:?}", one(Mix::Soft, 0.5, false));
        assert!(near(one(Mix::Cut, 0.4, false), [0; 4]));
        assert!(near(one(Mix::Cut, 1.0, true), [200, 100, 0, 255]));
        assert!(near(one(Mix::Glow, 1.0, false), [255, 127, 0, 200]), "{:?}", one(Mix::Glow, 1.0, false));
        // Azul detrás: se ve a través.
        let [r, g, _, a] = one(Mix::Soft, 0.5, true);
        assert!(near([r, g, 0, a], [100, 50, 0, 255]));
    }

    /// Un cuerpo las tapa si está delante, y no si está detrás.
    #[test]
    fn a_body_hides_what_is_behind_it() {
        let full = |c: [u8; 4]| {
            let mut p = Picture::new(4, 4);
            p.px.fill(c);
            p
        };
        let (sheet, blue) = (full([200, 100, 0, 255]), full([0, 0, 250, 255]));
        let view = View { yaw: 30.0, pitch: 12.0, center: [0.0; 3], zoom: 8.0 };
        let [r, u, f] = view.axes();
        let square = |z: f32| [[-8.0, 8.0], [8.0, 8.0], [8.0, -8.0], [-8.0, -8.0]].map(|[x, y]: [f32; 2]| -> V3 { std::array::from_fn(|i| r[i] * x + u[i] * y + f[i] * z) });
        for (z, seen) in [(3.0, [0, 0, 250, 255]), (-3.0, [200, 100, 0, 255])] {
            let body = Quad { corners: square(0.0), uv: [[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]], texture: 0, glow: true };
            let s = Sprite { corners: square(z), uv: [0.0, 0.0, 4.0, 4.0], tint: [1.0; 4], mix: Mix::Cut };
            let p = Canvas::default().render_with(&[body], &[&blue], &[s], &sheet, view, 9, 120, 2);
            assert_eq!([5, 60, 115].map(|y| p.at(4, y)), [seen; 3], "a {z}");
        }
    }
}
