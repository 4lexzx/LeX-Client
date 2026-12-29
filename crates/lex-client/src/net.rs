//! El ping de verdad y la dirección del servidor, mirando pasar los paquetes.
//!
//! El juego habla con los servidores con RakNet: cada datagrama lleva un número
//! y el otro lado contesta con los números que ha recibido. Lo que tarda esa
//! contestación es el ping. Solo se miran las cabeceras; el contenido va
//! cifrado y no se toca.

use std::collections::{HashMap, VecDeque};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Networking::WinSock::*;
use windows::Win32::System::IO::OVERLAPPED;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::core::{PCSTR, s, w};

use crate::hook::{Original, inline};
use crate::{info, warning};

const DATA: u8 = 0x80;
const ACK: u8 = 0x40;
const NACK: u8 = 0x20;
/// Sin noticias en este tiempo, ya no estás conectado.
const GONE: f64 = 4.0;

struct Flow {
    /// Cuándo salió cada datagrama que falta por confirmar.
    sent: VecDeque<(u32, f64)>,
    trips: VecDeque<(f64, f32)>,
    heard: f64,
    packets: u64,
    since: f64,
}

#[derive(Default)]
struct Net {
    flows: HashMap<SocketAddr, Flow>,
    names: HashMap<IpAddr, String>,
}

static NET: Mutex<Option<Net>> = Mutex::new(None);
static READY: AtomicBool = AtomicBool::new(false);

fn with<R>(f: impl FnOnce(&mut Net) -> R) -> R {
    f(NET.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_default())
}

fn u24(b: &[u8]) -> Option<u32> {
    Some(u32::from_le_bytes([*b.first()?, *b.get(1)?, *b.get(2)?, 0]))
}

/// Los tramos de números que confirma un ACK.
fn confirmed(b: &[u8]) -> Vec<(u32, u32)> {
    let Some(count) = b.get(1..3).map(|c| u16::from_be_bytes([c[0], c[1]])) else { return Vec::new() };
    let mut rest = &b[3..];
    let mut out = Vec::new();
    for _ in 0..count.min(512) {
        let single = rest.first() == Some(&1);
        let Some(from) = rest.get(1..).and_then(u24) else { break };
        let to = if single { from } else { rest.get(4..).and_then(u24).unwrap_or(from) };
        rest = rest.get(if single { 4 } else { 7 }..).unwrap_or(&[]);
        out.push((from, to));
    }
    out
}

impl Net {
    fn sent(&mut self, to: SocketAddr, b: &[u8], now: f64) {
        let Some(&kind) = b.first() else { return };
        if kind & DATA == 0 || kind & (ACK | NACK) != 0 {
            return;
        }
        let Some(number) = b.get(1..).and_then(u24) else { return };
        self.flows.retain(|_, f| now - f.heard.max(f.since) < 30.0);
        if self.flows.len() > 32 {
            return;
        }
        let f = self.flows.entry(to).or_insert_with(|| Flow { sent: VecDeque::new(), trips: VecDeque::new(), heard: 0.0, packets: 0, since: now });
        f.sent.push_back((number, now));
        if f.sent.len() > 1024 {
            f.sent.pop_front();
        }
    }

    fn heard(&mut self, from: SocketAddr, b: &[u8], now: f64) {
        let Some(&kind) = b.first() else { return };
        let Some(f) = self.flows.get_mut(&from).filter(|_| kind & DATA != 0) else { return };
        f.heard = now;
        f.packets += 1;
        if kind & ACK == 0 {
            return;
        }
        for (low, high) in confirmed(b) {
            // Se mide con el último de cada tramo: los otros esperaron por él.
            if let Some((_, at)) = f.sent.iter().rev().find(|(n, _)| *n == high) {
                f.trips.push_back((now, ((now - at) * 1000.0) as f32));
            }
            f.sent.retain(|(n, _)| !(low..=high).contains(n));
        }
        while f.trips.len() > 64 || f.trips.front().is_some_and(|t| now - t.0 > 5.0) {
            f.trips.pop_front();
        }
    }

    /// El servidor con el que estás hablando.
    fn current(&self, now: f64) -> Option<(&SocketAddr, &Flow)> {
        self.flows.iter().filter(|(_, f)| now - f.heard < GONE && f.packets > 4).max_by(|a, b| a.1.heard.total_cmp(&b.1.heard))
    }

