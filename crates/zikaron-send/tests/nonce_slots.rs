use std::io::{Read, Write};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use zikaron_anchor::nonce::{self, Gap, Own};
use zikaron_anchor::send::{Fees, Unsigned};
use zikaron_seal::queue::{Queue, Step};
use zikaron_send::batch::{self, Batch, Offer, Stuck};
use zikaron_send::gate;
use zikaron_send::node::{Endpoint, NodeAddr, Table};
use zikaron_send::one::{self, Call, Through};
use zikaron_send::{sent, Code, Trouble, Why};

const CHAIN: u64 = 31337;
const KEY: [u8; 32] = [7; 32];
const REGISTRY: [u8; 20] = [0x5f; 20];
const FEES: Fees = Fees { max_fee: 2_100_000_000, priority: 100_000_000, gas_limit: 60_000, from_chain: true, data: 0 };

fn me() -> [u8; 20] {
    zikaron::cryptox::address_of_privkey(&KEY).expect("an address")
}

fn hex(b: &[u8]) -> String {
    zikaron::hexfmt::encode(b)
}

#[derive(Clone, Default)]
struct Pool {
    latest: u64,
    pending: u64,
    holds: Vec<Vec<u8>>,
    keeps_to_itself: bool,
    silent: bool,
    deaf_to_counts: bool,
}

struct Node {
    url: String,
    pool: Arc<Mutex<Pool>>,
    raws: Arc<Mutex<Vec<Vec<u8>>>>,
    asked: Arc<Mutex<Vec<String>>>,
}

impl Node {
    fn sent(&self) -> Vec<u64> {
        self.raws.lock().unwrap().iter().filter_map(|r| Unsigned::of_raw(r)).map(|(t, _)| t.nonce).collect()
    }
    fn asked(&self, what: &str) -> usize {
        self.asked.lock().unwrap().iter().filter(|m| m.as_str() == what).count()
    }
}

fn answer(p: &mut Pool, raws: &mut Vec<Vec<u8>>, method: &str, body: &str) -> String {
    let first = body.split("\"params\":[\"").nth(1).and_then(|r| r.split('"').next()).unwrap_or("").to_string();
    let result = match method {
        "eth_chainId" => format!("\"0x{CHAIN:x}\""),
        _ if p.silent => return "\"error\":{\"code\":-32000,\"message\":\"busy\"}".into(),
        "eth_getTransactionCount" if p.deaf_to_counts => return "\"error\":{\"code\":-32000,\"message\":\"busy\"}".into(),
        "eth_getTransactionCount" => format!("\"0x{:x}\"", if body.contains("\"latest\"") { p.latest } else { p.pending }),
        "eth_blockNumber" => "\"0x40\"".into(),
        "eth_getBlockByNumber" => "{\"baseFeePerGas\":\"0x3b9aca00\",\"number\":\"0x40\",\"timestamp\":\"0x64\"}".into(),
        "eth_feeHistory" => "{\"oldestBlock\":\"0x2d\",\"reward\":[[\"0x5f5e100\"]]}".into(),
        "eth_estimateGas" => "\"0x5208\"".into(),
        "eth_getBalance" => "\"0xde0b6b3a7640000\"".into(),
        "eth_getCode" => "\"0x\"".into(),
        "eth_getLogs" => "[]".into(),
        "eth_getTransactionByHash" => match p.holds.iter().find(|r| !p.keeps_to_itself && hex(&zikaron::cryptox::keccak256(r)) == first) {
            Some(raw) => {
                let (t, from) = Unsigned::of_raw(raw).expect("a transaction");
                format!("{{\"blockHash\":null,\"blockNumber\":null,\"from\":\"{}\",\"hash\":\"{first}\",\"input\":\"0x\",\"nonce\":\"0x{:x}\"}}", hex(&from), t.nonce)
            }
            None => "null".into(),
        },
        "eth_sendRawTransaction" => {
            let raw = zikaron::hexfmt::decode(&first).unwrap_or_default();
            let hash = hex(&zikaron::cryptox::keccak256(&raw));
            raws.push(raw.clone());
            if Unsigned::of_raw(&raw).is_some_and(|(t, _)| t.nonce == p.pending) {
                p.pending += 1;
            }
            p.holds.push(raw);
            format!("\"{hash}\"")
        }
        _ => "null".into(),
    };
    format!("\"result\":{result}")
}

