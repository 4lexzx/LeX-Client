//! Lo que le pide la app (`Personaje.java`).

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Mutex, MutexGuard, PoisonError};

use jni::JNIEnv;
use jni::objects::{JByteArray, JClass, JString};
use jni::sys::{jboolean, jfloat, jint};

use lex_cosmetics::body;
use lex_cosmetics::stage::Skin;

use crate::gl::{Gl, Look};
use crate::{Show, sample, sky, worn};

/// Lo que se está viendo.
struct Scene {
    show: Option<Box<Show>>,
    gl: Option<Gl>,
    /// Sus texturas ya están en la tarjeta gráfica.
    dressed: bool,
    time: f32,
}

static SCENE: Mutex<Scene> = Mutex::new(Scene { show: None, gl: None, dressed: false, time: 0.0 });
/// El siguiente, ya preparado.
static NEXT: Mutex<Option<Box<Show>>> = Mutex::new(None);

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

#[link(name = "log")]
unsafe extern "C" {
    fn __android_log_write(level: i32, tag: *const std::ffi::c_char, text: *const std::ffi::c_char) -> i32;
}
fn log(text: &str) {
    let text = std::ffi::CString::new(text.replace('\0', " ")).unwrap_or_default();
    unsafe { __android_log_write(4, c"LeX".as_ptr(), text.as_ptr()) };
}

/// Un fallo de aquí deja la portada sin personaje, pero no cierra la app.
fn safe<R>(or: R, f: impl FnOnce() -> R) -> R {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| {
        log("la portada ha fallado");
        or
    })
}

/// Prepara un personaje, que no sale hasta `estrena`. Sin skin, el de muestra. Tarda.
#[unsafe(no_mangle)]
extern "system" fn Java_com_lexclient_launcher_Personaje_prepara(mut env: JNIEnv, _: JClass, skin: JByteArray, ids: JString) -> jboolean {
    let bytes = if skin.is_null() { None } else { env.convert_byte_array(&skin).ok() };
    let ids: String = if ids.is_null() { String::new() } else { env.get_string(&ids).map(Into::into).unwrap_or_default() };
    safe(0, || {
        let from = std::time::Instant::now();
        let yours = bytes.and_then(|b| body::decode(&b)).filter(|p| p.w >= 64 && (p.h == p.w || p.h * 2 == p.w)).map(Skin::new);
        let show = match yours {
            Some(skin) => Show::new(&skin, &worn(&ids)),
            None => Show::new(&sample::skin(), &worn(sample::CLOTHES)),
        };
        log(&format!("personaje listo en {} ms: {ids}", from.elapsed().as_millis()));
        *lock(&NEXT) = Some(Box::new(show));
        1
    })
}

/// Sale el que esté preparado.
#[unsafe(no_mangle)]
extern "system" fn Java_com_lexclient_launcher_Personaje_estrena(_: JNIEnv, _: JClass) {
    safe((), || {
        let Some(next) = lock(&NEXT).take() else { return };
        let mut scene = lock(&SCENE);
        (scene.show, scene.dressed) = (Some(next), false);
    })
}

/// La pantalla es nueva: lo que había en la tarjeta gráfica ya no está.
#[unsafe(no_mangle)]
extern "system" fn Java_com_lexclient_launcher_Personaje_empieza(_: JNIEnv, _: JClass) {
    safe((), || {
        let mut scene = lock(&SCENE);
        scene.gl = Gl::new().map_err(|e| log(&format!("no se puede dibujar: {e}"))).ok();
        scene.dressed = false;
    })
}

