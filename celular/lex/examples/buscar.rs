//! Mira por dentro una copia del programa del juego, para enseñarle a LeX dónde está
//! cada cosa cuando cambia de versión:
//!
//! `cargo run --example buscar -- <libminecraftpe.so> [todo|texto …|usos dir…|funcion dir…|llaman dir…|guardan dir…|tabla dir n|notas dir…|forma "bytes con ?"…]`
//!
//! `todo` busca lo mismo que LeX al arrancar.

use std::time::Instant;

use lex::hook::scan::{Image, Settled};

fn show(i: &Image, at: u32) -> String {
    let printable = |b: &[u8]| b.iter().take_while(|c| (0x20..0x7F).contains(*c)).map(|c| *c as char).collect::<String>();
    let text = i.bytes(at, 80).or_else(|| i.bytes(at, 8)).map(printable).unwrap_or_default();
    if i.in_code(at) {
        format!("{at:#x} código")
    } else if text.len() >= 3 {
        format!("{at:#x} «{text}»")
    } else {
        format!("{at:#x}")
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let begin = Instant::now();
    let file = std::fs::read(&args[0]).expect("no se puede leer");
    let copy = Settled::new(&file).expect("no es un programa de Android");
    drop(file);
    let i = copy.image().expect("no se entiende");
    eprintln!("listo en {:?}: {:#x} bytes", begin.elapsed(), i.size);
    let begin = Instant::now();
    let number = |s: &String| u32::from_str_radix(s.trim_start_matches("0x"), 16).expect("una dirección en hexadecimal");
    let rest = args.get(2..).unwrap_or_default();
    match args.get(1).map(String::as_str) {
        Some("todo") => {
            let found = lex::game::offsets::Offsets::search(&i);
            println!("{found:#x?}\nfaltan: {:?}", found.missing());
        }
        Some("guardan") => {
            let at: Vec<u32> = rest.iter().map(number).collect();
            at.iter().zip(i.pointers(&at)).for_each(|(a, all)| println!("{a:#x}: {all:#x?}"));
        }
        Some("texto") => {
            for t in rest {
                let at = i.texts(t);
                println!("«{t}»: {}", at.iter().map(|a| format!("{a:#x}")).collect::<Vec<_>>().join(" "));
                for (a, uses) in at.iter().zip(i.uses(&at)) {
                    for u in uses {
                        println!("  {a:#x} en {u:#x}, función {:x?}", i.function(u));
                    }
                }
            }
        }
        Some("usos") => {
            let at: Vec<u32> = rest.iter().map(number).collect();
            for (a, uses) in at.iter().zip(i.uses(&at)) {
                println!("{a:#x}:");
                uses.iter().for_each(|u| println!("  en {u:#x}, función {:x?}", i.function(*u)));
            }
        }
        Some("funcion") => rest.iter().map(number).for_each(|a| println!("{a:#x}: {:x?}", i.function(a))),
        Some("llaman") => {
            for a in rest.iter().map(number) {
                let all = i.callers(a);
                println!("{a:#x}: {} veces", all.len());
                all.iter().take(60).for_each(|c| println!("  {c:#x}, función {:x?}", i.function(*c)));
            }
        }
        Some("tabla") => {
            let (at, many) = (number(&rest[0]), rest.get(1).map_or(16, |n| n.parse().unwrap()));
            for k in 0..many {
                let here = at + k * 8;
                let raw = i.bytes(here, 8).map(|b| u64::from_le_bytes(b.try_into().unwrap()));
                println!("  +{:#x} ({k}): {}", k * 8, i.pointer(here).map_or_else(|| format!("{raw:x?}"), |p| show(&i, p)));
            }
        }
        Some("forma") => {
            for t in rest {
                let bytes: Vec<Option<u8>> = t.split_whitespace().map(|b| u8::from_str_radix(b, 16).ok()).collect();
                let words: Vec<(u32, u32)> = bytes
                    .chunks(4)
                    .map(|c| (0..4).fold((0, 0), |(is, mask), i| c.get(i).copied().flatten().map_or((is, mask), |b| (is | u32::from(b) << (i * 8), mask | 0xFF << (i * 8)))))
                    .collect();
                for at in i.find(&words) {
                    println!("{at:#x}, función {:x?}", i.function(at));
                }
            }
        }
        Some("notas") => {
            for a in rest.iter().map(number) {
                let f = i.function(a).expect("no es de una función");
                println!("{f:x?}");
                i.notes(&f).iter().for_each(|(at, r, to)| println!("  {at:#x}: x{r} = {}", show(&i, *to)));
            }
        }
        _ => {}
    }
    eprintln!("buscado en {:?}", begin.elapsed());
}
