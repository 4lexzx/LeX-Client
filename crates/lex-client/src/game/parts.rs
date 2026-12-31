//! Lo que el juego guarda de cada criatura: el golpe que acaba de llevarse, sus
//! efectos, dónde está y si sigue en el mundo.
//!
//! Lo tiene en tablas, una por clase de dato, y se llega a cada una por la huella
//! del nombre de esa clase, que es la misma en todas las versiones. Aquí solo se
//! lee, y con cuidado: si algo no cuadra, es como si no estuviera.

use std::sync::Mutex;

use super::memory::{read, read_into};

/// FNV-1a, que es la que usa el juego.
const fn print_of(name: &str) -> u32 {
    let (bytes, mut hash, mut i) = (name.as_bytes(), 0x811C_9DC5u32, 0);
    while i < bytes.len() {
        hash = (hash ^ bytes[i] as u32).wrapping_mul(0x0100_0193);
        i += 1;
    }
    hash
}

/// Cómo está apuntada una criatura: la tabla de tablas y su número en ellas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Who {
    owner: usize,
    id: u32,
}
impl Who {
    pub fn of(actor: usize) -> Option<Who> {
        let [owner, id] = read::<[usize; 2]>(actor + 0x10)?;
        Some(Who { owner, id: id as u32 })
    }
}

/// Una clase de dato: su huella y lo que ocupa cada uno.
pub struct Kind {
    print: u32,
    size: usize,
    /// La última tabla de tablas en la que se buscó, lo que salió y cuándo.
    held: Mutex<Option<(usize, Option<usize>, f64)>>,
}
impl Kind {
    pub const fn new(name: &str, size: usize) -> Kind {
        Kind { print: print_of(name), size, held: Mutex::new(None) }
    }

    /// Su tabla. Encontrarla es lo que más cuesta, y no se mueve: se recuerda un
    /// segundo, por si el mundo es otro.
    fn table(&self, owner: usize) -> Option<usize> {
        let now = crate::now();
        let mut held = self.held.lock().unwrap_or_else(|e| e.into_inner());
        match *held {
            Some((o, table, at)) if o == owner && (0.0..1.0).contains(&(now - at)) => table,
            _ => {
                let table = self.search(owner);
                *held = Some((owner, table, now));
                table
            }
        }
    }

    /// Por la huella se llega a un hueco y, de ahí, de una tabla en otra hasta dar
    /// con la suya.
    fn search(&self, owner: usize) -> Option<usize> {
        let [first, end] = read::<[usize; 2]>(owner + 0x48)?;
        let holes = end.checked_sub(first)? / 8;
        let [nodes, end] = read::<[usize; 2]>(owner + 0x68)?;
        let all = end.checked_sub(nodes)? / 32;
        (holes.is_power_of_two() && holes <= 1 << 20 && all <= 1 << 20).then_some(())?;
        let mut next = read::<usize>(first + (self.print as usize & (holes - 1)) * 8)?;
        (0..256).find_map(|_| {
            let [after, key, table, _] = read::<[usize; 4]>(nodes + (next < all).then_some(next)? * 32)?;
            next = after;
            (key as u32 == self.print).then_some(table)
        })
    }

    /// Dónde está el dato de esa criatura. `Some(None)`: se ha mirado y no lo tiene.
    fn look(&self, who: Who) -> Option<Option<usize>> {
        let table = self.table(who.owner)?;
        // Los números se reparten otra vez cuando una criatura desaparece: la parte
        // de arriba dice si es la misma.
        let (place, turn) = (who.id & 0x3_FFFF, who.id & !0x3_FFFF);
        let [pages, end] = read::<[usize; 2]>(table + 8)?;
        let page = (place >> 11) as usize;
        if page >= end.checked_sub(pages)? / 8 {
            return Some(None);
        }
        let page = read::<usize>(pages + page * 8)?;
        if page == 0 {
            return Some(None);
        }
        let at = (read::<u32>(page + (place & 0x7FF) as usize * 4)? ^ turn) as usize;
        if at >= 0x3_FFFF {
            return Some(None);
        }
        let page = read::<usize>(read::<usize>(table + 0x50)? + (at >> 7) * 8)?;
        Some(Some(page + (at & 0x7F) * self.size))
    }

