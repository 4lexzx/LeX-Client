//! Trabajo de más para la tarjeta gráfica, siempre el mismo: con él no llega a los FPS de la
//! pantalla, y así se puede medir cuánto le cuesta cada imagen del juego. Solo para probar.

use std::sync::atomic::{AtomicU32, Ordering};

use super::*;

/// Qué se salta LeX al dibujar, para ver cuánto cuesta cada cosa: 1 todo, 2 solo lo que se
/// dibuja, 4 subir los puntos, 8 preguntar por fallos, 16 todo lo que hace en un fotograma.
pub static WITHOUT: AtomicU32 = AtomicU32::new(0);
pub fn without(what: u32) -> bool {
    WITHOUT.load(Ordering::Relaxed) & what != 0
}

/// Vueltas que da cada punto.
pub static TURNS: AtomicU32 = AtomicU32::new(0);

const SIDE: i32 = 512;
const FRAMEBUFFER: u32 = 0x8D40;
const COLOR_ATTACHMENT0: u32 = 0x8CE0;

#[link(name = "GLESv3")]
unsafe extern "C" {
    fn glGenFramebuffers(n: i32, out: *mut u32);
    fn glFramebufferTexture2D(target: u32, at: u32, kind: u32, texture: u32, level: i32);
    fn glDrawArrays(mode: u32, first: i32, count: i32);
}

const TOP: &str = "#version 300 es
void main() { gl_Position = vec4(gl_VertexID == 1 ? 3.0 : -1.0, gl_VertexID == 2 ? 3.0 : -1.0, 0.0, 1.0); }
";
const INSIDE: &str = "#version 300 es
precision highp float;
uniform int n;
out vec4 o;
void main() {
  vec2 v = gl_FragCoord.xy * 0.01;
  for (int i = 0; i < n; i++) v = fract(v.yx * 1.7 + vec2(0.31, 0.17)) + v * 0.5;
  o = vec4(v, 0.0, 1.0);
}
";

pub struct Load {
    place: usize,
    program: u32,
    turns: i32,
    array: u32,
    target: u32,
}

static LOAD: std::sync::Mutex<Option<Load>> = std::sync::Mutex::new(None);

unsafe fn make(place: usize) -> Result<Load, String> {
    unsafe {
        let parts = [shader(VERTEX_SHADER, TOP)?, shader(FRAGMENT_SHADER, INSIDE)?];
        let program = glCreateProgram();
        for part in parts {
            glAttachShader(program, part);
        }
        glLinkProgram(program);
        let (mut array, mut target, mut texture) = (0, 0, 0);
        glGenVertexArrays(1, &mut array);
        glGenTextures(1, &mut texture);
        glBindTexture(TEXTURE_2D, texture);
        glTexStorage2D(TEXTURE_2D, 1, RGBA8, SIDE, SIDE);
        glGenFramebuffers(1, &mut target);
        glBindFramebuffer(FRAMEBUFFER, target);
        glFramebufferTexture2D(FRAMEBUFFER, COLOR_ATTACHMENT0, TEXTURE_2D, texture, 0);
        Ok(Load { place, program, turns: glGetUniformLocation(program, c"n".as_ptr()), array, target })
    }
}

pub fn burn() {
    let turns = TURNS.load(Ordering::Relaxed);
    if turns == 0 {
        return;
    }
    let state = State::save();
    unsafe {
        let place = context();
        let mut held = LOAD.lock().unwrap_or_else(|e| e.into_inner());
        if held.as_ref().is_none_or(|l| l.place != place) {
            match make(place) {
                Ok(new) => *held = Some(new),
                Err(e) => {
                    warning!("sin carga de prueba: {e}");
                    TURNS.store(0, Ordering::Relaxed);
                }
            }
        }
        if let Some(l) = held.as_ref() {
            glBindFramebuffer(DRAW_FRAMEBUFFER, l.target);
            glViewport(0, 0, SIDE, SIDE);
            for off in [DEPTH_TEST, STENCIL_TEST, CULL_FACE, RASTERIZER_DISCARD, SAMPLE_ALPHA_TO_COVERAGE, SAMPLE_COVERAGE, BLEND, SCISSOR_TEST] {
                glDisable(off);
            }
            glColorMask(1, 1, 1, 1);
            glUseProgram(l.program);
            glUniform1i(l.turns, turns as i32);
            glBindVertexArray(l.array);
            glDrawArrays(TRIANGLES, 0, 3);
        }
    }
    state.restore();
}

