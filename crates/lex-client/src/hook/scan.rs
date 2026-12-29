//! Encuentra funciones del juego por su forma: textos que usan, llamadas que
//! hacen e instrucciones que contienen. Así una actualización que solo mueve
//! el código no rompe el cliente.

use std::ops::Range;

use memchr::memmem;

use super::x86;

/// Un ejecutable, cargado en memoria o leído del disco. Todas las direcciones
/// son relativas a su base (RVA).
pub struct Image<'a> {
    sections: Vec<(String, u32, &'a [u8])>,
    /// Cambia con cada versión del ejecutable.
    pub stamp: u64,
    pub base: usize,
    /// Tamaño que ocupa en memoria.
    pub size: usize,
}

fn u16_at(b: &[u8], at: usize) -> usize {
    b.get(at..at + 2).map_or(0, |v| u16::from_le_bytes([v[0], v[1]]) as usize)
}
fn u32_at(b: &[u8], at: usize) -> u32 {
    b.get(at..at + 4).map_or(0, |v| u32::from_le_bytes(v.try_into().unwrap()))
}

impl<'a> Image<'a> {
    fn parse(head: &'a [u8], base: usize, pick: impl Fn(u32, u32, u32, u32) -> Option<&'a [u8]>) -> Option<Self> {
        let pe = u32_at(head, 0x3C) as usize;
        if head.get(pe..pe + 4)? != b"PE\0\0" {
            return None;
        }
        let count = u16_at(head, pe + 6);
        let table = pe + 24 + u16_at(head, pe + 20);
        let stamp = (u64::from(u32_at(head, pe + 8)) << 32) | u64::from(u32_at(head, pe + 24 + 56));
        let mut sections = Vec::new();
        for i in 0..count {
            let s = table + i * 40;
            let name = String::from_utf8_lossy(head.get(s..s + 8)?).trim_end_matches('\0').to_string();
            let (vsize, va, rsize, raw) = (u32_at(head, s + 8), u32_at(head, s + 12), u32_at(head, s + 16), u32_at(head, s + 20));
            if let Some(data) = pick(va, vsize, raw, rsize) {
                sections.push((name, va, data));
            }
        }
        Some(Self { sections, stamp, base, size: stamp as u32 as usize })
    }

