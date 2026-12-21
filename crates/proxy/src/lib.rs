//! The only way to the network, for the core and its helper processes.
//!
//! Phase 0 knows one allowed target: the local model server. A request to any other address is
//! refused before a connection is opened, and a stopped proxy sends nothing. There is no TLS and
//! no name resolution yet (E06).

mod wire;

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use ports_model::{HttpRequest, HttpResponse, Network, NetworkError};

/// How long opening a connection may take.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
/// How long the target may stay silent while sending or answering. A local model can think long.
const SILENCE_TIMEOUT: Duration = Duration::from_secs(120);
/// The largest answer that is accepted.
const MAX_RESPONSE_BYTES: u64 = 16 * 1024 * 1024;

/// The exit to the network with one allowed target.
pub struct Proxy {
    allowed: SocketAddr,
    running: AtomicBool,
}

impl Proxy {
    /// A running proxy that lets requests to `allowed` through and refuses all others.
    pub fn new(allowed: SocketAddr) -> Self {
        Self {
            allowed,
            running: AtomicBool::new(true),
        }
    }

    /// Stops the proxy for good. Every later request fails with `NotRunning`.
    pub fn shutdown(&self) {
        self.running.store(false, Ordering::SeqCst);
    }
}

impl Network for Proxy {
    fn send(&self, request: &HttpRequest) -> Result<HttpResponse, NetworkError> {
        if !self.running.load(Ordering::SeqCst) {
            return Err(NetworkError::NotRunning);
        }
        // The check comes first: a refused request never touches the network.
        if request.address != self.allowed {
            return Err(NetworkError::Refused);
        }
        let message = wire::encode(request)?;

        let mut stream = TcpStream::connect_timeout(&self.allowed, CONNECT_TIMEOUT)
            .map_err(|_| NetworkError::Unavailable)?;
        stream
            .set_read_timeout(Some(SILENCE_TIMEOUT))
            .and_then(|()| stream.set_write_timeout(Some(SILENCE_TIMEOUT)))
            .map_err(|_| NetworkError::Unavailable)?;
        stream
            .write_all(&message)
            .map_err(|_| NetworkError::Unavailable)?;

        // The request said `Connection: close`, so the answer ends when the target closes.
        let mut raw = Vec::new();
        let read = stream
            .take(MAX_RESPONSE_BYTES + 1)
            .read_to_end(&mut raw)
            .map_err(|_| NetworkError::Unavailable)?;
        if u64::try_from(read).map_or(true, |read| read > MAX_RESPONSE_BYTES) {
            return Err(NetworkError::Malformed);
        }
        wire::decode(&raw)
    }
}
