use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use zikaron::json::Value;
use zikaron_anchor::node::{self, AsHeld, Endpoint, NodeAddr};
use zikaron_anchor::trouble::{said, Code, Why};
use zikaron_anchor::{action, patience, rpc};

const CHAIN: u64 = 31337;

static OPENED: AtomicUsize = AtomicUsize::new(0);

fn answer(chain: u64, method: &str) -> String {
    match method {
        "eth_chainId" => format!("\"0x{chain:x}\""),
        "eth_blockNumber" => "\"0x40\"".to_string(),
        "eth_getBlockByNumber" => "{\"baseFeePerGas\":\"0x3b9aca00\",\"number\":\"0x40\",\"timestamp\":\"0x64\"}".to_string(),
        "eth_feeHistory" => "{\"oldestBlock\":\"0x2d\",\"reward\":[[\"0x5f5e100\"]]}".to_string(),
        "eth_getBalance" => "\"0x7b\"".to_string(),
        "eth_call" => "\"0x01\"".to_string(),
        "eth_getProof" => "{\"storageHash\":\"0x01\",\"storageProof\":[]}".to_string(),
        "eth_getTransactionByHash" => "{\"hash\":\"0xab\",\"nonce\":\"0x1\"}".to_string(),
        _ => "null".to_string(),
    }
}

fn serve(chain: u64) -> (String, Arc<Mutex<Vec<String>>>) {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://{}", l.local_addr().expect("addr"));
    let asked = Arc::new(Mutex::new(Vec::new()));
    let kept = asked.clone();
    std::thread::spawn(move || {
        for s in l.incoming().flatten() {
            let kept = kept.clone();
            std::thread::spawn(move || {
                let mut s = s;
                let mut raw = Vec::new();
                let mut buf = [0u8; 4096];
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
                let one = |ask: &Value| {
                    let method = ask.member("method").and_then(|m| m.as_str()).unwrap_or("").to_string();
                    let id = match ask.member("id") {
                        Some(Value::Int(n)) => n.to_string(),
                        _ => "1".to_string(),
                    };
                    let said = answer(chain, &method);
                    kept.lock().unwrap().push(method);
                    format!("{{\"id\":{id},\"jsonrpc\":\"2.0\",\"result\":{said}}}")
                };
                let body = match zikaron_anchor::wire::parse(body.as_bytes()).and_then(|w| zikaron_anchor::wire::to_core(&w)) {
                    Some(Value::Arr(asks)) => format!("[{}]", asks.iter().map(one).collect::<Vec<_>>().join(",")),
                    Some(ask) => one(&ask),
                    None => return,
                };
                let _ = s.write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes());
            });
        }
    });
    (url, asked)
}

fn at(url: &str) -> Endpoint {
    Endpoint::at(CHAIN, NodeAddr::new(url))
}

