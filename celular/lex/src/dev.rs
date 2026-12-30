//! Ayudas para probar LeX en un celular de verdad. Solo con la opción `dev`.

use std::collections::BTreeMap;
use std::sync::Mutex;

/// Lo último que ha dicho el paquete de cada jugador.
pub static RAW: Mutex<BTreeMap<usize, Vec<f32>>> = Mutex::new(BTreeMap::new());

/// `ligero.txt` dice qué paquete lee el juego en todas partes: «entero» o «ligero».
pub fn whole_pack() -> Option<bool> {
    Some(std::fs::read_to_string(crate::dir().join("ligero.txt")).ok()?.trim() == "entero")
}
/// Un paquete ligero hecho a mano, en vez del que toque.
pub fn other_pack() -> Option<std::path::PathBuf> {
    Some(crate::dir().join("prueba-ligero")).filter(|p| p.is_dir())
}

pub fn trace(_: &[f32]) {}
pub fn doll(_: usize) {}

/// Lee la memoria del juego según lo que pida `sonda.txt` y lo deja en `sonda-hecho.txt`: así
/// se averigua dónde guarda algo sin volver a abrirlo cada vez.
#[cfg(target_os = "android")]
pub fn probe() {
    std::thread::spawn(|| {
        let (asked, done) = (crate::dir().join("sonda.txt"), crate::dir().join("sonda-hecho.txt"));
        while crate::active() {
            std::thread::sleep(std::time::Duration::from_millis(200));
            let Ok(text) = std::fs::read_to_string(&asked) else { continue };
            _ = std::fs::remove_file(&asked);
            let mut out = String::new();
            for line in text.lines().filter(|l| !l.trim().is_empty()) {
                let begin = crate::now();
                out += &format!("> {line}\n");
                out += &crate::log::guard("sonda", || real::one(line)).unwrap_or_else(|| "falló\n".into());
                out += &format!("({:.2} s)\n", crate::now() - begin);
            }
            _ = std::fs::write(&done, out);
        }
    });
}

#[cfg(target_os = "android")]
mod real {
    use std::fmt::Write;

    use crate::game::memory::{self, Region, pointer, read, reach, text_of};
    use crate::game::world;

    const TOP: u64 = 0x00FF_FFFF_FFFF_FFFF;

    fn name_of(all: &[Region], at: usize) -> String {
        all.iter().find(|r| r.at.contains(&at)).map_or("-".into(), |r| format!("{}{}", if r.name.is_empty() { "anon" } else { r.name.rsplit('/').next().unwrap_or(&r.name) }, if r.writable { "" } else { " (r)" }))
    }

    fn dump(all: &[Region], at: usize, words: usize) -> String {
        let mut out = String::new();
        for i in 0..words {
            let here = at + i * 8;
            let Some(w) = read::<u64>(here) else {
                _ = writeln!(out, "+{:x} no se puede leer", i * 8);
                break;
            };
            let to = pointer(w).filter(|p| w != 0 && all.iter().any(|r| r.readable && r.at.contains(p)));
            let said = read::<[u64; 3]>(here).and_then(|r| text_of(r, 80)).filter(|t| t.len() > 1 && t.chars().all(|c| !c.is_control()));
            let two = [w as u32, (w >> 32) as u32].map(f32::from_bits);
            let number = two.iter().filter(|f| f.is_normal() && (1e-4..1e6).contains(&f.abs())).map(|f| f.to_string()).collect::<Vec<_>>().join(" ");
            _ = writeln!(out, "+{:03x} {w:016x} {}{}{}", i * 8, to.map_or(String::new(), |p| format!("→ {} ", name_of(all, p))), if to.is_none() { number } else { String::new() }, said.map_or(String::new(), |t| format!(" «{t}»")));
        }
        out
    }

