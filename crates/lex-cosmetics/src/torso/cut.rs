//! El patrón de la ropa: cajas finas pegadas al cuerpo, a los brazos y, si es larga, a las
//! piernas. No hace nada por su cuenta: solo la mueve la tela al andar. Con peto puesto se
//! ensancha lo justo para ir por encima.

use super::emblems::{Art, GLOW};
use super::*;
use crate::craft::{P2, inside, near};

/// En qué parte de la prenda cae un punto. Los lados, 1 la izquierda y −1 la derecha.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum On {
    Front,
    Back,
    Side(f32),
    Sleeve(f32),
    Leg(f32),
}

/// Un punto de la tela: `u`, a lo ancho y hacia la derecha de quien lo mira, desde el centro
/// de esa parte; `y`, su altura.
pub struct Dot<'a> {
    pub on: On,
    pub u: f32,
    pub y: f32,
    pub s: &'a Spot,
}

/// Cómo está cortada.
#[derive(Clone, Copy)]
pub struct Cut {
    /// Medio ancho y medio fondo del cuerpo.
    pub half: P2,
    /// Hasta dónde baja el cuerpo; de ahí al bajo van los faldones.
    pub waist: f32,
    pub hem: f32,
    /// Lo que los faldones se abren por delante, a cada lado del centro.
    pub split: f32,
    /// Hasta dónde baja la manga (24, sin mangas) y su ancho.
    pub cuff: f32,
    pub sleeve: f32,
    /// Con pantalón: hasta dónde baja.
    pub legs: Option<f32>,
}
/// Ajustada y hasta la cintura.
pub const SLIM: Cut = Cut { half: [4.42, 2.42], waist: 11.9, hem: 11.9, split: 0.0, cuff: 12.7, sleeve: 4.74, legs: None };
/// Abrigo largo.
pub const LONG: Cut = Cut { half: [4.62, 2.66], waist: 12.4, hem: 4.4, split: 0.0, cuff: 12.9, sleeve: 5.0, legs: None };

/// Lo que vuelan los faldones.
const TAILS: Hang = Hang { links: 1, rest: 1.6, run: 25.0, fall: 3.0, swim: 5.0, low: 9.0, force: 80.0, brake: 9.0, quick: 12.0, wave: 0.55, aside: 0.9 };

/// Un color más oscuro o más claro.
pub fn shade(c: Rgba, k: f32) -> Rgba {
    [(f32::from(c[0]) * k) as u8, (f32::from(c[1]) * k) as u8, (f32::from(c[2]) * k) as u8, c[3]]
}

/// Los huesos del torso, sin reloj: para lo que se queda quieto.
pub fn still() -> Model {
    let mut m = Model::new();
    bones(&mut m);
    m
}
/// 1 con peto puesto.
pub fn armored() -> M {
    raw("(variable.lex_ar ?? 0)")
}
/// Lo que se ensancha con peto algo que mide `mine` para llegar a `goal`.
pub fn over(mine: f32, goal: f32) -> String {
    (1.0 + armored() * (goal / mine - 1.0)).to_string()
}

