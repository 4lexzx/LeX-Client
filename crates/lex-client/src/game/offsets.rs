//! Direcciones del juego que usa el cliente. Se buscan por la forma del código
//! y se guardan en disco: solo se repite la búsqueda cuando cambia el juego.

use std::collections::HashMap;
use std::ops::Range;
use std::path::Path;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::hook::scan::{self, Image};
use crate::hook::x86;

/// Sube cuando cambia la forma de buscar, para descartar lo guardado.
const REVISION: u32 = 15;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Offsets {
    revision: u32,
    stamp: u64,
    pub packs: Option<Packs>,
    pub query: Option<Query>,
    /// Desfase, dentro de un jugador, de la huella de su nombre.
    pub name: Option<u32>,
    /// La función que mide un modelo entero.
    pub bounds: Option<u32>,
    pub hands: Option<Hands>,
    pub items: Option<Items>,
    pub held: Option<Held>,
    /// Desfase, dentro de un jugador, de los datos que manda el servidor.
    pub tags: Option<u32>,
    pub poses: Option<Poses>,
    /// La función con la que un jugador ataca a alguien.
    pub attack: Option<u32>,
    /// Por donde pasa todo lo que suena.
    pub sound: Option<u32>,
    pub outline: Option<Outline>,
}

/// Cómo calcula el juego la postura de cada criatura que dibuja.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Poses {
    /// Quien dibuja una criatura, y quien ejecuta sus guiones por su nombre.
    pub draw: u32,
    pub script: u32,
    /// En lo que recibe la primera, dónde está lo que se anima.
    pub body: u32,
    /// En lo que se anima: si es de un menú, y el último fotograma en que se hizo.
    pub menu: u32,
    pub last: u32,
    /// Por qué fotograma va el mundo.
    pub frame: u32,
    pub crowd: Option<Crowd>,
}

/// La otra manera que tiene el juego de dibujar: a los que no llevan nada
/// especial encima, todos los de un mismo modelo de una vez.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Crowd {
    /// Quien los dibuja y, en lo que recibe, dónde empieza la lista.
    pub draw: u32,
    pub list: u32,
    /// En la tabla de una criatura, la función que da lo que se anima.
    pub body: u32,
    /// Quien calcula una postura.
    pub pose: u32,
    /// La llamada que ejecuta antes su guion y, dentro de lo que se anima,
    /// dónde está lo que recibe.
    pub before: u32,
    pub given: u32,
    /// En una criatura, la caja que ocupa.
    pub bounds: u32,
    /// Cómo se llega a la cámara desde lo que recibe quien dibuja.
    pub camera: [u32; 2],
}

/// Dónde pide el juego girar cada objeto del suelo.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Items {
    /// La llamada que lo gira, y en qué registro está entonces el objeto.
    pub call: u32,
    pub register: u8,
    /// Las dos veces que lee cuánto flota.
    pub bob: [u32; 2],
    /// Desfases dentro del objeto: su número al azar y dónde se guarda su sitio.
    pub seed: u32,
    pub place: u32,
    /// En la pila, la forma del bloque que es, y la función que dice si esa
    /// forma se dibuja como un cubo.
    pub shape: i32,
    pub solid: u32,
}

/// Cómo se llega a lo que llevas en las manos y a su desgaste.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hands {
    /// En la tabla del jugador: lo que lleva en la mano principal.
    pub carried: u32,
    /// Función que da sus dos manos y, en la tabla de eso, la de cada una.
    pub both: u32,
    pub slot: u32,
    /// Buscan una etiqueta por su nombre: si está, y su número.
    pub has: u32,
    pub number: u32,
}

/// Quien junta los paquetes del servidor con los globales.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Packs {
    pub compose: u32,
    pub insert: u32,
    pub erase: u32,
    /// Desfase del aviso "se permiten los paquetes del jugador".
    pub allow_global: u32,
}

/// La consulta de animación que sirve de canal con el pack de LeX.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Query {
    /// Dónde está guardado el puntero a la función.
    pub slot: u32,
    pub call: u32,
    /// Desfase de la entidad dentro del contexto de la consulta.
    pub actor: u32,
}

/// Lo que llevas en la mano y coloca el propio juego.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Held {
    /// Dónde llama a dibujarlo: en la mano derecha y en la izquierda.
    pub calls: [u32; 2],
    /// Quien lo dibuja, tanto con tus ojos como desde fuera.
    pub flat: u32,
    /// Quien dibuja con tus ojos, manos incluidas.
    pub eyes: u32,
}

/// Cómo dibuja el juego el borde del bloque al que apuntas.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Outline {
    /// Quien lo hace y, dentro, dónde pide que se pinte.
    pub make: u32,
    pub draw: u32,
    /// Con qué se empieza un dibujo y con qué se le pone cada punto.
    pub begin: u32,
    pub vertex: u32,
    /// En la pantalla, dónde está el color con el que pinta.
    pub color: u32,
    /// En quien lo hace, la cámara; y cómo se llega a tus ojos desde lo que recibe.
    pub camera: u32,
    pub eyes: [u32; 2],
}

/// La física de los objetos del suelo, que además hay que poder colocar.
pub const ITEMS: &str = "física de objetos";
/// Lo que no funciona en este juego, para decirlo en el menú.
pub static LOST: OnceLock<Vec<&'static str>> = OnceLock::new();

impl Offsets {
    pub fn find(image: &Image) -> Self {
        let (packs, query) = std::thread::scope(|s| {
            let packs = s.spawn(|| find_packs(image));
            let query = find_query(image);
            (packs.join().unwrap_or(None), query)
        });
        Self { revision: REVISION, stamp: image.stamp, packs, query, name: find_name(image), bounds: find_bounds(image), hands: find_hands(image), items: find_items(image), held: find_held(image), tags: find_tags(image), poses: find_poses(image), attack: find_attack(image), sound: find_sound(image), outline: find_outline(image) }
    }

