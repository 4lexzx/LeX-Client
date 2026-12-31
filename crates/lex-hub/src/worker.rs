//! El servicio dentro de Cloudflare: las funciones que llama `worker/index.js`, que solo abre
//! las puertas y guarda la base de datos.

use std::cell::RefCell;

use lex_link::Key;
use lex_link::hub::{Hub, Id, Outside, Owner};
use lex_link::wire::LONGEST;

#[link(wasm_import_module = "lex")]
unsafe extern "C" {
    fn send(to: Id, text: *const u8, size: usize);
    fn close(who: Id, why: *const u8, size: usize);
    /// Deja el dueño en `to` y devuelve 1, o 0 si no hay.
    fn owner(key: *const u8, size: usize, to: *mut Owner) -> i32;
    fn own(key: *const u8, size: usize, by: *const Owner);
}

struct Js;
impl Outside for Js {
    fn send(&mut self, to: Id, text: String) {
        unsafe { send(to, text.as_ptr(), text.len()) }
    }
    fn close(&mut self, who: Id, why: &str) {
        unsafe { close(who, why.as_ptr(), why.len()) }
    }
    fn owner(&mut self, key: Key) -> Option<Owner> {
        let (key, mut by) = (key.to_string(), Owner::default());
        (unsafe { owner(key.as_ptr(), key.len(), &mut by) } == 1).then_some(by)
    }
    fn own(&mut self, key: Key, by: Owner) {
        let key = key.to_string();
        unsafe { own(key.as_ptr(), key.len(), &by) }
    }
}

thread_local! {
    static HUB: RefCell<Hub> = RefCell::new(Hub::default());
    /// Donde deja cada mensaje quien llama. Uno más largo que esto ya es demasiado.
    static INBOX: RefCell<Vec<u8>> = RefCell::new(vec![0; LONGEST + 1]);
}
fn with<R>(f: impl FnOnce(&mut Hub) -> R) -> R {
    HUB.with_borrow_mut(f)
}

#[unsafe(no_mangle)]
extern "C" fn inbox() -> *mut u8 {
    INBOX.with_borrow_mut(|b| b.as_mut_ptr())
}
#[unsafe(no_mangle)]
extern "C" fn enter(id: Id, now: f64) {
    with(|h| h.open(id, now, &mut Js));
}
#[unsafe(no_mangle)]
extern "C" fn hear(id: Id, size: usize, now: f64) {
    INBOX.with_borrow(|b| with(|h| h.hear(id, &String::from_utf8_lossy(&b[..size.min(b.len())]), now, &mut Js)));
}
#[unsafe(no_mangle)]
extern "C" fn leave(id: Id, now: f64) {
    with(|h| h.close(id, now));
}
#[unsafe(no_mangle)]
extern "C" fn tick(now: f64) {
    with(|h| h.tick(now, &mut Js));
}
#[unsafe(no_mangle)]
extern "C" fn people() -> u32 {
    with(|h| h.people())
}
