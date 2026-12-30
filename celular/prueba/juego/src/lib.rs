//! Un juego de mentira para probar LeX en cualquier Android, sin Minecraft ni
//! LeviLauncher. Antes de abrirse carga LeX igual que el lanzador; después dibuja con
//! OpenGL ES desde su propio hilo, y en cada imagen comprueba que LeX lo deja todo
//! como estaba. Lo que va viendo sale en el registro de Android, como «JUEGO».
//!
//! `adb shell setprop debug.lex.pantalla mundo`, `pausa` u `otra` cambia de pantalla.
#![cfg(target_os = "android")]

#[allow(dead_code)]
#[path = "../../../lex/src/gfx/gl.rs"]
mod gl;
mod scene;

use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::path::PathBuf;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::Instant;

use ndk_sys::{
    AInputEvent, AInputQueue, AInputQueue_attachLooper, AInputQueue_detachLooper, AInputQueue_finishEvent, AInputQueue_getEvent, AInputQueue_preDispatchEvent, AKeyEvent_getAction, AKeyEvent_getKeyCode, ALooper_forThread, AMotionEvent_getAction, AMotionEvent_getPointerCount,
    AMotionEvent_getPointerId, AMotionEvent_getX, AMotionEvent_getY, ANativeActivity, ANativeActivity_hideSoftInput, ANativeActivity_setWindowFlags, ANativeActivity_showSoftInput, ANativeWindow,
};

pub fn log(text: String) {
    #[link(name = "log")]
    unsafe extern "C" {
        fn __android_log_write(level: c_int, tag: *const c_char, text: *const c_char) -> c_int;
    }
    if let Ok(text) = CString::new(text) {
        unsafe { __android_log_write(4, c"JUEGO".as_ptr(), text.as_ptr()) };
    }
}

macro_rules! say {
    ($($t:tt)*) => { $crate::log(format!($($t)*)) };
}
pub(crate) use say;

/// Lo que comparten el hilo de Android y el que dibuja.
pub struct Shared {
    /// La ventana que hay, y la que está usando el que dibuja.
    pub window: usize,
    pub using: usize,
    /// Los dedos que ha dejado pasar LeX.
    pub fingers: [Option<[f32; 2]>; 10],
}

static SHARED: Mutex<Shared> = Mutex::new(Shared { window: 0, using: 0, fingers: [None; 10] });
pub static CHANGED: Condvar = Condvar::new();
static ACTIVITY: AtomicUsize = AtomicUsize::new(0);
/// Lo que ofrece el lanzador de mentira: el toque, la tecla y la pantalla.
static LOADER: [AtomicUsize; 3] = [const { AtomicUsize::new(0) }; 3];

pub fn shared() -> MutexGuard<'static, Shared> {
    SHARED.lock().unwrap_or_else(|e| e.into_inner())
}

unsafe extern "C" fn window_created(_: *mut ANativeActivity, window: *mut ANativeWindow) {
    shared().window = window as usize;
    CHANGED.notify_all();
}

/// Android la quita al volver de aquí: antes hay que haber dejado de usarla.
unsafe extern "C" fn window_destroyed(_: *mut ANativeActivity, _: *mut ANativeWindow) {
    let mut s = shared();
    s.window = 0;
    CHANGED.notify_all();
    while s.using != 0 {
        s = CHANGED.wait(s).unwrap_or_else(|e| e.into_inner());
    }
}

unsafe extern "C" fn queue_created(_: *mut ANativeActivity, queue: *mut AInputQueue) {
    const CALLBACK: c_int = -2;
    unsafe { AInputQueue_attachLooper(queue, ALooper_forThread(), CALLBACK, Some(input), queue.cast()) };
}

unsafe extern "C" fn queue_destroyed(_: *mut ANativeActivity, queue: *mut AInputQueue) {
    unsafe { AInputQueue_detachLooper(queue) };
}

