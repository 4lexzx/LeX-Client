//! Direcciones del juego que usa el cliente. En el celular el programa es otro, así que
//! se buscan con sus propias reglas: por los textos que usa cada función y por la forma
//! de su código. Lo encontrado se guarda, y solo se repite cuando cambia el juego.

use std::ops::Range;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::hook::scan::{Image, arm};
use crate::input::motion::{NAME, TAKES};

/// Sube cuando cambia la forma de buscar, para descartar lo guardado.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
const REVISION: u32 = 4;

pub const ITEMS: &str = "los objetos del suelo";

/// Lo que no se encontró en esta versión del juego, para decirlo en «Estado».
pub static LOST: OnceLock<Vec<&'static str>> = OnceLock::new();

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Offsets {
    revision: u32,
    stamp: u64,
    pub packs: Option<Packs>,
    pub query: Option<Query>,
    /// Desfase, dentro de un jugador, de la huella de su nombre.
    pub name: Option<u32>,
    pub hands: Option<Hands>,
    /// Desfase, dentro de un jugador, de los datos que manda el servidor.
    pub tags: Option<u32>,
    /// En qué tablas está la función con la que un jugador ataca a alguien.
    pub attack: Vec<u32>,
    /// En la tabla del motor de sonido, por donde pasa todo lo que suena.
    pub sound: Option<u32>,
    pub options: Option<Options>,
    /// En qué tabla está la función que dice cuánto abarca la vista.
    pub view: Option<u32>,
    /// Dónde está apuntada la función que recibe lo que hace el ratón.
    pub motion: Option<u32>,
    pub measure: Option<Measure>,
}

/// Cómo mide el juego los modelos de los paquetes mientras los arma.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Measure {
    /// En la tabla de esos modelos, quien los mide.
    pub slot: u32,
    /// Quien mide una pieza.
    pub piece: u32,
    /// Desfase, en un modelo, de la lista de sus piezas.
    pub pieces: u32,
}

/// En la tabla del objeto que guarda las opciones del juego.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Options {
    /// Por donde pasa cada opción cuando se crea.
    pub register: u32,
    /// Quien dice cuánto se gira.
    pub sensitivity: Option<u32>,
    /// Desfase, en la ficha de una opción, de otra que manda sobre ella.
    pub over: u32,
}

/// Cómo se llega a lo que llevas en las manos y a su desgaste.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hands {
    /// En la tabla del jugador: lo que lleva en la mano principal.
    pub carried: u32,
    /// Función que da sus dos manos y, en la tabla de eso, la de cada una.
    pub both: u32,
    pub slot: u32,
    /// Lo gastado que está un objeto.
    pub damage: u32,
}

/// Quien junta los paquetes del servidor con los globales.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Packs {
    pub compose: u32,
    /// Desfase del aviso «se permiten los paquetes del jugador».
    pub allow: u32,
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

/// Los textos por los que se empieza a buscar. Todos de una pasada: el programa ocupa
/// cientos de megas.
const TEXTS: [&str; 9] = ["query.approx_eq", "query.is_alive", "query.get_name", "query.is_item_equipped", "query.armor_damage_slot", "belowname", "/temp_sounds/", "gfx_field_of_view", "ctrl_sensitivity2"];

