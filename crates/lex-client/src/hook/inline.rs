//! Desvía el principio de una función con un salto de 5 bytes. El código que
//! pisa se copia a una página cercana para poder seguir llamando al original.

use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::Diagnostics::Debug::{CONTEXT, CONTEXT_FLAGS, FlushInstructionCache, GetThreadContext};
use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next};
use windows::Win32::System::Memory::{
    MEM_COMMIT, MEM_FREE, MEM_RESERVE, MEMORY_BASIC_INFORMATION, PAGE_EXECUTE_READWRITE, PAGE_PROTECTION_FLAGS, VirtualAlloc, VirtualProtect, VirtualQuery,
};
use windows::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentProcessId, GetCurrentThreadId, OpenThread, ResumeThread, SuspendThread, THREAD_GET_CONTEXT, THREAD_QUERY_INFORMATION, THREAD_SUSPEND_RESUME,
};

use super::{Original, x86};

const JUMP: usize = 5;
const ARENA: usize = 0x1_0000;
const SLOT: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookError {
    /// El principio de la función no se puede mover.
    Code,
    /// No hay memoria libre a menos de 2 GB.
    Memory,
    Protect,
    /// Algún hilo no salió de la zona a tiempo.
    Busy,
}

struct Arena {
    base: usize,
    used: usize,
}

struct Patch {
    target: usize,
    old: Vec<u8>,
}

static ARENAS: Mutex<Vec<Arena>> = Mutex::new(Vec::new());
static PATCHES: Mutex<Vec<Patch>> = Mutex::new(Vec::new());

fn near(a: usize, b: usize) -> bool {
    a.abs_diff(b) < 0x7000_0000
}

/// Un hueco ejecutable a tiro de un salto de 32 bits desde `origin`.
fn slot_near(origin: usize) -> Option<*mut u8> {
    let mut arenas = ARENAS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(a) = arenas.iter_mut().find(|a| near(a.base, origin) && a.used + SLOT <= ARENA) {
        a.used += SLOT;
        return Some((a.base + a.used - SLOT) as *mut u8);
    }
    // Se salta de región en región: preguntar cada 64 KB dentro de un ejecutable
    // de cientos de MB tarda varios segundos.
    let query = |at: usize| {
        let mut info = MEMORY_BASIC_INFORMATION::default();
        let ok = unsafe { VirtualQuery(Some(at as *const c_void), &mut info, size_of::<MEMORY_BASIC_INFORMATION>()) } != 0;
        ok.then_some((info.BaseAddress as usize, info.RegionSize, info.State == MEM_FREE))
    };
    let mut take = |at: usize| {
        let page = unsafe { VirtualAlloc(Some(at as *const c_void), ARENA, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE) };
        (!page.is_null()).then(|| {
            arenas.push(Arena { base: page as usize, used: SLOT });
            page.cast::<u8>()
        })
    };
    let (mut up, mut down) = (origin, origin);
    while up < origin + 0x6000_0000 {
        let Some((base, size, free)) = query(up) else { break };
        let at = base.next_multiple_of(ARENA);
        if free && at + ARENA <= base + size && near(at, origin) && let Some(slot) = take(at) {
            return Some(slot);
        }
        up = base + size;
    }
    while down > origin.saturating_sub(0x6000_0000).max(ARENA) {
        let Some((base, size, free)) = query(down) else { break };
        let at = (base + size).saturating_sub(ARENA) & !(ARENA - 1);
        if free && at >= base && near(at, origin) && let Some(slot) = take(at) {
            return Some(slot);
        }
        down = base.saturating_sub(1);
    }
    None
}

/// Reserva memoria ejecutable y escribible cerca de `origin` (para variables a
/// las que el código del juego llega con direcciones relativas).
pub fn near_block(origin: usize) -> Option<*mut u8> {
    slot_near(origin)
}

/// Cambia una sola llamada del juego por la nuestra, y apunta en `real` a dónde iba.
///
/// # Safety
/// `call` tiene que ser una llamada del juego y `ours`, una función como la suya.
pub unsafe fn divert(call: usize, ours: usize, real: &Original) -> Option<()> {
    unsafe {
        let old: [u8; 5] = crate::game::memory::read(call)?;
        if old[0] != 0xE8 {
            return None;
        }
        real.set((call as i64 + 5 + i64::from(i32::from_le_bytes(old[1..].try_into().ok()?))) as usize as *const ());
        // No llega hasta aquí de un salto: pasa por un sitio cercano.
        let near = near_block(call)?;
        let code = absolute_jump(ours);
        std::ptr::copy_nonoverlapping(code.as_ptr(), near, code.len());
        let to = i32::try_from(near as i64 - (call as i64 + 5)).ok()?;
        patch((call + 1) as *mut u8, &to.to_le_bytes()).ok()
    }
}