    fn complete(&self) -> bool {
        self.missing().is_empty()
    }

    /// Lo que no puede funcionar porque no se ha encontrado de qué depende.
    pub fn missing(&self) -> Vec<&'static str> {
        let all = [
            ("prioridad sobre los servidores", self.packs.is_some()),
            ("cosméticos y vida de los demás", self.query.is_some()),
            ("nombres de los jugadores", self.name.is_some()),
            ("cosméticos grandes", self.bounds.is_some()),
            ("objetos de las manos", self.hands.is_some()),
            (ITEMS, self.items.is_some()),
            ("tamaño de lo que llevas en la mano", self.held.is_some()),
            ("marcador bajo los nombres", self.tags.is_some()),
            ("posturas", self.poses.is_some()),
            ("ahorro con mucha gente", self.poses.as_ref().is_some_and(|p| p.crowd.is_some())),
            ("golpes al instante", self.attack.is_some()),
            ("quitar el sonido normal de los golpes", self.sound.is_some()),
            ("borde del bloque", self.outline.is_some()),
        ];
        all.into_iter().filter(|a| !a.1).map(|a| a.0).collect()
    }

    /// Lo que falta aquí y sí se encontró otra vez en este mismo juego.
    fn fill(&mut self, old: Self) {
        self.packs = self.packs.take().or(old.packs);
        self.query = self.query.take().or(old.query);
        self.name = self.name.or(old.name);
        self.bounds = self.bounds.or(old.bounds);
        self.hands = self.hands.take().or(old.hands);
        self.items = self.items.take().or(old.items);
        self.held = self.held.take().or(old.held);
        self.tags = self.tags.or(old.tags);
        self.attack = self.attack.or(old.attack);
        self.sound = self.sound.or(old.sound);
        self.outline = self.outline.take().or(old.outline);
        match (&mut self.poses, old.poses) {
            (Some(new), Some(old)) => new.crowd = new.crowd.take().or(old.crowd),
            (new, old) => *new = new.take().or(old),
        }
    }

    /// Lo guardado si es de esta versión del juego y está todo; si no, lo busca y
    /// lo guarda. `alone`: ningún otro LeX ha tocado antes este juego.
    pub fn cached(image: &Image, file: &Path, alone: bool) -> (Self, bool) {
        let old = std::fs::read(file).ok().and_then(|b| serde_json::from_slice::<Self>(&b).ok()).filter(|o| o.revision == REVISION && o.stamp == image.stamp);
        if let Some(old) = old.as_ref().filter(|o| o.complete()) {
            return (old.clone(), true);
        }
        let mut new = Self::find(image);
        if let Some(old) = old {
            new.fill(old);
        }
        // Otro LeX cargado antes en esta misma partida ya ha cambiado trozos del
        // juego, y por su forma no se reconocen: en el disco siguen intactos.
        if !alone
            && !new.complete()
            && let Some(bytes) = std::env::current_exe().ok().and_then(|p| std::fs::read(p).ok())
            && let Some(clean) = Image::from_file(&bytes).filter(|c| c.stamp == image.stamp)
        {
            new.fill(Self::find(&clean));
        }
        if let Ok(text) = serde_json::to_vec_pretty(&new) {
            let _ = std::fs::write(file, text);
        }
        (new, false)
    }
}

/// La función que compone la lista de paquetes recorre vectores de elementos
/// de 288 bytes: la división entre ese tamaño deja una constante reconocible.
/// Dentro llama cuatro veces a "insertar rango" y una a "borrar".
fn find_packs(image: &Image) -> Option<Packs> {
    const DIVIDE_BY_288: [u8; 8] = 0x8E38_E38E_38E3_8E39u64.to_le_bytes();
    let mut functions: Vec<Range<u32>> = image.find_code(&DIVIDE_BY_288).into_iter().filter_map(|at| image.function(at)).collect();
    functions.dedup();
    let mut found = Vec::new();
    for f in functions {
        if f.end - f.start > 0x800 {
            continue;
        }
        let code = image.instructions(&f);
        let mut calls: Vec<(usize, u32)> = Vec::new();
        let mut times: HashMap<u32, usize> = HashMap::new();
        for (i, (rva, ins, bytes)) in code.iter().enumerate() {
            if ins.is_call_rel()
                && let Some(to) = scan::target(*rva, ins, bytes)
            {
                calls.push((i, to));
                *times.entry(to).or_default() += 1;
            }
        }
        let Some(insert) = times.iter().find(|(_, n)| **n == 4).map(|(t, _)| *t) else { continue };
        let inserts: Vec<usize> = calls.iter().filter(|c| c.1 == insert).map(|c| c.0).collect();
        let Some((last, erase)) = calls.last().copied() else { continue };
        if erase == insert || last < inserts[3] {
            continue;
        }
        // Cada inserción recibe en r9 cuántos paquetes copia: imul r9,constante.
        let counted = |call: usize| {
            code[call.saturating_sub(4)..call].iter().any(|(_, ins, bytes)| ins.map == 1 && ins.opcode == 0xAF && ins.start > 0 && bytes[ins.start - 1] & 0x4C == 0x4C && ins.modrm.is_some_and(|m| (m >> 3) & 7 == 1))
        };
        if !inserts.iter().all(|c| counted(*c)) {
            continue;
        }
        // cmp byte [reg+desfase],1 entre la primera y la segunda inserción.
        let flag = code[inserts[0]..inserts[1]].iter().find_map(|(_, ins, bytes)| {
            let m = ins.modrm?;
            (ins.map == 0 && ins.opcode == 0x80 && m >> 6 == 2 && (m >> 3) & 7 == 7 && bytes.last() == Some(&1))
                .then(|| u32::from_le_bytes(bytes[ins.len - 5..ins.len - 1].try_into().unwrap()))
        });
        if let Some(allow_global) = flag {
            found.push(Packs { compose: f.start, insert, erase, allow_global });
        }
    }
    (found.len() == 1).then(|| found.remove(0))
}

