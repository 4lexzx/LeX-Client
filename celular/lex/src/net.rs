//! El ping de verdad y la dirección del servidor, mirando pasar los paquetes.
//!
//! El juego habla con los servidores con RakNet: cada datagrama lleva un número
//! y el otro lado contesta con los números que ha recibido. Lo que tarda esa
//! contestación es el ping. Solo se miran las cabeceras; el contenido va
//! cifrado y no se toca.
#![cfg_attr(not(target_os = "android"), allow(dead_code))]

use std::collections::{HashMap, VecDeque};
use std::net::{IpAddr, SocketAddr};
use std::sync::Mutex;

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

/// Milisegundos de ida y vuelta, si estás en un servidor.
pub fn ping() -> Option<u32> {
    with(|n| n.ping(crate::now()))
}
pub fn server() -> Option<String> {
    with(|n| n.server(crate::now()))
}

/// Las direcciones que Android dio para un nombre.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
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

#[cfg(target_os = "android")]
pub use hooks::install;

/// Las llamadas del juego a la red. Primero se hace siempre la de verdad.
#[cfg(target_os = "android")]
mod hooks {
    use std::ffi::{CStr, c_char, c_int, c_void};
    use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

    use libc::{addrinfo, msghdr, size_t, sockaddr, socklen_t, ssize_t};

    use super::{DATA, remember, with};
    use crate::hook::{GAME, Original, import};
    use crate::{info, warning};

    unsafe fn address(at: *const sockaddr) -> Option<SocketAddr> {
        unsafe {
            match i32::from(at.as_ref()?.sa_family) {
                libc::AF_INET => {
                    let a = at.cast::<libc::sockaddr_in>().read_unaligned();
                    Some((Ipv4Addr::from(u32::from_be(a.sin_addr.s_addr)), u16::from_be(a.sin_port)).into())
                }
                libc::AF_INET6 => {
                    let a = at.cast::<libc::sockaddr_in6>().read_unaligned();
                    let ip = Ipv6Addr::from(a.sin6_addr.s6_addr);
                    // Muchas veces es una dirección normal escrita como IPv6.
                    Some((ip.to_ipv4_mapped().map_or(IpAddr::V6(ip), IpAddr::V4), u16::from_be(a.sin6_port)).into())
                }
                _ => None,
            }
        }
    }

    /// Los primeros bytes bastan; un ACK con muchos tramos cabe de sobra.
    unsafe fn head<'a>(data: *const c_void, len: ssize_t) -> &'a [u8] {
        if data.is_null() || len <= 0 { &[] } else { unsafe { std::slice::from_raw_parts(data.cast(), (len as usize).min(2048)) } }
    }

    unsafe fn passed(at: *const sockaddr, data: *const c_void, len: ssize_t, out: bool) {
        crate::log::guard("red", || unsafe {
            let b = head(data, len);
            if b.first().is_some_and(|k| k & DATA != 0)
                && let Some(at) = address(at)
            {
                let now = crate::now();
                with(|n| if out { n.sent(at, b, now) } else { n.heard(at, b, now) });
            }
        });
    }

    /// Lo mismo cuando va en varios trozos: la cabecera está en el primero.
    unsafe fn bundle(m: *const msghdr, len: ssize_t, out: bool) {
        unsafe {
            if let Some(m) = m.as_ref().filter(|m| m.msg_iovlen > 0 && !m.msg_iov.is_null()) {
                let first = &*m.msg_iov;
                passed(m.msg_name.cast(), first.iov_base, len.min(first.iov_len as ssize_t), out);
            }
        }
    }

    static SEND: Original = Original::new();
    static SEND_CHK: Original = Original::new();
    static RECV: Original = Original::new();
    static RECV_CHK: Original = Original::new();
    static SEND_MSG: Original = Original::new();
    static RECV_MSG: Original = Original::new();
    static LOOKUP: Original = Original::new();

    type Send = unsafe extern "C" fn(c_int, *const c_void, size_t, c_int, *const sockaddr, socklen_t) -> ssize_t;
    type SendChk = unsafe extern "C" fn(c_int, *const c_void, size_t, size_t, c_int, *const sockaddr, socklen_t) -> ssize_t;
    type Recv = unsafe extern "C" fn(c_int, *mut c_void, size_t, c_int, *mut sockaddr, *mut socklen_t) -> ssize_t;
    type RecvChk = unsafe extern "C" fn(c_int, *mut c_void, size_t, size_t, c_int, *mut sockaddr, *mut socklen_t) -> ssize_t;
    type SendMsg = unsafe extern "C" fn(c_int, *const msghdr, c_int) -> ssize_t;
    type RecvMsg = unsafe extern "C" fn(c_int, *mut msghdr, c_int) -> ssize_t;
    type Lookup = unsafe extern "C" fn(*const c_char, *const c_char, *const addrinfo, *mut *mut addrinfo) -> c_int;