/// Corta y cose una prenda. Deja `lexPrenda`, que va con el cuerpo, `lexManga` con cada brazo
/// y `lexCuello`, que no se ensancha.
pub fn sew(c: Cut, f: fn(&Dot) -> Rgba) -> Model {
    let mut m = still();
    let [x, z] = c.half;
    let long = c.hem < c.waist - 0.5;
    if long {
        m.before = C.hang(TAILS, [M::N(0.0), M::N(0.0)]);
    }
    m.bone("lexCuello", "lexTorso", [0.0, 24.0, 0.0]);
    let b = m.bone("lexPrenda", "lexTorso", [0.0, 18.0, 0.0]);
    b.motion.scale = [over(x, 5.22), over(6.05, 7.12), over(z, 3.36)];
    // Con capa, lo de atrás queda debajo de ella.
    b.moves("", "", caped(armored() * -0.55, 0.0));
    let body = brush(move |s| {
        let [px, y, pz] = s.at;
        let (on, u) = match s.face {
            Face::North => (On::Front, px),
            Face::South => (On::Back, -px),
            Face::East => (On::Side(1.0), pz),
            Face::West => (On::Side(-1.0), -pz),
            _ if pz < 0.0 => (On::Front, px),
            _ => (On::Back, -px),
        };
        let c = f(&Dot { on, u, y, s });
        if s.face == Face::Down { shade(c, 0.35) } else { c }
    });
    b.cube([-x, c.waist, -z], [2.0 * x, 24.05 - c.waist, 2.0 * z], &body);
    // Mangas y pantalón: cajas que envuelven el brazo o la pierna.
    let around = move |on: On, center: f32| {
        brush(move |s| {
            let u = match s.face {
                Face::East => s.at[2],
                Face::West => -s.at[2],
                Face::South => center - s.at[0],
                _ => s.at[0] - center,
            };
            let c = f(&Dot { on, u, y: s.at[1], s });
            if s.face == Face::Down { shade(c, 0.3) } else { c }
        })
    };
    for (k, side) in SIDES {
        let w = c.sleeve;
        let low = c.cuff.min(18.0);
        let b = m.bone(&format!("lexManga{side}"), &format!("lexHombro{side}"), at(k, 6.0, low, 0.0));
        b.motion.scale = [over(w, 6.2), over(24.04 - low, 25.12 - low), over(w, 6.2)];
        if c.cuff < 23.9 {
            b.cube([k * 6.0 - w / 2.0, c.cuff, -w / 2.0], [w, 24.04 - c.cuff, w], &around(On::Sleeve(k), k * 6.0));
        }
        if let Some(low) = c.legs {
            let b = m.bone(&format!("lexPernera{side}"), if k > 0.0 { "leftLeg" } else { "rightLeg" }, at(k, 1.9, 12.0, 0.0));
            b.cube([k * 2.1 - 2.13, low, -2.24], [4.26, 12.05 - low, 4.48], &around(On::Leg(k), k * 2.1));
        }
    }
    if !long {
        return m;
    }
    // Los faldones: dos delante, uno a cada lado y dos atrás. Cada uno va con su pierna.
    let flap = |m: &mut Model, name: String, on: On, hinge: V3, wide: f32, turn: [M; 3]| {
        let b = m.bone(&name, "lexPrenda", hinge);
        let [rx, ry, rz] = turn;
        b.rotates(rx, ry, rz);
        // El bajo se queda a la misma altura.
        b.motion.scale[1] = over(7.12, 6.05);
        let paint = brush(move |s| {
            let (u, out) = match on {
                On::Front => (s.at[0], Face::North),
                On::Back => (-s.at[0], Face::South),
                On::Side(k) if k > 0.0 => (s.at[2], Face::East),
                _ => (-s.at[2], Face::West),
            };
            let c = f(&Dot { on, u, y: s.at[1], s });
            if s.face == out { c } else { shade(c, 0.5) }
        });
        let tall = hinge[1] - c.hem + 0.12;
        let size = if matches!(on, On::Side(_)) { [0.3, tall, wide] } else { [wide, tall, 0.3] };
        b.cube([hinge[0] - size[0] / 2.0, c.hem, hinge[2] - size[2] / 2.0], size, &paint);
    };
    let [swing, side_] = C.link(0);
    for (k, side) in SIDES {
        let wide = x - c.split;
        flap(&mut m, format!("lexFaldon{side}"), On::Front, at(k, c.split + wide / 2.0, c.waist, 0.16 - z), wide, [min(leg(k) * 0.92, 0.0) - 1.0 + low() * -20.0 - kick(1) * 7.0 + sin(life() * 61.0 + k * 50.0) * 0.6, M::N(0.0), M::N(-0.8 * k)]);
        flap(&mut m, format!("lexCostado{side}"), On::Side(k), at(k, x - 0.16, c.waist, 0.0), 2.0 * z, [M::N(0.0), M::N(0.0), (2.0 + abs(leg(k)) * 0.15 + kick(1) * 7.0 + sin(life() * 57.0) * 0.5) * -k]);
        flap(&mut m, format!("lexAtras{side}"), On::Back, at(k, x / 2.0, c.waist, z - 0.16), x, [max(swing.clone(), leg(k) * 0.92) + 0.5, M::N(0.0), &side_ * 0.4 - 0.8 * k]);
    }
    m
}

