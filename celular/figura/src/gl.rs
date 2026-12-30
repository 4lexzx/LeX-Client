//! El dibujo con la tarjeta gráfica: el fondo ya pintado, la sombra, el personaje y las luces.

use std::ffi::{CStr, c_char, c_void};

use crate::actor::Actor;
use crate::paint::{BACK, DOTS, PAINT, Point, ROOM, SHADE, points, source};
use crate::sky::Dot;

type Id = u32;

#[link(name = "GLESv3")]
unsafe extern "C" {
    fn glCreateShader(kind: u32) -> Id;
    fn glShaderSource(shader: Id, n: i32, text: *const *const c_char, len: *const i32);
    fn glCompileShader(shader: Id);
    fn glGetShaderiv(shader: Id, what: u32, out: *mut i32);
    fn glGetShaderInfoLog(shader: Id, most: i32, len: *mut i32, out: *mut c_char);
    fn glDeleteShader(shader: Id);
    fn glCreateProgram() -> Id;
    fn glAttachShader(program: Id, shader: Id);
    fn glLinkProgram(program: Id);
    fn glGetProgramiv(program: Id, what: u32, out: *mut i32);
    fn glUseProgram(program: Id);
    fn glGetUniformLocation(program: Id, name: *const c_char) -> i32;
    fn glUniformMatrix4fv(at: i32, n: i32, flip: u8, v: *const f32);
    fn glUniform4f(at: i32, a: f32, b: f32, c: f32, d: f32);
    fn glGetUniformBlockIndex(program: Id, name: *const c_char) -> u32;
    fn glUniformBlockBinding(program: Id, block: u32, at: u32);
    fn glBindBufferRange(kind: u32, at: u32, id: Id, from: isize, size: isize);
    fn glGenVertexArrays(n: i32, out: *mut Id);
    fn glBindVertexArray(id: Id);
    fn glGenBuffers(n: i32, out: *mut Id);
    fn glBindBuffer(kind: u32, id: Id);
    fn glBufferData(kind: u32, size: isize, data: *const c_void, usage: u32);
    fn glEnableVertexAttribArray(at: u32);
    fn glVertexAttribPointer(at: u32, n: i32, kind: u32, whole: u8, step: i32, from: *const c_void);
    fn glGenTextures(n: i32, out: *mut Id);
    fn glDeleteTextures(n: i32, all: *const Id);
    fn glActiveTexture(unit: u32);
    fn glBindTexture(kind: u32, id: Id);
    fn glTexImage2D(kind: u32, level: i32, inside: i32, w: i32, h: i32, border: i32, format: u32, bits: u32, data: *const c_void);
    fn glTexParameteri(kind: u32, what: u32, v: i32);
    fn glPixelStorei(what: u32, v: i32);
    fn glViewport(x: i32, y: i32, w: i32, h: i32);
    fn glClear(what: u32);
    fn glEnable(what: u32);
    fn glDisable(what: u32);
    fn glDepthMask(on: u8);
    fn glDepthFunc(how: u32);
    fn glBlendFunc(new: u32, old: u32);
    fn glDrawArrays(kind: u32, from: i32, n: i32);
    fn glDrawElements(kind: u32, n: i32, bits: u32, from: *const c_void);
}

const VERTEX: u32 = 0x8B31;
const FRAGMENT: u32 = 0x8B30;
const COMPILED: u32 = 0x8B81;
const LINKED: u32 = 0x8B82;
const ARRAY: u32 = 0x8892;
const INDEX: u32 = 0x8893;
const BONES: u32 = 0x8A11;
const STATIC: u32 = 0x88E4;
const STREAM: u32 = 0x88E0;
const FLOAT: u32 = 0x1406;
const UINT: u32 = 0x1405;
const BYTE: u32 = 0x1401;
const RGBA: u32 = 0x1908;
const RGBA8: i32 = 0x8058;
const PICTURE: u32 = 0x0DE1;
const SMALLER: u32 = 0x2801;
const BIGGER: u32 = 0x2800;
const SIDEWAYS: u32 = 0x2802;
const UPWARDS: u32 = 0x2803;
const NEAREST: i32 = 0x2600;
const EDGE: i32 = 0x812F;
const DEPTH: u32 = 0x0B71;
const BLEND: u32 = 0x0BE2;
const LESS: u32 = 0x0201;
const TRIANGLES: u32 = 4;
const STRIP: u32 = 5;
const ONE: u32 = 1;
const ALPHA: u32 = 0x0302;
const REST: u32 = 0x0303;

fn text(out: impl FnOnce(i32, *mut i32, *mut c_char)) -> String {
    let (mut all, mut n) = (vec![0u8; 600], 0);
    out(599, &mut n, all.as_mut_ptr().cast());
    CStr::from_bytes_until_nul(&all).map(|s| s.to_string_lossy().trim().to_string()).unwrap_or_default()
}

