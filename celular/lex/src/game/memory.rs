//! Leer y escribir memoria del propio proceso sin arriesgar un cierre: si la
//! página ya no existe, la llamada falla en vez de tirar el juego.

use std::mem::MaybeUninit;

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
unsafe impl Plain for f32 {}
unsafe impl Plain for usize {}
unsafe impl<T: Plain, const N: usize> Plain for [T; N] {}

/// Android marca los punteros en su byte de arriba para cazar fallos: la
/// dirección de verdad es el resto.
const fn plain(at: usize) -> usize {
    at & 0x00FF_FFFF_FFFF_FFFF
}

/// La dirección a la que lleva un número, si puede ser un puntero a un objeto.
pub fn pointer(v: u64) -> Option<usize> {
    let at = plain(v as usize);
    (v % 8 == 0 && (0x1_0000..0x7FFF_FFFF_0000).contains(&at)).then_some(at)
}

#[cfg(target_os = "android")]
fn copy(at: usize, own: *mut u8, len: usize, out: bool) -> bool {
    let near = libc::iovec { iov_base: own.cast(), iov_len: len };
    let far = libc::iovec { iov_base: plain(at) as *mut _, iov_len: len };
    let done = unsafe {
        let me = libc::getpid();
        if out { libc::process_vm_writev(me, &near, 1, &far, 1, 0) } else { libc::process_vm_readv(me, &near, 1, &far, 1, 0) }
    };
    done == len as isize
}

/// En las pruebas, que se hacen en un PC.
#[cfg(windows)]
fn copy(at: usize, own: *mut u8, len: usize, out: bool) -> bool {
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn ReadProcessMemory(process: *mut c_void, at: *const c_void, own: *mut c_void, len: usize, done: *mut usize) -> i32;
        fn WriteProcessMemory(process: *mut c_void, at: *mut c_void, own: *const c_void, len: usize, done: *mut usize) -> i32;
    }
    let (mut done, at) = (0, plain(at));
    let ok = unsafe {
        let me = GetCurrentProcess();
        if out { WriteProcessMemory(me, at as _, own.cast(), len, &mut done) } else { ReadProcessMemory(me, at as _, own.cast(), len, &mut done) }
    };
    ok != 0 && done == len
}

pub fn read_into(at: usize, out: &mut [u8]) -> bool {
    plain(at) >= 0x1_0000 && copy(at, out.as_mut_ptr(), out.len(), false)
}

pub fn read<T: Plain>(at: usize) -> Option<T> {
    let mut out = MaybeUninit::<T>::uninit();
    let bytes = unsafe { std::slice::from_raw_parts_mut(out.as_mut_ptr().cast::<u8>(), size_of::<T>()) };
    read_into(at, bytes).then(|| unsafe { out.assume_init() })
}

pub fn write<T: Plain>(at: usize, value: T) -> bool {
    plain(at) >= 0x1_0000 && copy(at, (&raw const value).cast_mut().cast(), size_of::<T>(), true)
}

/// `std::string` del juego en Android: hasta 22 letras dentro del propio objeto,
/// con la longitud en el primer byte; si es más larga, capacidad, longitud y un
/// puntero.
pub fn text(at: usize, max: usize) -> Option<String> {
    text_of(read(at)?, max)
}

/// Lo mismo cuando el objeto ya se ha leído.
pub fn text_of(raw: [u64; 3], max: usize) -> Option<String> {
    let bytes = bytes_of(&raw);
    if bytes[0] & 1 == 0 {
        let len = usize::from(bytes[0] >> 1);
        return if len <= 22.min(max) { String::from_utf8(bytes[1..=len].to_vec()).ok() } else { None };
    }
    let (capacity, len) = (raw[0] as usize & !1, raw[1] as usize);
    if len > max || !(24..=8192).contains(&capacity) || len >= capacity {
        return None;
    }
    let mut out = vec![0u8; len];
    (len == 0 || read_into(raw[2] as usize, &mut out)).then(|| String::from_utf8(out).ok())?
}

pub fn bytes_of<T: Plain>(v: &T) -> &[u8] {
    unsafe { std::slice::from_raw_parts((v as *const T).cast(), size_of::<T>()) }
}

/// El programa del juego, ya cargado: dónde empieza, cuánto ocupa y qué versión es.
#[derive(Clone, Copy, Debug)]
pub struct Image {
    pub base: usize,
    pub size: usize,
    pub stamp: u64,
}

/// Un trozo de memoria del proceso, como lo cuenta Android.
#[derive(Clone, PartialEq, Debug)]
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub struct Region {
    pub at: std::ops::Range<usize>,
    pub readable: bool,
    pub writable: bool,
    pub name: String,
}