fn absolute_jump(to: usize) -> [u8; 14] {
    let mut code = [0xFF, 0x25, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    code[6..].copy_from_slice(&(to as u64).to_le_bytes());
    code
}

fn other_threads() -> Vec<HANDLE> {
    let mut out = Vec::with_capacity(256);
    unsafe {
        let (process, me) = (GetCurrentProcessId(), GetCurrentThreadId());
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) else { return out };
        let mut entry = THREADENTRY32 { dwSize: size_of::<THREADENTRY32>() as u32, ..Default::default() };
        let mut more = Thread32First(snap, &mut entry).is_ok();
        while more {
            if entry.th32OwnerProcessID == process
                && entry.th32ThreadID != me
                && let Ok(h) = OpenThread(THREAD_SUSPEND_RESUME | THREAD_GET_CONTEXT | THREAD_QUERY_INFORMATION, false, entry.th32ThreadID)
            {
                out.push(h);
            }
            more = Thread32Next(snap, &mut entry).is_ok();
        }
        let _ = CloseHandle(snap);
    }
    out
}

/// Identificadores de los demás hilos del juego.
pub fn thread_ids() -> Vec<u32> {
    let threads = other_threads();
    threads
        .into_iter()
        .map(|h| unsafe {
            let id = windows::Win32::System::Threading::GetThreadId(h);
            let _ = CloseHandle(h);
            id
        })
        .collect()
}

#[repr(align(16))]
struct Aligned(CONTEXT);

/// Escribe `bytes` en código vivo con los demás hilos parados y fuera de él.
///
/// # Safety
/// `at` tiene que ser código de `bytes.len()` bytes como mínimo.
pub unsafe fn patch(at: *mut u8, bytes: &[u8]) -> Result<(), HookError> {
    unsafe {
        let mut old = PAGE_PROTECTION_FLAGS(0);
        VirtualProtect(at.cast(), bytes.len(), PAGE_EXECUTE_READWRITE, &mut old).map_err(|_| HookError::Protect)?;
        let threads = other_threads();
        let range = at as u64..at as u64 + bytes.len() as u64;
        let mut done = false;
        // Con los hilos parados no se puede reservar memoria ni usar cerrojos:
        // alguno podría tenerlos.
        for _ in 0..50 {
            let mut busy = false;
            for h in &threads {
                SuspendThread(*h);
            }
            for h in &threads {
                let mut context = Aligned(CONTEXT { ContextFlags: CONTEXT_FLAGS(0x0010_0001), ..Default::default() });
                // El primer byte no cuenta: ahí el salto nuevo se ejecuta entero.
                if GetThreadContext(*h, &mut context.0).is_ok() && context.0.Rip > range.start && context.0.Rip < range.end {
                    busy = true;
                }
            }
            if !busy {
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), at, bytes.len());
                done = true;
            }
            for h in &threads {
                ResumeThread(*h);
            }
            if done {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        for h in threads {
            let _ = CloseHandle(h);
        }
        let _ = VirtualProtect(at.cast(), bytes.len(), old, &mut old);
        let _ = FlushInstructionCache(GetCurrentProcess(), Some(at.cast()), bytes.len());
        if done { Ok(()) } else { Err(HookError::Busy) }
    }
}

/// Cambia de una sola vez hasta 8 bytes que no crucen un bloque de 8.
unsafe fn swap(at: *mut u8, bytes: &[u8]) -> Result<(), HookError> {
    unsafe {
        let offset = at as usize % 8;
        debug_assert!(offset + bytes.len() <= 8);
        let mut old = PAGE_PROTECTION_FLAGS(0);
        VirtualProtect(at.cast(), bytes.len(), PAGE_EXECUTE_READWRITE, &mut old).map_err(|_| HookError::Protect)?;
        let word = at.sub(offset).cast::<u64>();
        let mut value = word.read_volatile().to_le_bytes();
        value[offset..offset + bytes.len()].copy_from_slice(bytes);
        AtomicU64::from_ptr(word).store(u64::from_le_bytes(value), Ordering::SeqCst);
        let _ = VirtualProtect(at.cast(), bytes.len(), old, &mut old);
        let _ = FlushInstructionCache(GetCurrentProcess(), Some(at.cast()), bytes.len());
        Ok(())
    }
}