impl Offsets {
    pub fn missing(&self) -> Vec<&'static str> {
        [
            (self.packs.is_none(), "la prioridad sobre los servidores"),
            (self.query.is_none(), "la conexión con el paquete de LeX"),
            (self.name.is_none(), "los nombres de los jugadores"),
            (self.hands.is_none(), "lo que llevas en las manos"),
            (self.tags.is_none(), "la vida que escriben los servidores"),
            (self.attack.is_empty(), "los golpes al instante"),
            (self.sound.is_none(), "quitar el sonido normal de los golpes"),
            (self.options.is_none(), "las opciones del juego"),
            (self.view.is_none(), "el ángulo de la vista"),
            (self.motion.is_none(), "el ratón"),
            (self.measure.is_none(), "cargar antes los modelos"),
        ]
        .into_iter()
        .filter_map(|(lost, what)| lost.then_some(what))
        .collect()
    }

    /// Lo busca todo en el programa.
    pub fn search(image: &Image) -> Offsets {
        let texts = TEXTS.map(|t| image.texts(t));
        let mut uses = image.uses(&texts.concat()).into_iter();
        let [equal, alive, name, equipped, wear, below, sounds, wide, turn] = texts.map(|t| uses.by_ref().take(t.len()).flatten().collect::<Vec<u32>>());
        let [equal, alive, name, equipped, wear] = [equal, alive, name, equipped, wear].map(|at| query(image, &at));
        // Todas las que preguntan por alguien lo leen del mismo sitio.
        let actor = |q: Option<(u32, u32)>| arm::memory(image.u32(q?.1)?).filter(|m| m.load && m.size == 8 && m.base == 1 && m.by > 0).map(|m| m.by as u32);
        let actor = actor(alive).filter(|a| actor(name) == Some(*a));
        Offsets {
            packs: packs(image),
            query: equal.zip(actor).map(|((slot, call), actor)| Query { slot, call, actor }),
            name: name.and_then(|q| of_the_name(image, q.1)),
            hands: equipped.zip(wear).and_then(|(e, w)| hands(image, e.1, w.1)),
            tags: tags(image, &below),
            attack: attack(image),
            sound: sound(image, &sounds),
            options: options(image, &wide, &turn),
            view: view(image, &wide),
            motion: motion(image),
            measure: measure(image),
            ..Default::default()
        }
    }

    /// Lo guardado si es de este mismo juego; si no, se busca y se guarda.
    #[cfg(target_os = "android")]
    pub fn find(game: &super::memory::Image, dir: &std::path::Path) -> Offsets {
        let file = dir.join("direcciones.json");
        let saved = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice::<Offsets>(&b).ok());
        if let Some(saved) = saved.filter(|o| (o.revision, o.stamp) == (REVISION, game.stamp) && o.missing().is_empty()) {
            return saved;
        }
        // Un trozo cambiado a mitad parte la memoria en varios: seguidos, son el mismo.
        let mut readable: Vec<Range<usize>> = Vec::new();
        for r in super::memory::regions().into_iter().filter(|r| r.readable && r.at.end > game.base && r.at.start < game.base + game.size) {
            match readable.last_mut() {
                Some(last) if last.end == r.at.start => last.end = r.at.end,
                _ => readable.push(r.at),
            }
        }
        let Some(image) = (unsafe { Image::new(game.base, &readable) }) else { return Offsets::default() };
        let new = Offsets { revision: REVISION, stamp: game.stamp, ..Offsets::search(&image) };
        if let Ok(text) = serde_json::to_vec_pretty(&new) {
            _ = std::fs::write(file, text);
        }
        new
    }
}

/// Las llamadas que hace un trozo de código: desde dónde y a qué función.
fn calls(image: &Image, f: &Range<u32>) -> Vec<(u32, u32)> {
    image.code(f.clone()).iter().enumerate().filter_map(|(i, w)| Some((f.start + i as u32 * 4, arm::call(*w, f.start + i as u32 * 4)?))).collect()
}

/// El código de una función corta.
fn short(image: &Image, at: u32, most: usize) -> &[u32] {
    image.function(at).filter(|f| f.start == at).map(|f| image.code(f)).filter(|c| c.len() <= most).unwrap_or_default()
}

/// Cada consulta se apunta con su nombre y, justo antes, la tabla de la función que la
/// contesta: lo último preparado que son siete punteros a código. Devuelve dónde está
/// guardada la que contesta, y cuál es.
fn query(image: &Image, uses: &[u32]) -> Option<(u32, u32)> {
    const PARTS: u32 = 7;
    uses.iter().find_map(|at| {
        let before = image.function(*at)?.start..*at;
        let code = |t: u32| (0..PARTS).all(|i| image.pointer(t.wrapping_add(i * 8)).is_some_and(|p| image.in_code(p)));
        let table = image.notes(&before).into_iter().rev().map(|n| n.2).find(|t| t % 8 == 0 && code(*t))?;
        let slot = table + (PARTS - 1) * 8;
        Some((slot, image.pointer(slot)?))
    })
}

/// `query.get_name` pregunta la huella del nombre a una función que solo la lee.
fn of_the_name(image: &Image, answer: u32) -> Option<u32> {
    let f = image.function(answer)?;
    calls(image, &f).into_iter().find_map(|(_, to)| match short(image, to, 2) {
        [read, end] if arm::is_return(*end) => arm::memory(*read).filter(|m| m.load && m.size == 8 && (m.value, m.base) == (0, 0) && m.by > 0).map(|m| m.by as u32),
        _ => None,
    })
}

