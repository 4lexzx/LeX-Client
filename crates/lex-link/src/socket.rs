//! Un WebSocket sencillo (RFC 6455) sobre una conexión ya abierta. Lo usan el servicio en un
//! equipo propio, las pruebas y quien no tenga uno en su sistema.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::io::{Error, ErrorKind, Read, Result, Write};
use std::net::{Shutdown, TcpStream, ToSocketAddrs};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::hash::{base64, sha1, sha256};
use crate::party::Line;

/// Lo más largo que se acepta de una vez.
const LONGEST: usize = 256 * 1024;
const TEXT: u8 = 1;
const CLOSE: u8 = 8;
const PING: u8 = 9;
const PONG: u8 = 10;

/// Un número al azar, del propio sistema.
pub fn random() -> u64 {
    RandomState::new().build_hasher().finish()
}
/// Treinta y dos bytes que nadie puede adivinar.
pub fn secret() -> [u8; 32] {
    let all: Vec<u8> = (0..8).flat_map(|i| {
        let mut h = RandomState::new().build_hasher();
        h.write_u64(i);
        h.finish().to_le_bytes()
    }).collect();
    sha256(&all)
}

/// Un trozo completo, listo para mandar. Los del cliente van tapados con una máscara.
pub fn frame(kind: u8, data: &[u8], masked: bool) -> Vec<u8> {
    let mut out = vec![0x80 | kind];
    let top = if masked { 0x80 } else { 0 };
    match data.len() {
        n @ 0..=125 => out.push(top | n as u8),
        n @ 126..=0xFFFF => {
            out.push(top | 126);
            out.extend((n as u16).to_be_bytes());
        }
        n => {
            out.push(top | 127);
            out.extend((n as u64).to_be_bytes());
        }
    }
    if masked {
        let mask = (random() as u32).to_ne_bytes();
        out.extend(mask);
        out.extend(data.iter().zip(mask.iter().cycle()).map(|(b, m)| b ^ m));
    } else {
        out.extend(data);
    }
    out
}

#[derive(Debug, PartialEq)]
pub enum Message {
    Text(String),
    Ping(Vec<u8>),
    Pong,
    Close,
}

fn wrong(why: &str) -> Error {
    Error::new(ErrorKind::InvalidData, why)
}

/// El siguiente mensaje entero. `begun` guarda los trozos de uno que llega partido.
pub fn read(from: &mut impl Read, begun: &mut Vec<u8>) -> Result<Message> {
    loop {
        let mut head = [0; 2];
        from.read_exact(&mut head)?;
        let (last, kind) = (head[0] & 0x80 != 0, head[0] & 15);
        let size = match head[1] & 127 {
            126 => {
                let mut b = [0; 2];
                from.read_exact(&mut b)?;
                u16::from_be_bytes(b) as usize
            }
            127 => {
                let mut b = [0; 8];
                from.read_exact(&mut b)?;
                usize::try_from(u64::from_be_bytes(b)).map_err(|_| wrong("demasiado largo"))?
            }
            n => n as usize,
        };
        if size + begun.len() > LONGEST || (kind >= CLOSE && (size > 125 || !last)) {
            return Err(wrong("demasiado largo"));
        }
        let mut mask = [0; 4];
        if head[1] & 0x80 != 0 {
            from.read_exact(&mut mask)?;
        }
        let mut data = vec![0; size];
        from.read_exact(&mut data)?;
        data.iter_mut().zip(mask.iter().cycle()).for_each(|(b, m)| *b ^= m);
        match kind {
            0 | TEXT => {
                begun.append(&mut data);
                if last {
                    return String::from_utf8(std::mem::take(begun)).map(Message::Text).map_err(|_| wrong("no es texto"));
                }
            }
            CLOSE => return Ok(Message::Close),
            PING => return Ok(Message::Ping(data)),
            PONG => return Ok(Message::Pong),
            _ => return Err(wrong("no es texto")),
        }
    }
}

