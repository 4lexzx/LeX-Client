//! El pintor de OpenGL ES 3. Usa el mismo contexto que el juego, así que apunta
//! cómo tenía cada cosa y se la devuelve igual.

use std::collections::HashMap;
use std::ffi::CStr;
use std::mem::offset_of;

use egui::epaint::{ImageDelta, Primitive, Vertex};
use egui::{ClippedPrimitive, ImageData, TextureFilter, TextureId};
use lex_ui::kit::{INVERT, LIVE};

use super::gl::*;
use super::{Frame, live, sheet};
#[cfg(feature = "dev")]
#[path = "load.rs"]
pub mod load;
use crate::warning;

const VERTEX: &str = "#version 300 es
uniform vec2 inv;
in vec2 p; in vec2 uv; in vec4 c;
out vec4 col; out vec2 at;
void main() { gl_Position = vec4(p.x * inv.x - 1.0, 1.0 - p.y * inv.y, 0.0, 1.0); col = c; at = uv; }
";

/// `solid` es la imagen del propio juego: sin transparencia y de abajo arriba.
const FRAGMENT: &str = "#version 300 es
precision mediump float;
uniform sampler2D t;
uniform float solid;
in vec4 col; in highp vec2 at;
out vec4 o;
void main() {
  vec4 a = solid > 0.5 ? vec4(texture(t, vec2(at.x, 1.0 - at.y)).rgb, 1.0) : texture(t, at);
  o = col * a;
  OUT
}
";

/// Si la pantalla del juego espera luz en vez de color, se le da luz.
const LINEAR_OUT: &str = "if (o.a > 0.0) { vec3 s = min(o.rgb / o.a, 1.0); o.rgb = mix(s / 12.92, pow((s + 0.055) / 1.055, vec3(2.4)), step(0.04045, s)) * o.a; }";

struct Texture {
    size: [i32; 2],
    solid: bool,
    kept: Kept,
}

/// Dónde está una imagen en la tarjeta gráfica. Cambiar una que todavía se está usando obliga
/// al controlador a hacerle una copia entera, y eso son tirones y memoria.
enum Kept {
    /// La que cambia en cada fotograma se escribe en la que lleva más tiempo sin verse. La que
    /// se ve es la primera.
    Turns(Vec<u32>),
    /// Una hoja que se llena a trozos: dónde está cada uno, y su imagen.
    Sheet(Vec<[i32; 4]>, Vec<u32>),
}

/// Cuántas se turnan: la que se está dibujando, la que espera y la que ya se ha visto.
const TURNS: usize = 3;

impl Texture {
    fn names(&self) -> &[u32] {
        match &self.kept {
            Kept::Turns(names) | Kept::Sheet(_, names) => names,
        }
    }
    fn delete(self) {
        unsafe { glDeleteTextures(self.names().len() as i32, self.names().as_ptr()) };
    }
}

struct Draw {
    clip: [i32; 4],
    texture: TextureId,
    /// Qué trozo de la hoja.
    part: usize,
    first: usize,
    count: usize,
}

pub struct Painter {
    program: u32,
    inv: i32,
    solid: i32,
    array: u32,
    buffers: [u32; 2],
    textures: HashMap<TextureId, Texture>,
    draws: Vec<Draw>,
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
    srgb: bool,
    copying: Option<Copying>,
}

fn shader(kind: u32, text: &str) -> Result<u32, String> {
    unsafe {
        let s = glCreateShader(kind);
        glShaderSource(s, 1, &text.as_ptr().cast(), &(text.len() as i32));
        glCompileShader(s);
        let mut ok = 0;
        glGetShaderiv(s, COMPILE_STATUS, &mut ok);
        if ok == 0 {
            let mut why = [0; 512];
            glGetShaderInfoLog(s, 511, std::ptr::null_mut(), why.as_mut_ptr());
            glDeleteShader(s);
            return Err(CStr::from_ptr(why.as_ptr()).to_string_lossy().into_owned());
        }
        Ok(s)
    }
}

