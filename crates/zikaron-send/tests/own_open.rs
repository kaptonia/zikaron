use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use zikaron::json::Value;
use zikaron_anchor::patience;
use zikaron_send::node::{self, Endpoint, NodeAddr};
use zikaron_send::{Code, Why};

const CHAIN: u64 = 31337;

fn node(chain: u64, late: Duration) -> (String, Arc<Mutex<Vec<String>>>) {
    node_answering_after(Duration::ZERO, chain, late)
}

fn node_answering_after(pause: Duration, chain: u64, late: Duration) -> (String, Arc<Mutex<Vec<String>>>) {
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
                let method = body.split("\"method\":\"").nth(1).and_then(|r| r.split('"').next()).unwrap_or("").to_string();
                let id = body.split("\"id\":").nth(1).and_then(|r| r.split([',', '}']).next()).unwrap_or("1").trim().to_string();
                kept.lock().unwrap().push(method.clone());
                std::thread::sleep(pause);
                let result = match method.as_str() {
                    "eth_chainId" => format!("\"0x{chain:x}\""),
                    "eth_getProof" => {
                        std::thread::sleep(late);
                        "{\"storageHash\":\"0x01\",\"storageProof\":[]}".to_string()
                    }
                    _ => "\"0x5\"".to_string(),
                };
                let body = format!("{{\"id\":{id},\"jsonrpc\":\"2.0\",\"result\":{result}}}");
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
fn with_no_way_given_the_table_is_dialled_and_each_node_is_opened_once_beside_its_address() {
    let (a, asked_a) = node(CHAIN, Duration::ZERO);
    let (b, asked_b) = node(CHAIN, Duration::ZERO);
    let (other, asked_other) = node_answering_after(Duration::from_millis(150), 1, Duration::ZERO);
    let eps = [at(&a), at(&other), at(&b), at(&a), at("not an address"), Endpoint::at(1, NodeAddr::new(other.clone()))];
    let q = Value::Arr(vec![Value::Str("0x01".into()), Value::Str("0x40".into())]);
    assert!(node::ask(&[at(&a), at(&b)], "eth_getBalance", &q).is_ok_and(|r| !r.single_source), "asked of the nodes at their addresses");
    let (nodes, left) = node::open_each(&eps, CHAIN).expect("opened");
    assert_eq!(nodes.iter().map(|(u, _)| u.as_str()).collect::<Vec<_>>(), [a.as_str(), b.as_str()], "a node written twice once, one of another chain not at all, though it is the last to say so");
    assert!(left.iter().any(|w| matches!(w, Why::WrongChainNode { serves: 1, chain: CHAIN, .. })) && left.iter().any(|w| matches!(w, Why::Scheme { .. })), "{left:?}: what is not opened is said; victim: whoever reads one node's word for what became of a payment as every node's");
    for (_, mut ep) in nodes {
        assert!(patience::ask(ep.as_mut(), "eth_gasPrice", &Value::Arr(Vec::new())).is_ok());
    }
    for (name, asked, n) in [("a", &asked_a, 1), ("b", &asked_b, 1), ("other", &asked_other, 0)] {
        assert_eq!(asked.lock().unwrap().iter().filter(|m| *m == "eth_gasPrice").count(), n, "{name}");
    }
    assert_eq!(node::open_each(&[at(&other)], CHAIN).err().expect("none left").code, Code::WrongChain);
    assert_eq!(node::open_each(&eps[5..], CHAIN).err().expect("no row").code, Code::NoEndpoint);
    assert_eq!(node::open_each(&[at("not an address")], CHAIN).err().expect("no address").code, Code::SettingsShape);
}

#[test]
fn the_time_a_caller_names_is_the_time_the_node_is_given() {
    let (late, asked) = node(CHAIN, Duration::from_millis(400));
    let ask = |within: Option<Duration>| node::ask_named_within(&[at(&late)], "eth_getProof", &Value::Arr(Vec::new()), &["storageHash", "storageProof"], within);
    assert_eq!(ask(Some(Duration::from_millis(40))).expect_err("given up").code, Code::NodeTimeout);
    assert!(ask(None).is_ok_and(|r| r.single_source && r.value.member("storageHash").is_some()), "none named: the whole of a heavy read's time");
    assert_eq!(asked.lock().unwrap().iter().filter(|m| *m == "eth_getProof").count(), 2);
}
