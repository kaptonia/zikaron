use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use zikaron::json::Value;
use zikaron_anchor::endpoints::{self, move_limit_clock_all};
use zikaron_anchor::node::{self, NodeAddr};
use zikaron_anchor::{action, patience};

const CHAIN: u64 = 31337;
const ANSWERS: u8 = 0;
const LIMITS: u8 = 1;
const SILENT: u8 = 2;

struct Node {
    at: node::Endpoint,
    asked: Arc<Mutex<Vec<String>>>,
    does: Arc<AtomicU8>,
}

impl Node {
    fn asked(&self) -> usize {
        self.asked.lock().unwrap().len()
    }
}

fn serve() -> Node {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://{}", l.local_addr().expect("addr"));
    let (asked, does): (Arc<Mutex<Vec<String>>>, Arc<AtomicU8>) = Default::default();
    let (kept, with) = (asked.clone(), does.clone());
    std::thread::spawn(move || {
        for mut s in l.incoming().flatten() {
            let (kept, with) = (kept.clone(), with.clone());
            std::thread::spawn(move || {
                let (mut raw, mut buf) = (Vec::new(), [0u8; 4096]);
                let body = loop {
                    match s.read(&mut buf) {
                        Ok(0) | Err(_) => return,
                        Ok(n) => raw.extend_from_slice(&buf[..n]),
                    }
                    let text = String::from_utf8_lossy(&raw).to_string();
                    let Some((head, body)) = text.split_once("\r\n\r\n") else { continue };
                    let len: usize = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|n| n.trim().parse().ok())).unwrap_or(0);
                    if body.len() >= len {
                        break body.to_string();
                    }
                };
                let Some(ask) = zikaron_anchor::wire::parse(body.as_bytes()).and_then(|w| zikaron_anchor::wire::to_core(&w)) else { return };
                let method = ask.member("method").and_then(|m| m.as_str()).unwrap_or("batch").to_string();
                let id = if let Some(Value::Int(n)) = ask.member("id") { *n } else { 1 };
                kept.lock().unwrap().push(method.clone());
                let (status, body) = match with.load(Ordering::SeqCst) {
                    LIMITS => ("429 Too Many Requests", String::new()),
                    SILENT => {
                        std::thread::sleep(Duration::from_secs(5));
                        return;
                    }
                    _ => {
                        let said = if method == "eth_chainId" { format!("\"0x{CHAIN:x}\"") } else { "\"0x40\"".into() };
                        ("200 OK", format!("{{\"id\":{id},\"jsonrpc\":\"2.0\",\"result\":{said}}}"))
                    }
                };
                let _ = s.write_all(format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes());
            });
        }
    });
    Node { at: node::Endpoint::at(CHAIN, NodeAddr::new(url)), asked, does }
}

fn asks() -> Vec<(&'static str, Value)> {
    let at = || Value::Arr(vec![Value::Str("0x01".into()), Value::Str("0x40".into())]);
    vec![("eth_getBalance", at()), ("eth_getCode", at()), ("eth_getTransactionCount", at()), ("eth_getStorageAt", at()), ("eth_gasPrice", Value::Arr(Vec::new())), ("eth_maxPriorityFeePerGas", Value::Arr(Vec::new())), ("eth_getBlockByNumber", at())]
}

#[test]
fn a_chain_whose_two_nodes_both_fail_is_still_asked_for_what_was_not_asked_before() {
    const NAME: &str = "a_chain_whose_two_nodes_both_fail_is_still_asked_for_what_was_not_asked_before";
    if std::env::var_os(zikaron_net::env::TIMEOUT_MS).is_none() {
        let me = std::env::current_exe().expect("this test binary");
        let out = std::process::Command::new(me).args([NAME, "--exact", "--nocapture"]).env(zikaron_net::env::TIMEOUT_MS, "150").output().expect("the child runs");
        let said = String::from_utf8_lossy(&out.stdout).into_owned();
        assert!(out.status.success() && said.contains("1 passed"), "{said}\n{}", String::from_utf8_lossy(&out.stderr));
        println!("{said}");
        return;
    }
    patience::set_waits(Some(Duration::ZERO));
    let (one, two) = (serve(), serve());
    let eps = [one.at.clone(), two.at.clone()];
    let _action = action::open(None);
    let (kept, _) = node::serving(&eps, CHAIN).expect("both serve");
    assert_eq!(kept.len(), 2);
    one.does.store(LIMITS, Ordering::SeqCst);
    two.does.store(SILENT, Ordering::SeqCst);
    let mut seen = Vec::new();
    for (m, p) in asks() {
        let before = (one.asked(), two.asked());
        assert!(node::ask(&kept, m, &p).is_err(), "{m}: neither answers");
        seen.push((m, one.asked() - before.0, two.asked() - before.1));
        let before = (one.asked(), two.asked());
        assert!(node::ask(&kept, m, &p).is_err());
        assert_eq!((one.asked(), two.asked()), before, "{m}: it rests, and is not sent again before its rest is over");
    }
    println!("asked of each node, method by method: {seen:?}");
    assert!(seen.iter().all(|(_, a, b)| *a > 0 && *b > 0), "victim: one whose two nodes were both slow for a moment, and who is told at once that the chain does not read, with nothing asked: {seen:?}");
    one.does.store(ANSWERS, Ordering::SeqCst);
    two.does.store(ANSWERS, Ordering::SeqCst);
    move_limit_clock_all(endpoints::REST_FIRST);
    for (m, p) in asks() {
        assert!(node::ask(&kept, m, &p).is_ok(), "{m}: its rest over, it is asked and answers");
    }
}
