//! En qué funciones pasa el tiempo un hilo del juego: se le mira muchas veces
//! por segundo y se cuenta por dónde iba. Solo para pruebas.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Diagnostics::Debug::{CONTEXT, CONTEXT_FLAGS, GetThreadContext, RtlLookupFunctionEntry, RtlVirtualUnwind, UNW_FLAG_NHANDLER};
use windows::Win32::System::LibraryLoader::{GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, GetModuleFileNameW, GetModuleHandleExW};
use windows::Win32::System::Threading::{OpenThread, ResumeThread, SuspendThread, THREAD_ALL_ACCESS};

const DEEP: usize = 160;

#[repr(align(16))]
struct Aligned(CONTEXT);

/// Las funciones por las que va, de dentro a fuera. Con el hilo parado no se
/// puede pedir memoria: podría tener él el candado.
unsafe fn walk(c: &mut CONTEXT, out: &mut [u64; DEEP]) -> usize {
    let mut n = 0;
    while n < DEEP && c.Rip > 0x1_0000 {
        let mut base = 0;
        unsafe {
            let f = RtlLookupFunctionEntry(c.Rip, &mut base, None);
            if f.is_null() {
                // Una función sin marco: la vuelta está arriba de la pila.
                let Some(back) = crate::game::memory::read::<u64>(c.Rsp as usize) else { break };
                out[n] = c.Rip;
                (c.Rip, c.Rsp) = (back, c.Rsp + 8);
            } else {
                out[n] = base + u64::from((*f).BeginAddress);
                let (mut data, mut frame) = (std::ptr::null_mut(), 0);
                _ = RtlVirtualUnwind(UNW_FLAG_NHANDLER, base, c.Rip, f, c, &mut data, &mut frame, None);
            }
        }
        n += 1;
    }
    n
}

pub fn name(at: u64) -> String {
    let mut m = Default::default();
    let ok = unsafe { GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, windows::core::PCWSTR(at as *const u16), &mut m) };
    if ok.is_err() {
        return format!("{at:x}");
    }
    let mut n = [0u16; 260];
    let l = unsafe { GetModuleFileNameW(Some(m), &mut n) } as usize;
    let file = String::from_utf16_lossy(&n[..l]);
    format!("{}+{:x}", file.rsplit('\\').next().unwrap_or("?").replace("Minecraft.Windows.exe", "MC"), at - m.0 as u64)
}

/// Mira el hilo durante `ms` y devuelve las funciones que más tiempo se llevan:
/// contando lo que llaman, y solas.
pub fn run(thread: u32, ms: u64, top: usize) -> String {
    let Ok(t) = (unsafe { OpenThread(THREAD_ALL_ACCESS, false, thread) }) else { return "sin hilo".into() };
    let (mut whole, mut own, mut calls): (HashMap<u64, u32>, HashMap<u64, u32>, HashMap<(u64, u64), u32>) = Default::default();
    let (begin, mut samples) = (Instant::now(), 0u32);
    let mut frames = [0u64; DEEP];
    while begin.elapsed() < Duration::from_millis(ms) {
        std::thread::sleep(Duration::from_millis(1));
        let mut c = Aligned(CONTEXT { ContextFlags: CONTEXT_FLAGS(0x0010_000B), ..Default::default() });
        let n = unsafe {
            if SuspendThread(t) == u32::MAX {
                break;
            }
            let n = if GetThreadContext(t, &mut c.0).is_ok() { walk(&mut c.0, &mut frames) } else { 0 };
            ResumeThread(t);
            n
        };
        if n == 0 {
            continue;
        }
        samples += 1;
        *own.entry(frames[0]).or_default() += 1;
        let mut seen: Vec<u64> = Vec::with_capacity(n);
        for (i, f) in frames[..n].iter().enumerate() {
            if !seen.contains(f) {
                seen.push(*f);
                *whole.entry(*f).or_default() += 1;
                if i > 0 {
                    *calls.entry((*f, frames[i - 1])).or_default() += 1;
                }
            }
        }
    }
    _ = unsafe { CloseHandle(t) };
    let percent = |n: u32| f64::from(n) * 100.0 / f64::from(samples.max(1));
    let sorted = |m: &HashMap<u64, u32>| {
        let mut all: Vec<(u64, u32)> = m.iter().map(|(a, n)| (*a, *n)).collect();
        all.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        all
    };
    let mut out = format!("{samples} muestras en {:?}\ncon lo que llaman:\n", begin.elapsed());
    for (f, n) in sorted(&whole).into_iter().take(top) {
        let mut inner: Vec<_> = calls.iter().filter(|((a, _), _)| *a == f).map(|((_, b), n)| (*b, *n)).collect();
        inner.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        let inner: Vec<String> = inner.iter().take(4).filter(|(_, n)| percent(*n) >= 2.0).map(|(b, n)| format!("{} {:.0}", name(*b), percent(*n))).collect();
        out += &format!("{:5.1} % {} → {}\n", percent(n), name(f), inner.join(", "));
    }
    out += "solas:\n";
    for (f, n) in sorted(&own).into_iter().take(top / 2) {
        out += &format!("{:5.1} % {}\n", percent(n), name(f));
    }
    out
}

