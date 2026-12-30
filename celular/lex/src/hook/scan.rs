//! Encuentra funciones del juego por su forma: textos que usan, llamadas que hacen e
//! instrucciones que contienen. Como en PC, pero con el programa de Android (ELF) y
//! el procesador de los celulares (arm64). Así una actualización que solo mueve el
//! código no rompe el cliente.

use std::collections::HashMap;
use std::ops::Range;

use memchr::memmem;

/// Instrucciones de arm64: todas ocupan cuatro bytes. `at` es dónde está cada una.
pub mod arm {
    const fn signed(v: u32, bits: u32) -> i32 {
        ((v << (32 - bits)) as i32) >> (32 - bits)
    }

    /// `adrp xN, página`.
    pub const fn page(w: u32, at: u32) -> Option<(u8, u32)> {
        if w & 0x9F00_0000 != 0x9000_0000 {
            return None;
        }
        let by = signed((w >> 5 & 0x7_FFFF) << 2 | (w >> 29 & 3), 21);
        Some(((w & 31) as u8, (at & !0xFFF).wrapping_add((by as u32) << 12)))
    }

    /// `adr xN, dirección`.
    pub const fn near(w: u32, at: u32) -> Option<(u8, u32)> {
        if w & 0x9F00_0000 != 0x1000_0000 {
            return None;
        }
        let by = signed((w >> 5 & 0x7_FFFF) << 2 | (w >> 29 & 3), 21);
        Some(((w & 31) as u8, at.wrapping_add(by as u32)))
    }

    /// `add xD, xN, #número`: destino, origen y número.
    pub const fn add(w: u32) -> Option<(u8, u8, u32)> {
        if w & 0xFF80_0000 != 0x9100_0000 {
            return None;
        }
        let by = (w >> 10 & 0xFFF) << if w & 1 << 22 != 0 { 12 } else { 0 };
        Some(((w & 31) as u8, (w >> 5 & 31) as u8, by))
    }

    /// `sub xD, xN, #número`.
    pub const fn sub(w: u32) -> Option<(u8, u8, u32)> {
        if w & 0xFF80_0000 != 0xD100_0000 {
            return None;
        }
        let by = (w >> 10 & 0xFFF) << if w & 1 << 22 != 0 { 12 } else { 0 };
        Some(((w & 31) as u8, (w >> 5 & 31) as u8, by))
    }

    /// `mov xD, xM`: destino y origen.
    pub const fn copy(w: u32) -> Option<(u8, u8)> {
        if w & 0xFFE0_FFE0 == 0xAA00_03E0 { Some(((w & 31) as u8, (w >> 16 & 31) as u8)) } else { None }
    }

    /// `bl función`.
    pub const fn call(w: u32, at: u32) -> Option<u32> {
        if w & 0xFC00_0000 == 0x9400_0000 { Some(at.wrapping_add((signed(w & 0x3FF_FFFF, 26) << 2) as u32)) } else { None }
    }

    /// `b dirección`.
    pub const fn jump(w: u32, at: u32) -> Option<u32> {
        if w & 0xFC00_0000 == 0x1400_0000 { Some(at.wrapping_add((signed(w & 0x3FF_FFFF, 26) << 2) as u32)) } else { None }
    }

    /// Un salto con condición: `b.x`, `cbz`, `cbnz`, `tbz` o `tbnz`.
    pub const fn branch(w: u32, at: u32) -> Option<u32> {
        if w & 0xFF00_0000 == 0x5400_0000 || w & 0x7E00_0000 == 0x3400_0000 {
            Some(at.wrapping_add((signed(w >> 5 & 0x7_FFFF, 19) << 2) as u32))
        } else if w & 0x7E00_0000 == 0x3600_0000 {
            Some(at.wrapping_add((signed(w >> 5 & 0x3FFF, 14) << 2) as u32))
        } else {
            None
        }
    }

