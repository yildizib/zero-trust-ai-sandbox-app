//! Acceptance tests of the proxy with one allowed target (E02-T02).
#![allow(non_snake_case)] // criterion IDs in test names

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use ports_model::{HttpRequest, Method, Network, NetworkError};
use proxy::Proxy;

/// A server on a free loopback port that answers one request with `reply` and reports what it got.
fn serve_once(reply: &'static [u8]) -> (SocketAddr, mpsc::Receiver<Vec<u8>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut received = Vec::new();
            let mut buffer = [0_u8; 4096];
            // The request ends after its header and the announced body; the test bodies are small.
            while let Ok(read) = stream.read(&mut buffer) {
                received.extend_from_slice(&buffer[..read]);
                if read < buffer.len() {
                    break;
                }
            }
            let _ = stream.write_all(reply);
            let _ = sender.send(received);
        }
    });
    (address, receiver)
}

/// A listener that only counts the connections made to it.
fn count_connections() -> (SocketAddr, mpsc::Receiver<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        while listener.accept().is_ok() {
            if sender.send(()).is_err() {
                break;
            }
        }
    });
    (address, receiver)
}

fn post(address: SocketAddr) -> HttpRequest {
    HttpRequest {
        method: Method::Post,
        address,
        path: "/v1/chat/completions".to_owned(),
        headers: vec![("Content-Type".to_owned(), "application/json".to_owned())],
        body: b"{\"hello\":true}".to_vec(),
    }
}

const OK_REPLY: &[u8] =
    b"HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 2\r\n\r\nhi";

#[test]
fn E02_C4_a_request_to_the_configured_address_succeeds() {
    let (address, received) = serve_once(OK_REPLY);
    let proxy = Proxy::new(address);
    let response = proxy.send(&post(address)).unwrap();
    assert_eq!(response.status, 200);
    assert_eq!(response.body, b"hi");
    assert!(response
        .headers
        .iter()
        .any(|(name, value)| name.eq_ignore_ascii_case("content-type") && value == "text/plain"));

    let sent = String::from_utf8(received.recv_timeout(Duration::from_secs(5)).unwrap()).unwrap();
    assert!(sent.starts_with("POST /v1/chat/completions HTTP/1.1\r\n"));
    assert!(sent.contains("Content-Length: 14\r\n"));
    assert!(sent.contains("Connection: close\r\n"));
    assert!(sent.ends_with("{\"hello\":true}"));
}

#[test]
fn E02_C4_a_chunked_answer_is_put_together() {
    let (address, _received) = serve_once(
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabc\r\n2\r\nde\r\n0\r\n\r\n",
    );
    let response = Proxy::new(address).send(&post(address)).unwrap();
    assert_eq!(response.body, b"abcde");
}

#[test]
fn E02_C4_an_answer_without_a_length_ends_when_the_server_closes() {
    let (address, _received) = serve_once(b"HTTP/1.1 404 Not Found\r\n\r\nnothing here");
    let response = Proxy::new(address).send(&post(address)).unwrap();
    assert_eq!(response.status, 404);
    assert_eq!(response.body, b"nothing here");
}

#[test]
fn E02_C5_another_port_on_the_same_host_is_refused_without_a_connection() {
    let (allowed, _allowed_connections) = count_connections();
    let (other, other_connections) = count_connections();
    let proxy = Proxy::new(allowed);
    assert_eq!(proxy.send(&post(other)), Err(NetworkError::Refused));
    assert!(
        other_connections
            .recv_timeout(Duration::from_millis(300))
            .is_err()
    );
}

#[test]
fn E02_C5_another_address_is_refused_at_once() {
    let (allowed, _connections) = count_connections();
    let proxy = Proxy::new(allowed);
    let started = Instant::now();
    let elsewhere: SocketAddr = "10.255.255.1:11434".parse().unwrap();
    assert_eq!(proxy.send(&post(elsewhere)), Err(NetworkError::Refused));
    // A connection attempt to this address would hang until the timeout.
    assert!(started.elapsed() < Duration::from_secs(1));
    let public: SocketAddr = "93.184.216.34:443".parse().unwrap();
    assert_eq!(proxy.send(&post(public)), Err(NetworkError::Refused));
}

#[test]
fn E02_C5_the_same_port_on_another_loopback_address_is_refused() {
    let (allowed, _connections) = count_connections();
    let proxy = Proxy::new(allowed);
    let neighbour = SocketAddr::new("127.0.0.2".parse().unwrap(), allowed.port());
    assert_eq!(proxy.send(&post(neighbour)), Err(NetworkError::Refused));
}

#[test]
fn E02_C5_a_header_or_path_with_a_line_break_is_not_sent() {
    let (address, connections) = count_connections();
    let proxy = Proxy::new(address);

    let mut request = post(address);
    request
        .headers
        .push(("X-Evil".to_owned(), "a\r\nHost: other".to_owned()));
    assert_eq!(proxy.send(&request), Err(NetworkError::InvalidRequest));

    let mut request = post(address);
    request.path = "/a b\r\n".to_owned();
    assert_eq!(proxy.send(&request), Err(NetworkError::InvalidRequest));

    let mut request = post(address);
    request.path = "v1/no-slash".to_owned();
    assert_eq!(proxy.send(&request), Err(NetworkError::InvalidRequest));

    assert!(
        connections
            .recv_timeout(Duration::from_millis(300))
            .is_err()
    );
}

#[test]
fn E02_C6_a_stopped_proxy_fails_and_opens_no_connection() {
    let (address, connections) = count_connections();
    let proxy = Proxy::new(address);
    proxy.shutdown();
    assert_eq!(proxy.send(&post(address)), Err(NetworkError::NotRunning));
    assert!(
        connections
            .recv_timeout(Duration::from_millis(300))
            .is_err()
    );
}

#[test]
fn E02_C6_an_unreachable_target_fails_closed() {
    // Nothing listens on this port any more.
    let address = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();
    let proxy = Proxy::new(address);
    assert_eq!(proxy.send(&post(address)), Err(NetworkError::Unavailable));
}

#[test]
fn E02_C6_an_answer_that_is_not_http_is_malformed() {
    let (address, _received) = serve_once(b"garbage without a header end");
    assert_eq!(
        Proxy::new(address).send(&post(address)),
        Err(NetworkError::Malformed)
    );
    let (address, _received) = serve_once(b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\nshort");
    assert_eq!(
        Proxy::new(address).send(&post(address)),
        Err(NetworkError::Malformed)
    );
}
