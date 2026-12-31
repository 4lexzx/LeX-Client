//! El dibujo de las partículas: una sola hoja, pintada punto a punto por código.

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::sync::LazyLock;

use crate::auras::{glyph, loopy};
use crate::craft::{P2, add, inside, jagged, len, lerp, near, sub};
use crate::model::{Picture, Rgba};
use crate::paint::*;

/// Un dibujo, con todos sus fotogramas.
#[derive(Debug)]
pub struct Art {
    pub name: &'static str,
    pub w: usize,
    pub h: usize,
    pub frames: usize,
    draw: fn(&mut Px, usize),
}
macro_rules! arts {
    ($($name:ident $key:literal $w:literal x $h:literal x $n:literal $draw:expr;)*) => {
        $(pub static $name: Art = Art { name: $key, w: $w, h: $h, frames: $n, draw: $draw };)*
        pub static ALL: &[&Art] = &[$(&$name),*];
    };
}

/// La hoja entera y dónde está cada dibujo: columna y fila de su primer
/// fotograma; los demás van a su derecha.
pub struct Atlas {
    pub picture: Picture,
    pub places: HashMap<&'static str, [usize; 2]>,
}
pub static ATLAS: LazyLock<Atlas> = LazyLock::new(|| {
    const WIDE: usize = 1024;
    // De altos a bajos, en baldas; lo que no cabe en una fila va a la siguiente.
    let mut order: Vec<&Art> = ALL.to_vec();
    order.sort_by_key(|a| (std::cmp::Reverse(a.h), a.name));
    let mut places = HashMap::new();
    let mut shelves: Vec<[usize; 3]> = Vec::new();
    let mut tall = 0;
    for a in &order {
        let long = (a.w + 1) * a.frames;
        assert!(long <= WIDE + 1, "{} no cabe a lo ancho", a.name);
        let shelf = match shelves.iter().position(|s| s[2] >= a.h && WIDE + 1 - s[0] >= long) {
            Some(i) => i,
            None => {
                shelves.push([0, tall, a.h]);
                tall += a.h + 1;
                shelves.len() - 1
            }
        };
        places.insert(a.name, [shelves[shelf][0], shelves[shelf][1]]);
        shelves[shelf][0] += long;
    }
    let mut picture = Picture::new(WIDE, tall.next_multiple_of(16));
    for a in ALL {
        let [x, y] = places[a.name];
        for f in 0..a.frames {
            let p = a.frame(f);
            for j in 0..a.h {
                for i in 0..a.w {
                    picture.px[(y + j) * WIDE + x + f * (a.w + 1) + i] = p.px[j * a.w + i];
                }
            }
        }
    }
    Atlas { picture, places }
});

impl Art {
    pub fn frame(&self, f: usize) -> Picture {
        let mut p = Px { w: self.w as i32, h: self.h as i32, px: vec![CLEAR; self.w * self.h] };
        (self.draw)(&mut p, f);
        let mut out = Picture::new(self.w, self.h);
        out.px = p.px;
        out
    }
    /// Dónde está un fotograma en la hoja, y cuánto hay de uno a otro.
    pub fn at(&self, f: usize) -> [usize; 2] {
        let [x, y] = ATLAS.places[self.name];
        [x + f * self.step(), y]
    }
    pub fn step(&self) -> usize {
        self.w + 1
    }
}

/// Donde se dibuja uno.
struct Px {
    w: i32,
    h: i32,
    px: Vec<Rgba>,
}
impl Px {
    fn put(&mut self, x: i32, y: i32, c: Rgba) {
        if (0..self.w).contains(&x) && (0..self.h).contains(&y) && c[3] > 0 {
            self.px[(y * self.w + x) as usize] = c;
        }
    }
    fn get(&self, x: i32, y: i32) -> Rgba {
        if (0..self.w).contains(&x) && (0..self.h).contains(&y) { self.px[(y * self.w + x) as usize] } else { CLEAR }
    }
    /// Punto a punto, con el origen en el centro y la y hacia arriba.
    fn each(&mut self, f: impl Fn(P2) -> Rgba) {
        for y in 0..self.h {
            for x in 0..self.w {
                self.put(x, y, f([x as f32 + 0.5 - self.w as f32 / 2.0, self.h as f32 / 2.0 - y as f32 - 0.5]));
            }
        }
    }
    fn mirror(&mut self) {
        for row in self.px.chunks_mut(self.w as usize) {
            row.reverse();
        }
    }
    /// Un contorno por fuera.
    fn outline(&mut self, c: Rgba) {
        let old = Px { w: self.w, h: self.h, px: self.px.clone() };
        for y in 0..self.h {
            for x in 0..self.w {
                if old.get(x, y)[3] == 0 && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| old.get(x + d.0, y + d.1)[3] > 0) {
                    self.put(x, y, c);
                }
            }
        }
    }
    /// Un dibujo hecho con letras, desde esa esquina.
    fn rows(&mut self, x: i32, y: i32, rows: &[&str], colors: &[(char, u32)]) {
        for (j, r) in rows.iter().enumerate() {
            for (i, c) in r.chars().enumerate() {
                if let Some(k) = colors.iter().find(|k| k.0 == c) {
                    self.put(x + i as i32, y + j as i32, rgb(k.1));
                }
            }
        }
    }
    /// Se deshace a manchas: `gone` de 0 a 1.
    fn crumble(&mut self, gone: f32, seed: u32) {
        for y in 0..self.h {
            for x in 0..self.w {
                if cloud(x as f32 * 0.33, y as f32 * 0.33, seed) * 0.7 + chance(x, y, seed) * 0.3 < gone {
                    self.px[(y * self.w + x) as usize] = CLEAR;
                }
            }
        }
    }
}
fn faint(c: Rgba, alpha: f32) -> Rgba {
    [c[0], c[1], c[2], (alpha.clamp(0.0, 1.0) * 255.0) as u8]
}
fn grey(v: f32) -> Rgba {
    let v = (v.clamp(0.0, 1.0) * 255.0) as u8;
    [v, v, v, 255]
}
fn turned(p: P2, deg: f32) -> P2 {
    let (s, c) = deg.to_radians().sin_cos();
    [p[0] * c - p[1] * s, p[0] * s + p[1] * c]
}
fn angle(p: P2) -> f32 {
    (p[1].atan2(p[0]) / TAU).rem_euclid(1.0)
}

pub const SOUL: Ramp = Ramp([0x06363F, 0x0A6A74, 0x12A9AE, 0x45E6DA, 0xA9FFF3, 0xF4FFFD]);
const VOLT: Ramp = Ramp([0x0F2C8C, 0x1F56E0, 0x3E95FF, 0x82CDFF, 0xD2F2FF, 0xFFFFFF]);
const GORE: Ramp = Ramp([0x2A0205, 0x55060C, 0x8C0C15, 0xBE1620, 0xE8343A, 0xFF8A86]);
const ABYSS: Ramp = Ramp([0x12022A, 0x3A0A72, 0x7A1FD0, 0xB24BFF, 0xE3A6FF, 0xFFFFFF]);
const STONE: Ramp = Ramp([0x15161C, 0x292B34, 0x42454F, 0x60646F, 0x858A96, 0xB4B9C4]);
const GILT: Ramp = Ramp([0x6E3A08, 0xA8640E, 0xDC9018, 0xF7B830, 0xFFDC78, 0xFFF6D0]);
const OLD: Ramp = Ramp([0x241C14, 0x4A3E2E, 0x7C6C52, 0xAC9A78, 0xD9CAA4, 0xFFF8DE]);

arts! {
    DOT "punto" 2 x 2 x 1 |p, _| p.each(|_| [255; 4]);
    GLOW "halo" 16 x 16 x 1 |p, _| p.each(|q| { let r = len(q) / 8.0; faint([255; 4], ((1.0 - r).max(0.0).powf(1.5) * 6.0).ceil() / 6.0) });
    HALO "resplandor" 64 x 64 x 1 |p, _| p.each(|q| { let r = len(q) / 31.6; faint([255; 4], ((1.0 - r).max(0.0).powf(1.8) * 18.0).round() / 18.0) });
    MIST "niebla" 32 x 32 x 4 mist;
    FLARE "fogonazo" 41 x 41 x 4 flare;
    FLAME "llama" 12 x 16 x 8 |p, f| flame(p, f, FIRE);
    SOULFLAME "llama-alma" 12 x 16 x 8 |p, f| flame(p, f, SOUL);
    SMOKE "humo" 16 x 16 x 8 smoke_puff;
    STAR4 "destello" 9 x 9 x 4 twinkle;
    ARC "chispazo" 16 x 16 x 8 arc;
    BOLT "rayo" 32 x 112 x 6 bolt;
    DROP "gota" 6 x 8 x 1 |p, _| p.rows(0, 0, &["..bb..", "..wb..", ".wbbb.", ".wbbb.", "wbbbbd", "wbbbbd", ".bbbd.", "..dd.."], &[('b', 0x3F86EE), ('w', 0xCBEBFF), ('d', 0x1E4FB4)]);
    SPLASH "salpicadura" 36 x 26 x 7 splash;
    BUBBLE "burbuja" 9 x 9 x 4 bubble;
    SNOW "copo" 9 x 9 x 4 snow;
    GHOST "alma" 18 x 24 x 8 ghost;
    SPIRIT "espiritu" 38 x 54 x 6 spirit;
    MOTE "ender" 9 x 9 x 8 mote;
    NOTE "nota" 11 x 12 x 3 note;
    HEART "corazon" 13 x 12 x 4 heart;
    SKULL "calavera" 26 x 29 x 4 skull;
    COIN "moneda" 12 x 12 x 8 coin;
    BLOOD "sangre" 7 x 7 x 4 blood;
    SPLAT "mancha" 24 x 24 x 4 splat;
    PUDDLE "charco" 64 x 64 x 6 puddle;
    CRIT "critico" 11 x 11 x 4 crit;
    GLYPH "signo" 6 x 8 x 12 |p, f| { for y in 0..6 { for x in 0..4 { if glyph(f, x, y) { p.put(x + 1, y + 1, [255; 4]); } } } p.outline([0, 0, 0, 185]); };
    RING "onda" 63 x 63 x 8 ring;
    WAVE "sacudida" 111 x 111 x 8 wave;
    SLASH "tajo" 56 x 56 x 7 slash;
    CLAW "garras" 40 x 40 x 7 claw;
    BURST "impacto" 40 x 40 x 6 burst;
    BOOM "bola" 56 x 56 x 10 boom;
    SHARD "esquirla" 10 x 10 x 4 shard;
    SPIKE "pua" 18 x 44 x 15 spike;
    ROCK "piedra" 9 x 9 x 4 rock;
    TOMB "lapida" 34 x 40 x 8 tomb;
    AXE "hacha" 42 x 56 x 1 axe;
    ANVIL "yunque" 40 x 28 x 1 anvil;
    METEOR "meteorito" 34 x 34 x 4 meteor;
    HOLE "agujero" 63 x 63 x 8 hole;
    TORNADO "tornado" 58 x 70 x 8 tornado;
    PORTAL "portal" 79 x 79 x 8 portal;
    TENTACLE "tentaculo" 46 x 56 x 10 tentacle;
    TENTACLE_LEFT "tentaculo-izquierdo" 46 x 56 x 10 |p, f| { tentacle(p, f); p.mirror(); };
    FIREWORK "palmera" 79 x 79 x 8 firework;
    BLOCK "hielo" 42 x 56 x 6 block;
    REAPER "segador" 60 x 64 x 8 reaper;
    BEAM "luz" 24 x 64 x 4 beam;
    WINGS "alas" 56 x 36 x 4 wings;
    FIGURE "figura" 26 x 36 x 1 figure;
    GLITCH "error" 32 x 48 x 8 glitch;
    ROCKET "cohete" 8 x 16 x 2 rocket;
    ASH "ceniza" 4 x 4 x 4 |p, f| p.each(|q| if chance(q[0] as i32 + 9, q[1] as i32 + 9, f as u32 + 4) > 0.32 { grey(0.55 + chance(q[0] as i32, q[1] as i32, 6) * 0.45) } else { CLEAR });
    STAR "estrella" 13 x 13 x 6 star;
    DIZZY "mareo" 60 x 28 x 8 dizzy;
    HAND "mano" 30 x 38 x 6 hand;
    CRACK "grieta" 60 x 60 x 4 crack;
    WINDOW "ventana" 46 x 26 x 2 window;
    BITE "mordisco" 46 x 46 x 7 bite;
    INK "tinta" 56 x 56 x 7 ink;
    REAP "siega" 56 x 56 x 7 reap;
    FLAKE "cristal" 47 x 47 x 6 flake;
    HEX "hexagono" 47 x 47 x 6 hexagon;
    CROSS "cruz" 41 x 61 x 5 cross;
    PLUME "pluma" 9 x 15 x 4 plume;
    SPIRAL "espiral" 47 x 47 x 8 spiral;
    LAVA "lava" 28 x 28 x 4 lava;
    LEAF "hoja" 13 x 13 x 8 leaf;
    STROKE "brochazo" 44 x 20 x 4 stroke;
    SEAL "sello" 15 x 15 x 1 seal;
    WEB "telarana" 45 x 45 x 3 web;
    SPIDER "arana" 17 x 11 x 4 spider;
    GEAR "engranaje" 19 x 19 x 6 gear;
    CARD "carta" 11 x 15 x 16 card;
    SHURIKEN "estrella-ninja" 15 x 15 x 4 shuriken;
    PAPER "papelito" 5 x 5 x 4 paper;
}

