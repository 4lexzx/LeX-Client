//! `vecinos <dirección> <tu nombre> [cuántos] [seguidos]`: gente de mentira con LeX, para
//! probar sin más jugadores que tú. Se llaman Vecino1, Vecino2… como los del mundo de prueba,
//! cada uno con cosméticos al azar, y te tienen a ti delante.
//!
//! Cada tanto alguno se cambia algo: se tiene que ver al momento. `seguidos` es la parte de
//! las ranuras que llevan, de 0 a 1.

use std::time::Duration;

use lex_cosmetics::catalog::{self, Slot};
use lex_link::{Key, Look, Options, Party, party};

/// Un número cualquiera, siempre el mismo para lo mismo.
fn dice(a: usize, b: usize, c: usize) -> usize {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for v in [a, b, c] {
        h = (h ^ v as u64).wrapping_mul(0x100_0000_01B3);
        h ^= h >> 29;
    }
    (h >> 8) as usize
}

fn look(who: usize, turn: usize, share: f32) -> Look {
    let mut look = Look::default();
    for slot in Slot::ALL {
        let (n, items) = (dice(who, slot.index(), turn), catalog::of(slot));
        if (n % 1000) as f32 / 1000.0 < share {
            look.set(slot.key(), items[dice(n, who, 7) % items.len()].id);
        }
    }
    for (what, how) in [("slim", ["0", "1"][who % 2]), ("own-hit", "1"), ("own-arrow", "1")] {
        look.set(what, how);
    }
    look
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [address, you, rest @ ..] = args.as_slice() else { return eprintln!("vecinos <dirección> <tu nombre> [cuántos] [parte]") };
    let count = rest.first().and_then(|n| n.parse().ok()).unwrap_or(8);
    let share = rest.get(1).and_then(|n| n.parse().ok()).unwrap_or(0.8);
    let you = Key::name(you).expect("un nombre de al menos tres letras");
    let all: Vec<Party> = (1..=count)
        .map(|i| {
            let party = Party::start(Options { address: Some(address.clone()), secret: format!("{i:064x}"), lan: false, dial: party::dial, log: |_| {} });
            party.me(Key::name(&format!("Vecino{i}")).into_iter().collect());
            party.wear(look(i, 0, share));
            party.people([you]);
            party
        })
        .collect();
    for turn in 1.. {
        std::thread::sleep(Duration::from_secs(10));
        let who = turn % count;
        all[who].wear(look(who + 1, turn, share));
        let seen = all.iter().filter(|p| !p.looks().1.is_empty()).count();
        println!("{} con conversación, {seen} te ven; Vecino{} se ha cambiado", all.iter().filter(|p| p.connected()).count(), who + 1);
    }
}