fn node(pool: Pool) -> Node {
    let l = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://{}", l.local_addr().expect("addr"));
    let (pool, raws, asked) = (Arc::new(Mutex::new(pool)), Arc::new(Mutex::new(Vec::new())), Arc::new(Mutex::new(Vec::new())));
    let (p, r, a) = (pool.clone(), raws.clone(), asked.clone());
    std::thread::spawn(move || {
        for s in l.incoming().flatten() {
            let (p, r, a) = (p.clone(), r.clone(), a.clone());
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
                a.lock().unwrap().push(method.clone());
                let member = answer(&mut p.lock().unwrap(), &mut r.lock().unwrap(), &method, &body);
                let body = format!("{{\"id\":{id},\"jsonrpc\":\"2.0\",{member}}}");
                let _ = s.write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes());
            });
        }
    });
    Node { url, pool, raws, asked }
}

fn pair(a: Pool, b: Pool) -> [Node; 2] {
    zikaron_anchor::patience::set_waits(Some(Duration::ZERO));
    [node(a), node(b)]
}

fn at(latest: u64, pending: u64) -> Pool {
    Pool { latest, pending, ..Pool::default() }
}

fn eps(nodes: &[Node]) -> Vec<Endpoint> {
    nodes.iter().map(|n| Endpoint::at(CHAIN, n.url.as_str())).collect()
}

fn urls(nodes: &[Node]) -> Vec<NodeAddr> {
    nodes.iter().map(|n| NodeAddr::new(n.url.clone())).collect()
}

struct Key;

impl batch::Signer for Key {
    fn from(&self) -> Option<[u8; 20]> {
        Some(me())
    }
    fn sign(&self, chain: u64, registry: Option<[u8; 20]>, hashes: &[[u8; 32]], input: Option<Vec<u8>>, fees: Fees, nonce: u64) -> Result<(Vec<u8>, [u8; 32]), zikaron_anchor::rpc::Trouble> {
        zikaron_anchor::send::sign_at(&KEY, chain, zikaron_anchor::send::Form::Registry, registry, hashes, input, fees, nonce)
    }
    fn seal_at(&self, dir: &std::path::Path) -> Option<sent::Seal> {
        Some(sent::Seal::of(&KEY, dir))
    }
}

impl one::PlainSigner for Key {
    fn from(&self) -> Option<[u8; 20]> {
        Some(me())
    }
    fn sign_plain(&self, chain: u64, to: [u8; 20], value: u128, data: &[u8], fees: Fees, nonce: u64) -> Result<(Vec<u8>, [u8; 32]), zikaron_anchor::rpc::Trouble> {
        zikaron_anchor::send::sign_plain(&KEY, chain, to, value, data, fees, nonce)
    }
    fn seal_at(&self, dir: &std::path::Path) -> Option<sent::Seal> {
        Some(sent::Seal::of(&KEY, dir))
    }
}

struct Home {
    queue: Mutex<Queue>,
    machine: std::path::PathBuf,
}

