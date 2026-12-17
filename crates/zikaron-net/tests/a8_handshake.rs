use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Duration;
use zikaron_net::{exchange, line, parse, post_json, Ask, Fail, Limits};

fn trusted() {
    static ROOT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    assert!(*ROOT.get_or_init(|| zikaron_net::drive_trust_root(include_bytes!("fixtures/tls/ca.crt.der"))), "the test root is added before any handshake");
    zikaron_net::set_choice(zikaron_net::Choice::Off);
}

fn limits() -> Limits {
    Limits { deadline: Duration::from_secs(10), max_answer: 0 }
}

fn server(serve: fn(TcpStream)) -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = l.local_addr().expect("addr").port();
    std::thread::spawn(move || {
        for s in l.incoming().flatten() {
            std::thread::spawn(move || serve(s));
        }
    });
    port
}

fn take_hello(s: &mut TcpStream) {
    let mut buf = [0u8; 4096];
    let _ = s.read(&mut buf);
}

fn plain_http(mut s: TcpStream) {
    take_hello(&mut s);
    let _ = s.write_all(b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    let _ = s.flush();
    std::thread::sleep(Duration::from_millis(200));
}

fn closes_after_hello(mut s: TcpStream) {
    take_hello(&mut s);
    let _ = s.shutdown(std::net::Shutdown::Both);
}

fn garbage(mut s: TcpStream) {
    take_hello(&mut s);
    let _ = s.write_all(&[0xff; 64]);
    let _ = s.flush();
    std::thread::sleep(Duration::from_millis(200));
}

const REQUEST: &[u8] = b"GET / HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n";

#[test]
fn a_peer_that_does_not_speak_tls_is_the_handshake() {
    trusted();
    for (form, serve) in [("plainHttp", plain_http as fn(TcpStream)), ("closesAfterHello", closes_after_hello), ("garbage", garbage)] {
        let port = server(serve);
        let t = parse(&format!("https://127.0.0.1:{port}/")).expect("address");
        match exchange(&t, REQUEST, &limits()) {
            Err(Fail::Handshake(said)) => assert!(!said.is_empty(), "{form}: the handshake failure says why"),
            other => panic!("{form}: the handshake member, not {:?}", other.err()),
        }
        for how in [Ask::Once, Ask::Read] {
            match post_json(&t, b"{}", &limits(), how) {
                Err(Fail::Handshake(_)) => {}
                other => panic!("{form} {how:?}: the handshake member, not {:?}", other.err()),
            }
        }
    }
}

#[test]
fn a_line_over_tls_carries_bytes_both_ways_as_they_were_and_names_no_other_protocol() {
    trusted();
    let cert = rustls::pki_types::CertificateDer::from(include_bytes!("fixtures/tls/localhost.crt.der").to_vec());
    let key = rustls::pki_types::PrivateKeyDer::Pkcs8(include_bytes!("fixtures/tls/localhost.key.der").to_vec().into());
    let mut config = rustls::ServerConfig::builder_with_provider(std::sync::Arc::new(rustls::crypto::ring::default_provider()))
        .with_safe_default_protocol_versions()
        .expect("versions")
        .with_no_client_auth()
        .with_single_cert(vec![cert], key)
        .expect("server config");
    config.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
    let config = std::sync::Arc::new(config);
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = l.local_addr().expect("addr").port();
    let (said, heard) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let Some(s) = l.incoming().flatten().next() else { return };
        let Ok(conn) = rustls::ServerConnection::new(config) else { return };
        let mut tls = rustls::StreamOwned::new(conn, s);
        let mut got = Vec::new();
        let mut buf = [0u8; 256];
        while got.len() < 300 {
            match tls.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => got.extend_from_slice(&buf[..n]),
            }
        }
        let _ = said.send((got, tls.conn.alpn_protocol().map(<[u8]>::to_vec)));
        let back: Vec<u8> = (0..300u32).map(|i| (i * 7 % 256) as u8).collect();
        let _ = tls.write_all(&back);
        let _ = tls.flush();
        std::thread::sleep(Duration::from_millis(500));
    });
    let mut l = line(&parse(&format!("https://localhost:{port}/")).expect("address"), &limits()).expect("a line over TLS");
    let out: Vec<u8> = (0..300u32).map(|i| (i * 13 % 256) as u8).collect();
    l.send(&out, Duration::from_secs(5)).expect("sent");
    let (arrived, alpn) = heard.recv_timeout(Duration::from_secs(10)).expect("the peer heard");
    assert_eq!(arrived, out, "sent as it was");
    assert!(alpn.is_none() || alpn.as_deref() == Some(&b"http/1.1"[..]), "no other application protocol named: {alpn:?}");
    let mut back = Vec::new();
    let mut buf = [0u8; 128];
    while back.len() < 300 {
        let n = l.read(&mut buf, Duration::from_secs(5)).expect("read").expect("the peer's bytes");
        back.extend_from_slice(&buf[..n]);
    }
    assert_eq!(back, (0..300u32).map(|i| (i * 7 % 256) as u8).collect::<Vec<u8>>(), "received as it was");
}