fn accept(key: &str) -> String {
    base64(&sha1(format!("{key}258EAFA5-E914-47DA-95CA-C5AB0DC85B11").as_bytes()))
}
fn header<'a>(all: &'a str, name: &str) -> Option<&'a str> {
    all.lines().skip(1).filter_map(|l| l.split_once(':')).find(|(n, _)| n.trim().eq_ignore_ascii_case(name)).map(|(_, v)| v.trim())
}
/// La cabecera de una petición o de su respuesta.
pub fn heading(from: &mut impl Read) -> Result<String> {
    let mut all = Vec::new();
    let mut one = [0];
    while !all.ends_with(b"\r\n\r\n") {
        from.read_exact(&mut one)?;
        all.push(one[0]);
        if all.len() > 16 * 1024 {
            return Err(wrong("cabecera demasiado larga"));
        }
    }
    String::from_utf8(all).map_err(|_| wrong("cabecera ilegible"))
}
/// Lo que contesta el servicio a quien quiere un WebSocket; `None` si pide otra cosa.
pub fn welcome(request: &str) -> Option<String> {
    let key = header(request, "Sec-WebSocket-Key").filter(|_| header(request, "Upgrade").is_some_and(|u| u.eq_ignore_ascii_case("websocket")))?;
    Some(format!("HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {}\r\n\r\n", accept(key)))
}

/// Por donde se habla y se escucha a la vez, cifrado o no.
pub trait Pipe: Send + Sync {
    /// Lo siguiente que llegue. Solo lo usa quien escucha.
    fn take(&self, to: &mut [u8]) -> Result<usize>;
    fn put(&self, all: &[u8]) -> Result<()>;
    fn patience(&self, longest: Option<Duration>) -> Result<()>;
    fn shut(&self);
}

impl Pipe for TcpStream {
    fn take(&self, to: &mut [u8]) -> Result<usize> {
        let mut this = self;
        this.read(to)
    }
    fn put(&self, all: &[u8]) -> Result<()> {
        let mut this = self;
        this.write_all(all)
    }
    fn patience(&self, longest: Option<Duration>) -> Result<()> {
        self.set_read_timeout(longest)
    }
    fn shut(&self) {
        _ = self.shutdown(Shutdown::Both);
    }
}

/// Lo que se espera a que contesten al llamar.
const PATIENCE: Duration = Duration::from_secs(10);
/// Tras este silencio se pregunta si hay alguien. A la tercera sin respuesta, no lo hay.
const SILENCE: Duration = Duration::from_secs(25);

/// Lo que llega. Con una conversación abierta, un silencio no es el final.
struct Ear<'a>(&'a dyn Pipe, Option<&'a Talk>);
impl Read for Ear<'_> {
    fn read(&mut self, to: &mut [u8]) -> Result<usize> {
        let mut asked = 0;
        loop {
            match (self.0.take(to), self.1) {
                (Err(e), Some(talk)) if asked < 2 && matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                    asked += 1;
                    talk.put(PING, b"");
                }
                (done, _) => return done,
            }
        }
    }
}

/// Una conversación ya abierta.
struct Talk {
    pipe: Box<dyn Pipe>,
    begun: Mutex<Vec<u8>>,
    /// Los mensajes salen enteros, uno detrás de otro.
    turn: Mutex<()>,
}

