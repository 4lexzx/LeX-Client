//! El dibujo: un paisaje de cuadros, los mandos donde los tiene Minecraft y las tres
//! imágenes que LeX repinta en vivo.

use std::ffi::{CString, c_char, c_void};
use std::ptr::{null, null_mut};
use std::time::Instant;

use crate::gl::{self, *};
use crate::{CHANGED, say, screen, shared};

type Handle = *mut c_void;

#[link(name = "EGL")]
unsafe extern "C" {
    fn eglGetDisplay(native: Handle) -> Handle;
    fn eglInitialize(display: Handle, major: *mut i32, minor: *mut i32) -> u32;
    fn eglChooseConfig(display: Handle, wanted: *const i32, out: *mut Handle, room: i32, count: *mut i32) -> u32;
    fn eglCreateContext(display: Handle, config: Handle, share: Handle, wanted: *const i32) -> Handle;
    fn eglCreateWindowSurface(display: Handle, config: Handle, window: Handle, wanted: *const i32) -> Handle;
    fn eglDestroySurface(display: Handle, surface: Handle) -> u32;
    fn eglMakeCurrent(display: Handle, draw: Handle, read: Handle, context: Handle) -> u32;
    fn eglSwapBuffers(display: Handle, surface: Handle) -> u32;
    fn eglGetError() -> i32;
}

#[link(name = "GLESv3")]
unsafe extern "C" {
    fn glClear(what: u32);
    fn glClearColor(r: f32, g: f32, b: f32, a: f32);
    fn glUniform4f(at: i32, x: f32, y: f32, z: f32, w: f32);
    fn glDrawArrays(mode: u32, first: i32, count: i32);
    fn glTexImage2D(target: u32, level: i32, inner: i32, w: i32, h: i32, border: i32, format: u32, kind: u32, data: *const c_void);
    fn glGenSamplers(n: i32, out: *mut u32);
    fn glGenFramebuffers(n: i32, out: *mut u32);
    fn glFramebufferTexture2D(target: u32, at: u32, kind: u32, texture: u32, level: i32);
}

const COLOR: u32 = 0x4000;
const STRIP: u32 = 5;
const DEPTH_WRITEMASK: u32 = 0x0B72;
const ELEMENT_BUFFER_BINDING: u32 = 0x8895;
const FUNC_REVERSE_SUBTRACT: u32 = 0x800B;
const COLOR_ATTACHMENT: u32 = 0x8CE0;

/// Todo lo que LeX toca de OpenGL y tiene que devolver como estaba.
const STATE: [(&str, u32, usize); 30] = [
    ("programa", CURRENT_PROGRAM, 1),
    ("vértices", VERTEX_ARRAY_BINDING, 1),
    ("búfer", ARRAY_BUFFER_BINDING, 1),
    ("búfer de índices", ELEMENT_BUFFER_BINDING, 1),
    ("unidad", ACTIVE_TEXTURE, 1),
    ("encuadre", VIEWPORT, 4),
    ("recorte", SCISSOR_BOX, 4),
    ("mezcla", BLEND, 1),
    ("con recorte", SCISSOR_TEST, 1),
    ("profundidad", DEPTH_TEST, 1),
    ("escribe profundidad", DEPTH_WRITEMASK, 1),
    ("caras", CULL_FACE, 1),
    ("plantilla", STENCIL_TEST, 1),
    ("descarta", RASTERIZER_DISCARD, 1),
    ("cobertura", SAMPLE_ALPHA_TO_COVERAGE, 1),
    ("mezcla: suma", BLEND_EQUATION_RGB, 1),
    ("mezcla: suma del alfa", BLEND_EQUATION_ALPHA, 1),
    ("mezcla: origen", BLEND_SRC_RGB, 1),
    ("mezcla: destino", BLEND_DST_RGB, 1),
    ("mezcla: origen del alfa", BLEND_SRC_ALPHA, 1),
    ("mezcla: destino del alfa", BLEND_DST_ALPHA, 1),
    ("colores", COLOR_WRITEMASK, 4),
    ("búfer de subida", PIXEL_UNPACK_BUFFER_BINDING, 1),
    ("búfer de bajada", PIXEL_PACK_BUFFER_BINDING, 1),
    ("subida: fila", UNPACK_ROW_LENGTH, 1),
    ("subida: orden", UNPACK_ALIGNMENT, 1),
    ("bajada: fila", PACK_ROW_LENGTH, 1),
    ("bajada: orden", PACK_ALIGNMENT, 1),
    ("lienzo", DRAW_FRAMEBUFFER_BINDING, 1),
    ("lienzo que se lee", READ_FRAMEBUFFER_BINDING, 1),
];