/// Mide un modelo: recorre sus piezas y, de cada una, sus cubos de 0xF0 bytes con
/// los vértices en 0x30…0x38. Ese bucle no se parece a nada más.
fn find_bounds(image: &Image) -> Option<u32> {
    const PARTS: &[u8] = b"\xF2\x0F\x11\x42\x10\x48\x8B\x79\x38\x48\x8B\x59\x40\x48\x39\xDF\x74\x16\x66\x90\x48\x8B\x0F\x48\x89\xF2\xE8";
    const CUBES: &[u8] = b"\x48\x8B\x81\xD8\x00\x00\x00\x48\x8B\x89\xE0\x00\x00\x00\x48\x39\xC8\x0F\x84";
    const STEP: &[u8] = b"\x48\x05\xF0\x00\x00\x00\x48\x39\xC8\x0F\x84";
    const VERTICES: &[u8] = b"\x4C\x8B\x40\x30\x4C\x8B\x48\x38\x4D\x39\xC8";
    let [site] = image.find_code(PARTS)[..] else { return None };
    let call = site + PARTS.len() as u32;
    let to = i32::from_le_bytes(image.bytes(call, 4)?.try_into().ok()?);
    let part = image.bytes(call.checked_add(4)?.checked_add_signed(to)?, 0x120)?;
    let has = |what: &[u8]| part.windows(what.len()).any(|w| w == what);
    // Cuatro vértices por vuelta, de 20 bytes cada uno.
    (part.starts_with(CUBES) && has(STEP) && has(VERTICES) && has(b"\x49\x83\xC0\x50\x4D\x39\xC8")).then_some(())?;
    Some(image.function(site)?.start)
}

/// `query.is_item_equipped` mira las manos y `query.armor_damage_slot`, la
/// etiqueta «Damage» de una pieza: de ahí salen las funciones que hacen falta.
fn find_hands(image: &Image) -> Option<Hands> {
    let (_, call) = query_slot(image, "query.is_item_equipped")?;
    let f = image.function(call)?;
    let code = image.instructions(&f);
    let (mut carried, mut both, mut slot, mut after) = (None, None, None, false);
    for (rva, ins, bytes) in &code {
        let Some(m) = ins.modrm else {
            // Tras `add rcx,8`, la primera llamada da las dos manos.
            if after && both.is_none() && ins.is_call_rel() {
                both = scan::target(*rva, ins, bytes);
            }
            continue;
        };
        let load = ins.map == 0 && ins.opcode == 0x8B;
        // mov r,[r+x] sobre la tabla del jugador.
        if carried.is_none() && load && m >> 6 == 2 && m & 7 != 4 {
            carried = bytes[ins.len - 4..].try_into().ok().map(u32::from_le_bytes).filter(|v| v % 8 == 0 && *v < 0x2000);
        }
        if ins.map == 0 && ins.opcode == 0x83 && m == 0xC1 && bytes[ins.len - 1] == 8 {
            after = true;
        }
        if both.is_some() && slot.is_none() && load && m >> 6 == 1 && m & 7 != 4 {
            slot = Some(u32::from(bytes[ins.len - 1])).filter(|v| v % 8 == 0);
        }
    }
    let (_, damage) = query_slot(image, "query.armor_damage_slot")?;
    let f = image.function(damage)?;
    let word = image.text("Damage")?;
    let from = *image.leas(word).iter().find(|l| f.contains(l))?;
    let mut calls = image.instructions(&f).into_iter().filter(|(rva, ins, _)| *rva > from && ins.is_call_rel()).filter_map(|(rva, ins, bytes)| scan::target(rva, &ins, bytes));
    Some(Hands { carried: carried?, both: both?, slot: slot?, has: calls.next()?, number: calls.next()? })
}

