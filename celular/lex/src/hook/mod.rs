//! Ganchos: desviar funciones del juego y de Android hacia el cliente.

pub mod elf;
pub mod files;
pub mod scan;

use std::ffi::CStr;
use std::sync::atomic::{AtomicPtr, Ordering};

/// La biblioteca del juego.
pub const GAME: &str = "libminecraftpe.so";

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
    /// Dónde está apuntada. Si otro mod se pone delante, el lanzador la cambia
    /// aquí mismo: por eso se lee cada vez que se llama.
    pub fn place(&self) -> *mut *mut () {
        self.0.as_ptr()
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

/// Desvía una función a `detour`; la de antes queda en `original`.
///
/// # Safety
/// Las dos tienen que ser funciones vivas y con los mismos argumentos.
pub unsafe fn inline(target: usize, detour: *const (), original: &Original) -> bool {
    target != 0 && !original.is_set() && unsafe { crate::loader::hook(target, detour, original) }
}

/// Desvía a `detour` las llamadas que una biblioteca hace a una función de fuera.
///
/// # Safety
/// `detour` tiene que recibir lo mismo que esa función.
pub unsafe fn import(library: &str, name: &CStr, detour: *const (), original: &Original) -> bool {
    let Some(library) = elf::Library::find(library) else { return false };
    let slots = unsafe { library.slots(name) };
    for slot in &slots {
        let slot = *slot as *mut *const ();
        let current = unsafe { *slot };
        if current != detour && !current.is_null() {
            if !original.is_set() {
                original.set(current);
            }
            unsafe { vtable::write(slot, detour) };
        }
    }
    !slots.is_empty() && original.is_set()
}

pub mod vtable {
    //! Cambiar una entrada de una tabla de funciones virtuales.

    use super::Original;

    /// Pone `detour` en `table[index]` y guarda lo que había en `original`.
    ///
    /// # Safety
    /// `table` tiene que ser una tabla virtual viva con más de `index` entradas.
    pub unsafe fn replace(table: *mut *const (), index: usize, detour: *const (), original: &Original) -> bool {
        unsafe {
            let slot = table.add(index);
            let current = *slot;
            if current.is_null() || current == detour {
                return false;
            }
            original.set(current);
            write(slot, detour)
        }
    }

    /// # Safety
    /// `slot` tiene que ser una dirección válida y alineada.
    pub unsafe fn write(slot: *mut *const (), value: *const ()) -> bool {
        // Android deja estas tablas en solo lectura: se abre la página un momento.
        #[cfg(target_os = "android")]
        unsafe {
            let page = libc::sysconf(libc::_SC_PAGESIZE).max(4096) as usize;
            let from = (slot as usize & !(page - 1)) as *mut libc::c_void;
            if libc::mprotect(from, page, libc::PROT_READ | libc::PROT_WRITE) != 0 {
                return false;
            }
            // Una sola escritura alineada: ningún hilo puede ver medio puntero.
            std::sync::atomic::AtomicPtr::from_ptr(slot.cast::<*mut ()>()).store(value.cast_mut(), std::sync::atomic::Ordering::SeqCst);
            true
        }
        #[cfg(not(target_os = "android"))]
        unsafe {
            std::sync::atomic::AtomicPtr::from_ptr(slot.cast::<*mut ()>()).store(value.cast_mut(), std::sync::atomic::Ordering::SeqCst);
            true
        }
    }

    /// Tabla virtual de un objeto de C++.
    ///
    /// # Safety
    /// `object` tiene que apuntar a un objeto con tabla virtual.
    pub unsafe fn of(object: *mut core::ffi::c_void) -> *mut *const () {
        unsafe { *object.cast::<*mut *const ()>() }
    }
}