    unsafe extern "C" fn send(s: c_int, data: *const c_void, len: size_t, flags: c_int, to: *const sockaddr, to_len: socklen_t) -> ssize_t {
        unsafe {
            passed(to, data, len as ssize_t, true);
            SEND.get::<Send>()(s, data, len, flags, to, to_len)
        }
    }
    unsafe extern "C" fn send_chk(s: c_int, data: *const c_void, len: size_t, room: size_t, flags: c_int, to: *const sockaddr, to_len: socklen_t) -> ssize_t {
        unsafe {
            passed(to, data, len as ssize_t, true);
            SEND_CHK.get::<SendChk>()(s, data, len, room, flags, to, to_len)
        }
    }
    unsafe extern "C" fn recv(s: c_int, data: *mut c_void, len: size_t, flags: c_int, from: *mut sockaddr, from_len: *mut socklen_t) -> ssize_t {
        unsafe {
            let got = RECV.get::<Recv>()(s, data, len, flags, from, from_len);
            // Nada de lo de aquí puede cambiar el error que el juego mira después.
            if got > 0 {
                passed(from, data, got, false);
            }
            got
        }
    }
    unsafe extern "C" fn recv_chk(s: c_int, data: *mut c_void, len: size_t, room: size_t, flags: c_int, from: *mut sockaddr, from_len: *mut socklen_t) -> ssize_t {
        unsafe {
            let got = RECV_CHK.get::<RecvChk>()(s, data, len, room, flags, from, from_len);
            if got > 0 {
                passed(from, data, got, false);
            }
            got
        }
    }
    unsafe extern "C" fn send_msg(s: c_int, m: *const msghdr, flags: c_int) -> ssize_t {
        unsafe {
            bundle(m, ssize_t::MAX, true);
            SEND_MSG.get::<SendMsg>()(s, m, flags)
        }
    }
    unsafe extern "C" fn recv_msg(s: c_int, m: *mut msghdr, flags: c_int) -> ssize_t {
        unsafe {
            let got = RECV_MSG.get::<RecvMsg>()(s, m, flags);
            if got > 0 {
                bundle(m, got, false);
            }
            got
        }
    }
    unsafe extern "C" fn lookup(name: *const c_char, service: *const c_char, hints: *const addrinfo, out: *mut *mut addrinfo) -> c_int {
        unsafe {
            let result = LOOKUP.get::<Lookup>()(name, service, hints, out);
            if result == 0 && !name.is_null() && !out.is_null() {
                crate::log::guard("nombre de servidor", || {
                    let (mut found, mut at) = (Vec::new(), *out);
                    while let Some(a) = at.as_ref() {
                        found.extend(address(a.ai_addr).map(|s| s.ip()));
                        at = a.ai_next;
                    }
                    remember(CStr::from_ptr(name).to_string_lossy().into_owned(), found);
                });
            }
            result
        }
    }

    pub fn install() {
        let all: [(&CStr, *const (), &Original); 7] = [
            (c"sendto", send as *const (), &SEND),
            (c"__sendto_chk", send_chk as *const (), &SEND_CHK),
            (c"recvfrom", recv as *const (), &RECV),
            (c"__recvfrom_chk", recv_chk as *const (), &RECV_CHK),
            (c"sendmsg", send_msg as *const (), &SEND_MSG),
            (c"recvmsg", recv_msg as *const (), &RECV_MSG),
            (c"getaddrinfo", lookup as *const (), &LOOKUP),
        ];
        let done: Vec<_> = all.into_iter().filter(|(name, detour, original)| unsafe { import(GAME, name, *detour, original) }).map(|(name, ..)| name.to_string_lossy()).collect();
        let both = done.iter().any(|n| n.contains("send")) && done.iter().any(|n| n.contains("recv"));
        if both {
            info!("ping y servidor listos ({})", done.join(", "));
        } else {
            warning!("ping y servidor: el juego usa la red de otra forma ({})", done.join(", "));
        }
    }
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
}