/// Los objetos del suelo giran un radian por segundo: el tiempo menos 0,025, sin
/// bajar de cero, por 57,295776 grados. Nada más en el juego hace esa cuenta.
fn find_items(image: &Image) -> Option<Items> {
    const TURN: &[u8] = b"\xF3\x0F\x5F\xF8\xF3\x0F\x59\x3D";
    let number = |rva: u32, ins: &crate::hook::x86::Insn, bytes: &[u8]| -> Option<f32> { Some(f32::from_le_bytes(image.bytes(scan::rip_target(rva, ins, bytes)?, 4)?.try_into().ok()?)) };
    let is = |v: Option<f32>, wanted: f32| v.is_some_and(|v| (v - wanted).abs() < 1e-5);
    // Lo que apunta una instrucción suelta de ocho bytes acabada en su distancia.
    let near = |at: u32| -> Option<f32> {
        let b = image.bytes(at, 8)?;
        let to = (at + 8).wrapping_add_signed(i32::from_le_bytes(b[4..].try_into().ok()?));
        Some(f32::from_le_bytes(image.bytes(to, 4)?.try_into().ok()?))
    };
    let sites: Vec<u32> = image.find_code(TURN).into_iter().filter(|at| is(near(at - 8), -0.025) && is(near(at + 4), 57.295776)).collect();
    let [site] = sites[..] else { return None };
    let f = image.function(site)?;
    let code = image.instructions(&f);
    let here = code.iter().position(|c| c.0 == site)?;
    let long = |ins: &crate::hook::x86::Insn, bytes: &[u8]| bytes[ins.len - 4..].try_into().ok().map(u32::from_le_bytes);
    // movaps xmm2,xmm7 y la llamada.
    let turn = (here..(here + 24).min(code.len())).find(|i| code[*i].1.is_call_rel() && code[here..*i].iter().any(|c| c.2 == b"\x0F\x28\xD7"))?;
    let (mut bob, mut seed, mut register) = (Vec::new(), None, None);
    for (rva, ins, bytes) in &code[here.saturating_sub(110)..here] {
        let Some(m) = ins.modrm.filter(|_| ins.map == 1 && bytes[0] == 0xF3) else { continue };
        // Con otro LeX cargado antes, lo que flotan ya no lo lee del juego: apunta
        // fuera de él, a lo que puso aquel.
        if ins.opcode == 0x10 && ins.len == 8 && scan::rip_target(*rva, ins, bytes).is_some_and(|to| to as usize >= image.size || is(number(*rva, ins, bytes), 0.1)) {
            bob.push(*rva);
        }
        // addss xmm0,[objeto+x]: su número al azar.
        if ins.opcode == 0x58 && m >> 6 == 2 && m & 7 != 4 {
            seed = long(ins, bytes);
            register = Some(m & 7 | if bytes[1] & 0xF0 == 0x40 { (bytes[1] & 1) << 3 } else { 0 });
        }
    }
    let register = register?;
    // mov r,[objeto+x] y enseguida sus alturas: movss xmm0,[r+4].
    let place = code[..here].windows(2).find_map(|w| {
        let ((_, a, ab), (_, b, bb)) = (&w[0], &w[1]);
        let (m, n) = (a.modrm?, b.modrm?);
        let from = m & 7 | (ab[0] & 1) << 3;
        (a.map == 0 && a.opcode == 0x8B && ab[0] & 0xF8 == 0x48 && m >> 6 == 2 && from == register && b.map == 1 && b.opcode == 0x10 && bb[0] == 0xF3 && n >> 6 == 1 && n & 7 == (m >> 3) & 7 && bb[b.len - 1] == 4).then(|| long(a, ab))?
    })?;
    // Después, mov rcx,[rbp+x] y la primera llamada que hay.
    let next = (turn + 1..code.len()).find(|i| code[*i].1.is_call_rel())?;
    let shape = code[turn + 1..next].iter().rev().find_map(|(_, ins, bytes)| (ins.map == 0 && ins.opcode == 0x8B && ins.modrm? == 0x8D).then(|| long(ins, bytes))?)? as i32;
    let solid = scan::target(code[next].0, &code[next].1, code[next].2)?;
    Some(Items { call: code[turn].0, register, bob: bob.try_into().ok()?, seed: seed?, place, shape, solid })
}

/// Tus manos vistas con tus ojos. La derecha descansa en (0,56, -0,52, -0,72), como en
/// Java: nada más en el juego junta esos tres números.
fn find_held(image: &Image) -> Option<Held> {
    // mulps xmm1,[y], entre mulps xmm2,[z] y mulps xmm0,[x].
    let same = |at: u32| -> Option<f32> {
        let to = (at + 7).wrapping_add_signed(i32::from_le_bytes(image.bytes(at + 3, 4)?.try_into().ok()?));
        let v = image.bytes(to, 16)?;
        v.chunks(4).all(|c| *c == v[..4]).then(|| f32::from_le_bytes([v[0], v[1], v[2], v[3]]))
    };
    let is = |at: u32, op: &[u8], wanted: f32| image.bytes(at, 3) == Some(op) && same(at).is_some_and(|v| (v - wanted).abs() < 1e-4);
    let sites: Vec<u32> = image.find_code(b"\x0F\x59\x0D").into_iter().filter(|y| is(*y, b"\x0F\x59\x0D", -0.52) && is(y - 7, b"\x0F\x59\x15", -0.72) && is(y + 7, b"\x0F\x59\x05", 0.56)).collect();
    let [site] = sites[..] else { return None };
    let f = image.function(site)?;
    // Dónde guarda las posturas: mov rax,[rax+28h]; mov rsi,[rax+18h]; lea r13,[rsi+40h].
    if !image.up_to(f.start, (site - f.start) as usize).windows(12).any(|w| w == b"\x48\x8B\x40\x28\x48\x8B\x70\x18\x4C\x8D\x6E\x40") {
        return None;
    }
    let calls = |f: &Range<u32>| -> Vec<(u32, u32)> { image.instructions(f).iter().filter(|c| c.1.is_call_rel()).filter_map(|(at, ins, bytes)| Some((*at, scan::target(*at, ins, bytes)?))).collect() };
    let ours = calls(&f);
    // La izquierda: si no sigue los huesos del jugador, lo dibuja él mismo. Es una
    // pregunta (`test al,al`, `jne`) que se salta justo la llamada siguiente.
    let left: Vec<[(u32, u32); 2]> = ours.iter().filter_map(|asks| {
        let after = image.bytes(asks.0 + 5, 5)?;
        let skip = usize::from(after[0] == 0x90);
        let end = (after[skip..skip + 3] == [0x84, 0xC0, 0x75]).then(|| asks.0 + 5 + skip as u32 + 4 + u32::from(after[skip + 3]))?;
        ours.iter().find(|c| c.0 > asks.0 && (c.0 + 5 == end || c.0 + 6 == end)).map(|draws| [*asks, *draws])
    }).collect();
    // La derecha lo deja en manos de otra función, que hace esas mismas dos cosas.
    let mut found = ours.iter().filter(|c| c.0 > site).filter_map(|right| {
        let inside = calls(&image.function(right.1)?);
        let has = |to: u32| inside.iter().any(|c| c.1 == to);
        left.iter().find(|[asks, draws]| has(asks.1) && has(draws.1)).map(|[_, draws]| Held { calls: [right.0, draws.0], flat: right.1, eyes: f.start })
    });
    let one = found.next()?;
    found.next().is_none().then_some(one)
}