    /// `blr xN`: por qué registro llama.
    pub const fn call_by(w: u32) -> Option<u8> {
        if w & 0xFFFF_FC1F == 0xD63F_0000 { Some((w >> 5 & 31) as u8) } else { None }
    }

    /// `br xN`.
    pub const fn jump_by(w: u32) -> Option<u8> {
        if w & 0xFFFF_FC1F == 0xD61F_0000 { Some((w >> 5 & 31) as u8) } else { None }
    }

    pub const fn is_return(w: u32) -> bool {
        w == 0xD65F_03C0
    }

    /// Leer o guardar algo en `[registro + desfase]`.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Memory {
        pub load: bool,
        /// Bytes que ocupa.
        pub size: u8,
        /// En un registro de decimales.
        pub float: bool,
        pub value: u8,
        pub base: u8,
        pub by: i32,
    }

    pub const fn memory(w: u32) -> Option<Memory> {
        let float = w & 1 << 26 != 0;
        let (kind, wide) = (w >> 22 & 3, w >> 30);
        // Con un registro de 16 bytes, el tamaño va repartido en dos sitios.
        let huge = float && wide == 0 && kind >= 2;
        let power = if huge { 4 } else { wide };
        let by = if w & 0x3B00_0000 == 0x3900_0000 {
            ((w >> 10 & 0xFFF) << power) as i32
        } else if w & 0x3B20_0C00 == 0x3800_0000 {
            signed(w >> 12 & 0x1FF, 9)
        } else {
            return None;
        };
        Some(Memory { load: kind != 0 && !(huge && kind == 2), size: 1 << power, float, value: (w & 31) as u8, base: (w >> 5 & 31) as u8, by })
    }

    /// `mov wN, #número` de una sola instrucción.
    pub const fn number(w: u32) -> Option<(u8, u32)> {
        match w & 0x7F80_0000 {
            0x5280_0000 => Some(((w & 31) as u8, (w >> 5 & 0xFFFF) << (16 * (w >> 21 & 1)))),
            0x1280_0000 => Some(((w & 31) as u8, !((w >> 5 & 0xFFFF) << (16 * (w >> 21 & 1))))),
            _ => None,
        }
    }

    /// `cmp wN, #número`.
    pub const fn compare(w: u32) -> Option<(u8, u32)> {
        if w & 0x7F80_001F == 0x7100_001F { Some(((w >> 5 & 31) as u8, (w >> 10 & 0xFFF) << if w & 1 << 22 != 0 { 12 } else { 0 })) } else { None }
    }
}

/// Un trozo del programa: dónde está y si es código.
#[derive(Clone, Debug)]
struct Part {
    at: Range<u32>,
    code: bool,
}

/// El programa del juego tal como queda en memoria. Todas las direcciones son
/// relativas a su principio.
pub struct Image {
    pub base: usize,
    pub size: usize,
    parts: Vec<Part>,
    /// La tabla de funciones que trae para los errores, ordenada: dónde y cuántas.
    table: Option<(u32, u32)>,
    /// Desde la primera función hasta la última.
    code: Range<u32>,
}

unsafe fn get<T: Copy>(at: usize) -> T {
    unsafe { (at as *const T).read_unaligned() }
}