    pub fn one(line: &str) -> String {
        let mut parts = line.split_whitespace();
        let what = parts.next().unwrap_or_default();
        let rest: Vec<&str> = parts.collect();
        let hex = |i: usize| rest.get(i).and_then(|t| u64::from_str_radix(t.trim_start_matches("0x"), 16).ok());
        let all = memory::regions();
        let me = world::with(|w| w.me.as_ref().map(|m| m.actor)).unwrap_or(0);
        let mut out = String::new();
        match what {
            "yo" => _ = writeln!(out, "jugador {me:x}, alcance {:x}, en {}", reach(me, 0x4000), name_of(&all, me)),
            // Lo que se sabe de cada jugador que está en tu mundo.
            "gente" => {
                use crate::game::parts::{self, Who};
                _ = writeln!(out, "tú: {:?}, miras {:?}", Who::of(me).and_then(parts::look), Who::of(me).and_then(parts::turn));
                for (actor, who) in Who::of(me).and_then(parts::players).unwrap_or_default() {
                    _ = writeln!(out, "{actor:x}{} {:?}", if actor == me { " (tú)" } else { "" }, parts::look(who));
                }
            }
            // En qué se le va el tiempo al juego: segundos.
            "mide" => {
                super::sampler::start(std::time::Duration::from_micros(600), rest.first().and_then(|t| t.parse().ok()).unwrap_or(4));
                out += "midiendo\n";
            }
            // Lo que hay reservado, por nombres.
            "zonas" => {
                let mut by: std::collections::BTreeMap<String, (usize, usize)> = std::collections::BTreeMap::new();
                for r in all.iter().filter(|r| r.writable) {
                    let e = by.entry(r.name.clone()).or_default();
                    (e.0, e.1) = (e.0 + 1, e.1 + r.at.len());
                }
                let mut list: Vec<_> = by.into_iter().collect();
                list.sort_by_key(|e| std::cmp::Reverse(e.1.1));
                for (name, (n, size)) in list.into_iter().take(40) {
                    _ = writeln!(out, "{:8.1} MB en {n:4} «{name}»", size as f64 / 1048576.0);
                }
            }
            "lee" => {
                let at = if rest.first() == Some(&"yo") { me as u64 } else { hex(0).unwrap_or(0) };
                out += &dump(&all, (at & TOP) as usize + hex(2).unwrap_or(0) as usize, hex(1).unwrap_or(16) as usize);
            }
            // Desde tu jugador, puntero a puntero.
            "camino" => {
                let mut at = me;
                for i in 0..rest.len() {
                    let step = hex(i).unwrap_or(0) as usize;
                    if i + 1 == rest.len() {
                        at += step;
                    } else {
                        at = read::<u64>(at + step).and_then(pointer).unwrap_or(0);
                    }
                    _ = writeln!(out, "+{step:x} → {at:x} {}", name_of(&all, at));
                }
                out += &dump(&all, at, 24);
            }
            // Los paquetes de la carpeta privada, en un archivo que se pueda sacar.
            "saca" => {
                let mut all = serde_json::Map::new();
                for pack in ["paquete", "ligero-a", "ligero-b"] {
                    let mut open = vec![crate::own().join(pack)];
                    while let Some(dir) = open.pop() {
                        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                            let p = e.path();
                            if p.is_dir() {
                                open.push(p);
                            } else if p.extension().is_some_and(|e| e == "json")
                                && let (Ok(rest), Ok(text)) = (p.strip_prefix(crate::own()), std::fs::read_to_string(&p))
                            {
                                all.insert(rest.display().to_string(), text.into());
                            }
                        }
                    }
                }
                _ = writeln!(out, "{} archivos: {:?}", all.len(), std::fs::write(crate::dir().join("paquetes.json"), serde_json::Value::Object(all).to_string()));
            }
            // Dónde está guardado un número.
            "busca" => {
                let wanted = hex(0).unwrap_or(0) & TOP;
                let mut found = Vec::new();
                memory::each_chunk_of(|r| r.writable && !r.name.starts_with("/dev"), |base, q| {
                    found.extend(q.iter().enumerate().filter(|(_, w)| **w & TOP == wanted).map(|(i, _)| base + i * 8));
                    found.len() < 60
                });
                for at in found {
                    _ = writeln!(out, "{at:x} {}", name_of(&all, at));
                }
            }
            // Dónde está escrito un texto, a cualquier altura.
            "texto" => {
                let wanted = line.split_once(' ').map_or("", |x| x.1).trim().as_bytes().to_vec();
                let mut found = Vec::new();
                memory::each_chunk_of(|r| r.writable && !r.name.starts_with("/dev"), |base, q| {
                    let bytes = unsafe { std::slice::from_raw_parts(q.as_ptr().cast::<u8>(), q.len() * 8) };
                    let mut from = 0;
                    while let Some(i) = bytes[from..].windows(wanted.len()).position(|w| w == wanted) {
                        found.push(base + from + i);
                        from += i + 1;
                    }
                    found.len() < 60
                });
                for at in found {
                    _ = writeln!(out, "{at:x} {} antes {:02x?}", name_of(&all, at), read::<[u8; 8]>(at - 8).unwrap_or_default());
                }
            }
            // Lo que tiene la forma de alguien de la lista: dos identificadores iguales.
            "nodos" => {
                let mut found = Vec::new();
                memory::each_chunk_of(|r| r.writable && !r.name.starts_with("/dev"), |base, q| {
                    for (i, w) in q.windows(12).enumerate() {
                        if w[2] == w[5] && w[3] == w[6] && w[2] != 0 && w[3] != 0 && w[2] != w[3] && w[2] >> 48 != 0 && w[3] >> 48 != 0 && text_of([w[7], w[8], w[9]], 96).is_some_and(|t| t.len() > 2) {
                            found.push(base + i * 8);
                        }
                    }
                    found.len() < 40
                });
                _ = writeln!(out, "{} nodos", found.len());
                for at in found.into_iter().take(12) {
                    _ = writeln!(out, "{at:x} {}", name_of(&all, at));
                    out += &dump(&all, at, 34);
                }
            }
            _ => out += "no se entiende\n",
        }
        out
    }
}

