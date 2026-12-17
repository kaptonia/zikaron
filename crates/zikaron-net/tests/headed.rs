use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::Duration;
use zikaron_net::{parse, pull, pull_headed, same_source, set_choice, Choice, Fail, Pull, USER_AGENT};

fn turn() -> MutexGuard<'static, ()> {
    static TURN: Mutex<()> = Mutex::new(());
    static ROOT: OnceLock<bool> = OnceLock::new();
    let held = TURN.lock().unwrap_or_else(|e| e.into_inner());
    assert!(*ROOT.get_or_init(|| zikaron_net::drive_trust_root(include_bytes!("fixtures/tls/ca.crt.der"))), "the test root is added before any handshake");
    set_choice(Choice::Off);
    held
}

fn config() -> Arc<rustls::ServerConfig> {
    let cert = rustls::pki_types::CertificateDer::from(include_bytes!("fixtures/tls/localhost.crt.der").to_vec());
    let key = rustls::pki_types::PrivateKeyDer::Pkcs8(include_bytes!("fixtures/tls/localhost.key.der").to_vec().into());
    Arc::new(
        rustls::ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
            .with_safe_default_protocol_versions()
            .expect("versions")
            .with_no_client_auth()
            .with_single_cert(vec![cert], key)
            .expect("server config"),
    )
}

fn head_of(s: &mut impl Read) -> String {
    let mut seen = Vec::new();
    let mut buf = [0u8; 4096];
    while !seen.windows(4).any(|w| w == b"\r\n\r\n") {
        match s.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => seen.extend_from_slice(&buf[..n]),
        }
    }
    String::from_utf8_lossy(&seen).into_owned()
}

struct Site {
    port: u16,
    heard: Arc<Mutex<Vec<String>>>,
    dialled: Arc<AtomicUsize>,
}

type Answer = Arc<dyn Fn(&str, u16) -> String + Send + Sync>;

fn site(answer: Answer) -> Site {
    let config = config();
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = l.local_addr().expect("addr").port();
    let heard: Arc<Mutex<Vec<String>>> = Arc::default();
    let dialled = Arc::new(AtomicUsize::new(0));
    let (h, d) = (heard.clone(), dialled.clone());
    std::thread::spawn(move || {
        for s in l.incoming().flatten() {
            d.fetch_add(1, Ordering::SeqCst);
            let (config, h, answer) = (config.clone(), h.clone(), answer.clone());
            std::thread::spawn(move || {
                let Ok(conn) = rustls::ServerConnection::new(config) else { return };
                let mut tls = rustls::StreamOwned::new(conn, s);
                let head = head_of(&mut tls);
                if head.is_empty() {
                    return;
                }
                let path = head.split_whitespace().nth(1).unwrap_or("/").to_string();
                h.lock().unwrap_or_else(|e| e.into_inner()).push(head);
                let _ = tls.write_all(answer(&path, port).as_bytes());
                tls.conn.send_close_notify();
                let _ = tls.flush();
            });
        }
    });
    Site { port, heard, dialled }
}

fn file() -> String {
    "HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\nfile".to_string()
}

