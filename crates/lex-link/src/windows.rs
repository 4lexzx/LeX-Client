//! La red del propio Windows (WinHTTP): conexiones cifradas y con el proxy del equipo, sin
//! llevar nada nuestro dentro.

use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::party::Line;

type Handle = *mut c_void;

#[link(name = "winhttp")]
unsafe extern "system" {
    fn WinHttpOpen(agent: *const u16, access: u32, proxy: *const u16, bypass: *const u16, flags: u32) -> Handle;
    fn WinHttpConnect(session: Handle, host: *const u16, port: u16, reserved: u32) -> Handle;
    fn WinHttpOpenRequest(connection: Handle, verb: *const u16, path: *const u16, version: *const u16, referrer: *const u16, accept: *const *const u16, flags: u32) -> Handle;
    fn WinHttpSetOption(to: Handle, option: u32, value: *const c_void, size: u32) -> i32;
    fn WinHttpSetTimeouts(to: Handle, resolve: i32, connect: i32, send: i32, receive: i32) -> i32;
    fn WinHttpSendRequest(request: Handle, headers: *const u16, size: u32, body: *const c_void, body_size: u32, total: u32, context: usize) -> i32;
    fn WinHttpReceiveResponse(request: Handle, reserved: *mut c_void) -> i32;
    fn WinHttpQueryHeaders(request: Handle, level: u32, name: *const u16, buffer: *mut c_void, size: *mut u32, index: *mut u32) -> i32;
    fn WinHttpReadData(request: Handle, buffer: *mut c_void, size: u32, read: *mut u32) -> i32;
    fn WinHttpWebSocketCompleteUpgrade(request: Handle, context: usize) -> Handle;
    fn WinHttpWebSocketSend(socket: Handle, kind: u32, data: *const c_void, size: u32) -> u32;
    fn WinHttpWebSocketReceive(socket: Handle, buffer: *mut c_void, size: u32, read: *mut u32, kind: *mut u32) -> u32;
    fn WinHttpWebSocketShutdown(socket: Handle, status: u16, reason: *const c_void, size: u32) -> u32;
    fn WinHttpCloseHandle(handle: Handle) -> i32;
}

/// El proxy, el que diga Windows.
const AUTOMATIC: u32 = 4;
const SECURE: u32 = 0x0080_0000;
const RECEIVE_TIMEOUT: u32 = 6;
const UPGRADE: u32 = 114;
const KEEP_ALIVE: u32 = 116;
const STATUS: u32 = 19 | 0x2000_0000;
const TIMED_OUT: u32 = 12002;
const TEXT: u32 = 2;
const TEXT_PART: u32 = 3;
/// Lo que se espera a quien no contesta, en milésimas, y cada cuánto se comprueba que la
/// conexión sigue viva.
const WAIT: i32 = 10_000;
const BEAT: u32 = 25_000;
/// Lo más largo que se acepta de una vez.
const LONGEST: usize = 256 * 1024;

struct Owned(Handle);
unsafe impl Send for Owned {}
unsafe impl Sync for Owned {}
impl Owned {
    fn new(h: Handle, what: &str) -> Result<Owned, String> {
        if h.is_null() { Err(failed(what)) } else { Ok(Owned(h)) }
    }
}
impl Drop for Owned {
    fn drop(&mut self) {
        unsafe { WinHttpCloseHandle(self.0) };
    }
}

fn failed(what: &str) -> String {
    format!("{what}: {}", std::io::Error::last_os_error().raw_os_error().unwrap_or(0))
}
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// Una petición ya contestada, con lo que tiene que seguir abierto mientras se use.
struct Request {
    request: Owned,
    _connection: Owned,
    _session: Owned,
}