fn state() -> Vec<(&'static str, Vec<i32>)> {
    let mut out: Vec<_> = STATE
        .iter()
        .map(|&(name, what, n)| {
            let mut v = vec![0; n];
            unsafe { glGetIntegerv(what, v.as_mut_ptr()) };
            (name, v)
        })
        .collect();
    let unit = integer(ACTIVE_TEXTURE) as u32;
    for (i, name) in ["imagen 0", "imagen 1", "imagen 2", "imagen 3"].into_iter().enumerate() {
        unsafe { glActiveTexture(TEXTURE0 + i as u32) };
        out.push((name, vec![integer(TEXTURE_BINDING_2D), integer(SAMPLER_BINDING)]));
    }
    unsafe { glActiveTexture(unit) };
    out
}

struct Eye {
    display: Handle,
    config: Handle,
    context: Handle,
    surface: Handle,
    size: [i32; 2],
}

impl Eye {
    unsafe fn new() -> Option<Eye> {
        unsafe {
            let display = eglGetDisplay(null_mut());
            let (mut a, mut b) = (0, 0);
            eglInitialize(display, &mut a, &mut b);
            // Rojo, verde, azul y alfa de 8, profundidad de 24, para ventanas y ES 3.
            let wanted = [0x3024, 8, 0x3023, 8, 0x3022, 8, 0x3021, 8, 0x3025, 24, 0x3033, 4, 0x3040, 0x40, 0x3038];
            let (mut config, mut count) = (null_mut(), 0);
            if eglChooseConfig(display, wanted.as_ptr(), &mut config, 1, &mut count) == 0 || count == 0 {
                say!("no hay dónde dibujar ({:#x})", eglGetError());
                return None;
            }
            let context = eglCreateContext(display, config, null_mut(), [0x3098, 3, 0x3038].as_ptr());
            Some(Eye { display, config, context, surface: null_mut(), size: [0; 2] })
        }
    }

    unsafe fn look(&mut self, window: Handle) -> bool {
        unsafe {
            if !self.surface.is_null() {
                eglMakeCurrent(self.display, null_mut(), null_mut(), null_mut());
                eglDestroySurface(self.display, self.surface);
                self.surface = null_mut();
            }
            if window.is_null() {
                return false;
            }
            self.surface = eglCreateWindowSurface(self.display, self.config, window, [0x3038].as_ptr());
            if eglMakeCurrent(self.display, self.surface, self.surface, self.context) == 0 {
                say!("no se puede dibujar en la ventana ({:#x})", eglGetError());
                return false;
            }
            true
        }
    }
}

struct Scene {
    program: u32,
    place: i32,
    array: u32,
    buffers: [u32; 2],
    sampler: u32,
    canvas: u32,
    /// Las que LeX repinta: la mira y los dos brillos. Y una que es solo del juego.
    live: [u32; 4],
}

const SIDES: [i32; 4] = [67, 139, 141, 16];

unsafe fn shader(kind: u32, text: &str) -> u32 {
    unsafe {
        let s = glCreateShader(kind);
        let text = CString::new(text).unwrap_or_default();
        glShaderSource(s, 1, &text.as_ptr(), null());
        glCompileShader(s);
        let (mut ok, mut note) = (0, vec![0u8; 512]);
        glGetShaderiv(s, COMPILE_STATUS, &mut ok);
        if ok == 0 {
            glGetShaderInfoLog(s, 512, null_mut(), note.as_mut_ptr().cast::<c_char>());
            say!("programa: {}", String::from_utf8_lossy(&note));
        }
        s
    }
}