    /// Dónde está el dato de esa criatura, si lo tiene.
    pub fn of(&self, who: Who) -> Option<usize> {
        self.look(who).flatten()
    }

    /// Todas las criaturas que lo tienen.
    fn all(&self, owner: usize) -> Option<Vec<Who>> {
        let [first, end] = read::<[usize; 2]>(self.table(owner)? + 0x20)?;
        let mut raw = vec![0u8; (end.checked_sub(first)? / 4).min(4096) * 4];
        read_into(first, &mut raw).then(|| raw.chunks_exact(4).map(|c| Who { owner, id: u32::from_le_bytes([c[0], c[1], c[2], c[3]]) }).collect())
    }
}

static HURT: Kind = Kind::new("MobHurtTimeComponent", 4);
static PLACE: Kind = Kind::new("StateVectorComponent", 36);
static MODE: Kind = Kind::new("ActorGameTypeComponent", 4);
static TURN: Kind = Kind::new("ActorRotationComponent", 16);
static BODY: Kind = Kind::new("ActorOwnerComponent", 8);
static UNIQUE: Kind = Kind::new("ActorUniqueIDComponent", 8);

/// En supervivencia, que es como se juegan las partidas.
pub const PLAYING: i32 = 0;

/// Lo que el juego sabe de alguien, lo esté dibujando o no.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    /// Sigue en el mundo: ni lo ha quitado el servidor ni se ha ido.
    pub here: bool,
    /// Lo que le queda de estar rojo por un golpe: 10 al recibirlo y uno menos en
    /// cada paso del juego. La consulta del pack que debería decirlo vale siempre
    /// cero en los jugadores.
    pub hurt: Option<f32>,
    /// Su modo de juego. Muchos servidores no matan a nadie: al que cae lo sacan de
    /// [`PLAYING`] y lo dejan volando de espectador.
    pub mode: Option<i32>,
    /// Sus ojos.
    pub eyes: Option<[f32; 3]>,
}

/// Cómo está alguien; `None` si no hay manera de saberlo.
pub fn look(who: Who) -> Option<Look> {
    let Some(hurt) = HURT.look(who)? else { return Some(Look::default()) };
    Some(Look {
        here: true,
        hurt: read::<i32>(hurt).filter(|t| (0..=100).contains(t)).map(|t| t as f32),
        mode: MODE.of(who).and_then(read::<i32>).filter(|m| (0..=9).contains(m)),
        eyes: PLACE.of(who).and_then(read::<[f32; 3]>).filter(|p| p.iter().all(|v| v.abs() < 4e7)),
    })
}

/// Todos los jugadores de tu mundo, se dibujen o no. El modo de juego solo lo
/// tienen ellos.
pub fn players(me: Who) -> Option<Vec<(usize, Who)>> {
    let body = |who: Who| BODY.of(who).and_then(read::<usize>).filter(|actor| Who::of(*actor) == Some(who));
    Some(MODE.all(me.owner)?.into_iter().filter_map(|who| Some((body(who)?, who))).collect())
}

/// Es un jugador, y no una criatura que lleva lo mismo.
pub fn is_player(actor: usize) -> bool {
    Who::of(actor).is_some_and(|who| MODE.of(who).is_some())
}

/// Hacia dónde mira: cuánto hacia abajo y hacia qué lado, en grados, ahora y en el
/// paso anterior del juego.
pub fn turn(who: Who) -> Option<[f32; 4]> {
    TURN.of(who).and_then(read::<[f32; 4]>).filter(|t| t.iter().all(|v| v.abs() < 1e5))
}