/// Cinco bytes de relleno justo antes de la función.
unsafe fn padded(target: *const u8) -> bool {
    let before = unsafe { std::slice::from_raw_parts(target.sub(JUMP), JUMP) };
    before.iter().all(|b| *b == 0xCC) || before.iter().all(|b| *b == 0x90)
}

fn jump_to(from: usize, to: usize) -> Result<[u8; 5], HookError> {
    let rel = i32::try_from(to as i64 - (from as i64 + JUMP as i64)).map_err(|_| HookError::Memory)?.to_le_bytes();
    Ok([0xE9, rel[0], rel[1], rel[2], rel[3]])
}

/// Desvía `target` a `detour`. `original` queda listo antes de activar el salto.
///
/// Si se puede, solo se cambia la primera instrucción y de una sola vez: ningún
/// hilo puede estar a mitad de ella, así que no hace falta parar el juego.
///
/// # Safety
/// `target` tiene que ser el principio de una función y `detour` una función
/// con la misma firma y convención de llamada.
pub unsafe fn install(target: *const u8, detour: *const (), original: &Original) -> Result<(), HookError> {
    unsafe {
        let code = std::slice::from_raw_parts(target, 32);
        let slot = slot_near(target as usize).ok_or(HookError::Memory)?;
        let relay = absolute_jump(detour as usize);
        std::ptr::copy_nonoverlapping(relay.as_ptr(), slot, relay.len());
        if code[..2] == [0xEB, 0xF9] && *target.sub(JUMP) == 0xE9 {
            // Ya desviada así por otra carga de LeX: se encadena, cambiando solo
            // el destino del salto que hay en el relleno.
            let number = target.sub(4).cast::<i32>().cast_mut();
            let previous = absolute_jump((target as i64 + i64::from(number.read_unaligned())) as usize);
            std::ptr::copy_nonoverlapping(previous.as_ptr(), slot.add(16), previous.len());
            let _ = FlushInstructionCache(GetCurrentProcess(), Some(slot.cast()), SLOT);
            original.set(slot.add(16).cast());
            let jump = jump_to(target as usize - JUMP, slot as usize)?;
            return if number as usize % 4 == 0 { swap(number.cast(), &jump[1..]) } else { patch(number.cast(), &jump[1..]) };
        }
        let first = x86::decode(code).ok_or(HookError::Code)?.len;
        let offset = target as usize % 8;
        let whole = first >= JUMP && offset + JUMP <= 8;
        let short = !whole && first >= 2 && offset + 2 <= 8 && padded(target);
        // [0..14] salto a nuestro código; [16..] copia del principio y vuelta.
        let entry = slot.add(16);
        let (mut moved, taken) = x86::relocate(code, target as u64, entry as u64, if short { 2 } else { JUMP }).ok_or(HookError::Code)?;
        moved.extend(absolute_jump(target as usize + taken));
        if moved.len() + 16 > SLOT {
            return Err(HookError::Code);
        }
        std::ptr::copy_nonoverlapping(moved.as_ptr(), entry, moved.len());
        let _ = FlushInstructionCache(GetCurrentProcess(), Some(slot.cast()), SLOT);
        original.set(entry.cast());

        let old = code[..taken.max(JUMP)].to_vec();
        if whole {
            swap(target.cast_mut(), &jump_to(target as usize, slot as usize)?)?;
        } else if short {
            // El salto largo cabe en el relleno; al principio, uno corto hacia él.
            let before = target.sub(JUMP).cast_mut();
            let mut protect = PAGE_PROTECTION_FLAGS(0);
            VirtualProtect(before.cast(), JUMP, PAGE_EXECUTE_READWRITE, &mut protect).map_err(|_| HookError::Protect)?;
            std::ptr::copy_nonoverlapping(jump_to(before as usize, slot as usize)?.as_ptr(), before, JUMP);
            let _ = VirtualProtect(before.cast(), JUMP, protect, &mut protect);
            swap(target.cast_mut(), &[0xEB, 0xF9])?;
        } else {
            let mut jump = vec![0xCC; taken.max(JUMP)];
            jump[..JUMP].copy_from_slice(&jump_to(target as usize, slot as usize)?);
            patch(target.cast_mut(), &jump)?;
        }
        PATCHES.lock().unwrap_or_else(|e| e.into_inner()).push(Patch { target: target as usize, old });
        Ok(())
    }
}