/// Función que ejecuta una consulta de animación: se registra con su nombre y,
/// justo antes, con la tabla virtual del objeto que la envuelve.
fn query_slot(image: &Image, name: &str) -> Option<(u32, u32)> {
    let text = image.text(name)?;
    let site = *image.leas(text).first()?;
    let f = image.function(site)?;
    let mut last = None;
    for (rva, ins, bytes) in image.instructions(&f) {
        if rva == site {
            return last;
        }
        if ins.map == 0
            && ins.opcode == 0x8D
            && let Some(table) = scan::rip_target(rva, &ins, bytes)
            && table % 8 == 0
        {
            let code = |i: u32| image.pointer(table + i * 8).filter(|p| image.in_text(*p));
            // La función puede estar ya desviada por otro LeX cargado antes: la
            // tabla se reconoce por las que van delante.
            if code(0).is_some() && code(1).is_some() {
                last = Some((table + 16, code(2).unwrap_or(0)));
            }
        }
    }
    None
}

fn find_query(image: &Image) -> Option<Query> {
    let (slot, call) = query_slot(image, lex_core::channel::CARRIER)?;
    // `query.is_alive` empieza leyendo la entidad del contexto: mov rcx,[rdx+x]
    let (_, alive) = query_slot(image, "query.is_alive")?;
    let actor = image.function(alive).and_then(|f| {
        image.instructions(&f).iter().take(6).find_map(|(_, ins, bytes)| {
            let m = ins.modrm?;
            if ins.map != 0 || ins.opcode != 0x8B || m & 7 != 2 {
                return None;
            }
            match m >> 6 {
                1 => Some(u32::from(bytes[ins.len - 1])),
                2 => Some(u32::from_le_bytes(bytes[ins.len - 4..].try_into().ok()?)),
                _ => None,
            }
        })
    })?;
    Some(Query { slot, call, actor })
}

/// El marcador de debajo del nombre se guarda en cada jugador como su dato 84.
/// Quien lo pone hace `mov rcx,[jugador+x]`, `test rcx,rcx`, un salto y
/// `mov rax,[rcx]`, `mov rdx,[rax+84·8]`.
fn find_tags(image: &Image) -> Option<u32> {
    let mut set = b"\x48\x8B\x01\x48\x8B\x90".to_vec();
    set.extend((super::tags::BELOW as u32 * 8).to_le_bytes());
    let mut found = Vec::new();
    for site in image.leas(image.text("belowname")?) {
        let Some(f) = image.function(site) else { continue };
        let Some(code) = image.bytes(f.start, (f.end - f.start) as usize) else { continue };
        for at in (0..code.len().saturating_sub(set.len())).filter(|at| code[*at..].starts_with(&set)) {
            // La carga más cercana de antes que se comprueba enseguida.
            let load = (at.saturating_sub(24)..at.saturating_sub(9)).rev().find(|i| matches!(code[*i], 0x48 | 0x49) && code[i + 1] == 0x8B && code[i + 2] & 0xF8 == 0x88 && code[i + 2] != 0x8C && code[i + 7..].starts_with(b"\x48\x85\xC9"));
            found.extend(load.and_then(|i| Some(u32::from_le_bytes(code[i + 3..i + 7].try_into().ok()?))));
        }
    }
    found.dedup();
    let [at] = found[..] else { return None };
    (at % 8 == 0 && at < 0x4000).then_some(at)
}

/// Quien dibuja una criatura lleva escrito su propio nombre. Dentro ejecuta el
/// guion «initialize» y llama a quien dibuja el modelo, que es donde se compara
/// el fotograma de la última postura con el de ahora.
fn find_poses(image: &Image) -> Option<Poses> {
    let named = *image.leas(image.text("DataDrivenRenderer - render")?).first()?;
    let f = image.function(named)?;
    let code = image.instructions(&f);
    let calls = |from: usize| code[from..].iter().filter(|c| c.1.is_call_rel()).filter_map(|(rva, ins, bytes)| scan::target(*rva, ins, bytes));
    // La última vez que lo nombra: primero se hace el nombre y luego se ejecuta.
    // Hay varias copias de ese texto: se mira a cuál apunta.
    let start = |to: u32| image.bytes(to, 11) == Some(b"initialize\0");
    let site = code.iter().rposition(|(rva, ins, bytes)| ins.map == 0 && ins.opcode == 0x8D && scan::rip_target(*rva, ins, bytes).is_some_and(start))?;
    let script = calls(site).nth(1)?;
    (calls(site).filter(|c| *c == script).count() >= 3).then_some(())?;
    // mov A,[datos+x]; mov r,[A]; mov r,[r+8]; mov rcx,A
    let body = code.windows(4).find_map(|w| {
        let long = |i: usize| w[i].1.map == 0 && w[i].1.opcode == 0x8B && w[i].2[0] & 0xF8 == 0x48;
        let m: Vec<u8> = w.iter().map_while(|c| c.1.modrm).collect();
        let [a, b, c, d] = m[..] else { return None };
        let which = (a >> 3) & 7 | (w[0].2[0] & 4) << 1;
        let from = |rex: u8, m: u8| m & 7 | (rex & 1) << 3;
        let moved = match w[3].1.opcode {
            0x8B => ((d >> 3) & 7 | (w[3].2[0] & 4) << 1, from(w[3].2[0], d)),
            0x89 => (from(w[3].2[0], d), (d >> 3) & 7 | (w[3].2[0] & 4) << 1),
            _ => return None,
        };
        (long(0) && long(1) && long(2) && a >> 6 == 1 && a & 7 != 4 && b >> 6 == 0 && from(w[1].2[0], b) == which && c >> 6 == 1 && w[2].2.last() == Some(&8) && d >> 6 == 3 && moved == (1, which))
            .then(|| u32::from(w[0].2[w[0].1.len - 1]))
    })?;
    // cmp dword [r+x],2; mov r,[r+y]; lea r,[menús]; lea r,[mundo]
    let mut targets: Vec<u32> = calls(0).collect();
    targets.sort_unstable();
    targets.dedup();
    let (menu, last, frame) = targets.into_iter().filter(|t| *t != script).find_map(|t| {
        let model = image.function(t)?;
        image.instructions(&model).windows(4).find_map(|w| {
            let far = |i: usize| -> Option<u32> { Some(u32::from_le_bytes(w[i].2.get(w[i].1.len.checked_sub(4)?..)?.try_into().ok()?)) };
            let (cmp, load) = (&w[0], &w[1]);
            let is = |i: usize, opcode: u8| w[i].1.map == 0 && w[i].1.opcode == opcode;
            let long = |i: usize| w[i].1.modrm.is_some_and(|m| m >> 6 == 2 && m & 7 != 4);
            if !(is(0, 0x83) && long(0) && (cmp.1.modrm? >> 3) & 7 == 7 && cmp.2.last() == Some(&2) && is(1, 0x8B) && long(1) && load.2[0] & 0xF8 == 0x48 && is(2, 0x8D) && is(3, 0x8D)) {
                return None;
            }
            let menu = u32::from_le_bytes(cmp.2.get(cmp.1.len - 5..cmp.1.len - 1)?.try_into().ok()?);
            let (menus, world) = (scan::rip_target(w[2].0, &w[2].1, w[2].2)?, scan::rip_target(w[3].0, &w[3].1, w[3].2)?);
            (menus == world + 8 && menu % 4 == 0 && menu < 0x1000).then_some((menu, far(1).filter(|v| v % 8 == 0 && *v < 0x1000)?, world))
        })
    })?;
    let crowd = find_crowd(image, menu, last, frame);
    Some(Poses { draw: f.start, script, body, menu, last, frame, crowd })
}

