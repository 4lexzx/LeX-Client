//! Lo que se usa de OpenGL ES 3 y de EGL.

#![allow(non_snake_case)]

use std::ffi::{c_char, c_void};

pub const NONE: u32 = 0;
pub const TRIANGLES: u32 = 4;
pub const ZERO: u32 = 0;
pub const ONE: u32 = 1;
pub const ONE_MINUS_SRC_COLOR: u32 = 0x0301;
pub const ONE_MINUS_SRC_ALPHA: u32 = 0x0303;
pub const ONE_MINUS_DST_ALPHA: u32 = 0x0305;
pub const ONE_MINUS_DST_COLOR: u32 = 0x0307;
pub const CULL_FACE: u32 = 0x0B44;
pub const DEPTH_TEST: u32 = 0x0B71;
pub const STENCIL_TEST: u32 = 0x0B90;
pub const VIEWPORT: u32 = 0x0BA2;
pub const BLEND: u32 = 0x0BE2;
pub const SCISSOR_BOX: u32 = 0x0C10;
pub const SCISSOR_TEST: u32 = 0x0C11;
pub const COLOR_WRITEMASK: u32 = 0x0C23;
pub const UNPACK_ROW_LENGTH: u32 = 0x0CF2;
pub const UNPACK_SKIP_ROWS: u32 = 0x0CF3;
pub const UNPACK_SKIP_PIXELS: u32 = 0x0CF4;
pub const UNPACK_ALIGNMENT: u32 = 0x0CF5;
pub const PACK_ROW_LENGTH: u32 = 0x0D02;
pub const PACK_SKIP_ROWS: u32 = 0x0D03;
pub const PACK_SKIP_PIXELS: u32 = 0x0D04;
pub const PACK_ALIGNMENT: u32 = 0x0D05;
pub const TEXTURE_2D: u32 = 0x0DE1;
pub const UNSIGNED_BYTE: u32 = 0x1401;
pub const UNSIGNED_INT: u32 = 0x1405;
pub const FLOAT: u32 = 0x1406;
pub const RGBA: u32 = 0x1908;
pub const VERSION: u32 = 0x1F02;
pub const NEAREST: i32 = 0x2600;
pub const LINEAR: i32 = 0x2601;
pub const TEXTURE_MAG_FILTER: u32 = 0x2800;
pub const TEXTURE_MIN_FILTER: u32 = 0x2801;
pub const TEXTURE_WRAP_S: u32 = 0x2802;
pub const TEXTURE_WRAP_T: u32 = 0x2803;
pub const FUNC_ADD: u32 = 0x8006;
pub const BLEND_EQUATION_RGB: u32 = 0x8009;
pub const SAMPLE_ALPHA_TO_COVERAGE: u32 = 0x809E;
pub const SAMPLE_COVERAGE: u32 = 0x80A0;
pub const RGB8: u32 = 0x8051;
pub const RGBA8: u32 = 0x8058;
pub const TEXTURE_BINDING_2D: u32 = 0x8069;
pub const BLEND_DST_RGB: u32 = 0x80C8;
pub const BLEND_SRC_RGB: u32 = 0x80C9;
pub const BLEND_DST_ALPHA: u32 = 0x80CA;
pub const BLEND_SRC_ALPHA: u32 = 0x80CB;
pub const CLAMP_TO_EDGE: i32 = 0x812F;
pub const TEXTURE0: u32 = 0x84C0;
pub const ACTIVE_TEXTURE: u32 = 0x84E0;
pub const VERTEX_ARRAY_BINDING: u32 = 0x85B5;
pub const BLEND_EQUATION_ALPHA: u32 = 0x883D;
pub const ARRAY_BUFFER: u32 = 0x8892;
pub const ELEMENT_ARRAY_BUFFER: u32 = 0x8893;
pub const ARRAY_BUFFER_BINDING: u32 = 0x8894;
pub const STREAM_DRAW: u32 = 0x88E0;
pub const STREAM_READ: u32 = 0x88E1;
pub const PIXEL_PACK_BUFFER: u32 = 0x88EB;
pub const PIXEL_UNPACK_BUFFER: u32 = 0x88EC;
pub const PIXEL_PACK_BUFFER_BINDING: u32 = 0x88ED;
pub const PIXEL_UNPACK_BUFFER_BINDING: u32 = 0x88EF;
pub const SAMPLER_BINDING: u32 = 0x8919;
pub const FRAGMENT_SHADER: u32 = 0x8B30;
pub const VERTEX_SHADER: u32 = 0x8B31;
pub const COMPILE_STATUS: u32 = 0x8B81;
pub const LINK_STATUS: u32 = 0x8B82;
pub const CURRENT_PROGRAM: u32 = 0x8B8D;
pub const SRGB8: u32 = 0x8C41;
pub const RASTERIZER_DISCARD: u32 = 0x8C89;
pub const DRAW_FRAMEBUFFER_BINDING: u32 = 0x8CA6;
pub const READ_FRAMEBUFFER: u32 = 0x8CA8;
pub const DRAW_FRAMEBUFFER: u32 = 0x8CA9;
pub const READ_FRAMEBUFFER_BINDING: u32 = 0x8CAA;
pub const SYNC_GPU_COMMANDS_COMPLETE: u32 = 0x9117;
pub const TIMEOUT_EXPIRED: u32 = 0x911B;
pub const MAP_READ_BIT: u32 = 1;

