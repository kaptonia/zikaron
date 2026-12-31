use std::io::{Read, Write};
use std::sync::atomic::{AtomicU64, AtomicU8, Ordering};
use std::sync::Arc;

use super::*;

pub const CHAIN: u64 = 31_337;

pub const NOW: u64 = 1_790_000_000;

pub const ANSWERS: u8 = 0;
pub const CLOSES: u8 = 1;

#[derive(Clone)]
pub struct Node {
    pub url: String,
    pub mood: Arc<AtomicU8>,
    pub time: Arc<AtomicU64>,
    pub asked: Arc<Mutex<Vec<String>>>,
}

fn method(body: &str) -> String {
    body.split("\"method\":\"").nth(1).and_then(|r| r.split('"').next()).unwrap_or("").to_string()
}

pub fn first(body: &str) -> String {
    body.split("\"params\":[\"").nth(1).and_then(|r| r.split('"').next()).unwrap_or("").to_string()
}

fn answer(body: &str, time: u64) -> String {
    match method(body).as_str() {
        "eth_chainId" => format!("\"0x{CHAIN:x}\""),
        "eth_blockNumber" => "\"0x40\"".into(),
        "eth_getBlockByNumber" => format!("{{\"baseFeePerGas\":\"0x3b9aca00\",\"number\":\"0x40\",\"timestamp\":\"0x{time:x}\"}}"),
        "eth_feeHistory" => "{\"oldestBlock\":\"0x3e\",\"gasUsedRatio\":[0.5,0.25,0.125],\"reward\":[[\"0x5f5e100\"],[\"0x5f5e100\"],[\"0x5f5e100\"]]}".into(),
        "eth_estimateGas" => "\"0xc350\"".into(),
        "eth_getBalance" => "\"0xde0b6b3a7640000\"".into(),
        "eth_getLogs" => "[]".into(),
        "eth_getTransactionCount" => "\"0x5\"".into(),
        "eth_getCode" => "\"0x\"".into(),
        "eth_sendRawTransaction" => format!("\"{}\"", zikaron::hexfmt::encode(&zikaron::cryptox::keccak256(&zikaron::hexfmt::decode(&first(body)).unwrap_or_default()))),
        _ => "null".into(),
    }
}

pub fn node() -> Node {
    let time = Arc::new(AtomicU64::new(NOW));
    let t = time.clone();
    Node { time, ..node_of(move |_, body| Some(answer(body, t.load(Ordering::SeqCst)))) }
}

pub fn node_of(says: impl Fn(&str, &str) -> Option<String> + Send + Sync + 'static) -> Node {
    let says = Arc::new(says);
    let l = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://{}", l.local_addr().expect("an address"));
    let (mood, time, asked) = (Arc::new(AtomicU8::new(ANSWERS)), Arc::new(AtomicU64::new(NOW)), Arc::new(Mutex::new(Vec::new())));
    let (m, log) = (mood.clone(), asked.clone());
    std::thread::spawn(move || {
        for mut s in l.incoming().flatten() {
            let (m, log, says) = (m.clone(), log.clone(), says.clone());
            std::thread::spawn(move || {
                let mut raw = Vec::new();
                let mut buf = [0u8; 8192];
                let body = loop {
                    match s.read(&mut buf) {
                        Ok(0) | Err(_) => return,
                        Ok(n) => raw.extend_from_slice(&buf[..n]),
                    }
                    let text = String::from_utf8_lossy(&raw).to_string();
                    if let Some(i) = text.find("\r\n\r\n") {
                        let len: usize = text[..i].lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|n| n.trim().parse().ok())).unwrap_or(0);
                        if raw.len() >= i + 4 + len {
                            break text[i + 4..].to_string();
                        }
                    }
                };
                if m.load(Ordering::SeqCst) == CLOSES {
                    return;
                }
                let one = |body: &str| {
                    log.lock().unwrap().push(body.to_string());
                    let id = body.split("\"id\":").nth(1).and_then(|r| r.split([',', '}']).next()).unwrap_or("1").trim().to_string();
                    format!("{{\"jsonrpc\":\"2.0\",\"id\":{id},\"result\":{}}}", says(&method(body), body).unwrap_or_else(|| "null".into()))
                };
                let reply = match parse(body.as_bytes()) {
                    Ok(Value::Arr(asks)) => format!("[{}]", asks.iter().map(|a| one(&String::from_utf8_lossy(&zikaron::json::canon_bytes(a)))).collect::<Vec<_>>().join(",")),
                    _ => one(&body),
                };
                let _ = s.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}", reply.len()).as_bytes());
            });
        }
    });
    Node { url, mood, time, asked }
}

