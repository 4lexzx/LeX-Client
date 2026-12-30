//! La rueda del zoom: la de un ratón o el dedo que se desliza por su botón.

use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};

static WHEEL: AtomicI64 = AtomicI64::new(0);
static WANTED: AtomicBool = AtomicBool::new(false);

/// Lo que se ha girado: 120 es una muesca.
pub fn turn_wheel(by: i64) {
    WHEEL.fetch_add(by, Ordering::Relaxed);
}
pub fn take_wheel() -> i64 {
    WHEEL.swap(0, Ordering::Relaxed)
}

/// Mientras dura el zoom la rueda es suya, y el juego no cambia de objeto.
pub fn want_wheel(on: bool) {
    WANTED.store(on, Ordering::Relaxed);
}
pub fn wants_wheel() -> bool {
    WANTED.load(Ordering::Relaxed)
}
