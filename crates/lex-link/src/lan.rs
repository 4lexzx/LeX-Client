//! En una red local, los LeX se dicen entre ellos quiénes son y qué llevan, sin internet ni
//! servicio de por medio.
//!
//! Cada uno avisa a toda la red, por todas a las que esté unido el equipo. A algunos equipos y
//! celulares esos avisos no les llegan (los tapa el cortafuegos o la antena), pero sí lo que se
//! contesta a los suyos: quien no oye a nadie lo dice, y se le contesta solo a él.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::Key;
use crate::wire::{Look, MOST_ME};

const PORT: u16 = 19190;
/// Lo que se dice a todos, y lo que se contesta a uno.
const HERE: &[u8; 8] = b"LEXHERE3";
const BACK: &[u8; 8] = b"LEXBACK3";
/// Cada cuánto se avisa; a quien no oye, Windows le deja pasar las respuestas solo durante tres
/// segundos.
const EVERY: f64 = 3.0;
const EVERY_DEAF: f64 = 2.0;
/// Lo que se espera a alguien que calla y cuántos caben.
const GONE: f64 = 12.0;
const MOST: usize = 256;
const MOST_DEAF: usize = 16;
/// Cada cuánto se mira a qué redes está unido el equipo.
const NETWORKS: f64 = 30.0;

/// Algo que mandar, y a quién.
type Mail = (SocketAddr, Vec<u8>);

#[derive(Default)]
pub struct Lan {
    socket: Option<UdpSocket>,
    /// Tu dirección en cada red, y la de todos los que están en ella.
    homes: Vec<[Ipv4Addr; 2]>,
    looked: Option<f64>,
    near: HashMap<Key, (Arc<Look>, f64)>,
    told: Option<(Vec<u8>, f64)>,
    /// Cuándo se oyó por última vez el aviso de otro equipo.
    heard: Option<f64>,
    /// Quienes no los oyen: lo último que han dicho, y cuándo.
    deaf: HashMap<SocketAddr, (Vec<u8>, f64)>,
}

fn packet(me: &[Key], look: &Look, deaf: bool) -> Vec<u8> {
    let me: Json = me.iter().map(|k| json!(k.to_string())).collect();
    let mut j = json!({ "me": me, "look": look.to_json() });
    if deaf {
        j["deaf"] = json!(true);
    }
    [HERE, j.to_string().as_bytes()].concat()
}

/// Lo mismo, para uno solo.
fn back(raw: &[u8]) -> Vec<u8> {
    [BACK, &raw[BACK.len()..]].concat()
}

struct Note {
    me: Vec<Key>,
    look: Look,
    deaf: bool,
}

fn open(raw: &[u8]) -> Option<Note> {
    let j: Json = serde_json::from_slice(raw.strip_prefix(HERE).or(raw.strip_prefix(BACK))?).ok()?;
    let me = j["me"].as_array()?.iter().filter_map(|k| Key::parse(k.as_str()?)).take(MOST_ME).collect();
    Some(Note { me, look: Look::from_json(&j["look"]), deaf: j["deaf"] == true })
}

impl Lan {
    /// Escucha y avisa. Devuelve si ha cambiado algo de los demás. `me` vacío: solo escucha.
    pub fn tick(&mut self, me: &[Key], look: &Look, now: f64) -> bool {
        if self.looked.is_none() {
            self.socket = shared(PORT).ok();
        }
        if self.looked.is_none_or(|at| now - at > NETWORKS) {
            (self.homes, self.looked) = (system::homes(), Some(now));
        }
        let mut buffer = [0; 2048];
        let mut heard = Vec::new();
        while let Some(s) = &self.socket
            && heard.len() < 64
        {
            // En Windows, un aviso que no llegó a nadie sale aquí como un error.
            match s.recv_from(&mut buffer) {
                Ok((n, from)) => heard.push((from, buffer[..n].to_vec())),
                Err(e) if e.kind() == std::io::ErrorKind::ConnectionReset => {}
                Err(_) => break,
            }
        }
        let (changed, mail) = self.take(heard, me, look, now);
        for (to, raw) in &mail {
            _ = self.socket.as_ref().map(|s| s.send_to(raw, to));
        }
        changed
    }