    fn ping(&self, now: f64) -> Option<u32> {
        let (_, f) = self.current(now)?;
        let mut all: Vec<f32> = f.trips.iter().map(|t| t.1).collect();
        if all.is_empty() {
            return None;
        }
        all.sort_by(f32::total_cmp);
        // El del medio: un paquete perdido no lo mueve.
        Some(all[all.len() / 2].round() as u32)
    }

    fn server(&self, now: f64) -> Option<String> {
        let (at, _) = self.current(now)?;
        Some(self.names.get(&at.ip()).cloned().unwrap_or_else(|| if matches!(at.port(), 19132 | 19133) { at.ip().to_string() } else { at.to_string() }))
    }
}

pub fn ready() -> bool {
    READY.load(Ordering::Relaxed)
}
/// Milisegundos de ida y vuelta, si estás en un servidor.
pub fn ping() -> Option<u32> {
    with(|n| n.ping(crate::now()))
}
pub fn server() -> Option<String> {
    with(|n| n.server(crate::now()))
}

unsafe fn address(at: *const SOCKADDR) -> Option<SocketAddr> {
    unsafe {
        let family = at.as_ref()?.sa_family;
        if family == AF_INET {
            let a = &*at.cast::<SOCKADDR_IN>();
            Some((Ipv4Addr::from(u32::from_be(a.sin_addr.S_un.S_addr)), u16::from_be(a.sin_port)).into())
        } else if family == AF_INET6 {
            let a = &*at.cast::<SOCKADDR_IN6>();
            let ip = Ipv6Addr::from(a.sin6_addr.u.Byte);
            // Muchas veces es una dirección normal escrita como IPv6.
            Some((ip.to_ipv4_mapped().map_or(IpAddr::V6(ip), IpAddr::V4), u16::from_be(a.sin6_port)).into())
        } else {
            None
        }
    }
}

/// Las primeras bytes bastan; un ACK con muchos tramos cabe de sobra.
unsafe fn head<'a>(data: *const u8, len: i32) -> &'a [u8] {
    if data.is_null() || len <= 0 { &[] } else { unsafe { std::slice::from_raw_parts(data, (len as usize).min(2048)) } }
}

unsafe fn went(to: *const SOCKADDR, data: *const u8, len: i32) {
    crate::log::guard("red", || unsafe {
        let b = head(data, len);
        if b.first().is_some_and(|k| k & DATA != 0)
            && let Some(to) = address(to)
        {
            with(|n| n.sent(to, b, crate::now()));
        }
    });
}
unsafe fn came(from: *const SOCKADDR, data: *const u8, len: i32) {
    crate::log::guard("red", || unsafe {
        let b = head(data, len);
        if b.first().is_some_and(|k| k & DATA != 0)
            && let Some(from) = address(from)
        {
            with(|n| n.heard(from, b, crate::now()));
        }
    });
}

static SEND: Original = Original::new();
static RECV: Original = Original::new();
static WSA_SEND: Original = Original::new();
static WSA_RECV: Original = Original::new();
static LOOKUP: Original = Original::new();
static LOOKUP_W: Original = Original::new();

type Send = unsafe extern "system" fn(SOCKET, *const u8, i32, i32, *const SOCKADDR, i32) -> i32;
type Recv = unsafe extern "system" fn(SOCKET, *mut u8, i32, i32, *mut SOCKADDR, *mut i32) -> i32;
type WsaSend = unsafe extern "system" fn(SOCKET, *const WSABUF, u32, *mut u32, u32, *const SOCKADDR, i32, *mut OVERLAPPED, *const ()) -> i32;
type WsaRecv = unsafe extern "system" fn(SOCKET, *const WSABUF, u32, *mut u32, *mut u32, *mut SOCKADDR, *mut i32, *mut OVERLAPPED, *const ()) -> i32;
type Lookup = unsafe extern "system" fn(*const u8, *const u8, *const ADDRINFOA, *mut *mut ADDRINFOA) -> i32;
type LookupW = unsafe extern "system" fn(*const u16, *const u16, *const ADDRINFOW, *mut *mut ADDRINFOW) -> i32;