impl Home {
    fn new(tag: &str) -> Home {
        let machine = std::env::temp_dir().join(format!("zk-nonce-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&machine);
        std::fs::create_dir_all(&machine).expect("a machine folder");
        Home { queue: Mutex::new(Queue { chain: CHAIN, ..Queue::default() }), machine }
    }

    fn out_in_queue(&self, id: u8, nonce: u64) -> Vec<u8> {
        let (raw, hash) = zikaron_anchor::send::sign_at(&KEY, CHAIN, zikaron_anchor::send::Form::Registry, Some(REGISTRY), &[[id; 32]], None, FEES, nonce).expect("signed");
        let (id, tx) = (hex(&[id; 32]), hex(&hash));
        let mut q = self.queue.lock().unwrap();
        let _ = q.push(&id, 1);
        q.mark(&[id], Step::Submitted { tx: tx.clone(), chain: CHAIN, nonce: Some(nonce) });
        q.keep_raw(&tx, &raw);
        raw
    }

    fn out_in_records(&self, call: &Call, nonce: u64) -> Vec<u8> {
        let (raw, hash) = zikaron_anchor::send::sign_plain(&KEY, call.chain, call.to, call.value, &call.data, FEES, nonce).expect("signed");
        let dir = sent::place(&self.machine, call.chain, &me(), &call.to, &call.data);
        sent::land(&dir, &sent::Seal::of(&KEY, &dir), nonce, &hash, Some(&raw)).expect("landed");
        raw
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.machine);
    }
}

#[derive(Debug)]
struct Fail(Option<Trouble>);

impl From<Trouble> for Fail {
    fn from(t: Trouble) -> Fail {
        Fail(Some(t))
    }
}

impl From<zikaron_seal::Trouble> for Fail {
    fn from(_: zikaron_seal::Trouble) -> Fail {
        Fail(None)
    }
}

impl zikaron_send::End for Home {
    type Fail = Fail;
    fn code_of(f: &Fail) -> Option<String> {
        f.0.as_ref().map(|t| t.code.as_str().to_string())
    }
    fn put_out(f: Fail, _tx: &str) -> Fail {
        f
    }
    fn read_queue(&self) -> Result<Queue, Fail> {
        Ok(self.queue.lock().unwrap().clone())
    }
    fn write_queue(&self, q: &Queue) -> Result<(), Fail> {
        *self.queue.lock().unwrap() = q.clone();
        Ok(())
    }
    fn pile(&self) -> Result<Vec<Vec<u8>>, Fail> {
        Ok(Vec::new())
    }
    fn behind(&self, _lacks: &[String]) -> Fail {
        Fail(None)
    }
    fn unread(&self, f: Fail) -> Fail {
        f
    }
    fn mark(&self) -> Result<Option<zikaron_seal::unfetched::State>, Fail> {
        Ok(None)
    }
    fn lift(&self) -> Result<(), Fail> {
        Ok(())
    }
    fn machine(&self) -> Result<std::path::PathBuf, Fail> {
        Ok(self.machine.clone())
    }
}

impl zikaron_send::Facts for Home {
    fn known(&self) -> zikaron_anchor::scan::Known {
        zikaron_anchor::scan::Known::default()
    }
    fn add(&self, _: &[(Vec<u64>, zikaron_anchor::scan::Sightings)], _: &[u64]) {}
}

fn gate_ask(home: &Home, nodes: &[Node]) -> gate::Ask {
    gate::Ask { root: home.machine.clone(), lanes: vec![gate::Lane { chain: CHAIN, registry: REGISTRY, from_block: 0, eps: eps(nodes), sites: zikaron_anchor::revoke::Sites::table(CHAIN) }], own: Some(hex(&me())) }
}

fn batch_of(id: u8, nodes: &[Node]) -> Batch {
    Batch { ids: vec![hex(&[id; 32])], hashes: vec![[id; 32]], chain: CHAIN, registry: REGISTRY, sites: zikaron_anchor::revoke::Sites::table(CHAIN), urls: urls(nodes), backoff: Vec::new(), basis: Vec::new(), carried: None }
}

fn queue_one(home: &Home, nodes: &[Node], id: u8) -> Result<(), Fail> {
    let _ = home.queue.lock().unwrap().push(&hex(&[id; 32]), 1);
    batch::anchor(home, batch_of(id, nodes), &Key, None, FEES, gate_ask(home, nodes)).map(|_| ())
}

fn transfer(to: u8) -> Call {
    Call::transfer(CHAIN, [to; 20], 5)
}

fn send_one(home: &Home, nodes: &[Node], to: u8) -> Trouble {
    let pass = gate::pass(&gate_ask(home, nodes), home, &gate::Touches::None).expect("the gate");
    one::send(Through::Gate(&pass), &home.machine, &urls(nodes), &transfer(to), &Key, FEES, Duration::ZERO).expect_err("no node puts it in a block")
}

fn direct(home: &Home, nodes: &[Node], id: u8) -> bool {
    let own = sent::own(&home.machine, CHAIN, &me(), &|d| Some(sent::Seal::of(&KEY, d)));
    let mut table = Table::new(eps(nodes), CHAIN).owning(own);
    zikaron_anchor::send::anchor_at(&mut table, &KEY, CHAIN, zikaron_anchor::send::Form::Registry, Some(REGISTRY), &[[id; 32]], None, Duration::ZERO, zikaron_anchor::send::At::Next, &mut |_, _, _| Ok(()), &mut |_, _, _| Ok(())).is_ok()
}

fn sent_at(nodes: &[Node]) -> Vec<u64> {
    nodes.iter().flat_map(Node::sent).collect::<std::collections::BTreeSet<u64>>().into_iter().collect()
}

const ROADS: [&str; 3] = ["the queue", "a transfer", "sent straight from the command line"];

fn go(road: &str, home: &Home, nodes: &[Node], n: u8) {
    match road {
        "the queue" => queue_one(home, nodes, n).unwrap_or_else(|f| panic!("{road}: {f:?}")),
        "a transfer" => assert_eq!(send_one(home, nodes, n).code, Code::NotIncluded, "{road}: handed over and waited on"),
        _ => assert!(direct(home, nodes, n), "{road}"),
    }
}

#[test]
fn a_slot_one_node_alone_counts_is_not_passed_over() {
    for road in ROADS {
        let nodes = pair(at(5, 6), at(5, 5));
        go(road, &Home::new("alone"), &nodes, 1);
        assert_eq!(sent_at(&nodes), [5], "{road}; victim: a seller whose account has a gap on this chain, and whose every later transaction says it is sent and never gets into a block");
    }
}

#[test]
fn a_slot_two_places_count_is_taken_and_one_place_is_taken_at_its_word() {
    for road in ROADS {
        let nodes = pair(at(5, 6), at(5, 6));
        go(road, &Home::new("two"), &nodes, 1);
        assert_eq!(sent_at(&nodes), [6], "{road}");
        let one = [node(at(5, 8))];
        go(road, &Home::new("one"), &one, 1);
        assert_eq!(sent_at(&one), [8], "{road}: a table of one place");
    }
}

#[test]
fn two_sent_in_a_row_fill_the_gap_and_go_on_though_a_node_counts_what_stands_behind_it() {
    for road in ROADS {
        let home = Home::new("behind");
        let nodes = pair(at(5, 7), at(5, 5));
        go(road, &home, &nodes, 1);
        assert_eq!(sent_at(&nodes), [5], "{road}: the first fills the gap");
        let raw = nodes.iter().flat_map(|n| n.raws.lock().unwrap().clone()).next().expect("sent");
        for n in &nodes {
            let mut p = n.pool.lock().unwrap();
            if !p.holds.contains(&raw) {
                p.holds.push(raw.clone());
            }
            p.pending = p.pending.max(6);
        }
        go(road, &home, &nodes, 2);
        assert_eq!(sent_at(&nodes), [5, 6], "{road}: the second goes on from it");
    }
}

#[test]
fn one_sent_from_here_that_a_single_node_holds_is_not_replaced() {
    for road in ROADS {
        for kept in ["the queue", "the records"] {
            if kept == "the queue" && road == ROADS[2] {
                continue;
            }
            for shows in [true, false] {
                let home = Home::new("held");
                let raw = if kept == "the queue" { home.out_in_queue(9, 5) } else { home.out_in_records(&transfer(9), 5) };
                let nodes = pair(Pool { holds: vec![raw], keeps_to_itself: !shows, ..at(5, 6) }, at(5, 5));
                go(road, &home, &nodes, 1);
                assert_eq!(sent_at(&nodes), [6], "{road}, the one before in {kept}, its node {}; victim: one whose good transaction in a private pool is replaced by the next", if shows { "showing it" } else { "only counting it" });
            }
        }
    }
}

#[test]
fn one_sent_from_here_that_no_node_holds_gives_its_slot_up() {
    for road in ROADS {
        let home = Home::new("dropped");
        let _ = if road == "the queue" { home.out_in_records(&transfer(9), 5) } else { home.out_in_queue(9, 5) };
        let nodes = pair(at(5, 5), at(5, 5));
        go(road, &home, &nodes, 1);
        assert_eq!(sent_at(&nodes), [5], "{road}");
    }
}

fn stuck(raw: &[u8], nonce: u64, replay: bool) -> Stuck {
    let tx = hex(&zikaron::cryptox::keccak256(raw));
    let input = zikaron_anchor::send::registry_calldata(&[[9; 32]]);
    Stuck { txs: vec![tx], chain: CHAIN, from: me(), nonce, to: REGISTRY, input, sent: FEES, offer: Offer::Unheld { fees: FEES, base_now: 1 }, left: Vec::new(), unpriced: None, need: None, replay: replay.then(|| raw.to_vec()) }
}

fn is_gap(t: Option<Trouble>, next: u64, nonce: u64) -> bool {
    t.is_some_and(|t| t.code == Code::NonceGap && t.why == Why::NonceGap { next, nonce })
}

#[test]
fn a_batch_sent_again_behind_a_gap_is_refused_by_name_and_nothing_moves() {
    for replay in [true, false] {
        let go = |home: &Home, nodes: &[Node], raw: &[u8]| batch::again(home, batch_of(9, nodes), stuck(raw, 6, replay), FEES, &Key, gate_ask(home, nodes)).map(|_| ());
        let home = Home::new("again");
        let raw = home.out_in_queue(9, 6);
        let before = home.queue.lock().unwrap().clone();
        let nodes = pair(at(5, 5), at(5, 5));
        let Err(Fail(t)) = go(&home, &nodes, &raw) else { panic!("refused; victim: one told a batch is waiting for its block that can never have one") };
        assert!(is_gap(t, 5, 6), "names the next slot and its own");
        assert_eq!((sent_at(&nodes).len(), home.queue.lock().unwrap().clone() == before), (0, true), "nothing broadcast, the queue as it was");

        let nodes = pair(at(6, 6), at(6, 6));
        go(&home, &nodes, &raw).expect("no gap: sent as before");
        assert_eq!(sent_at(&nodes), [6]);

        let nodes = pair(at(5, 5), Pool { deaf_to_counts: true, ..Pool::default() });
        go(&home, &nodes, &raw).expect("a node that did not say: not taken for a gap");
        assert_eq!(sent_at(&nodes), [6]);

        let first = home.out_in_records(&transfer(3), 5);
        let nodes = pair(Pool { holds: vec![first], ..at(5, 6) }, at(5, 5));
        go(&home, &nodes, &raw).expect("the one before is out, held by one node");
        assert_eq!(sent_at(&nodes), [6]);
    }
}

#[test]
fn a_transfer_sent_again_behind_a_gap_is_refused_by_name_and_nothing_moves() {
    let home = Home::new("one-again");
    let raw = home.out_in_records(&transfer(1), 6);
    let records = || sent::own(&home.machine, CHAIN, &me(), &|d| Some(sent::Seal::of(&KEY, d)));
    let before = records();
    let nodes = pair(at(5, 5), at(5, 5));
    assert!(is_gap(Some(send_one(&home, &nodes, 1)), 5, 6));
    assert_eq!((sent_at(&nodes).len(), records() == before), (0, true));
    let nodes = pair(at(6, 6), at(6, 6));
    assert_eq!(send_one(&home, &nodes, 1).code, Code::NotIncluded, "no gap: the same bytes again, waited on");
    assert_eq!(nodes.iter().flat_map(|n| n.raws.lock().unwrap().clone()).collect::<Vec<_>>(), [raw]);

    let nodes = pair(at(5, 5), at(5, 5));
    assert_eq!(send_one(&home, &nodes, 2).code, Code::NotIncluded);
    assert_eq!(sent_at(&nodes), [5], "any other transaction of this account fills the gap, as the refusal says");
}

#[test]
fn a_program_with_records_of_its_own_asks_the_same_question() {
    let nodes = pair(at(5, 6), at(5, 5));
    let mine = |nonce| Own { chain: Some(CHAIN), from: Some(me()), nonce, tx: [9; 32] };
    assert_eq!(nonce::next(&eps(&nodes), CHAIN, &me(), &[]).ok(), Some(5));
    assert_eq!(nonce::next(&eps(&nodes), CHAIN, &me(), &[mine(5)]).ok(), Some(6));
    assert_eq!(nonce::gap(&eps(&nodes), CHAIN, &me(), &[], 7), Some(Gap { next: 5, nonce: 7 }));
    assert_eq!(nonce::gap(&eps(&nodes), CHAIN, &me(), &[mine(5)], 7), Some(Gap { next: 6, nonce: 7 }));
    assert_eq!(nonce::gap(&eps(&nodes), CHAIN, &me(), &[mine(5)], 6), None);
    let dead = pair(Pool { silent: true, ..Pool::default() }, Pool { silent: true, ..Pool::default() });
    assert!(nonce::next(&eps(&dead), CHAIN, &me(), &[]).is_err(), "no node answered: no slot is guessed");
    assert_eq!(nonce::gap(&eps(&dead), CHAIN, &me(), &[], 7), None);
}

#[test]
fn a_send_asks_each_node_two_counts_and_no_hash_while_nothing_is_out() {
    let nodes = pair(at(5, 5), at(5, 5));
    assert_eq!(nonce::next(&eps(&nodes), CHAIN, &me(), &[]).ok(), Some(5));
    for n in &nodes {
        assert!(n.asked("eth_getTransactionCount") <= 2 && n.asked("eth_getTransactionByHash") == 0, "{:?}", n.asked.lock().unwrap());
    }
}

#[test]
fn a_slow_third_node_is_not_waited_for_once_two_agree() {
    zikaron_anchor::patience::set_waits(Some(Duration::ZERO));
    let l = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let slow = format!("http://{}", l.local_addr().expect("addr"));
    let nodes = pair(at(5, 5), at(5, 5));
    let mut all = eps(&nodes);
    all.push(Endpoint::at(CHAIN, slow.as_str()));
    let began = std::time::Instant::now();
    assert_eq!(nonce::next(&all, CHAIN, &me(), &[]).ok(), Some(5));
    assert!(began.elapsed() < Duration::from_secs(2), "{:?}", began.elapsed());
    drop(l);
}
