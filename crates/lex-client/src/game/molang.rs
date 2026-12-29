//! El canal con el pack, por el lado del cliente (ver `lex_core::channel`).

use std::cell::UnsafeCell;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

use lex_core::channel::{HELLO, MAGIC, VERSION};

use super::memory::read;
use super::offsets::Query;
use crate::hook::{Original, vtable};
use crate::{info, warning};

#[repr(C)]
struct Args {
    begin: *const Arg,
    end: *const Arg,
}
/// Argumento de una consulta: número ya escrito (1) o expresión por calcular (0).
#[repr(C)]
struct Arg {
    value: u64,
    kind: u8,
}
/// Resultado: tipo (0 = número) y, 8 bytes después, el valor. El juego puede
/// darlo en cualquier dirección, así que nunca se lee como una estructura.
type Value = [u32; 256];
const NUMBER: usize = 2;

type Call = unsafe extern "C" fn(*mut c_void, *mut u8, *const Args) -> *const Value;
type Evaluate = unsafe extern "C" fn(*mut c_void, *mut u8) -> *const Value;

pub const MAX_ARGS: usize = 24;

static ORIGINAL: Original = Original::new();
static ACTOR: AtomicUsize = AtomicUsize::new(0);
static MODULE: (AtomicUsize, AtomicUsize) = (AtomicUsize::new(0), AtomicUsize::new(0));
/// Primeras llamadas, comprobadas a fondo antes de fiarse de la forma.
static CHECKED: AtomicU32 = AtomicU32::new(0);
static BROKEN: AtomicBool = AtomicBool::new(false);
static GREETED: AtomicBool = AtomicBool::new(false);
/// El paquete lleva otra lista de cosméticos: es de otra versión de LeX.
static STRANGER: AtomicBool = AtomicBool::new(false);
pub static CALLS: AtomicU32 = AtomicU32::new(0);
/// Lo último que llegó por cada canal: tipo de cada argumento y valor.
#[cfg(feature = "dev")]
pub static LAST: std::sync::Mutex<std::collections::BTreeMap<u32, Vec<(u8, f32)>>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

thread_local! {
    static ANSWER: UnsafeCell<Value> = const { UnsafeCell::new([0; 256]) };
}

/// El pack y el cliente llevan la misma lista de cosméticos.
pub fn same_list() -> bool {
    !STRANGER.load(Ordering::Relaxed)
}

/// El pack de LeX está activo y habla con el cliente.
pub fn greeted() -> bool {
    GREETED.load(Ordering::Relaxed)
}

pub fn install(base: usize, size: usize, q: &Query) -> bool {
    let slot = (base + q.slot as usize) as *mut *const ();
    MODULE.0.store(base, Ordering::Relaxed);
    MODULE.1.store(base + size, Ordering::Relaxed);
    ACTOR.store(q.actor as usize, Ordering::Relaxed);
    let ok = unsafe { vtable::replace(slot, 0, call as *const (), &ORIGINAL) };
    if ok { info!("canal con el pack listo") } else { warning!("canal con el pack: no se pudo cambiar la función") }
    ok
}

/// La primera vez, cada puntero se lee con cuidado: si el juego cambió la forma
/// de los argumentos, el canal se apaga en vez de cerrar el juego.
unsafe fn trustworthy(arg: *const Arg) -> bool {
    unsafe {
        match (*arg).kind {
            1 => true,
            0 => {
                let inside = |p: usize| p > MODULE.0.load(Ordering::Relaxed) && p < MODULE.1.load(Ordering::Relaxed);
                read::<usize>((*arg).value as usize).filter(|t| inside(*t)).and_then(|t| read::<usize>(t + 16)).is_some_and(inside)
            }
            _ => false,
        }
    }
}

unsafe fn evaluate(arg: *const Arg, context: *mut u8) -> f32 {
    unsafe {
        if (*arg).kind == 1 {
            return f32::from_bits((*arg).value as u32);
        }
        let node = (*arg).value as *mut c_void;
        if (*arg).kind != 0 || node.is_null() {
            return 0.0;
        }
        let f: Evaluate = std::mem::transmute(*vtable::of(node).add(2));
        let v = f(node, context);
        if v.is_null() { 0.0 } else { v.cast::<f32>().add(NUMBER).read_unaligned() }
    }
}

unsafe extern "C" fn call(this: *mut c_void, context: *mut u8, args: *const Args) -> *const Value {
    unsafe {
        if let Some(Some(number)) = crate::log::guard("canal", || ours(context, args)) {
            return ANSWER.with(|a| {
                let a = a.get();
                a.cast::<[u32; 4]>().write([0, 0, number.to_bits(), 0]);
                a.cast_const()
            });
        }
        ORIGINAL.get::<Call>()(this, context, args)
    }
}

/// La respuesta de LeX, o `None` si la consulta no era para el cliente.
unsafe fn ours(context: *mut u8, args: *const Args) -> Option<f32> {
    unsafe {
        let begin = (*args).begin;
        let count = ((*args).end as usize).wrapping_sub(begin as usize) / size_of::<Arg>();
        if !(3..=MAX_ARGS).contains(&count) || (*begin).kind != 1 || (*begin).value as u32 != MAGIC.to_bits() || BROKEN.load(Ordering::Relaxed) || !crate::active() {
            return None;
        }
        if CHECKED.load(Ordering::Relaxed) < 256 {
            if !(1..count).all(|i| trustworthy(begin.add(i))) {
                BROKEN.store(true, Ordering::Relaxed);
                warning!("canal con el pack: argumentos con otra forma, apagado");
                return None;
            }
            CHECKED.fetch_add(1, Ordering::Relaxed);
        }
        let mut values = [0f32; MAX_ARGS];
        for (i, v) in values.iter_mut().enumerate().take(count).skip(1) {
            *v = evaluate(begin.add(i), context);
        }
        let actor = context.add(ACTOR.load(Ordering::Relaxed)).cast::<usize>().read_unaligned();
        CALLS.fetch_add(1, Ordering::Relaxed);
        #[cfg(feature = "dev")]
        if let Ok(mut last) = LAST.try_lock()
            && (values[1] as u32 != lex_core::channel::PLAYER || values[2] != 0.0)
        {
            last.insert(values[1] as u32, (0..count).map(|i| ((*begin.add(i)).kind, values[i])).collect());
        }
        Some(answer(actor, values[1] as u32, &values[2..count]))
    }
}

fn answer(actor: usize, channel: u32, a: &[f32]) -> f32 {
    if channel == HELLO {
        // El primer argumento va escrito en el pack: comprueba que se leen bien.
        let good = a.first() == Some(&VERSION);
        if good && !GREETED.swap(true, Ordering::Relaxed) {
            info!("el pack de LeX responde (entidad {actor:#x}, {a:?})");
        }
        static OURS: std::sync::LazyLock<f32> = std::sync::LazyLock::new(|| lex_cosmetics::catalog::stamp() as f32);
        let other = good && a.get(1) != Some(&*OURS);
        if other != STRANGER.swap(other, Ordering::Relaxed) && other {
            warning!("el pack es de otra versión de LeX: se queda con los cosméticos que traía");
        }
        return f32::from(u8::from(good));
    }
    super::world::answer(actor, channel, a)
}