/// `7a1c000000-7a1c021000 rw-p 00000000 00:00 0    [anon:scudo:primary]`
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
fn region(line: &str) -> Option<Region> {
    let mut parts = line.splitn(6, ' ');
    let (from, to) = parts.next()?.split_once('-')?;
    let at = usize::from_str_radix(from, 16).ok()?..usize::from_str_radix(to, 16).ok()?;
    let how = parts.next()?;
    let name = parts.nth(3).unwrap_or_default().trim().to_string();
    Some(Region { at, readable: how.starts_with('r'), writable: how.starts_with("rw") && how.ends_with('p'), name })
}

#[cfg(target_os = "android")]
pub fn regions() -> Vec<Region> {
    std::fs::read_to_string("/proc/self/maps").unwrap_or_default().lines().filter_map(region).collect()
}

#[cfg(target_os = "android")]
impl Image {
    pub fn of_the_game() -> Option<Image> {
        let base = crate::hook::elf::Library::find(crate::hook::GAME)?.base;
        let all = regions();
        let name = &all.iter().find(|r| r.at.contains(&base))?.name;
        let end = all.iter().filter(|r| r.at.start >= base && r.name == *name).map(|r| r.at.end).max()?;
        // La huella del programa cambia con cada versión: basta con su principio.
        let head = unsafe { std::slice::from_raw_parts(base as *const u8, 0x4000) };
        let stamp = head.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3)) ^ (end - base) as u64;
        Some(Image { base, size: end - base, stamp })
    }
}

#[cfg(target_os = "android")]
const CHUNK: usize = 4 << 20;

/// Qué páginas están en uso. El juego reserva mucha más memoria de la que gasta, y en
/// muchos celulares solo con mirar una página sin usar Android la da de verdad: mirarlo
/// todo se comía más de un giga y el juego se cerraba.
#[cfg(target_os = "android")]
mod used {
    use super::{plain, runs};

    pub fn page() -> usize {
        static ONE: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        *ONE.get_or_init(|| usize::try_from(unsafe { libc::sysconf(libc::_SC_PAGESIZE) }).unwrap_or(4096))
    }

    /// Una marca por página, desde la que tiene esa dirección. `false` si en medio hay algo
    /// que ya no es del juego.
    pub fn marks(at: usize, out: &mut [u8]) -> bool {
        unsafe { libc::mincore((plain(at) & !(page() - 1)) as *mut _, out.len() * page(), out.as_mut_ptr()) == 0 }
    }

    /// Los tramos en uso de un trozo que empieza en una página.
    pub fn parts(at: usize, marks: &mut [u8]) -> Vec<std::ops::Range<usize>> {
        if !self::marks(at, marks) {
            // Mientras se mira, el juego puede soltar un trozo: se mira página a página.
            for (i, m) in marks.iter_mut().enumerate() {
                let one = std::slice::from_mut(m);
                if !self::marks(at + i * page(), one) {
                    one[0] = 0;
                }
            }
        }
        runs(marks)
    }
}

/// Los tramos seguidos de páginas en uso: las que tienen puesto el bit de abajo.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
fn runs(marks: &[u8]) -> Vec<std::ops::Range<usize>> {
    let mut out: Vec<std::ops::Range<usize>> = Vec::new();
    for i in (0..marks.len()).filter(|i| marks[*i] & 1 == 1) {
        match out.last_mut() {
            Some(r) if r.end == i => r.end = i + 1,
            _ => out.push(i..i + 1),
        }
    }
    out
}

/// Cuántos bytes seguidos están en uso desde ahí, hasta `most`.
#[cfg(target_os = "android")]
pub fn reach(at: usize, most: usize) -> usize {
    let page = used::page();
    let skip = plain(at) % page;
    let mut marks = vec![0u8; (skip + most).div_ceil(page)];
    let first = used::parts(plain(at) - skip, &mut marks).into_iter().next().filter(|r| r.start == 0);
    first.map_or(0, |r| (r.end * page).saturating_sub(skip).min(most))
}
#[cfg(not(target_os = "android"))]
pub fn reach(_: usize, most: usize) -> usize {
    most
}

/// Una búsqueda cada vez: así ninguna confunde con el juego la copia que otra
/// está mirando.
#[cfg(target_os = "android")]
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Copia lo que se pueda. Mientras se mira, el juego puede soltar memoria: así
/// falta solo la página que ya no está y no los megas de alrededor.
#[cfg(target_os = "android")]
fn copy_most(at: usize, out: &mut [u8]) -> bool {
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
    let first = copy_most(at, a);
    copy_most(at + half, b) || first
}

/// Dónde puede haber guardado algo el juego: la memoria que pide mientras juega.
/// Lo de Java, las pilas y los gráficos no interesan.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
fn of_the_heap(r: &Region) -> bool {
    r.writable && (r.name.is_empty() || ["[anon:libc_malloc", "[anon:scudo:", "[heap]", "[anon:partition_alloc"].iter().any(|n| r.name.starts_with(n)))
}

