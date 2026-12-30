//! El ratón. Jugando, Android se lo da directamente al juego y el lanzador no lo ve, así
//! que LeX se pone delante de la función que lo recibe. Con eso cuenta los clics, usa la
//! rueda para el zoom y, con su menú abierto, el juego no se entera de lo que haces en él.

use std::sync::atomic::{AtomicBool, Ordering};

/// Cómo se llama esa función en la tabla del juego, y lo que recibe.
pub const NAME: &str = "onTouchEventNative";
pub const TAKES: &str = "(JLandroid/view/MotionEvent;IIIIIJJIIIIIIFF)Z";

/// De dónde viene cada aviso: un ratón con su cursor, o cogido por el juego.
const FREE: i32 = 0x2002;
const CAUGHT: i32 = 0x2_0004;

const UP: i32 = 1;
const CANCEL: i32 = 3;
const HOVER: i32 = 7;
const SCROLL: i32 = 8;
const PRESS: i32 = 11;
const RELEASE: i32 = 12;

/// Ya ha pasado algo por aquí: los clics se cuentan en este sitio y no en el lanzador.
static WORKS: AtomicBool = AtomicBool::new(false);
pub fn works() -> bool {
    WORKS.load(Ordering::Relaxed)
}

pub fn from_a_mouse(source: i32) -> bool {
    source & FREE == FREE || source & CAUGHT == CAUGHT
}

/// Los botones que el juego cree pulsados.
struct Given(i32);

impl Given {
    /// Si el aviso es solo para LeX. `open`: su menú está abierto; `wheel`: el zoom quiere
    /// la rueda.
    fn keeps(&mut self, action: i32, button: i32, open: bool, wheel: bool) -> bool {
        match action {
            PRESS if !open => {
                self.0 |= button;
                false
            }
            // Lo que el juego vio pulsar tiene que verlo soltar.
            RELEASE => {
                let theirs = self.0 & button != 0;
                self.0 &= !button;
                open && !theirs
            }
            UP | CANCEL => false,
            SCROLL => open || wheel,
            _ => open,
        }
    }
}

#[cfg(target_os = "android")]
pub use real::install;

#[cfg(target_os = "android")]
mod real {
    use std::ffi::c_void;
    use std::sync::Mutex;

    use jni::JNIEnv;
    use jni::objects::JObject;

    use super::*;
    use crate::gfx::size;
    use crate::hook::{Original, vtable};
    use crate::input::{gameinput, window};
    use crate::{info, warning};

    static ORIGINAL: Original = Original::new();
    static GIVEN: Mutex<Given> = Mutex::new(Given(0));

    type Touch = unsafe extern "C" fn(*mut jni::sys::JNIEnv, *mut c_void, i64, *mut c_void, i32, i32, i32, i32, i32, i64, i64, i32, i32, i32, i32, i32, i32, f32, f32) -> u8;

    /// Un dato del aviso, que solo se puede pedir en Java.
    fn ask(env: *mut jni::sys::JNIEnv, event: *mut c_void, name: &str, axis: Option<i32>) -> f32 {
        let Ok(mut env) = (unsafe { JNIEnv::from_raw(env) }) else { return 0.0 };
        let event = unsafe { JObject::from_raw(event.cast()) };
        let out = match axis {
            Some(axis) => env.call_method(&event, name, "(I)F", &[axis.into()]),
            None => env.call_method(&event, name, "()F", &[]),
        };
        out.and_then(|v| v.f()).unwrap_or(0.0)
    }

