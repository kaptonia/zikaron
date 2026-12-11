use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};
use zikaron_net::{pull, set_choice, Choice, Fail, Pull, Pulled, PULL_HOPS};

type Tls = rustls::StreamOwned<rustls::ServerConnection, std::net::TcpStream>;
type Serve = fn(&str, &mut Tls);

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

fn path_of(s: &mut impl Read) -> String {
    let mut seen = Vec::new();
    let mut buf = [0u8; 4096];
    while !seen.windows(4).any(|w| w == b"\r\n\r\n") {
        match s.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => seen.extend_from_slice(&buf[..n]),
        }
    }
    String::from_utf8_lossy(&seen).split_whitespace().nth(1).unwrap_or("/").to_string()
}

fn server(serve: Serve) -> u16 {
    let config = config();
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = l.local_addr().expect("addr").port();
    std::thread::spawn(move || {
        for s in l.incoming().flatten() {
            let config = config.clone();
            std::thread::spawn(move || {
                let Ok(conn) = rustls::ServerConnection::new(config) else { return };
                let mut tls = rustls::StreamOwned::new(conn, s);
                let path = path_of(&mut tls);
                serve(&path, &mut tls);
                tls.conn.send_close_notify();
                let _ = tls.flush();
            });
        }
    });
    port
}

const BIG: usize = (3 << 20) + 4099;

fn big() -> Vec<u8> {
    (0..BIG).map(|i| (i % 251) as u8 ^ (i >> 16) as u8).collect()
}

fn whole(s: &mut Tls, body: &[u8]) {
    let _ = s.write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).as_bytes());
    let _ = s.write_all(body);
    let _ = s.flush();
}

fn moved(s: &mut Tls, to: &str) {
    let _ = s.write_all(format!("HTTP/1.1 302 Found\r\nLocation: {to}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").as_bytes());
    let _ = s.flush();
}

fn idle() -> Duration {
    Duration::from_millis(900)
}

fn fetch(url: &str, most: u64, stop: &AtomicBool) -> (Result<Pulled, Fail>, Vec<u8>, Vec<(u64, Option<u64>)>) {
    let mut out = Vec::new();
    let mut seen = Vec::new();
    let r = pull(url, &Pull { idle: idle(), most, stop }, &mut out, &mut |n, of| seen.push((n, of)));
    (r, out, seen)
}