/// `query.is_item_equipped` mira las dos manos; `query.armor_damage_slot`, lo gastada
/// que está una pieza, y sirve igual para lo que llevas en ellas.
fn hands(image: &Image, equipped: u32, wear: u32) -> Option<Hands> {
    let f = image.function(equipped)?;
    let code = image.code(f.clone());
    // La principal: la primera función que llama de la tabla del jugador.
    let (call, by) = code.iter().enumerate().find_map(|(i, w)| Some((i, arm::call_by(*w)?)))?;
    let carried = code[..call].iter().rev().filter_map(|w| arm::memory(*w)).find(|m| m.load && !m.float && m.value == by).filter(|m| m.size == 8 && m.by > 0)?.by as u32;
    // La otra: `add x0,x0,#8`, las dos manos y, de su tabla, la número uno.
    let (both, slot) = calls(image, &f).into_iter().find_map(|(_, to)| {
        let code = short(image, to, 12);
        code.iter().any(|w| arm::add(*w) == Some((0, 0, 8))).then_some(())?;
        code.iter().any(|w| arm::number(*w) == Some((1, 1))).then_some(())?;
        let by = arm::jump_by(*code.last()?)?;
        let slot = code.iter().filter_map(|w| arm::memory(*w)).find(|m| m.load && m.size == 8 && m.value == by && m.by > 0)?.by as u32;
        Some((calls(image, &(to..to + code.len() as u32 * 4)).first()?.1, slot))
    })?;
    // El desgaste lo dice una función que busca la etiqueta «Damage».
    let f = image.function(wear)?;
    let damage = calls(image, &f).into_iter().map(|c| c.1).find(|to| image.function(*to).is_some_and(|f| f.start == *to && image.notes(&f).iter().any(|n| image.bytes(n.2, 7) == Some(b"Damage\0"))))?;
    Some(Hands { carried, both, slot, damage })
}

/// El marcador de debajo del nombre es el dato 84 de los que manda el servidor: quien
/// lo cambia va primero a donde están todos.
fn tags(image: &Image, uses: &[u32]) -> Option<u32> {
    let mut seen: Vec<u32> = uses.iter().filter_map(|at| image.function(*at)).flat_map(|f| calls(image, &f)).map(|c| c.1).collect();
    seen.sort_unstable();
    seen.dedup();
    let mut found: Vec<u32> = seen
        .into_iter()
        .filter_map(|to| {
            let code = short(image, to, 24);
            code.iter().any(|w| arm::number(*w) == Some((1, 84))).then_some(())?;
            code.iter().find_map(|w| arm::add(*w).filter(|a| (a.0, a.1) == (0, 0) && a.2 >= 0x40)).map(|a| a.2)
        })
        .collect();
    found.dedup();
    if let [one] = found[..] { Some(one) } else { None }
}

/// Atacar está en dos tablas, la de cualquier modo de juego y la de supervivencia. Las
/// dos entradas añaden un «sí» y saltan a la misma función, que empieza preguntando algo
/// a quien ataca y prepara un aviso con el número 3.
fn attack(image: &Image) -> Vec<u32> {
    // mov x3, x2 · mov w2, #1 · b ataque
    let entries = image.find(&[(0xAA02_03E3, u32::MAX), (0x5280_0022, u32::MAX), (0x1400_0000, 0xFC00_0000)]);
    let mut all: Vec<u32> = entries.iter().filter_map(|at| arm::jump(image.u32(at + 8)?, at + 8)).collect();
    all.sort_unstable();
    all.dedup();
    all.retain(|to| {
        let Some(f) = image.function(*to).filter(|f| f.start == *to && f.end - f.start > 0x200) else { return false };
        let code = &image.code(f)[..64];
        let owner = code.iter().take(20).any(|w| arm::memory(*w).is_some_and(|m| m.load && (m.value, m.base, m.size, m.by) == (0, 0, 8, 8)));
        let three = code.windows(8).any(|w| arm::number(w[0]).is_some_and(|(r, n)| n == 3 && w[1..].iter().any(|w| arm::memory(*w).is_some_and(|m| !m.load && !m.float && (m.value, m.size, m.by) == (r, 4, 8)))));
        owner && three
    });
    let [attack] = all[..] else { return Vec::new() };
    let entries: Vec<u32> = image.callers(attack).into_iter().filter(|at| image.u32(*at).is_some_and(|w| arm::jump(w, *at).is_some())).filter_map(|at| Some(image.function(at)?.start)).collect();
    let mut slots = image.pointers(&entries).concat();
    slots.sort_unstable();
    slots
}