unsafe extern "system" fn send(socket: SOCKET, data: *const u8, len: i32, flags: i32, to: *const SOCKADDR, size: i32) -> i32 {
    unsafe {
        went(to, data, len);
        SEND.get::<Send>()(socket, data, len, flags, to, size)
    }
}
unsafe extern "system" fn recv(socket: SOCKET, data: *mut u8, len: i32, flags: i32, from: *mut SOCKADDR, size: *mut i32) -> i32 {
    unsafe {
        let n = RECV.get::<Recv>()(socket, data, len, flags, from, size);
        // Quien llama puede mirar el error después: no se cambia.
        let error = WSAGetLastError();
        came(from, data, n);
        WSASetLastError(error.0);
        n
    }
}
unsafe extern "system" fn wsa_send(socket: SOCKET, buffers: *const WSABUF, count: u32, sent: *mut u32, flags: u32, to: *const SOCKADDR, size: i32, overlapped: *mut OVERLAPPED, done: *const ()) -> i32 {
    unsafe {
        if let Some(b) = buffers.as_ref().filter(|_| count > 0) {
            went(to, b.buf.0, b.len as i32);
        }
        WSA_SEND.get::<WsaSend>()(socket, buffers, count, sent, flags, to, size, overlapped, done)
    }
}
unsafe extern "system" fn wsa_recv(socket: SOCKET, buffers: *const WSABUF, count: u32, got: *mut u32, flags: *mut u32, from: *mut SOCKADDR, size: *mut i32, overlapped: *mut OVERLAPPED, done: *const ()) -> i32 {
    unsafe {
        let r = WSA_RECV.get::<WsaRecv>()(socket, buffers, count, got, flags, from, size, overlapped, done);
        let error = WSAGetLastError();
        if r == 0
            && let (Some(b), Some(n)) = (buffers.as_ref().filter(|_| count > 0), got.as_ref())
        {
            came(from, b.buf.0, (*n).min(b.len) as i32);
        }
        WSASetLastError(error.0);
        r
    }
}

fn remember(name: String, found: Vec<IpAddr>) {
    // Una dirección escrita con números ya es su propio nombre.
    if name.is_empty() || name.parse::<IpAddr>().is_ok() || name.eq_ignore_ascii_case("localhost") {
        return;
    }
    with(|n| {
        if n.names.len() > 512 {
            n.names.clear();
        }
        n.names.extend(found.into_iter().map(|ip| (ip, name.clone())));
    });
}

unsafe extern "system" fn lookup(name: *const u8, service: *const u8, hints: *const ADDRINFOA, out: *mut *mut ADDRINFOA) -> i32 {
    unsafe {
        let r = LOOKUP.get::<Lookup>()(name, service, hints, out);
        if r == 0 && !name.is_null() && !out.is_null() {
            crate::log::guard("nombres", || {
                let (mut at, mut ips) = (*out, Vec::new());
                while let Some(a) = at.as_ref() {
                    ips.extend(address(a.ai_addr).map(|a| a.ip()));
                    at = a.ai_next;
                }
                remember(PCSTR(name).to_string().unwrap_or_default(), ips);
            });
        }
        r
    }
}
unsafe extern "system" fn lookup_w(name: *const u16, service: *const u16, hints: *const ADDRINFOW, out: *mut *mut ADDRINFOW) -> i32 {
    unsafe {
        let r = LOOKUP_W.get::<LookupW>()(name, service, hints, out);
        if r == 0 && !name.is_null() && !out.is_null() {
            crate::log::guard("nombres", || {
                let (mut at, mut ips) = (*out, Vec::new());
                while let Some(a) = at.as_ref() {
                    ips.extend(address(a.ai_addr).map(|a| a.ip()));
                    at = a.ai_next;
                }
                remember(windows::core::PCWSTR(name).to_string().unwrap_or_default(), ips);
            });
        }
        r
    }
}

pub fn install() {
    let Ok(library) = (unsafe { LoadLibraryW(w!("ws2_32.dll")) }) else { return };
    let hook = |name: PCSTR, detour: *const (), original: &Original| {
        let Some(f) = (unsafe { GetProcAddress(library, name) }) else { return false };
        match unsafe { inline::install(f as *const u8, detour, original) } {
            Ok(()) => true,
            Err(e) => {
                warning!("red: {} {e:?}", unsafe { name.to_string() }.unwrap_or_default());
                false
            }
        }
    };
    let packets = [hook(s!("sendto"), send as *const (), &SEND), hook(s!("recvfrom"), recv as *const (), &RECV)];
    let more = [hook(s!("WSASendTo"), wsa_send as *const (), &WSA_SEND), hook(s!("WSARecvFrom"), wsa_recv as *const (), &WSA_RECV), hook(s!("getaddrinfo"), lookup as *const (), &LOOKUP), hook(s!("GetAddrInfoW"), lookup_w as *const (), &LOOKUP_W)];
    READY.store(packets.iter().all(|ok| *ok), Ordering::Relaxed);
    info!("red: {} de 6", packets.iter().chain(&more).filter(|ok| **ok).count());
}