fn moved(to: &str) -> String {
    format!("HTTP/1.1 302 Found\r\nLocation: {to}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
}

fn plain() -> Site {
    site(Arc::new(|_, _| file()))
}

fn heard(s: &Site) -> Vec<String> {
    s.heard.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

fn get(url: &str, headers: &[(&str, &str)]) -> (Result<zikaron_net::Pulled, Fail>, Vec<u8>) {
    let stop = AtomicBool::new(false);
    let mut out = Vec::new();
    let r = pull_headed(url, &Pull { idle: Duration::from_secs(5), most: 1 << 20, stop: &stop }, headers, &mut out, &mut |_, _| {});
    (r, out)
}

const SIGNED: (&str, &str) = ("Authorization", "Nostr eyJraW5kIjoyNDI0Mn0=");

fn carries(head: &str) -> bool {
    head.contains("\r\nAuthorization: Nostr eyJraW5kIjoyNDI0Mn0=\r\n")
}

#[test]
fn a_given_header_goes_out_as_given_and_again_after_a_redirect_on_the_same_source() {
    let _t = turn();
    let a = site(Arc::new(|path, port| if path == "/file" { file() } else { moved(&format!("https://localhost:{port}/file")) }));
    let (got, out) = get(&format!("https://localhost:{}/start", a.port), &[SIGNED]);
    assert!(got.is_ok() && out == b"file", "{got:?}");
    let h = heard(&a);
    assert_eq!(h.len(), 2, "{h:?}");
    assert!(h.iter().all(|x| carries(x)), "victim: one fetching a restricted file whose signed retry lost its header: {h:?}");
}

#[test]
fn a_redirect_to_another_port_or_host_carries_no_given_header() {
    let _t = turn();
    let b = plain();
    let to_b = b.port;
    let a = site(Arc::new(move |path, _| match path {
        "/to-port" => moved(&format!("https://localhost:{to_b}/file")),
        _ => moved(&format!("https://127.0.0.1:{to_b}/file")),
    }));
    let (got, out) = get(&format!("https://localhost:{}/to-port", a.port), &[SIGNED]);
    assert!(got.is_ok() && out == b"file", "{got:?}");
    assert!(carries(&heard(&a)[0]), "the first source hears the header");
    let at_b = heard(&b);
    assert_eq!(at_b.len(), 1);
    assert!(!at_b[0].to_ascii_lowercase().contains("authorization"), "victim: one fetching a restricted file whose signed header leaks to another port: {at_b:?}");
    let _ = get(&format!("https://localhost:{}/to-host", a.port), &[SIGNED]);
    assert!(heard(&b).iter().all(|x| !x.to_ascii_lowercase().contains("authorization")), "nor to another host");
    let t = |u: &str| parse(u).expect("url");
    assert!(same_source(&t("https://localhost:1/a"), &t("https://LOCALHOST:1/b?c")));
    assert!(!same_source(&t("https://localhost:1/a"), &t("https://127.0.0.1:1/a")), "another host is another source");
    assert!(!same_source(&t("https://localhost:1/a"), &t("https://localhost:2/a")), "another port is another source");
    assert!(!same_source(&t("https://localhost:443/a"), &t("http://localhost:443/a")), "another scheme is another source");
}

#[test]
fn a_header_that_cannot_be_sent_is_refused_before_a_byte_goes_out() {
    let _t = turn();
    let a = plain();
    let url = format!("https://localhost:{}/file", a.port);
    for bad in [("Host", "elsewhere"), ("user-agent", "x"), ("Connection", "keep-alive"), ("Content-Length", "9"), ("Transfer-Encoding", "chunked"), ("Accept", "x"), ("", "v"), ("Bad Name", "v"), ("X-A:", "v"), ("X-A", "v\r\nInjected: 1"), ("X-A", "a\nb"), ("X-A", "a\0b")] {
        let (got, out) = get(&url, &[bad]);
        assert!(matches!(got, Err(Fail::Stream(_))), "{bad:?}: {got:?}");
        assert!(out.is_empty(), "{bad:?}");
    }
    assert_eq!(a.dialled.load(Ordering::SeqCst), 0, "not a connection opened for a header that cannot be sent");
}

#[test]
fn without_headers_the_request_is_the_one_pull_always_sent() {
    let _t = turn();
    let a = plain();
    let url = format!("https://localhost:{}/file", a.port);
    let stop = AtomicBool::new(false);
    let mut out = Vec::new();
    pull(&url, &Pull { idle: Duration::from_secs(5), most: 1 << 20, stop: &stop }, &mut out, &mut |_, _| {}).expect("the plain pull");
    let _ = get(&url, &[]);
    let h = heard(&a);
    let want = format!("GET /file HTTP/1.1\r\nHost: localhost:{}\r\nUser-Agent: {USER_AGENT}\r\nAccept: */*\r\nConnection: close\r\n\r\n", a.port);
    assert_eq!(h, [want.clone(), want], "an update download sends the same request as before");
}