impl Image {
    /// # Safety
    /// En `base` tiene que haber un programa entero, cargado y quieto. `readable`:
    /// los trozos que se pueden leer; vacío, todos.
    pub unsafe fn new(base: usize, readable: &[Range<usize>]) -> Option<Image> {
        const LOAD: u32 = 1;
        const TABLE: u32 = 0x6474_E550;
        unsafe {
            if get::<[u8; 4]>(base) != *b"\x7FELF" {
                return None;
            }
            let (from, each, count) = (get::<u64>(base + 0x20) as usize, get::<u16>(base + 0x36) as usize, get::<u16>(base + 0x38) as usize);
            let (mut parts, mut table, mut size) = (Vec::new(), None, 0);
            for p in (0..count).map(|i| base + from + i * each) {
                let (kind, how, at, len) = (get::<u32>(p), get::<u32>(p + 4), get::<u64>(p + 16) as u32, get::<u64>(p + 40) as u32);
                match kind {
                    LOAD => {
                        size = size.max((at + len) as usize);
                        let part = |at: Range<u32>| Part { at, code: how & 1 != 0 };
                        if readable.is_empty() {
                            parts.push(part(at..at + len));
                        }
                        for r in readable {
                            let (a, b) = (r.start.max(base + at as usize), r.end.min(base + (at + len) as usize));
                            if a < b {
                                parts.push(part((a - base) as u32..(b - base) as u32));
                            }
                        }
                    }
                    TABLE => table = Some(at),
                    _ => {}
                }
            }
            let mut out = Image { base, size, parts, table: None, code: 0..0 };
            // Versión 1, cuántas en cuatro bytes y direcciones relativas a la tabla.
            if let Some(at) = table
                && let Some([1, _, 3, 0x3B]) = out.read::<[u8; 4]>(at)
                && let Some(count) = out.read::<u32>(at + 8).filter(|n| *n > 0)
            {
                out.table = Some((at, count));
                let (first, last) = (out.row(0)?.0, out.row(count - 1)?);
                out.code = first..out.end_of(last, last.0 + 4);
            }
            Some(out)
        }
    }

    fn read<T: Copy>(&self, rva: u32) -> Option<T> {
        self.bytes(rva, size_of::<T>()).map(|b| unsafe { b.as_ptr().cast::<T>().read_unaligned() })
    }

    pub fn bytes(&self, rva: u32, len: usize) -> Option<&[u8]> {
        let p = self.parts.iter().find(|p| p.at.contains(&rva))?;
        ((p.at.end - rva) as usize >= len).then(|| unsafe { std::slice::from_raw_parts((self.base + rva as usize) as *const u8, len) })
    }

    pub fn u32(&self, rva: u32) -> Option<u32> {
        self.read(rva)
    }

    pub fn in_code(&self, rva: u32) -> bool {
        rva % 4 == 0 && self.code.contains(&rva)
    }

    /// Puntero guardado en `rva`, como dirección relativa.
    pub fn pointer(&self, rva: u32) -> Option<u32> {
        u32::try_from((self.read::<u64>(rva)? as usize).checked_sub(self.base)?).ok().filter(|p| (*p as usize) < self.size)
    }

    /// Todas las veces que está escrito un texto entero (acaba en cero y no es la
    /// cola de otro más largo).
    pub fn texts(&self, s: &str) -> Vec<u32> {
        let needle: Vec<u8> = s.bytes().chain([0]).collect();
        let mut out = Vec::new();
        for p in &self.parts {
            // Los textos van delante del código, en el mismo trozo.
            let end = if p.code && p.at.contains(&self.code.start) { self.code.start } else { p.at.end };
            let Some(data) = self.bytes(p.at.start, end.saturating_sub(p.at.start) as usize) else { continue };
            out.extend(memmem::find_iter(data, &needle).filter(|i| *i == 0 || !(0x20..0x7F).contains(&data[i - 1])).map(|i| p.at.start + i as u32));
        }
        out
    }

    /// La función número `i` de la tabla: dónde empieza y dónde está su ficha.
    fn row(&self, i: u32) -> Option<(u32, u32)> {
        let (at, _) = self.table.filter(|t| i < t.1)?;
        let [from, card] = self.read::<[i32; 2]>(at + 12 + i * 8)?;
        Some((at.wrapping_add_signed(from), at.wrapping_add_signed(card)))
    }

    /// Dónde acaba, según su ficha.
    fn end_of(&self, (from, card): (u32, u32), other: u32) -> u32 {
        self.read::<u32>(card + 12).filter(|len| (4..1 << 24).contains(len)).map_or(other, |len| from + len)
    }

