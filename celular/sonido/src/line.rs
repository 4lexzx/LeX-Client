//! La línea por la que sale el sonido: AAudio, lo más directo que da Android sin quitarle
//! el altavoz a nadie. Es él quien pide cuando le cabe más.

#[cfg(target_os = "android")]
pub use real::Line;

#[cfg(target_os = "android")]
mod real {
    use std::ffi::c_void;
    use std::ptr::null_mut;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[repr(C)]
    struct Builder([u8; 0]);
    #[repr(C)]
    struct Stream([u8; 0]);
    type Fill = unsafe extern "C" fn(*mut Stream, *mut c_void, *mut [f32; 2], i32) -> i32;
    type Broken = unsafe extern "C" fn(*mut Stream, *mut c_void, i32);

    #[link(name = "aaudio")]
    unsafe extern "C" {
        fn AAudio_createStreamBuilder(out: *mut *mut Builder) -> i32;
        fn AAudioStreamBuilder_setSampleRate(b: *mut Builder, rate: i32);
        fn AAudioStreamBuilder_setChannelCount(b: *mut Builder, sides: i32);
        fn AAudioStreamBuilder_setFormat(b: *mut Builder, format: i32);
        fn AAudioStreamBuilder_setPerformanceMode(b: *mut Builder, mode: i32);
        fn AAudioStreamBuilder_setUsage(b: *mut Builder, usage: i32);
        fn AAudioStreamBuilder_setContentType(b: *mut Builder, kind: i32);
        fn AAudioStreamBuilder_setDataCallback(b: *mut Builder, f: Fill, with: *mut c_void);
        fn AAudioStreamBuilder_setErrorCallback(b: *mut Builder, f: Broken, with: *mut c_void);
        fn AAudioStreamBuilder_openStream(b: *mut Builder, out: *mut *mut Stream) -> i32;
        fn AAudioStreamBuilder_delete(b: *mut Builder) -> i32;
        fn AAudioStream_getFramesPerBurst(s: *mut Stream) -> i32;
        fn AAudioStream_setBufferSizeInFrames(s: *mut Stream, frames: i32) -> i32;
        fn AAudioStream_requestStart(s: *mut Stream) -> i32;
        fn AAudioStream_close(s: *mut Stream) -> i32;
    }

    const FLOAT: i32 = 2;
    const LOW_LATENCY: i32 = 12;
    const GAME: i32 = 14;
    const SONIFICATION: i32 = 4;

    /// La que hay abierta ya no vale. Solo hay una a la vez.
    static LOST: AtomicBool = AtomicBool::new(false);

    unsafe extern "C" fn fill(_: *mut Stream, _: *mut c_void, out: *mut [f32; 2], n: i32) -> i32 {
        // Android da un sitio en el que caben `n`, y es de esta función mientras dura.
        crate::next(unsafe { std::slice::from_raw_parts_mut(out, n.max(0) as usize) });
        0
    }
    unsafe extern "C" fn broken(_: *mut Stream, _: *mut c_void, _: i32) {
        LOST.store(true, Ordering::Release);
    }

    pub struct Line(*mut Stream);

    impl Line {
        /// La del altavoz o los cascos que esté usando Android.
        pub fn open(rate: u32) -> Option<Line> {
            unsafe {
                let mut b = null_mut();
                if AAudio_createStreamBuilder(&mut b) != 0 || b.is_null() {
                    return None;
                }
                AAudioStreamBuilder_setSampleRate(b, rate as i32);
                AAudioStreamBuilder_setChannelCount(b, 2);
                AAudioStreamBuilder_setFormat(b, FLOAT);
                AAudioStreamBuilder_setPerformanceMode(b, LOW_LATENCY);
                // Con el volumen de los juegos, como el resto de lo que suena en él.
                AAudioStreamBuilder_setUsage(b, GAME);
                AAudioStreamBuilder_setContentType(b, SONIFICATION);
                AAudioStreamBuilder_setDataCallback(b, fill, null_mut());
                AAudioStreamBuilder_setErrorCallback(b, broken, null_mut());
                let mut s = null_mut();
                let opened = AAudioStreamBuilder_openStream(b, &mut s);
                AAudioStreamBuilder_delete(b);
                if opened != 0 || s.is_null() {
                    return None;
                }
                LOST.store(false, Ordering::Release);
                let line = Line(s);
                // Dos tandas de margen: con menos se cortaría y con más tardaría.
                AAudioStream_setBufferSizeInFrames(s, AAudioStream_getFramesPerBurst(s) * 2);
                (AAudioStream_requestStart(s) == 0).then_some(line)
            }
        }

        pub fn lost(&self) -> bool {
            LOST.load(Ordering::Acquire)
        }
    }

    impl Drop for Line {
        fn drop(&mut self) {
            // Espera a que acabe quien la estuviera llenando.
            unsafe { AAudioStream_close(self.0) };
        }
    }
}

/// Fuera de Android solo se prueba lo demás: aquí no suena nada.
#[cfg(not(target_os = "android"))]
pub struct Line;

#[cfg(not(target_os = "android"))]
impl Line {
    pub fn open(_rate: u32) -> Option<Line> {
        None
    }
    pub fn lost(&self) -> bool {
        false
    }
}