/// El motor de sonido es quien usa la carpeta «/temp_sounds/». En su tabla, la función
/// que hace sonar algo: si está apagado contesta −1, y mira el volumen de lo que se pide.
fn sound(image: &Image, uses: &[u32]) -> Option<u32> {
    const PLAY: u32 = 0x18;
    let plays = |at: u32| {
        let Some(f) = image.function(at).filter(|f| f.start == at) else { return false };
        let code: Vec<u32> = image.code(f).iter().copied().take(48).collect();
        let has = |what: &dyn Fn(arm::Memory) -> bool| code.iter().filter_map(|w| arm::memory(*w)).any(what);
        // mov x0, #-1
        code.contains(&0x9280_0000) && has(&|m| m.load && m.size == 1 && m.base == 0 && m.by >= 0x100) && has(&|m| m.load && m.float && m.size == 4 && m.by == 0x24)
    };
    uses.iter().filter_map(|at| image.function(*at)).find_map(|f| image.notes(&f).into_iter().map(|n| n.2.wrapping_add(PLAY)).find(|slot| slot % 8 == 0 && image.pointer(*slot).is_some_and(plays)))
}

/// El número de una opción: con él se crea, justo después de escribir su nombre.
fn number_of(image: &Image, uses: &[u32]) -> Option<u32> {
    let [at] = uses[..] else { return None };
    image.code(at..at + 4 * 32).iter().filter_map(|w| arm::number(*w)).find(|n| n.0 == 1).map(|n| n.1)
}

/// De las llamadas por tabla que hace una función, el puesto que más usa, sin contar los
/// que destruyen objetos.
fn busiest(image: &Image, f: &Range<u32>) -> Option<u32> {
    let mut from = [None::<u32>; 32];
    let mut times: std::collections::BTreeMap<u32, u32> = Default::default();
    for w in image.code(f.clone()) {
        if let Some(by) = arm::call_by(*w) {
            if let Some(slot) = from[by as usize].filter(|s| *s >= 0x18) {
                *times.entry(slot).or_default() += 1;
            }
        } else if let Some(m) = arm::memory(*w).filter(|m| m.load && !m.float) {
            from[m.value as usize] = (m.size == 8 && m.by >= 0).then_some(m.by as u32);
        }
    }
    times.into_iter().max_by_key(|t| t.1).filter(|t| t.1 > 20).map(|t| t.0)
}

/// La tabla que una función le deja puesta al objeto que prepara: la última, que las de
/// antes son las de sus clases de base.
fn table_put(image: &Image, maker: &Range<u32>) -> Option<u32> {
    let code = image.code(maker.clone());
    let own = code.iter().take(16).filter_map(|w| arm::copy(*w)).find(|c| c.1 == 0)?.0;
    let notes = image.notes(maker);
    let put = |(i, w): (usize, &u32)| {
        let m = arm::memory(*w).filter(|m| !m.load && !m.float && (m.size, m.base, m.by) == (8, own, 0))?;
        notes.iter().rev().find(|n| n.0 < maker.start + i as u32 * 4 && n.1 == m.value).map(|n| n.2)
    };
    code.iter().enumerate().filter_map(put).last()
}