/// Lo que se sabe ahora mismo, para las pruebas dentro del juego.
#[cfg(feature = "dev")]
pub fn describe() -> String {
    with(|n| {
        let now = crate::now();
        let flows: Vec<String> = n.flows.iter().map(|(a, f)| format!("{a}: {} recibidos, {} medidas, hace {:.1} s", f.packets, f.trips.len(), now - f.heard)).collect();
        format!("ping {:?} servidor {:?} nombres {} [{}]", n.ping(now), n.server(now), n.names.len(), flows.join("; "))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data(n: u32) -> Vec<u8> {
        let b = n.to_le_bytes();
        vec![0x84, b[0], b[1], b[2], 9, 9]
    }
    fn ack(ranges: &[(u32, u32)]) -> Vec<u8> {
        let mut out = vec![0xC0];
        out.extend((ranges.len() as u16).to_be_bytes());
        for (a, b) in ranges {
            out.push(u8::from(a == b));
            out.extend(&a.to_le_bytes()[..3]);
            if a != b {
                out.extend(&b.to_le_bytes()[..3]);
            }
        }
        out
    }

    #[test]
    fn ping_is_the_time_until_the_answer() {
        let mut n = Net::default();
        let at: SocketAddr = "51.0.0.7:19132".parse().unwrap();
        n.names.insert(at.ip(), "mc.ejemplo.net".into());
        let mut t = 100.0;
        assert_eq!((n.ping(t), n.server(t)), (None, None));
        for i in 0..40u32 {
            n.sent(at, &data(i * 2), t);
            n.sent(at, &data(i * 2 + 1), t + 0.002);
            // Uno de cada diez se pierde y llega mucho más tarde.
            let wait = if i % 10 == 9 { 0.400 } else { 0.034 };
            n.heard(at, &ack(&[(i * 2, i * 2 + 1)]), t + 0.002 + wait);
            t += 0.05;
        }
        assert_eq!((n.ping(t), n.server(t)), (Some(34), Some("mc.ejemplo.net".into())));
        assert_eq!(n.ping(t + 10.0), None);
    }

    #[test]
    fn other_traffic_is_ignored() {
        let mut n = Net::default();
        let at: SocketAddr = "8.8.8.8:53".parse().unwrap();
        n.sent(at, &[1, 2, 3], 1.0);
        n.sent(at, &ack(&[(1, 1)]), 1.0);
        assert!(n.flows.is_empty());
        // Un ACK a medias no se sale del mensaje.
        let whole = ack(&[(5, 5), (9, 12), (70000, 70001)]);
        assert_eq!(confirmed(&whole), [(5, 5), (9, 12), (70000, 70001)]);
        for cut in 0..whole.len() {
            confirmed(&whole[..cut]);
        }
    }

    #[test]
    fn measures_a_real_connection() {
        use std::net::UdpSocket;
        install();
        assert!(ready());
        let server = UdpSocket::bind("127.0.0.1:0").unwrap();
        let to = server.local_addr().unwrap();
        std::thread::spawn(move || {
            let mut b = [0u8; 64];
            while let Ok((_, from)) = server.recv_from(&mut b) {
                std::thread::sleep(std::time::Duration::from_millis(25));
                let n = u24(&b[1..]).unwrap();
                server.send_to(&ack(&[(n, n)]), from).unwrap();
            }
        });
        let client = UdpSocket::bind("127.0.0.1:0").unwrap();
        let mut b = [0u8; 64];
        for i in 0..12 {
            client.send_to(&data(i), to).unwrap();
            client.recv_from(&mut b).unwrap();
        }
        let ping = ping().unwrap();
        assert!((24..60).contains(&ping), "{ping}");
        assert_eq!(super::server(), Some(to.to_string()));
    }
}