impl Painter {
    pub fn new(srgb: bool) -> Result<Painter, String> {
        let state = State::save();
        let made = unsafe { Self::make(srgb) };
        state.restore();
        made
    }

    unsafe fn make(srgb: bool) -> Result<Painter, String> {
        unsafe {
            let parts = [shader(VERTEX_SHADER, VERTEX)?, shader(FRAGMENT_SHADER, &FRAGMENT.replace("OUT", if srgb { LINEAR_OUT } else { "" }))?];
            let program = glCreateProgram();
            for part in parts {
                glAttachShader(program, part);
            }
            for (at, name) in [c"p", c"uv", c"c"].iter().enumerate() {
                glBindAttribLocation(program, at as u32, name.as_ptr());
            }
            glLinkProgram(program);
            for part in parts {
                glDeleteShader(part);
            }
            let mut ok = 0;
            glGetProgramiv(program, LINK_STATUS, &mut ok);
            if ok == 0 {
                return Err("los sombreadores no encajan".into());
            }
            glUseProgram(program);
            let place = |name: &CStr| glGetUniformLocation(program, name.as_ptr());
            glUniform1i(place(c"t"), 0);
            let (mut array, mut buffers) = (0, [0; 2]);
            glGenVertexArrays(1, &mut array);
            glGenBuffers(2, buffers.as_mut_ptr());
            glBindVertexArray(array);
            glBindBuffer(ARRAY_BUFFER, buffers[0]);
            glBindBuffer(ELEMENT_ARRAY_BUFFER, buffers[1]);
            let stride = size_of::<Vertex>() as i32;
            for (at, size, kind, normalized, offset) in [(0, 2, FLOAT, 0, offset_of!(Vertex, pos)), (1, 2, FLOAT, 0, offset_of!(Vertex, uv)), (2, 4, UNSIGNED_BYTE, 1, offset_of!(Vertex, color))] {
                glEnableVertexAttribArray(at);
                glVertexAttribPointer(at, size, kind, normalized, stride, offset as *const _);
            }
            Ok(Painter { program, inv: place(c"inv"), solid: place(c"solid"), array, buffers, textures: HashMap::new(), draws: Vec::new(), vertices: Vec::new(), indices: Vec::new(), srgb, copying: None })
        }
    }