/// Nace redonda, crece y se va deshaciendo por arriba.
fn flame(p: &mut Px, f: usize, r: Ramp) {
    let t = f as f32 / 7.0;
    p.each(|[x, y]| {
        let v = (y + 7.6) / 15.2;
        let (low, high) = (t * t * 0.42, 0.5 + 0.5 * (t * 2.6).min(1.0));
        let u = (v - low) / (high - low);
        if !(0.0..1.0).contains(&u) { return CLEAR; }
        let sway = (u * 5.0 + t * 8.0).sin() * 1.5 * u;
        let half = 4.9 * (1.0 - t * 0.5) * (u * 5.0).min(1.0).sqrt() * (1.0 - u).powf(0.75) * 1.35;
        let d = (x - sway).abs() / half.max(0.2);
        let n = cloud(x * 0.55 + 9.0, y * 0.5 - t * 6.0, 3);
        let heat = 1.2 - d * 0.92 - t * 0.5 + (n - 0.5) * 0.75;
        if heat < 0.16 { CLEAR } else { r.at((heat * 1.02).min(1.0)) }
    });
}
/// Bocanada: crece, y le salen agujeros.
fn smoke_puff(p: &mut Px, f: usize) {
    let t = f as f32 / 7.0;
    let r = 3.6 + t.sqrt() * 4.0;
    p.each(|q| {
        let lump = 0.8 + 0.32 * cloud((angle(q) * TAU).cos() * 1.6 + 4.0, (angle(q) * TAU).sin() * 1.6 + t * 1.5, 5);
        let d = len(q) / (r * lump);
        if d > 1.0 { return CLEAR; }
        let n = cloud(q[0] * 0.36 + 20.0, q[1] * 0.36 - t * 1.4, 8);
        if t > 0.3 && n * (1.35 - d * 0.6) < (t - 0.3) * 0.95 { return CLEAR; }
        let light = 0.7 + (q[1] - q[0]) * 0.035 - d * d * 0.24 + (n - 0.5) * 0.3;
        faint(grey((light * 7.0).round() / 7.0), 0.92 - t * 0.3)
    });
}
/// Nube grande y deshilachada; cada una con su forma.
fn mist(p: &mut Px, f: usize) {
    let s = f as u32 * 9 + 3;
    p.each(|q| {
        let a = angle(q) * TAU;
        let edge = 15.8 * (0.62 + 0.46 * cloud(a.cos() * 1.9 + 5.0, a.sin() * 1.9 + 5.0, s));
        let d = len(q) / edge;
        if d > 1.0 { return CLEAR; }
        let n = smoke(q[0] * 0.14 + 4.0, q[1] * 0.14 + 4.0, s + 1);
        let thick = (((1.0 - d).powf(0.42) * (0.5 + n * 1.2)) * 4.0).round() / 4.0;
        if thick < 0.2 { return CLEAR; }
        let light = 0.68 + (q[1] - q[0]) * 0.016 + (n - 0.5) * 0.7;
        faint(grey((light * 8.0).round() / 8.0), thick.min(1.0) * 0.94)
    });
}
/// Destello de choque: rayos largos y finos, y otros cortos en diagonal.
fn flare(p: &mut Px, f: usize) {
    let k = [0.74, 1.0, 0.7, 0.36][f];
    p.each(|q| {
        let (a, b) = (q[0].abs(), q[1].abs());
        let (long, thin, d) = (a.max(b) / (20.4 * k), a.min(b), len(q));
        let (far, off) = ((a + b) * 0.7071 / (12.0 * k), (a - b).abs() * 0.7071);
        let ray = long < 1.0 && thin < 2.3 * k * (1.0 - long).powf(0.8) + 0.12;
        let short = far < 1.0 && off < 1.8 * k * (1.0 - far).powf(0.8) + 0.12;
        match d / k {
            d if d < 5.0 => [255; 4],
            _ if ray && long < 0.62 || short && far < 0.6 => [255; 4],
            _ if ray || short => grey(0.84),
            d if d < 6.6 => grey(0.8),
            d if d < 9.0 => faint(grey(0.7), 0.5),
            _ => CLEAR,
        }
    });
}
fn twinkle(p: &mut Px, f: usize) {
    let long = [2.6, 4.6, 3.4, 1.4][f];
    p.each(|[x, y]| {
        let (a, b) = (x.abs(), y.abs());
        if a < 0.6 && b < 0.6 { return [255; 4]; }
        if a.min(b) < 0.6 && a.max(b) < long { return if a.max(b) < long * 0.5 { [255; 4] } else { grey(0.8) }; }
        if a.max(b) < 1.6 && long > 3.0 { grey(0.68) } else { CLEAR }
    });
}
fn arc(p: &mut Px, f: usize) {
    let s = f as u32 * 5 + 3;
    let a = f as f32 * 137.0;
    let (from, to) = (turned([7.2, 0.0], a), turned([-7.2, (chance(1, 1, s) - 0.5) * 6.0], a));
    let line = jagged(from, to, 3.6, 3, s);
    let fork = jagged(line[4], turned([5.0, 5.0], a + 60.0), 1.6, 2, s + 1);
    p.each(|q| {
        let d = near(&line, q).0.min(near(&fork, q).0 + 0.25);
        match d { d if d < 0.55 => [255; 4], d if d < 1.1 => VOLT.at(0.72), d if d < 1.7 => VOLT.at(0.36), _ => CLEAR }
    });
}
/// Un rayo entero, de arriba al suelo; su último momento, roto.
fn bolt(p: &mut Px, f: usize) {
    let (path, fat, broken) = [(0, 1.25, 0.0), (1, 1.5, 0.0), (1, 0.9, 0.0), (2, 1.3, 0.0), (2, 0.7, 0.3), (2, 0.4, 0.62)][f];
    let s = path * 11 + 5;
    let main = jagged([(chance(1, 2, s) - 0.5) * 10.0, 56.0], [0.0, -55.5], 9.5, 5, s);
    let twigs: Vec<Vec<P2>> = [5usize, 9, 13, 18, 22]
        .iter()
        .enumerate()
        .map(|(i, at)| {
            let from = main[*at];
            let side = if chance(i as i32, 5, s) > 0.5 { 1.0 } else { -1.0 };
            jagged(from, [(from[0] + side * (7.0 + chance(i as i32, 6, s) * 6.0)).clamp(-15.0, 15.0), from[1] - 11.0 - chance(i as i32, 7, s) * 12.0], 2.4, 3, s + i as u32)
        })
        .collect();
    p.each(|q| {
        let mut d = near(&main, q).0 / fat;
        for t in &twigs {
            let (far, at) = near(t, q);
            d = d.min(far / fat * (1.35 + at * 1.6));
        }
        if broken > 0.0 && cloud(q[0] * 0.3, q[1] * 0.16, 4) < broken { return CLEAR; }
        match d { d if d < 0.95 => [255; 4], d if d < 1.6 => VOLT.at(0.76), d if d < 2.3 => VOLT.at(0.5), d if d < 3.0 => VOLT.at(0.24), _ => CLEAR }
    });
}
/// Una corona de agua: chorros que se abren, cada uno con su gota, y el aro.
fn splash(p: &mut Px, f: usize) {
    let t = (f as f32 + 0.7) / 7.0;
    let up = (t.powf(0.7) * PI).sin();
    let half = 5.5 + t * 10.5;
    let jets: Vec<(Vec<P2>, f32)> = (-3i32..=3)
        .map(|i| {
            let k = i as f32 / 3.0;
            let tall = up * (19.0 - k * k * 8.0) * (0.72 + chance(i, 1, 5) * 0.4);
            let foot = [k * half * 0.74, -11.0];
            ((0..=6).map(|j| { let u = j as f32 / 6.0; [foot[0] + k * half * 0.42 * u * u, foot[1] + tall * u] }).collect(), tall)
        })
        .collect();
    let gone = ((t - 0.55) * 2.0).max(0.0);
    p.each(|q| {
        let flat = len([q[0] / half, (q[1] + 11.0) / (half * 0.16 + 0.6)]);
        let mut out = if flat < 1.0 && flat > 0.35 + t * 0.4 { if q[1] > -10.6 { rgb(0xBFE3FF) } else { rgb(0x3E86E8) } } else { CLEAR };
        for (line, tall) in &jets {
            let (d, at) = near(line, q);
            if *tall < 3.0 || at < gone { continue; }
            let tip = len(sub(q, line[6])) / 1.75;
            if tip < 1.0 { return if tip < 0.6 { [255; 4] } else { rgb(0xBFE3FF) }; }
            let fat = 2.3 - at * 1.35;
            if d < fat { out = if d < fat * 0.45 { rgb(0xDDF3FF) } else if q[0] < line[0][0] { rgb(0x8CC8FC) } else { rgb(0x3F86EC) }; }
        }
        out
    });
}
fn bubble(p: &mut Px, f: usize) {
    let r = [2.6, 3.4, 3.9, 4.3][f];
    p.each(|q| {
        let d = len(q);
        if f == 3 { return if d > 3.4 && d < 4.5 && (angle(q) * 10.0) as i32 % 2 == 0 { rgb(0xD8F1FF) } else { CLEAR }; }
        if d > r { CLEAR } else if d > r - 1.0 { rgb(0x9AD4FF) } else if q[0] < -0.4 && q[1] > 0.6 && d > r - 2.2 { [255; 4] } else { faint(rgb(0x6FB4F4), 0.24) }
    });
}
fn snow(p: &mut Px, f: usize) {
    const KINDS: [&[&str]; 4] = [
        &["....#....", ".#..#..#.", "..#.#.#..", "...#o#...", "####o####", "...#o#...", "..#.#.#..", ".#..#..#.", "....#...."],
        &["...#.#...", "....#....", "#...#...#", ".#.#o#.#.", "..##o##..", ".#.#o#.#.", "#...#...#", "....#....", "...#.#..."],
        &[".........", "....#....", "..#.#.#..", "...#o#...", ".###o###.", "...#o#...", "..#.#.#..", "....#....", "........."],
        &[".........", ".........", "....#....", "...#o#...", "..#ooo#..", "...#o#...", "....#....", ".........", "........."],
    ];
    p.rows(0, 0, KINDS[f], &[('#', 0xBFE6FF), ('o', 0xFFFFFF)]);
}
/// Un alma en pena: cara larga, boca abierta y la cola ondeando.
fn ghost(p: &mut Px, f: usize) {
    let t = f as f32 / 8.0 * TAU;
    p.each(|[x, y]| {
        let v = (11.0 - y) / 22.0;
        let sway = (v * 5.0 - t).sin() * 2.4 * v * v;
        let x = x - sway;
        let half = if v < 0.3 { 6.4 * (1.0 - ((0.3 - v) / 0.32).powi(2)).max(0.0).sqrt() } else { 6.4 * (1.0 - ((v - 0.3) / 0.72).powf(1.5)).max(0.0) };
        let frill = if v > 0.62 { ((x * 1.6 + t).sin() * 0.9).max(0.0) } else { 0.0 };
        let d = x.abs() / (half - frill).max(0.05);
        if v < 0.0 || half < 0.5 || d > 1.0 { return CLEAR; }
        // Ojos caídos y boca de grito.
        let e = [x.abs() - 2.7, y - 4.0 - (x.abs() - 2.7) * -0.45];
        let mouth = [x / 1.5, (y + 1.6) / 2.7];
        if e[0].abs() < 1.45 && e[1].abs() < 1.7 || len(mouth) < 1.0 { return rgb(if e[0].abs() < 0.6 && e[1].abs() < 0.6 { 0x0D5A60 } else { 0x02161A }); }
        let light = 0.98 - d * d * 0.36 - v * 0.42 + (cloud(x * 0.5, y * 0.5 + t, 4) - 0.5) * 0.16;
        faint(SOUL.at(if d > 0.8 { 0.55 } else { light }), 0.96 - v * 0.34)
    });
}
/// El alma entera: cara de grito, los brazos en alto y la cola deshecha.
fn spirit(p: &mut Px, f: usize) {
    let t = f as f32 / 6.0 * TAU;
    let arm = |s: f32| {
        let w = (t + s * 1.4).sin();
        [[s * 5.0, 7.0], [s * 12.0, 5.0 - w * 1.6], [s * 15.0, 13.0 + w * 2.2]]
    };
    let arms = [arm(-1.0), arm(1.0)];
    p.each(|[x, y]| {
        let v = (24.0 - y) / 50.0;
        let q = [x, y];
        let sway = (v * 6.0 - t).sin() * 3.6 * (v - 0.35).max(0.0) * 1.6;
        // Dedos largos, como garras.
        let claw = arms.iter().any(|l| (0..3).any(|i| { let k = i as f32 - 1.0; let root = add(l[2], [k * 1.7, 0.6]); near(&[root, add(root, turned([0.0, 6.6 - k.abs()], k * -17.0))], q).0 < 0.62 }));
        let (reach, along) = arms.iter().map(|l| near(l, q)).fold((99.0, 0.0), |m, d| if d.0 < m.0 { d } else { m });
        let sleeve = reach < 2.7 - along * 0.9;
        // Cara larga: ancha arriba y con la mandíbula caída.
        let c = [x - sway * 0.2, y - 15.0];
        let wide = 7.6 - (c[1] - 2.0).powi(2) * 0.055 - (-c[1] - 1.0).max(0.0) * 0.18;
        let face = c[1].abs() < 10.0 && c[0].abs() < wide;
        if face {
            let e = [c[0].abs() - 3.1, c[1] - 2.2];
            if len([e[0] / 2.1, (e[1] + e[0] * 0.5) / 2.7]) < 1.0 { return rgb(0x010E12); }
            if len([c[0] / 2.3, (c[1] + 5.0) / 3.7]) < 1.0 { return rgb(0x010E12); }
            // Pómulos hundidos.
            let hollow = len([e[0] + 0.6, (c[1] + 3.0) * 0.6]) < 1.5;
            return SOUL.at(if c[0].abs() > wide - 1.1 { 0.98 } else if hollow { 0.42 } else { 0.84 + c[1] * 0.018 - c[0] * 0.016 });
        }
        if claw { return SOUL.at(0.95); }
        let bx = x - sway;
        let half = if v < 0.42 { 4.0 + (v - 0.2) * 20.0 } else { 8.4 * (1.0 - ((v - 0.42) / 0.6).powf(1.2)).max(0.0) };
        let rag = if v > 0.55 { ((bx * 1.3 + t).sin() * 1.7).max(0.0) } else { 0.0 };
        let robe = v > 0.3 && bx.abs() < half - rag;
        if !(sleeve || robe) { return CLEAR; }
        let fold = (bx * 0.85 + (y * 0.2 + t).sin() * 1.4).sin() * 0.5 + 0.5;
        // Costillas marcadas en el pecho.
        let rib = robe && (0.36..0.6).contains(&v) && bx.abs() < 4.6 && bx.abs() > 0.7 && (y + bx.abs() * 0.5).rem_euclid(3.0) < 1.2;
        let rim = robe && !sleeve && bx.abs() > half - rag - 1.2;
        faint(SOUL.at(if rib { 0.16 } else if rim { 0.88 } else { 0.32 + fold * 0.3 + (y + 10.0) * 0.008 }), (1.14 - v * 0.82).clamp(0.2, 0.97))
    });
}
fn mote(p: &mut Px, f: usize) {
    let r = 4.2 * (1.0 - f as f32 / 8.5);
    p.each(|[x, y]| {
        let d = x.abs() + y.abs();
        if d > r + 0.2 { return CLEAR; }
        match r - d { a if a < 1.0 => rgb(0x5A12A8), a if a < 2.0 => rgb(0xB03CF5), a if a < 3.0 => rgb(0xE58CFF), _ => [255; 4] }
    });
}
fn note(p: &mut Px, f: usize) {
    const KINDS: [&[&str]; 3] = [
        &["....##.....", "....###....", "....#.##...", "....#..#...", "....#..#...", "....#......", ".####......", "#####......", "#####......", ".###......."],
        &["...########", "...########", "...#......#", "...#......#", "...#......#", "...#......#", ".###...####", "####..#####", "####..#####", ".##....###."],
        &["....###....", "...#..##...", "...#..##...", "...#.##....", "...###.....", "..###......", ".##.####...", ".#.##.##...", ".##.#.##...", "..#####....", "....#......", "..##......."],
    ];
    p.rows(0, 0, KINDS[f], &[('#', 0xFFFFFF)]);
    p.outline(rgb(0x1A1424));
}
/// Un corazón negro con la sangre dentro, que late.
fn heart(p: &mut Px, f: usize) {
    let beat = [0.0, 1.0, 0.45, 0.15][f];
    p.each(|[x, y]| {
        let (u, v) = (x / 5.4, (y + 0.6) / 5.2);
        let shape = (u * u + v * v - 0.62).powi(3) - u * u * v * v * v * 1.35;
        if shape > 0.0 { return CLEAR; }
        // Una grieta en zigzag de arriba abajo.
        let crack = (x - ((y * 1.6).sin().signum() * 0.7)).abs() < 0.62 && y < 3.6;
        if crack { return if beat > 0.4 { rgb(0xFFC2B8) } else { rgb(0x2A0208) }; }
        if u < -0.25 && u > -0.62 && v > 0.22 && v < 0.62 { return rgb(0xFF9DA0); }
        GORE.at(0.5 + beat * 0.28 + v * 0.22 - u * 0.14)
    });
    p.outline(rgb(0x12020A));
}
/// Calavera de frente, con mala cara: cuencas inclinadas, pómulos y dientes.
fn skull(p: &mut Px, f: usize) {
    let open = [0.0, 2.0, 3.6, 1.6][f];
    p.each(|[x, y]| {
        let (a, y) = (x.abs(), y - 1.5);
        let dome = (x / 11.4).powi(2) + ((y - 4.2) / 8.6).powi(2) < 1.0;
        let cheek = a < 10.2 - ((y + 1.6).abs() * 0.42) && (-6.0..1.0).contains(&y);
        let teeth = a < 6.2 && (-8.6..-3.0).contains(&y);
        let j = y + open;
        let jaw = a < 7.0 - (-10.6 - j).max(0.0) * 1.3 && (-13.0..-8.4).contains(&j) || a > 5.4 && a < 7.6 && (-10.6..-5.6).contains(&j);
        if dome || cheek || teeth {
            // Cuencas con el ceño fruncido; dentro, una brasa.
            let e = [a - 4.7, y - 0.8 - (a - 4.7) * 0.42];
            let far = len([e[0] / 3.3, e[1] / 2.8]);
            if far < 1.0 && y < 2.5 + (a - 4.7) * 0.5 { let c = len([e[0] + 0.3, e[1] + 0.5]); return rgb(if c < 0.9 { 0xDAFFFB } else if c < 1.7 { 0x24C4C2 } else { 0x060508 }); }
            if (-5.4..-1.6).contains(&y) && a < (-1.2 - y) * 0.62 + 0.2 { return rgb(0x0E090B); }
            if teeth && y < -5.4 {
                if y > -6.1 { return rgb(0x2A2019); }
                return if (a + 0.98).rem_euclid(1.96) < 0.62 { rgb(0x2A2019) } else { OLD.at(0.97) };
            }
            let crack = (x - 4.2 - (y * 1.4).sin() * 0.9).abs() < 0.55 && y > 6.4;
            if crack || !dome && a > 9.0 { return OLD.at(0.12); }
            // Luz de arriba a la izquierda.
            let light = 0.76 + (y - 2.0) * 0.024 - x * 0.02 + (cloud(x * 0.42, y * 0.42, 5) - 0.5) * 0.22 - if far < 1.4 { 0.2 } else { 0.0 };
            return OLD.at(light);
        }
        if jaw {
            if j > -10.4 && a < 5.2 { return if (a + 0.98).rem_euclid(1.96) < 0.62 { rgb(0x2A2019) } else { OLD.at(0.9) }; }
            return OLD.at(0.56 - x * 0.02 + (cloud(x * 0.5, y * 0.5, 8) - 0.5) * 0.18);
        }
        if a < 5.6 && y < -7.0 && j > -9.0 { rgb(0x0A0608) } else { CLEAR }
    });
    p.outline(rgb(0x100B0A));
}
fn coin(p: &mut Px, f: usize) {
    let c = (f as f32 / 8.0 * PI).cos();
    let half = (c.abs() * 5.0).max(1.0);
    p.each(|[x, y]| {
        let d = ((x / half).powi(2) + (y / 5.0).powi(2)).sqrt();
        if d > 1.02 { return CLEAR; }
        if half < 1.6 { return GOLD.at(0.5 + y * 0.05); }
        if d > 0.76 { return GOLD.at(if x + y < 0.0 { 0.28 } else { 0.86 }); }
        // Con una L acuñada.
        let u = x / half * 5.0 * c.signum();
        let mark = (u.abs() < 2.1) && (y.abs() < 2.6) && (u < -0.7 || y < -1.2);
        if mark { GOLD.at(0.95) } else { GOLD.at(0.5) }
    });
    p.outline(rgb(0x3A1D06));
}
fn blood(p: &mut Px, f: usize) {
    let r = [3.2, 2.5, 1.9, 1.4][f];
    let long = [1.1, 1.4, 1.0, 1.2][f];
    p.each(|[x, y]| {
        let d = len([x, y / long]);
        if d > r { CLEAR } else if x < -0.3 && y > 0.4 && d < r - 0.7 { rgb(0xFF8D88) } else { GORE.at(0.68 - d / r * 0.4 + y * 0.03) }
    });
}
/// Mancha: un borrón con brazos redondos y gotas sueltas.
fn splat(p: &mut Px, f: usize) {
    let s = f as u32 * 7 + 2;
    let arms: Vec<[f32; 3]> = (0..22)
        .map(|i| {
            let far = if i < 9 { 2.0 + chance(i, 2, s) * 3.6 } else { 5.5 + chance(i, 2, s) * 5.0 };
            let [x, y] = turned([far, 0.0], i as f32 * 163.0 + chance(i, 1, s) * 40.0);
            [x, y, if i < 9 { 2.0 + chance(i, 3, s) * 1.8 } else { 0.55 + chance(i, 3, s) * 1.15 }]
        })
        .collect();
    p.each(|q| {
        let d = arms.iter().map(|b| len(sub(q, [b[0], b[1]])) - b[2]).fold(len(q) - 4.4, f32::min);
        if d > 0.0 { return CLEAR; }
        let shine = arms.iter().any(|b| b[2] > 1.5 && len(sub(q, [b[0] - b[2] * 0.35, b[1] + b[2] * 0.4])) < b[2] * 0.26);
        if shine { rgb(0xFF8E88) } else if d > -0.9 { GORE.at(0.3) } else { GORE.at(0.56 + (cloud(q[0] * 0.4, q[1] * 0.4, s) - 0.5) * 0.4) }
    });
}
/// Un charco que se extiende: borde oscuro y brillos mojados.
fn puddle(p: &mut Px, f: usize) {
    let grown = [0.22, 0.45, 0.66, 0.83, 0.94, 1.0][f];
    p.each(|q| {
        let a = angle(q) * TAU;
        let edge = 30.5 * grown * (0.66 + 0.36 * cloud(a.cos() * 1.9 + 6.0, a.sin() * 1.9 + 6.0, 9) + 0.05 * (a * 5.0).sin());
        let d = edge - len(q);
        if d < 0.0 { return CLEAR; }
        if d < 1.4 { return grey(0.24); }
        if d < 2.8 { return grey(0.88); }
        let wet = smoke(q[0] * 0.1 + 3.0, q[1] * 0.17 + 7.0, 21);
        if wet > 0.62 && (q[0] + q[1] * 0.6).rem_euclid(9.0) < 4.5 { grey(if wet > 0.68 { 1.0 } else { 0.92 }) } else { grey(((0.6 + (cloud(q[0] * 0.12, q[1] * 0.12, 4) - 0.5) * 0.5) * 8.0).round() / 8.0) }
    });
}
fn crit(p: &mut Px, f: usize) {
    let long = [5.4, 4.6, 3.7, 2.7][f];
    p.each(|[x, y]| {
        let (a, b) = (x.abs(), y.abs());
        // Cuatro puntas en diagonal y cuatro cortas rectas.
        let diagonal = (a - b).abs() < 0.9 && a.max(b) < long;
        let straight = a.min(b) < 0.6 && a.max(b) < long * 0.72;
        if a.max(b) < [1.2, 1.2, 1.2, 0.6][f] { [255; 4] } else if diagonal { FIRE.at(0.98 - a / long * 0.42) } else if straight { rgb(0xFFE9A0) } else { CLEAR }
    });
}
/// Un aro que se abre, siempre con el mismo grueso de píxel.
fn ring(p: &mut Px, f: usize) {
    let t = f as f32 / 7.0;
    let r = 6.0 + 24.5 * (1.0 - (1.0 - t).powi(2));
    let thick = 3.4 * (1.0 - t * 0.62);
    p.each(|q| {
        let d = len(q);
        let n = loopy(d * 0.3 + t * 3.0, angle(q) * 22.0, 22, 5);
        if (r - thick..r).contains(&d) { faint([255; 4], if t > 0.7 { 0.85 } else { 1.0 }) } else if (r - thick * 2.4..r).contains(&d) && n > 0.42 + t * 0.3 { faint(grey(0.86), 0.6 - t * 0.3) } else { CLEAR }
    });
}
/// Sacudida por el suelo: el frente brillante y, detrás, las estrías que deja.
fn wave(p: &mut Px, f: usize) {
    let t = f as f32 / 7.0;
    let r = 13.0 + 42.0 * (1.0 - (1.0 - t).powi(2));
    let thick = 5.0 * (1.0 - t * 0.66);
    p.each(|q| {
        let (d, a) = (len(q), angle(q));
        let bump = r + (loopy(3.5, a * 26.0, 26, 8) - 0.5) * (2.0 + t * 4.0) - 2.0;
        if d > bump { return CLEAR; }
        if d > bump - thick { return faint([255; 4], if t > 0.7 { 0.88 } else { 1.0 }); }
        // Estrías hacia dentro, cada una de su largo.
        let long = (6.0 + 22.0 * loopy(9.5, a * 64.0, 64, 5).powi(2)) * (0.5 + t * 0.7);
        let back = (bump - thick - d) / long;
        if back > 1.0 { return CLEAR; }
        faint(grey(0.95 - back * 0.4), ((1.0 - back) * (0.75 - t * 0.45) * 6.0).ceil() / 6.0)
    });
}
/// Un tajo en media luna que cruza por el centro: entra, engorda y se va por la
/// punta. `coat`: qué lleva en cada sitio, de 0 en el filo a 1 por dentro, con la vuelta,
/// la distancia y el momento.
fn cut(p: &mut Px, f: usize, coat: impl Fn(f32, f32, f32, f32) -> Rgba) {
    let t = f as f32 / 6.0;
    let (head, tail) = (-47.0 + 97.0 * ((t + 0.12) * 1.9).min(1.0), -47.0 + 90.0 * ((t - 0.3) * 1.42).clamp(0.0, 1.0));
    p.each(|q| {
        let c = sub(q, [-28.0, 0.0]);
        let (d, a) = (len(c), -c[1].atan2(c[0]).to_degrees());
        let along = (a - tail) / (head - tail).max(1.0);
        if !(0.0..1.0).contains(&along) { return CLEAR; }
        // Gordo hacia la cabeza y afilado en la cola.
        let fat = 12.5 * (along * PI * 0.96).sin().max(0.0).powf(0.75) * (1.0 - (a / 49.0).powi(2)).max(0.0).sqrt() * (1.0 - t * 0.35);
        let u = (38.0 - d) / fat.max(0.01);
        if !(0.0..1.0).contains(&u) { return CLEAR; }
        coat(u, a, d, t)
    });
}
fn slash(p: &mut Px, f: usize) {
    cut(p, f, |u, a, d, t| {
        if u > 0.6 && cloud(a * 0.14, d * 0.5, 3) < 0.4 + t * 0.3 { return CLEAR; }
        match u { u if u < 0.34 => [255; 4], u if u < 0.58 => rgb(0xD5F1FF), u if u < 0.8 => rgb(0x86C8FF), _ => rgb(0x3D78E8) }
    });
}
/// Una pincelada: tinta negra con el filo rojo, que se seca por detrás.
fn ink(p: &mut Px, f: usize) {
    cut(p, f, |u, a, d, t| {
        let hair = chance((d * 1.4) as i32, 2, 61) * 0.7 + cloud(a * 0.2, d * 0.9, 6) * 0.45;
        if u > 0.3 && hair < 0.12 + u * 0.3 + t * 0.35 { return CLEAR; }
        match u { u if u < 0.1 => rgb(0xFFE2D4), u if u < 0.26 => rgb(0xF2382C), u if u < 0.4 => rgb(0x9A1016), _ => rgb(if hair > 0.8 { 0x2E1A1E } else { 0x0C0608 }) }
    });
}
/// La siega: el filo de una guadaña con almas colgando.
fn reap(p: &mut Px, f: usize) {
    cut(p, f, |u, a, d, t| {
        let wisp = cloud(a * 0.17, d * 0.32 + t * 3.0, 9);
        if u > 0.42 && wisp < 0.3 + u * 0.22 + t * 0.28 { return CLEAR; }
        match u { u if u < 0.2 => rgb(0xF4FFE8), u if u < 0.42 => rgb(0x98FF9A), u if u < 0.7 => rgb(0x26D266), _ => rgb(0x0C6E3C) }
    });
}
/// Dos filas de colmillos que se cierran, con el fuego detrás.
fn bite(p: &mut Px, f: usize) {
    let gap = [17.0, 13.0, 6.0, -1.0, -2.0, -2.0, -2.0][f];
    let hot = [0.35, 0.7, 1.0, 1.0, 0.85, 0.6, 0.4][f];
    p.each(|[x, y]| {
        for (k, shift) in [(1.0f32, 0.0), (-1.0, 4.2)] {
            let v = y * k - gap;
            // Los dientes: los de los lados son los colmillos.
            for i in -2i32..=2 {
                let at = i as f32 * 8.4 + shift;
                if at.abs() > 19.0 { continue; }
                let long = if i.abs() == 1 { 16.5 } else { 12.0 } - at.abs() * 0.12;
                let u = (v + 4.0) / long;
                if !(0.0..1.0).contains(&u) { continue; }
                let half = 3.9 * u.powf(0.75);
                let off = x - at - (1.0 - u).powi(2) * at.signum() * -1.6;
                if off.abs() < half {
                    return if off.abs() > half - 0.9 { rgb(0x3E2A1C) } else { OLD.at(0.98 - u * 0.36 - if off > half * 0.3 { 0.24 } else { 0.0 }) };
                }
            }
            // El fuego de las encías.
            let base = v - 7.0;
            if base > 0.0 && x.abs() < 21.0 - base * 0.5 {
                let n = loopy(x * 0.32 + 9.0, v * 0.3 - f as f32 * 1.4, 7, 3) - base * 0.035 + (hot - 1.0) * 0.5;
                if n > 0.3 { return FIRE.glow((0.3 + n * 0.75).min(0.98)); }
            }
        }
        // El golpe, al cerrarse.
        if f == 3 && y.abs() < 1.6 - x.abs() * 0.05 { return [255; 4]; }
        CLEAR
    });
    if f > 4 { p.crumble((f as f32 - 4.0) * 0.32, 12); }
}
/// Un copo de cristal: crece brazo a brazo y se parte.
fn flake(p: &mut Px, f: usize) {
    let size = [8.0, 15.0, 20.5, 22.6, 22.6, 22.6][f];
    p.each(|q| {
        let l = len(q);
        let turn = (q[1].atan2(q[0]) + PI / 2.0 + PI / 6.0).rem_euclid(PI / 3.0) - PI / 6.0;
        let (along, across) = (l * turn.cos(), (l * turn.sin()).abs());
        if along > size { return CLEAR; }
        // Tres ramas por brazo, y un hexágono en medio.
        let twig = [(8.0, 5.0), (15.0, 5.4)].iter().map(|(from, most)| if along > *from && across < *most * (size / 22.6) { (along - from - across * 1.1).abs() } else { 9.0 }).fold(9.0f32, f32::min);
        let d = (across - 0.4).min(twig - 0.1).min((along - 4.6).abs());
        match d { d if d < 0.4 => rgb(0xFFFFFF), d if d < 1.0 => rgb(0xAEE4FF), d if d < 1.8 => rgb(0x4FA8F0), d if d < 2.3 => rgb(0x2766C4), _ => CLEAR }
    });
    if f > 3 { p.crumble((f as f32 - 3.0) * 0.36, 5); }
}
/// Un hexágono de panal que se abre, del cian al violeta.
fn hexagon(p: &mut Px, f: usize) {
    let t = f as f32 / 5.0;
    let size = [9.0, 16.0, 20.5, 22.3, 22.8, 23.0][f];
    let far = |q: P2| (q[0].abs() * 0.866 + q[1].abs() * 0.5).max(q[1].abs());
    p.each(|q| {
        let h = far(q);
        if h > size { return CLEAR; }
        let color = mix(rgb(0x22E6FF), rgb(0xC23CFF), (0.5 + q[0] / 46.0 - q[1] / 60.0).clamp(0.0, 1.0));
        let rim = size - h;
        let fat = 3.4 - t * 2.2;
        if rim < fat { return if rim < fat * 0.45 { [255; 4] } else { color }; }
        // Las celdas de dentro, que se apagan desde el centro.
        let s = 7.4;
        let (u, v) = (q[0] / (s * 1.732), q[1] / (s * 1.5));
        let cells = [[u.round(), v.round()], [(u - 0.5).round() + 0.5, (v - 0.5).round() + 0.5]];
        let near = cells.map(|c| far([(q[1] - c[1] * s * 1.5 * 2.0 / 2.0) * 1.0, (q[0] - c[0] * s * 1.732)]));
        let d = near[0].min(near[1]);
        if h / size > t * 1.25 && d > s * 0.62 { faint(color, 0.9) } else { CLEAR }
    });
    if f > 3 { p.crumble((f as f32 - 3.0) * 0.36, 8); }
}
/// Una cruz de luz que se afina hasta apagarse.
fn cross(p: &mut Px, f: usize) {
    let k = [0.7, 1.0, 0.72, 0.42, 0.18][f];
    p.each(|[x, y]| {
        let up = 1.0 - (y - 4.0).abs() / if y > 4.0 { 25.0 } else { 33.0 };
        let side = 1.0 - x.abs() / 19.5;
        // Cada brazo, hasta donde aún tiene algo de ancho.
        let ray = |off: f32, wide: f32, left: f32| match wide * k * left.max(0.0).powf(0.8) { w if w > 0.45 => off.abs() / w, _ => 9.0 };
        let v = ray(x, 5.2, up).min(ray(y - 9.0, 4.4, side));
        match v { v if v < 0.42 => [255; 4], v if v < 0.7 => rgb(0xFFF3B0), v if v < 1.0 => rgb(0xFFC63A), v if v < 1.3 => faint(rgb(0xE88A10), 0.7), _ => CLEAR }
    });
}
/// Una pluma blanca, en cuatro posturas.
fn plume(p: &mut Px, f: usize) {
    let lean = [0.0, 14.0, -12.0, 6.0][f];
    let thin = [1.0, 0.72, 0.9, 0.46][f];
    p.each(|q| {
        let [x, y] = turned(q, lean);
        let v = (y + 6.6) / 13.2;
        if !(0.0..1.0).contains(&v) { return CLEAR; }
        let x = x - (v * PI).sin() * 0.9 + 0.4;
        let half = 3.3 * thin * (v * 1.04).min(1.0).powf(0.6) * (1.0 - v.powi(4)).max(0.0).sqrt();
        if x.abs() < 0.55 && v < 0.9 { return rgb(0xE0A83A); }
        if v < 0.16 || x.abs() > half { return CLEAR; }
        rgb(if (y * 0.9 + x.abs()).rem_euclid(3.0) < 0.8 { 0xB9BED6 } else if x < 0.0 { 0xFFFFFF } else { 0xE4E7F3 })
    });
}
/// Una galaxia que se abre, gira y se vacía.
fn spiral(p: &mut Px, f: usize) {
    let t = f as f32 / 8.0;
    let size = [8.0, 15.0, 20.0, 22.5, 23.0, 23.2, 23.2, 23.2][f];
    let hollow = ((t - 0.5) * 2.2).max(0.0) * 21.0;
    p.each(|q| {
        let (d, a) = (len(q), angle(q));
        if d > size || d < hollow { return CLEAR; }
        let k = d / size;
        if k < 0.16 { return [255; 4]; }
        let arm = (a * 2.0 + d * 0.052 - t * 1.6).rem_euclid(1.0);
        let n = cloud(q[0] * 0.4 + 11.0, q[1] * 0.4 + 7.0, 21);
        let fat = 0.62 - k * 0.3;
        if arm > fat { return if chance((q[0] + 40.0) as i32, (q[1] + 40.0) as i32, 14) > 0.95 { rgb(0xE8E0FF) } else if k < 0.3 { rgb(0x5B2AB8) } else { CLEAR }; }
        let heat = 1.1 - k * 0.95 + (n - 0.5) * 0.5 - (arm / fat - 0.35).abs() * 0.3;
        rgb(match heat { h if h > 0.86 => 0xFFF0FA, h if h > 0.66 => 0xFF9AD6, h if h > 0.46 => 0xD04CE0, h if h > 0.28 => 0x7A38E8, _ => 0x3424A8 })
    });
}
/// Un charco de lava: al rojo por las grietas y con costra.
fn lava(p: &mut Px, f: usize) {
    let s = f as u32 * 17 + 3;
    p.each(|q| {
        let (d, a) = (len(q), angle(q));
        let edge = 8.6 + loopy(0.5, a * 9.0, 9, s) * 5.2;
        if d > edge { return CLEAR; }
        let n = (cloud(q[0] * 0.42 + f as f32 * 9.0 + 30.0, q[1] * 0.42 + 30.0, s) - 0.5).abs();
        match n {
            n if n < 0.05 => rgb(0xFFF0A0),
            n if n < 0.1 => rgb(0xFFB02E),
            n if n < 0.15 => rgb(0xF2620E),
            _ if d > edge * 0.84 => rgb(0xB8320A),
            n => rgb(if n > 0.3 { 0x1D0F0D } else { 0x36190F }),
        }
    });
}
/// Una hoja de arce que cae dando vueltas: de frente, de canto y del revés. En gris, que el
/// color lo pone quien la suelta.
fn leaf(p: &mut Px, f: usize) {
    let a = f as f32 / 8.0 * TAU;
    let thin = a.cos().abs().max(0.24);
    let half: [P2; 10] = [[0.0, 6.0], [1.0, 3.4], [2.7, 4.3], [2.5, 2.0], [5.8, 2.6], [3.9, 0.3], [4.8, -1.4], [1.6, -1.5], [0.6, -2.2], [0.6, -5.8]];
    let shape: Vec<P2> = half.iter().copied().chain(half.iter().rev().map(|p| [-p[0], p[1]])).collect();
    p.each(|q| {
        let [x, y] = turned(q, a.sin() * 26.0);
        let x = x / thin;
        if !inside(&shape, [x, y]) { return CLEAR; }
        let vein = x.abs() < 0.6 || (y - x.abs() * 0.5).abs() < 0.5;
        grey(if vein { 0.6 } else if a.cos() < 0.0 { 0.76 } else { 1.0 })
    });
}
/// Un brochazo de tinta que se queda sin ella al final.
fn stroke(p: &mut Px, f: usize) {
    let s = f as u32 * 7 + 1;
    let way = if f % 2 == 0 { 1.0 } else { -1.0 };
    p.each(|[x, y]| {
        let u = (x + 22.0) / 44.0;
        let bow = ((u * PI).sin() - 0.6) * 3.4 * way;
        let half = 6.2 * (1.0 - u * 0.5) * (u * 9.0).min(1.0).sqrt();
        if (y - bow).abs() > half { return CLEAR; }
        // Cada pelo del pincel llega hasta donde llega.
        let hair = chance((y - bow + 40.0).floor() as i32, 3, s);
        if u > 0.4 + hair * 0.6 || (u > 0.45 && chance(x as i32 / 3 + 30, y as i32 + 30, s) < (u - 0.45) * 0.9) { return CLEAR; }
        rgb(if hair > 0.82 { 0x34343F } else { 0x101016 })
    });
}
/// El sello del que lo firma: fuego, en blanco sobre rojo.
fn seal(p: &mut Px, _: usize) {
    p.each(|[x, y]| if x.abs().max(y.abs()) > 7.2 || (x.abs() + y.abs() > 13.6) { CLEAR } else if x.abs().max(y.abs()) > 5.6 && x.abs().max(y.abs()) < 6.6 { rgb(0xFFE9DC) } else { rgb(0xC4161F) });
    p.rows(3, 3, &["....#....", "....#...#", ".#..#..#.", ".#..#.#..", "#...#....", "...#.#...", "...#.#...", "..#...#..", ".#.....#."], &[('#', 0xFFF4EA)]);
}
/// Una telaraña que se teje: nueve radios y los hilos de uno a otro.
fn web(p: &mut Px, f: usize) {
    let size = [9.0, 16.0, 22.0][f];
    p.each(|q| {
        let (d, a) = (len(q), angle(q) * 9.0);
        let arm = a.fract();
        let across = arm.min(1.0 - arm) * TAU / 9.0 * d;
        if d > size * (0.84 + 0.16 * chance(a.round() as i32 % 9, 4, 8)) { return CLEAR; }
        // Entre radio y radio, los hilos cuelgan hacia dentro.
        let ring = d / (1.0 - 0.17 * (arm * PI).sin()) / 4.3;
        if across < 0.55 || (ring.fract() < 0.24 && ring > 0.8) { faint([236, 240, 248, 255], 0.94) } else { CLEAR }
    });
}
/// Una araña que anda, vista de cara.
fn spider(p: &mut Px, f: usize) {
    let go = [0.0, 1.0, 0.0, -1.0][f];
    let legs: Vec<Vec<P2>> = (0..8)
        .map(|i| {
            let (k, s) = (if i < 4 { 1.0 } else { -1.0 }, (i % 4) as f32 - 1.5);
            let lift = if i % 2 == 0 { go } else { -go };
            vec![[k * 1.6, 0.6], [k * (4.6 + s * 0.7), 3.6 + lift * 0.8 - s.abs() * 0.7], [k * (6.2 + s * 1.3), -4.6 + lift.max(0.0)]]
        })
        .collect();
    p.each(|q| {
        let body = len([q[0] / 1.25, q[1] - 0.6]);
        if body < 2.5 {
            let eye = (q[0].abs() - 1.0).abs() < 0.6 && (q[1] - 0.4).abs() < 0.6;
            return rgb(if eye { 0xFF2A2A } else if body < 1.4 && q[1] > 1.4 { 0x4A3E5A } else { 0x16101E });
        }
        if legs.iter().any(|l| near(l, q).0 < 0.5) { rgb(0x241A30) } else { CLEAR }
    });
}
/// Una rueda dentada de latón.
fn gear(p: &mut Px, f: usize) {
    const BRASS: Ramp = Ramp([0x3A220C, 0x6B4216, 0xA36E26, 0xD29B3C, 0xF2CC70, 0xFFF0B8]);
    p.each(|q| {
        let (d, a) = (len(q), angle(q) * 8.0 + f as f32 / 3.0);
        let edge = if (a.fract() - 0.5).abs() < 0.27 { 9.2 } else { 6.9 };
        if d > edge || d < 1.6 { return CLEAR; }
        if (3.1..5.2).contains(&d) && ((a / 2.0).fract() - 0.5).abs() > 0.2 { return CLEAR; }
        BRASS.at(if d > edge - 1.0 || d < 2.4 { 0.22 } else { 0.62 + (q[1] - q[0]) * 0.045 })
    });
}
/// Una carta que da vueltas: as de corazones, el revés, as de picas y el revés.
fn card(p: &mut Px, f: usize) {
    let c = (f as f32 / 8.0 * TAU).cos();
    let half = (c.abs() * 5.4).max(0.9);
    let red = (f + 4) % 16 < 8;
    let sign: [&str; 5] = if red { [".#.#.", "#####", "#####", ".###.", "..#.."] } else { ["..#..", ".###.", "#####", "#.#.#", "..#.."] };
    p.each(|[x, y]| {
        if x.abs() > half || y.abs() > 7.4 || (x.abs() > half - 0.8 && y.abs() > 6.6) { return CLEAR; }
        let u = x / half * 5.4 * c.signum();
        if half < 1.8 { return rgb(0xD8CFC0); }
        let rim = u.abs() > 4.5 || y.abs() > 6.5;
        if c < 0.0 {
            // El revés, de rombos.
            let on = ((u + y + 40.0) as i32 % 4 == 0) || ((u - y + 40.0) as i32 % 4 == 0);
            return rgb(if rim { 0xF6F0E2 } else if on { 0xF0C878 } else { 0xA21724 });
        }
        let ink = if red { 0xD01C2C } else { 0x1A1A24 };
        let (i, j) = ((u + 2.5).floor() as i32, (2.5 - y).floor() as i32);
        if (0..5).contains(&i) && (0..5).contains(&j) && sign[j as usize].as_bytes()[i as usize] == b'#' { return rgb(ink); }
        let corner = (u < -2.8 && u > -4.4 && y > 3.8 && y < 5.8) || (u > 2.8 && u < 4.4 && y < -3.8 && y > -5.8);
        rgb(if corner { ink } else if rim { 0xD8CFC0 } else { 0xFBF7EC })
    });
}
/// Una estrella ninja que gira.
fn shuriken(p: &mut Px, f: usize) {
    p.each(|q| {
        let q = turned(q, f as f32 * 22.5);
        let (d, a) = (len(q), (angle(q) * 4.0).fract());
        // Del centro a la punta, y la mitad de cada hoja en sombra.
        let tip = 1.0 - (a.min(1.0 - a)) * 2.0;
        let edge = 2.5 + 4.9 * tip.powf(2.3);
        if d > edge || d < 1.0 { return CLEAR; }
        STONE.at(if d > edge - 0.8 { 0.98 } else if a < 0.5 { 0.66 } else { 0.34 })
    });
}
/// Un papelito que vuela: rojo por una cara y dorado por la otra.
fn paper(p: &mut Px, f: usize) {
    let half = [2.5, 1.5, 0.6, 1.5][f];
    p.each(|[x, y]| if x.abs() > half || y.abs() > 2.0 { CLEAR } else { rgb([0xE01A24, 0xA80E1A, 0xFFE08A, 0xF2B030][f]) });
}
fn claw(p: &mut Px, f: usize) {
    let t = (f as f32 + 0.6) / 6.6;
    let marks: Vec<(Vec<P2>, f32)> = (0..4)
        .map(|i| {
            let k = i as f32 - 1.5;
            let from = [9.0 + k * 7.2, 18.0 - k.abs() * 2.6];
            let line: Vec<P2> = (0..=10).map(|j| { let u = j as f32 / 10.0; add(lerp(from, [from[0] - 13.0, -18.0 + k.abs() * 3.0], u), [(u * PI).sin() * 3.6, 0.0]) }).collect();
            (line, i as f32 * 0.07)
        })
        .collect();
    p.each(|q| {
        let mut best = CLEAR;
        for (line, late) in &marks {
            let (d, at) = near(line, q);
            let (shown, gone) = (((t - late) * 3.4).clamp(0.0, 1.0), ((t - late - 0.42) * 2.0).clamp(0.0, 1.0));
            if at > shown { continue; }
            let fat = 2.7 * (at * PI).sin().max(0.0).sqrt() * (1.0 - gone * 0.86);
            if d < fat * 0.42 && gone < 0.5 { return [255; 4]; }
            if d < fat * 0.75 { best = rgb(0xFF4A48); } else if d < fat && best[3] == 0 { best = rgb(0x7E0A14); }
        }
        best
    });
}
/// Golpe de tebeo: puntas desiguales que se abren y se vacían.
fn burst(p: &mut Px, f: usize) {
    let t = f as f32 / 5.0;
    let size = [9.0, 16.0, 19.5, 19.8, 19.8, 19.8][f];
    p.each(|q| {
        let a = angle(q) * 11.0;
        let i = a.floor();
        let long = 0.62 + chance(i as i32, 1, 8) * 0.42;
        let side = 1.0 - (a - i - 0.5).abs() * 2.0;
        let edge = size * (0.36 + (long - 0.36) * side.powf(1.25));
        let d = len(q);
        if d > edge { return CLEAR; }
        let hollow = ((t - 0.3) * 1.2).max(0.0) * size;
        if d < hollow { return CLEAR; }
        match (d - hollow) / (edge - hollow).max(0.1) * (0.55 + t * 0.4) + d / size * 0.3 {
            h if h < 0.4 => [255; 4],
            h if h < 0.58 => rgb(0xFFF3A6),
            h if h < 0.76 => rgb(0xFFC23C),
            h if h < 0.94 => rgb(0xFF7A1C),
            _ => rgb(0xD93411),
        }
    });
}
/// Bola de fuego que acaba en humo.
fn boom(p: &mut Px, f: usize) {
    let t = f as f32 / 9.0;
    let r = 11.0 + 17.5 * (1.0 - (1.0 - t).powi(3));
    p.each(|q| {
        // Hecha de bolas: cada una con su luz.
        let lump = |x: f32, y: f32, s: u32| cloud(x * 0.16 + 9.0, y * 0.16 + 9.0 - t * 1.6, s);
        let a = angle(q) * TAU;
        let edge = r * (0.7 + 0.36 * cloud(a.cos() * 2.6 + 5.0, a.sin() * 2.6 + 5.0 + t, 6));
        let d = len(q) / edge;
        if d > 1.0 { return CLEAR; }
        let n = smoke(q[0] * 0.13 + 7.0, q[1] * 0.13 - t * 2.0, 9);
        if t > 0.45 && n < (t - 0.45) * 1.25 { return CLEAR; }
        let shade = (lump(q[0], q[1], 12) - lump(q[0] - 2.4, q[1] + 2.4, 12)) * 1.1;
        let heat = 1.26 - d * 0.5 - t * 1.3 + (n - 0.5) * 1.35 + shade * 0.4;
        if heat > 0.14 { FIRE.at(heat.min(1.0)) } else { STONE.at(0.34 + n * 0.4 - d * 0.16 + shade) }
    });
}
fn shard(p: &mut Px, f: usize) {
    const KINDS: [[P2; 4]; 4] = [[[-1.0, 4.8], [2.4, 1.0], [0.2, -4.8], [-2.2, -0.6]], [[-4.2, 2.6], [1.8, 3.4], [4.2, -2.2], [-0.8, -1.4]], [[0.0, 3.4], [3.2, -2.6], [-0.6, -3.2], [-2.8, 0.4]], [[-3.4, 0.6], [0.4, 2.4], [3.6, 0.0], [0.2, -2.2]]];
    let k = &KINDS[f];
    p.each(|q| {
        if !inside(k, q) { return CLEAR; }
        let edge = near(&[k[0], k[3], k[2]], q).0;
        let half = (k[2][0] - k[0][0]) * (q[1] - k[0][1]) - (k[2][1] - k[0][1]) * (q[0] - k[0][0]);
        if edge < 0.8 { rgb(0xFFFFFF) } else if half > 0.0 { rgb(0x9CDCFF) } else { rgb(0x4F9CE4) }
    });
}
/// Cristales de hielo que brotan del suelo: tres formas, cinco momentos.
fn spike(p: &mut Px, f: usize) {
    let (kind, grown) = (f / 5, [0.3, 0.68, 1.06, 0.97, 1.0][f % 5]);
    // Base, ancho, alto e inclinación de cada cristal.
    let all: &[[f32; 4]] = [&[[0.5, 5.2, 40.0, 1.6], [-4.8, 2.8, 19.0, -3.0]][..], &[[-0.6, 4.6, 36.0, -2.6], [4.4, 3.2, 24.0, 3.0]], &[[0.0, 5.4, 31.0, 0.6], [-5.2, 2.6, 23.0, -1.6], [5.4, 2.4, 16.0, 2.2]]][kind];
    p.each(|[x, y]| {
        let y = y + 22.0;
        let mut out = CLEAR;
        for [base, wide, tall, lean] in all.iter().rev() {
            let v = y / (tall * grown);
            if v > 1.0 { continue; }
            // Recto hasta dos tercios, y la punta de lápiz.
            let half = wide * if v < 0.6 { 0.8 + v * 0.34 } else { (1.0 - v) * 2.5 };
            let u = (x - base - lean * v) / half.max(0.01);
            if u.abs() > 1.0 { continue; }
            out = if u < -0.8 || v > 0.95 { rgb(0xF4FCFF) } else if (u + 0.36).abs() < 0.12 { rgb(0xFFFFFF) } else if u < 0.12 { ICE.at(0.72 + v * 0.2) } else if u < 0.56 { ICE.at(0.48 + v * 0.16) } else { ICE.at(0.26 + v * 0.18) };
        }
        out
    });
    p.outline(rgb(0x1B4E94));
}
fn rock(p: &mut Px, f: usize) {
    let s = f as u32 + 3;
    p.each(|q| {
        let r = [4.2, 3.6, 3.0, 2.3][f] * (0.8 + 0.34 * chance((angle(q) * 7.0) as i32, 2, s));
        if len(q) > r { return CLEAR; }
        STONE.at(0.62 + (q[1] - q[0]) * 0.07 + (chance(q[0] as i32 + 9, q[1] as i32 + 9, s) - 0.5) * 0.24)
    });
}
/// Una lápida que sale de la tierra.
fn tomb(p: &mut Px, f: usize) {
    const RIP: [&str; 5] = ["###.###.###", "#.#..#..#.#", "##...#..###", "#.#..#..#..", "#.#.###.#.."];
    let t = (f as f32 / 6.0).min(1.0);
    let sunk = 36.0 * (1.0 - t).powi(2);
    let shake = if f < 6 { [0.0, 1.0, -1.0, 1.0, -1.0, 0.0][f] } else { 0.0 };
    p.each(|[x, y]| {
        let (u, v) = (x - shake, y + sunk);
        if y < -17.0 { return CLEAR; }
        let top = if u.abs() < 12.5 { 6.0 + (12.5f32.powi(2) - u * u).max(0.0).sqrt() } else { -99.0 };
        let body = u.abs() < 12.5 && v < top;
        let foot = u.abs() < 15.0 && v < -13.0;
        if !body && !foot { return CLEAR; }
        let (gx, gy) = ((u + 5.5).floor() as i32, (5.0 - v).floor() as i32);
        let word = (0..5).contains(&gy) && (0..11).contains(&gx) && RIP[gy as usize].as_bytes()[gx as usize] == b'#';
        // La cruz, encima, y las letras: hundidas y con brillo verde.
        let cross = (u.abs() < 1.0 && (8.0..15.6).contains(&v)) || (u.abs() < 3.0 && (11.2..13.2).contains(&v));
        if body && (word || cross) { return rgb(if f % 2 == 0 { 0x3EE88A } else { 0x86FFB8 }); }
        let crack = (u - 5.0 + (v * 0.9).sin() * 1.4).abs() < 0.6 && (-9.0..2.0).contains(&v);
        if crack { return STONE.at(0.05); }
        let moss = cloud(u * 0.3 + 9.0, v * 0.3, 7) > 0.66 && v < 2.0;
        if moss { return rgb(if chance(u as i32, v as i32, 2) > 0.5 { 0x2F6B35 } else { 0x4B9147 }); }
        let rim = body && (u < -11.0 || v > top - 1.5);
        let dark = u > 10.5 || (foot && v < -15.0);
        STONE.at(0.58 + if rim { 0.3 } else if dark { -0.28 } else { 0.0 } + (cloud(u * 0.45, v * 0.45, 3) - 0.5) * 0.34)
    });
    p.outline(rgb(0x0B0C10));
    // Tierra removida.
    for x in 0..34 {
        let h = 2.4 + (x as f32 * 0.6).sin() * 1.2 + chance(x, f as i32, 4) * if f < 6 { 3.4 } else { 1.0 } - ((x - 17) as f32 / 9.0).powi(2) * 0.6;
        for k in 0..h.max(0.0) as i32 {
            p.put(x, 39 - k, rgb([0x3B2516, 0x55361F, 0x744B2B][(chance(x, k, 5) * 3.0) as usize]));
        }
    }
}
/// Hacha de verdugo de doble filo, con el filo manchado y una runa.
fn axe(p: &mut Px, _: usize) {
    p.each(|[x, y]| {
        let a = x.abs();
        // El filo, hacia abajo: cae de punta.
        let c = [a, y + 12.0];
        let outer = (a - 1.0).max(0.0) / 19.0;
        let up = 3.4 + outer.powf(1.5) * 11.0;
        let blade = a < 19.5 - (c[1] / 12.0).powi(2) * 5.0 && c[1].abs() < up && a > 1.6;
        let edge = blade && a > 16.8 - (c[1] / 12.0).powi(2) * 5.0;
        if edge { return if cloud(y * 0.5, x.signum() * 3.0, 6) > 0.52 { GORE.at(0.62) } else { rgb(0xF2F7FF) }; }
        if blade {
            let rune = (a - 9.0).abs() < 0.6 && c[1].abs() < 3.2 || ((a - 9.0).abs() - 1.6).abs() < 0.6 && (c[1] - 1.0).abs() < 0.6;
            if rune { return rgb(0xFF4A3C); }
            let rim = c[1].abs() > up - 1.2;
            return STEEL.at(if rim { 0.9 } else { 0.4 + outer * 0.34 + c[1] * 0.018 + (cloud(x * 0.4, y * 0.4, 2) - 0.5) * 0.2 });
        }
        if a < 1.6 && (-26.0..26.0).contains(&y) {
            // Mango vendado, y una punta abajo.
            if y < -20.0 && a > (y + 26.0) * 0.3 { return CLEAR; }
            if y < -5.0 { return STEEL.at(0.74 - x * 0.12); }
            if y > 23.0 { return GOLD.at(0.6 - x * 0.12); }
            return LEATHER.at(if (y as i32 + x as i32).rem_euclid(4) == 0 { 0.16 } else { 0.5 - x * 0.14 });
        }
        if a < 3.0 && (-16.0..-8.0).contains(&y) { return GOLD.at(0.62 + (y + 12.0) * 0.05); }
        CLEAR
    });
    p.outline(rgb(0x0B0C12));
}
fn anvil(p: &mut Px, _: usize) {
    p.each(|[x, y]| {
        let top = (3.0..11.0).contains(&y) && x < 13.0 && x > if y > 8.0 { -18.0 } else { -18.0 + (8.0 - y) * 2.4 };
        let waist = (-6.0..3.0).contains(&y) && x.abs() < 5.4 + (y + 1.0).powi(2) * 0.16;
        let foot = (-12.5..-6.0).contains(&y) && x.abs() < 10.0 + if y < -9.0 { 3.0 } else { 0.0 };
        if !(top || waist || foot) { return CLEAR; }
        if top && y > 9.6 { return STEEL.at(0.98); }
        if top && x > 11.4 || foot && y < -11.2 { return STEEL.at(0.12); }
        // Remaches y un arañazo al rojo.
        if foot && ((x.abs() - 10.0).abs() < 0.9 && (y + 10.0).abs() < 0.9) { return STEEL.at(0.95); }
        if top && ((x + y * 1.4).rem_euclid(17.0)) < 0.9 { return STEEL.at(0.82); }
        STEEL.at(0.42 + y * 0.016 - x * 0.006 + (cloud(x * 0.35, y * 0.35, 8) - 0.5) * 0.26)
    });
    p.outline(rgb(0x07080C));
}
/// Una roca al rojo envuelta en llamas.
fn meteor(p: &mut Px, f: usize) {
    let t = f as f32 / 4.0;
    p.each(|q| {
        let d = len(q);
        let a = angle(q);
        let core = 9.4 * (0.88 + 0.22 * chance((a * 9.0) as i32, 1, 5));
        if d < core {
            let line = (cloud(q[0] * 0.32, q[1] * 0.32, 31) - cloud(q[0] * 0.32 + 9.0, q[1] * 0.32, 37)).abs();
            return if line < 0.1 { FIRE.at(0.95 - line * 4.0) } else { rgb([0x1C1210, 0x33211C, 0x54362C][((0.5 + (q[1] - q[0]) * 0.035).clamp(0.0, 0.99) * 3.0) as usize]) };
        }
        let lick = loopy(d * 0.32 - t * 2.0, a * 12.0, 12, 7);
        let heat = 1.25 - (d - core) / 7.4 + (lick - 0.5) * 1.3;
        if d > 16.8 || heat < 0.35 { CLEAR } else { FIRE.at(heat.min(1.0) * 0.98) }
    });
}
/// Agujero negro con su disco: por delante, tumbado; por detrás, la luz doblada.
fn hole(p: &mut Px, f: usize) {
    let t = f as f32 / 8.0;
    p.each(|q| {
        let tilt = turned(q, 14.0);
        let d = len(q);
        // El disco visto casi de canto.
        let flat = [tilt[0], tilt[1] * 3.7];
        let (fd, fa) = (len(flat), angle(flat));
        let swirl = ((fa * 3.0 + fd * 0.09 - t) * TAU).sin() * 0.5 + 0.5;
        let heat = 1.28 - (fd - 11.0) / 19.5 * 1.15 + (swirl - 0.5) * 0.7;
        let band = (11.0..30.5).contains(&fd) && heat > 0.3;
        if band && (tilt[1] < 0.0 || d > 12.4) { return ABYSS.at((heat * 0.92).min(1.0)); }
        if d < 10.4 { return rgb(0x000000); }
        let n = loopy(d * 0.4, angle(q) * 14.0 + t * 14.0, 14, 4);
        match d {
            d if d < 11.8 => [255; 4],
            d if d < 13.2 => ABYSS.at(0.8),
            d if d < 14.8 + n * 1.6 => ABYSS.at(0.55),
            d if d < 17.0 + n * 3.0 && n > 0.3 => ABYSS.at(0.32),
            d if d < 19.0 + n * 5.0 && n > 0.55 => ABYSS.at(0.12),
            _ => CLEAR,
        }
    });
}
/// Embudo de viento: culebrea, y las estrías le dan la vuelta subiendo.
fn tornado(p: &mut Px, f: usize) {
    let t = f as f32 / 8.0;
    p.each(|[x, y]| {
        let v = (y + 34.5) / 69.0;
        let axis = (v * 4.4 - t * TAU).sin() * 3.4 * (1.0 - v * 0.55);
        let half = 2.6 + v.powf(1.9) * 21.0 + (v * 11.0 - t * TAU * 2.0).sin() * 0.8;
        let u = (x - axis) / half;
        let side = if u > 0.0 { 0.0 } else { 3.0 };
        let rag = 0.95 + (loopy(v * 19.0 + 3.0, t * 6.0 + side, 6, 4) - 0.5) * 0.42;
        if u.abs() > rag { return CLEAR; }
        // La superficie, desenrollada: gira una vuelta por ciclo.
        let turn = u.clamp(-1.0, 1.0).asin() / TAU + t + v * 1.5;
        let n = loopy(v * 34.0, turn * 9.0, 9, 6) * 0.6 + loopy(v * 15.0 + 40.0, turn * 7.0, 7, 9) * 0.4;
        if n < 0.26 && u.abs() > 0.5 || v > 0.9 && n < (v - 0.9) * 7.0 { return CLEAR; }
        let light = (n * 1.25 - 0.1 - u * 0.16 - u * u * 0.26).clamp(0.0, 0.99);
        faint(rgb([0x232833, 0x3E4552, 0x646E7E, 0x95A0B0, 0xCDD6E2, 0xF2F6FA][(light * 6.0) as usize]), 0.95)
    });
}
/// Pozo al vacío, visto desde arriba: brazos en espiral que se hunden.
fn portal(p: &mut Px, f: usize) {
    let t = f as f32 / 8.0;
    p.each(|q| {
        let (d, a) = (len(q), angle(q));
        let edge = 35.5 + (loopy(1.5, a * 22.0 + t * 22.0, 22, 5) - 0.5) * 6.0;
        let k = d / edge;
        if k > 1.0 { return if k < 1.1 && loopy(7.5, a * 40.0 - t * 40.0, 40, 6) > 0.6 { faint(ABYSS.at(0.45), 0.8) } else { CLEAR }; }
        if k > 0.955 { return rgb(0xF3D6FF); }
        if k > 0.9 { return ABYSS.at(0.62); }
        if k < 0.2 { return rgb(0x020004); }
        let arm = ((a * 4.0 + d * 0.075 + t) * TAU).sin() * 0.5 + 0.5;
        let n = loopy(d * 0.3 + 2.0, a * 18.0 + t * 18.0, 18, 4);
        let heat = (arm.powf(1.7) * 0.95 + (n - 0.5) * 0.4) * k.powf(0.8);
        if heat < 0.14 { rgb(0x0A0116) } else { ABYSS.at(heat.min(0.92)) }
    });
}
/// Un tentáculo que sale del suelo (cinco momentos) y se retuerce (otros cinco).
fn tentacle(p: &mut Px, f: usize) {
    let grown = [0.22, 0.48, 0.76, 0.94, 1.0][f.min(4)];
    let phase = f as f32 / 5.0 * TAU;
    let (mut at, mut line) = ([-7.0, -27.5f32], vec![[-7.0, -27.5f32]]);
    for i in 0..22 {
        let u = i as f32 / 22.0;
        // Se enrosca más cuanto más arriba.
        let a = -9.0 + 34.0 * u + 250.0 * u.powi(4) + (u * 5.0 - phase).sin() * (6.0 + 22.0 * u);
        at = add(at, turned([0.0, 2.75 * grown], -a));
        line.push(at);
    }
    let fat = |u: f32| 5.0 * (1.0 - u).powf(0.75) * (0.55 + grown * 0.45) + 0.7;
    let cups: Vec<(P2, f32)> = (2..20).step_by(2).map(|i| { let (a, b) = (line[i], line[i + 1]); let d = sub(b, a); let n = len(d).max(0.01); let u = i as f32 / 22.0; (add(a, [d[1] / n * fat(u) * 0.55, -d[0] / n * fat(u) * 0.55]), fat(u) * 0.36) }).collect();
    p.each(|q| {
        let (d, u) = near(&line, q);
        let r = fat(u);
        if d > r { return CLEAR; }
        if let Some(c) = cups.iter().find(|c| len(sub(q, c.0)) < c.1) { return if len(sub(q, c.0)) < c.1 * 0.5 { rgb(0x5A12A8) } else { rgb(0xE3A6FF) }; }
        let n = cloud(q[0] * 0.5 + 9.0, q[1] * 0.5 + 9.0, 7);
        match d / r { k if k > 0.8 => rgb(if q[0] < line[8][0] { 0xB24BFF } else { 0x5A12A8 }), k if k > 0.55 => rgb(0x2C0C55), _ => rgb(if n > 0.6 { 0x3A1470 } else { 0x15062B }) }
    });
    p.outline(rgb(0x05010B));
}
/// Fuego artificial que se abre: cada chispa con su cola, y luego caen.
fn firework(p: &mut Px, f: usize) {
    let t = (f as f32 + 0.55) / 8.0;
    let r = 38.0 * (1.0 - (1.0 - t).powf(2.6));
    let tail = 0.42 + (t - 0.35).max(0.0) * 0.72;
    for i in 0..74 {
        // Repartidas por toda la bola.
        let up = 1.0 - (i as f32 + 0.5) / 37.0;
        let a = i as f32 * 2.39996;
        let dir = [a.cos() * (1.0 - up * up).sqrt(), up];
        let long = 0.9 + chance(i, 1, 3) * 0.1;
        for k in 0..=18 {
            let u = tail + (1.0 - tail) * k as f32 / 18.0;
            if t > 0.6 && chance(i, k + f as i32 * 31, 8) < (t - 0.6) * 1.9 { continue; }
            let q = [dir[0] * r * u * long, dir[1] * r * u * long - t * t * 7.0 * u];
            let v = 0.3 + 0.7 * (k as f32 / 18.0).powf(1.4);
            let (x, y) = ((q[0] + 39.5) as i32, (39.5 - q[1]) as i32);
            p.put(x, y, faint(grey(v), if t > 0.75 { 0.8 } else { 1.0 }));
            if k > 15 && t < 0.72 { p.put(x + 1, y, grey(1.0)); p.put(x, y + 1, grey(0.86)); }
        }
    }
}
/// Un bloque de hielo, con su canto y su tapa, y alguien dentro. Se cierra de
/// abajo arriba y al final se agrieta.
fn block(p: &mut Px, f: usize) {
    let up = [0.32, 0.72, 1.0, 1.0, 1.0, 1.0][f];
    let cracks: Vec<Vec<P2>> = (0..6).map(|i| jagged([-5.0, 3.0], add([-5.0, 3.0], turned([27.0, 0.0], i as f32 * 60.0 + 17.0)), 3.4, 3, i + 2)).collect();
    p.each(|[x, y]| {
        let front = (-19.0..11.0).contains(&x) && (-27.0..20.0).contains(&y);
        let lift = (x - 11.0) * 0.62;
        let side = (11.0..20.0).contains(&x) && (-27.0..20.0).contains(&(y - lift));
        let lid = (20.0..25.6).contains(&y) && (-19.0..11.0).contains(&(x - (y - 20.0) / 0.62));
        if !(front || side || lid) { return CLEAR; }
        let v = (y - if side { lift } else { 0.0 } + 27.0) / 47.0;
        let jag = up + (chance(((x + 20.0) / 3.0) as i32, f as i32, 3) - 0.5) * if f < 2 { 0.2 } else { 0.0 };
        if v > jag && up < 1.0 { return CLEAR; }
        if f > 3 && !lid {
            let far = cracks.iter().map(|c| { let (d, at) = near(c, [x, y]); if f == 4 && at > 0.5 { 9.0 } else { d } }).fold(9.0, f32::min);
            if far < 0.75 { return [255; 4]; }
            if far < 1.5 { return rgb(0x1F5AA8); }
        }
        if lid { return if y > 24.6 || y < 21.0 { rgb(0xFFFFFF) } else { rgb(0xD3F0FF) }; }
        if side {
            let edge = x < 12.0 || x > 19.0 || v < 0.02;
            return if edge { rgb(0x9CDCFF) } else { faint(ICE.at(0.24 + (cloud(x * 0.3, y * 0.2, 6) - 0.5) * 0.24), 0.9) };
        }
        if f < 2 && v > jag - 0.05 || x < -18.0 || v > 0.975 { return rgb(0xF6FDFF); }
        // Quien se ha quedado dentro.
        let (a, h) = ((x + 4.0).abs(), y + 24.5);
        let body = a < 5.0 && (0.0..15.0).contains(&h) && a > 0.5 || a < 10.0 && (15.0..29.5).contains(&h) || a < 5.0 && (29.5..39.5).contains(&h);
        if body && h / 40.0 < up + 0.1 {
            let eye = (32.0..34.0).contains(&h) && (1.4..3.8).contains(&a);
            let seam = (15.0..29.0).contains(&h) && (a - 5.2).abs() < 0.5;
            return faint(rgb(if eye { 0xDDF6FF } else if seam { 0x123A70 } else if x < -7.0 { 0x3A78BE } else { 0x255B9E }), 0.97);
        }
        let shine = (x + y * 0.55).rem_euclid(23.0);
        if shine < 2.4 || (3.8..4.8).contains(&shine) { return faint(rgb(0xF0FBFF), 0.9); }
        faint(ICE.at(0.56 + (cloud(x * 0.22, y * 0.22, 4) - 0.5) * 0.36), 0.84)
    });
}
/// La muerte con su guadaña: sale de la sombra, la levanta y la baja.
fn reaper(p: &mut Px, f: usize) {
    let gone = [0.62, 0.3, 0.0, 0.0, 0.0, 0.0, 0.0, 0.55][f];
    let swing = [18.0, 18.0, 24.0, 52.0, 8.0, -62.0, -74.0, -74.0][f];
    let hand: P2 = [8.0, 2.0];
    let pole = |k: f32| add(hand, turned([0.0, k], -swing));
    let blade: Vec<P2> = (0..=12).map(|i| { let u = i as f32 / 12.0; add(pole(24.0), turned([-u * 23.0, 3.0 - u * u * 13.0 + (u * PI).sin() * 3.0], -swing)) }).collect();
    p.each(|q| {
        let [x, y] = q;
        // La hoja, delante de todo.
        let (d, at) = near(&blade, q);
        let fat = 3.0 * (1.0 - at).powf(0.6) + 0.5;
        if d < fat { return if d > fat - 1.0 { rgb(0xF4FAFF) } else { STEEL.at(0.72 - at * 0.2) }; }
        if near(&[pole(-24.0), pole(25.0)], q).0 < 1.0 { return WOOD.at(0.34 + (q[0] + q[1]).rem_euclid(5.0) * 0.05); }
        // Manos de hueso.
        if len(sub(q, hand)) < 2.0 || len(sub(q, pole(-9.0))) < 2.0 { return OLD.at(0.78); }
        // La capucha y lo que hay dentro.
        let c = sub(q, [-5.0, 17.0]);
        let hood = len([c[0] / 8.6, (c[1] - 0.6) / 9.6]);
        let face = len([(c[0] - 0.8) / 5.2, (c[1] + 1.0) / 6.0]);
        if face < 1.0 {
            let e = [(c[0] - 0.8).abs() - 2.0, c[1] - 0.2];
            if len(e) < 1.2 { return rgb(0xFF3340); }
            if e[0].abs() < 1.7 && e[1].abs() < 1.8 { return rgb(0x050306); }
            if c[1] < -2.4 && c[1] > -5.0 && (c[0] - 0.8).abs() < 2.8 { return if ((c[0] + 30.0) as i32) % 2 == 0 { OLD.at(0.8) } else { rgb(0x050306) }; }
            return if face < 0.74 && c[1] > -5.0 { OLD.at(0.7 - (c[0] + c[1] * -0.4) * 0.05) } else { rgb(0x08060C) };
        }
        let v = (18.0 - y) / 48.0;
        let robe = [x + 5.0 - v * 1.0, y];
        let half = 6.0 + v * 12.5 + (y * 0.5).sin() * 0.8;
        let hem = -27.0 + (x * 0.75).sin() * 2.6 + chance((x * 0.5) as i32, 1, 4) * 3.0;
        let cloak = robe[0].abs() < half && y < 14.0 && y > hem;
        // Mangas que van hasta las manos.
        let sleeve = near(&[[-1.0, 9.0], hand], q).0 < 3.4 || near(&[[-4.0, 6.0], pole(-9.0)], q).0 < 3.2;
        if hood < 1.0 || cloak || sleeve {
            let fold = (robe[0] * 0.75 + (y * 0.16).sin() * 1.5).sin();
            let rim = (hood > 0.86 && hood < 1.0) || (cloak && robe[0] < -half + 1.2);
            return if rim { rgb(0x6A4AA8) } else { rgb([0x07060C, 0x100D1A, 0x1B162B, 0x2A2142][((0.42 + fold * 0.3).clamp(0.0, 0.99) * 4.0) as usize]) };
        }
        CLEAR
    });
    p.outline(rgb(0x040308));
    if gone > 0.0 { p.crumble(gone, f as u32 + 5); }
}
/// Columna de luz, con hebras que suben.
fn beam(p: &mut Px, f: usize) {
    let t = f as f32 / 4.0;
    p.each(|[x, y]| {
        let v = (y + 32.0) / 64.0;
        let d = x.abs() / 12.0;
        let ray = loopy(x * 0.7 + 9.0, v * 6.0 - t * 6.0, 6, 4) * 0.6 + loopy(x * 0.35 + 40.0, v * 12.0 - t * 12.0, 12, 7) * 0.4;
        let a = (1.0 - d).powf(1.15) * (1.0 - v).powf(0.75) * (0.4 + ray * 1.15);
        faint(if a > 0.62 { [255; 4] } else { grey(0.9) }, (a * 7.0).round() / 7.0)
    });
}
/// Alguien hecho de luz, con los brazos abiertos; los pies se le van.
fn figure(p: &mut Px, _: usize) {
    p.each(|[x, y]| {
        let side = x.abs();
        let arm = turned(sub([side, y], [4.0, 8.0]), 24.0);
        let on_arm = (0.0..3.6).contains(&arm[0]) && (-11.5..0.6).contains(&arm[1]);
        let head = side < 4.0 && (9.0..17.0).contains(&y);
        let trunk = side < 4.0 && (-3.0..8.6).contains(&y);
        let legs = side < 3.8 && side > 0.4 && (-17.0..-3.0).contains(&y);
        if !(on_arm || head || trunk || legs) { return CLEAR; }
        if head && (12.0..13.0).contains(&y) && (1.0..3.0).contains(&side) { return rgb(0xB06A10); }
        let v = if on_arm && !trunk { 0.76 - arm[1].abs() * 0.012 } else { 0.86 + y * 0.012 };
        faint(GILT.at(v - side * 0.018), ((y + 17.5) / 12.0).clamp(0.0, 1.0))
    });
}
/// Dos alas de luz, abiertas.
fn wings(p: &mut Px, f: usize) {
    let flap = [1.0, 0.86, 0.66, 0.84][f];
    p.each(|[x, y]| {
        let (a, y) = (x.abs() - 1.0, (y + 4.0) / flap - 4.0);
        if a < 0.0 { return CLEAR; }
        // Plumas en abanico desde el hombro.
        let q = sub([a, y], [0.0, -3.0]);
        let (d, deg) = (len(q), q[1].atan2(q[0]).to_degrees());
        for (row, long, from, to) in [(0, 27.0, 66.0, -26.0), (1, 18.0, 70.0, -40.0), (2, 11.0, 74.0, -52.0)] {
            let n = 8.0 - row as f32;
            let k = ((from - deg) / (from - to) * n).floor();
            if !(0.0..n).contains(&k) { continue; }
            let mid = from - (k + 0.5) / n * (from - to);
            let reach = long * (1.0 - k / n * 0.42);
            let side = d * (deg - mid).to_radians().sin();
            let off = side.abs();
            let fat = (2.6 - row as f32 * 0.2) * (1.0 - (d / reach).powi(3)).max(0.0).sqrt();
            if d < reach && off < fat + 0.2 && row == 2 || d < reach && off < fat && d > long * 0.32 {
                let v = 0.34 + row as f32 * 0.1 + d / reach * 0.34;
                return if d > reach - 1.6 || side > fat - 0.9 { rgb(0xFFF3C4) } else if side < 0.9 - fat { rgb(0x8E4E0A) } else { GILT.at(v) };
            }
        }
        CLEAR
    });
}
/// Un cuerpo que se desincroniza: franjas corridas, cada color por su lado.
fn glitch(p: &mut Px, f: usize) {
    let s = f as u32 * 13 + 5;
    let body = |x: f32, y: f32| (x.abs() < 6.0 && (12.0..24.0).contains(&y)) || (x.abs() < 6.0 && (-6.0..12.0).contains(&y)) || (x.abs() < 12.0 && (-5.0..12.0).contains(&y)) || (x.abs() < 6.0 && y < -6.0 && y > -24.0);
    p.each(|[x, y]| {
        let row = ((y + 24.0) / 3.0).floor() as i32;
        let slip = if chance(row / 2, 1, s) > 0.52 { ((chance(row, 2, s) - 0.5) * 18.0).round() } else { 0.0 };
        if chance(row, 3, s) > 0.86 { return if chance((x / 4.0).floor() as i32, row, s) > 0.45 { [255; 4] } else { CLEAR }; }
        let (r, g, b) = (body(x - slip - 2.0, y), body(x - slip, y), body(x - slip + 2.0, y));
        let n = chance((x / 2.0).floor() as i32, (y / 2.0).floor() as i32, s);
        if !(r || g || b) || n > 0.9 { return CLEAR; }
        if r && g && b { return if n < 0.18 { rgb(0x23FF9A) } else if (y as i32).rem_euclid(3) == 0 { rgb(0x0A0A12) } else { rgb([0x141428, 0x1E1E3C, 0x2C2C58][(n * 3.3) as usize % 3]) }; }
        if r { rgb(0xFF1F4B) } else if b { rgb(0x19E6FF) } else { rgb(0xF4F4FF) }
    });
}
fn rocket(p: &mut Px, f: usize) {
    p.rows(1, 0, &["..r...", ".rRr..", ".rRr..", "rRRRr.", "wwwww.", "wRRRw.", "wwwww.", "wRRRw.", "wwwww.", ".ggg..", "..g..."], &[('r', 0xA0141E), ('R', 0xE8343C), ('w', 0xF4F2EA), ('g', 0x55565E)]);
    let fire: &[&str] = if f == 0 { &[".yYy..", ".oYo..", "..o...", "..r..."] } else { &["..Y...", ".oYo..", ".oo...", "..r..."] };
    p.rows(1, 11, fire, &[('y', 0xFFD25A), ('Y', 0xFFFBD8), ('o', 0xFF9020), ('r', 0xE04812)]);
}
/// Estrella de cinco puntas que gira sobre sí misma.
fn star(p: &mut Px, f: usize) {
    let c = (f as f32 / 6.0 * PI).cos();
    let half = c.abs().max(0.2);
    p.each(|[x, y]| {
        let q = [x / half, y - 0.3];
        let a = ((angle(q) * 5.0 - 1.25).rem_euclid(1.0) - 0.5).abs() * 2.0;
        // Punta a 6 del centro y valle a 2,7.
        let edge = 6.0 * 0.42 / (0.42 + (1.0 - a) * 0.78);
        let d = len(q);
        if d > edge { return CLEAR; }
        if d < 1.5 { [255; 4] } else if (angle(q) * 10.0 - 0.0) as i32 % 2 == 0 { rgb(0xFFE071) } else { rgb(0xF2A81E) }
    });
    p.outline(rgb(0x5A2E04));
}
/// Cinco estrellas dando vueltas alrededor de una cabeza, con su cola de chispas.
/// En ocho fotogramas cada una llega a donde estaba la que va dos por delante.
fn dizzy(p: &mut Px, f: usize) {
    let place = |deg: f32| {
        let (s, c) = deg.to_radians().sin_cos();
        [c * 23.0, s * 7.5]
    };
    let mut all: Vec<f32> = (0..5).map(|i| i as f32 * 72.0 + f as f32 * 18.0).collect();
    // Las de detrás, que se ven más arriba, primero.
    all.sort_by(|a, b| place(*b)[1].total_cmp(&place(*a)[1]));
    for deg in all {
        let [mx, my] = place(deg);
        let near = 0.5 - my / 15.0;
        for i in 1..6 {
            let [x, y] = place(deg - 6.0 - i as f32 * 6.5);
            let c = [0xFFF6D0, 0xFFDC78, 0xF7B830, 0xDC9018, 0xA8640E][i - 1];
            p.put((x + 30.0) as i32, (14.0 - y) as i32, faint(rgb(c), 1.0 - i as f32 * 0.13));
        }
        let size = 4.6 + near * 1.9;
        p.each(|[x, y]| {
            let q = [x - mx, y - my - 0.3];
            let a = ((angle(q) * 5.0 - 1.25).rem_euclid(1.0) - 0.5).abs() * 2.0;
            let edge = size * 0.42 / (0.42 + (1.0 - a) * 0.78);
            let d = len(q);
            if d > edge + 0.9 {
                CLEAR
            } else if d > edge {
                rgb(0x5A2E04)
            } else if d < 1.3 {
                rgb(0xFFFBE0)
            } else {
                rgb(if (angle(q) * 10.0) as i32 % 2 == 0 { 0xFFE071 } else { 0xF2A81E })
            }
        });
    }
}
/// Una mano de esqueleto que sale de la tierra y araña el aire.
fn hand(p: &mut Px, f: usize) {
    let sunk = [30.0, 15.0, 2.5, 0.0, 0.0, 0.0][f];
    let curl = [0.0, 0.0, 0.0, 0.1, 0.42, 0.7][f];
    let mut bones: Vec<([P2; 2], f32)> = vec![([[-1.9, -20.0], [-2.2, -4.0]], 1.25), ([[2.0, -20.0], [1.8, -4.0]], 1.25), ([[-2.6, -2.6], [2.8, -2.6]], 1.5)];
    for (i, (a, long)) in [(-29.0, 8.2), (-10.0, 9.8), (10.0, 9.6), (29.0, 8.0)].into_iter().enumerate() {
        let base = [(i as f32 - 1.5) * 1.6, -1.6];
        let palm = add(base, turned([0.0, 6.2], -a * 0.5));
        // Hacia quien mira: encogen, y la punta se tuerce hacia dentro.
        let long = long * (1.0 - curl * 0.62);
        let mid = add(palm, turned([0.0, long * 0.56], -a * (1.0 + curl * 0.5)));
        let tip = add(mid, turned([0.0, long * 0.56], -a * (1.0 - curl * 1.3)));
        bones.extend([([base, palm], 1.0), ([palm, mid], 0.95), ([mid, tip], 0.8)]);
    }
    let knuckle = add([-3.0, -1.4], turned([0.0, 5.4], 62.0 - curl * 12.0));
    bones.extend([([[-3.0, -1.4], knuckle], 1.0), ([knuckle, add(knuckle, turned([0.0, 5.0 - curl * 2.0], 24.0 - curl * 40.0))], 0.85)]);
    p.each(|[x, y]| {
        if y < -17.0 { return CLEAR; }
        let q = [x, y + sunk];
        let (mut best, mut joint) = (9.0f32, false);
        for ([a, b], w) in &bones {
            best = best.min(near(&[*a, *b], q).0 / w);
            joint |= len(sub(q, *b)) < 1.15 && *w < 1.2;
        }
        if best > 1.0 { return CLEAR; }
        if joint { OLD.at(0.98) } else { OLD.at(0.86 - best * 0.5 - x * 0.014) }
    });
    p.outline(rgb(0x100B08));
    for x in 0..30 {
        let h = 3.0 + (x as f32 * 0.7).sin() * 1.2 - ((x - 15) as f32 / 7.0).powi(2) * 0.8 + chance(x, f as i32, 4) * 1.8;
        for k in 0..h.max(0.0) as i32 {
            p.put(x, 37 - k, rgb([0x3B2516, 0x55361F, 0x744B2B][(chance(x, k, 5) * 3.0) as usize]));
        }
    }
}
/// Grietas de luz en el suelo, desde el centro.
fn crack(p: &mut Px, f: usize) {
    let reach = [0.4, 0.8, 1.0, 1.0][f];
    let lines: Vec<Vec<P2>> = (0..9).map(|i| { let a = i as f32 * 40.0 + chance(i, 1, 4) * 26.0; jagged([0.0, 0.0], turned([19.0 + chance(i, 2, 4) * 10.0, 0.0], a), 4.6, 4, i as u32 + 7) }).collect();
    let twigs: Vec<Vec<P2>> = lines.iter().enumerate().map(|(i, l)| jagged(l[8], add(l[8], turned(sub(l[12], l[8]), if i % 2 == 0 { 52.0 } else { -52.0 })), 1.6, 2, i as u32 + 30)).collect();
    p.each(|q| {
        let mut best = 9.0f32;
        for l in &lines {
            let (d, at) = near(l, q);
            if at < reach { best = best.min(d / (1.7 * (1.0 - at / reach * 0.72))); }
        }
        if reach > 0.6 { for l in &twigs { best = best.min(near(l, q).0 / 0.8); } }
        match best { d if d < 0.6 => [255; 4], d if d < 1.0 => grey(0.72), d if d < 1.5 => faint(grey(0.4), 0.7), _ => CLEAR }
    });
}
/// La ventana de que algo ha ido mal.
fn window(p: &mut Px, f: usize) {
    const FONT: [(char, [&str; 5]); 3] = [('E', ["###", "#..", "##.", "#..", "###"]), ('R', ["##.", "#.#", "##.", "#.#", "#.#"]), ('O', ["###", "#.#", "#.#", "#.#", "###"])];
    p.each(|[x, y]| {
        let edge = x.abs() > 22.0 || y.abs() > 12.0;
        if edge { return rgb(0xE8ECFF); }
        if y > 6.0 {
            // La barra, y su aspa.
            let c = [x - 18.0, y - 9.0];
            if c[0].abs() < 2.6 && c[1].abs() < 2.6 { return if (c[0].abs() - c[1].abs()).abs() < 0.8 { [255; 4] } else { rgb(0xF02848) }; }
            return rgb(if f == 0 { 0xB0122E } else { 0xE0203E });
        }
        // Un triángulo de aviso.
        let t = [x + 15.0, y + 3.0];
        if t[1] > -5.0 && t[1] < 6.0 && t[0].abs() < (6.0 - t[1]) * 0.52 { return if t[0].abs() < 0.8 && (t[1] > -1.6 || t[1] < -3.0) { rgb(0x1A1002) } else { rgb(0xFFC62E) }; }
        rgb(0x10121E)
    });
    for (i, c) in "ERROR".chars().enumerate() {
        let rows = FONT.iter().find(|k| k.0 == c).unwrap().1;
        for (j, r) in rows.iter().enumerate() {
            for (k, b) in r.bytes().enumerate() {
                if b == b'#' { p.put(17 + i as i32 * 5 + k as i32, 12 + j as i32 + i32::from(j > 1) * 0, rgb(if f == 0 { 0xFFFFFF } else { 0xFF5A74 })); }
            }
        }
    }
    for x in 17..41 { if (x + f as i32) % 3 != 0 { p.put(x, 20, rgb(0x5C6488)); } }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cada dibujo tiene algo en todos sus fotogramas, y ninguno pisa a otro.
    #[test]
    fn every_picture_is_drawn_and_has_its_own_place() {
        let mut used = vec![false; ATLAS.picture.w * ATLAS.picture.h];
        let mut empty = Vec::new();
        for a in ALL {
            for f in 0..a.frames {
                let p = a.frame(f);
                if p.px.iter().all(|c| c[3] == 0) {
                    empty.push(format!("{} {f}", a.name));
                }
                let [x, y] = a.at(f);
                for j in 0..a.h {
                    for i in 0..a.w {
                        let k = (y + j) * ATLAS.picture.w + x + i;
                        assert!(!std::mem::replace(&mut used[k], true), "{} {f}", a.name);
                        assert_eq!(ATLAS.picture.px[k], p.px[j * a.w + i]);
                    }
                }
            }
        }
        assert!(empty.is_empty(), "vacíos: {empty:?}");
    }
}
