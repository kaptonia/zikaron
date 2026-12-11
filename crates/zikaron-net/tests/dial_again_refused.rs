use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicU16, AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use zikaron_net::{parse, post_json, set_choice, Ask, Choice, Fail, Limits};

fn direct() {
    set_choice(Choice::Off);
    zikaron_net::set_dial_again(Some(Duration::from_millis(100)));
}

fn take_request(s: &mut impl Read) {
    let mut seen = Vec::new();
    let mut buf = [0u8; 4096];
    while !seen.windows(4).any(|w| w == b"\r\n\r\n") {
        match s.read(&mut buf) {
            Ok(0) | Err(_) => return,
            Ok(n) => seen.extend_from_slice(&buf[..n]),
        }
    }
}

const BODY: &[u8] = br#"{"jsonrpc":"2.0","id":1,"result":"0x1"}"#;

static PORT: AtomicU16 = AtomicU16::new(0);
static BEFORE_AGAIN: AtomicUsize = AtomicUsize::new(0);

fn take_the_port_then_answer() {
    BEFORE_AGAIN.fetch_add(1, Ordering::SeqCst);
    let l = TcpListener::bind(("127.0.0.1", PORT.load(Ordering::SeqCst))).expect("the port again");
    std::thread::spawn(move || {
        if let Some(Ok(mut s)) = l.incoming().next() {
            take_request(&mut s);
            let _ = s.write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", BODY.len()).as_bytes());
            let _ = s.write_all(BODY);
        }
    });
}

#[test]
fn a_connect_refused_once_is_dialled_once_more_and_a_deadline_spent_is_not() {
    direct();
    let port = TcpListener::bind("127.0.0.1:0").expect("bind").local_addr().expect("addr").port();
    PORT.store(port, Ordering::SeqCst);
    zikaron_net::set_before_dial_again(Some(take_the_port_then_answer));
    let t = parse(&format!("http://127.0.0.1:{port}/")).expect("a target");
    let got = post_json(&t, b"{}", &Limits { deadline: Duration::from_secs(10), max_answer: 0 }, Ask::Read);
    assert_eq!(BEFORE_AGAIN.load(Ordering::SeqCst), 1, "the first dial was refused: the port was taken only between the two dials");
    assert_eq!(got.expect("answered on the second dial").body, BODY);
    if !cfg!(windows) {
        let dead = TcpListener::bind("127.0.0.1:0").expect("bind").local_addr().expect("addr").port();
        let t = parse(&format!("http://127.0.0.1:{dead}/")).expect("a target");
        zikaron_net::set_dial_again(Some(Duration::from_secs(60)));
        let started = Instant::now();
        let got = post_json(&t, b"{}", &Limits { deadline: Duration::from_secs(10), max_answer: 0 }, Ask::Read);
        assert!(matches!(got, Err(Fail::Connect(_))), "named as the connect it was, not as the deadline: {:?}", got.err());
        assert!(started.elapsed() < Duration::from_secs(10), "no beat waited when the deadline leaves none past it");
        assert_eq!(BEFORE_AGAIN.load(Ordering::SeqCst), 1, "no second dial when the deadline leaves none past the beat");
    }
    zikaron_net::set_before_dial_again(None);
}