/// Lo que lee o escribe una instrucción en memoria sin índice: registro de la
/// dirección, desfase y el otro registro.
fn memory(ins: &x86::Insn, bytes: &[u8]) -> Option<(u8, u32, u8)> {
    let m = ins.modrm?;
    let rex = if ins.start > 0 && bytes[ins.start - 1] & 0xF0 == 0x40 { bytes[ins.start - 1] } else { 0 };
    let (mode, rm) = (m >> 6, m & 7);
    if mode == 3 || rm == 4 || (mode == 0 && rm == 5) {
        return None;
    }
    // Tras el código y el modrm; las de dos bytes llevan uno más.
    let at = ins.start + if ins.map == 0 { 2 } else { 3 };
    let by = match mode {
        0 => 0,
        1 => i32::from(*bytes.get(at)? as i8) as u32,
        _ => u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?),
    };
    Some((rm | (rex & 1) << 3, by, (m >> 3) & 7 | (rex & 4) << 1))
}

/// Quien dibuja a muchos de una vez es la única función que planea y mira por
/// qué fotograma va el mundo.
fn find_crowd(image: &Image, menu: u32, last: u32, frame: u32) -> Option<Crowd> {
    let long = |i: &x86::Insn, b: &[u8], opcode: u8| i.map == 0 && i.opcode == opcode && i.start > 0 && b[i.start - 1] & 0xF8 == 0x48;
    let f = image.leas(image.text("variable.gliding_speed_value")?).into_iter().filter_map(|at| image.function(at)).find(|f| f.end - f.start > 0x8000)?;
    let code = image.instructions(&f);
    let load = |i: usize| code.get(i).filter(|c| long(&c.1, c.2, 0x8B)).and_then(|c| memory(&c.1, c.2));
    // La lista: lo primero que lee de lo que recibe (rcx). Va de 24 en 24 bytes:
    // para contarlos multiplica por el inverso de tres.
    let list = (0..60).filter_map(load).find(|l| l.0 == 1)?.1;
    let third = |c: &&(u32, x86::Insn, &[u8])| c.1.map == 0 && c.1.opcode & 0xF8 == 0xB8 && c.2.ends_with(&0xAAAA_AAAA_AAAA_AAABu64.to_le_bytes());
    code[..60].iter().find(third)?;
    // cmp dword [r+menú],2: aquí empieza con cada uno, y `r` es lo que se anima.
    let (at, body) = code.iter().enumerate().find_map(|(i, c)| {
        let m = (c.1.map == 0 && c.1.opcode == 0x83 && c.2.last() == Some(&2)).then(|| memory(&c.1, c.2))??;
        (m.1 == menu && m.2 & 7 == 7 && load(i - 1).is_some_and(|l| l.0 == m.0 && l.1 == last)).then_some((i, m.0))
    })?;
    // Sale de una función de la tabla de la criatura: mov rax,[rax+x]… mov r,rax
    let from = (at.saturating_sub(400)..at).rev().find(|&i| {
        let c = &code[i];
        let m = c.1.modrm.unwrap_or(0);
        let rex = c.2[0];
        m >> 6 == 3 && ((long(&c.1, c.2, 0x89) && (m >> 3) & 7 == 0 && rex & 4 == 0 && m & 7 | (rex & 1) << 3 == body) || (long(&c.1, c.2, 0x8B) && m & 7 == 0 && rex & 1 == 0 && (m >> 3) & 7 | (rex & 4) << 1 == body))
    })?;
    let table = (from.saturating_sub(8)..from).rev().filter_map(load).find(|l| l.1 >= 0x100)?.1;
    // Lo que reciben los guiones: lea r,[rax+x].
    let given = code[from..at].iter().filter(|c| long(&c.1, c.2, 0x8D)).filter_map(|c| memory(&c.1, c.2)).find(|l| l.0 == 0)?.1;
    // Lo siguiente es ver si está cerca: mov rdx,[cámara+x]; add rdx,y; call
    let near = (from..from + 14).find(|&i| code[i].1.is_call_rel())?;
    let eye = (from..near).find_map(|i| load(i).filter(|l| l.2 == 2))?.1;
    let more = (from..near).find_map(|i| {
        let c = &code[i];
        (long(&c.1, c.2, 0x83) && c.1.modrm == Some(0xC2)).then(|| u32::from(c.2[c.1.len - 1]))
    })?;
    // Ahí dentro, la caja de la criatura: mov r,[criatura+x]; movss xmm,[r+0Ch]
    let close = image.instructions(&image.function(scan::target(code[near].0, &code[near].1, code[near].2)?)?);
    let bounds = close.windows(2).find_map(|w| {
        let a = long(&w[0].1, w[0].2, 0x8B).then(|| memory(&w[0].1, w[0].2))??;
        let b = (w[1].1.map == 1 && w[1].1.opcode == 0x10).then(|| memory(&w[1].1, w[1].2))??;
        (a.2 == b.0 && b.1 == 0xC && a.1 >= 0x40).then_some(a.1)
    })?;
    // El guion de antes es la última llamada de la vuelta: lo que da no se usa.
    let call = |i: usize| code[i].1.is_call_rel().then(|| scan::target(code[i].0, &code[i].1, code[i].2))?;
    let runs = (from..at).filter_map(call).collect::<Vec<_>>();
    let before = (at..at + 200).find(|&i| {
        let next = &code[i + 1 + usize::from(code[i + 1].1.opcode == 0x90 && code[i + 1].1.map == 0)];
        call(i).is_some_and(|c| runs.contains(&c)) && next.1.map == 0 && matches!(next.1.opcode, 0xE9 | 0xEB) && scan::target(next.0, &next.1, next.2).is_some_and(|t| t < code[at].0)
    })?;
    // Y la postura, la función que se da por su dirección y mira el fotograma.
    let pose = code.iter().filter(|c| long(&c.1, c.2, 0x8D)).filter_map(|c| scan::rip_target(c.0, &c.1, c.2)).filter(|t| image.in_text(*t)).find(|t| {
        image.function(*t).is_some_and(|g| {
            let g = image.instructions(&g);
            g[0].0 == *t && [frame, frame + 8].iter().all(|w| g.iter().any(|c| scan::rip_target(c.0, &c.1, c.2) == Some(*w))) && g.iter().any(|c| memory(&c.1, c.2).is_some_and(|m| m.1 == last))
        })
    })?;
    Some(Crowd { draw: f.start, list, body: table, pose, before: code[before].0, given, bounds, camera: [eye, more] })
}

