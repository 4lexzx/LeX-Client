//! Órdenes desde un archivo para probar el cliente dentro del juego sin manos.
//! Solo existe con la opción de compilación `dev`.
//!
//! Se escriben en `%APPDATA%\lex-client\dev\ordenes.txt`, una por línea; el
//! cliente las ejecuta en orden y deja el resultado en `respuesta.txt`.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::Ordering;
use std::time::Duration;

use windows::Win32::Graphics::Dxgi::IDXGISwapChain;

use crate::input::{cursor, gameinput, window};
use crate::overlay::Painter;
use crate::warning;

static SHOT: Mutex<Option<PathBuf>> = Mutex::new(None);
/// Una tira de fotogramas en marcha.
struct Film {
    path: PathBuf,
    left: usize,
    every: Duration,
    next: std::time::Instant,
    area: [u32; 4],
    frames: Vec<crate::gfx::Picture>,
}

impl Film {
    fn develop(self, columns: usize) -> String {
        let [_, _, w, h] = self.area;
        let columns = columns.min(self.frames.len().max(1));
        let rows = self.frames.len().div_ceil(columns);
        let (wide, tall) = (w as usize * columns, h as usize * rows);
        let mut out = vec![0u8; wide * tall * 4];
        for (i, (fw, fh, px)) in self.frames.iter().enumerate() {
            let (ox, oy) = (i % columns * w as usize, i / columns * h as usize);
            for y in 0..*fh as usize {
                let from = y * *fw as usize * 4;
                let to = ((oy + y) * wide + ox) * 4;
                out[to..to + *fw as usize * 4].copy_from_slice(&px[from..from + *fw as usize * 4]);
            }
        }
        crate::gfx::write_png(&self.path, &(wide as u32, tall as u32, out));
        format!("tira {} de {} fotogramas", self.path.display(), self.frames.len())
    }
}
static FILM: Mutex<Option<Film>> = Mutex::new(None);

/// Quién ha preguntado qué lleva puesto, y cuántas veces.
static DOLLS: Mutex<std::collections::BTreeMap<usize, u32>> = Mutex::new(std::collections::BTreeMap::new());
pub fn doll(actor: usize) {
    *DOLLS.lock().unwrap_or_else(|e| e.into_inner()).entry(actor).or_default() += 1;
}

static TRACE: Mutex<(usize, Vec<[f64; 9]>)> = Mutex::new((0, Vec::new()));
/// Lo último que ha mandado el paquete de cada uno de los demás.
pub static RAW: Mutex<std::collections::BTreeMap<usize, Vec<f32>>> = Mutex::new(std::collections::BTreeMap::new());
pub fn trace(a: &[f32]) {
    let mut t = TRACE.lock().unwrap_or_else(|e| e.into_inner());
    if t.0 > 0 {
        t.0 -= 1;
        let v = |i: usize| a.get(i).map_or(0.0, |v| f64::from(*v));
        let p = |i: usize| f64::from(crate::game::pet::pose(i));
        t.1.push([crate::now(), v(1), v(2), v(3), v(lex_core::channel::BODY), v(lex_core::channel::LIFE), p(0), p(2), p(3)]);
    }
}

/// Abrir o cerrar el menú (`Some`), pedido desde fuera.
pub static MENU: Mutex<Option<bool>> = Mutex::new(None);
/// Abrir «Editar HUD».
pub static EDITOR: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Módulos que encender o cambiar: `id|si`, `id|Ajuste=valor`.
static WISHES: Mutex<Vec<String>> = Mutex::new(Vec::new());
pub fn callers() -> String {
    #[link(name = "ntdll")]
    unsafe extern "system" {
        fn RtlCaptureStackBackTrace(skip: u32, count: u32, out: *mut usize, hash: *mut u32) -> u16;
    }
    let mut at = [0usize; 40];
    let n = unsafe { RtlCaptureStackBackTrace(1, 40, at.as_mut_ptr(), std::ptr::null_mut()) } as usize;
    let base = unsafe { windows::Win32::System::LibraryLoader::GetModuleHandleW(None) }.map_or(0, |h| h.0 as usize);
    at[..n].iter().map(|a| if (base..base + 0x1400_0000).contains(a) { format!("{:X}", a - base) } else { "·".into() }).collect::<Vec<_>>().join(" ")
}
pub fn wishes() -> Vec<String> {
    std::mem::take(&mut *WISHES.lock().unwrap_or_else(|e| e.into_inner()))
}