/// Una imagen, `dt` segundos después de la anterior. Dice si ya se le ve.
#[unsafe(no_mangle)]
extern "system" fn Java_com_lexclient_launcher_Personaje_pinta(_: JNIEnv, _: JClass, back: jint, w: jint, h: jint, dt: jfloat) -> jboolean {
    safe(0, || {
        let mut scene = lock(&SCENE);
        let Scene { show, gl: Some(gl), dressed, time } = &mut *scene else { return 0 };
        *time += dt;
        let size = [w.max(1) as f32, h.max(1) as f32];
        let mut look = Look { size: [w, h], back: back as u32, eye: [[0.0; 4]; 4], shades: &[], behind: &[], before: &[] };
        let Some(show) = show else {
            let behind: Vec<_> = sky::stars(size, *time).collect();
            look.behind = &behind;
            gl.draw(None, &look);
            return 0;
        };
        if !std::mem::replace(dressed, true) {
            gl.dress(&show.actor);
        }
        #[cfg(feature = "dev")]
        let from = std::time::Instant::now();
        show.step(dt);
        #[cfg(feature = "dev")]
        let stepped = from.elapsed();
        let [yaw, pitch] = show.turn.now();
        show.actor.pose(yaw, pitch);
        #[cfg(feature = "dev")]
        let posed = from.elapsed();
        let camera = show.camera(size);
        let (behind, before): (Vec<_>, Vec<_>) = (sky::stars(size, *time).chain(sky::motes(size, camera.x(), *time, false)).collect(), sky::motes(size, camera.x(), *time, true).collect());
        let shades: Vec<_> = show.shades().collect();
        (look.eye, look.shades, look.behind, look.before) = (camera.matrix(yaw, pitch), &shades, &behind, &before);
        gl.draw(Some(&show.actor), &look);
        #[cfg(feature = "dev")]
        pace([stepped, posed, from.elapsed()].map(|t| t.as_secs_f32() * 1000.0), dt, show.actor.faces().map(<[_]>::len).sum());
        1
    })
}

/// Lo que cuesta cada imagen, cada pocos segundos.
#[cfg(feature = "dev")]
fn pace([step, pose, all]: [f32; 3], dt: f32, quads: usize) {
    static SUM: Mutex<[f32; 7]> = Mutex::new([0.0; 7]);
    let mut s = lock(&SUM);
    *s = [s[0] + 1.0, s[1] + all, s[2].max(all), s[3] + dt, s[4].max(dt), s[5] + step, s[6] + pose - step];
    if s[3] > 3.0 {
        let each = |v: f32| v / s[0];
        log(&format!("{:.1} FPS, lo peor {:.0} ms; de procesador {:.2} ms, lo peor {:.1}: moverse {:.2}, ponerse {:.2}, pintar {:.2}; {quads} caras", s[0] / s[3], s[4] * 1000.0, each(s[1]), s[2], each(s[5]), each(s[6]), each(s[1] - s[5] - s[6])));
        *s = [0.0; 7];
    }
}

/// El dedo: 0 lo coge, 1 lo suelta, 2 lo arrastra (en dp) y 3 un toque.
#[unsafe(no_mangle)]
extern "system" fn Java_com_lexclient_launcher_Personaje_toca(_: JNIEnv, _: JClass, what: jint, x: jfloat, y: jfloat) {
    safe((), || {
        let mut scene = lock(&SCENE);
        let Some(show) = &mut scene.show else { return };
        match what {
            0 | 1 => show.turn.hold(what == 0),
            2 => show.turn.drag(x, y),
            _ => show.poke(),
        }
    })
}

/// Echa a correr, o se para.
#[unsafe(no_mangle)]
extern "system" fn Java_com_lexclient_launcher_Personaje_corre(_: JNIEnv, _: JClass, on: jboolean) {
    safe((), || {
        if let Some(show) = &mut lock(&SCENE).show {
            show.run = on != 0;
        }
    })
}

/// Deja libre la memoria: se está jugando, y le hace falta al juego.
#[unsafe(no_mangle)]
extern "system" fn Java_com_lexclient_launcher_Personaje_suelta(_: JNIEnv, _: JClass) {
    safe((), || {
        *lock(&NEXT) = None;
        let mut scene = lock(&SCENE);
        (scene.show, scene.gl, scene.dressed) = (None, None, false);
    })
}
