//! Medidor de instrucciones x86-64. Sabe lo justo para copiar el principio de
//! una función a otro sitio y que siga haciendo lo mismo.

/// Una instrucción medida.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Insn {
    pub len: usize,
    /// Dónde empieza el desplazamiento relativo a RIP (siempre 4 bytes).
    pub rip: Option<usize>,
    /// Salto o llamada relativa: posición del número y su tamaño (1 o 4).
    pub rel: Option<(usize, usize)>,
    /// 0 = código de un byte, 1 = `0F`, 2 = `0F 38`, 3 = `0F 3A`.
    pub map: u8,
    pub opcode: u8,
    pub modrm: Option<u8>,
    /// Dónde empieza el código, pasados los prefijos.
    pub start: usize,
}

impl Insn {
    pub fn is_call_rel(&self) -> bool {
        self.map == 0 && self.opcode == 0xE8
    }
    /// Después de esta instrucción la función no sigue en línea recta.
    pub fn ends_flow(&self) -> bool {
        self.map == 0 && (matches!(self.opcode, 0xC3 | 0xC2 | 0xE9 | 0xEB | 0xCC) || (self.opcode == 0xFF && self.modrm.is_some_and(|m| (m >> 3) & 7 == 4)))
    }
}

/// Mide la instrucción que empieza en `code`. `None` si no la conoce.
pub fn decode(code: &[u8]) -> Option<Insn> {
    let at = |i: usize| code.get(i).copied();
    let (mut i, mut wide, mut small, mut addr32) = (0usize, false, false, false);
    loop {
        match at(i)? {
            0x66 => small = true,
            0x67 => addr32 = true,
            0xF0 | 0xF2 | 0xF3 | 0x2E | 0x36 | 0x3E | 0x26 | 0x64 | 0x65 => {}
            _ => break,
        }
        i += 1;
        if i > 14 {
            return None;
        }
    }
    if at(i)? & 0xF0 == 0x40 {
        wide = at(i)? & 8 != 0;
        i += 1;
    }
    let mut out = Insn { start: i, ..Default::default() };
    let word = if small { 2 } else { 4 };
    let mut op = at(i)?;
    i += 1;
    let (has_modrm, mut imm): (bool, usize);
    match op {
        0xC4 | 0xC5 => {
            // VEX: el mapa va dentro del propio prefijo.
            let map = if op == 0xC5 { 1 } else { at(i)? & 0x1F };
            i += if op == 0xC5 { 1 } else { 2 };
            op = at(i)?;
            i += 1;
            out.map = map;
            match map {
                1 => {
                    has_modrm = op != 0x77;
                    imm = usize::from(matches!(op, 0x70..=0x73 | 0xC2 | 0xC4..=0xC6));
                }
                2 => (has_modrm, imm) = (true, 0),
                3 => (has_modrm, imm) = (true, 1),
                _ => return None,
            }
        }
        0x0F => {
            op = at(i)?;
            i += 1;
            match op {
                0x38 | 0x3A => {
                    out.map = if op == 0x38 { 2 } else { 3 };
                    imm = usize::from(op == 0x3A);
                    op = at(i)?;
                    i += 1;
                    has_modrm = true;
                }
                0x80..=0x8F => {
                    out.map = 1;
                    out.rel = Some((i, 4));
                    (has_modrm, imm) = (false, 4);
                }
                0x05..=0x09 | 0x0B | 0x30..=0x37 | 0x77 | 0xA0..=0xA2 | 0xA8..=0xAA | 0xC8..=0xCF => {
                    out.map = 1;
                    (has_modrm, imm) = (false, 0);
                }
                _ => {
                    out.map = 1;
                    has_modrm = true;
                    imm = usize::from(matches!(op, 0x70..=0x73 | 0xA4 | 0xAC | 0xBA | 0xC2 | 0xC4..=0xC6));
                }
            }
        }
        0x00..=0x3F => match op & 7 {
            0..=3 => (has_modrm, imm) = (true, 0),
            4 => (has_modrm, imm) = (false, 1),
            5 => (has_modrm, imm) = (false, word),
            _ => return None,
        },
        0x50..=0x5F | 0x6C..=0x6F | 0x90..=0x99 | 0x9B..=0x9F | 0xA4..=0xA7 | 0xAA..=0xAF | 0xC3 | 0xC9 | 0xCB | 0xCC | 0xCF | 0xD7 | 0xEC..=0xEF | 0xF1 | 0xF4 | 0xF5 | 0xF8..=0xFD => {
            (has_modrm, imm) = (false, 0)
        }
        0x63 | 0x84..=0x8F | 0xD0..=0xD3 | 0xD8..=0xDF | 0xFE | 0xFF => (has_modrm, imm) = (true, 0),
        0x68 | 0xA9 => (has_modrm, imm) = (false, word),
        0x69 | 0x81 | 0xC7 => (has_modrm, imm) = (true, word),
        0x6A | 0xA8 | 0xB0..=0xB7 | 0xCD | 0xE4..=0xE7 => (has_modrm, imm) = (false, 1),
        0x6B | 0x80 | 0x83 | 0xC0 | 0xC1 | 0xC6 => (has_modrm, imm) = (true, 1),
        0x70..=0x7F | 0xE0..=0xE3 | 0xEB => {
            out.rel = Some((i, 1));
            (has_modrm, imm) = (false, 1);
        }
        0xA0..=0xA3 => (has_modrm, imm) = (false, if addr32 { 4 } else { 8 }),
        0xB8..=0xBF => (has_modrm, imm) = (false, if wide { 8 } else { word }),
        0xC2 | 0xCA => (has_modrm, imm) = (false, 2),
        0xC8 => (has_modrm, imm) = (false, 3),
        0xE8 | 0xE9 => {
            out.rel = Some((i, 4));
            (has_modrm, imm) = (false, 4);
        }
        0xF6 | 0xF7 => {
            // Solo TEST (reg 0 y 1) lleva número detrás.
            let test = (at(i)? >> 3) & 7 < 2;
            has_modrm = true;
            imm = if !test { 0 } else if op == 0xF6 { 1 } else { word };
        }
        _ => return None,
    }
    out.opcode = op;
    if has_modrm {
        let modrm = at(i)?;
        out.modrm = Some(modrm);
        i += 1;
        let (mode, rm) = (modrm >> 6, modrm & 7);
        if mode != 3 {
            let mut base = rm;
            if rm == 4 {
                base = at(i)? & 7;
                i += 1;
            }
            match mode {
                0 if rm == 5 => {
                    out.rip = Some(i);
                    i += 4;
                }
                0 if rm == 4 && base == 5 => i += 4,
                1 => i += 1,
                2 => i += 4,
                _ => {}
            }
        }
    }
    if out.map == 0 && matches!(op, 0xC7) && small {
        imm = 2;
    }
    out.len = i + imm;
    (out.len <= 15 && out.len <= code.len()).then_some(out)
}