    /// Dibuja un fotograma encima de lo que haya hecho el juego.
    pub fn paint(&mut self, frame: Frame, [width, height]: [i32; 2]) {
        if self.draws.is_empty() && frame.shapes.is_none_or(<[_]>::is_empty) && frame.textures.set.is_empty() && frame.textures.free.is_empty() && !live::waiting() {
            return;
        }
        #[cfg(feature = "dev")]
        if load::without(1) {
            return;
        }
        let state = State::save();
        #[cfg(feature = "dev")]
        {
            static LAST: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);
            if LAST.swap(state.framebuffers[0], std::sync::atomic::Ordering::Relaxed) != state.framebuffers[0] {
                crate::info!("el juego acaba en el lienzo {:?}, vista {:?}", state.framebuffers, state.viewport);
            }
            if load::without(2) {
                state.restore();
                return;
            }
        }
        unsafe {
            while glGetError() != NONE {}
            glActiveTexture(TEXTURE0);
            for (id, changes) in &frame.textures.set {
                for change in changes {
                    self.texture(*id, change);
                }
            }
            live::repaint();
            if let Some(shapes) = frame.shapes {
                self.gather(shapes, frame.scale, width, height);
            }
            if self.draws.iter().any(|d| d.texture == LIVE) {
                self.mirror(width, height);
            } else if let Some(old) = self.textures.remove(&LIVE) {
                old.delete();
            }
            self.draw(width, height, frame.scale);
            let wrong = glGetError();
            if wrong != NONE {
                static ONCE: std::sync::Once = std::sync::Once::new();
                ONCE.call_once(|| warning!("OpenGL se queja al dibujar: {wrong:#x}"));
            }
            for id in &frame.textures.free {
                if let Some(old) = self.textures.remove(id) {
                    old.delete();
                }
            }
        }
        state.restore();
    }

    /// Una imagen nueva, sin nada todavía, y puesta.
    unsafe fn new_name(format: u32, size: [i32; 2], nearest: bool) -> u32 {
        let mut name = 0;
        unsafe {
            glGenTextures(1, &mut name);
            glBindTexture(TEXTURE_2D, name);
            let filter = if nearest { NEAREST } else { LINEAR };
            for (what, v) in [(TEXTURE_MIN_FILTER, filter), (TEXTURE_MAG_FILTER, filter), (TEXTURE_WRAP_S, CLAMP_TO_EDGE), (TEXTURE_WRAP_T, CLAMP_TO_EDGE)] {
                glTexParameteri(TEXTURE_2D, what, v);
            }
            glTexStorage2D(TEXTURE_2D, 1, format, size[0], size[1]);
        }
        name
    }

    fn keep(&mut self, id: TextureId, size: [i32; 2], solid: bool, kept: Kept) {
        if let Some(old) = self.textures.insert(id, Texture { size, solid, kept }) {
            old.delete();
        }
    }

    unsafe fn texture(&mut self, id: TextureId, delta: &ImageDelta) {
        let ImageData::Color(image) = &delta.image;
        let size = image.resolution().map(|v| v as i32);
        if size[0] == 0 || size[1] == 0 {
            return;
        }
        let nearest = delta.options.magnification == TextureFilter::Nearest;
        let mut at = delta.pos.map(|p| p.map(|v| v as i32));
        unsafe {
            match (at, self.textures.get_mut(&id)) {
                (None, _) if sheet::blank(image) => return self.keep(id, size, false, Kept::Sheet(Vec::new(), Vec::new())),
                (None, _) => {
                    let name = Self::new_name(RGBA8, size, nearest);
                    self.keep(id, size, false, Kept::Turns(vec![name]));
                }
                (Some(_), None) => return,
                (Some([x, y]), Some(Texture { kept: Kept::Sheet(places, names), .. })) => {
                    let place = [x, y, size[0], size[1]];
                    match places.iter().position(|p| *p == place) {
                        Some(i) => glBindTexture(TEXTURE_2D, names[i]),
                        None => {
                            places.push(place);
                            names.push(Self::new_name(RGBA8, size, nearest));
                        }
                    }
                    at = None;
                }
                (Some([0, 0]), Some(Texture { kept: Kept::Turns(names), size: whole, .. })) if *whole == size => {
                    if names.len() < TURNS {
                        names.insert(0, Self::new_name(RGBA8, size, nearest));
                    } else {
                        names.rotate_right(1);
                        glBindTexture(TEXTURE_2D, names[0]);
                    }
                }
                (Some(_), Some(Texture { kept: Kept::Turns(names), .. })) => {
                    // Las demás no tienen lo de esta.
                    for old in names.drain(1..) {
                        glDeleteTextures(1, &old);
                    }
                    glBindTexture(TEXTURE_2D, names[0]);
                }
            }
            let [x, y] = at.unwrap_or([0, 0]);
            glTexSubImage2D(TEXTURE_2D, 0, x, y, size[0], size[1], RGBA, UNSIGNED_BYTE, image.pixels().as_ptr().cast());
        }
    }

    /// La imagen que acaba de hacer el juego, para las vistas previas.
    unsafe fn mirror(&mut self, w: i32, h: i32) {
        unsafe {
            if self.textures.get(&LIVE).is_none_or(|t| t.size != [w, h]) {
                let name = Self::new_name(if self.srgb { SRGB8 } else { RGB8 }, [w, h], false);
                self.keep(LIVE, [w, h], true, Kept::Turns(vec![name]));
            }
            glBindFramebuffer(READ_FRAMEBUFFER, 0);
            glBindTexture(TEXTURE_2D, self.textures[&LIVE].names()[0]);
            glCopyTexSubImage2D(TEXTURE_2D, 0, 0, 0, 0, 0, w, h);
        }
    }

    /// Junta todas las formas en dos listas: lo seguido con la misma imagen y el
    /// mismo recorte se dibuja de una vez.
    fn gather(&mut self, shapes: &[ClippedPrimitive], scale: f32, width: i32, height: i32) {
        self.draws.clear();
        self.vertices.clear();
        self.indices.clear();
        for s in shapes {
            let Primitive::Mesh(m) = &s.primitive else { continue };
            let c = s.clip_rect;
            let clip = [(c.min.x, width), (c.min.y, height), (c.max.x, width), (c.max.y, height)].map(|(v, most)| ((v * scale).round() as i32).clamp(0, most));
            if clip[2] <= clip[0] || clip[3] <= clip[1] || m.indices.is_empty() {
                continue;
            }
            let (draws, vertices, indices) = (&mut self.draws, &mut self.vertices, &mut self.indices);
            let mut drawn = |part: usize, first: usize, count: usize| match draws.last_mut() {
                Some(d) if d.clip == clip && d.texture == m.texture_id && d.part == part => d.count += count,
                _ => draws.push(Draw { clip, texture: m.texture_id, part, first, count }),
            };
            if let Some(Texture { size, kept: Kept::Sheet(places, _), .. }) = self.textures.get(&m.texture_id) {
                sheet::split(m, *size, places, |part, three| {
                    let base = vertices.len() as u32;
                    vertices.extend_from_slice(&three);
                    indices.extend([base, base + 1, base + 2]);
                    drawn(part, indices.len() - 3, 3);
                });
                continue;
            }
            let (first, base) = (indices.len(), vertices.len() as u32);
            vertices.extend_from_slice(&m.vertices);
            indices.extend(m.indices.iter().map(|i| i + base));
            drawn(0, first, m.indices.len());
        }
        if self.indices.is_empty() {
            return;
        }
        #[cfg(feature = "dev")]
        {
            static MOST: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            if MOST.fetch_max(self.vertices.len(), std::sync::atomic::Ordering::Relaxed) < self.vertices.len() {
                crate::info!("lo más que ha dibujado LeX: {} puntos, {} índices, {} dibujos", self.vertices.len(), self.indices.len(), self.draws.len());
            }
            if load::without(4) {
                return;
            }
        }
        unsafe {
            glBindVertexArray(self.array);
            glBindBuffer(ARRAY_BUFFER, self.buffers[0]);
            glBufferData(ARRAY_BUFFER, size_of_val(self.vertices.as_slice()) as isize, self.vertices.as_ptr().cast(), STREAM_DRAW);
            glBufferData(ELEMENT_ARRAY_BUFFER, size_of_val(self.indices.as_slice()) as isize, self.indices.as_ptr().cast(), STREAM_DRAW);
        }
    }

    unsafe fn draw(&self, width: i32, height: i32, scale: f32) {
        if self.draws.is_empty() {
            return;
        }
        unsafe {
            glBindFramebuffer(DRAW_FRAMEBUFFER, 0);
            glViewport(0, 0, width, height);
            for off in [DEPTH_TEST, STENCIL_TEST, CULL_FACE, RASTERIZER_DISCARD, SAMPLE_ALPHA_TO_COVERAGE, SAMPLE_COVERAGE] {
                glDisable(off);
            }
            glEnable(BLEND);
            glEnable(SCISSOR_TEST);
            glColorMask(1, 1, 1, 1);
            glBlendEquationSeparate(FUNC_ADD, FUNC_ADD);
            glUseProgram(self.program);
            glUniform2f(self.inv, 2.0 * scale / width as f32, 2.0 * scale / height as f32);
            glBindSampler(0, 0);
            glBindVertexArray(self.array);
            let (mut bound, mut mode) = (None, None);
            for d in &self.draws {
                let invert = d.texture == INVERT;
                let Some(t) = self.textures.get(if invert { &TextureId::Managed(0) } else { &d.texture }) else { continue };
                let Some(name) = t.names().get(d.part) else { continue };
                if mode.replace(invert) != Some(invert) {
                    if invert {
                        glBlendFuncSeparate(ONE_MINUS_DST_COLOR, ONE_MINUS_SRC_COLOR, ZERO, ONE);
                    } else {
                        glBlendFuncSeparate(ONE, ONE_MINUS_SRC_ALPHA, ONE_MINUS_DST_ALPHA, ONE);
                    }
                }
                if bound.replace(*name) != Some(*name) {
                    glBindTexture(TEXTURE_2D, *name);
                    glUniform1f(self.solid, f32::from(u8::from(t.solid)));
                }
                let [left, top, right, bottom] = d.clip;
                glScissor(left, height - bottom, right - left, bottom - top);
                glDrawElements(TRIANGLES, d.count as i32, UNSIGNED_INT, (d.first * 4) as *const _);
            }
        }
    }

    /// Pide lo que hay ahora mismo en la imagen del juego. Esperar a que la tarjeta lo copie
    /// sería un tirón: se recoge unos fotogramas después.
    pub fn capture(&mut self, size: [i32; 2]) {
        let state = State::save();
        let mut buffer = 0;
        unsafe {
            glGenBuffers(1, &mut buffer);
            glBindFramebuffer(READ_FRAMEBUFFER, 0);
            glBindBuffer(PIXEL_PACK_BUFFER, buffer);
            glBufferData(PIXEL_PACK_BUFFER, room(size) as isize, std::ptr::null(), STREAM_READ);
            for (name, v) in [(PACK_ALIGNMENT, 4), (PACK_ROW_LENGTH, 0), (PACK_SKIP_ROWS, 0), (PACK_SKIP_PIXELS, 0)] {
                glPixelStorei(name, v);
            }
            glReadPixels(0, 0, size[0], size[1], RGBA, UNSIGNED_BYTE, std::ptr::null_mut());
            self.copying = Some(Copying { buffer, done: glFenceSync(SYNC_GPU_COMMANDS_COMPLETE, 0) as usize, size, looked: 0 });
        }
        state.restore();
    }

    /// Lo que se pidió, cuando ya está: como lo da OpenGL, y vacío si no ha podido ser.
    pub fn captured(&mut self) -> Option<([i32; 2], Vec<u8>)> {
        let c = self.copying.as_mut()?;
        c.looked += 1;
        // Con un límite: si no avisara nunca, no habría más capturas.
        if unsafe { glClientWaitSync(c.done as _, 0, 0) } == TIMEOUT_EXPIRED && c.looked < 60 {
            return None;
        }
        let Copying { buffer, done, size, .. } = self.copying.take()?;
        let state = State::save();
        let raw = unsafe {
            glBindBuffer(PIXEL_PACK_BUFFER, buffer);
            let from = glMapBufferRange(PIXEL_PACK_BUFFER, 0, room(size) as isize, MAP_READ_BIT);
            let raw = if from.is_null() { Vec::new() } else { std::slice::from_raw_parts(from.cast::<u8>(), room(size)).to_vec() };
            glUnmapBuffer(PIXEL_PACK_BUFFER);
            glDeleteBuffers(1, &buffer);
            glDeleteSync(done as _);
            raw
        };
        state.restore();
        Some((size, raw))
    }
}