/// `head`: la versión, y si se pinta cada muestra de cada punto o el punto entero.
fn program(head: &str, each: &str, [vertex, fragment]: [&str; 2]) -> Result<Id, String> {
    unsafe {
        let id = glCreateProgram();
        for (kind, body) in [(VERTEX, vertex), (FRAGMENT, fragment)] {
            let all = source(head, each, body);
            let shader = glCreateShader(kind);
            glShaderSource(shader, 1, &all.as_ptr().cast(), &(all.len() as i32));
            glCompileShader(shader);
            let mut good = 0;
            glGetShaderiv(shader, COMPILED, &mut good);
            if good == 0 {
                return Err(text(|most, n, out| glGetShaderInfoLog(shader, most, n, out)));
            }
            glAttachShader(id, shader);
            glDeleteShader(shader);
        }
        glLinkProgram(id);
        let mut good = 0;
        glGetProgramiv(id, LINKED, &mut good);
        if good == 0 { Err("no encajan".into()) } else { Ok(id) }
    }
}

fn picture() -> Id {
    let mut id = 0;
    unsafe {
        glGenTextures(1, &mut id);
        glBindTexture(PICTURE, id);
        for (what, v) in [(SMALLER, NEAREST), (BIGGER, NEAREST), (SIDEWAYS, EDGE), (UPWARDS, EDGE)] {
            glTexParameteri(PICTURE, what, v);
        }
    }
    id
}

/// Lo que hay que ver en una imagen.
pub struct Look<'a> {
    pub size: [i32; 2],
    /// La textura del fondo.
    pub back: Id,
    pub eye: [[f32; 4]; 4],
    /// Las sombras: dónde, cuánto ocupan y cómo de oscuras son.
    pub shades: &'a [[f32; 4]],
    pub behind: &'a [Dot],
    pub before: &'a [Dot],
}

pub struct Gl {
    paint: Id,
    shade: Id,
    back: Id,
    dots: Id,
    eye: [i32; 2],
    spot: i32,
    /// Las caras y las luces: cada una con sus puntos.
    lists: [Id; 2],
    points: [Id; 2],
    /// Los huesos.
    bones: Id,
    /// Cuántas caras tiene cada pieza.
    counts: Vec<usize>,
    /// Para cuántas caras hay índices.
    ready: usize,
    /// Las texturas de cada pieza, una por dibujo de su animación.
    art: Vec<Vec<Id>>,
    vertices: Vec<f32>,
}

impl Gl {
    /// En el hilo que dibuja, con la pantalla recién hecha.
    pub fn new() -> Result<Gl, String> {
        // Con cada muestra por su lado, los píxeles de la skin salen con el borde fino. Donde no
        // se puede, al menos ninguna se sale de su cara.
        let paint = program("320", "sample ", PAINT).or_else(|_| program("300", "centroid ", PAINT))?;
        let [shade, back, dots] = [program("300", "", SHADE)?, program("300", "", BACK)?, program("300", "", DOTS)?];
        let (mut lists, mut points, mut index, mut bones) = ([0; 2], [0; 2], 0, 0);
        unsafe {
            glGenVertexArrays(2, lists.as_mut_ptr());
            glGenBuffers(2, points.as_mut_ptr());
            glGenBuffers(1, &mut index);
            glGenBuffers(1, &mut bones);
            glUniformBlockBinding(paint, glGetUniformBlockIndex(paint, c"Bones".as_ptr()), 0);
            for (i, parts) in [&[3, 2, 3, 2][..], &[3][..]].into_iter().enumerate() {
                glBindVertexArray(lists[i]);
                glBindBuffer(ARRAY, points[i]);
                let (step, mut from) = (parts.iter().sum::<i32>() * 4, 0usize);
                for (at, n) in parts.iter().enumerate() {
                    glEnableVertexAttribArray(at as u32);
                    glVertexAttribPointer(at as u32, *n, FLOAT, 0, step, from as *const c_void);
                    from += *n as usize * 4;
                }
                glBindBuffer(INDEX, index);
            }
            glBindVertexArray(0);
            let find = |p: Id, name: &CStr| glGetUniformLocation(p, name.as_ptr());
            Ok(Gl { paint, shade, back, dots, eye: [find(paint, c"eye"), find(shade, c"eye")], spot: find(shade, c"spot"), lists, points, bones, counts: Vec::new(), ready: 0, art: Vec::new(), vertices: Vec::new() })
        }
    }