impl Scene {
    unsafe fn new() -> Scene {
        unsafe {
            let program = glCreateProgram();
            glAttachShader(program, shader(VERTEX_SHADER, "#version 300 es\nuniform vec4 place;\nlayout(location=0) in vec2 at;\nout vec2 uv;\nvoid main() { uv = at; gl_Position = vec4(place.xy + at * place.zw, 0.5, 1.0); }"));
            glAttachShader(program, shader(FRAGMENT_SHADER, "#version 300 es\nprecision mediump float;\nuniform sampler2D image;\nin vec2 uv;\nout vec4 color;\nvoid main() { color = texture(image, uv); }"));
            glLinkProgram(program);
            let place = glGetUniformLocation(program, c"place".as_ptr());
            let (mut array, mut buffers, mut sampler, mut canvas, mut live) = (0, [0; 2], 0, 0, [0; 4]);
            glGenVertexArrays(1, &mut array);
            glBindVertexArray(array);
            glGenBuffers(2, buffers.as_mut_ptr());
            glBindBuffer(ARRAY_BUFFER, buffers[0]);
            let corners: [f32; 8] = [0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0];
            glBufferData(ARRAY_BUFFER, 32, corners.as_ptr().cast(), 0x88E4);
            glEnableVertexAttribArray(0);
            glVertexAttribPointer(0, 2, FLOAT, 0, 0, null());
            // Uno para subir imágenes, que el juego deja puesto.
            glBindBuffer(PIXEL_UNPACK_BUFFER, buffers[1]);
            glBufferData(PIXEL_UNPACK_BUFFER, 4096, null(), 0x88E4);
            glBindBuffer(PIXEL_UNPACK_BUFFER, 0);
            glGenSamplers(1, &mut sampler);
            glGenFramebuffers(1, &mut canvas);
            glGenTextures(4, live.as_mut_ptr());
            for (i, (name, side)) in live.iter().zip(SIDES).enumerate() {
                glBindTexture(TEXTURE_2D, *name);
                let image = vec![[255u8, 0, 255, 255]; (side * side) as usize];
                // Las dos maneras de dar tamaño a una imagen.
                if i % 2 == 0 {
                    glTexImage2D(TEXTURE_2D, 0, RGBA as i32, side, side, 0, RGBA, UNSIGNED_BYTE, image.as_ptr().cast());
                } else {
                    glTexStorage2D(TEXTURE_2D, 4, RGBA8, side, side);
                    glTexSubImage2D(TEXTURE_2D, 0, 0, 0, side, side, RGBA, UNSIGNED_BYTE, image.as_ptr().cast());
                }
                glTexParameteri(TEXTURE_2D, TEXTURE_MIN_FILTER, NEAREST);
                glTexParameteri(TEXTURE_2D, TEXTURE_MAG_FILTER, NEAREST);
            }
            Scene { program, place, array, buffers, sampler, canvas, live }
        }
    }

    /// Un cuadro de un color. `r`: en píxeles, desde arriba a la izquierda.
    unsafe fn fill(&self, size: [i32; 2], r: [f32; 4], c: [u8; 3]) {
        let [x, y, w, h] = r.map(|v| v.round() as i32);
        unsafe {
            glScissor(x, size[1] - y - h, w.max(0), h.max(0));
            glClearColor(f32::from(c[0]) / 255.0, f32::from(c[1]) / 255.0, f32::from(c[2]) / 255.0, 1.0);
            glClear(COLOR);
        }
    }