    /// Principio y final de la función que contiene `rva`.
    pub fn function(&self, rva: u32) -> Option<Range<u32>> {
        let (_, count) = self.table?;
        let (mut lo, mut hi) = (0, count);
        while lo < hi {
            let mid = (lo + hi) / 2;
            if self.row(mid)?.0 <= rva { lo = mid + 1 } else { hi = mid }
        }
        let row = self.row(lo.checked_sub(1)?)?;
        let next = self.row(lo).map_or(self.code.end, |r| r.0);
        let end = self.end_of(row, next).min(next.max(row.0 + 4));
        (rva < end).then_some(row.0..end)
    }

    /// Las instrucciones de un trozo de código.
    pub fn code(&self, range: Range<u32>) -> &[u32] {
        let len = range.end.saturating_sub(range.start) as usize;
        self.bytes(range.start, len).filter(|_| range.start % 4 == 0).map_or(&[], |b| unsafe { std::slice::from_raw_parts(b.as_ptr().cast(), len / 4) })
    }

    /// Dónde prepara el código cada una de esas direcciones, en orden.
    pub fn uses(&self, targets: &[u32]) -> Vec<Vec<u32>> {
        let mut pages: HashMap<u32, Vec<usize>> = HashMap::new();
        for (i, t) in targets.iter().enumerate() {
            pages.entry(t & !0xFFF).or_default().push(i);
        }
        let found = self.parallel(64, |code, from| {
            let mut out = Vec::new();
            for (i, w) in code.iter().enumerate() {
                let at = from + i as u32 * 4;
                if let Some((_, to)) = arm::near(*w, at)
                    && let Some(k) = pages.get(&(to & !0xFFF)).and_then(|p| p.iter().find(|k| targets[**k] == to))
                {
                    out.push((*k, at));
                    continue;
                }
                let Some((register, page)) = arm::page(*w, at) else { continue };
                let Some(near) = pages.get(&page) else { continue };
                // La página vale hasta que ese registro pasa a ser otra cosa.
                for (n, w) in code[i + 1..].iter().enumerate().take(63) {
                    let here = at + 4 + n as u32 * 4;
                    if let Some((to, of, by)) = arm::add(*w)
                        && of == register
                    {
                        out.extend(near.iter().filter(|k| targets[**k] == page + by).map(|k| (*k, here)));
                        if to == register {
                            break;
                        }
                    } else if let Some(m) = arm::memory(*w)
                        && m.base == register
                    {
                        out.extend(near.iter().filter(|k| targets[**k] == page.wrapping_add_signed(m.by)).map(|k| (*k, here)));
                        if m.load && !m.float && m.value == register {
                            break;
                        }
                    } else if arm::is_return(*w) || arm::page(*w, here).is_some_and(|p| p.0 == register) || (register < 19 && (arm::call(*w, here).is_some() || arm::call_by(*w).is_some())) {
                        break;
                    }
                }
            }
            out
        });
        let mut out = vec![Vec::new(); targets.len()];
        for (k, at) in found {
            out[k].push(at);
        }
        for one in &mut out {
            one.sort_unstable();
            one.dedup();
        }
        out
    }

    /// Dónde se usa un texto.
    pub fn mentions(&self, text: &str) -> Vec<u32> {
        self.uses(&self.texts(text)).concat()
    }

    /// Quién llama a esa función, o salta a ella.
    pub fn callers(&self, f: u32) -> Vec<u32> {
        let mut out = self.parallel(0, |code, from| code.iter().enumerate().map(|(i, w)| (*w, from + i as u32 * 4)).filter(|(w, at)| arm::call(*w, *at) == Some(f) || arm::jump(*w, *at) == Some(f)).map(|(_, at)| at).collect());
        out.sort_unstable();
        out
    }