/// Una captura que la tarjeta está copiando.
struct Copying {
    buffer: u32,
    /// Por donde avisa de que ha terminado (`GLsync`).
    done: usize,
    size: [i32; 2],
    looked: u32,
}

/// Lo que ocupa una imagen de este tamaño.
fn room([w, h]: [i32; 2]) -> usize {
    (w * h * 4) as usize
}

/// Lo que el juego tenía puesto: se devuelve tal cual después de dibujar.
struct State {
    program: i32,
    array: i32,
    vertices: i32,
    unit: i32,
    texture: i32,
    sampler: i32,
    framebuffers: [i32; 2],
    buffers: [i32; 2],
    pixels: [i32; STORED.len()],
    switches: [bool; SWITCHES.len()],
    blend: [i32; 4],
    equation: [i32; 2],
    mask: [u8; 4],
    viewport: [i32; 4],
    scissor: [i32; 4],
}

const STORED: [u32; 8] = [UNPACK_ALIGNMENT, UNPACK_ROW_LENGTH, UNPACK_SKIP_ROWS, UNPACK_SKIP_PIXELS, PACK_ALIGNMENT, PACK_ROW_LENGTH, PACK_SKIP_ROWS, PACK_SKIP_PIXELS];
const SWITCHES: [u32; 8] = [BLEND, SCISSOR_TEST, DEPTH_TEST, STENCIL_TEST, CULL_FACE, RASTERIZER_DISCARD, SAMPLE_ALPHA_TO_COVERAGE, SAMPLE_COVERAGE];