/// Todas las opciones se crean en la función que usa sus nombres, y cada una se apunta por
/// el mismo puesto de una tabla: la que tiene el objeto cuando la llaman.
fn options(image: &Image, wide: &[u32], turn: &[u32]) -> Option<Options> {
    let all = image.function(*wide.first()?)?;
    let slot = busiest(image, &all)?;
    let [caller] = image.callers(all.start)[..] else { return None };
    let table = table_put(image, &image.function(caller)?)?;
    let code = |at: u32| image.pointer(at).filter(|p| image.in_code(*p));
    code(table + slot)?;
    // La sensibilidad: en la misma tabla, una función corta que pide esa opción y acaba
    // saltando a quien la lee. La que la cambia, al lado, recibe además un decimal.
    let sensitivity = number_of(image, turn).and_then(|id| {
        (0..0x60).map(|i| table + i * 8).take_while(|at| code(*at).is_some() || *at < table + slot).find(|at| {
            let code = code(*at).map_or(&[][..], |f| short(image, f, 16));
            code.iter().any(|w| arm::number(*w) == Some((1, id))) && !code.iter().any(|w| w >> 24 == 0x1E) && code.last().is_some_and(|w| arm::jump(*w, 0).is_some())
        })
    });
    // Quien lee una opción mira primero si otra manda sobre ella:
    // ldr x9,[x0,#8] · mov x8,x0 · ldr x0,[x9,#otra] · cbnz x0, al principio
    let mut over: Vec<u32> = image
        .find(&[(0xF940_0409, u32::MAX), (0xAA00_03E8, u32::MAX), (0xF940_0120, 0xFFC0_03FF), (0xB5FF_FFA0, u32::MAX)])
        .into_iter()
        .filter_map(|at| Some(arm::memory(image.u32(at + 8)?)?.by as u32))
        .collect();
    over.dedup();
    let [over] = over[..] else { return None };
    Some(Options { register: table + slot, sensitivity, over })
}

/// El ángulo lo calcula una función que pide el campo de visión y conoce los 70° de la mano
/// y los 60° de debajo del agua. La cámara lo pregunta por una tabla, con los cambios al
/// correr incluidos: es la que le pasa un «sí».
fn view(image: &Image, wide: &[u32]) -> Option<u32> {
    let id = number_of(image, wide)?;
    let mut asks: Vec<Range<u32>> = image.find(&[(0x5280_0001 | id << 5, u32::MAX)]).into_iter().filter_map(|at| image.function(at)).collect();
    asks.dedup();
    asks.retain(|f| f.end - f.start < 0x800 && [0x428C_0000, 0x4270_0000].iter().all(|v| image.code(f.clone()).iter().any(|w| arm::number(*w).is_some_and(|n| n.1 == *v))));
    let [angle] = &asks[..] else { return None };
    let yes = |at: &u32| image.code(at - 12..*at).iter().any(|w| arm::number(*w) == Some((1, 1)));
    let who: Vec<u32> = image.callers(angle.start).into_iter().filter(yes).filter_map(|at| Some(image.function(at)?.start)).collect();
    if let [slot] = image.pointers(&who).concat()[..] { Some(slot) } else { None }
}

/// Android conoce cada función del juego por una tabla con su nombre, lo que recibe y dónde
/// está.
fn motion(image: &Image) -> Option<u32> {
    let [slot] = image.pointers(&image.texts(NAME)).concat()[..] else { return None };
    let takes = image.pointer(slot + 8)?;
    let same = image.bytes(takes, TAKES.len() + 1)?.strip_suffix(b"\0") == Some(TAKES.as_bytes());
    (same && image.in_code(image.pointer(slot + 16)?)).then_some(slot + 16)
}