/// Recorre a trozos la memoria de datos que el juego está usando. `visit` recibe la
/// dirección y el contenido como números de 64 bits; si devuelve `false`, se acaba. Va
/// descansando: el juego sigue mientras tanto.
#[cfg(not(target_os = "android"))]
pub fn each_chunk(_: impl FnMut(usize, &[u64]) -> bool) {}
#[cfg(target_os = "android")]
pub fn each_chunk(visit: impl FnMut(usize, &[u64]) -> bool) {
    each_chunk_of(of_the_heap, visit);
}
#[cfg(target_os = "android")]
pub fn each_chunk_of(wanted: impl Fn(&Region) -> bool, mut visit: impl FnMut(usize, &[u64]) -> bool) {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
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
    let page = used::page();
    let mut marks = vec![0u8; CHUNK / page];
    let all = regions();
    // Lo copiado no se mira: está lleno de cosas con la misma forma.
    let own = plain(buffer.as_ptr() as usize)..plain(buffer.as_ptr() as usize) + CHUNK;
    for r in all.iter().filter(|r| wanted(r)) {
        for from in r.at.clone().step_by(CHUNK) {
            let pages = (r.at.end - from).min(CHUNK) / page;
            if from < own.end && from + pages * page > own.start {
                continue;
            }
            let runs = used::parts(from, &mut marks[..pages]);
            for run in &runs {
                let (at, len) = (from + run.start * page, run.len() * page);
                let bytes = unsafe { std::slice::from_raw_parts_mut(buffer.as_mut_ptr().cast::<u8>(), len) };
                if copy_most(at, bytes) && !visit(at, &buffer[..len / 8]) {
                    return;
                }
            }
            if !runs.is_empty() {
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_text_is_read_short_and_long() {
        let mut short = [0u8; 24];
        short[0] = 9 << 1;
        short[1..10].copy_from_slice(b"minecraft");
        let raw: [u64; 3] = std::array::from_fn(|i| u64::from_le_bytes(short[i * 8..][..8].try_into().unwrap()));
        assert_eq!(text_of(raw, 64).as_deref(), Some("minecraft"));
        assert_eq!(text((&raw const raw) as usize, 64).as_deref(), Some("minecraft"));
        assert_eq!(text_of(raw, 4), None);
        let long = "un nombre bastante más largo que veintidós letras";
        let raw = [64 | 1, long.len() as u64, long.as_ptr() as u64];
        assert_eq!(text_of(raw, 256).as_deref(), Some(long));
        // Con la marca de Android en el byte de arriba también.
        assert_eq!(text_of([raw[0], raw[1], raw[2] | 0xB4 << 56], 256).as_deref(), Some(long));
        assert_eq!((text_of([64 | 1, 5000, 0x10], 9999), text_of([64 | 1, 10, 0x10], 99)), (None, None));
    }

    #[test]
    fn what_cannot_be_read_does_not_crash() {
        let mut one = 5u32;
        let at = &raw mut one as usize;
        assert_eq!((read::<u32>(at), write(at, 8u32), read::<u32>(at)), (Some(5), true, Some(8)));
        assert_eq!((read::<u64>(0x10), read::<u64>(0x7FFF_FFFF_0000), write(0x10, 1u8)), (None, None, false));
    }

    /// Lo reservado sin usar no se mira.
    #[test]
    fn only_the_memory_in_use_is_looked_at() {
        // De cada marca solo cuenta el bit de abajo: Android no promete los demás.
        assert_eq!(runs(&[0, 1, 0x81, 0, 0x80, 1, 2]), [1..3, 5..6]);
        assert_eq!((runs(&[1; 4]), runs(&[0; 4]), runs(&[])), (vec![0..4], vec![], vec![]));
    }

    #[test]
    fn the_memory_map_is_understood() {
        let r = region("7a1c000000-7a1c021000 rw-p 00000000 00:00 0                              [anon:scudo:primary]").unwrap();
        assert_eq!((r.at, r.writable, r.name.as_str()), (0x7a_1c00_0000..0x7a_1c02_1000, true, "[anon:scudo:primary]"));
        let r = region("70000000-70001000 r-xp 00001000 fe:01 1234 /data/app/x y/lib/arm64/libminecraftpe.so").unwrap();
        assert!(r.readable && !r.writable && r.name.ends_with("libminecraftpe.so"));
        assert_eq!(region("nada"), None);
        let heap = |name: &str| of_the_heap(&Region { at: 0..1, readable: true, writable: true, name: name.into() });
        assert!(heap("") && heap("[anon:scudo:secondary]") && heap("[anon:libc_malloc]"));
        assert!(!heap("[anon:dalvik-main space]") && !heap("[stack]") && !heap("/dev/mali0") && !heap("[anon:stack_and_tls:123]"));
        // Con la marca de Android sigue siendo el mismo sitio.
        assert_eq!((pointer(0xB400_007A_1C00_0010), pointer(0x7A_1C00_0011), pointer(8)), (Some(0x7A_1C00_0010), None, None));
    }
}