/// Llama a una dirección `ws://`, para hablar con un servicio en el mismo equipo, o `wss://`
/// si se compila con `tls`.
pub fn dial(address: &str) -> std::result::Result<Arc<dyn Line>, String> {
    let (safe, rest) = match (address.strip_prefix("ws://"), address.strip_prefix("wss://")) {
        (Some(rest), _) => (false, rest),
        (_, Some(rest)) if cfg!(feature = "tls") => (true, rest),
        _ => return Err("esa dirección no se puede usar aquí".into()),
    };
    let (host, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
    let (name, port) = host.rsplit_once(':').and_then(|(n, p)| Some((n, p.parse().ok()?))).unwrap_or((host, if safe { 443 } else { 80 }));
    let tcp = call(name, port).map_err(|e| e.to_string())?;
    #[cfg(feature = "tls")]
    let pipe: Box<dyn Pipe> = if safe { Box::new(crate::tls::Safe::new(tcp, name)?) } else { Box::new(tcp) };
    #[cfg(not(feature = "tls"))]
    let pipe: Box<dyn Pipe> = Box::new(tcp);
    open(&*pipe, host, if path.is_empty() { "/" } else { path }).map_err(|e| e.to_string())?;
    Ok(Arc::new(Talk { pipe, begun: Mutex::default(), turn: Mutex::default() }))
}

/// Un nombre puede tener varias direcciones, y no todas llevar a algún sitio desde aquí.
fn call(name: &str, port: u16) -> Result<TcpStream> {
    let mut last = wrong("esa dirección no existe");
    for at in (name, port).to_socket_addrs()? {
        match TcpStream::connect_timeout(&at, PATIENCE) {
            Ok(tcp) => {
                tcp.set_nodelay(true)?;
                tcp.set_write_timeout(Some(PATIENCE))?;
                return Ok(tcp);
            }
            Err(e) => last = e,
        }
    }
    Err(last)
}

fn open(pipe: &dyn Pipe, host: &str, path: &str) -> Result<()> {
    pipe.patience(Some(PATIENCE))?;
    let key = base64(&secret()[..16]);
    pipe.put(format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: {key}\r\n\r\n").as_bytes())?;
    let answer = heading(&mut Ear(pipe, None))?;
    if !answer.starts_with("HTTP/1.1 101") || header(&answer, "Sec-WebSocket-Accept") != Some(&accept(&key)) {
        return Err(wrong(answer.lines().next().unwrap_or_default()));
    }
    pipe.patience(Some(SILENCE))
}

impl Talk {
    fn put(&self, kind: u8, data: &[u8]) -> bool {
        let _turn = self.turn.lock().unwrap_or_else(|e| e.into_inner());
        self.pipe.put(&frame(kind, data, true)).is_ok()
    }
}

impl Line for Talk {
    fn say(&self, text: &str) -> bool {
        self.put(TEXT, text.as_bytes())
    }
    fn listen(&self) -> Option<String> {
        let mut begun = self.begun.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            match read(&mut Ear(&*self.pipe, Some(self)), &mut begun).ok()? {
                Message::Text(text) => return Some(text),
                Message::Ping(data) => _ = self.put(PONG, &data),
                Message::Pong => {}
                Message::Close => return None,
            }
        }
    }
    fn hang_up(&self) {
        self.put(CLOSE, &1000u16.to_be_bytes());
        self.pipe.shut();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_goes_out_comes_in() {
        for masked in [false, true] {
            for size in [0, 1, 125, 126, 300, 0xFFFF, 0x1_0000, 200_000] {
                let text = "ñ".repeat(size / 2) + &"a".repeat(size % 2);
                let raw = frame(TEXT, text.as_bytes(), masked);
                assert_eq!(read(&mut raw.as_slice(), &mut Vec::new()).unwrap(), Message::Text(text));
            }
        }
        // Partido en dos y con un latido en medio.
        let mut raw = frame(TEXT, b"ho", false);
        raw[0] &= 0x7F;
        raw.extend(frame(PING, b"x", true));
        let mut end = frame(0, b"la", false);
        raw.append(&mut end);
        let (mut from, mut begun) = (raw.as_slice(), Vec::new());
        assert_eq!(read(&mut from, &mut begun).unwrap(), Message::Ping(b"x".to_vec()));
        assert_eq!(read(&mut from, &mut begun).unwrap(), Message::Text("hola".into()));
        assert!(read(&mut from, &mut begun).is_err());
    }

    #[test]
    fn nothing_huge_or_odd_gets_in() {
        let mut huge = vec![0x81, 127];
        huge.extend(u64::MAX.to_be_bytes());
        assert!(read(&mut huge.as_slice(), &mut Vec::new()).is_err());
        assert!(read(&mut frame(2, b"binario", false).as_slice(), &mut Vec::new()).is_err());
        assert!(read(&mut frame(TEXT, &[0xFF, 0xFE], false).as_slice(), &mut Vec::new()).is_err());
        assert!(read(&mut frame(PING, &[0; 126], false).as_slice(), &mut Vec::new()).is_err());
    }

    #[test]
    fn it_says_hello_like_everyone() {
        let request = "GET /v1 HTTP/1.1\r\nHost: a\r\nupgrade: WebSocket\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n";
        assert!(welcome(request).unwrap().contains("Accept: s3pPLMBiTxaQ9kYGzzhZRbK+xOo=\r\n"));
        assert_eq!(welcome("GET / HTTP/1.1\r\nHost: a\r\n\r\n"), None);
        assert_ne!(secret(), secret());
    }
}