/// Atacar a alguien, en la tabla de cada modo de juego, es `mov r9,r8`,
/// `mov r8b,1` y un salto a quien lo hace: ahí se prepara el aviso al servidor, que
/// es del tipo 3 (usar algo sobre una criatura).
fn find_attack(image: &Image) -> Option<u32> {
    const JUMP: &[u8] = b"\x41\xB0\x01\xE9";
    let mut found: Vec<u32> = Vec::new();
    for at in image.find_code(JUMP) {
        let before = image.bytes(at.saturating_sub(0x1C), 0x1C)?;
        if !before.windows(3).any(|w| matches!(w, b"\x4D\x89\xC1" | b"\x4D\x8B\xC8")) {
            continue;
        }
        let end = at + 8;
        let to = end.wrapping_add_signed(i32::from_le_bytes(image.bytes(end - 4, 4)?.try_into().ok()?));
        // mov dword [r+8],3
        let kind = |w: &[u8]| w[0] == 0xC7 && w[1] & 0xF8 == 0x40 && w[2] == 8 && w[3..] == [3, 0, 0, 0];
        if image.in_text(to) && image.up_to(to, 0x200).windows(7).any(kind) {
            found.push(to);
        }
    }
    found.dedup();
    let [one] = found[..] else { return None };
    Some(one)
}

/// El motor de sonido, cuando se le pide uno. No deja que el mismo suene dos veces a la
/// vez en el mismo sitio, y para eso apunta cada uno con esta huella; y es la única que
/// con ella empieza preparando un «no» (−1) y mirando si el motor está apagado.
fn find_sound(image: &Image) -> Option<u32> {
    let print = 0xCBF2_9CE4_8422_2325_u64.to_le_bytes();
    let mut found: Vec<u32> = image
        .find_code(&print)
        .into_iter()
        .filter_map(|at| {
            let start = image.function(at)?.start;
            let head = image.up_to(start, 0x40);
            let no = head.windows(7).position(|w| w[0] & 0xFE == 0x48 && w[1] == 0xC7 && w[2] & 0xF8 == 0xC0 && w[3..] == [0xFF; 4])?;
            // cmp byte [motor+x],0
            head[no + 7..].windows(7).take(13).any(|w| w[0] == 0x80 && w[1] & 0xF8 == 0xB8 && w[4..] == [0; 3]).then_some(start)
        })
        .collect();
    found.dedup();
    let [one] = found[..] else { return None };
    Some(one)
}

