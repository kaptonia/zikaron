use std::io::{Read, Write};
use std::net::TcpListener;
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

#[test]
fn a_connect_refused_once_is_dialled_once_more_and_a_deadline_spent_is_not() {
    direct();
    let port = TcpListener::bind("127.0.0.1:0").expect("bind").local_addr().expect("addr").port();
    let later = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(30));
        let l = TcpListener::bind(("127.0.0.1", port)).expect("the port again");
        if let Some(Ok(mut s)) = l.incoming().next() {
            take_request(&mut s);
            let _ = s.write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", BODY.len()).as_bytes());
            let _ = s.write_all(BODY);
        }
    });
    let t = parse(&format!("http://127.0.0.1:{port}/")).expect("a target");
    let got = post_json(&t, b"{}", &Limits { deadline: Duration::from_secs(10), max_answer: 0 }, Ask::Read);
    assert_eq!(got.expect("answered on the second dial").body, BODY);
    let _ = later.join();
    if !cfg!(windows) {
        let dead = TcpListener::bind("127.0.0.1:0").expect("bind").local_addr().expect("addr").port();
        let t = parse(&format!("http://127.0.0.1:{dead}/")).expect("a target");
        let started = Instant::now();
        let got = post_json(&t, b"{}", &Limits { deadline: Duration::from_millis(20), max_answer: 0 }, Ask::Read);
        assert!(matches!(got, Err(Fail::Connect(_))), "named as the connect it was, not as the deadline: {:?}", got.err());
        assert!(started.elapsed() < Duration::from_millis(100), "no beat waited when the deadline leaves none past it");
    }
}
