//! The network port keeps its contract on both sides (E02-T07, E02-C23).
#![allow(non_snake_case)] // criterion IDs in test names

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::thread;

use ports_model::contract::{network_fails_with, network_returns_the_answer};
use ports_model::fakes::FakeNetwork;
use ports_model::{Network, NetworkError};
use proxy::Proxy;

/// A server on a free loopback port that answers one request with status 200 and `body`.
fn serve_once(body: &[u8]) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let mut reply =
        format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", body.len()).into_bytes();
    reply.extend_from_slice(body);
    thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut buffer = [0_u8; 4096];
            let _ = stream.read(&mut buffer);
            let _ = stream.write_all(&reply);
        }
    });
    address
}

/// An address on which nothing listens.
fn closed_address() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.local_addr().unwrap()
}

fn fake_answering(body: &[u8]) -> (Box<dyn Network>, SocketAddr) {
    (Box::new(FakeNetwork::replying(body)), closed_address())
}

fn fake_failing(error: NetworkError) -> (Box<dyn Network>, SocketAddr) {
    (Box::new(FakeNetwork::failing(error)), closed_address())
}

fn real_answering(body: &[u8]) -> (Box<dyn Network>, SocketAddr) {
    let address = serve_once(body);
    (Box::new(Proxy::new(address)), address)
}

fn real_failing(error: NetworkError) -> (Box<dyn Network>, SocketAddr) {
    match error {
        // The proxy is told to allow another address than the one asked for.
        NetworkError::Refused => (Box::new(Proxy::new(closed_address())), serve_once(b"x")),
        // The address is allowed, but nothing listens there.
        _ => {
            let address = closed_address();
            (Box::new(Proxy::new(address)), address)
        }
    }
}

#[test]
fn E02_C23_the_fake_network_keeps_the_contract() {
    network_returns_the_answer(&fake_answering);
    network_fails_with(&fake_failing, NetworkError::Refused);
    network_fails_with(&fake_failing, NetworkError::Unavailable);
}

#[test]
fn E02_C23_the_proxy_keeps_the_contract() {
    network_returns_the_answer(&real_answering);
    network_fails_with(&real_failing, NetworkError::Refused);
    network_fails_with(&real_failing, NetworkError::Unavailable);
}