/// Cada vez que el juego mide un modelo entero: qué modelo, cuántos vértices y
/// si algo ha cambiado desde la vez anterior.
pub fn boxes(at: usize, ms: u64) -> String {
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicU64, Ordering};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    #[derive(Default, Clone)]
    struct Seen {
        calls: u32,
        cubes: Vec<(u32, u32)>,
        results: u32,
        last: [f32; 6],
        spent: u64,
    }
    static REAL: crate::hook::Original = crate::hook::Original::new();
    static SEEN: Mutex<Option<HashMap<usize, Seen>>> = Mutex::new(None);
    static SPENT: AtomicU64 = AtomicU64::new(0);
    unsafe extern "system" fn measured(this: *const u64, out: *mut [f32; 6]) -> *mut [f32; 6] {
        let begin = Instant::now();
        let r = unsafe { REAL.get::<unsafe extern "system" fn(*const u64, *mut [f32; 6]) -> *mut [f32; 6]>()(this, out) };
        let spent = begin.elapsed().as_nanos() as u64;
        SPENT.fetch_add(spent, Ordering::Relaxed);
        if let Ok(mut seen) = SEEN.lock()
            && let Some(seen) = seen.as_mut()
        {
            let e = seen.entry(this as usize).or_default();
            e.calls += 1;
            e.spent += spent;
            let (mut cubes, mut corners) = (0u32, 0u32);
            unsafe {
                for part in (*this.add(7)..*this.add(8)).step_by(8) {
                    let part = *(part as *const *const u64);
                    for cube in (*part.add(0xD8 / 8)..*part.add(0xE0 / 8)).step_by(0xF0) {
                        let cube = cube as *const u64;
                        cubes += 1;
                        corners += ((*cube.add(7) - *cube.add(6)) / 20) as u32;
                    }
                }
                if e.cubes.last() != Some(&(cubes, corners)) {
                    e.cubes.push((cubes, corners));
                }
                if e.last != *out {
                    e.last = *out;
                    e.results += 1;
                }
            }
        }
        r
    }
    let base = unsafe { GetModuleHandleW(None) }.map_or(0, |m| m.0 as usize);
    if !REAL.is_set()
        && let Err(e) = unsafe { crate::hook::inline::install((base + at) as *const u8, measured as *const (), &REAL) }
    {
        return format!("no se pudo mirar: {e:?}");
    }
    *SEEN.lock().unwrap_or_else(|e| e.into_inner()) = Some(HashMap::new());
    SPENT.store(0, Ordering::Relaxed);
    std::thread::sleep(Duration::from_millis(ms));
    let seen = SEEN.lock().unwrap_or_else(|e| e.into_inner()).take().unwrap_or_default();
    let mut all: Vec<_> = seen.into_iter().collect();
    all.sort_by_key(|(_, s)| std::cmp::Reverse(s.spent));
    let calls: u32 = all.iter().map(|a| a.1.calls).sum();
    let mut out = format!("{calls} veces, {} modelos, {:.1} ms de {ms}\n", all.len(), SPENT.load(Ordering::Relaxed) as f64 / 1e6);
    for (m, s) in all.iter().take(16) {
        let n = s.cubes.len();
        out += &format!("  {m:x}: {} veces, {:.1} ms, {n} tamaños distintos: {:?}…{:?}, {} resultados\n", s.calls, s.spent as f64 / 1e6, &s.cubes[..n.min(3)], s.cubes.last(), s.results);
    }
    out
}
