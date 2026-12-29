//! Cambiar una entrada de una tabla de funciones virtuales.

use windows::Win32::System::Memory::{PAGE_PROTECTION_FLAGS, PAGE_READWRITE, VirtualProtect};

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
    unsafe {
        let mut old = PAGE_PROTECTION_FLAGS(0);
        if VirtualProtect(slot.cast(), 8, PAGE_READWRITE, &mut old).is_err() {
            return false;
        }
        // Una sola escritura alineada: ningún hilo puede ver medio puntero.
        std::sync::atomic::AtomicPtr::from_ptr(slot.cast::<*mut ()>()).store(value.cast_mut(), std::sync::atomic::Ordering::SeqCst);
        let _ = VirtualProtect(slot.cast(), 8, old, &mut old);
        true
    }
}

/// Tabla virtual de un objeto COM o de C++.
///
/// # Safety
/// `object` tiene que apuntar a un objeto con tabla virtual.
pub unsafe fn of(object: *mut core::ffi::c_void) -> *mut *const () {
    unsafe { *object.cast::<*mut *const ()>() }
}
