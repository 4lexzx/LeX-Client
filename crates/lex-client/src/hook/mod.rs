//! Ganchos: desviar funciones del juego y de Windows hacia el cliente.

pub mod inline;
pub mod scan;
pub mod vtable;
pub mod x86;

use std::sync::atomic::{AtomicPtr, Ordering};

/// Guarda la función original de un gancho para poder llamarla.
pub struct Original(AtomicPtr<()>);

impl Original {
    pub const fn new() -> Self {
        Self(AtomicPtr::new(std::ptr::null_mut()))
    }
    pub fn set(&self, p: *const ()) {
        self.0.store(p.cast_mut(), Ordering::Release);
    }
    pub fn is_set(&self) -> bool {
        !self.0.load(Ordering::Acquire).is_null()
    }
    /// # Safety
    /// `F` tiene que ser el tipo exacto de la función enganchada.
    #[inline]
    pub unsafe fn get<F: Copy>(&self) -> F {
        const { assert!(size_of::<F>() == size_of::<*mut ()>()) };
        let p = self.0.load(Ordering::Acquire);
        unsafe { std::mem::transmute_copy(&p) }
    }
}

impl Default for Original {
    fn default() -> Self {
        Self::new()
    }
}