/// El número con el que el servidor lo llama.
pub fn unique(who: Who) -> Option<i64> {
    UNIQUE.of(who).and_then(read::<i64>)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Alguien, para probar quién es quién.
    pub fn who(id: u32) -> Who {
        Who { owner: 1, id }
    }

    /// Un juego de mentira, con las tablas como las tiene el de verdad y un solo
    /// dato, el de la criatura [`Fake::ME`].
    pub struct Fake {
        actor: Box<[usize; 4]>,
        _held: Vec<Box<[usize]>>,
    }
    impl Fake {
        /// Su número: el 2053, y es la tercera que lo usa.
        pub const ME: u32 = 3 << 18 | 2053;
        /// `data`, lo que ocupa su dato, en números de 64 bits.
        pub fn new(kind: &Kind, data: &[usize]) -> Fake {
            let mut held: Vec<Box<[usize]>> = Vec::new();
            let mut keep = |v: Vec<usize>| {
                held.push(v.into_boxed_slice());
                held.last().unwrap().as_ptr() as usize
            };
            // Está en la segunda página, en el puesto 130: 1 · 128 + 2.
            let mut page = vec![0usize; (128 * kind.size).div_ceil(8)];
            let bytes: Vec<u8> = data.iter().flat_map(|v| v.to_le_bytes()).take(kind.size).collect();
            for (i, b) in bytes.iter().enumerate() {
                let at = 2 * kind.size + i;
                page[at / 8] |= usize::from(*b) << (at % 8 * 8);
            }
            let page = keep(page);
            let pages = keep(vec![0, page]);
            let mut sparse = vec![usize::MAX; 1024];
            sparse[2] = sparse[2] & 0xFFFF_FFFF | (3 << 18 | 130) << 32;
            let sparse = keep(sparse);
            let sparses = keep(vec![0, sparse]);
            // Las que lo tienen, una detrás de otra: antes había otra.
            let packed = keep(vec![5 | (Self::ME as usize) << 32]);
            let mut table = vec![0usize; 12];
            (table[1], table[2], table[4], table[5], table[10]) = (sparses, sparses + 16, packed, packed + 8, pages);
            let table = keep(table);
            // En el mismo hueco hay otra clase delante.
            let mut holes = vec![usize::MAX; 4];
            holes[kind.print as usize & 3] = 0;
            let holes = keep(holes);
            let nodes = keep(vec![1, 77, 0, 0, usize::MAX, 0xFFFF_0000_0000_0000 | kind.print as usize, table, 0]);
            let mut owner = vec![0usize; 15];
            (owner[9], owner[10], owner[13], owner[14]) = (holes, holes + 32, nodes, nodes + 64);
            let owner = keep(owner);
            Fake { actor: Box::new([0, 0, owner, Self::ME as usize]), _held: held }
        }
        pub fn actor(&self) -> usize {
            self.actor.as_ptr() as usize
        }
        pub fn other(&self, id: u32) -> Who {
            Who { owner: self.actor[2], id }
        }
    }

    #[test]
    fn it_finds_what_a_creature_has() {
        assert_eq!((HURT.print, PLACE.print, MODE.print), (0xD7A3_585C, 0x1B5D_5238, 0x88D3_EDDF));
        assert_eq!(TURN.print, print_of("ActorRotationComponent"));
        let kind = Kind::new("MobHurtTimeComponent", 4);
        let fake = Fake::new(&kind, &[9]);
        let me = Who::of(fake.actor()).unwrap();
        assert_eq!(kind.of(me).and_then(read::<i32>), Some(9));
        assert_eq!(kind.all(me.owner), Some(vec![fake.other(5), me]));
        assert_eq!(kind.all(0), None);
        // Se ha mirado y no está: no lo tiene, o su número ya es de otra.
        for id in [3 << 18 | 7, 4 << 18 | 2053, 3 << 18 | 90_000] {
            assert_eq!(kind.look(fake.other(id)), Some(None));
        }
        // No hay dónde mirar.
        assert_eq!(Who::of(2), None);
        assert_eq!(kind.look(Who { owner: 0, id: 3 }), None);
        let rare = Kind::new("OtraCosa", 4);
        assert_eq!(rare.look(me), None);
        // Los tres números de un sitio, que no caben en uno solo.
        let kind = Kind::new("StateVectorComponent", 36);
        let place = [1.5f32, 64.0, -3.25].map(f32::to_bits).map(|v| v as usize);
        let fake = Fake::new(&kind, &[place[0] | place[1] << 32, place[2], 0, 0, 0]);
        assert_eq!(kind.of(Who::of(fake.actor()).unwrap()).and_then(read::<[f32; 3]>), Some([1.5, 64.0, -3.25]));
    }
}