    /// # Safety
    /// `base` tiene que ser un módulo cargado que siga cargado mientras viva `Image`.
    pub unsafe fn loaded(base: usize) -> Option<Image<'static>> {
        let head = unsafe { std::slice::from_raw_parts(base as *const u8, 0x1000) };
        Image::parse(head, base, |va, vsize, _, _| Some(unsafe { std::slice::from_raw_parts((base + va as usize) as *const u8, vsize as usize) }))
    }

    pub fn from_file(bytes: &'a [u8]) -> Option<Self> {
        Self::parse(bytes, 0x1_4000_0000, |_, vsize, raw, rsize| bytes.get(raw as usize..raw as usize + vsize.min(rsize) as usize))
    }

    pub fn section(&self, name: &str) -> Option<(u32, &'a [u8])> {
        self.sections.iter().find(|s| s.0 == name).map(|s| (s.1, s.2))
    }

    pub fn bytes(&self, rva: u32, len: usize) -> Option<&'a [u8]> {
        let (_, va, data) = self.sections.iter().find(|(_, va, d)| rva >= *va && ((rva - va) as usize) < d.len())?;
        let at = (rva - va) as usize;
        data.get(at..at + len)
    }

    /// Bytes desde `rva` hasta donde haya, como mucho `len`.
    pub fn up_to(&self, rva: u32, len: usize) -> &'a [u8] {
        let Some((_, va, data)) = self.sections.iter().find(|(_, va, d)| rva >= *va && ((rva - va) as usize) < d.len()) else { return &[] };
        let at = (rva - va) as usize;
        &data[at..data.len().min(at + len)]
    }

    pub fn in_text(&self, rva: u32) -> bool {
        self.section(".text").is_some_and(|(va, d)| rva >= va && ((rva - va) as usize) < d.len())
    }

    /// Puntero guardado en `rva`, ya como RVA.
    pub fn pointer(&self, rva: u32) -> Option<u32> {
        let v = u64::from_le_bytes(self.bytes(rva, 8)?.try_into().ok()?);
        u32::try_from(v.checked_sub(self.base as u64)?).ok()
    }

    /// Texto completo (terminado en cero y no como cola de otro más largo).
    pub fn text(&self, s: &str) -> Option<u32> {
        let (va, data) = self.section(".rdata")?;
        let mut needle = s.as_bytes().to_vec();
        needle.push(0);
        memmem::find_iter(data, &needle).find(|i| *i == 0 || !(0x20..0x7F).contains(&data[i - 1])).map(|i| va + i as u32)
    }

    /// Instrucciones `lea reg,[rip+x]` que apuntan a `target`.
    pub fn leas(&self, target: u32) -> Vec<u32> {
        let Some((va, code)) = self.section(".text") else { return Vec::new() };
        parallel(code, 7, |range| {
            let mut out = Vec::new();
            for i in memchr::memchr_iter(0x8D, &code[range.start..range.end]).map(|i| i + range.start) {
                if i > 0 && i + 6 <= code.len() && matches!(code[i - 1], 0x48 | 0x4C) && code[i + 1] & 0xC7 == 5 {
                    let end = va + i as u32 + 6;
                    if end.wrapping_add(u32_at(code, i + 2)) == target {
                        out.push(va + i as u32 - 1);
                    }
                }
            }
            out
        })
    }

    /// Todas las veces que aparece `pattern` en el código.
    pub fn find_code(&self, pattern: &[u8]) -> Vec<u32> {
        let Some((va, code)) = self.section(".text") else { return Vec::new() };
        let finder = memmem::Finder::new(pattern);
        parallel(code, pattern.len(), |range| {
            let from = va + range.start as u32;
            finder.find_iter(&code[range]).map(|i| from + i as u32).collect()
        })
    }

    /// Principio y final de la función que contiene `rva`, según las tablas de
    /// excepciones del propio ejecutable.
    pub fn function(&self, rva: u32) -> Option<Range<u32>> {
        let (_, data) = self.section(".pdata")?;
        let count = data.len() / 12;
        let (mut lo, mut hi) = (0, count);
        while lo < hi {
            let mid = (lo + hi) / 2;
            let begin = u32_at(data, mid * 12);
            // El relleno del final son ceros: cuenta como "más allá".
            if begin != 0 && begin <= rva { lo = mid + 1 } else { hi = mid }
        }
        let at = lo.checked_sub(1)? * 12;
        let (begin, end) = (u32_at(data, at), u32_at(data, at + 4));
        (rva < end).then_some(begin..end)
    }

    /// Instrucciones de la función, con su RVA.
    pub fn instructions(&self, f: &Range<u32>) -> Vec<(u32, x86::Insn, &'a [u8])> {
        let code = self.up_to(f.start, (f.end - f.start) as usize + 16);
        let mut out = Vec::new();
        let (mut i, len) = (0, (f.end - f.start) as usize);
        while i < len {
            let Some(ins) = x86::decode(&code[i..]) else { break };
            out.push((f.start + i as u32, ins, &code[i..i + ins.len]));
            i += ins.len;
        }
        out
    }
}

/// Destino de una llamada o salto relativo.
pub fn target(rva: u32, ins: &x86::Insn, bytes: &[u8]) -> Option<u32> {
    let (pos, size) = ins.rel?;
    let rel = if size == 1 { i32::from(bytes[pos] as i8) } else { i32::from_le_bytes(bytes[pos..pos + 4].try_into().ok()?) };
    Some((rva + ins.len as u32).wrapping_add_signed(rel))
}

/// Dirección a la que apunta un operando relativo a RIP.
pub fn rip_target(rva: u32, ins: &x86::Insn, bytes: &[u8]) -> Option<u32> {
    let pos = ins.rip?;
    let disp = i32::from_le_bytes(bytes[pos..pos + 4].try_into().ok()?);
    Some((rva + ins.len as u32).wrapping_add_signed(disp))
}

/// Reparte el código entre varios hilos. `overlap` evita perder lo que cae
/// justo entre dos trozos.
fn parallel(code: &[u8], overlap: usize, scan: impl Fn(Range<usize>) -> Vec<u32> + Sync) -> Vec<u32> {
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(1, 6);
    let step = code.len().div_ceil(threads).max(1);
    let mut out: Vec<u32> = std::thread::scope(|s| {
        let jobs: Vec<_> = (0..code.len())
            .step_by(step)
            .map(|from| {
                let range = from..(from + step + overlap).min(code.len());
                let scan = &scan;
                s.spawn(move || scan(range))
            })
            .collect();
        jobs.into_iter().flat_map(|j| j.join().unwrap_or_default()).collect()
    });
    out.sort_unstable();
    out.dedup();
    out
}
