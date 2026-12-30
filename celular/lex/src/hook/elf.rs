//! Las funciones de fuera que llama una biblioteca ya cargada, y dónde tiene
//! apuntada cada una. Cambiando ese apunte se desvía solo lo que llama ella, sin
//! tocar la función ni a los demás.

use std::ffi::CStr;

/// Una biblioteca en memoria: dónde empieza y dónde están sus tablas.
#[derive(Clone, Copy, Debug)]
pub struct Library {
    pub base: usize,
    pub dynamic: usize,
}

const TEXTS: u64 = 5;
const SYMBOLS: u64 = 6;
const FIXES: u64 = 7;
const FIXES_SIZE: u64 = 8;
const CALLS: u64 = 23;
const CALLS_SIZE: u64 = 2;
/// Los mismos arreglos, comprimidos como los guarda Android.
const PACKED: u64 = 0x6000_0011;
const PACKED_SIZE: u64 = 0x6000_0012;

/// Los tipos de arreglo que son la dirección de una función.
#[cfg(target_arch = "aarch64")]
const KINDS: [u32; 3] = [1026, 1025, 257];
#[cfg(not(target_arch = "aarch64"))]
const KINDS: [u32; 3] = [7, 6, 1];

/// Un arreglo: dónde, de qué tipo y para qué función, y cuánto se suma.
type Fix = (u64, u64, u64);

unsafe fn word(at: usize) -> u64 {
    unsafe { (at as *const u64).read_unaligned() }
}

/// Lee los arreglos comprimidos: grupos que comparten distancia, tipo o suma.
unsafe fn unpack(at: usize, size: usize, mut each: impl FnMut(Fix)) -> Option<()> {
    let raw = unsafe { std::slice::from_raw_parts(at as *const u8, size) };
    let mut rest = raw.strip_prefix(b"APS2")?.iter();
    let mut number = || -> Option<i64> {
        let (mut out, mut by) = (0i64, 0);
        loop {
            let b = *rest.next()?;
            out |= i64::from(b & 0x7F).checked_shl(by)?;
            by += 7;
            if b & 0x80 == 0 {
                return Some(if by < 64 && b & 0x40 != 0 { out | -1i64 << by } else { out });
            }
        }
    };
    const SAME_INFO: i64 = 1;
    const SAME_STEP: i64 = 2;
    const SAME_SUM: i64 = 4;
    const SUMS: i64 = 8;
    let (mut left, mut offset) = (number()?, number()?);
    let mut sum = 0i64;
    while left > 0 {
        let (many, flags) = (number()?, number()?);
        let step = if flags & SAME_STEP != 0 { Some(number()?) } else { None };
        let info = if flags & SAME_INFO != 0 { Some(number()?) } else { None };
        match (flags & SUMS != 0, flags & SAME_SUM != 0) {
            (true, true) => sum = sum.wrapping_add(number()?),
            (true, false) => {}
            (false, _) => sum = 0,
        }
        for _ in 0..many {
            offset = offset.wrapping_add(match step {
                Some(s) => s,
                None => number()?,
            });
            let what = match info {
                Some(i) => i,
                None => number()?,
            };
            if flags & SUMS != 0 && flags & SAME_SUM == 0 {
                sum = sum.wrapping_add(number()?);
            }
            each((offset as u64, what as u64, sum as u64));
        }
        left -= many.max(1);
    }
    Some(())
}

