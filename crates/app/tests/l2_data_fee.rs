use app::chainx::Endpoint;
use app::key::Address;
use std::io::{Read, Write};
use std::net::TcpListener;

const CHAIN: u64 = 31337;
const FEE: u128 = 7_000_000_000_000;

fn node(oracle_fee: Option<u128>) -> String {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://{}", l.local_addr().expect("addr"));
    std::thread::spawn(move || {
        for s in l.incoming().flatten() {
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
                let calls: Vec<String> = if body.trim_start().starts_with('[') { body.split("{\"jsonrpc\"").skip(1).map(|c| format!("{{\"jsonrpc\"{c}")).collect() } else { vec![body.clone()] };
                let mut answers = Vec::new();
                for call in &calls {
                    let method = call.split("\"method\":\"").nth(1).and_then(|r| r.split('"').next()).unwrap_or("").to_string();
                    let id = call.split("\"id\":").nth(1).and_then(|r| r.split([',', '}', ']']).next()).unwrap_or("1").trim().to_string();
                    let ok = |r: &str| format!("{{\"jsonrpc\":\"2.0\",\"id\":{id},\"result\":{r}}}");
                    answers.push(match method.as_str() {
                        "eth_chainId" => ok("\"0x7a69\""),
                        "eth_blockNumber" => ok("\"0x40\""),
                        "eth_getBlockByNumber" => ok("{\"baseFeePerGas\":\"0x3b9aca00\",\"number\":\"0x40\",\"timestamp\":\"0x64\"}"),
                        "eth_feeHistory" => ok("{\"oldestBlock\":\"0x2d\",\"reward\":[[\"0x5f5e100\"]]}"),
                        "eth_estimateGas" => ok("\"0x5208\""),
                        "eth_getTransactionCount" => ok("\"0x0\""),
                        "eth_getBalance" => ok("\"0x0\""),
                        "eth_getCode" => ok(if oracle_fee.is_some() { "\"0x60\"" } else { "\"0x\"" }),
                        "eth_call" => match oracle_fee {
                            Some(f) => ok(&format!("\"0x{f:064x}\"")),
                            None => ok("\"0x\""),
                        },
                        _ => ok("null"),
                    });
                }
                let body = if calls.len() > 1 { format!("[{}]", answers.join(",")) } else { answers.pop().unwrap_or_default() };
                let _ = s.write_all(format!("HTTP/1.1 200 X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes());
            });
        }
    });
    url
}

fn eps(oracle_fee: Option<u128>) -> Vec<Endpoint> {
    zikaron_anchor::patience::set_waits(Some(std::time::Duration::ZERO));
    vec![Endpoint::at(CHAIN, node(oracle_fee).as_str())]
}

#[test]
fn the_reroot_fee_counts_each_calls_data_fee_where_the_oracle_has_code() {
    let (registry, to, office) = (Address([0x5f; 20]), Address([0x31; 20]), Address([0x32; 20]));
    let calls = 3;
    let read = |oracle| app::action::reroot_reading(&eps(oracle), CHAIN, registry, b"a reroot entry", calls, to, office).expect("the reading is made");
    let (bare, charged) = (read(None), read(Some(FEE)));
    assert_eq!(charged.need, bare.need + FEE * 2 * calls as u128, "the new root's key is to hold each call's data fee as well: {bare:?} {charged:?}");
    assert_eq!(charged.cost, bare.cost + FEE, "the transfer to the new root costs its own data fee as well");
    assert!(charged.give > bare.give, "what is given grows with the need");
}

#[test]
fn enrolment_wants_the_declares_data_fee_in_the_roots_key_where_the_oracle_has_code() {
    let (book, root, office) = ([0x5e; 20], Address([0x41; 20]), Address([0x42; 20]));
    let declare = zikaron_send::one::Call::book(CHAIN, book, zikaron_anchor::book::Call::Declare, &office.0);
    let read = |oracle| app::action::declare_funds(&eps(oracle), CHAIN, &declare, &root).expect("the reading is made");
    let ((bare_fees, _, bare), (fees, _, need)) = (read(None), read(Some(FEE)));
    assert_eq!((bare_fees.data, fees.data), (0, FEE), "the oracle's answer is the declare's data fee");
    assert_eq!(need, bare + FEE * 2, "the root's key is to hold the declare's data fee as well");
}
