use super::*;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
struct Node {
    place: String,
    chain: u64,
    head: u64,
    asked: Arc<Mutex<Vec<(String, Option<(u64, u64)>)>>>,
}

impl Node {
    fn new(place: &str, chain: u64, head: u64) -> Node {
        Node { place: place.to_string(), chain, head, asked: Default::default() }
    }
    fn log_ranges(&self) -> Vec<(u64, u64)> {
        self.asked.lock().unwrap().iter().filter_map(|(_, r)| *r).collect()
    }
}

impl Endpoint for Node {
    fn call(&mut self, method: &str, params: &Value) -> Result<W, Trouble> {
        let range = (method == "eth_getLogs").then(|| {
            let f = params.as_arr().and_then(|p| p.first()).cloned().unwrap_or(Value::Null);
            let n = |k: &str| f.member(k).and_then(Value::as_str).and_then(|x| u64::from_str_radix(x.trim_start_matches("0x"), 16).ok()).unwrap_or(0);
            (n("fromBlock"), n("toBlock"))
        });
        self.asked.lock().unwrap().push((method.to_string(), range));
        match method {
            "eth_chainId" => Ok(crate::wire::parse(format!("\"0x{:x}\"", self.chain).as_bytes()).expect("json")),
            "eth_blockNumber" => Ok(crate::wire::parse(format!("\"0x{:x}\"", self.head).as_bytes()).expect("json")),
            "eth_getLogs" => Ok(crate::wire::parse(b"[]").expect("json")),
            _ => Ok(crate::wire::parse(b"null").expect("json")),
        }
    }
    fn name(&self) -> String {
        self.place.clone()
    }
    fn place(&self) -> String {
        self.place.clone()
    }
}

fn a20(s: &str) -> [u8; 20] {
    zikaron::hexfmt::decode(s).and_then(|b| b.try_into().ok()).expect("an address")
}

fn presets() -> Vec<(u64, [u8; 20], u64)> {
    let mut out = Vec::new();
    for r in crate::deploy::ROWS {
        out.push((r.chain_id, a20(r.registry), r.from_block));
    }
    for r in crate::revoke::ROWS {
        out.push((r.chain_id, a20(r.at), r.from_block));
    }
    for (chain, at, from) in crate::book::ROWS {
        out.push((chain, a20(at), from));
    }
    out
}

fn first_asked(place: &str, chain: u64, addresses: Vec<[u8; 20]>, from: u64, head: u64) -> Option<u64> {
    let mut node = Node::new(place, chain, head);
    let filter = LogFilter { addresses, topics: Vec::new() };
    logs_over_window(&mut node, chain, &filter, from, head).expect("read");
    node.log_ranges().iter().map(|(f, _)| *f).min()
}

#[test]
fn a_log_question_on_a_preset_contract_starts_no_earlier_than_its_deployment_block() {
    crate::patience::set_waits(Some(std::time::Duration::ZERO));
    let _action = crate::action::open(None);
    assert_eq!(presets().len(), crate::deploy::ROWS.len() + crate::revoke::ROWS.len() + crate::book::ROWS.len(), "every preset chain, three contracts each");
    for r in crate::deploy::ROWS {
        assert!(crate::revoke::row(r.chain_id).is_some() && crate::book::row(r.chain_id).is_some(), "{}: its three contracts are in the three tables", r.name);
    }
    for (i, (chain, at, deployed)) in presets().into_iter().enumerate() {
        let head = deployed + 64;
        assert_eq!(first_asked(&format!("floor-{i}"), chain, vec![at], 0, head), Some(deployed), "chain {chain}: asked from 0, the question starts at the contract's deployment block");
        assert_eq!(first_asked(&format!("floor-later-{i}"), chain, vec![at], deployed + 10, head), Some(deployed + 10), "chain {chain}: a later start is kept");
        assert_eq!(first_asked(&format!("floor-unknown-{i}"), chain, vec![at, [0x99; 20]], 0, head), Some(0), "chain {chain}: one address with no deployment block known: the start as given");
        assert_eq!(first_asked(&format!("floor-below-{i}"), chain, vec![at], 0, deployed - 1), None, "chain {chain}: a head below the deployment block: no question");
        let node = Node::new(&format!("floor-ahead-{i}"), chain, head);
        let asks = log_asks(&node, chain, &LogFilter { addresses: vec![at], topics: Vec::new() }, 0, head, None);
        let starts: Vec<u64> = asks.iter().filter(|(m, _)| *m == "eth_getLogs").filter_map(|(_, p)| p.as_arr()?.first()?.member("fromBlock")?.as_str().and_then(|x| u64::from_str_radix(x.trim_start_matches("0x"), 16).ok())).collect();
        assert_eq!(starts, vec![deployed], "chain {chain}: the question asked ahead starts where the read does");
        node.asked.lock().unwrap().clear();
    }
    for r in crate::deploy::ROWS {
        let sites = crate::revoke::Sites::table(r.chain_id);
        let registries = sites.registries(&[a20(r.registry)]);
        let earliest = presets().into_iter().filter(|(c, a, _)| *c == r.chain_id && registries.contains(a)).map(|(_, _, b)| b).min().expect("known");
        assert_eq!(first_asked(&format!("floor-pair-{}", r.chain_id), r.chain_id, registries.clone(), 0, earliest + 1_000_000), Some(earliest), "chain {}: the registry with the revocation contract: the earlier of the two", r.chain_id);
    }
    assert_eq!(first_asked("floor-local", 31_337, vec![a20(crate::deploy::ROWS[0].registry)], 0, 100), Some(0), "a chain not in the tables: the start as given");
}

const INDEX_URL: &str = "https://logs.example.org/floor";

#[test]
fn the_log_index_is_asked_no_earlier_than_the_deployment_block_either() {
    crate::patience::set_waits(Some(std::time::Duration::ZERO));
    let _action = crate::action::open(None);
    let r = crate::deploy::ROWS[1];
    let head = r.from_block + 500;
    let index = Node::new(INDEX_URL, r.chain_id, head);
    let one = index.clone();
    crate::action::read_logs_at(crate::action::LogIndexes { nodes: vec![(r.chain_id, INDEX_URL.to_string())], seeded: Vec::new(), open: Arc::new(move |_| Some(Box::new(one.clone()) as Box<dyn Endpoint + Send>)) });
    let a = Node::new("floor-indexed-a", r.chain_id, head);
    let b = Node::new("floor-indexed-b", r.chain_id, head);
    let eps: Vec<Box<dyn Endpoint + Send>> = vec![Box::new(a.clone()), Box::new(b.clone())];
    let got = logs_agreed(eps, r.chain_id, &LogFilter { addresses: vec![a20(r.registry)], topics: Vec::new() }, 0, head);
    assert!(got.refused.is_empty(), "{:?}", got.refused);
    assert_eq!(index.log_ranges(), [(r.from_block, head)], "the log index is asked from the deployment block");
}