impl Node {
    pub fn closes(&self, on: bool) {
        self.mood.store(if on { CLOSES } else { ANSWERS }, Ordering::SeqCst);
    }

    pub fn sent(&self) -> Vec<String> {
        self.asked.lock().unwrap().iter().filter(|b| method(b) == "eth_sendRawTransaction").map(|b| first(b)).collect()
    }
}

pub fn point(h: &mut app::handset::Hand, nodes: &[&Node]) {
    let urls: Vec<String> = nodes.iter().map(|n| n.url.clone()).collect();
    h.shell.commit_settings(|s| s.put_write(CHAIN, app::key::Address([0x11; 20]), 0, urls)).expect("a chain");
    h.shell.endpoints = app::chainx::nodes_of(&h.shell.settings);
}

pub fn hurried() {
    zikaron_anchor::patience::set_waits(Some(std::time::Duration::ZERO));
}

pub fn wrote(h: &mut app::handset::Hand, name: &str, bytes: &[u8]) -> String {
    bring(h, "pick", "file", name, bytes);
    quiet(h);
    write(h, name);
    rows(h)[0].id.clone()
}

pub struct Granting<'a> {
    pub grantee: &'a str,
    pub work: &'a str,
    pub terms: &'a str,
    pub window: Option<(u64, u64)>,
}

pub fn secret(h: &app::handset::Hand) -> app::key::Secret {
    let me = h.shell.anchor.expect("the seat's key in office");
    [Some(app::places::key_slot(&me)), app::register::account_now().ok().flatten()]
        .into_iter()
        .flatten()
        .filter_map(|slot| app::key::load(Some(&slot)).ok().flatten())
        .find(|k| k.address() == Some(me))
        .expect("the seat's key")
}

pub fn granted(h: &mut app::handset::Hand, g: &Granting<'_>) -> String {
    let key = secret(h);
    let home = h.shell.home.as_ref().expect("a home");
    let head = app::ledgerx::head(home).expect("a head").expect("a ledger with a head");
    let root = app::auditx::root_of(&home.ledger().expect("a ledger").pile().expect("entries").items).expect("its root");
    let (from, to) = g.window.map(|(a, b)| (a.to_string(), b.to_string())).unwrap_or_default();
    let d = app::grantx::Draft { grantee: g.grantee.into(), work: g.work.into(), terms: g.terms.into(), from, to, ..Default::default() };
    let e = app::grantx::draft(&key, &d, head, &root).expect("sealed");
    let name = zikaron_store::layout::EntryName::parse(e.id.trim_start_matches("0x")).expect("an entry name");
    home.ledger().expect("a ledger").append(&name, &e.bytes).expect("landed");
    h.shell.stale_rows();
    h.shell.stale_grants();
    look(h, "grants", "{}");
    quiet(h);
    e.id
}

pub fn member<'a>(v: &'a Value, path: &str) -> &'a Value {
    path.split('.').fold(v, |v, k| match (v, k.parse::<usize>()) {
        (Value::Arr(a), Ok(i)) => a.get(i).unwrap_or(&Value::Null),
        _ => v.member(k).unwrap_or(&Value::Null),
    })
}

pub fn said<'a>(v: &'a Value, path: &str) -> &'a str {
    member(v, path).as_str().unwrap_or_default()
}