impl Dot<'_> {
    pub fn p(&self) -> P2 {
        [self.u, self.y]
    }
    /// En la cara de fuera del brazo o de la pierna.
    pub fn outer(&self) -> bool {
        match self.on {
            On::Sleeve(k) | On::Leg(k) => self.s.face == if k > 0.0 { Face::East } else { Face::West },
            _ => false,
        }
    }
    /// El tono de la tela, con sus arrugas: se juntan en el codo, la rodilla y la cintura, y
    /// por debajo de ella caen a lo largo.
    pub fn tone(&self, base: f32) -> f32 {
        let (u, y, s) = (self.u, self.y, self.s);
        let (seed, bend) = match self.on {
            On::Front => (3, 13.8),
            On::Back => (5, 13.8),
            On::Side(_) => (7, 13.8),
            On::Sleeve(k) => (if k > 0.0 { 11 } else { 13 }, 18.2),
            On::Leg(k) => (if k > 0.0 { 17 } else { 19 }, 6.4),
        };
        let wave = cloud(u * 0.5 + 9.0, y * 0.36, seed);
        let skirt = y < 12.0 && !matches!(self.on, On::Leg(_));
        let fold = if skirt {
            (u * 2.1 + wave * 5.0).sin() * ((12.6 - y) * 0.17).min(1.0)
        } else {
            (y * 2.2 + u * 0.9 + wave * 6.5).sin() * (0.3 + (-((y - bend) / 2.4).powi(2)).exp() * 0.75)
        };
        let crease = if fold > 0.66 { 0.05 } else if fold < -0.7 { -0.065 } else { fold * 0.035 };
        base + daylight(s.face) + crease + (wave - 0.5) * 0.07 + (chance(s.x, s.y, seed) - 0.5) * 0.03
    }
    pub fn cloth(&self, r: Ramp, base: f32) -> Rgba {
        r.at(self.tone(base))
    }
    /// Cuero: más brillo y arrugas más duras.
    pub fn hide(&self, r: Ramp, base: f32) -> Rgba {
        let t = self.tone(base) - base;
        let shine = (cloud(self.u * 0.9 + 4.0, self.y * 0.5, 23) - 0.62).max(0.0) * 0.9;
        r.at(base + t * 1.5 + shine)
    }
    /// A qué distancia queda de una línea.
    pub fn far(&self, line: &[P2]) -> f32 {
        near(line, self.p()).0
    }
    /// Sobre una costura de un píxel.
    pub fn seam(&self, line: &[P2]) -> bool {
        self.far(line) < 0.09
    }
    /// Un botón redondo: su tono, si cae dentro.
    pub fn button(&self, c: P2, r: f32) -> Option<f32> {
        let (dx, dy) = (self.u - c[0], self.y - c[1]);
        (dx.hypot(dy) < r).then(|| 0.62 + (dy - dx) / r * 0.24)
    }
    /// Un emblema de tamaño `k` centrado en `c`.
    pub fn art(&self, a: Art, c: P2, k: f32) -> Option<Rgba> {
        stamped(a, [((self.u - c[0]) / k).abs(), (self.y - c[1]) / k])
    }
    pub fn text(&self, word: &str, c: P2, px: f32) -> bool {
        lettered(word, c, px, self.p())
    }
    /// Letras con su reborde: 1 la letra y 2 el borde.
    pub fn patch(&self, word: &str, c: P2, px: f32, rim: f32) -> u8 {
        if self.text(word, c, px) {
            return 1;
        }
        let near = [[rim, 0.0], [-rim, 0.0], [0.0, rim], [0.0, -rim], [rim, rim], [-rim, rim], [rim, -rim], [-rim, -rim]];
        if near.iter().any(|d| lettered(word, c, px, [self.u + d[0], self.y + d[1]])) { 2 } else { 0 }
    }
}