fn context() -> usize {
    unsafe { eglGetCurrentContext() as usize }
}

/// Lo que tarda la tarjeta gráfica: en lo del juego y en lo que pinta LeX.
pub mod clock {
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

    const TIME_ELAPSED: u32 = 0x88BF;
    const RESULT: u32 = 0x8866;
    const AVAILABLE: u32 = 0x8867;
    const RING: usize = 24;

    type Make = unsafe extern "C" fn(i32, *mut u32);
    type Begin = unsafe extern "C" fn(u32, u32);
    type End = unsafe extern "C" fn(u32);
    type Ask32 = unsafe extern "C" fn(u32, u32, *mut u32);
    type Ask64 = unsafe extern "C" fn(u32, u32, *mut u64);

    #[link(name = "EGL")]
    unsafe extern "C" {
        fn eglGetProcAddress(name: *const std::ffi::c_char) -> *const ();
    }

    struct Clock {
        place: usize,
        begin: Begin,
        end: End,
        ask32: Ask32,
        ask64: Ask64,
        names: [u32; RING],
        /// Los que se han pedido, por orden: cuál y de quién.
        asked: std::collections::VecDeque<(usize, usize)>,
        next: usize,
        open: bool,
    }

    pub static ON: AtomicBool = AtomicBool::new(false);
    /// Nanosegundos y cuántos: del juego y de LeX.
    pub static SUM: [[AtomicU64; 2]; 2] = [const { [const { AtomicU64::new(0) }; 2] }; 2];
    static CLOCK: std::sync::Mutex<Option<Clock>> = std::sync::Mutex::new(None);

    fn make(place: usize) -> Option<Clock> {
        unsafe {
            let find = |n: &std::ffi::CStr| Some(eglGetProcAddress(n.as_ptr())).filter(|p| !p.is_null());
            let all = [find(c"glGenQueriesEXT")?, find(c"glBeginQueryEXT")?, find(c"glEndQueryEXT")?, find(c"glGetQueryObjectuivEXT")?, find(c"glGetQueryObjectui64vEXT")?];
            let mut names = [0; RING];
            std::mem::transmute::<*const (), Make>(all[0])(RING as i32, names.as_mut_ptr());
            Some(Clock {
                place,
                begin: std::mem::transmute::<*const (), Begin>(all[1]),
                end: std::mem::transmute::<*const (), End>(all[2]),
                ask32: std::mem::transmute::<*const (), Ask32>(all[3]),
                ask64: std::mem::transmute::<*const (), Ask64>(all[4]),
                names,
                asked: Default::default(),
                next: 0,
                open: false,
            })
        }
    }

    /// Deja de contar lo de antes y empieza a contar para `whose`: 0 el juego, 1 LeX.
    pub fn turn(whose: usize) {
        if !ON.load(Ordering::Relaxed) {
            return;
        }
        let place = super::context();
        let mut held = CLOCK.lock().unwrap_or_else(|e| e.into_inner());
        if held.as_ref().is_none_or(|c| c.place != place) {
            *held = make(place);
            crate::info!("reloj de la tarjeta gráfica: {}", held.is_some());
            if held.is_none() {
                ON.store(false, Ordering::Relaxed);
            }
        }
        let Some(c) = held.as_mut() else { return };
        unsafe {
            if std::mem::take(&mut c.open) {
                (c.end)(TIME_ELAPSED);
            }
            while let Some(&(which, of)) = c.asked.front() {
                let mut ready = 0;
                (c.ask32)(c.names[which], AVAILABLE, &mut ready);
                if ready == 0 {
                    break;
                }
                let mut ns = 0;
                (c.ask64)(c.names[which], RESULT, &mut ns);
                if ns < 200_000_000 {
                    SUM[of][0].fetch_add(ns, Ordering::Relaxed);
                    SUM[of][1].fetch_add(1, Ordering::Relaxed);
                }
                c.asked.pop_front();
            }
            if c.asked.len() < RING - 1 {
                (c.begin)(TIME_ELAPSED, c.names[c.next]);
                c.asked.push_back((c.next, whose));
                c.next = (c.next + 1) % RING;
                c.open = true;
            }
        }
    }

    /// La media de cada uno desde la última vez, en milisegundos.
    pub fn take() -> [f64; 2] {
        SUM.each_ref().map(|[ns, n]| ns.swap(0, Ordering::Relaxed) as f64 / 1e6 / n.swap(0, Ordering::Relaxed).max(1) as f64)
    }
}