impl State {
    /// La apunta y deja lo de subir imágenes como lo espera LeX.
    fn save() -> State {
        let four = |name: u32| {
            let mut out = [0; 4];
            unsafe { glGetIntegerv(name, out.as_mut_ptr()) };
            out
        };
        let unit = integer(ACTIVE_TEXTURE);
        unsafe { glActiveTexture(TEXTURE0) };
        let mut mask = [1; 4];
        unsafe { glGetBooleanv(COLOR_WRITEMASK, mask.as_mut_ptr()) };
        let state = State {
            program: integer(CURRENT_PROGRAM),
            array: integer(VERTEX_ARRAY_BINDING),
            vertices: integer(ARRAY_BUFFER_BINDING),
            unit,
            texture: integer(TEXTURE_BINDING_2D),
            sampler: integer(SAMPLER_BINDING),
            framebuffers: [DRAW_FRAMEBUFFER_BINDING, READ_FRAMEBUFFER_BINDING].map(integer),
            buffers: [PIXEL_UNPACK_BUFFER_BINDING, PIXEL_PACK_BUFFER_BINDING].map(integer),
            pixels: STORED.map(integer),
            switches: SWITCHES.map(|s| unsafe { glIsEnabled(s) } != 0),
            blend: [BLEND_SRC_RGB, BLEND_DST_RGB, BLEND_SRC_ALPHA, BLEND_DST_ALPHA].map(integer),
            equation: [BLEND_EQUATION_RGB, BLEND_EQUATION_ALPHA].map(integer),
            mask,
            viewport: four(VIEWPORT),
            scissor: four(SCISSOR_BOX),
        };
        unsafe {
            glBindBuffer(PIXEL_UNPACK_BUFFER, 0);
            for (name, v) in [(UNPACK_ALIGNMENT, 4), (UNPACK_ROW_LENGTH, 0), (UNPACK_SKIP_ROWS, 0), (UNPACK_SKIP_PIXELS, 0)] {
                glPixelStorei(name, v);
            }
        }
        state
    }