    /// El mismo aviso, con los sitios en los puntos de lo que dibuja el juego.
    fn smaller<'a>(env: &mut JNIEnv<'a>, event: &JObject, by: f32) -> jni::errors::Result<JObject<'a>> {
        let copy = env.call_static_method("android/view/MotionEvent", "obtain", "(Landroid/view/MotionEvent;)Landroid/view/MotionEvent;", &[event.into()])?.l()?;
        let matrix = env.new_object("android/graphics/Matrix", "()V", &[])?;
        env.call_method(&matrix, "setScale", "(FF)V", &[by.into(), by.into()])?;
        env.call_method(&copy, "transform", "(Landroid/graphics/Matrix;)V", &[(&matrix).into()])?;
        Ok(copy)
    }

    /// Le da al juego el aviso ya traducido. `None`: no hacía falta o no se ha podido.
    fn translated(env: *mut jni::sys::JNIEnv, event: *mut c_void, send: impl Fn(*mut c_void) -> u8) -> Option<u8> {
        let by = size::ratio();
        if by == 1.0 {
            return None;
        }
        let mut env = unsafe { JNIEnv::from_raw(env) }.ok()?;
        let copy = env.with_local_frame(16, |env| {
            let copy = smaller(env, &unsafe { JObject::from_raw(event.cast()) }, by)?;
            env.new_global_ref(copy)
        });
        let Ok(copy) = copy else {
            _ = env.exception_clear();
            return None;
        };
        let out = send(copy.as_obj().as_raw().cast());
        // Si el juego ha dejado un fallo pendiente, es suyo.
        if !env.exception_check().unwrap_or(true) {
            _ = env.call_method(&copy, "recycle", "()V", &[]);
        }
        Some(out)
    }

    #[allow(clippy::too_many_arguments)]
    unsafe extern "C" fn touch(env: *mut jni::sys::JNIEnv, this: *mut c_void, handle: i64, event: *mut c_void, fingers: i32, history: i32, device: i32, source: i32, action: i32, at: i64, since: i64, flags: i32, meta: i32, button: i32, buttons: i32, kind: i32, edges: i32, fine_x: f32, fine_y: f32) -> u8 {
        crate::sys::meet_screen_thread();
        let mine = crate::active() && from_a_mouse(source) && crate::log::guard("ratón", || {
            WORKS.store(true, Ordering::Relaxed);
            let (open, act) = (window::open(), action & 0xFF);
            let keeps = GIVEN.lock().unwrap_or_else(|e| e.into_inner()).keeps(act, button, open, gameinput::wants_wheel());
            match act {
                PRESS | RELEASE => window::press(button, act == PRESS, true),
                // AXIS_VSCROLL
                SCROLL if keeps => {
                    let by = ask(env, event, "getAxisValue", Some(9));
                    if open { window::wheel(by) } else { gameinput::turn_wheel((by * 120.0) as i64) }
                }
                HOVER if keeps && source & CAUGHT != CAUGHT => window::hover(ask(env, event, "getX", None) * size::ratio(), ask(env, event, "getY", None) * size::ratio()),
                _ => {}
            }
            keeps
        })
        .unwrap_or(false);
        if mine {
            return 1;
        }
        let send = |event| unsafe { ORIGINAL.get::<Touch>()(env, this, handle, event, fingers, history, device, source, action, at, since, flags, meta, button, buttons, kind, edges, fine_x, fine_y) };
        translated(env, event, send).unwrap_or_else(|| send(event))
    }

    /// Hay que llamarla antes de que el juego cree su pantalla: es cuando le dice a Android
    /// qué función es.
    pub fn install(base: usize, slot: u32) {
        if unsafe { vtable::replace((base + slot as usize) as _, 0, touch as *const (), &ORIGINAL) } {
            info!("ratón: listo");
        } else {
            warning!("ratón: no se pudo cambiar la función");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_keeps_the_mouse_but_never_a_release_the_game_waits_for() {
        let mut g = Given(0);
        // Jugando todo es del juego, menos la rueda durante el zoom.
        assert_eq!([(PRESS, 1), (RELEASE, 1), (2, 0), (SCROLL, 0)].map(|(a, b)| g.keeps(a, b, false, false)), [false; 4]);
        assert!(g.keeps(SCROLL, 0, false, true));
        // Con el menú abierto no se entera de nada…
        assert_eq!([(PRESS, 1), (RELEASE, 1), (HOVER, 0), (2, 0), (SCROLL, 0)].map(|(a, b)| g.keeps(a, b, true, false)), [true; 5]);
        // …salvo de que sueltas lo que ya tenías pulsado al abrirlo.
        g.keeps(PRESS, 1, false, false);
        assert!(g.keeps(PRESS, 2, true, false) && g.keeps(RELEASE, 2, true, false));
        assert!(!g.keeps(RELEASE, 1, true, false) && g.keeps(RELEASE, 1, true, false));
        assert!(!g.keeps(CANCEL, 0, true, false));
    }

    #[test]
    fn a_finger_is_not_a_mouse() {
        assert!(from_a_mouse(0x2002) && from_a_mouse(0x2_0004));
        // La pantalla, un lápiz y el panel de un portátil.
        assert!(!from_a_mouse(0x1002) && !from_a_mouse(0x4002) && !from_a_mouse(0x10_0008));
    }
}