/// Lo que ha tardado cada fotograma mientras se mide, cuánto era de LeX y lo último que
/// había pasado.
pub static PACED: Mutex<Option<Vec<(f64, f32, f32, &'static str, f32)>>> = Mutex::new(None);
pub fn paced(at: f64, took: f32, lex: f32, after: (&'static str, f32)) {
    if let Some(all) = PACED.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        all.push((at, took, lex, after.0, after.1));
    }
}
/// La media, los lentos y los tirones de lo medido.
fn pace_report(all: &[(f64, f32, f32, &'static str, f32)]) -> String {
    if all.len() < 10 {
        return "sin fotogramas".into();
    }
    let sorted = |k: fn(&(f64, f32, f32, &'static str, f32)) -> f32| {
        let mut v: Vec<f32> = all.iter().map(k).collect();
        v.sort_by(f32::total_cmp);
        v
    };
    let (took, lex) = (sorted(|a| a.1), sorted(|a| a.2));
    let at = |v: &[f32], k: f32| v[((v.len() - 1) as f32 * k) as usize] * 1000.0;
    let mean = took.iter().sum::<f32>() / took.len() as f32;
    let show = |v: &[f32]| format!("mitad {:.2}, 95 % {:.2}, 99 % {:.2}, peor {:.2}", at(v, 0.5), at(v, 0.95), at(v, 0.99), at(v, 1.0));
    let bad: Vec<String> = all.iter().filter(|a| a.1 > (mean * 2.5).max(0.02)).map(|a| format!("  a los {:.2} s: {:.1} ms (LeX {:.2}), {:.2} s tras {}", a.0 - all[0].0, a.1 * 1000.0, a.2 * 1000.0, a.4, a.3)).collect();
    format!("{} fotogramas, {:.1} FPS\nfotograma (ms): {}\nLeX (ms): {}\ntirones: {}\n{}", all.len(), 1.0 / mean, show(&took), show(&lex), bad.len(), bad[..bad.len().min(40)].join("\n"))
}

pub fn start(dir: &Path) {
    let dir = dir.join("dev");
    let _ = std::fs::create_dir_all(&dir);
    std::thread::spawn(move || {
        let (orders, reply) = (dir.join("ordenes.txt"), dir.join("respuesta.txt"));
        while crate::active() {
            std::thread::sleep(Duration::from_millis(50));
            let Ok(text) = std::fs::read_to_string(&orders) else { continue };
            let _ = std::fs::remove_file(&orders);
            let _ = std::fs::remove_file(&reply);
            let out: Vec<String> = text.lines().filter(|l| !l.trim().is_empty()).map(|l| crate::log::guard("orden", || run(l.trim(), &dir)).unwrap_or_else(|| "fallo".into())).collect();
            let _ = std::fs::write(&reply, out.join("\n") + "\nfin\n");
        }
    });
}

fn run(line: &str, dir: &Path) -> String {
    let mut words = line.split_whitespace();
    let name = words.next().unwrap_or_default();
    let rest: Vec<&str> = words.collect();
    let number = |i: usize| rest.get(i).and_then(|t| t.parse::<f64>().ok()).unwrap_or(0.0);
    match name {
        "esperar" => std::thread::sleep(Duration::from_millis(number(0) as u64)),
        "captura" => {
            let path = dir.join(format!("{}.png", rest.first().unwrap_or(&"captura")));
            let _ = std::fs::remove_file(&path);
            *SHOT.lock().unwrap_or_else(|e| e.into_inner()) = Some(path.clone());
            for _ in 0..100 {
                std::thread::sleep(Duration::from_millis(50));
                if path.exists() {
                    return format!("captura {}", path.display());
                }
            }
            return "captura: el juego no dibuja".into();
        }
        // cine <nombre> <fotogramas> <cada cuántos ms> <x y ancho alto>: una tira con el movimiento.
        "cine" => {
            let path = dir.join(format!("{}.png", rest.first().unwrap_or(&"cine")));
            let _ = std::fs::remove_file(&path);
            let area = [number(3) as u32, number(4) as u32, number(5) as u32, number(6) as u32];
            *FILM.lock().unwrap_or_else(|e| e.into_inner()) = Some(Film { path, left: number(1) as usize, every: Duration::from_millis(number(2) as u64), next: std::time::Instant::now(), area, frames: Vec::new() });
        }
        // Espera a que acabe la tira y la guarda, en tantas columnas.
        "revelar" => {
            for _ in 0..600 {
                std::thread::sleep(Duration::from_millis(50));
                let mut film = FILM.lock().unwrap_or_else(|e| e.into_inner());
                if film.as_ref().is_none_or(|f| f.left == 0) {
                    let Some(f) = film.take() else { return "no hay ninguna tira".into() };
                    return f.develop((number(0) as usize).max(1));
                }
            }
            return "revelar: el juego no dibuja".into();
        }
        // Lo que dice el juego de ti en los próximos tantos fotogramas.
        "traza" => {
            *TRACE.lock().unwrap_or_else(|e| e.into_inner()) = (number(0) as usize, Vec::new());
        }
        "trazado" => {
            std::thread::sleep(Duration::from_millis(100));
            return TRACE.lock().unwrap_or_else(|e| e.into_inner()).1.iter().map(|r| r.map(|v| format!("{v:.4}")).join(" ")).collect::<Vec<_>>().join("\n");
        }
        "editor" => EDITOR.store(true, Ordering::Relaxed),
        // Arrastra con el ratón, como una mano: x0 y0 x1 y1.
        "arrastrar" => {
            use windows::Win32::Foundation::{LPARAM, WPARAM};
            use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE};
            let at = |t: f64| {
                let (x, y) = ((number(0) + (number(2) - number(0)) * t) as i32, (number(1) + (number(3) - number(1)) * t) as i32);
                LPARAM(((y as u32) << 16 | (x as u32 & 0xFFFF)) as isize)
            };
            let post = |m: u32, t: f64| _ = unsafe { PostMessageW(Some(window::window()), m, WPARAM(usize::from(m != WM_LBUTTONUP)), at(t)) };
            post(WM_MOUSEMOVE, 0.0);
            std::thread::sleep(Duration::from_millis(120));
            post(WM_LBUTTONDOWN, 0.0);
            for i in 0..=20 {
                std::thread::sleep(Duration::from_millis(20));
                post(WM_MOUSEMOVE, f64::from(i) / 20.0);
            }
            std::thread::sleep(Duration::from_millis(120));
            post(WM_LBUTTONUP, 1.0);
        }
        "modulo" => {
            WISHES.lock().unwrap_or_else(|e| e.into_inner()).push(rest.join(" "));
            std::thread::sleep(Duration::from_millis(120));
        }
        "menu" => *MENU.lock().unwrap_or_else(|e| e.into_inner()) = Some(rest.first() == Some(&"si")),
        "tecla" => {
            let key = number(0) as u8;
            gameinput::hold(key, true);
            std::thread::sleep(Duration::from_millis((number(1) as u64).max(60)));
            gameinput::hold(key, false);
            std::thread::sleep(Duration::from_millis(60));
        }
        "mantener" => gameinput::hold(number(0) as u8, true),
        "soltar" => gameinput::hold(number(0) as u8, false),
        // Movimiento de cámara repartido en pasos, como una mano.
        "girar" => {
            for _ in 0..10 {
                gameinput::FAKE_MOVE.0.fetch_add((number(0) / 10.0) as i64, Ordering::Relaxed);
                gameinput::FAKE_MOVE.1.fetch_add((number(1) / 10.0) as i64, Ordering::Relaxed);
                std::thread::sleep(Duration::from_millis(16));
            }
        }
        "rueda" => _ = gameinput::FAKE_MOVE.2.fetch_add(number(0) as i64 * 120, Ordering::Relaxed),
        "boton" => {
            // De verdad llega también como mensaje, y ese es el que se cuenta.
            window::click(number(0) as u32 == 2);
            gameinput::FAKE_BUTTONS.store(number(0) as u32, Ordering::Relaxed);
            std::thread::sleep(Duration::from_millis((number(1) as u64).max(60)));
            gameinput::FAKE_BUTTONS.store(0, Ordering::Relaxed);
            std::thread::sleep(Duration::from_millis(60));
        }
        // Mensajes de ventana: sirven para los menús del juego y los de LeX.
        "raton" | "clic" | "pulsar" | "texto" => message(name, &rest, &number),
        // Tantos clics por segundo durante un tiempo, como un autoclick.
        "clics" => {
            use windows::Win32::Foundation::{LPARAM, WPARAM};
            use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_LBUTTONDOWN, WM_LBUTTONUP};
            let (each, begin) = (std::time::Duration::from_secs_f64(1.0 / number(0).max(1.0)), std::time::Instant::now());
            let mut sent = 0u32;
            while begin.elapsed().as_millis() < number(1).max(100.0) as u128 {
                for m in [WM_LBUTTONDOWN, WM_LBUTTONUP] {
                    _ = unsafe { PostMessageW(Some(window::window()), m, WPARAM(0), LPARAM((300 << 16) | 300)) };
                }
                sent += 1;
                std::thread::sleep((each * sent).saturating_sub(begin.elapsed()));
            }
            return format!("{sent} clics");
        }
        // El juego cree tener el foco aunque se esté usando otra ventana.
        "fondo" => background(rest.first() == Some(&"si")),
        "entrada" => return format!("lecturas {:?} {:X?}; {}", gameinput::READS, gameinput::RESULTS.lock(), gameinput::describe()),
        "pila" => {
            use windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;
            let ids = match rest.first() {
                Some(&"todos") => crate::hook::inline::thread_ids(),
                Some(&"ventana") => vec![unsafe { GetWindowThreadProcessId(window::window(), None) }; 4],
                _ => vec![RENDER_THREAD.load(Ordering::Relaxed); 4],
            };
            return ids.iter().map(|id| format!("{id}: {}", stack(*id, if ids.len() > 4 { 9 } else { 40 }))).filter(|l| ids.len() <= 4 || l.contains("MC+")).collect::<Vec<_>>().join("\n");
        }
        // En qué se va el tiempo: perfil <ms> [cuántas] [dibujo]
        "perfil" => {
            let id = if rest.contains(&"dibujo") { RENDER_THREAD.load(Ordering::Relaxed) } else { unsafe { windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId(window::window(), None) } };
            return crate::perfil::run(id, number(0).max(100.0) as u64, if number(1) > 0.0 { number(1) as usize } else { 40 });
        }
        // Cuánto mide el juego sus modelos: cajas <función> <ms>
        "cajas" => return crate::perfil::boxes(rest.first().and_then(|a| usize::from_str_radix(a, 16).ok()).unwrap_or(0), number(1).max(100.0) as u64),
        // modelos [comprobar|fiar]: medidas hechas y cuántas no coinciden con el juego.
        "modelos" => {
            use crate::game::models::{CHECK, CHECKED};
            if let Some(how) = rest.first() {
                CHECK.store(*how == "comprobar", Ordering::Relaxed);
            }
            return format!("medidas, distintas: {CHECKED:?}");
        }
        // Reparto de posturas en sitios con mucha gente: gente [si|no]
        "gente" => {
            if let Some(how) = rest.first() {
                crate::game::crowd::enable(*how == "si");
            }
            return crate::game::crowd::describe();
        }
        "manos" => return format!("{:?}", crate::game::hands::held()),
        "efectos" => return format!("{:?}", crate::game::effects::now()),
        "sonidos" => return std::mem::take(&mut *crate::game::sounds::HEARD.lock().unwrap_or_else(|e| e.into_inner())).join("\n") + &format!("\nel último de LeX tardó {:?}", lex_sound::lag()),
        "ritmo" => return format!("fotograma, LeX, espera (us): {:?}", crate::overlay::PACE),
        // Apunta cada fotograma: tirones empezar | tirones (acaba y cuenta) | tirones <ms>
        "tirones" => {
            let set = |v| std::mem::replace(&mut *PACED.lock().unwrap_or_else(|e| e.into_inner()), v);
            if rest.first() == Some(&"empezar") {
                set(Some(Vec::new()));
            } else {
                if number(0) > 0.0 {
                    set(Some(Vec::new()));
                    std::thread::sleep(Duration::from_millis(number(0) as u64));
                }
                return pace_report(&set(None).unwrap_or_default());
            }
        }
        "obligar" => crate::game::packs::PRETEND_FORCED.store(rest.first() == Some(&"si"), Ordering::Relaxed),
        "paquetes" => return format!("{:?}\ndebajo: {:?}", crate::game::packs::status(), crate::game::packs::below()),
        "crudos" => return format!("{:?}", RAW.lock().unwrap_or_else(|e| e.into_inner())),
        "canal" => return format!("saludo {} llamadas {}\n{}", crate::game::molang::greeted(), crate::game::molang::CALLS.load(Ordering::Relaxed), crate::game::world::with(|w| format!("yo: {:?}\notros: {:?}\ncombate: {:?}", w.me, w.players, w.combat))),
        // Dónde hay un texto en la memoria y quién apunta a sus alrededores.
        // Matrices de perspectiva con la forma de la pantalla, y su campo de visión.
        "proyeccion" => {
            use crate::game::memory::each_chunk;
            let wide = number(0) as f32 / number(1) as f32;
            let low = |w: u64| f32::from_bits(w as u32);
            let high = |w: u64| f32::from_bits((w >> 32) as u32);
            let mut out = String::new();
            each_chunk(|base, q| {
                for (i, w) in q.windows(8).enumerate() {
                    let (a, b) = (low(w[0]), high(w[2]));
                    if w[1] == 0 && w[3] == 0 && a > 0.05 && a < 20.0 && high(w[0]) == 0.0 && low(w[2]) == 0.0 && (b / a / wide - 1.0).abs() < 2e-3 {
                        out += &format!("{:x} fov {:.3} resto {:?}\n", base + i * 8, 2.0 * (1.0 / b).atan().to_degrees(), w[4..].iter().flat_map(|w| [low(*w), high(*w)]).collect::<Vec<_>>());
                    }
                }
                out.len() < 200_000
            });
            return out;
        }
        // Todos los textos del juego que empiezan así, y a qué distancia están de
        // cada jugador o quién apunta a ellos.
        "textos" => {
            use crate::game::memory::{each_chunk, text};
            let wanted = rest.join(" ");
            let mut head = [0u8; 8];
            for (h, b) in head.iter_mut().zip(wanted.bytes()) {
                *h = b;
            }
            let first = u64::from_le_bytes(head);
            let (mut objects, mut heap) = (Vec::new(), std::collections::HashSet::new());
            each_chunk(|base, q| {
                for (i, w) in q.iter().enumerate() {
                    if *w == first {
                        heap.insert(base + i * 8);
                        if q.get(i + 3) == Some(&15) {
                            objects.push(base + i * 8);
                        }
                    }
                }
                true
            });
            each_chunk(|base, q| {
                for (i, w) in q.windows(4).enumerate() {
                    if (16..4096).contains(&w[3]) && w[2] <= w[3] && heap.contains(&(w[0] as usize)) {
                        objects.push(base + i * 8);
                    }
                }
                true
            });
            let actors: Vec<usize> = crate::game::world::with(|w| w.players.iter().map(|p| p.actor).chain(w.me.iter().map(|m| m.actor)).collect());
            let mut out = String::new();
            for o in objects {
                let Some(t) = text(o, 256).filter(|t| t.starts_with(&wanted)) else { continue };
                let near = actors.iter().find(|a| (**a..**a + 0x6000).contains(&o)).map(|a| format!("jugador {a:x}+{:#x}", o - a));
                let who = near.unwrap_or_else(|| {
                    let mut who = Vec::new();
                    each_chunk(|base, q| {
                        for (i, w) in q.iter().enumerate() {
                            let to = *w as usize;
                            if to <= o && o - to < 0x100 && to % 8 == 0 {
                                let at = base + i * 8;
                                let of = actors.iter().find(|a| (**a..**a + 0x6000).contains(&at)).map(|a| format!("jugador+{:#x}", at - a)).unwrap_or_else(|| format!("{at:x}"));
                                who.push(format!("{of}→−{:x}", o - to));
                            }
                        }
                        who.len() < 12
                    });
                    who.join("  ")
                });
                out += &format!("{o:x} {t:?}: {who}\n");
            }
            return out;
        }
        "buscar" => {
            use crate::game::memory::{each_chunk, read, text};
            let wanted = rest.join(" ");
            let mut head = [0u8; 8];
            for (h, b) in head.iter_mut().zip(wanted.bytes()) {
                *h = b;
            }
            let (first, len) = (u64::from_le_bytes(head), wanted.len() as u64);
            let (mut inline, mut heap) = (Vec::new(), Vec::new());
            each_chunk(|base, q| {
                for (i, w) in q.iter().enumerate() {
                    if *w == first {
                        heap.push(base + i * 8);
                        if q.get(i + 2) == Some(&len) {
                            inline.push(base + i * 8);
                        }
                    }
                }
                true
            });
            let mut objects = inline;
            each_chunk(|base, q| {
                for (i, w) in q.windows(3).enumerate() {
                    if w[2] == len && heap.contains(&(w[0] as usize)) {
                        objects.push(base + i * 8);
                    }
                }
                true
            });
            objects.retain(|o| text(*o, 256).as_deref() == Some(wanted.as_str()));
            let mut out = String::new();
            for o in &objects {
                let mut who = Vec::new();
                each_chunk(|base, q| {
                    for (i, w) in q.iter().enumerate() {
                        let to = *w as usize;
                        if to <= *o && *o - to < 0x400 && to % 8 == 0 {
                            who.push(format!("{:x}→−{:x} [{:x} {:x} {:x}]", base + i * 8, o - to, read::<u64>(base + i * 8 - 8).unwrap_or(0), read::<u64>(base + i * 8 + 8).unwrap_or(0), read::<u64>(base + i * 8 + 16).unwrap_or(0)));
                        }
                    }
                    who.len() < 60
                });
                out += &format!("{o:x}: {}\n", who.join("  "));
            }
            return format!("{} textos sueltos, {} objetos\n{out}", heap.len(), objects.len());
        }
        "mapa" => return crate::game::players::around_the_map(crate::game::world::with(|w| w.me.as_ref().map_or(0, |m| m.actor))),
        "piel" => return crate::game::players::skins(crate::game::world::with(|w| w.me.as_ref().map_or(0, |m| m.actor))),
        "nombres" => {
            let all = crate::game::world::with(|w| w.players.iter().map(|p| (p.actor, p.pos, p.name.clone(), p.seen)).collect::<Vec<_>>());
            let (now, sees) = (crate::now(), crate::game::world::with(|w| w.sees_all));
            return format!("ve a todos: {sees}\n") + &all.iter().map(|(a, pos, n, seen)| format!("{a:x} {pos:.1?} {n:?} ahora {:?} hace {:.2}\n", crate::game::players::called(*a), now - seen)).collect::<String>();
        }
        "flechas" => return crate::game::world::with(|w| format!("{:?}\nen la mano {:?} con golpe {:?}; yo soy {:?}", w.arrows, crate::game::hands::tool(), w.combat.strike.look, w.me.as_ref().and_then(|m| crate::game::parts::unique(crate::game::parts::Who::of(m.actor)?)))),
        "presentes" => {
            let me = crate::game::world::with(|w| w.me.as_ref().map_or(0, |m| m.actor));
            let all = crate::game::world::present(me);
            return format!("{}: {all:?}", all.as_ref().map_or(0, Vec::len));
        }
        "muñecos" => {
            let me = crate::game::world::with(|w| w.me.as_ref().map_or(0, |m| m.actor));
            let mut all = DOLLS.lock().unwrap_or_else(|e| e.into_inner());
            return std::mem::take(&mut *all).into_iter().map(|(a, n)| format!("{a:x}{} {:?}: {n}\n", if a == me { " (tú)" } else { "" }, crate::game::players::called(a))).collect();
        }
        "crudo" => return format!("{:?}", crate::game::molang::LAST.lock()),
        "red" => return crate::net::describe(),
        "texturas" => return crate::gfx::live::describe(),
        "jugadores" => {
            crate::game::players::touch();
            return format!("yo {:?}; {:?}", crate::game::players::own_name(), crate::game::players::list().iter().map(|o| format!("{}{}{}", o.name, if o.lex { " (LeX)" } else { "" }, if o.face.is_some() { " con cara" } else { "" })).collect::<Vec<_>>());
        }
        // opciones [nombre [valor]]
        "opciones" => {
            use crate::game::options;
            return match (rest.first(), rest.get(1)) {
                (Some(&"cruda"), Some(n)) => options::raw(n),
                (Some(&"todas"), _) => options::all().iter().map(|(n, v)| format!("{n}={v}")).collect::<Vec<_>>().join(" "),
                (None, _) => format!("listas {} ({}), se rindió {}", options::ready(), options::count(), options::gave_up()),
                (Some(n), None) => format!("{n} = {:?}", options::get(n)),
                (Some(n), Some(_)) => format!("{n} → {}: {}", number(1), options::set(n, number(1) as f32)),
            };
        }
        // Una baja fingida a tantos bloques, para ver los efectos.
        // poner <ranura> [cosmético]: se lo prueba sin guardarlo.
        "poner" => {
            use lex_cosmetics::catalog::{Slot, find, of};
            let Some(slot) = Slot::ALL.into_iter().find(|s| Some(&s.key()) == rest.first()) else { return "¿qué ranura?".into() };
            let on = rest.get(1).and_then(|id| id.parse().ok().filter(|i| *i < of(slot).len()).or_else(|| find(slot, id)));
            crate::game::wardrobe::try_on(slot, on);
            return format!("{:?}", on.map(|i| of(slot)[i].id));
        }
        // Lo que tiene que hacer la mascota: Sit, Roar, Fire…
        "mascota" => return crate::game::pet::describe(),
        "camino" => return crate::game::pet::way(),
        // Dónde tiene el juego la cámara, visto desde lo que recibe al dibujar tu mano.
        "ojos" => {
            use crate::game::held;
            let me = crate::game::world::with(|w| w.me.as_ref().map(|m| m.pos)).unwrap_or_default();
            *held::SEEK.lock().unwrap_or_else(|e| e.into_inner()) = Some([me[0], me[1] + crate::game::world::EYES, me[2]]);
            std::thread::sleep(std::time::Duration::from_millis(1500));
            return std::mem::take(&mut *held::SOUGHT.lock().unwrap_or_else(|e| e.into_inner()));
        }
        "acto" => {
            let all = lex_cosmetics::pets::brain::Act::ALL;
            *crate::game::pet::ACT.lock().unwrap_or_else(|e| e.into_inner()) = all.into_iter().find(|a| Some(&format!("{a:?}").as_str()) == rest.first());
        }
        "baja" => crate::game::world::with(|w| w.pretend_kill(crate::now(), [number(0) as f32, number(1) as f32, number(2) as f32])),
        "golpe" => crate::game::world::with(|w| w.pretend_hit([number(0) as f32, number(1) as f32, number(2) as f32])),
        _ => return format!("orden desconocida: {line}"),
    }
    name.into()
}

pub static RENDER_THREAD: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Qué está haciendo el hilo que dibuja: direcciones de vuelta que hay en su pila.
fn stack(id: u32, max: usize) -> String {
    use windows::Win32::System::Diagnostics::Debug::{CONTEXT, CONTEXT_FLAGS, GetThreadContext};
    use windows::Win32::System::LibraryLoader::{GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, GetModuleFileNameW, GetModuleHandleExW};
    use windows::Win32::System::Threading::*;
    #[repr(align(16))]
    struct Aligned(CONTEXT);
    {
        let mut words = [0u64; 1200];
        let mut c = Aligned(CONTEXT { ContextFlags: CONTEXT_FLAGS(0x0010_0003), ..Default::default() });
        unsafe {
            let Ok(t) = OpenThread(THREAD_ALL_ACCESS, false, id) else { return "sin hilo".into() };
            SuspendThread(t);
            if GetThreadContext(t, &mut c.0).is_ok() {
                for (i, w) in words.iter_mut().enumerate() {
                    *w = crate::game::memory::read(c.0.Rsp as usize + i * 8).unwrap_or(0);
                }
            }
            ResumeThread(t);
            _ = windows::Win32::Foundation::CloseHandle(t);
        }
        let name = |a: u64| unsafe {
            let mut m = Default::default();
            GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, windows::core::PCWSTR(a as *const u16), &mut m).ok()?;
            let mut n = [0u16; 260];
            let l = GetModuleFileNameW(Some(m), &mut n) as usize;
            // Solo cuenta si justo antes hay una llamada.
            let before: [u8; 7] = crate::game::memory::read(a as usize - 7)?;
            let call = before[2] == 0xE8 || before[5] == 0xFF || before[4] == 0xFF || before[1] == 0xFF || before[0] == 0xFF || before[3] == 0xFF || before[4] == 0x41;
            call.then(|| format!("{}+{:x}", String::from_utf16_lossy(&n[..l]).rsplit('\\').next().unwrap_or("?").replace("Minecraft.Windows.exe", "MC"), a - m.0 as u64))
        };
        let mut row = vec![name(c.0.Rip).unwrap_or(format!("{:x}", c.0.Rip))];
        row.extend(words.iter().filter(|w| **w > 0x1_0000).filter_map(|w| name(*w)).take(max));
        row.join(" ")
    }
}

static FOREGROUND: crate::hook::Original = crate::hook::Original::new();
unsafe extern "system" fn foreground() -> windows::Win32::Foundation::HWND {
    if cursor::background() { window::window() } else { unsafe { FOREGROUND.get::<unsafe extern "system" fn() -> windows::Win32::Foundation::HWND>()() } }
}

fn background(on: bool) {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows::core::{s, w};
    cursor::BACKGROUND.store(on, Ordering::Relaxed);
    unsafe {
        if !FOREGROUND.is_set()
            && let Some(f) = GetModuleHandleW(w!("user32.dll")).ok().and_then(|m| GetProcAddress(m, s!("GetForegroundWindow")))
            && let Err(e) = crate::hook::inline::install(f as *const u8, foreground as *const (), &FOREGROUND)
        {
            warning!("foco fingido: {e:?}");
        }
        let w = window::window();
        let v = usize::from(on);
        for (m, a) in [(WM_ACTIVATEAPP, v), (WM_NCACTIVATE, v), (WM_ACTIVATE, v), (if on { WM_SETFOCUS } else { WM_KILLFOCUS }, 0)] {
            _ = PostMessageW(Some(w), m, WPARAM(a), LPARAM(0));
        }
    }
}

fn message(kind: &str, rest: &[&str], number: &dyn Fn(usize) -> f64) {
    use windows::Win32::Foundation::{LPARAM, POINT, WPARAM};
    use windows::Win32::Graphics::Gdi::ClientToScreen;
    use windows::Win32::UI::WindowsAndMessaging::*;
    let w = window::window();
    let post = |m: u32, wp: usize, lp: isize| unsafe { _ = PostMessageW(Some(w), m, WPARAM(wp), LPARAM(lp)) };
    let pause = |ms: u64| std::thread::sleep(Duration::from_millis(ms));
    match kind {
        "raton" | "clic" => {
            let (x, y) = (number(0) as i32, number(1) as i32);
            let at = ((y as u32) << 16 | (x as u32 & 0xFFFF)) as isize;
            let mut p = POINT { x, y };
            _ = unsafe { ClientToScreen(w, &mut p) };
            *cursor::BACKGROUND_AT.lock().unwrap_or_else(|e| e.into_inner()) = p;
            post(WM_MOUSEMOVE, 0, at);
            pause(60);
            if kind == "clic" {
                gameinput::FAKE_BUTTONS.store(1, Ordering::Relaxed);
                post(WM_LBUTTONDOWN, 1, at);
                pause(80);
                gameinput::FAKE_BUTTONS.store(0, Ordering::Relaxed);
                post(WM_LBUTTONUP, 0, at);
                pause(60);
            }
        }
        "pulsar" => {
            post(WM_KEYDOWN, number(0) as usize, 1);
            pause(60);
            post(WM_KEYUP, number(0) as usize, 0xC000_0001u32 as i32 as isize);
            pause(40);
        }
        _ => {
            for c in rest.join(" ").chars() {
                post(WM_CHAR, c as usize, 1);
                pause(10);
            }
        }
    }
}

/// Después de dibujar: guarda la captura pedida.
pub fn after_paint(chain: &IDXGISwapChain, painter: &mut Painter) {
    if let Some(film) = FILM.lock().unwrap_or_else(|e| e.into_inner()).as_mut()
        && film.left > 0
        && std::time::Instant::now() >= film.next
    {
        film.next = std::time::Instant::now() + film.every;
        film.left -= 1;
        if let Ok((w, h, px)) = painter.capture(chain) {
            let [x, y, fw, fh] = film.area;
            let (fw, fh) = (fw.min(w.saturating_sub(x)), fh.min(h.saturating_sub(y)));
            let mut out = Vec::with_capacity((fw * fh * 4) as usize);
            for row in y..y + fh {
                let from = ((row * w + x) * 4) as usize;
                out.extend_from_slice(&px[from..from + fw as usize * 4]);
            }
            film.frames.push((fw, fh, out));
        }
    }
    let Some(path) = SHOT.lock().unwrap_or_else(|e| e.into_inner()).take() else { return };
    match painter.capture(chain) {
        Ok(picture) => _ = std::thread::spawn(move || crate::gfx::write_png(&path, &picture)),
        Err(e) => warning!("captura: {e}"),
    }
}
