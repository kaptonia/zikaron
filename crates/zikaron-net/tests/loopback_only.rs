use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use zikaron_net::{exchange, parse, set_choice, Choice, Fail, Kind, Limits, Proxy};

const VAR: &str = "ZIKARON_LOOPBACK_ONLY";
const CHILD: &str = "LOOPBACK_ONLY_CHILD";
const ANSWER: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok";
const REQUEST: &[u8] = b"GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n";

fn head(s: &mut impl Read) -> String {
    let mut got = Vec::new();
    let mut one = [0u8; 1];
    while !got.ends_with(b"\r\n\r\n") {
        match s.read(&mut one) {
            Ok(1) => got.push(one[0]),
            _ => break,
        }
    }
    String::from_utf8_lossy(&got).into_owned()
}

fn node() -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = l.local_addr().expect("addr").port();
    std::thread::spawn(move || {
        for mut s in l.incoming().flatten() {
            let _ = head(&mut s);
            let _ = s.write_all(ANSWER);
        }
    });
    port
}

static TUNNELS: AtomicUsize = AtomicUsize::new(0);

fn proxy() -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = l.local_addr().expect("addr").port();
    std::thread::spawn(move || {
        for mut s in l.incoming().flatten() {
            if head(&mut s).starts_with("CONNECT ") {
                TUNNELS.fetch_add(1, Ordering::SeqCst);
                let _ = s.write_all(b"HTTP/1.1 200 OK\r\n\r\n");
                let _ = head(&mut s);
                let _ = s.write_all(ANSWER);
            }
        }
    });
    port
}

fn ask(url: &str) -> Result<Vec<u8>, Fail> {
    exchange(&parse(url).expect("address"), REQUEST, &Limits { deadline: Duration::from_secs(5), max_answer: 0 })
}

fn refused(got: &Result<Vec<u8>, Fail>) -> bool {
    got.as_ref().is_err_and(zikaron_net::held_to_loopback)
}

#[test]
fn a_process_held_to_loopback_dials_nothing_else_and_cannot_be_let_go() {
    if std::env::var_os(CHILD).is_none() {
        let out = std::process::Command::new(std::env::current_exe().expect("exe"))
            .args(["--exact", "a_process_held_to_loopback_dials_nothing_else_and_cannot_be_let_go", "--test-threads=1", "--nocapture"])
            .env(CHILD, "1")
            .env(VAR, "1")
            .output()
            .expect("child");
        assert!(out.status.success(), "{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        return;
    }
    let node = node();
    set_choice(Choice::Off);
    for far in ["http://node.invalid/", "https://node.invalid/", "http://192.0.2.1:9/", "http://[2001:db8::1]:9/", "http://localhost.invalid/"] {
        let got = ask(far);
        assert!(refused(&got), "{far}: victim: whoever's public node is asked by a test: {:?}", got.err());
        assert_eq!(matches!(got, Err(Fail::Name(_))), far.contains(".invalid"), "{far}: a name fails as a name, an address as a connection");
    }
    for near in [format!("http://127.0.0.1:{node}/"), format!("http://localhost:{node}/")] {
        assert!(ask(&near).is_ok_and(|a| a.starts_with(b"HTTP/1.1 200")), "{near}");
    }
    let through = |host: &str, port: u16| Choice::Manual(Proxy { kind: Kind::Http, host: host.into(), port, auth: None });
    set_choice(through("127.0.0.1", proxy()));
    assert!(ask("http://node.invalid/").is_ok_and(|a| a.starts_with(b"HTTP/1.1 200")), "through a proxy on loopback, as before");
    assert_eq!(TUNNELS.load(Ordering::SeqCst), 1);
    set_choice(through("192.0.2.1", 9));
    let got = ask("http://node.invalid/");
    assert!(matches!(&got, Err(Fail::Proxy(s)) if s.contains(VAR)), "a proxy off loopback is not dialled: {:?}", got.err());
    set_choice(Choice::Off);
    // SAFETY: this child runs one test on one thread; the listeners it started read no environment.
    unsafe { std::env::remove_var(VAR) };
    assert!(refused(&ask("http://node.invalid/")), "once held, held to the end of the process");
}

#[test]
fn every_program_cargo_starts_here_is_held_to_loopback() {
    let config = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../.cargo/config.toml")).expect("the workspace's cargo settings");
    assert!(config.lines().any(|l| l == format!("{VAR} = \"1\"")), "victim: whoever's public node a test started here asks: {config}");
    if std::env::var_os("CARGO").is_some() {
        assert!(std::env::var_os(VAR).is_some(), "cargo hands it to what it starts");
    }
}