fn request(address: &str, socket: bool) -> Result<Request, String> {
    let (scheme, rest) = address.split_once("://").ok_or("dirección sin protocolo")?;
    let secure = matches!(scheme, "wss" | "https");
    let (host, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
    let (host, port) = match host.rsplit_once(':') {
        Some((h, p)) => (h, p.parse().map_err(|_| "puerto ilegible")?),
        None => (host, if secure { 443 } else { 80 }),
    };
    let ok = |r: i32, what: &str| if r != 0 { Ok(()) } else { Err(failed(what)) };
    unsafe {
        let session = Owned::new(WinHttpOpen(wide("LeX Client").as_ptr(), AUTOMATIC, null(), null(), 0), "sesión")?;
        ok(WinHttpSetTimeouts(session.0, WAIT, WAIT, WAIT, WAIT), "tiempos")?;
        let connection = Owned::new(WinHttpConnect(session.0, wide(host).as_ptr(), port, 0), "conexión")?;
        let path = if path.is_empty() { "/" } else { path };
        let request = Owned::new(WinHttpOpenRequest(connection.0, wide("GET").as_ptr(), wide(path).as_ptr(), null(), null(), null(), if secure { SECURE } else { 0 }), "petición")?;
        if socket {
            ok(WinHttpSetOption(request.0, UPGRADE, null(), 0), "websocket")?;
        }
        ok(WinHttpSendRequest(request.0, null(), 0, null(), 0, 0, 0), "envío")?;
        ok(WinHttpReceiveResponse(request.0, null_mut()), "respuesta")?;
        let (mut status, mut size) = (0u32, 4u32);
        ok(WinHttpQueryHeaders(request.0, STATUS, null(), (&raw mut status).cast(), &mut size, null_mut()), "estado")?;
        let wanted = if socket { 101 } else { 200 };
        if status != wanted {
            return Err(format!("contesta {status}"));
        }
        Ok(Request { request, _connection: connection, _session: session })
    }
}

/// Un archivo pequeño de internet.
pub fn get(address: &str) -> Result<Vec<u8>, String> {
    let r = request(address, false)?;
    let mut all = Vec::new();
    let mut part = [0u8; 8192];
    loop {
        let mut n = 0;
        if unsafe { WinHttpReadData(r.request.0, part.as_mut_ptr().cast(), part.len() as u32, &mut n) } == 0 {
            return Err(failed("lectura"));
        }
        if n == 0 {
            return Ok(all);
        }
        all.extend_from_slice(&part[..n as usize]);
        if all.len() > LONGEST {
            return Err("demasiado largo".into());
        }
    }
}

struct Web {
    // Se cierran en este orden: primero la conversación y luego lo demás.
    socket: Owned,
    leaving: AtomicBool,
    _request: Request,
}

pub fn dial(address: &str) -> Result<Arc<dyn Line>, String> {
    let request = request(address, true)?;
    unsafe {
        let socket = Owned::new(WinHttpWebSocketCompleteUpgrade(request.request.0, 0), "cambio a websocket")?;
        WinHttpSetOption(socket.0, KEEP_ALIVE, (&BEAT as *const u32).cast(), 4);
        // Cada poco deja de esperar, para poder irse aunque nadie conteste.
        WinHttpSetOption(socket.0, RECEIVE_TIMEOUT, (&WAIT as *const i32).cast(), 4);
        Ok(Arc::new(Web { socket, leaving: AtomicBool::new(false), _request: request }))
    }
}

impl Line for Web {
    fn say(&self, text: &str) -> bool {
        !self.leaving.load(Ordering::Relaxed) && unsafe { WinHttpWebSocketSend(self.socket.0, TEXT, text.as_ptr().cast(), text.len() as u32) == 0 }
    }
    fn listen(&self) -> Option<String> {
        let mut all = Vec::new();
        let mut part = vec![0u8; 16 * 1024];
        loop {
            let (mut n, mut kind) = (0, 0);
            let r = unsafe { WinHttpWebSocketReceive(self.socket.0, part.as_mut_ptr().cast(), part.len() as u32, &mut n, &mut kind) };
            if r == TIMED_OUT && !self.leaving.load(Ordering::Relaxed) {
                continue;
            }
            if r != 0 || !matches!(kind, TEXT | TEXT_PART) || all.len() > LONGEST {
                return None;
            }
            all.extend_from_slice(&part[..n as usize]);
            if kind == TEXT {
                return String::from_utf8(all).ok();
            }
        }
    }
    fn hang_up(&self) {
        if !self.leaving.swap(true, Ordering::Relaxed) {
            unsafe { WinHttpWebSocketShutdown(self.socket.0, 1000, null(), 0) };
        }
    }
}