/// Copia al menos `min` bytes de instrucciones enteras de `from` a `to`,
/// rehaciendo lo que dependa de la posición. Devuelve el código nuevo y cuántos
/// bytes del original ocupa.
pub fn relocate(code: &[u8], from: u64, to: u64, min: usize) -> Option<(Vec<u8>, usize)> {
    let mut out = Vec::with_capacity(48);
    let mut read = 0;
    let mut targets = Vec::new();
    while read < min {
        let ins = decode(&code[read..])?;
        let bytes = &code[read..read + ins.len];
        let next = from + (read + ins.len) as u64;
        if let Some((pos, size)) = ins.rel {
            let rel = if size == 1 { i64::from(bytes[pos] as i8) } else { i64::from(i32::from_le_bytes(bytes[pos..pos + 4].try_into().ok()?)) };
            let target = next.wrapping_add_signed(rel);
            targets.push(target);
            match (ins.map, ins.opcode) {
                (0, 0xE8 | 0xE9) => out.push(ins.opcode),
                (0, 0xEB) => out.push(0xE9),
                (0, cc @ 0x70..=0x7F) => out.extend([0x0F, cc + 0x10]),
                (1, cc) => out.extend([0x0F, cc]),
                _ => return None,
            }
            let here = to + out.len() as u64 + 4;
            out.extend(i32::try_from(target.wrapping_sub(here) as i64).ok()?.to_le_bytes());
        } else if let Some(pos) = ins.rip {
            let disp = i64::from(i32::from_le_bytes(bytes[pos..pos + 4].try_into().ok()?));
            let target = next.wrapping_add_signed(disp);
            let here = to + (out.len() + ins.len) as u64;
            let fixed = i32::try_from(target.wrapping_sub(here) as i64).ok()?;
            let start = out.len();
            out.extend(bytes);
            out[start + pos..start + pos + 4].copy_from_slice(&fixed.to_le_bytes());
        } else {
            out.extend(bytes);
        }
        read += ins.len;
        if ins.ends_flow() && read < min {
            // La función acaba antes: vale si lo que sigue es relleno.
            if code[read..min].iter().any(|b| !matches!(b, 0xCC | 0x90)) {
                return None;
            }
            read = min;
        }
    }
    // Un salto hacia el trozo que se va a pisar caería en medio del parche.
    if targets.iter().any(|t| *t > from && *t < from + read as u64) {
        return None;
    }
    Some((out, read))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn len(bytes: &[u8]) -> usize {
        let mut padded = bytes.to_vec();
        padded.extend([0xCC; 16]);
        decode(&padded).map_or(0, |i| i.len)
    }

    #[test]
    fn mide_instrucciones_reales() {
        let samples: &[&[u8]] = &[
            &[0x41, 0x57],                                                 // push r15
            &[0x48, 0x83, 0xEC, 0x28],                                     // sub rsp,28
            &[0x48, 0x81, 0xEC, 0x78, 0x01, 0, 0],                         // sub rsp,178
            &[0x48, 0x8D, 0x05, 1, 2, 3, 4],                               // lea rax,[rip+x]
            &[0x80, 0xBB, 0x8A, 0x01, 0, 0, 0x01],                         // cmp byte [rbx+18a],1
            &[0x49, 0xBC, 0x39, 0x8E, 0xE3, 0x38, 0x8E, 0xE3, 0x38, 0x8E], // movabs r12
            &[0xF3, 0x0F, 0x10, 0x05, 1, 2, 3, 4],                         // movss xmm0,[rip]
            &[0x48, 0xC7, 0x44, 0x24, 0x20, 1, 0, 0, 0],                   // mov qword [rsp+20],1
            &[0x66, 0xC7, 0x44, 0x24, 0x20, 1, 0],                         // mov word [rsp+20],1
            &[0x48, 0xFF, 0x25, 1, 2, 3, 4],                               // jmp [rip+x]
            &[0xF6, 0x41, 0x08, 0x01],                                     // test byte [rcx+8],1
            &[0xF7, 0xD8],                                                 // neg eax
            &[0xC5, 0xF8, 0x28, 0xC1],                                     // vmovaps xmm0,xmm1
            &[0xC4, 0xE3, 0x79, 0x0F, 0xC1, 0x04],                         // vpalignr
            &[0x0F, 0x1F, 0x84, 0, 0, 0, 0, 0],                            // nop
            &[0x4A, 0x8D, 0x14, 0xC5, 0, 0, 0, 0],                         // lea rdx,[r8*8]
            &[0x65, 0x48, 0x8B, 0x14, 0x25, 0x58, 0, 0, 0],                // mov rdx,gs:58
        ];
        for s in samples {
            assert_eq!(len(s), s.len(), "{s:02X?}");
        }
    }

    #[test]
    fn recoloca_saltos_y_direcciones() {
        // je +2 ; lea rax,[rip+0x100] ; ret
        let code = [0x74, 0x20, 0x48, 0x8D, 0x05, 0, 1, 0, 0, 0xC3, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC];
        let (from, to) = (0x1000u64, 0x9000u64);
        let (out, read) = relocate(&code, from, to, 5).unwrap();
        assert_eq!(read, 9);
        assert_eq!(&out[..2], &[0x0F, 0x84]);
        let je = i32::from_le_bytes(out[2..6].try_into().unwrap());
        assert_eq!((to + 6).wrapping_add_signed(je.into()), from + 2 + 0x20);
        let lea = i32::from_le_bytes(out[9..13].try_into().unwrap());
        assert_eq!((to + 13).wrapping_add_signed(lea.into()), from + 9 + 0x100);
    }

    #[test]
    fn no_pisa_bucles_ni_funciones_cortas() {
        // jmp que vuelve al segundo byte de lo que se pisaría.
        assert!(relocate(&[0x90, 0x90, 0xEB, 0xFD, 0x90, 0x90, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC], 0, 0x100, 5).is_none());
        // ret seguido de otra función.
        assert!(relocate(&[0x31, 0xC0, 0xC3, 0x55, 0x53, 0x90, 0x90, 0x90], 0, 0x100, 5).is_none());
        // ret seguido de relleno: sí se puede.
        assert!(relocate(&[0x31, 0xC0, 0xC3, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC], 0, 0x100, 5).is_some());
    }
}