    unsafe fn draw(&self, size: [i32; 2], time: f32, inside: bool) {
        let [w, h] = size.map(|v| v as f32);
        unsafe {
            glBindFramebuffer(DRAW_FRAMEBUFFER, 0);
            glViewport(0, 0, size[0], size[1]);
            glColorMask(1, 1, 1, 1);
            glEnable(SCISSOR_TEST);
            let sky = if inside { [122, 168, 235] } else { [70, 60, 110] };
            self.fill(size, [0.0, 0.0, w, h], sky);
            for i in 0..14 {
                let tall = h * (0.10 + 0.07 * ((i * 7 % 5) as f32));
                self.fill(size, [w * i as f32 / 14.0, h * 0.56 - tall, w / 14.0 + 1.0, tall], [86 + i * 3, 122, 76]);
            }
            self.fill(size, [0.0, h * 0.56, w, h * 0.44], [104, 150, 70]);
            // Nubes que se mueven: así se ve que no se queda parado.
            for i in 0..5 {
                let x = (time * 40.0 + i as f32 * w * 0.27) % (w * 1.2) - w * 0.2;
                self.fill(size, [x, h * (0.06 + 0.05 * (i % 3) as f32), w * 0.12, h * 0.035], [240, 244, 250]);
            }
            if inside {
                let k = (size[0] / 320).min(size[1] / 240).max(1) as f32;
                let left = w / 2.0 - 91.0 * k;
                self.fill(size, [left, h - 22.0 * k, 182.0 * k, 22.0 * k], [30, 30, 30]);
                for i in 0..9 {
                    self.fill(size, [left + (3.0 + 20.0 * i as f32) * k, h - 19.0 * k, 16.0 * k, 16.0 * k], [118, 118, 118]);
                }
                // La palanca y el salto.
                self.fill(size, [w * 0.07, h * 0.62, h * 0.26, h * 0.26], [150, 150, 150]);
                self.fill(size, [w * 0.86, h * 0.68, h * 0.14, h * 0.14], [150, 150, 150]);
            }
            for [x, y] in shared().fingers.iter().flatten() {
                self.fill(size, [x - 24.0, y - 24.0, 48.0, 48.0], [255, 255, 255]);
            }
            glDisable(SCISSOR_TEST);
            glUseProgram(self.program);
            glBindVertexArray(self.array);
            glActiveTexture(TEXTURE0);
            glBindSampler(0, 0);
            glEnable(BLEND);
            glBlendEquationSeparate(FUNC_ADD, FUNC_ADD);
            glBlendFuncSeparate(0x0302, ONE_MINUS_SRC_ALPHA, ONE, ONE_MINUS_SRC_ALPHA);
            // La mira, solo jugando, y debajo de ella las otras tres.
            for (i, (name, side)) in self.live.iter().zip(SIDES).enumerate() {
                if i == 0 && !inside {
                    continue;
                }
                glBindTexture(TEXTURE_2D, *name);
                let (pw, ph) = (side as f32 / w * 2.0, side as f32 / h * 2.0);
                let (x, y) = if i == 0 { (-pw / 2.0, -ph / 2.0) } else { (-0.2 + 0.14 * i as f32, 0.45) };
                glUniform4f(self.place, x, y, pw, ph);
                glDrawArrays(STRIP, 0, 4);
            }
        }
    }

    /// Lo deja todo de una forma que LeX no se espera.
    unsafe fn mess(&self) {
        unsafe {
            glActiveTexture(TEXTURE0);
            glBindSampler(0, self.sampler);
            glActiveTexture(TEXTURE0 + 3);
            glBindTexture(TEXTURE_2D, self.live[3]);
            glBlendEquationSeparate(FUNC_REVERSE_SUBTRACT, FUNC_ADD);
            glBlendFuncSeparate(ZERO, ONE, ONE, ZERO);
            glEnable(SCISSOR_TEST);
            glScissor(11, 13, 17, 19);
            glViewport(5, 6, 70, 80);
            glEnable(DEPTH_TEST);
            glEnable(CULL_FACE);
            glColorMask(1, 0, 1, 1);
            glBindBuffer(ARRAY_BUFFER, self.buffers[0]);
            glBindBuffer(PIXEL_UNPACK_BUFFER, self.buffers[1]);
            glPixelStorei(UNPACK_ROW_LENGTH, 77);
            glPixelStorei(PACK_ALIGNMENT, 8);
            glPixelStorei(UNPACK_ALIGNMENT, 2);
        }
    }