/// Deja todas las funciones como estaban.
pub fn remove_all() {
    let patches = std::mem::take(&mut *PATCHES.lock().unwrap_or_else(|e| e.into_inner()));
    for p in patches.iter().rev() {
        let _ = unsafe { patch(p.target as *mut u8, &p.old) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static SUM: Original = Original::new();

    #[inline(never)]
    extern "C" fn sum(a: u64, b: u64) -> u64 {
        // Suficiente código para que la función no quepa en un `ret`.
        std::hint::black_box(a).wrapping_mul(3).wrapping_add(std::hint::black_box(b)) ^ 0x55
    }

    extern "C" fn detour(a: u64, b: u64) -> u64 {
        let f: extern "C" fn(u64, u64) -> u64 = unsafe { SUM.get() };
        f(a, b) + 1000
    }

    #[test]
    fn desvia_y_restaura() {
        let f = std::hint::black_box(sum as extern "C" fn(u64, u64) -> u64);
        let expected = f(7, 9);
        unsafe { install(f as *const u8, detour as *const (), &SUM) }.unwrap();
        assert_eq!(f(7, 9), expected + 1000);
        remove_all();
        assert_eq!(f(7, 9), expected);
    }

    /// Dos cargas de LeX en el mismo juego: la nueva se pone encima de la otra.
    #[test]
    fn se_encadenan() {
        static A: Original = Original::new();
        static B: Original = Original::new();
        extern "C" fn one(a: u64) -> u64 {
            unsafe { A.get::<extern "C" fn(u64) -> u64>()(a) + 10 }
        }
        extern "C" fn two(a: u64) -> u64 {
            unsafe { B.get::<extern "C" fn(u64) -> u64>()(a) * 2 }
        }
        // Una función con relleno delante, como las del juego: push rbx; mov eax,ecx; pop rbx; ret
        for body in [&[0x53u8, 0x90, 0x89, 0xC8, 0x5B, 0xC3][..], &[0x40, 0x53, 0x89, 0xC8, 0x5B, 0xC3], &[0x48, 0x8D, 0x41, 0x00, 0xC3, 0xCC], &[0xB8, 7, 0, 0, 0, 0x01, 0xC8, 0xC3]] {
            let page = unsafe { VirtualAlloc(None, 4096, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE) }.cast::<u8>();
            let f: extern "C" fn(u64) -> u64 = unsafe {
                std::ptr::write_bytes(page, 0xCC, 4096);
                std::ptr::copy_nonoverlapping(body.as_ptr(), page.add(64), body.len());
                std::mem::transmute(page.add(64))
            };
            let plain = f(5);
            unsafe { install(f as *const u8, one as *const (), &A) }.unwrap();
            assert_eq!(f(5), plain + 10);
            unsafe { install(f as *const u8, two as *const (), &B) }.unwrap();
            assert_eq!(f(5), (plain + 10) * 2);
            assert_eq!(unsafe { A.get::<extern "C" fn(u64) -> u64>() }(5), plain);
        }
    }

    #[test]
    fn desvia_una_funcion_de_windows() {
        use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
        use windows::core::{s, w};
        static REAL: Original = Original::new();
        type Metric = unsafe extern "system" fn(i32) -> i32;
        unsafe extern "system" fn fake(which: i32) -> i32 {
            let real: Metric = unsafe { REAL.get() };
            if which == 9999 { 4242 } else { unsafe { real(which) } }
        }
        unsafe {
            let _ = LoadLibraryW(w!("user32.dll"));
            let f: Metric = std::mem::transmute(GetProcAddress(GetModuleHandleW(w!("user32.dll")).unwrap(), s!("GetSystemMetrics")).unwrap());
            let width = f(0);
            install(f as *const u8, fake as *const (), &REAL).unwrap();
            assert_eq!(f(9999), 4242);
            assert_eq!(f(0), width);
        }
    }
}
