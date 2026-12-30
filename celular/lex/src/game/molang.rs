//! El canal con el paquete de LeX, por el lado del cliente (ver `lex_core::channel`).
//! Lo mismo que en PC, con las tablas de funciones como las pone Android.

use std::cell::UnsafeCell;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

use lex_core::channel::{EQUIPPED, HELLO, MAGIC, VERSION};
use lex_cosmetics::catalog::Slot;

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
    kind: u32,
}
/// Resultado: tipo (0 = número) y, 8 bytes después, el valor. El juego puede
/// darlo en cualquier dirección, así que nunca se lee como una estructura.
type Value = [u32; 256];
const NUMBER: usize = 2;
/// En la tabla de una expresión, la función que la calcula. Va una más allá que en PC:
/// aquí destruir un objeto ocupa dos sitios.
const EVALUATE: usize = 3;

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

thread_local! {
    static ANSWER: UnsafeCell<Value> = const { UnsafeCell::new([0; 256]) };
}

/// El paquete y el cliente llevan la misma lista de cosméticos.
pub fn same_list() -> bool {
    !STRANGER.load(Ordering::Relaxed)
}

/// El paquete de LeX está activo y habla con el cliente.
pub fn greeted() -> bool {
    GREETED.load(Ordering::Relaxed)
}

pub fn install(base: usize, size: usize, q: &Query) -> bool {
    let slot = (base + q.slot as usize) as *mut *const ();
    MODULE.0.store(base, Ordering::Relaxed);
    MODULE.1.store(base + size, Ordering::Relaxed);
    ACTOR.store(q.actor as usize, Ordering::Relaxed);
    let ok = unsafe { vtable::replace(slot, 0, call as *const (), &ORIGINAL) };
    if ok { info!("canal con el paquete: listo") } else { warning!("canal con el paquete: no se pudo cambiar la función") }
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
                read::<usize>((*arg).value as usize).filter(|t| inside(*t)).and_then(|t| read::<usize>(t + EVALUATE * 8)).is_some_and(inside)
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
        let f: Evaluate = std::mem::transmute(*vtable::of(node).add(EVALUATE));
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
                warning!("canal con el paquete: argumentos con otra forma, apagado");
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
        Some(answer(actor, values[1] as u32, &values[2..count]))
    }
}

fn answer(actor: usize, channel: u32, a: &[f32]) -> f32 {
    if channel == HELLO {
        // El primer argumento va escrito en el paquete: comprueba que se leen bien.
        let good = a.first() == Some(&VERSION);
        if good && !GREETED.swap(true, Ordering::Relaxed) {
            info!("el paquete de LeX responde (entidad {actor:#x}, {a:?})");
        }
        let other = good && !a.get(1).is_some_and(|n| crate::light::greeted(*n));
        if other != STRANGER.swap(other, Ordering::Relaxed) && other {
            warning!("el paquete es de otra versión de LeX: se queda con los cosméticos que traía");
        }
        return f32::from(u8::from(good));
    }
    let out = super::world::answer(actor, channel, a);
    // Qué llevas en una ranura: el dos es el primero. Lo que no está en el paquete de ahora no
    // se puede dibujar, y es como no llevar nada.
    match (channel, a) {
        (EQUIPPED, [slot, 0.0]) if out >= 2.0 && Slot::ALL.get(*slot as usize).is_some_and(|s| !crate::light::there(*s, out as usize - 2)) => 1.0,
        _ => out,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un contexto del juego, con la entidad en su sitio, y la consulta tal como la hace
    /// el paquete: unos números escritos y otros por calcular.
    #[test]
    fn the_question_is_answered_like_the_game_asks_it() {
        unsafe extern "C" fn nothing() {}
        /// Una expresión: su tabla y lo que vale.
        #[repr(C)]
        struct Node {
            table: *const [*const (); 5],
            value: [f32; 4],
        }
        unsafe extern "C" fn compute(node: *mut c_void, _: *mut u8) -> *const Value {
            unsafe { (&raw const (*node.cast::<Node>()).value).cast() }
        }
        let table = [nothing as *const (), nothing as *const (), nothing as *const (), compute as *const (), nothing as *const ()];
        let node = |v: f32| Node { table: &raw const table, value: [0.0, 0.0, v, 0.0] };
        let stamp = node(lex_cosmetics::catalog::stamp() as f32);
        let known = |v: f32| Arg { value: u64::from(v.to_bits()), kind: 1 };
        let ask = |all: &[Arg]| {
            let args = Args { begin: all.as_ptr(), end: unsafe { all.as_ptr().add(all.len()) } };
            let mut context = [0u64; 16];
            unsafe { ours(context.as_mut_ptr().cast(), &args) }
        };
        let hello = |value: u64, kind: u32| [known(MAGIC), known(HELLO as f32), known(VERSION), Arg { value, kind }];
        let _turn = crate::alone();
        // Mientras LeX no está puesto, contesta el juego.
        assert_eq!(ask(&hello(0, 1)), None);
        crate::ACTIVE.store(true, Ordering::Relaxed);
        MODULE.0.store(1, Ordering::Relaxed);
        MODULE.1.store(usize::MAX, Ordering::Relaxed);
        assert_eq!((ask(&hello(&raw const stamp as u64, 0)), greeted(), same_list()), (Some(1.0), true, true));
        // Una consulta de otro paquete.
        assert_eq!(ask(&[known(1.0), known(1.0), known(1.0)]), None);
        // Algo que no es lo que se espera: se deja de contestar y no se cierra nada.
        assert_eq!(ask(&hello(0x10, 0)), None);
        assert_eq!(ask(&hello(&raw const stamp as u64, 0)), None);
        BROKEN.store(false, Ordering::Relaxed);
        CHECKED.store(0, Ordering::Relaxed);
    }
}