    /// Las caras y las texturas del personaje que toca.
    pub fn dress(&mut self, actor: &Actor) {
        unsafe {
            for old in std::mem::take(&mut self.art) {
                glDeleteTextures(old.len() as i32, old.as_ptr());
            }
            glActiveTexture(0x84C0);
            glPixelStorei(0x0CF5, 4);
        }
        for all in actor.sheets() {
            let own = all.iter().map(|p| {
                let id = picture();
                unsafe { glTexImage2D(PICTURE, 0, RGBA8, p.w as i32, p.h as i32, 0, RGBA, BYTE, p.px.as_ptr().cast()) };
                id
            });
            self.art.push(own.collect());
        }
        let points: Vec<[Point; 4]> = points(actor);
        self.counts = actor.faces().map(<[_]>::len).collect();
        self.need(points.len());
        unsafe {
            glBindBuffer(ARRAY, self.points[0]);
            glBufferData(ARRAY, size_of_val(points.as_slice()) as isize, points.as_ptr().cast(), STATIC);
        }
    }

    /// Los índices de tantas caras: dos triángulos cada una.
    fn need(&mut self, quads: usize) {
        if quads <= self.ready {
            return;
        }
        self.ready = quads.next_power_of_two().max(2048);
        let all: Vec<u32> = (0..self.ready as u32).flat_map(|i| [0, 1, 2, 0, 2, 3].map(|k| i * 4 + k)).collect();
        unsafe {
            glBindVertexArray(self.lists[0]);
            glBufferData(INDEX, (all.len() * 4) as isize, all.as_ptr().cast(), STATIC);
        }
    }

    fn lights(&mut self, all: &[Dot], [w, h]: [i32; 2]) {
        if all.is_empty() {
            return;
        }
        self.vertices.clear();
        for d in all.iter().filter(|d| d.light > 0.004) {
            let side = |x: f32, y: f32| [(d.at[0] + x * d.half) * 2.0 / w as f32 - 1.0, 1.0 - (d.at[1] + y * d.half) * 2.0 / h as f32, d.light];
            self.vertices.extend([side(-1.0, -1.0), side(1.0, -1.0), side(1.0, 1.0), side(-1.0, 1.0)].as_flattened());
        }
        let n = self.vertices.len() / 12;
        self.need(n);
        unsafe {
            glUseProgram(self.dots);
            glBlendFunc(ONE, ONE);
            glBindVertexArray(self.lists[1]);
            glBindBuffer(ARRAY, self.points[1]);
            glBufferData(ARRAY, (self.vertices.len() * 4) as isize, self.vertices.as_ptr().cast(), STREAM);
            glDrawElements(TRIANGLES, n as i32 * 6, UINT, std::ptr::null());
        }
    }

    /// Una imagen entera. Sin personaje todavía, el fondo solo.
    pub fn draw(&mut self, actor: Option<&Actor>, look: &Look) {
        let [w, h] = look.size;
        unsafe {
            glViewport(0, 0, w, h);
            glDepthMask(1);
            glClear(0x4000 | 0x100);
            glDisable(DEPTH);
            glDisable(BLEND);
            glActiveTexture(0x84C0);
            glBindTexture(PICTURE, look.back);
            glUseProgram(self.back);
            glBindVertexArray(0);
            glDrawArrays(STRIP, 0, 4);
            glEnable(BLEND);
        }
        self.lights(look.behind, look.size);
        if let Some(actor) = actor {
            unsafe {
                glUseProgram(self.shade);
                glBlendFunc(ALPHA, REST);
                glBindVertexArray(0);
                glUniformMatrix4fv(self.eye[1], 1, 0, look.eye.as_ptr().cast());
                for [a, b, c, d] in look.shades {
                    glUniform4f(self.spot, *a, *b, *c, *d);
                    glDrawArrays(STRIP, 0, 4);
                }
                glDisable(BLEND);
                glEnable(DEPTH);
                glDepthFunc(LESS);
            }
            self.figure(actor, &look.eye);
            unsafe {
                glDisable(DEPTH);
                glEnable(BLEND);
            }
        }
        self.lights(look.before, look.size);
        unsafe { glBindVertexArray(0) };
    }

    fn figure(&mut self, actor: &Actor, eye: &[[f32; 4]; 4]) {
        unsafe {
            glUseProgram(self.paint);
            glUniformMatrix4fv(self.eye[0], 1, 0, eye.as_ptr().cast());
            glBindVertexArray(self.lists[0]);
            glBindBuffer(BONES, self.bones);
            glBufferData(BONES, size_of_val(actor.bones.as_slice()) as isize, actor.bones.as_ptr().cast(), STREAM);
            let mut first = 0;
            for (i, n) in self.counts.iter().enumerate() {
                if let Some(id) = self.art.get(i).and_then(|all| all.get(actor.frame(i))) {
                    glBindBufferRange(BONES, 0, self.bones, (i * ROOM) as isize, ROOM as isize);
                    glBindTexture(PICTURE, *id);
                    glDrawElements(TRIANGLES, *n as i32 * 6, UINT, (first * 6 * 4) as *const c_void);
                }
                first += n;
            }
        }
    }
}