    /// Con lo que ha llegado: si cambia algo, y lo que hay que mandar.
    fn take(&mut self, heard: Vec<Mail>, me: &[Key], look: &Look, now: f64) -> (bool, Vec<Mail>) {
        let before = self.near.len();
        self.near.retain(|_, (_, at)| now - *at < GONE);
        self.deaf.retain(|_, (_, at)| now - *at < GONE);
        let (mut changed, mut mail, mut asked) = (self.near.len() != before, Vec::new(), Vec::new());
        for (from, raw) in heard {
            let Some(note) = open(&raw) else { continue };
            // Lo tuyo también te llega.
            if note.me.iter().any(|k| me.contains(k)) {
                continue;
            }
            if raw.starts_with(HERE) {
                // Los del mismo equipo se oyen siempre: no dicen nada de la red.
                if !self.homes.iter().any(|h| from.ip() == IpAddr::V4(h[0])) {
                    self.heard = Some(now);
                }
                if note.deaf && (self.deaf.len() < MOST_DEAF || self.deaf.contains_key(&from)) {
                    // Entre los que no oyen tampoco se oyen: se lo cuenta quien sí.
                    let still = self.deaf.iter().filter(|(at, d)| **at != from && now - d.1 < EVERY_DEAF * 2.0);
                    mail.extend(still.map(|(_, d)| (from, back(&d.0))));
                    asked.push(from);
                    self.deaf.insert(from, (raw, now));
                } else {
                    self.deaf.remove(&from);
                }
            }
            let look = Arc::new(note.look);
            for key in note.me {
                if self.near.len() < MOST || self.near.contains_key(&key) {
                    changed |= self.near.insert(key, (look.clone(), now)).is_none_or(|old| old.0 != look);
                }
            }
        }
        if me.is_empty() {
            return (changed, mail);
        }
        let deaf = self.heard.is_none_or(|at| now - at > GONE);
        let mine = packet(me, look, deaf);
        let same = self.told.as_ref().is_some_and(|(old, _)| *old == mine);
        // Lo nuevo se dice enseguida, también a los que no oyen.
        if self.told.as_ref().is_none_or(|(_, at)| now - at >= if !same { 0.5 } else if deaf { EVERY_DEAF } else { EVERY }) {
            if !same {
                asked.extend(self.deaf.keys().filter(|at| !asked.contains(at)).copied().collect::<Vec<_>>());
            }
            let everyone = if self.homes.is_empty() { vec![Ipv4Addr::BROADCAST] } else { self.homes.iter().map(|h| h[1]).collect() };
            mail.extend(everyone.into_iter().map(|to| ((to, PORT).into(), mine.clone())));
            self.told = Some((mine.clone(), now));
        }
        mail.extend(asked.into_iter().map(|to| (to, back(&mine))));
        (changed, mail)
    }

    pub fn looks(&self) -> impl Iterator<Item = (Key, Arc<Look>)> {
        self.near.iter().map(|(k, (l, _))| (*k, l.clone()))
    }
}

/// Tu dirección en una red y la de todos los que están en ella.
fn home(at: [u8; 4], mask: [u8; 4]) -> Option<[Ipv4Addr; 2]> {
    let (own, wide) = (Ipv4Addr::from(at), u32::from_be_bytes(mask));
    let all = Ipv4Addr::from(u32::from_be_bytes(at) | !wide);
    (!own.is_loopback() && !own.is_unspecified() && wide != 0 && wide < u32::MAX - 1).then_some([own, all])
}

/// Un puerto que se comparte con otros LeX abiertos en el mismo equipo.
fn shared(port: u16) -> std::io::Result<UdpSocket> {
    let s = system::bind_port(port)?;
    s.set_broadcast(true)?;
    s.set_nonblocking(true)?;
    Ok(s)
}

#[cfg(windows)]
mod system {
    use std::net::{Ipv4Addr, UdpSocket};
    use std::os::windows::io::FromRawSocket;