/// Mira muchas veces por segundo por dónde va cada hilo del juego, para saber en qué se le
/// va el tiempo. Lo deja en `muestras.txt`: milisegundos, hilo y direcciones, de dentro afuera.
#[cfg(target_os = "android")]
pub mod sampler {
    use std::ffi::{c_int, c_void};
    use std::fmt::Write;
    use std::sync::OnceLock;
    use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
    use std::time::{Duration, Instant};

    const DEEP: usize = 48;
    const MOST: usize = 40_000;

    #[derive(Clone, Copy)]
    struct Sample {
        at: u32,
        thread: i32,
        stack: [u64; DEEP],
    }

    struct Room(*mut Sample);
    unsafe impl Send for Room {}
    unsafe impl Sync for Room {}
    static ROOM: OnceLock<Room> = OnceLock::new();
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    static NOW: AtomicU32 = AtomicU32::new(0);

    unsafe extern "C" fn tick(_: c_int, _: *mut libc::siginfo_t, context: *mut c_void) {
        let Some(room) = ROOM.get() else { return };
        let i = NEXT.fetch_add(1, Ordering::Relaxed);
        if i >= MOST {
            return;
        }
        unsafe {
            let saved = *libc::__errno();
            let m = &(*context.cast::<libc::ucontext_t>()).uc_mcontext;
            let mut s = Sample { at: NOW.load(Ordering::Relaxed), thread: libc::gettid(), stack: [0; DEEP] };
            (s.stack[0], s.stack[1]) = (m.pc, m.regs[30]);
            let (mut frame, me) = (m.regs[29], libc::getpid());
            for slot in &mut s.stack[2..] {
                let mut pair = [0u64; 2];
                let to = libc::iovec { iov_base: pair.as_mut_ptr().cast(), iov_len: 16 };
                let from = libc::iovec { iov_base: frame as *mut c_void, iov_len: 16 };
                if frame < m.sp || frame > m.sp + (4 << 20) || !frame.is_multiple_of(8) || libc::process_vm_readv(me, &to, 1, &from, 1, 0) != 16 {
                    break;
                }
                *slot = pair[1];
                if pair[0] <= frame {
                    break;
                }
                frame = pair[0];
            }
            room.0.add(i).write(s);
            *libc::__errno() = saved;
        }
    }

