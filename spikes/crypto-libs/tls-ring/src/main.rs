#![allow(deprecated)]
//! Throwaway A14 trial: loopback TLS handshake + echo with the provider chosen by `provider()`.
//! Cert and key (DER, synthetic, short-lived) come from the directory in ZT_TLS_DIR.
use rustls::pki_types::{CertificateDer, PrivateKeyDer, ServerName};
use rustls::{
    ClientConfig, ClientConnection, RootCertStore, ServerConfig, ServerConnection, Stream,
};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;

fn provider() -> Arc<rustls::crypto::CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider()) /* deprecated in rustls 0.23.49, kept to measure */
}

fn main() {
    let dir = std::env::var("ZT_TLS_DIR").expect("ZT_TLS_DIR");
    let cert = CertificateDer::from(std::fs::read(format!("{dir}/cert.der")).unwrap());
    let key = PrivateKeyDer::try_from(std::fs::read(format!("{dir}/key.der")).unwrap()).unwrap();
    let p = provider();
    let server_cfg = Arc::new(
        ServerConfig::builder_with_provider(p.clone())
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![cert.clone()], key)
            .expect("server cert/key"),
    );
    let mut roots = RootCertStore::empty();
    roots.add(cert).unwrap();
    let client_cfg = Arc::new(
        ClientConfig::builder_with_provider(p)
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_root_certificates(roots)
            .with_no_client_auth(),
    );
    for (name, want_tls13) in [("tls13", true), ("tls12", false)] {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = l.local_addr().unwrap();
        let sc = server_cfg.clone();
        let h = std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let mut c = ServerConnection::new(sc).unwrap();
            let mut t = Stream::new(&mut c, &mut s);
            let mut b = [0u8; 5];
            t.read_exact(&mut b).unwrap();
            t.write_all(&b).unwrap();
            t.flush().unwrap();
        });
        let cfg = if want_tls13 {
            client_cfg.clone()
        } else {
            // restrict to TLS 1.2 to exercise that suite family too
            let mut roots2 = RootCertStore::empty();
            roots2
                .add(CertificateDer::from(
                    std::fs::read(format!("{dir}/cert.der")).unwrap(),
                ))
                .unwrap();
            Arc::new(
                ClientConfig::builder_with_provider(client_cfg.crypto_provider().clone())
                    .with_protocol_versions(&[&rustls::version::TLS12])
                    .unwrap()
                    .with_root_certificates(roots2)
                    .with_no_client_auth(),
            )
        };
        let mut c = ClientConnection::new(cfg, ServerName::try_from("localhost").unwrap()).unwrap();
        let mut s = TcpStream::connect(addr).unwrap();
        let mut t = Stream::new(&mut c, &mut s);
        t.write_all(b"hello").unwrap();
        let mut b = [0u8; 5];
        t.read_exact(&mut b).unwrap();
        assert_eq!(&b, b"hello");
        println!(
            "{name}: OK version={:?} suite={:?}",
            c.protocol_version().unwrap(),
            c.negotiated_cipher_suite().unwrap().suite()
        );
        h.join().unwrap();
    }
    // negative: wrong server name must fail
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap();
    let sc = server_cfg.clone();
    let h = std::thread::spawn(move || {
        let (mut s, _) = l.accept().unwrap();
        let mut c = ServerConnection::new(sc).unwrap();
        let _ = Stream::new(&mut c, &mut s).read(&mut [0u8; 1]);
    });
    let mut c = ClientConnection::new(client_cfg, ServerName::try_from("example.invalid").unwrap())
        .unwrap();
    let mut s = TcpStream::connect(addr).unwrap();
    let r = Stream::new(&mut c, &mut s).write_all(b"x");
    println!("wrong-name rejected: {}", r.is_err());
    drop(s);
    let _ = h.join();
}