    fn restore(self) {
        unsafe {
            glUseProgram(self.program as u32);
            glBindVertexArray(self.array as u32);
            glBindBuffer(ARRAY_BUFFER, self.vertices as u32);
            glActiveTexture(TEXTURE0);
            glBindTexture(TEXTURE_2D, self.texture as u32);
            glBindSampler(0, self.sampler as u32);
            glActiveTexture(self.unit as u32);
            glBindFramebuffer(DRAW_FRAMEBUFFER, self.framebuffers[0] as u32);
            glBindFramebuffer(READ_FRAMEBUFFER, self.framebuffers[1] as u32);
            glBindBuffer(PIXEL_UNPACK_BUFFER, self.buffers[0] as u32);
            glBindBuffer(PIXEL_PACK_BUFFER, self.buffers[1] as u32);
            for (name, v) in STORED.iter().zip(self.pixels) {
                glPixelStorei(*name, v);
            }
            for (name, on) in SWITCHES.iter().zip(self.switches) {
                if on { glEnable(*name) } else { glDisable(*name) }
            }
            let [src, dst, src_alpha, dst_alpha] = self.blend.map(|v| v as u32);
            glBlendFuncSeparate(src, dst, src_alpha, dst_alpha);
            glBlendEquationSeparate(self.equation[0] as u32, self.equation[1] as u32);
            let [r, g, b, a] = self.mask;
            glColorMask(r, g, b, a);
            let ([x, y, w, h], [cx, cy, cw, ch]) = (self.viewport, self.scissor);
            glViewport(x, y, w, h);
            glScissor(cx, cy, cw, ch);
        }
    }
}