    #[link(name = "iphlpapi")]
    unsafe extern "system" {
        fn GetIpAddrTable(table: *mut u32, size: *mut u32, order: i32) -> u32;
    }
    #[link(name = "ws2_32")]
    unsafe extern "system" {
        fn socket(family: i32, kind: i32, protocol: i32) -> u64;
        fn setsockopt(s: u64, level: i32, name: i32, value: *const i32, size: i32) -> i32;
        fn bind(s: u64, at: *const [u8; 16], size: i32) -> i32;
        fn closesocket(s: u64) -> i32;
    }

    pub fn bind_port(port: u16) -> std::io::Result<UdpSocket> {
        // La biblioteca estándar prepara la red al crear su primer socket.
        drop(UdpSocket::bind("127.0.0.1:0")?);
        let mut at = [0; 16];
        at[0] = 2;
        at[2..4].copy_from_slice(&port.to_be_bytes());
        unsafe {
            let s = socket(2, 2, 17);
            if s == u64::MAX {
                return Err(std::io::Error::last_os_error());
            }
            setsockopt(s, 0xFFFF, 4, &1, 4);
            if bind(s, &at, 16) != 0 {
                let e = std::io::Error::last_os_error();
                closesocket(s);
                return Err(e);
            }
            Ok(UdpSocket::from_raw_socket(s))
        }
    }

    pub fn homes() -> Vec<[Ipv4Addr; 2]> {
        // Cuántas hay y, de cada una: la dirección, un número, la máscara y tres datos más.
        let mut table = [0u32; 1 + 6 * 64];
        let mut size = size_of_val(&table) as u32;
        if unsafe { GetIpAddrTable(table.as_mut_ptr(), &mut size, 0) } != 0 {
            return Vec::new();
        }
        table[1..].chunks_exact(6).take(table[0] as usize).filter_map(|row| super::home(row[0].to_ne_bytes(), row[2].to_ne_bytes())).collect()
    }
}

#[cfg(any(target_os = "linux", target_os = "android"))]
mod system {
    use std::net::{Ipv4Addr, UdpSocket};
    use std::os::fd::FromRawFd;

    #[repr(C)]
    struct Network {
        next: *const Network,
        name: *const u8,
        flags: u32,
        at: *const [u8; 16],
        mask: *const [u8; 16],
        all: *const [u8; 16],
        data: *const u8,
    }

    unsafe extern "C" {
        fn getifaddrs(first: *mut *const Network) -> i32;
        fn freeifaddrs(first: *const Network);
        fn socket(family: i32, kind: i32, protocol: i32) -> i32;
        fn setsockopt(s: i32, level: i32, name: i32, value: *const i32, size: u32) -> i32;
        fn bind(s: i32, at: *const [u8; 16], size: u32) -> i32;
        fn close(s: i32) -> i32;
    }

    pub fn bind_port(port: u16) -> std::io::Result<UdpSocket> {
        let mut at = [0; 16];
        at[..2].copy_from_slice(&2u16.to_ne_bytes());
        at[2..4].copy_from_slice(&port.to_be_bytes());
        unsafe {
            let s = socket(2, 2, 17);
            if s < 0 {
                return Err(std::io::Error::last_os_error());
            }
            for name in [2, 15] {
                setsockopt(s, 1, name, &1, 4);
            }
            if bind(s, &at, 16) != 0 {
                let e = std::io::Error::last_os_error();
                close(s);
                return Err(e);
            }
            Ok(UdpSocket::from_raw_fd(s))
        }
    }

    pub fn homes() -> Vec<[Ipv4Addr; 2]> {
        let mut first = std::ptr::null();
        let mut all = Vec::new();
        unsafe {
            if getifaddrs(&mut first) != 0 {
                return all;
            }
            let mut next = first;
            while let Some(n) = next.as_ref() {
                // Primero, de qué clase es la dirección: 2 es la de siempre.
                let part = |at: *const [u8; 16]| at.as_ref().filter(|a| a[..2] == 2u16.to_ne_bytes()).map(|a| [a[4], a[5], a[6], a[7]]);
                if let (Some(at), Some(mask)) = (part(n.at), part(n.mask)) {
                    all.extend(super::home(at, mask));
                }
                next = n.next;
            }
            freeifaddrs(first);
        }
        all
    }
}

