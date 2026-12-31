//! Leer y escribir memoria del propio proceso sin arriesgar un cierre: si la
//! página ya no existe, la llamada falla en vez de tirar el juego.

use std::mem::MaybeUninit;
use std::sync::Mutex;

use windows::Win32::System::Diagnostics::Debug::{ReadProcessMemory, WriteProcessMemory};
use windows::Win32::System::Memory::{MEM_COMMIT, MEM_PRIVATE, MEMORY_BASIC_INFORMATION, PAGE_READWRITE, VirtualQuery};
use windows::Win32::System::Threading::GetCurrentProcess;

/// Tipos que se pueden formar con cualquier combinación de bytes.
///
/// # Safety
/// Solo para números, punteros en crudo y matrices de ellos.
pub unsafe trait Plain: Copy {}
unsafe impl Plain for u8 {}
unsafe impl Plain for u16 {}
unsafe impl Plain for u32 {}
unsafe impl Plain for u64 {}
unsafe impl Plain for i32 {}
unsafe impl Plain for i64 {}
unsafe impl Plain for f32 {}
unsafe impl Plain for usize {}
unsafe impl<T: Plain, const N: usize> Plain for [T; N] {}

pub fn read_into(at: usize, out: &mut [u8]) -> bool {
    if at < 0x1_0000 {
        return false;
    }
    let mut done = 0;
    unsafe { ReadProcessMemory(GetCurrentProcess(), at as *const _, out.as_mut_ptr().cast(), out.len(), Some(&mut done)) }.is_ok() && done == out.len()
}

pub fn read<T: Plain>(at: usize) -> Option<T> {
    let mut out = MaybeUninit::<T>::uninit();
    let bytes = unsafe { std::slice::from_raw_parts_mut(out.as_mut_ptr().cast::<u8>(), size_of::<T>()) };
    read_into(at, bytes).then(|| unsafe { out.assume_init() })
}

pub fn write<T: Plain>(at: usize, value: T) -> bool {
    let mut done = 0;
    unsafe { WriteProcessMemory(GetCurrentProcess(), at as *const _, (&raw const value).cast(), size_of::<T>(), Some(&mut done)) }.is_ok() && done == size_of::<T>()
}

/// `std::string` del juego: hasta 15 letras dentro del propio objeto; si es
/// más larga, un puntero. Después van la longitud y la capacidad.
pub fn text(at: usize, max: usize) -> Option<String> {
    text_of(read(at)?, max)
}

/// Lo mismo cuando el objeto ya se ha leído.
pub fn text_of(raw: [u64; 4], max: usize) -> Option<String> {
    let (len, capacity) = (raw[2] as usize, raw[3] as usize);
    if len > max || !(15..=4096).contains(&capacity) || len > capacity {
        return None;
    }
    let mut out = vec![0u8; len];
    if capacity < 16 {
        out.copy_from_slice(&bytes_of(&raw)[..len]);
    } else if len > 0 && !read_into(raw[0] as usize, &mut out) {
        return None;
    }
    String::from_utf8(out).ok()
}

pub fn bytes_of<T: Plain>(v: &T) -> &[u8] {
    unsafe { std::slice::from_raw_parts((v as *const T).cast(), size_of::<T>()) }
}

const CHUNK: usize = 4 << 20;
/// Una búsqueda cada vez: así ninguna confunde con el juego la copia que otra
/// está mirando.
static ONE: Mutex<()> = Mutex::new(());

/// Copia lo que se pueda. Mientras se mira, el juego puede soltar memoria: así
/// falta solo la página que ya no está y no los megas de alrededor.
fn copy(at: usize, out: &mut [u8]) -> bool {
    const PAGE: usize = 0x1000;
    if read_into(at, out) {
        return true;
    }
    if out.len() <= PAGE {
        out.fill(0);
        return false;
    }
    let half = (out.len() / 2).next_multiple_of(PAGE);
    let (a, b) = out.split_at_mut(half);
    let first = copy(at, a);
    copy(at + half, b) || first
}

/// Recorre la memoria de datos del juego a trozos. `visit` recibe la dirección
/// y el contenido como números de 64 bits; si devuelve `false`, se acaba.
pub fn each_chunk(mut visit: impl FnMut(usize, &[u64]) -> bool) {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let own_stack = 0u8;
    // Al terminar se borra: lo copiado no puede confundirse otro día con lo vivo.
    struct Buffer(Vec<u64>);
    impl Drop for Buffer {
        fn drop(&mut self) {
            self.0.fill(0);
            std::hint::black_box(&self.0);
        }
    }
    let mut held = Buffer(vec![0u64; CHUNK / 8]);
    let buffer = &mut held.0;
    // Ni lo copiado ni la pila de esta búsqueda, donde quedan trozos de ello.
    let own = [buffer.as_ptr() as usize, (&raw const own_stack) as usize];
    let mut at = 0usize;
    loop {
        let mut info = MEMORY_BASIC_INFORMATION::default();
        if unsafe { VirtualQuery(Some(at as *const _), &mut info, size_of_val(&info)) } == 0 {
            return;
        }
        let (base, size) = (info.BaseAddress as usize, info.RegionSize);
        if info.State == MEM_COMMIT && info.Type == MEM_PRIVATE && info.Protect == PAGE_READWRITE && !own.iter().any(|a| (base..base + size).contains(a)) {
            for from in (0..size).step_by(CHUNK) {
                let words = (size - from).min(CHUNK) / 8;
                let bytes = unsafe { std::slice::from_raw_parts_mut(buffer.as_mut_ptr().cast::<u8>(), words * 8) };
                if copy(base + from, bytes) && !visit(base + from, &buffer[..words]) {
                    return;
                }
            }
        }
        let next = base + size;
        if next <= at {
            return;
        }
        at = next;
    }
}
