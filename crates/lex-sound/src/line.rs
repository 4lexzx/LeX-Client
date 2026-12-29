//! La línea por la que sale el sonido: WASAPI compartido, lo más directo que da Windows
//! sin quitarle los altavoces a nadie. Los objetos se llaman por su tabla: son cuatro.

use std::ffi::c_void;
use std::ptr::{null, null_mut};

use crate::mixer::Mixer;

#[repr(C)]
struct Guid(u32, u16, u16, [u8; 8]);
const ENUMERATOR: Guid = Guid(0xBCDE_0395, 0xE52F, 0x467C, [0x8E, 0x3D, 0xC4, 0x57, 0x92, 0x91, 0x69, 0x2E]);
const I_ENUMERATOR: Guid = Guid(0xA956_64D2, 0x9614, 0x4F35, [0xA7, 0x46, 0xDE, 0x8D, 0xB6, 0x36, 0x17, 0xE6]);
const I_CLIENT: Guid = Guid(0x1CB9_AD4C, 0xDBFA, 0x4C32, [0xB1, 0x78, 0xC2, 0xF5, 0x68, 0xA7, 0x03, 0xB2]);
const I_RENDER: Guid = Guid(0xF294_ACFC, 0x3146, 0x4483, [0xA7, 0xBF, 0xAD, 0xDC, 0xA7, 0xC2, 0x60, 0xE2]);

/// Dos lados de 32 bits con decimales.
#[repr(C, packed(2))]
struct Format {
    tag: u16,
    sides: u16,
    rate: u32,
    bytes: u32,
    block: u16,
    bits: u16,
    more: u16,
}

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoInitializeEx(reserved: *const c_void, how: u32) -> i32;
    fn CoCreateInstance(class: *const Guid, outer: *const c_void, context: u32, id: *const Guid, out: *mut *mut c_void) -> i32;
    fn CoTaskMemFree(p: *const c_void);
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateEventW(security: *const c_void, manual: i32, set: i32, name: *const u16) -> isize;
    fn WaitForSingleObject(handle: isize, ms: u32) -> u32;
    fn CloseHandle(handle: isize) -> i32;
    fn GetCurrentThread() -> isize;
    fn SetThreadPriority(thread: isize, priority: i32) -> i32;
}

/// Un objeto de Windows: lo primero que tiene es su tabla de funciones.
struct Object(*mut c_void);
/// Llama a la función de ese puesto y dice si ha ido bien.
macro_rules! ask {
    ($o:expr, $slot:literal $(, $v:expr => $t:ty)*) => {{
        let o: *mut c_void = $o.0;
        let table = *(o as *const *const usize);
        let f: unsafe extern "system" fn(*mut c_void $(, $t)*) -> i32 = std::mem::transmute(*table.add($slot));
        f(o $(, $v)*) >= 0
    }};
}
impl Drop for Object {
    fn drop(&mut self) {
        unsafe { _ = ask!(self, 2) }
    }
}

const ALL_CONTEXTS: u32 = 0x17;
/// Que avise él cuando quepa más, y que Windows convierta si los altavoces van a otra
/// velocidad.
const EVENT: u32 = 0x0004_0000;
const CONVERT: u32 = 0x8000_0000 | 0x0800_0000;

/// Antes de nada, en el hilo que la va a usar. Va por delante de todo lo demás: son unas
/// millonésimas cada diez milésimas, y si llegan tarde se oye.
pub fn join() {
    unsafe {
        CoInitializeEx(null(), 0);
        SetThreadPriority(GetCurrentThread(), 15);
    }
}

/// Quien sabe qué altavoces hay. Se guarda: crearlo tarda, preguntarle no.
pub struct Desk(Object);

impl Desk {
    pub fn new() -> Option<Desk> {
        unsafe {
            let mut p = null_mut();
            (CoCreateInstance(&ENUMERATOR, null(), ALL_CONTEXTS, &I_ENUMERATOR, &mut p) >= 0 && !p.is_null()).then(|| Desk(Object(p)))
        }
    }
    /// Los que estén elegidos en Windows.
    fn speakers(&self) -> Option<Object> {
        unsafe {
            let mut p = null_mut();
            (ask!(self.0, 4, 0 => i32, 0 => i32, &mut p => *mut *mut c_void) && !p.is_null()).then(|| Object(p))
        }
    }
}
/// Cómo llama Windows a esos altavoces.
fn name(speakers: &Object) -> Vec<u16> {
    unsafe {
        let mut p: *mut u16 = null_mut();
        if !ask!(speakers, 5, &mut p => *mut *mut u16) || p.is_null() {
            return Vec::new();
        }
        let n = (0..1024).take_while(|i| *p.add(*i) != 0).count();
        let out = std::slice::from_raw_parts(p, n).to_vec();
        CoTaskMemFree(p.cast());
        out
    }
}