/// El color de un emblema en un punto. El 0 es un hueco.
pub fn stamped(a: Art, p: P2) -> Option<Rgba> {
    let c = a.iter().rev().find(|(_, shape)| inside(shape, p))?.0;
    if c == 0 { None } else if c >= GLOW { Some(lit(c - GLOW)) } else { Some(rgb(c)) }
}

/// Letras y números de 5×7 puntos.
fn glyph(c: u8) -> [u8; 7] {
    match c {
        b'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        b'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        b'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        b'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        b'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        b'N' => [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
        b'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        b'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        b'0' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        b'1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        b'7' => [0x1F, 0x01, 0x02, 0x02, 0x04, 0x04, 0x04],
        b'-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
        _ => [0; 7],
    }
}
/// `p` cae en una letra de `word`, centrada en `c` y con puntos de lado `px`.
pub fn lettered(word: &str, c: P2, px: f32, p: P2) -> bool {
    let x = (p[0] - c[0]) / px + (word.len() as f32 * 6.0 - 1.0) / 2.0;
    let y = (c[1] - p[1]) / px + 3.5;
    if x < 0.0 || !(0.0..7.0).contains(&y) {
        return false;
    }
    let (i, j) = (x as usize / 6, x as usize % 6);
    j < 5 && word.as_bytes().get(i).is_some_and(|c| glyph(*c)[y as usize] >> (4 - j) & 1 == 1)
}

/// El cuello: el bajo va doblado sobre la espalda; el alto rodea la nuca y nace de la
/// espalda. `tall`, lo alto; `thick`, lo grueso.
pub fn collar(m: &mut Model, tall: f32, thick: f32, f: impl Fn(&Along) -> Rgba + Send + Sync + 'static) {
    let f = std::sync::Arc::new(f);
    let size = of(m, "lexPrenda").cubes[0].size;
    let (wide, z) = (size[0] - 1.1, size[2] / 2.0);
    let flat = |low: V3| {
        let f = f.clone();
        brush(move |s| {
            let (d, v) = (wide / 2.0 - s.at[0], ((s.at[1] - low[1]) / tall * 2.0 - 1.0).clamp(-1.0, 1.0));
            f(&Along { t: (d / wide).clamp(0.0, 1.0), d, v, spot: *s })
        })
    };
    if tall < 1.6 {
        let low = [0.0, 24.14 - tall, z];
        let paint = flat(low);
        of(m, "lexPrenda").cube([-wide / 2.0, low[1], z - 0.02], [wide, tall, 0.24], &paint);
        return;
    }
    let slope = flat([0.0, 22.5, z]);
    let b = of(m, "lexCuello");
    beam(b, [0.0, 22.5, z - 0.05], [0.0, 23.75, 4.5 + thick / 2.0], BACK, [wide, 0.2], 0.0, &slope);
    hoop(b, [0.0, 23.4 + tall / 2.0, 0.25], [4.66 + thick / 2.0, 0.0, 0.0], [0.0, 0.0, 4.5 + thick / 2.0], 12, [0.0, 0.5], [tall, thick], move |a| f(a));
}
/// Una pieza en relieve sobre la prenda, por delante (`z` hacia fuera desde la tela).
pub fn raised(b: &mut Bone, z: f32, c: P2, size: P2, thick: f32, paint: &Paint) {
    b.block([c[0], c[1], -z - thick / 2.0 + 0.02], [size[0], size[1], thick], paint).only(&[Face::North, Face::East, Face::West, Face::Up, Face::Down]);
}
/// Un cinturón que da la vuelta, con lo que pinte `f`.
pub fn sash(b: &mut Bone, c: Cut, y: f32, tall: f32, paint: &Paint) {
    let [x, z] = c.half.map(|v| v + 0.2);
    b.cube([-x, y - tall / 2.0, -z], [2.0 * x, tall, 2.0 * z], paint);
}