/// Quien mide un modelo recorre sus piezas, empezando por los números más grande y más
/// pequeño que hay. Lo llama, por la tabla del modelo, quien le añade una pieza; y de
/// quienes añaden piezas, el que arma los modelos de los paquetes es con diferencia el más
/// largo y lo hace en un solo sitio, porque da vueltas.
fn measure(image: &Image) -> Option<Measure> {
    // ldp x20,x21,[x0,#piezas] · mov x19,x8 · adrp x8 · mvni v1.2s,#0x80,lsl #16 · ldr q0,[x8] · cmp x20,x21
    // str q0,[x19] · str d1,[x19,#16] · b.eq · ldr x0,[x20],#8 · mov x1,x19 · bl pieza
    let all = image.find(&[
        (0xA940_5414, 0xFFC0_7FFF),
        (0xAA08_03F3, u32::MAX),
        (0x9000_0008, 0x9F00_001F),
        (0x2F04_4401, u32::MAX),
        (0x3DC0_0100, 0xFFC0_03FF),
        (0xEB15_029F, u32::MAX),
        (0x3D80_0260, u32::MAX),
        (0xFD00_0A61, u32::MAX),
        (0x5400_0000, 0xFF00_001F),
        (0xF840_8680, u32::MAX),
        (0xAA13_03E1, u32::MAX),
        (0x9400_0000, 0xFC00_0000),
    ]);
    let [at] = all[..] else { return None };
    let measures = image.function(at)?.start;
    let pieces = (image.u32(at)? >> 15 & 0x3F) * 8;
    let piece = arm::call(image.u32(at + 44)?, at + 44)?;
    // mov x0,x19 · ldr x9,[x8,#medir] · mov x8,sp · blr x9 · ldr q0,[sp] · ldr x8,[sp,#16] · str q0,[x19,…] · str x8,[x19,…]
    let adds = image.find(&[
        (0xAA13_03E0, u32::MAX),
        (0xF940_0109, 0xFFC0_03FF),
        (0x9100_03E8, u32::MAX),
        (0xD63F_0120, u32::MAX),
        (0x3DC0_03E0, u32::MAX),
        (0xF940_0BE8, u32::MAX),
        (0x3D80_0260, 0xFFC0_03FF),
        (0xF900_0268, 0xFFC0_03FF),
    ]);
    let mut found: Vec<u32> = adds
        .into_iter()
        .filter_map(|at| {
            let by = arm::memory(image.u32(at + 4)?)?.by as u32;
            let who: Vec<Range<u32>> = image.callers(image.function(at)?.start).into_iter().filter_map(|c| image.function(c)).collect();
            let times = |f: &Range<u32>| who.iter().filter(|o| *o == f).count();
            let maker = who.iter().filter(|f| times(f) == 1).max_by_key(|f| f.end - f.start)?.clone();
            image.notes(&maker).into_iter().map(|n| n.2.wrapping_add(by)).find(|slot| slot % 8 == 0 && image.pointer(*slot) == Some(measures))
        })
        .collect();
    found.dedup();
    let [slot] = found[..] else { return None };
    Some(Measure { slot, piece, pieces })
}

/// Quien compone la lista de paquetes recorre elementos de 264 bytes: dividir entre ese
/// tamaño deja una constante reconocible. Mete dos listas de una manera y otras dos de
/// otra, y entre las dos primeras mira si se permiten los paquetes del jugador.
fn packs(image: &Image) -> Option<Packs> {
    // movk xN, #0xf83, lsl #48: el final de 0x0F83E0F83E0F83E1.
    let mut all: Vec<Range<u32>> = image.find(&[(0xF2E1_F060, 0xFFFF_FFE0)]).into_iter().filter_map(|at| image.function(at)).filter(|f| f.end - f.start < 0x400).collect();
    all.dedup();
    let mut found = all.into_iter().filter_map(|f| {
        let calls = calls(image, &f);
        let twice: Vec<[u32; 2]> = calls
            .iter()
            .filter_map(|(at, to)| {
                let same: Vec<u32> = calls.iter().filter(|c| c.1 == *to).map(|c| c.0).collect();
                if let [first, second] = same[..] { (first == *at).then_some([first, second]) } else { None }
            })
            .collect();
        let [[first, second], [third, _]] = twice[..] else { return None };
        (second < third).then_some(())?;
        let between = image.code(first..second);
        let allow = between.windows(2).find_map(|w| {
            let m = arm::memory(w[0]).filter(|m| m.load && m.size == 1 && m.by >= 0x100)?;
            // cbz wN
            (w[1] & 0xFF00_001F == 0x3400_0000 | u32::from(m.value)).then_some(m.by as u32)
        })?;
        Some(Packs { compose: f.start, allow })
    });
    let one = found.next()?;
    found.next().is_none().then_some(one)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_missing_is_said_and_what_is_found_is_kept() {
        let mut o = Offsets::default();
        assert_eq!(o.missing().len(), 11);
        o.attack = vec![8, 16];
        o.sound = Some(24);
        o.packs = Some(Packs { compose: 4, allow: 0x16A });
        o.options = Some(Options { register: 8, sensitivity: None, over: 0x1A0 });
        assert_eq!(o.missing().len(), 7);
        let again: Offsets = serde_json::from_slice(&serde_json::to_vec(&o).unwrap()).unwrap();
        assert_eq!(again, o);
    }
}