pub struct Line {
    render: Object,
    client: Object,
    ready: isize,
    /// Lo que cabe.
    room: u32,
    speakers: Vec<u16>,
}

impl Drop for Line {
    fn drop(&mut self) {
        self.stop();
        unsafe { CloseHandle(self.ready) };
    }
}

impl Line {
    /// La de los altavoces que estén elegidos en Windows.
    pub fn open(desk: &Desk, rate: u32) -> Option<Line> {
        let speakers = desk.speakers()?;
        unsafe {
            let mut p = null_mut();
            if !ask!(speakers, 3, &I_CLIENT => *const Guid, ALL_CONTEXTS => u32, null() => *const c_void, &mut p => *mut *mut c_void) || p.is_null() {
                return None;
            }
            let client = Object(p);
            let format = Format { tag: 3, sides: 2, rate, bytes: rate * 8, block: 8, bits: 32, more: 0 };
            // Lo más corto que admita: con cero, lo decide él.
            if !ask!(client, 3, 0 => i32, EVENT | CONVERT => u32, 0 => i64, 0 => i64, &format => *const Format, null() => *const Guid) {
                return None;
            }
            let mut room = 0u32;
            let ready = CreateEventW(null(), 0, 0, null());
            let mut p = null_mut();
            let fine = ready != 0 && ask!(client, 4, &mut room => *mut u32) && room > 0 && ask!(client, 13, ready => isize) && ask!(client, 14, &I_RENDER => *const Guid, &mut p => *mut *mut c_void) && !p.is_null();
            if !fine {
                if ready != 0 {
                    CloseHandle(ready);
                }
                return None;
            }
            Some(Line { render: Object(p), client, ready, room, speakers: name(&speakers) })
        }
    }

    /// Si siguen siendo los altavoces elegidos.
    pub fn is_default(&self, desk: &Desk) -> bool {
        desk.speakers().is_some_and(|s| name(&s) == self.speakers)
    }
    pub fn start(&self) -> bool {
        unsafe { ask!(self.client, 10) }
    }
    pub fn stop(&self) {
        unsafe { _ = ask!(self.client, 11) }
    }
    /// Tira lo que hubiera quedado sin sonar.
    pub fn rewind(&self) -> bool {
        unsafe { ask!(self.client, 12) }
    }
    /// Espera a que quepa más.
    pub fn wait(&self, ms: u32) -> bool {
        unsafe { WaitForSingleObject(self.ready, ms) == 0 }
    }
    /// Pone todo lo que quepa.
    pub fn fill(&self, mixer: &mut Mixer) -> bool {
        unsafe {
            let mut waiting = 0u32;
            if !ask!(self.client, 6, &mut waiting => *mut u32) {
                return false;
            }
            let n = self.room.saturating_sub(waiting);
            if n == 0 {
                return true;
            }
            let mut p: *mut [f32; 2] = null_mut();
            if !ask!(self.render, 3, n => u32, &mut p => *mut *mut [f32; 2]) || p.is_null() {
                return false;
            }
            mixer.next(std::slice::from_raw_parts_mut(p, n as usize));
            ask!(self.render, 4, n => u32, 0 => u32)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lo que marca ahora mismo el medidor de los altavoces, de 0 a 1.
    fn meter(desk: &Desk) -> Option<f32> {
        const I_METER: Guid = Guid(0xC022_16F6, 0x8C67, 0x4B5B, [0x9D, 0x00, 0xD0, 0x08, 0xE7, 0x3E, 0x00, 0x64]);
        let speakers = desk.speakers()?;
        unsafe {
            let mut p = null_mut();
            if !ask!(speakers, 3, &I_METER => *const Guid, ALL_CONTEXTS => u32, null() => *const c_void, &mut p => *mut *mut c_void) || p.is_null() {
                return None;
            }
            let (meter, mut v) = (Object(p), 0f32);
            ask!(meter, 3, &mut v => *mut f32).then_some(v)
        }
    }

    /// A mano (`--ignored`): suena muy bajito y mira si llega a los altavoces.
    #[test]
    #[ignore = "suena"]
    fn it_reaches_the_speakers() {
        join();
        let desk = Desk::new().unwrap();
        crate::play("Campana", 0.02);
        let high = (0..60).map(|_| {
            std::thread::sleep(std::time::Duration::from_millis(15));
            meter(&desk).unwrap()
        });
        let all: Vec<f32> = high.collect();
        println!("{all:.4?}");
        assert!(all.iter().any(|v| *v > 0.002));
    }
}
