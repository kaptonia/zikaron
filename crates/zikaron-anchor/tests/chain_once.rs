use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use zikaron_anchor::action::{self, Action};
use zikaron_anchor::node::{self, AsHeld, Endpoint, NodeAddr};

const CHAIN: u64 = 31337;
const ON_IT: &str = r#""result":"0x7a69""#;
const TX: &str = "0xabababababababababababababababababababababababababababababababab";

type Asked = Arc<Mutex<Vec<String>>>;

fn serve(answer: impl Fn(&str, usize) -> String + Send + Sync + 'static) -> (Endpoint, Asked) {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://{}", l.local_addr().expect("addr"));
    let asked: Asked = Asked::default();
    let (kept, answer) = (asked.clone(), Arc::new(answer));
    std::thread::spawn(move || {
        for mut s in l.incoming().flatten() {
            let (kept, answer) = (kept.clone(), answer.clone());
            std::thread::spawn(move || {
                let (mut raw, mut buf) = (Vec::new(), [0u8; 4096]);
                let body = loop {
                    match s.read(&mut buf) {
                        Ok(0) | Err(_) => return,
                        Ok(n) => raw.extend_from_slice(&buf[..n]),
                    }
                    let text = String::from_utf8_lossy(&raw).to_string();
                    if let Some((head, body)) = text.split_once("\r\n\r\n") {
                        let len: usize = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|n| n.trim().parse().ok())).unwrap_or(0);
                        if body.len() >= len {
                            break body.to_string();
                        }
                    }
                };
                let method = body.split("\"method\":\"").nth(1).and_then(|r| r.split('"').next()).unwrap_or("").to_string();
                let id = body.split("\"id\":").nth(1).and_then(|r| r.split([',', '}']).next()).unwrap_or("1").trim().to_string();
                let n = {
                    let mut k = kept.lock().unwrap();
                    k.push(method.clone());
                    k.iter().filter(|m| **m == method).count() - 1
                };
                let body = format!("{{\"id\":{id},\"jsonrpc\":\"2.0\",{}}}", answer(&method, n));
                let _ = s.write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes());
            });
        }
    });
    (Endpoint::at(CHAIN, NodeAddr::new(url)), asked)
}

fn times(asked: &Asked, method: &str) -> usize {
    asked.lock().unwrap().iter().filter(|m| *m == method).count()
}

#[test]
fn a_node_silent_about_its_chain_is_asked_for_it_once_an_action() {
    let (silent, asked) = serve(|m, _| match m {
        "eth_chainId" => r#""error":{"code":-32001,"message":"You've reached the usage limit for your current plan"}"#.into(),
        _ => r#""result":"0x5""#.into(),
    });
    let running: Arc<Mutex<Option<Action>>> = Arc::default();
    let whole = || {
        let (running, place) = (running.clone(), silent.url.place());
        serve(move |m, _| match m {
            "eth_chainId" => {
                let until = Instant::now() + Duration::from_secs(20);
                let on = running.lock().unwrap().clone();
                while Instant::now() < until && action::within(on.clone(), || action::unnamed(&place)).is_none() {
                    std::thread::sleep(Duration::from_millis(1));
                }
                ON_IT.into()
            }
            "eth_getTransactionByHash" => r#""result":null"#.into(),
            "eth_getBlockByNumber" => r#""result":{"number":"0x40","timestamp":"0x5","baseFeePerGas":"0x7"}"#.into(),
            "eth_blockNumber" => r#""result":"0x40""#.into(),
            _ => r#""result":"0x5""#.into(),
        })
    };
    let ((a, _), (b, _)) = (whole(), whole());
    let eps = [silent, a, b];
    let urls: Vec<NodeAddr> = eps.iter().map(|e| e.url.clone()).collect();
    for n in 1..=2 {
        let _action = action::open(None);
        *running.lock().unwrap() = action::current().map(|a| a.worker());
        for _ in 0..3 {
            let (held, r) = node::balance(&eps, CHAIN, &[7; 20]).expect("two answered alike");
            assert_eq!((held, r.sources), (5, 2));
            assert_eq!(node::tx_as_held(&urls, CHAIN, TX), AsHeld::Nobody);
            assert_eq!(node::head_block(&eps, CHAIN).map(|(h, _)| h).ok(), Some(0x40));
            assert_eq!(node::open_each(&eps, CHAIN).map(|(nodes, _)| nodes.len()).ok(), Some(3));
        }
        assert_eq!(times(&asked, "eth_chainId"), n, "victim: one with a node past its limit in the table, for whom every step of every page asks it again and waits");
        assert_eq!(asked.lock().unwrap().len(), n, "and it is asked nothing else: which chain it is on is not known");
    }
    let alone = [eps[0].clone()];
    let _action = action::open(None);
    let said = |t: Option<zikaron_anchor::trouble::Trouble>| t.map(|t| (t.code, format!("{:?}", t.why).contains("usage limit")));
    assert_eq!(said(node::balance(&alone, CHAIN, &[7; 20]).err()), said(node::head_block(&alone, CHAIN).err()));
    assert_eq!(said(node::head_block(&alone, CHAIN).err()).map(|(_, words)| words), Some(true), "the reason it gave is said each time");
    assert_eq!(times(&asked, "eth_chainId"), 3, "the only node set: refused as before, asked once");
}

#[test]
fn a_node_limited_at_first_that_then_says_its_chain_is_used_in_that_action() {
    let limited_once = |m: &str, n: usize| -> String {
        match (m, n) {
            ("eth_chainId", 0) => r#""error":{"code":-32005,"message":"rate limit exceeded"}"#.into(),
            ("eth_chainId", _) => ON_IT.into(),
            ("eth_getBlockByNumber", _) => r#""result":{"number":"0x40","timestamp":"0x5"}"#.into(),
            ("eth_blockNumber", _) => r#""result":"0x40""#.into(),
            _ => r#""result":"0x5""#.into(),
        }
    };
    let ((a, asked_a), (b, asked_b)) = (serve(limited_once), serve(limited_once));
    let eps = [a, b];
    let _action = action::open(None);
    for _ in 0..2 {
        let (_, r) = node::balance(&eps, CHAIN, &[7; 20]).expect("both answer");
        assert_eq!(r.sources, 2, "victim: one whose nodes answer on the second try, as the table of waits allows");
    }
    assert_eq!((times(&asked_a, "eth_chainId"), times(&asked_b, "eth_chainId")), (2, 2));
}