#[cfg(not(any(windows, target_os = "linux", target_os = "android")))]
mod system {
    use std::net::{IpAddr, Ipv4Addr, UdpSocket};

    pub fn bind_port(port: u16) -> std::io::Result<UdpSocket> {
        UdpSocket::bind(("0.0.0.0", port))
    }
    /// La red por la que se sale a internet, como suelen ser las de casa. No se manda nada.
    pub fn homes() -> Vec<[Ipv4Addr; 2]> {
        let own = || -> std::io::Result<IpAddr> {
            let s = UdpSocket::bind("0.0.0.0:0")?;
            s.connect("1.1.1.1:53")?;
            Ok(s.local_addr()?.ip())
        };
        match own() {
            Ok(IpAddr::V4(at)) => super::home(at.octets(), [255, 255, 255, 0]).into_iter().collect(),
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wire::tests::wearing;

    #[test]
    fn neighbours_are_learnt_and_forgotten() {
        let (me, other, name) = (Key::xuid(1).unwrap(), Key::xuid(2).unwrap(), Key::name("Beto").unwrap());
        let (one, two) = (wearing(&[("cape", "cape-a")]), wearing(&[("cape", "cape-b")]));
        let mut lan = Lan::default();
        let mut take = |raw: &[Vec<u8>], now: f64| {
            let heard = raw.iter().map(|r| (SocketAddr::from(([10, 0, 0, 2], PORT)), r.clone())).collect();
            let changed = lan.take(heard, &[me], &one, now).0;
            let mut all: Vec<String> = lan.looks().map(|l| l.1.get("cape").unwrap().to_string()).collect();
            all.sort();
            (changed, all)
        };
        // Tu propio aviso también te llega: no cuenta.
        assert_eq!(take(&[packet(&[me], &one, false), b"otra cosa".to_vec(), b"LEXHERE3{".to_vec()], 0.0), (false, vec![]));
        assert!(take(&[packet(&[other, name], &one, false)], 1.0).0);
        assert!(!take(&[packet(&[other, name], &one, false)], 4.0).0);
        assert_eq!(take(&[packet(&[other, name], &two, false)], 5.0), (true, vec!["cape-b".into(); 2]));
        assert!(!take(&[], 12.0).0);
        assert_eq!(take(&[], 18.0), (true, vec![]));
    }

    /// Con todo puesto cabe en un solo paquete.
    #[test]
    fn it_fits_in_one_packet() {
        let all: Vec<(String, String)> = (0..20).map(|i| (format!("hueco-{i:02}"), format!("cosmetico-de-nombre-largo-{i:02}"))).collect();
        let look = wearing(&all.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect::<Vec<_>>());
        let me: Vec<Key> = (1..=MOST_ME as u64).filter_map(Key::xuid).collect();
        let raw = packet(&me, &look, true);
        assert!(raw.len() < 1400, "{}", raw.len());
        for raw in [back(&raw), raw] {
            let note = open(&raw).unwrap();
            assert_eq!((&note.me, &note.look, note.deaf), (&me, &look, true));
        }
    }

    /// Una red de mentira. A quien no oye solo le llega lo que le contestan a él, y durante tres
    /// segundos desde que ha dicho algo.
    struct Home(Vec<(Lan, Look, bool, f64)>, Vec<Vec<Mail>>, usize);

    impl Home {
        fn new(hears: &[bool]) -> Home {
            let one = |(i, h): (usize, &bool)| (Lan { homes: vec![[Ipv4Addr::new(10, 0, 0, i as u8 + 1), Ipv4Addr::new(10, 0, 0, 255)]], ..Lan::default() }, wearing(&[("cape", &format!("cape-{i}"))]), *h, -9.0);
            Home(hears.iter().enumerate().map(one).collect(), vec![Vec::new(); hears.len()], 0)
        }
        fn run(&mut self, from: f64, to: f64) {
            for tick in (from * 4.0) as usize..(to * 4.0) as usize {
                let now = tick as f64 / 4.0;
                for i in 0..self.0.len() {
                    let inbox = std::mem::take(&mut self.1[i]);
                    let (lan, look, ..) = &mut self.0[i];
                    let mail = lan.take(inbox, &[Key::xuid(i as u64 + 1).unwrap()], look, now).1;
                    let own = SocketAddr::from(([10, 0, 0, i as u8 + 1], PORT));
                    for (to, raw) in mail {
                        let all = to.ip() == Ipv4Addr::new(10, 0, 0, 255);
                        self.2 += usize::from(!all);
                        if all {
                            self.0[i].3 = now;
                        }
                        for j in 0..self.0.len() {
                            let mine = to.ip() == Ipv4Addr::new(10, 0, 0, j as u8 + 1);
                            if if all { self.0[j].2 || i == j } else { mine && (self.0[j].2 || now - self.0[j].3 < 3.0) } {
                                self.1[j].push((own, raw.clone()));
                            }
                        }
                    }
                }
            }
        }
        /// Lo que ve cada uno de los demás, en orden.
        fn seen(&self) -> Vec<Vec<String>> {
            let of = |lan: &Lan| (1..9).filter_map(|i| lan.looks().find(|l| Some(l.0) == Key::xuid(i))).map(|l| l.1.get("cape").unwrap().to_string()).collect();
            self.0.iter().map(|one| of(&one.0)).collect()
        }
    }

    #[test]
    fn whoever_cannot_hear_is_answered() {
        // Uno que oye y tres que no: basta para que todos se vean.
        let mut home = Home::new(&[true, false, false, false]);
        home.run(0.0, 6.0);
        assert_eq!(home.seen(), [["cape-1", "cape-2", "cape-3"], ["cape-0", "cape-2", "cape-3"], ["cape-0", "cape-1", "cape-3"], ["cape-0", "cape-1", "cape-2"]]);
        // Lo que se cambie llega a todos, y siguen viéndose aunque pase el tiempo.
        home.0[0].1 = wearing(&[("cape", "nueva")]);
        home.0[2].1 = wearing(&[("cape", "otra")]);
        home.run(6.0, 7.0);
        assert_eq!([&home.seen()[1][0], &home.seen()[3][0]], ["nueva", "nueva"]);
        home.run(7.0, 60.0);
        assert_eq!(home.seen()[1], ["nueva", "otra", "cape-3"]);
        // Al que se va se le olvida.
        home.0.pop();
        home.1.pop();
        home.run(60.0, 80.0);
        assert_eq!(home.seen(), [["cape-1", "otra"], ["nueva", "otra"], ["nueva", "cape-1"]]);
    }

    /// Si todos oyen, nadie contesta a nadie: con los avisos basta.
    #[test]
    fn a_healthy_network_is_quiet() {
        let mut home = Home::new(&[true; 6]);
        home.run(0.0, 4.0);
        assert!(home.seen().iter().all(|s| s.len() == 5));
        let before = home.2;
        home.run(4.0, 60.0);
        assert_eq!(home.2, before);
    }

    #[test]
    fn it_knows_its_networks() {
        let of = |at: [u8; 4], mask: [u8; 4]| home(at, mask).map(|h| h[1].octets());
        assert_eq!(of([192, 168, 1, 37], [255, 255, 255, 0]), Some([192, 168, 1, 255]));
        assert_eq!(of([26, 1, 2, 3], [255, 0, 0, 0]), Some([26, 255, 255, 255]));
        for (at, mask) in [([127, 0, 0, 1], [255, 0, 0, 0]), ([0; 4], [0; 4]), ([10, 0, 0, 1], [255; 4])] {
            assert_eq!(of(at, mask), None);
        }
        // Las de este equipo, si tiene alguna.
        assert!(system::homes().iter().all(|h| h[0] != h[1]));
    }

    /// Dos LeX en el mismo equipo comparten el puerto.
    #[test]
    fn two_of_them_share_the_port() {
        let port = UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let a = shared(port).unwrap();
        let b = shared(port).unwrap();
        a.send_to(b"hola", (Ipv4Addr::BROADCAST, port)).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(200));
        let mut buffer = [0; 16];
        for s in [&a, &b] {
            assert_eq!(s.recv(&mut buffer).unwrap(), 4);
        }
    }
}