    /// En qué tablas del juego está guardado un puntero a cada una de esas direcciones.
    pub fn pointers(&self, targets: &[u32]) -> Vec<Vec<u32>> {
        let mut out = vec![Vec::new(); targets.len()];
        let (Some(low), Some(high)) = (targets.iter().min(), targets.iter().max()) else { return out };
        let (low, high) = ((self.base + *low as usize) as u64, (self.base + *high as usize) as u64);
        for p in self.parts.iter().filter(|p| !p.code) {
            let from = p.at.start.next_multiple_of(8);
            let Some(data) = self.bytes(from, p.at.end.saturating_sub(from) as usize & !7) else { continue };
            for (i, w) in data.chunks_exact(8).enumerate() {
                let v = u64::from_le_bytes([w[0], w[1], w[2], w[3], w[4], w[5], w[6], w[7]]);
                if (low..=high).contains(&v)
                    && let Some(k) = targets.iter().position(|t| (self.base + *t as usize) as u64 == v)
                {
                    out[k].push(from + i as u32 * 8);
                }
            }
        }
        out
    }

    /// Las veces que aparecen esas instrucciones seguidas. Cada una es su forma y qué
    /// bits tienen que coincidir.
    pub fn find(&self, pattern: &[(u32, u32)]) -> Vec<u32> {
        let mut out = self.parallel(pattern.len(), |code, from| {
            code.windows(pattern.len()).enumerate().filter(|(_, w)| w.iter().zip(pattern).all(|(w, (is, mask))| w & mask == *is)).map(|(i, _)| from + i as u32 * 4).collect()
        });
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Las direcciones que una función va dejando en sus registros: dónde, en cuál y
    /// a qué apunta.
    pub fn notes(&self, f: &Range<u32>) -> Vec<(u32, u8, u32)> {
        let mut known = [None::<u32>; 32];
        let mut out = Vec::new();
        for (i, w) in self.code(f.clone()).iter().enumerate() {
            let at = f.start + i as u32 * 4;
            if let Some((r, page)) = arm::page(*w, at) {
                known[r as usize] = Some(page);
            } else if let Some((r, to)) = arm::near(*w, at) {
                known[r as usize] = Some(to);
                out.push((at, r, to));
            } else if let Some((to, of, by)) = arm::add(*w) {
                known[to as usize] = known[of as usize].map(|v| v.wrapping_add(by));
                out.extend(known[to as usize].map(|v| (at, to, v)));
            } else if let Some((to, of)) = arm::copy(*w) {
                known[to as usize] = known[of as usize];
                out.extend(known[to as usize].map(|v| (at, to, v)));
            } else if arm::call(*w, at).is_some() || arm::call_by(*w).is_some() {
                known[..19].fill(None);
            } else if let Some(m) = arm::memory(*w)
                && m.load
                && !m.float
            {
                known[m.value as usize] = None;
            }
        }
        out
    }

    /// Reparte el código entre varios hilos. `overlap`: cuántas instrucciones más ve
    /// cada uno, para no perder lo que cae justo entre dos.
    fn parallel<T: Send>(&self, overlap: usize, scan: impl Fn(&[u32], u32) -> Vec<T> + Sync) -> Vec<T> {
        let code = self.code(self.code.clone());
        let threads = std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(1, 6);
        let step = code.len().div_ceil(threads).max(1);
        std::thread::scope(|s| {
            let jobs: Vec<_> = (0..code.len())
                .step_by(step)
                .map(|from| {
                    let (scan, part) = (&scan, &code[from..(from + step + overlap).min(code.len())]);
                    s.spawn(move || scan(part, self.code.start + from as u32 * 4))
                })
                .collect();
            jobs.into_iter().flat_map(|j| j.join().unwrap_or_default()).collect()
        })
    }
}

/// Un programa sacado de su archivo y puesto como lo deja Android al cargarlo, para
/// buscar en él sin el celular.
pub struct Settled {
    memory: Vec<u64>,
}

impl Settled {
    pub fn new(file: &[u8]) -> Option<Settled> {
        let small = |at: usize| Some(usize::from(u16::from_le_bytes(file.get(at..at + 2)?.try_into().ok()?)));
        let word = |at: usize| Some(u64::from_le_bytes(file.get(at..at + 8)?.try_into().ok()?));
        if file.get(..4)? != b"\x7FELF" {
            return None;
        }
        let (from, each, count) = (word(0x20)? as usize, small(0x36)?, small(0x38)?);
        let mut parts = Vec::new();
        let mut dynamic = 0;
        for p in (0..count).map(|i| from + i * each) {
            match word(p)? as u32 {
                1 => parts.push((word(p + 8)? as usize, word(p + 16)? as usize, word(p + 32)? as usize, word(p + 40)? as usize)),
                2 => dynamic = word(p + 16)? as usize,
                _ => {}
            }
        }
        let size = parts.iter().map(|p| p.1 + p.3).max()?;
        let mut memory = vec![0u64; size.div_ceil(8) + 1];
        let base = memory.as_mut_ptr() as usize;
        let room = unsafe { std::slice::from_raw_parts_mut(base as *mut u8, size) };
        for (file_at, at, len, _) in parts {
            room.get_mut(at..at + len)?.copy_from_slice(file.get(file_at..file_at + len)?);
        }
        unsafe { super::elf::Library { base, dynamic: base + dynamic }.settle(size) };
        Some(Settled { memory })
    }