    unsafe fn tidy(&self) {
        unsafe {
            glDisable(DEPTH_TEST);
            glDisable(CULL_FACE);
            glColorMask(1, 1, 1, 1);
            glBindBuffer(PIXEL_UNPACK_BUFFER, 0);
            glPixelStorei(UNPACK_ROW_LENGTH, 0);
            glPixelStorei(PACK_ALIGNMENT, 4);
            glPixelStorei(UNPACK_ALIGNMENT, 4);
        }
    }

    /// El color medio de cada imagen: al empezar, todas son rosas.
    unsafe fn colors(&self) -> Vec<[u32; 4]> {
        let read = |(name, side): (&u32, i32)| unsafe {
            glFramebufferTexture2D(READ_FRAMEBUFFER, COLOR_ATTACHMENT, TEXTURE_2D, *name, 0);
            let mut px = vec![[0u8; 4]; (side * side) as usize];
            glReadPixels(0, 0, side, side, RGBA, UNSIGNED_BYTE, px.as_mut_ptr().cast());
            let sum = px.iter().fold([0u32; 4], |s, p| std::array::from_fn(|i| s[i] + u32::from(p[i])));
            sum.map(|v| v / px.len() as u32)
        };
        unsafe {
            glBindFramebuffer(READ_FRAMEBUFFER, self.canvas);
            let out = self.live.iter().zip(SIDES).map(read).collect();
            glBindFramebuffer(READ_FRAMEBUFFER, 0);
            out
        }
    }
}

pub fn run() {
    let Some(mut eye) = (unsafe { Eye::new() }) else { return };
    let (mut scene, mut told, start) = (None, Vec::new(), Instant::now());
    let (mut frames, mut since, mut slow, mut inside, mut last) = (0u64, Instant::now(), 0.0f32, 1, Instant::now());
    loop {
        {
            let mut s = shared();
            while s.window != s.using || s.window == 0 {
                if s.window != s.using {
                    let ok = unsafe { eye.look(s.window as Handle) };
                    s.using = if ok { s.window } else { 0 };
                    if !ok {
                        s.window = 0;
                    }
                    CHANGED.notify_all();
                }
                if s.window == 0 {
                    s = CHANGED.wait(s).unwrap_or_else(|e| e.into_inner());
                }
            }
        }
        unsafe {
            eye.size = [EGL_WIDTH, EGL_HEIGHT].map(|w| gl::surface(eye.display, eye.surface, w).unwrap_or(0));
            let scene = scene.get_or_insert_with(|| {
                say!("ventana de {:?}, {:?}", eye.size, std::ffi::CStr::from_ptr(glGetString(VERSION)));
                Scene::new()
            });
            if frames % 20 == 0 {
                inside = screen();
            }
            scene.draw(eye.size, start.elapsed().as_secs_f32(), inside == 1);
            scene.mess();
            let before = state();
            let wrong = glGetError();
            eglSwapBuffers(eye.display, eye.surface);
            let after = state();
            for ((name, a), (_, b)) in before.iter().zip(&after).filter(|(a, b)| a != b) {
                if !told.contains(name) {
                    told.push(name);
                    say!("MAL: LeX cambia «{name}»: {a:?} -> {b:?}");
                }
            }
            let error = glGetError();
            if (wrong, error) != (0, 0) && !told.contains(&"error") {
                told.push("error");
                say!("MAL: OpenGL da {wrong:#x} antes y {error:#x} después");
            }
            scene.tidy();
            slow = slow.max(last.elapsed().as_secs_f32() * 1000.0);
            last = Instant::now();
            frames += 1;
            if frames % 300 == 0 {
                say!("{frames} imágenes, {:.0} por segundo, la más lenta {slow:.0} ms; estado {}; imágenes en vivo {:?}", 300.0 / since.elapsed().as_secs_f32(), if told.is_empty() { "bien" } else { "MAL" }, scene.colors());
                (since, slow) = (Instant::now(), 0.0);
            }
        }
    }
}