#[test]
fn the_chain_is_read_through_this_crate_alone() {
    assert!(node::open_nodes_with(Arc::new(|url: &str| {
        OPENED.fetch_add(1, Ordering::SeqCst);
        rpc::Http::new(url).map(|h| Box::new(h) as Box<dyn rpc::Endpoint + Send>)
    })));
    patience::set_waits(Some(Duration::ZERO));
    let ((a, asked_a), (b, asked_b), (other, asked_other)) = (serve(CHAIN), serve(CHAIN), serve(1));
    let eps = [at(&a), at(&b)];
    let who = [0x11; 20];
    let _action = action::open(None);

    let (kept, left) = node::serving(&[at(&a), at(&other)], CHAIN).expect("one serves the chain");
    assert!(kept.len() == 1 && matches!(left.as_slice(), [Why::WrongChainNode { serves: 1, chain: CHAIN, .. }]), "{kept:?} {left:?}");
    assert_eq!(node::head_block(&eps, CHAIN).expect("a head"), (0x40, 2));
    assert_eq!(node::head_time(&eps, CHAIN).map(|(t, n, _)| (t, n)).expect("a head's time"), (0x64, 0x40));
    assert_eq!(node::head_time_now(&eps, CHAIN).expect("the latest head's time"), 0x64);
    assert_eq!(node::block_time(&eps, CHAIN, 0x40).expect("a block's time"), 0x64);

    let latest = Value::Str("0x40".into());
    let call = Value::Arr(vec![Value::Obj(vec![("to".into(), Value::Str("0x01".into()))]), latest.clone()]);
    let r = node::ask(&eps, "eth_getBalance", &Value::Arr(vec![Value::Str("0x01".into()), latest])).expect("asked");
    assert_eq!((r.value, r.single_source), (Value::Str("0x7b".into()), false));
    assert_eq!(node::ask_call(&eps, "eth_call", &call).expect("called").value, Value::Str("0x01".into()));
    let facts = ["storageHash", "storageProof"];
    assert!(node::ask_named(&eps, "eth_getProof", &call, &facts).is_ok_and(|r| r.value.member("storageHash").is_some()));
    assert!(node::ask_named_within(&eps, "eth_getProof", &call, &facts, Some(Duration::from_secs(9))).is_ok());

    assert_eq!(node::balance(&eps, CHAIN, &who).map(|(n, _)| n).expect("a balance"), 0x7b);
    assert_eq!(node::caught_up(&eps, CHAIN, &who, 1, 100), 0x7b, "read again when it falls short");
    let (fees, _) = node::fees(&eps, CHAIN);
    assert!(fees.from_chain, "the fees are the chain's: {fees:?}");

    let (nodes, left) = node::open_each(&eps, CHAIN).expect("opened");
    assert_eq!((nodes.iter().map(|(u, _)| u.as_str()).collect::<Vec<_>>(), left), (vec![a.as_str(), b.as_str()], Vec::new()));
    let urls: Vec<NodeAddr> = eps.iter().map(|e| e.url.clone()).collect();
    assert!(node::tx_known(&urls, CHAIN, &[0xab; 32]));
    assert!(matches!(node::tx_as_held(&urls, CHAIN, "0xab"), AsHeld::Held(_)));

    let none = node::ask(&[], "eth_call", &call).expect_err("no node");
    assert_eq!((none.code, none.code.as_str(), said(&none.why)), (Code::NoEndpoint, "NO_ENDPOINT", "eth_call".to_string()));
    assert_eq!(format!("{none:?}"), "Trouble { code: NoEndpoint, why: Text(\"eth_call\"), script: None }", "victim: a log or a record read by the words a refusal is printed in");
    assert_eq!(node::serving(&[at(&other)], CHAIN).expect_err("only another chain's").code, Code::WrongChain);

    let asked = |l: &Arc<Mutex<Vec<String>>>| l.lock().unwrap().len();
    assert!(asked(&asked_a) > 0 && asked(&asked_b) > 0, "both nodes were asked");
    assert!(asked_other.lock().unwrap().iter().all(|m| m == "eth_chainId"), "a node of another chain is asked its chain and nothing more");
    assert!(OPENED.load(Ordering::SeqCst) > 0, "every node opened by the way given; victim: whoever takes this crate without the sender and finds the reads were left behind in it");
}

#[test]
fn every_node_is_opened_in_the_one_place_a_given_way_reaches() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found: Vec<String> = Vec::new();
    let mut stack = vec![src.clone()];
    while let Some(dir) = stack.pop() {
        for e in std::fs::read_dir(&dir).expect("the source").flatten() {
            let path = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if !name.ends_with(".rs") || name == "tests.rs" || name.ends_with("_tests.rs") {
                continue;
            }
            let text = std::fs::read_to_string(&path).expect("a source file");
            let shipped = text.split("\n#[cfg(test)]").next().unwrap_or_default();
            let mut within = String::new();
            for line in shipped.lines() {
                let t = line.trim_start();
                if let Some(rest) = ["pub(crate) fn ", "pub fn ", "fn "].iter().find_map(|p| t.strip_prefix(p)) {
                    within = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                }
                if ["Http::new(", "Https::new(", "Rest::open("].iter().any(|w| line.contains(w)) {
                    found.push(format!("{name} {within}"));
                }
            }
        }
    }
    found.sort();
    found.dedup();
    assert_eq!(found, ["node.rs opened_at", "zka.rs main"], "a node opened past the given way; `zka` is a program of its own that dials the address it is handed");
}
