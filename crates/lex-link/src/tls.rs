//! Una conexión cifrada (`wss://`) para los sistemas que no traen una a mano.

use std::io::{Error, ErrorKind, Read, Result, Write};
use std::net::{Shutdown, TcpStream};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::Duration;

use rustls::pki_types::ServerName;
use rustls::{ClientConfig, ClientConnection, RootCertStore};

use crate::socket::Pipe;

/// Cifrar es de uno en uno; esperar a lo que llegue, no: así se puede hablar mientras se escucha.
pub struct Safe {
    tcp: TcpStream,
    tls: Mutex<ClientConnection>,
}

/// `ring` se compila igual en todas partes; la otra que hay pide más herramientas en Android.
#[allow(deprecated)]
fn config() -> std::result::Result<Arc<ClientConfig>, String> {
    static CONFIG: OnceLock<std::result::Result<Arc<ClientConfig>, String>> = OnceLock::new();
    let make = || {
        let roots = RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.into() };
        let config = ClientConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider())).with_safe_default_protocol_versions().map_err(|e| e.to_string())?;
        Ok(Arc::new(config.with_root_certificates(roots).with_no_client_auth()))
    };
    CONFIG.get_or_init(make).clone()
}

impl Safe {
    /// `host`, sin el puerto. El saludo se hace solo, con lo primero que se manda.
    pub fn new(tcp: TcpStream, host: &str) -> std::result::Result<Safe, String> {
        let name = ServerName::try_from(host.to_string()).map_err(|e| e.to_string())?;
        let tls = ClientConnection::new(config()?, name).map_err(|e| e.to_string())?;
        Ok(Safe { tcp, tls: Mutex::new(tls) })
    }
    fn lock(&self) -> MutexGuard<'_, ClientConnection> {
        self.tls.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn send(&self, tls: &mut ClientConnection) -> Result<()> {
        while tls.wants_write() {
            tls.write_tls(&mut &self.tcp)?;
        }
        Ok(())
    }
}

impl Pipe for Safe {
    fn take(&self, to: &mut [u8]) -> Result<usize> {
        let mut raw = [0; 8192];
        loop {
            match self.lock().reader().read(to) {
                Err(e) if e.kind() == ErrorKind::WouldBlock => {}
                done => return done,
            }
            let n = (&self.tcp).read(&mut raw)?;
            let (mut from, mut tls) = (&raw[..n], self.lock());
            if n == 0 {
                return Ok(0);
            }
            while !from.is_empty() {
                tls.read_tls(&mut from)?;
                let worked = tls.process_new_packets();
                // Si algo no cuadra, al otro lado se le dice qué.
                self.send(&mut tls)?;
                worked.map_err(|e| Error::new(ErrorKind::InvalidData, e))?;
            }
        }
    }
    fn put(&self, all: &[u8]) -> Result<()> {
        let mut tls = self.lock();
        tls.writer().write_all(all)?;
        self.send(&mut tls)
    }
    fn patience(&self, longest: Option<Duration>) -> Result<()> {
        self.tcp.set_read_timeout(longest)
    }
    fn shut(&self) {
        let mut tls = self.lock();
        tls.send_close_notify();
        _ = self.send(&mut tls);
        _ = self.tcp.shutdown(Shutdown::Both);
    }
}