/// Quien dibuja el borde del bloque apunta veinticuatro puntos (los dos de cada
/// arista) o doce cuadrados, según los gráficos, y lo pinta de negro de una vez.
fn find_outline(image: &Image) -> Option<Outline> {
    // mov byte [color+10h],1 ; mov byte [rbp+x],0 ; add rsi,material
    const INK: &[u8] = b"\x0F\x11\x00\xC6\x40\x10\x01\xC6\x85";
    let number = |b: &[u8]| Some(u32::from_le_bytes(b.get(..4)?.try_into().ok()?));
    let mut found = Vec::new();
    for at in image.find_code(INK) {
        let Some(f) = image.function(at).filter(|f| f.end - f.start < 0x2000) else { continue };
        let code = image.instructions(&f);
        let calls: Vec<(u32, u32)> = code.iter().filter(|(_, i, _)| i.is_call_rel()).filter_map(|(rva, i, b)| Some((*rva, scan::target(*rva, i, b)?))).collect();
        let times = |n: usize| calls.iter().map(|c| c.1).find(|to| calls.iter().filter(|c| c.1 == *to).count() == n);
        let (Some(vertex), Some(_)) = (times(24), times(12)) else { continue };
        let Some(draw) = calls.iter().map(|c| c.0).find(|c| *c > at) else { continue };
        let bytes = image.up_to(f.start, (f.end - f.start) as usize);
        let after = |shape: &[u8]| bytes.windows(shape.len()).position(|w| w == shape).map(|p| &bytes[p + shape.len()..]);
        // mov rax,[pantalla+color] ; movups xmm0,[negro]
        let ink = image.bytes(at - 11, 7)?;
        if ink[..2] != [0x48, 0x8B] || ink[4..] != [0x0F, 0x10, 0x05] {
            continue;
        }
        // movsd xmm0,[rsi+cámara] ; xorps
        let camera = bytes.windows(10).find(|w| w[..4] == [0xF2, 0x0F, 0x10, 0x86] && w[8..] == [0x0F, 0x57]).and_then(|w| number(&w[4..]));
        // mov rax,[r14+x] ; movss xmm0,[rax+z] ; movsd xmm2,[rax+x]
        let eyes = bytes.windows(17).find(|w| w[..3] == [0x49, 0x8B, 0x86] && w[7..11] == [0xF3, 0x0F, 0x10, 0x40] && w[12..16] == [0xF2, 0x0F, 0x10, 0x50] && w[11] == w[16] + 8);
        // Aquí dentro está escrito lo mismo que hace quien empieza un dibujo:
        // mov byte [puntos+8],líneas ; mov byte [puntos+x],0 ; mov word [puntos+y],1
        let start = after(b"\xC6\x43\x08\x04\xC6\x83").filter(|b| b.len() > 14 && b[4..8] == [0, 0x66, 0xC7, 0x83] && b[12..14] == [1, 0]);
        let (Some(camera), Some(eyes), Some(start)) = (camera, eyes, start) else { continue };
        let shape = [&[0x88, 0x5E, 0x08, 0xC6, 0x86][..], &start[..4], &[0, 0xC6, 0x86], &start[8..12], &[1]].concat();
        let [begin] = image.find_code(&shape)[..] else { continue };
        found.push(Outline { make: f.start, draw, begin: image.function(begin)?.start, vertex, color: u32::from(ink[3]), camera, eyes: [number(&eyes[3..])?, u32::from(eyes[16])] });
    }
    let [one] = &found[..] else { return None };
    Some(one.clone())
}

/// `query.get_name` responde con la huella que guarda la entidad:
/// `mov rax,[rdx+entidad]`, `test`, `je`, `mov rcx,[rax+x]`.
fn find_name(image: &Image) -> Option<u32> {
    let (_, call) = query_slot(image, "query.get_name")?;
    image.instructions(&(call..call + 0x20)).iter().take(5).find_map(|(_, ins, bytes)| {
        let m = ins.modrm?;
        (ins.map == 0 && ins.opcode == 0x8B && m >> 6 == 2 && m & 7 == 0).then(|| u32::from_le_bytes(bytes[ins.len - 4..].try_into().unwrap_or_default()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Se ejecuta contra el Minecraft instalado; sin él, no comprueba nada.
    #[test]
    fn encuentra_las_funciones_del_juego_instalado() {
        let Some(path) = ["C", "D", "E", "F"].iter().map(|d| format!("{d}:/XboxGames/Minecraft for Windows/Content/Minecraft.Windows.exe")).find(|p| Path::new(p).exists()) else {
            return;
        };
        let bytes = std::fs::read(path).unwrap();
        let image = Image::from_file(&bytes).unwrap();
        let start = std::time::Instant::now();
        let found = Offsets::find(&image);
        println!("{found:#X?} en {:?}", start.elapsed());
        println!("{}", serde_json::to_string(&found).unwrap());
        assert!(found.packs.is_some(), "no se encontró la lista de paquetes");
        assert!(found.query.is_some(), "no se encontró el canal de animación");
        assert!(found.name.is_some(), "no se encontró el nombre de los jugadores");
        assert!(found.bounds.is_some(), "no se encontró la medida de los modelos");
        assert!(found.hands.is_some(), "no se encontró lo que llevas en las manos");
        assert!(found.items.is_some(), "no se encontró el giro de los objetos del suelo");
        assert!(found.held.is_some(), "no se encontró lo que llevas en la mano con tus ojos");
        assert!(found.tags.is_some(), "no se encontró lo que va escrito sobre los jugadores");
        assert!(found.poses.is_some(), "no se encontró la postura de las criaturas");
        assert!(found.poses.as_ref().is_some_and(|p| p.crowd.is_some()), "no se encontró cómo se dibuja a muchos de una vez");
        assert!(found.attack.is_some(), "no se encontró con qué ataca un jugador");
        assert!(found.sound.is_some(), "no se encontró por dónde pasan los sonidos");
        assert!(found.outline.is_some(), "no se encontró el borde del bloque");
        assert!(found.complete());

        // Como lo deja otro LeX: lo que gira los objetos llama a otro sitio, y lo
        // que flotan se lee de fuera del juego.
        let items = found.items.clone().unwrap();
        let (text, _) = image.section(".text").unwrap();
        let mut changed = bytes.clone();
        for at in [items.call + 1, items.bob[0] + 4, items.bob[1] + 4] {
            let at = (at - text) as usize + image.section(".text").unwrap().1.as_ptr() as usize - bytes.as_ptr() as usize;
            changed[at..at + 4].copy_from_slice(&0x5000_0000i32.to_le_bytes());
        }
        assert_eq!(find_items(&Image::from_file(&changed).unwrap()), Some(items));

        // Lo que falta se completa con lo que haya, también dentro de las posturas.
        let mut half = found.clone();
        (half.items, half.poses.as_mut().unwrap().crowd) = (None, None);
        assert_eq!(half.missing(), [ITEMS, "ahorro con mucha gente"]);
        half.fill(found.clone());
        assert_eq!(half, found);
    }
}