    pub fn image(&self) -> Option<Image> {
        unsafe { Image::new(self.memory.as_ptr() as usize, &[]) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instructions_are_read() {
        // Sacadas de `llvm-objdump`: dirección, código y lo que dice.
        assert_eq!(arm::page(0xB000_0000, 0x1234), Some((0, 0x2000)));
        assert_eq!(arm::page(0xF0FF_FFE8, 0x5010), Some((8, 0x4000)));
        assert_eq!(arm::near(0x1000_0061, 0x100), Some((1, 0x10C)));
        assert_eq!((arm::add(0x9102_4021), arm::add(0x9140_0508), arm::add(0x1102_4021)), (Some((1, 1, 0x90)), Some((8, 8, 0x1000)), None));
        assert_eq!((arm::sub(0xD104_22F7), arm::sub(0x9104_22F7)), (Some((23, 23, 0x108)), None));
        assert_eq!((arm::copy(0xAA13_03E0), arm::copy(0x2A13_03E0)), (Some((0, 19)), None));
        assert_eq!((arm::call(0x9400_0002, 0x100), arm::call(0x97FF_FFFF, 0x100), arm::jump(0x1400_0003, 0x100)), (Some(0x108), Some(0xFC), Some(0x10C)));
        assert_eq!((arm::branch(0x5400_0041, 0x100), arm::branch(0xB400_0060, 0x100), arm::branch(0x3707_FFE8, 0x100)), (Some(0x108), Some(0x10C), Some(0xFC)));
        assert_eq!((arm::call_by(0xD63F_0100), arm::jump_by(0xD61F_0040), arm::is_return(0xD65F_03C0)), (Some(8), Some(2), true));
        let m = |load, size, float, value, base, by| Some(arm::Memory { load, size, float, value, base, by });
        assert_eq!(arm::memory(0xF940_0C08), m(true, 8, false, 8, 0, 24));
        assert_eq!(arm::memory(0xF900_0BE8), m(false, 8, false, 8, 31, 16));
        assert_eq!(arm::memory(0xBD40_1000), m(true, 4, true, 0, 0, 16));
        assert_eq!(arm::memory(0x3DC0_0420), m(true, 16, true, 0, 1, 16));
        assert_eq!(arm::memory(0x3D80_0420), m(false, 16, true, 0, 1, 16));
        assert_eq!(arm::memory(0xF85F_8020), m(true, 8, false, 0, 1, -8));
        assert_eq!(arm::memory(0x3940_0509), m(true, 1, false, 9, 8, 1));
        assert_eq!((arm::number(0x5280_0060), arm::number(0x52A0_0020), arm::number(0x1280_0000)), (Some((0, 3)), Some((0, 0x1_0000)), Some((0, u32::MAX))));
        assert_eq!(arm::compare(0x7100_0D1F), Some((8, 3)));
    }

    /// Un programa pequeño hecho a mano: un texto, dos funciones y su tabla.
    fn small() -> Vec<u8> {
        let mut f = vec![0u8; 0x3000];
        let mut put = |at: usize, b: &[u8]| f[at..at + b.len()].copy_from_slice(b);
        put(0, b"\x7FELF");
        put(0x20, &64u64.to_le_bytes());
        put(0x36, &56u16.to_le_bytes());
        put(0x38, &3u16.to_le_bytes());
        let head = |kind: u32, how: u32, at: u64, len: u64| -> Vec<u8> { [u64::from(kind) | u64::from(how) << 32, at, at, at, len, len, 8].into_iter().flat_map(u64::to_le_bytes).collect() };
        put(64, &head(1, 5, 0, 0x3000));
        put(64 + 56, &head(0x6474_E550, 4, 0x500, 28));
        put(64 + 112, &head(2, 6, 0x700, 0x30));
        put(0x400, b"xhola\0hola\0");
        // La tabla: dos funciones, y sus fichas en 0x600 y 0x640.
        put(0x500, &[1, 0x1B, 3, 0x3B]);
        put(0x508, &2u32.to_le_bytes());
        for (i, (at, card, len)) in [(0x1000u32, 0x600usize, 0x20u32), (0x1040, 0x640, 0x10)].into_iter().enumerate() {
            put(0x50C + i * 8, &(at - 0x500).to_le_bytes());
            put(0x510 + i * 8, &(card as u32 - 0x500).to_le_bytes());
            put(card + 12, &len.to_le_bytes());
        }
        // adrp x0,0 ; add x0,x0,#0x406 ; bl 0x1040 ; ret
        let code = [0xF0FF_FFE0u32, 0x9110_1800, 0x9400_000E, 0xD65F_03C0];
        put(0x1000, &code.into_iter().flat_map(u32::to_le_bytes).collect::<Vec<_>>());
        put(0x1040, &0xD65F_03C0u32.to_le_bytes());
        // Un puntero que Android arregla al cargarlo: en 0x2000, a la segunda función.
        put(0x700, &[7u64, 0x780, 8, 24, 0, 0].into_iter().flat_map(u64::to_le_bytes).collect::<Vec<_>>());
        put(0x780, &[0x2000u64, 1027, 0x1040].into_iter().flat_map(u64::to_le_bytes).collect::<Vec<_>>());
        f
    }

    #[test]
    fn a_small_program_is_understood() {
        let mut file = small();
        // adrp hacia la página 0 desde 0x1000: una página atrás.
        file[0x1000..0x1004].copy_from_slice(&0xF0FF_FFE0u32.to_le_bytes());
        let copy = Settled::new(&file).unwrap();
        let i = copy.image().unwrap();
        assert_eq!((i.function(0x1000), i.function(0x101C), i.function(0x1020), i.function(0x1044), i.function(0x10)), (Some(0x1000..0x1020), Some(0x1000..0x1020), None, Some(0x1040..0x1050), None));
        // «xhola» acaba igual, pero no es ese texto.
        assert_eq!((i.texts("hola"), i.texts("xhola"), i.texts("ola")), (vec![0x406], vec![0x400], vec![]));
        assert_eq!((i.mentions("hola"), i.callers(0x1040)), (vec![0x1004], vec![0x1008]));
        assert_eq!(i.notes(&(0x1000..0x1020)), [(0x1004, 0, 0x406)]);
        assert_eq!((i.pointer(0x2000), i.pointer(0x2008)), (Some(0x1040), None));
        assert_eq!(i.find(&[(0x9400_0000, 0xFC00_0000), (0xD65F_03C0, u32::MAX)]), [0x1008]);
        assert!(i.in_code(0x1040) && !i.in_code(0x406) && !i.in_code(0x1041));
        assert!(Settled::new(&file[..100]).is_none() && Settled::new(b"MZ").is_none());
    }
}