impl Library {
    /// La que acaba en ese nombre, si el juego la tiene cargada.
    #[cfg(target_os = "android")]
    pub fn find(name: &str) -> Option<Library> {
        struct Search<'a>(&'a str, Option<Library>);
        unsafe extern "C" fn look(info: *mut libc::dl_phdr_info, _: libc::size_t, out: *mut libc::c_void) -> libc::c_int {
            const DYNAMIC: u32 = 2;
            unsafe {
                let (info, out) = (&*info, &mut *out.cast::<Search>());
                if info.dlpi_name.is_null() || !CStr::from_ptr(info.dlpi_name).to_bytes().ends_with(out.0.as_bytes()) {
                    return 0;
                }
                let parts = std::slice::from_raw_parts(info.dlpi_phdr, info.dlpi_phnum as usize);
                let base = info.dlpi_addr as usize;
                out.1 = parts.iter().find(|p| p.p_type == DYNAMIC).map(|p| Library { base, dynamic: base + p.p_vaddr as usize });
                out.1.is_some().into()
            }
        }
        let mut search = Search(name, None);
        unsafe { libc::dl_iterate_phdr(Some(look), (&raw mut search).cast()) };
        search.1
    }

    #[cfg(not(target_os = "android"))]
    pub fn find(_name: &str) -> Option<Library> {
        None
    }

    /// Lo que dicen sus tablas de cada una de esas cosas; cero si no lo dicen.
    unsafe fn table<const N: usize>(&self, wanted: [u64; N]) -> [usize; N] {
        let mut out = [0; N];
        for at in (self.dynamic..).step_by(16).take(256) {
            let (tag, value) = unsafe { (word(at), word(at + 8)) };
            if tag == 0 {
                break;
            }
            if let Some(i) = wanted.iter().position(|t| *t == tag) {
                out[i] = value as usize;
            }
        }
        out
    }

    /// Todos los arreglos que necesita al cargarse, menos los más comprimidos.
    unsafe fn each_fix(&self, mut see: impl FnMut(Fix)) {
        unsafe {
            let [fixes, fixes_size, calls, calls_size, packed, packed_size] = self.table([FIXES, FIXES_SIZE, CALLS, CALLS_SIZE, PACKED, PACKED_SIZE]);
            for (at, size) in [(calls, calls_size), (fixes, fixes_size)] {
                if at != 0 {
                    (0..size / 24).map(|i| self.base + at + i * 24).for_each(|r| see((word(r), word(r + 8), word(r + 16))));
                }
            }
            if packed != 0 {
                unpack(self.base + packed, packed_size, see);
            }
        }
    }

    /// Arregla los punteros de una copia, como hace Android al cargarla. `size`: lo
    /// que ocupa.
    ///
    /// # Safety
    /// Tiene que ser una copia propia, entera y que se pueda cambiar.
    pub unsafe fn settle(&self, size: usize) {
        /// Los que solo dependen de dónde se cargue, y los que apuntan a algo suyo.
        const RELATIVE: u32 = 1027;
        const DIRECT: [u32; 2] = [257, 1025];
        const LISTS: [u64; 4] = [36, 35, 0x6FFF_E000, 0x6FFF_E001];
        unsafe {
            let put = |at: u64, value: usize| {
                if at as usize + 8 <= size {
                    ((self.base + at as usize) as *mut u64).write_unaligned(value as u64);
                }
            };
            let [symbols] = self.table([SYMBOLS]);
            self.each_fix(|(at, info, sum)| {
                let kind = info as u32;
                if kind == RELATIVE {
                    put(at, self.base.wrapping_add(sum as usize));
                } else if DIRECT.contains(&kind) && symbols != 0 {
                    let value = word(self.base + symbols + (info >> 32) as usize * 24 + 8) as usize;
                    put(at, if value == 0 { 0 } else { self.base.wrapping_add(value).wrapping_add(sum as usize) });
                }
            });
            // Los más comprimidos: una dirección, y luego mapas de las 63 siguientes.
            let [a, a_size, b, b_size] = self.table(LISTS);
            let (list, len) = if a != 0 { (a, a_size) } else { (b, b_size) };
            let mut next = 0u64;
            for entry in (0..if list == 0 { 0 } else { len / 8 }).map(|i| word(self.base + list + i * 8)) {
                let one = |at: u64| {
                    if at as usize + 8 <= size {
                        put(at, self.base.wrapping_add(word(self.base + at as usize) as usize));
                    }
                };
                if entry & 1 == 0 {
                    one(entry);
                    next = entry + 8;
                } else {
                    (0..63).filter(|i| entry >> (i + 1) & 1 != 0).for_each(|i| one(next + i * 8));
                    next += 63 * 8;
                }
            }
        }
    }

    /// Los sitios donde tiene apuntada una función de fuera.
    ///
    /// # Safety
    /// La biblioteca tiene que seguir cargada.
    pub unsafe fn slots(&self, wanted: &CStr) -> Vec<usize> {
        unsafe {
            let [texts, symbols] = self.table([TEXTS, SYMBOLS]);
            if texts == 0 || symbols == 0 {
                return Vec::new();
            }
            let mut out = Vec::new();
            self.each_fix(|(offset, info, _)| {
                let symbol = (info >> 32) as usize;
                if symbol == 0 || !KINDS.contains(&(info as u32)) {
                    return;
                }
                let name = (word(self.base + symbols + symbol * 24) as u32) as usize;
                if CStr::from_ptr((self.base + texts + name) as *const _) == wanted {
                    out.push(self.base + offset as usize);
                }
            });
            out
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &[u8] = b"\0glClear\0glBindTexture\0";

    /// Una biblioteca de mentira: solo sus tablas.
    struct Fake {
        symbols: Vec<[u64; 3]>,
        calls: Vec<[u64; 3]>,
        packed: Vec<u8>,
        dynamic: Vec<[u64; 2]>,
    }

    fn fake(packed: Vec<u8>) -> Box<Fake> {
        let kind = u64::from(KINDS[0]);
        let mut f = Box::new(Fake { symbols: vec![[0; 3], [1, 0, 0], [9, 0, 0]], calls: vec![[0x100, 1 << 32 | kind, 0], [0x108, 2 << 32 | kind, 0], [0x110, 2 << 32 | 99, 0]], packed, dynamic: Vec::new() });
        let at = |p: *const u8| p as u64;
        f.dynamic = vec![
            [TEXTS, at(TEXT.as_ptr())],
            [SYMBOLS, at(f.symbols.as_ptr().cast())],
            [CALLS, at(f.calls.as_ptr().cast())],
            [CALLS_SIZE, 72],
            [PACKED, at(f.packed.as_ptr())],
            [PACKED_SIZE, f.packed.len() as u64],
            [0, 0],
        ];
        f
    }

    fn signed(mut v: i64) -> Vec<u8> {
        let mut out = Vec::new();
        loop {
            let b = (v & 0x7F) as u8;
            v >>= 7;
            let last = (v == 0 && b & 0x40 == 0) || (v == -1 && b & 0x40 != 0);
            out.push(if last { b } else { b | 0x80 });
            if last {
                return out;
            }
        }
    }

    #[test]
    fn it_finds_where_a_function_is_noted_down() {
        let kind = i64::from(KINDS[1]);
        // Dos grupos: uno con todo en común y otro con cada cosa por separado.
        let numbers = [4, 0x1000, 2, 3, 8, 2 << 32 | kind, 2, 8, 0x20, 1 << 32 | kind, -5, -8, 2 << 32 | kind, 700];
        let packed: Vec<u8> = b"APS2".iter().copied().chain(numbers.into_iter().flat_map(signed)).collect();
        let f = fake(packed);
        let library = Library { base: 0, dynamic: f.dynamic.as_ptr() as usize };
        unsafe {
            assert_eq!(library.slots(c"glBindTexture"), [0x108, 0x1008, 0x1010, 0x1028]);
            assert_eq!(library.slots(c"glClear"), [0x100, 0x1030]);
            assert!(library.slots(c"glBind").is_empty());
        }
    }

    #[test]
    fn broken_tables_are_left_alone() {
        let f = fake(b"APS2\x05".to_vec());
        let library = Library { base: 0, dynamic: f.dynamic.as_ptr() as usize };
        assert_eq!(unsafe { library.slots(c"glBindTexture") }, [0x108]);
    }
}