unsafe extern "C" fn destroyed(_: *mut ANativeActivity) {
    unsafe {
        let lex = libc::dlopen(c"liblex.so".as_ptr(), libc::RTLD_NOW | libc::RTLD_NOLOAD);
        if let Some(f) = find(lex, c"PLMod_Disable") {
            std::mem::transmute::<usize, extern "C" fn() -> bool>(f)();
        }
        say!("cerrado");
        libc::_exit(0);
    }
}

unsafe extern "C" fn input(_fd: c_int, _events: c_int, queue: *mut c_void) -> c_int {
    const KEY: i32 = 1;
    let queue: *mut AInputQueue = queue.cast();
    unsafe {
        let mut event: *mut AInputEvent = null_mut();
        while AInputQueue_getEvent(queue, &mut event) >= 0 {
            if AInputQueue_preDispatchEvent(queue, event) != 0 {
                continue;
            }
            let taken = if ndk_sys::AInputEvent_getType(event) == KEY { key(event) } else { touch(event) };
            AInputQueue_finishEvent(queue, event, taken.into());
        }
    }
    1
}

/// Como lo hace LeviLauncher: si un mod se queda con un dedo, el juego no ve nada de
/// ese aviso.
unsafe fn touch(event: *const AInputEvent) -> bool {
    let send = LOADER[0].load(Ordering::Acquire);
    unsafe {
        let raw = AMotionEvent_getAction(event);
        let (action, which) = (raw & 0xFF, (raw >> 8 & 0xFF) as usize);
        let count = AMotionEvent_getPointerCount(event);
        let one = |i: usize| (AMotionEvent_getPointerId(event, i), AMotionEvent_getX(event, i), AMotionEvent_getY(event, i));
        // Mover y cancelar es de todos los dedos; lo demás, de uno.
        let all: Vec<_> = if matches!(action, 2 | 3) { (0..count).map(one).collect() } else { vec![one(which)] };
        let mut taken = false;
        for &(id, x, y) in &all {
            taken |= send != 0 && std::mem::transmute::<usize, extern "C" fn(c_int, c_int, f32, f32) -> bool>(send)(action, id, x, y);
        }
        if !taken {
            let mut s = shared();
            for (id, x, y) in all {
                if let Some(f) = s.fingers.get_mut(id as usize) {
                    *f = matches!(action, 0 | 2 | 5).then_some([x, y]);
                }
            }
        }
        true
    }
}

unsafe fn key(event: *const AInputEvent) -> bool {
    let send = LOADER[1].load(Ordering::Acquire);
    unsafe {
        let (code, down) = (AKeyEvent_getKeyCode(event), AKeyEvent_getAction(event) == 0);
        let letter = match code {
            7..=16 => b'0' + (code - 7) as u8,
            29..=54 => b'a' + (code - 29) as u8,
            62 => b' ',
            _ => 0,
        };
        if send == 0 {
            return false;
        }
        let send = std::mem::transmute::<usize, extern "C" fn(c_int, u32, bool) -> bool>(send);
        // Las letras llegan sin tecla, como del teclado del celular.
        if letter != 0 { down && send(0, letter.into(), true) } else { send(code, 0, down) }
    }
}

extern "C" fn keyboard(show: bool) {
    let activity = ACTIVITY.load(Ordering::Acquire) as *mut ANativeActivity;
    say!("teclado: {show}");
    if !activity.is_null() {
        unsafe { if show { ANativeActivity_showSoftInput(activity, 2) } else { ANativeActivity_hideSoftInput(activity, 0) } }
    }
}

unsafe fn find(library: *mut c_void, name: &CStr) -> Option<usize> {
    if library.is_null() {
        return None;
    }
    Some(unsafe { libc::dlsym(library, name.as_ptr()) } as usize).filter(|a| *a != 0)
}

unsafe fn open(name: &CStr) -> *mut c_void {
    unsafe {
        let library = libc::dlopen(name.as_ptr(), libc::RTLD_NOW);
        if library.is_null() {
            say!("no se pudo cargar {name:?}: {:?}", CStr::from_ptr(libc::dlerror()));
        }
        library
    }
}

