use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use zikaron_net::{exchange, exchange_sent, parse, set_choice, Choice, Fail, Limits, SENT_EVERY};

fn turn() -> MutexGuard<'static, ()> {
    static TURN: Mutex<()> = Mutex::new(());
    let held = TURN.lock().unwrap_or_else(|e| e.into_inner());
    set_choice(Choice::Off);
    held
}

type Heard = Arc<Mutex<Vec<Vec<u8>>>>;

fn bytes(n: usize) -> Vec<u8> {
    (0..n).map(|i| (i % 251) as u8 ^ (i >> 12) as u8).collect()
}

fn take_request(s: &mut impl Read, pause: Duration) -> Vec<u8> {
    let mut seen = Vec::new();
    let mut buf = [0u8; 8 << 10];
    let head_end = loop {
        if let Some(at) = seen.windows(4).position(|w| w == b"\r\n\r\n") {
            break at + 4;
        }
        match s.read(&mut buf) {
            Ok(0) | Err(_) => return seen,
            Ok(n) => seen.extend_from_slice(&buf[..n]),
        }
    };
    let head = String::from_utf8_lossy(&seen[..head_end]).to_ascii_lowercase();
    let length: usize = head.lines().find_map(|l| l.strip_prefix("content-length:")).and_then(|v| v.trim().parse().ok()).unwrap_or(0);
    while seen.len() < head_end + length {
        std::thread::sleep(pause);
        match s.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => seen.extend_from_slice(&buf[..n]),
        }
    }
    seen
}

fn node(read_pause: Duration, answers: bool) -> (String, Heard) {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = l.local_addr().expect("addr").port();
    let heard: Heard = Arc::default();
    let kept = heard.clone();
    std::thread::spawn(move || {
        for s in l.incoming().flatten() {
            let kept = kept.clone();
            std::thread::spawn(move || {
                let mut s = s;
                let _ = s.set_read_timeout(Some(Duration::from_secs(10)));
                let request = take_request(&mut s, read_pause);
                kept.lock().unwrap_or_else(|e| e.into_inner()).push(request);
                if !answers {
                    std::thread::sleep(Duration::from_secs(30));
                    return;
                }
                let _ = s.write_all(b"HTTP/1.1 201 Created\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok");
                let _ = s.flush();
            });
        }
    });
    (format!("http://127.0.0.1:{port}/up"), heard)
}

fn head_for(body: &[u8]) -> Vec<u8> {
    format!("PUT /up HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).into_bytes()
}

fn limits(deadline: Duration) -> Limits {
    Limits { deadline, max_answer: 0 }
}

type Told = Vec<(Instant, u64, Option<u64>)>;

#[test]
fn an_upload_tells_the_body_bytes_sent_rising_to_the_whole_at_most_every_quarter_second() {
    let _t = turn();
    let body = bytes(6 << 20);
    let (url, heard) = node(Duration::from_millis(2), true);
    let head = head_for(&body);
    let mut told: Told = Vec::new();
    let raw = exchange_sent(&parse(&url).expect("url"), &head, &body, &limits(Duration::from_secs(60)), &mut |n, of| told.push((Instant::now(), n, of))).expect("the upload lands");
    assert!(raw.starts_with(b"HTTP/1.1 201"), "the answer comes back whole");
    let mut whole = head.clone();
    whole.extend_from_slice(&body);
    assert_eq!(heard.lock().unwrap_or_else(|e| e.into_inner()).as_slice(), [whole], "the node heard the head and the body, byte for byte");
    let points: Vec<(u64, Option<u64>)> = told.iter().map(|t| (t.1, t.2)).collect();
    assert!(told.len() >= 2, "a sender of a large file on a slow line sees it go out: {points:?}");
    assert!(told.windows(2).all(|w| w[0].1 <= w[1].1), "the count never goes back: {points:?}");
    assert!(told.iter().all(|t| t.2 == Some(body.len() as u64)), "the whole is the body's length: {points:?}");
    assert_eq!(told.last().map(|t| t.1), Some(body.len() as u64), "the last word is every byte of the body");
    assert!(told[..told.len() - 1].windows(2).all(|w| w[1].0.duration_since(w[0].0) >= SENT_EVERY), "told at most every {SENT_EVERY:?}: {points:?}");
}

#[test]
fn an_empty_body_is_told_once_as_sent_whole() {
    let _t = turn();
    let (url, _) = node(Duration::ZERO, true);
    let mut told: Vec<(u64, Option<u64>)> = Vec::new();
    exchange_sent(&parse(&url).expect("url"), &head_for(&[]), &[], &limits(Duration::from_secs(20)), &mut |n, of| told.push((n, of))).expect("lands");
    assert_eq!(told, [(0, Some(0))]);
}

#[test]
fn the_exchange_without_a_callback_carries_the_same_bytes() {
    let _t = turn();
    let body = bytes(300 << 10);
    let (url, heard) = node(Duration::ZERO, true);
    let t = parse(&url).expect("url");
    let head = head_for(&body);
    let mut whole = head.clone();
    whole.extend_from_slice(&body);
    let plain = exchange(&t, &whole, &limits(Duration::from_secs(20))).expect("the plain exchange");
    let told = exchange_sent(&t, &head, &body, &limits(Duration::from_secs(20)), &mut |_, _| {}).expect("the told exchange");
    assert_eq!(plain, told, "the same answer either way");
    let heard = heard.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert_eq!(heard, [whole.clone(), whole], "the node hears the same request bytes from either entry");
}

#[test]
fn a_slow_callback_leaves_the_deadline_to_the_transfer() {
    let _t = turn();
    let body = bytes(64 << 10);
    let deadline = Duration::from_millis(400);
    let (url, _) = node(Duration::ZERO, true);
    let landed = exchange_sent(&parse(&url).expect("url"), &head_for(&body), &body, &limits(deadline), &mut |_, _| std::thread::sleep(Duration::from_millis(500)));
    assert!(landed.is_ok(), "a transfer within its deadline lands whatever the callback does: {:?}", landed.err());
    let (silent, _) = node(Duration::ZERO, false);
    let began = Instant::now();
    let late = exchange_sent(&parse(&silent).expect("url"), &head_for(&body), &body, &limits(deadline), &mut |_, _| {});
    assert!(matches!(late, Err(Fail::Late(_))), "a node that never answers is still late: {:?}", late.err());
    assert!(began.elapsed() < Duration::from_secs(5), "and late on the deadline: {:?}", began.elapsed());
}
