//! The way out to the network. Only the proxy implements it.

use std::net::SocketAddr;

/// The HTTP method of a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
}

/// A request to one address. The address is an IP and a port: names are not resolved here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRequest {
    pub method: Method,
    pub address: SocketAddr,
    /// Path and query, starting with `/`.
    pub path: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

/// The whole answer to a request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponse {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

/// Why a request got no answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum NetworkError {
    /// The address is not on the allow list. No connection was opened.
    #[error("the address is not allowed")]
    Refused,
    /// The request is not well formed, for example a header with a line break. Nothing was sent.
    #[error("the request is not well formed")]
    InvalidRequest,
    /// The proxy is not running. No connection was opened.
    #[error("the network proxy is not running")]
    NotRunning,
    /// The target cannot be reached or did not answer in time.
    #[error("the target cannot be reached")]
    Unavailable,
    /// The answer is not a valid HTTP response or is too large.
    #[error("the answer is not a valid response")]
    Malformed,
}

/// The only exit to the network. Whatever cannot be sent here does not leave the core.
pub trait Network: Send + Sync {
    /// Sends `request` and waits for the whole answer.
    fn send(&self, request: &HttpRequest) -> Result<HttpResponse, NetworkError>;
}