/// La carpeta de esta aplicación que se ve desde fuera, como la del lanzador.
fn media() -> PathBuf {
    let raw = std::fs::read("/proc/self/cmdline").unwrap_or_default();
    let name = String::from_utf8_lossy(raw.split(|b| *b == 0).next().unwrap_or_default()).into_owned();
    PathBuf::from(format!("/storage/emulated/{}/Android/media/{name}", unsafe { libc::getuid() } / 100_000))
}

/// Lo que cuenta el lanzador de un mod.
#[repr(C)]
struct Info {
    size: u32,
    texts: [*const c_char; 10],
}

unsafe fn load(vm: *mut c_void) {
    unsafe {
        let loader = open(c"libpreloader.so");
        for (slot, name) in LOADER.iter().zip([c"prueba_toque", c"prueba_tecla", c"prueba_pantalla"]) {
            slot.store(find(loader, name).unwrap_or(0), Ordering::Release);
        }
        if let Some(f) = find(loader, c"prueba_teclado") {
            std::mem::transmute::<usize, extern "C" fn(extern "C" fn(bool))>(f)(keyboard);
        }
        let media = media();
        let mod_root = media.join("mods/LeX");
        let folders = ["internal", "external"].map(|k| media.join("minecraft/_shared").join(k).join("games/com.mojang/minecraftpe"));
        for f in folders.iter().chain([&mod_root]) {
            if let Err(e) = std::fs::create_dir_all(f) {
                say!("no se puede crear {}: {e}", f.display());
            }
        }
        let lex = open(c"liblex.so");
        let Some(start) = find(lex, c"PLMod_Load") else { return };
        let root = CString::new(mod_root.to_string_lossy().as_bytes()).unwrap_or_default();
        let mut texts = [c"".as_ptr(); 10];
        texts[9] = root.as_ptr();
        let info = Info { size: size_of::<Info>() as u32, texts };
        let begin = Instant::now();
        let ok = std::mem::transmute::<usize, extern "C" fn(*mut c_void, *const Info) -> bool>(start)(vm, &info);
        say!("LeX cargado: {ok}, en {:?}", begin.elapsed());
        if let Some(f) = find(lex, c"PLMod_Enable") {
            std::mem::transmute::<usize, extern "C" fn() -> bool>(f)();
        }
    }
}

/// En qué pantalla está: lo dice una propiedad de Android, para cambiarla desde fuera.
pub fn screen() -> u8 {
    let mut text = [0u8; 92];
    let len = unsafe { libc::__system_property_get(c"debug.lex.pantalla".as_ptr(), text.as_mut_ptr().cast()) };
    let which = match &text[..len.clamp(0, 91) as usize] {
        b"pausa" => 2,
        b"otra" => 0,
        _ => 1,
    };
    let tell = LOADER[2].load(Ordering::Acquire);
    if tell != 0 {
        unsafe { std::mem::transmute::<usize, extern "C" fn(u8)>(tell)(which) };
    }
    which
}

#[unsafe(no_mangle)]
unsafe extern "C" fn ANativeActivity_onCreate(activity: *mut ANativeActivity, _saved: *mut c_void, _len: usize) {
    const FULLSCREEN: u32 = 0x400;
    const KEEP_ON: u32 = 0x80;
    unsafe {
        let calls = &mut *(*activity).callbacks;
        calls.onNativeWindowCreated = Some(window_created);
        calls.onNativeWindowDestroyed = Some(window_destroyed);
        calls.onInputQueueCreated = Some(queue_created);
        calls.onInputQueueDestroyed = Some(queue_destroyed);
        calls.onDestroy = Some(destroyed);
        ANativeActivity_setWindowFlags(activity, FULLSCREEN | KEEP_ON, 0);
        ACTIVITY.store(activity as usize, Ordering::Release);
        let vm = (*activity).vm as usize;
        std::panic::set_hook(Box::new(|p| say!("fallo: {p}")));
        _ = std::thread::Builder::new().name("MINECRAFT".into()).spawn(move || {
            load(vm as *mut c_void);
            scene::run();
        });
    }
}