pub const EGL_HEIGHT: i32 = 0x3056;
pub const EGL_WIDTH: i32 = 0x3057;
pub const EGL_GL_COLORSPACE: i32 = 0x309D;
pub const EGL_GL_COLORSPACE_SRGB: i32 = 0x3089;

#[link(name = "GLESv3")]
unsafe extern "C" {
    pub fn glGetIntegerv(name: u32, out: *mut i32);
    pub fn glGetBooleanv(name: u32, out: *mut u8);
    pub fn glGetString(name: u32) -> *const c_char;
    pub fn glGetError() -> u32;
    pub fn glIsEnabled(cap: u32) -> u8;
    pub fn glEnable(cap: u32);
    pub fn glDisable(cap: u32);
    pub fn glBlendFuncSeparate(src: u32, dst: u32, src_alpha: u32, dst_alpha: u32);
    pub fn glBlendEquationSeparate(color: u32, alpha: u32);
    pub fn glColorMask(r: u8, g: u8, b: u8, a: u8);
    pub fn glViewport(x: i32, y: i32, w: i32, h: i32);
    pub fn glScissor(x: i32, y: i32, w: i32, h: i32);

    pub fn glCreateShader(kind: u32) -> u32;
    pub fn glShaderSource(shader: u32, count: i32, texts: *const *const c_char, lengths: *const i32);
    pub fn glCompileShader(shader: u32);
    pub fn glGetShaderiv(shader: u32, name: u32, out: *mut i32);
    pub fn glGetShaderInfoLog(shader: u32, room: i32, len: *mut i32, out: *mut c_char);
    pub fn glDeleteShader(shader: u32);
    pub fn glCreateProgram() -> u32;
    pub fn glAttachShader(program: u32, shader: u32);
    pub fn glBindAttribLocation(program: u32, at: u32, name: *const c_char);
    pub fn glLinkProgram(program: u32);
    pub fn glGetProgramiv(program: u32, name: u32, out: *mut i32);
    pub fn glUseProgram(program: u32);
    pub fn glGetUniformLocation(program: u32, name: *const c_char) -> i32;
    pub fn glUniform1i(at: i32, v: i32);
    pub fn glUniform1f(at: i32, v: f32);
    pub fn glUniform2f(at: i32, x: f32, y: f32);

    pub fn glGenBuffers(n: i32, out: *mut u32);
    pub fn glBindBuffer(target: u32, buffer: u32);
    pub fn glBufferData(target: u32, size: isize, data: *const c_void, usage: u32);
    pub fn glDeleteBuffers(n: i32, all: *const u32);
    pub fn glMapBufferRange(target: u32, from: isize, size: isize, how: u32) -> *mut c_void;
    pub fn glUnmapBuffer(target: u32) -> u8;
    pub fn glFenceSync(what: u32, flags: u32) -> *mut c_void;
    pub fn glClientWaitSync(sync: *mut c_void, flags: u32, nanoseconds: u64) -> u32;
    pub fn glDeleteSync(sync: *mut c_void);
    pub fn glGenVertexArrays(n: i32, out: *mut u32);
    pub fn glBindVertexArray(array: u32);
    pub fn glEnableVertexAttribArray(at: u32);
    pub fn glVertexAttribPointer(at: u32, size: i32, kind: u32, normalized: u8, stride: i32, offset: *const c_void);
    pub fn glDrawElements(mode: u32, count: i32, kind: u32, offset: *const c_void);

    pub fn glGenTextures(n: i32, out: *mut u32);
    pub fn glDeleteTextures(n: i32, all: *const u32);
    pub fn glActiveTexture(unit: u32);
    pub fn glBindTexture(target: u32, texture: u32);
    pub fn glBindSampler(unit: u32, sampler: u32);
    pub fn glTexParameteri(target: u32, name: u32, v: i32);
    pub fn glTexStorage2D(target: u32, levels: i32, format: u32, w: i32, h: i32);
    pub fn glTexSubImage2D(target: u32, level: i32, x: i32, y: i32, w: i32, h: i32, format: u32, kind: u32, data: *const c_void);
    pub fn glCopyTexSubImage2D(target: u32, level: i32, x: i32, y: i32, from_x: i32, from_y: i32, w: i32, h: i32);
    pub fn glPixelStorei(name: u32, v: i32);
    pub fn glBindFramebuffer(target: u32, framebuffer: u32);
    pub fn glReadPixels(x: i32, y: i32, w: i32, h: i32, format: u32, kind: u32, out: *mut c_void);
}

#[link(name = "EGL")]
unsafe extern "C" {
    pub fn eglGetCurrentContext() -> *mut c_void;
    pub fn eglQuerySurface(display: *mut c_void, surface: *mut c_void, name: i32, out: *mut i32) -> u32;
}

pub fn integer(name: u32) -> i32 {
    let mut out = 0;
    unsafe { glGetIntegerv(name, &mut out) };
    out
}

/// Un dato de la superficie en la que dibuja el juego.
pub fn surface(display: *mut c_void, surface: *mut c_void, name: i32) -> Option<i32> {
    let mut out = 0;
    (unsafe { eglQuerySurface(display, surface, name, &mut out) } != 0).then_some(out)
}