#[test]
fn a_large_answer_is_written_through_to_the_callers_file_with_progress_at_each_chunk() {
    let _t = turn();
    let port = server(|_, s| whole(s, &big()));
    let dir = std::env::temp_dir().join(format!("zk-net-pull-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let at = dir.join("package.bin");
    let mut file = std::fs::File::create(&at).expect("file");
    let mut seen = Vec::new();
    let stop = AtomicBool::new(false);
    let got = pull(&format!("https://localhost:{port}/package"), &Pull { idle: idle(), most: BIG as u64 + 1024, stop: &stop }, &mut file, &mut |n, of| seen.push((n, of)));
    drop(file);
    assert_eq!(got, Ok(Pulled { status: 200, bytes: BIG as u64, length: Some(BIG as u64) }));
    assert_eq!(std::fs::read(&at).expect("read back"), big(), "every byte lands in the file");
    assert!(seen.len() > 1, "progress is told more than once: {}", seen.len());
    assert!(seen.windows(2).all(|w| w[0].0 < w[1].0), "progress only grows");
    assert_eq!(seen.last(), Some(&(BIG as u64, Some(BIG as u64))));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_dripping_answer_longer_than_the_idle_limit_in_all_still_arrives() {
    let _t = turn();
    let port = server(|_, s| {
        let body = vec![b'z'; 8];
        let _ = s.write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).as_bytes());
        for b in body {
            let _ = s.write_all(&[b]);
            let _ = s.flush();
            std::thread::sleep(Duration::from_millis(300));
        }
    });
    let began = Instant::now();
    let (got, out, _) = fetch(&format!("https://localhost:{port}/"), 1024, &AtomicBool::new(false));
    assert!(began.elapsed() > idle(), "the drip took longer than one idle limit");
    assert_eq!(got.map(|p| p.bytes), Ok(8));
    assert_eq!(out, vec![b'z'; 8]);
}

#[test]
fn an_answer_that_goes_quiet_past_the_idle_limit_is_late() {
    let _t = turn();
    let port = server(|_, s| {
        let _ = s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\nConnection: close\r\n\r\nhalf");
        let _ = s.flush();
        std::thread::sleep(Duration::from_secs(5));
    });
    let began = Instant::now();
    let (got, out, _) = fetch(&format!("https://localhost:{port}/"), 1024, &AtomicBool::new(false));
    assert_eq!(got, Err(Fail::Late(idle())));
    assert!(began.elapsed() < Duration::from_secs(4), "late at the idle limit, not when the peer gives up");
    assert_eq!(out, b"half".to_vec(), "what came before is the caller's to throw away");
}

#[test]
fn an_answer_cut_off_midway_is_a_broken_stream() {
    let _t = turn();
    let port = server(|_, s| {
        let _ = s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 100000\r\nConnection: close\r\n\r\n");
        let _ = s.write_all(&[7u8; 30_000]);
        let _ = s.flush();
    });
    let (got, out, _) = fetch(&format!("https://localhost:{port}/"), 1 << 20, &AtomicBool::new(false));
    assert!(matches!(got, Err(Fail::Stream(_))), "{got:?}");
    assert!(out.len() <= 30_000);
}

#[test]
fn a_raised_stop_flag_ends_the_pull_as_closed() {
    let _t = turn();
    let port = server(|_, s| {
        let _ = s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\nConnection: close\r\n\r\nsome");
        let _ = s.flush();
        std::thread::sleep(Duration::from_secs(5));
    });
    let stop = Arc::new(AtomicBool::new(false));
    let s2 = stop.clone();
    let url = format!("https://localhost:{port}/");
    let began = Instant::now();
    let asking = std::thread::spawn(move || {
        let mut out = Vec::new();
        pull(&url, &Pull { idle: Duration::from_secs(10), most: 1024, stop: &s2 }, &mut out, &mut |_, _| {})
    });
    std::thread::sleep(Duration::from_millis(300));
    stop.store(true, Ordering::SeqCst);
    assert_eq!(asking.join().expect("thread"), Err(Fail::Closed));
    assert!(began.elapsed() < Duration::from_secs(3), "the stop is heard within a slice");
    let mut out = Vec::new();
    assert_eq!(pull(&format!("https://localhost:{port}/"), &Pull { idle: idle(), most: 1024, stop: &stop }, &mut out, &mut |_, _| {}), Err(Fail::Closed), "a pull begun stopped never dials");
}

static ASSETS: OnceLock<u16> = OnceLock::new();

#[test]
fn a_redirect_to_another_origin_is_followed() {
    let _t = turn();
    ASSETS.get_or_init(|| server(|path, s| whole(s, path.as_bytes())));
    let page = server(|_, s| moved(s, &format!("https://localhost:{}/objects/one?sig=x", ASSETS.get().copied().unwrap_or(0))));
    let (got, out, _) = fetch(&format!("https://localhost:{page}/download"), 1024, &AtomicBool::new(false));
    assert_eq!(got.map(|p| p.status), Ok(200));
    assert_eq!(out, b"/objects/one?sig=x".to_vec());
}

#[test]
fn a_redirect_away_from_https_is_refused() {
    let _t = turn();
    let page = server(|_, s| moved(s, "http://localhost:1/plain"));
    let (got, out, _) = fetch(&format!("https://localhost:{page}/download"), 1024, &AtomicBool::new(false));
    match got {
        Err(Fail::Stream(said)) => assert!(said.contains("not https"), "{said}"),
        other => panic!("{other:?}"),
    }
    assert!(out.is_empty());
    let (got, _, _) = fetch("http://localhost:1/plain", 1024, &AtomicBool::new(false));
    assert!(matches!(got, Err(Fail::Stream(_))), "a plain address is never fetched: {got:?}");
}

#[test]
fn redirects_past_the_hop_limit_are_refused() {
    let _t = turn();
    let page = server(|path, s| {
        let n: usize = path.trim_start_matches('/').parse().unwrap_or(0);
        moved(s, &format!("/{}", n + 1));
    });
    let (got, _, _) = fetch(&format!("https://localhost:{page}/0"), 1024, &AtomicBool::new(false));
    assert_eq!(got, Err(Fail::Stream(format!("more than {PULL_HOPS} redirects"))));
}

#[test]
fn an_answer_past_the_byte_cap_is_overlong_whether_it_says_its_length_or_not() {
    let _t = turn();
    let said = server(|_, s| whole(s, &[1u8; 5000]));
    let (got, out, _) = fetch(&format!("https://localhost:{said}/"), 4096, &AtomicBool::new(false));
    assert_eq!(got, Err(Fail::Overlong(4096)));
    assert!(out.is_empty(), "a said length past the cap is refused before a byte is kept");
    let unsaid = server(|_, s| {
        let _ = s.write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n");
        let _ = s.write_all(&[1u8; 5000]);
        let _ = s.flush();
    });
    let (got, out, _) = fetch(&format!("https://localhost:{unsaid}/"), 4096, &AtomicBool::new(false));
    assert_eq!(got, Err(Fail::Overlong(4096)));
    assert!(out.len() <= 4096);
}

#[test]
fn an_answer_that_is_not_success_keeps_nothing_and_says_its_status() {
    let _t = turn();
    let port = server(|_, s| {
        let _ = s.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 9\r\nConnection: close\r\n\r\nnot found");
        let _ = s.flush();
    });
    let (got, out, seen) = fetch(&format!("https://localhost:{port}/"), 1024, &AtomicBool::new(false));
    assert_eq!(got, Ok(Pulled { status: 404, bytes: 0, length: Some(9) }));
    assert!(out.is_empty() && seen.is_empty());
}