    /// `every`: cada cuánto. `seconds`: cuánto rato.
    pub fn start(every: Duration, seconds: u64) {
        std::thread::spawn(move || {
            ROOM.get_or_init(|| Room(Vec::<Sample>::with_capacity(MOST).leak().as_mut_ptr()));
            unsafe {
                let mut a: libc::sigaction = std::mem::zeroed();
                a.sa_sigaction = tick as *const () as usize;
                a.sa_flags = libc::SA_SIGINFO | libc::SA_RESTART | libc::SA_ONSTACK;
                libc::sigaction(libc::SIGPROF, &a, std::ptr::null_mut());
            }
            NEXT.store(0, Ordering::Relaxed);
            let (begin, mut look, mut threads, mut turn) = (Instant::now(), Instant::now(), Vec::new(), 0u32);
            let me = unsafe { libc::getpid() };
            let mut names = std::collections::BTreeMap::new();
            while begin.elapsed().as_secs() < seconds {
                if threads.is_empty() || look.elapsed() > Duration::from_millis(700) {
                    look = Instant::now();
                    threads.clear();
                    for id in std::fs::read_dir("/proc/self/task").into_iter().flatten().flatten().filter_map(|e| e.file_name().to_str()?.parse::<i32>().ok()) {
                        let name = std::fs::read_to_string(format!("/proc/self/task/{id}/comm")).unwrap_or_default().trim().to_string();
                        if name.starts_with("MINECRAFT MAIN") || name.starts_with("Thread-") || name.starts_with("Rendering Pool") || name.starts_with("MC_SERVER") || name.starts_with("mali-cmar") {
                            threads.push(id);
                            names.insert(id, name);
                        }
                    }
                }
                NOW.store((crate::now() * 1000.0) as u32, Ordering::Relaxed);
                turn += 1;
                // El principal, siempre; los demás, uno de cada cinco turnos.
                for id in threads.iter().filter(|id| turn % 5 == 0 || names[id].starts_with("MINECRAFT")) {
                    unsafe { libc::syscall(libc::SYS_tgkill, me, *id, libc::SIGPROF) };
                }
                std::thread::sleep(every);
            }
            std::thread::sleep(Duration::from_millis(100));
            tell(&names);
        });
    }

    fn tell(names: &std::collections::BTreeMap<i32, String>) {
        let Some(room) = ROOM.get() else { return };
        // Dónde empieza cada biblioteca.
        let maps = std::fs::read_to_string("/proc/self/maps").unwrap_or_default();
        let mut parts: Vec<(u64, u64, u64, String)> = Vec::new();
        for l in maps.lines() {
            let mut w = l.split_whitespace();
            let (Some(range), Some(rights), Some(offset), _, _) = (w.next(), w.next(), w.next(), w.next(), w.next()) else { continue };
            let name = w.next().unwrap_or("").rsplit('/').next().unwrap_or_default().to_string();
            if let Some((a, b)) = range.split_once('-')
                && rights.contains('x')
                && let (Ok(a), Ok(b), Ok(o)) = (u64::from_str_radix(a, 16), u64::from_str_radix(b, 16), u64::from_str_radix(offset, 16))
            {
                parts.push((a, b, o, name));
            }
        }
        let base = crate::hook::elf::Library::find(crate::hook::GAME).map_or(0, |i| i.base as u64);
        let mut out = String::new();
        for (id, name) in names {
            _ = writeln!(out, "# {id} {name}");
        }
        let count = NEXT.load(Ordering::Relaxed).min(MOST);
        for i in 0..count {
            let s = unsafe { &*room.0.add(i) };
            _ = write!(out, "{} {}", s.at, s.thread);
            for at in s.stack.iter().take_while(|a| **a != 0) {
                let at = at & 0x00FF_FFFF_FFFF_FFFF;
                match parts.iter().find(|p| (p.0..p.1).contains(&at)) {
                    Some(p) if p.3.contains("minecraftpe") => _ = write!(out, " {:x}", at.wrapping_sub(base)),
                    Some(p) => _ = write!(out, " {}+{:x}", p.3, at - p.0 + p.2),
                    None => _ = write!(out, " ?"),
                }
            }
            out.push('\n');
        }
        _ = std::fs::write(crate::dir().join("muestras.txt"), out);
        crate::info!("muestras: {count}");
    }
}
