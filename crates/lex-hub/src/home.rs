//! El servicio en un equipo propio, para las pruebas y para redes sin internet.

use std::collections::HashMap;
use std::io::{Result, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use lex_link::Key;
use lex_link::hash::hex;
use lex_link::hub::{Hub, Id, Outside, Owner};
use lex_link::socket::{Message, frame, heading, read, welcome};

/// Lo que hay fuera del servicio: por dónde se contesta a cada uno, y la base de datos.
#[derive(Default)]
struct Doors {
    out: HashMap<Id, Sender<Vec<u8>>>,
    owners: HashMap<Key, Owner>,
    file: Option<PathBuf>,
}

impl Outside for Doors {
    fn send(&mut self, to: Id, text: String) {
        if let Some(out) = self.out.get(&to) {
            _ = out.send(frame(1, text.as_bytes(), false));
        }
    }
    fn close(&mut self, who: Id, why: &str) {
        if let Some(out) = self.out.remove(&who) {
            let reason = [&1008u16.to_be_bytes()[..], why.as_bytes()].concat();
            _ = out.send(frame(8, &reason, false));
        }
    }
    fn owner(&mut self, key: Key) -> Option<Owner> {
        self.owners.get(&key).copied()
    }
    fn own(&mut self, key: Key, by: Owner) {
        self.owners.insert(key, by);
        // Una línea más al final: nunca se reescribe lo anterior.
        if let Some(file) = &self.file
            && let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(file)
        {
            _ = writeln!(f, "{key} {}", hex(&by));
        }
    }
}

fn remembered(text: &str) -> HashMap<Key, Owner> {
    let one = |line: &str| {
        let (key, by) = line.split_once(' ')?;
        let mut owner = Owner::default();
        (by.len() == 32).then_some(())?;
        for (i, b) in owner.iter_mut().enumerate() {
            *b = u8::from_str_radix(by.get(i * 2..i * 2 + 2)?, 16).ok()?;
        }
        Some((Key::parse(key)?, owner))
    };
    text.lines().filter_map(one).collect()
}

#[derive(Default)]
struct Room {
    hub: Hub,
    doors: Doors,
    next: Id,
}

struct Shared {
    room: Mutex<Room>,
    start: Instant,
}

impl Shared {
    fn enter(&self) -> (MutexGuard<'_, Room>, f64) {
        (self.room.lock().unwrap_or_else(|e| e.into_inner()), self.start.elapsed().as_secs_f64())
    }
}

pub struct Home {
    pub address: SocketAddr,
    shared: Arc<Shared>,
    work: JoinHandle<Result<()>>,
}

impl Home {
    pub fn open(door: TcpListener, file: Option<PathBuf>) -> Home {
        let owners = file.as_ref().and_then(|f| std::fs::read_to_string(f).ok()).map(|t| remembered(&t)).unwrap_or_default();
        let room = Room { doors: Doors { owners, file, ..Doors::default() }, ..Room::default() };
        let shared = Arc::new(Shared { room: Mutex::new(room), start: Instant::now() });
        let clock = Arc::downgrade(&shared);
        std::thread::spawn(move || {
            while let Some(s) = clock.upgrade() {
                let (mut room, now) = s.enter();
                let Room { hub, doors, .. } = &mut *room;
                hub.tick(now, doors);
                drop(room);
                drop(s);
                std::thread::sleep(Duration::from_secs(5));
            }
        });
        let address = door.local_addr().unwrap_or(SocketAddr::from(([0, 0, 0, 0], 0)));
        let all = shared.clone();
        let work = std::thread::spawn(move || {
            for stream in door.incoming() {
                let (stream, all) = (stream?, all.clone());
                std::thread::spawn(move || _ = attend(stream, &all));
            }
            Ok(())
        });
        Home { address, shared, work }
    }

    pub fn people(&self) -> u32 {
        self.shared.enter().0.hub.people()
    }
    /// Corta a todos, como si se hubiera reiniciado.
    pub fn cut(&self) {
        let (mut room, _) = self.shared.enter();
        for id in room.doors.out.keys().copied().collect::<Vec<_>>() {
            room.doors.close(id, "restart");
        }
    }
    pub fn join(self) -> Result<()> {
        self.work.join().unwrap_or(Ok(()))
    }
}

fn attend(mut stream: TcpStream, all: &Shared) -> Result<()> {
    stream.set_nodelay(true)?;
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    let request = heading(&mut stream)?;
    let Some(answer) = welcome(&request) else {
        // Quien solo pregunta cuántos hay.
        let body = format!("{{\"people\":{}}}", all.enter().0.hub.people());
        return write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
    };
    stream.write_all(answer.as_bytes())?;
    stream.set_read_timeout(None)?;
    stream.set_write_timeout(Some(Duration::from_secs(10)))?;
    let (out, queue) = channel::<Vec<u8>>();
    let mut writer = stream.try_clone()?;
    std::thread::spawn(move || {
        for raw in queue {
            if writer.write_all(&raw).is_err() || raw[0] & 15 == 8 {
                break;
            }
        }
        _ = writer.shutdown(Shutdown::Both);
    });
    let id = {
        let (mut room, now) = all.enter();
        room.next += 1;
        let id = room.next;
        let Room { hub, doors, .. } = &mut *room;
        doors.out.insert(id, out.clone());
        hub.open(id, now, doors);
        id
    };
    let mut begun = Vec::new();
    loop {
        match read(&mut stream, &mut begun) {
            Ok(Message::Text(text)) => {
                let (mut room, now) = all.enter();
                let Room { hub, doors, .. } = &mut *room;
                hub.hear(id, &text, now, doors);
            }
            Ok(Message::Ping(data)) => _ = out.send(frame(10, &data, false)),
            Ok(Message::Pong) => {}
            Ok(Message::Close) => {
                _ = out.send(frame(8, &1000u16.to_be_bytes(), false));
                break;
            }
            Err(_) => break,
        }
    }
    let (mut room, now) = all.enter();
    room.hub.close(id, now);
    room.doors.out.remove(&id);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use lex_link::party::dial;
    use lex_link::socket;
    use lex_link::{Look, Options, Party};

    fn home(file: Option<PathBuf>) -> Home {
        Home::open(TcpListener::bind("127.0.0.1:0").unwrap(), file)
    }
    fn party(home: &Home, secret: &str, plain: bool) -> Party {
        Party::start(Options {
            address: Some(format!("ws://127.0.0.1:{}/v1", home.address.port())),
            secret: format!("{secret:-<32}"),
            lan: false,
            dial: if plain { socket::dial } else { dial },
            log: |t| println!("{t}"),
        })
    }
    fn cape(id: &str) -> Look {
        let mut look = Look::default();
        look.set("cape", id);
        look
    }
    /// Espera a que se cumpla, y dice cuánto ha tardado.
    fn wait(what: &str, mut done: impl FnMut() -> bool) -> f64 {
        let start = Instant::now();
        while !done() {
            assert!(start.elapsed().as_secs_f64() < 20.0, "nunca pasó: {what}");
            std::thread::sleep(Duration::from_millis(5));
        }
        start.elapsed().as_secs_f64()
    }
    fn sees(p: &Party, key: Key) -> Option<String> {
        p.looks().1.get(&key).and_then(|l| l.get("cape").map(String::from))
    }

    /// De verdad, por la red: uno con la de Windows y otro con la nuestra.
    #[test]
    fn two_players_dress_each_other() {
        let home = home(None);
        let (a, b) = (party(&home, "ana", false), party(&home, "beto", true));
        let [ka, kb] = [Key::xuid(1).unwrap(), Key::xuid(2).unwrap()];
        a.me(vec![ka]);
        a.wear(cape("cape-a"));
        b.me(vec![kb]);
        b.wear(cape("cape-b"));
        // Sin nadie delante no se llama a nadie.
        std::thread::sleep(Duration::from_millis(600));
        assert_eq!(home.people(), 0);
        a.people([kb]);
        b.people([ka]);
        let t = wait("verse", || sees(&a, kb).is_some() && sees(&b, ka).is_some());
        assert_eq!((sees(&a, kb), sees(&b, ka)), (Some("cape-b".into()), Some("cape-a".into())));
        assert_eq!(home.people(), 2);
        std::thread::sleep(Duration::from_millis(700));
        b.wear(cape("cape-nueva"));
        let change = wait("cambiarse", || sees(&a, kb).as_deref() == Some("cape-nueva"));
        println!("verse {t:.3} s, cambiarse {change:.3} s");
        assert!(t < 3.0 && change < 1.0);
        // Una reconexión no se nota.
        home.cut();
        assert_eq!(sees(&a, kb).as_deref(), Some("cape-nueva"));
        wait("cortarse", || !a.connected() && !b.connected());
        assert_eq!(sees(&a, kb).as_deref(), Some("cape-nueva"));
        let back = wait("volver", || a.connected() && b.connected() && home.people() == 2);
        println!("volver {back:.3} s");
        b.wear(cape("cape-otra"));
        wait("cambiarse otra vez", || sees(&a, kb).as_deref() == Some("cape-otra"));
        // Se cierra el juego de uno.
        drop(b);
        wait("irse", || home.people() == 1);
    }

    /// Una conversación sin nada que decir sigue abierta más de lo que espera cada lectura.
    #[test]
    #[ignore = "tarda medio minuto"]
    fn silence_does_not_cut_it() {
        let home = home(None);
        let (a, b) = (party(&home, "ana", false), party(&home, "beto", true));
        let [ka, kb] = [Key::xuid(1).unwrap(), Key::xuid(2).unwrap()];
        for (p, me, other) in [(&a, ka, kb), (&b, kb, ka)] {
            p.me(vec![me]);
            p.people([other]);
        }
        wait("verse", || a.looks().1.len() == 1 && b.looks().1.len() == 1);
        let next = home.shared.enter().0.next;
        std::thread::sleep(Duration::from_secs(35));
        b.wear(cape("cape-b"));
        assert!(wait("cambiarse", || sees(&a, kb).is_some()) < 1.0);
        assert_eq!(home.shared.enter().0.next, next, "se ha vuelto a conectar");
    }

    #[test]
    fn accounts_are_remembered() {
        let file = std::env::temp_dir().join(format!("lex-hub-{}.txt", lex_link::socket::random()));
        let key = Key::xuid(1).unwrap();
        for _ in 0..2 {
            let mut doors = Doors { owners: remembered(&std::fs::read_to_string(&file).unwrap_or_default()), file: Some(file.clone()), ..Doors::default() };
            if doors.owner(key).is_none() {
                doors.own(key, [7; 16]);
            }
        }
        let text = std::fs::read_to_string(&file).unwrap();
        assert_eq!((text.lines().count(), remembered(&text)), (1, HashMap::from([(key, [7; 16])])));
        assert_eq!(remembered("x\nx1 zz\n\nx0123456789abcdef ñññññññññññññññññññññññññññññññ\n").len(), 0);
        _ = std::fs::remove_file(file);
    }
}
