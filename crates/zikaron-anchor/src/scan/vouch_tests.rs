use super::*;
use std::sync::{Arc, Mutex};

const CHAIN: u64 = 1;
const REGISTRY: [u8; 20] = [0x11; 20];
const OTHER: [u8; 20] = [0x12; 20];
const INDEX_URL: &str = "https://logs.vouch.test/index";

fn log(at: &[u8; 20], b: u64) -> String {
    format!(r#"{{"address":"{}","blockHash":"0x{b:064x}","blockNumber":"0x{b:x}","data":"0x","logIndex":"0x0","topics":[],"transactionHash":"0x{b:064x}","transactionIndex":"0x0"}}"#, hex20(at))
}

#[derive(Clone)]
struct Node {
    place: String,
    head: Arc<std::sync::atomic::AtomicU64>,
    blocks: Arc<Mutex<Vec<u64>>>,
    refuses_for: Option<[u8; 20]>,
    tx_less: bool,
    rises: u64,
    widest: Option<u64>,
    says: Option<&'static str>,
    prunes: bool,
    tampers: bool,
    early: Arc<std::sync::atomic::AtomicUsize>,
    spans: Arc<Mutex<Vec<(u64, u64)>>>,
    asked: Arc<Mutex<Vec<(String, String)>>>,
}

impl Node {
    fn new(place: &str, blocks: &[u64]) -> Node {
        Node { place: place.to_string(), head: Arc::new(std::sync::atomic::AtomicU64::new(1_000)), blocks: Arc::new(Mutex::new(blocks.to_vec())), refuses_for: None, tx_less: false, rises: 0, widest: None, says: None, prunes: false, tampers: false, early: Default::default(), spans: Default::default(), asked: Default::default() }
    }
    fn receipts(&self) -> Vec<String> {
        let mut r: Vec<String> = self.asked.lock().unwrap().iter().filter(|(m, _)| m == "eth_getTransactionReceipt").map(|(_, p)| p.clone()).collect();
        r.sort();
        r.dedup();
        r
    }
    fn asked(&self, method: &str) -> usize {
        self.asked.lock().unwrap().iter().filter(|(m, _)| m == method).count()
    }
    fn forget(&self) {
        self.asked.lock().unwrap().clear();
    }
}

impl Endpoint for Node {
    fn call(&mut self, method: &str, params: &Value) -> Result<W, Trouble> {
        let first = params.as_arr().and_then(|p| p.first()).cloned().unwrap_or(Value::Null);
        self.asked.lock().unwrap().push((method.to_string(), first.as_str().unwrap_or_default().to_string()));
        let n = |v: Option<&Value>| v.and_then(Value::as_str).and_then(|x| u64::from_str_radix(x.trim_start_matches("0x"), 16).ok()).unwrap_or(0);
        let blocks = self.blocks.lock().unwrap().clone();
        let text = match method {
            "eth_chainId" => "\"0x1\"".to_string(),
            "eth_blockNumber" => format!("\"0x{:x}\"", self.head.fetch_add(self.rises, std::sync::atomic::Ordering::SeqCst)),
            "eth_getLogs" => {
                let at = first.member("address").and_then(Value::as_arr).and_then(|a| a.first()).and_then(Value::as_str).and_then(zikaron::hexfmt::decode).and_then(|b| <[u8; 20]>::try_from(b).ok()).unwrap_or(REGISTRY);
                if self.refuses_for == Some(at) {
                    return Err(Trouble::Node(r#"{"code":-32005,"message":"query limit exceeded"}"#.into()));
                }
                let (from, to) = (n(first.member("fromBlock")), n(first.member("toBlock")));
                self.spans.lock().unwrap().push((from, to));
                if let Some(w) = self.widest.filter(|w| to.saturating_sub(from) + 1 > *w) {
                    return Err(Trouble::Node(match self.says {
                        Some(words) => format!(r#"{{"code":-32000,"message":"{words}"}}"#),
                        None => format!(r#"{{"code":-32005,"message":"at most {w} blocks per request"}}"#),
                    }));
                }
                let shown = |b: u64| if self.tampers { log(&at, b).replace(r#""data":"0x""#, r#""data":"0x01""#) } else if self.tx_less { log(&at, b).replace(&format!(r#","transactionHash":"0x{b:064x}""#), "") } else { log(&at, b) };
                format!("[{}]", blocks.iter().filter(|b| (from..=to).contains(*b)).map(|b| shown(*b)).collect::<Vec<_>>().join(","))
            }
            "eth_getTransactionReceipt" => {
                let b = n(Some(&first));
                if blocks.contains(&b) && self.early.fetch_update(std::sync::atomic::Ordering::SeqCst, std::sync::atomic::Ordering::SeqCst, |n| n.checked_sub(1)).is_ok() {
                    let early = format!("0x{:064x}", 0xeeee_0000 + b);
                    let of = format!(r#""blockHash":"0x{b:064x}""#);
                    format!(r#"{{"blockHash":"0x{b:064x}","blockNumber":"0x{b:x}","logs":[{}],"status":"0x1","transactionHash":"0x{b:064x}"}}"#, log(&REGISTRY, b)).replace(&of, &format!(r#""blockHash":"{early}""#))
                } else if blocks.contains(&b) && !self.prunes {
                    format!(r#"{{"blockHash":"0x{b:064x}","blockNumber":"0x{b:x}","logs":[{}],"status":"0x1","transactionHash":"0x{b:064x}"}}"#, log(&REGISTRY, b))
                } else {
                    "null".to_string()
                }
            }
            "eth_getBlockByNumber" => {
                let b = n(Some(&first));
                if b > self.head.load(std::sync::atomic::Ordering::SeqCst) {
                    "null".to_string()
                } else {
                    let txs = if blocks.contains(&b) { format!("\"0x{b:064x}\"") } else { String::new() };
                    format!(r#"{{"hash":"0x{b:064x}","number":"0x{b:x}","transactions":[{txs}]}}"#)
                }
            }
            _ => "null".to_string(),
        };
        Ok(crate::wire::parse(text.as_bytes()).expect("json"))
    }
    fn name(&self) -> String {
        self.place.clone()
    }
    fn place(&self) -> String {
        self.place.clone()
    }
}

#[derive(Default)]
struct Held(Mutex<std::collections::BTreeMap<String, Vec<u8>>>);

impl crate::settled::Keep for Held {
    fn load(&self, part: &str) -> Option<Vec<u8>> {
        self.0.lock().unwrap().get(part).cloned()
    }
    fn save(&self, part: &str, plain: &[u8]) -> Result<(), crate::settled::Unkept> {
        self.0.lock().unwrap().insert(part.to_string(), plain.to_vec());
        Ok(())
    }
}

fn indexed_by(index: &Node) {
    let one = index.clone();
    crate::action::read_logs_at(crate::action::LogIndexes { nodes: vec![(CHAIN, INDEX_URL.to_string())], seeded: Vec::new(), open: Arc::new(move |_| Some(Box::new(one.clone()) as Box<dyn Endpoint + Send>)) });
}

fn filter(at: [u8; 20]) -> LogFilter {
    LogFilter { addresses: vec![at], topics: Vec::new() }
}

fn agreed(nodes: &[&Node]) -> AgreedLogs {
    let eps: Vec<Box<dyn Endpoint + Send>> = nodes.iter().map(|n| Box::new((*n).clone()) as Box<dyn Endpoint + Send>).collect();
    logs_agreed(eps, CHAIN, &filter(REGISTRY), 0, 1_000)
}

fn alone(node: &Node, to: u64) -> Vec<W> {
    let mut n = node.clone();
    logs_over_window(&mut n, CHAIN, &filter(REGISTRY), 0, to).expect("read")
}

fn raise(nodes: &[&Node], to: u64) {
    for n in nodes {
        n.head.store(to, std::sync::atomic::Ordering::SeqCst);
    }
}

fn tx(b: u64) -> String {
    format!("0x{b:064x}")
}

#[test]
fn logs_the_log_index_gives_count_on_a_node_only_once_its_receipt_holds_them() {
    crate::patience::set_waits(Some(std::time::Duration::ZERO));
    let _action = crate::action::open(None);
    let index = Node::new(INDEX_URL, &[7, 300]);
    indexed_by(&index);
    let a = Node::new("vouch-a", &[7, 300]);
    let b = Node::new("vouch-b", &[7, 300]);
    let got = agreed(&[&a, &b]);
    assert!(got.agreed && got.logs.len() == 2, "both nodes hold the index's logs in their receipts: {got:?}");
    assert_eq!((a.receipts(), b.receipts()), (vec![tx(7), tx(300)], vec![tx(7), tx(300)]), "each node is asked the receipts");
    assert_eq!((a.asked("eth_getLogs"), b.asked("eth_getLogs")), (0, 0), "no node is asked the range of logs");
    assert_eq!(index.asked("eth_getTransactionReceipt"), 0, "the log index is asked logs alone");
}

#[test]
fn a_node_checks_the_logs_it_keeps_once_and_another_node_checks_them_all() {
    crate::patience::set_waits(Some(std::time::Duration::ZERO));
    let keep: Arc<Held> = Arc::new(Held::default());
    let index = Node::new(INDEX_URL, &[7, 300]);
    let a = Node::new("kept-vouch-a", &[7, 300, 1_500]);
    let b = Node::new("kept-vouch-b", &[7, 300, 1_500]);
    {
        let _action = crate::action::open(Some(keep.clone()));
        indexed_by(&index);
        assert_eq!(alone(&a, 1_000).len(), 2);
    }
    assert_eq!(a.receipts(), vec![tx(7), tx(300)], "the first read checks every log on the node");
    a.forget();
    index.blocks.lock().unwrap().push(1_500);
    raise(&[&index, &a, &b], 2_000);
    {
        let _action = crate::action::open(Some(keep.clone()));
        indexed_by(&index);
        assert_eq!(alone(&a, 2_000).len(), 3);
    }
    assert_eq!(a.receipts(), vec![tx(1_500)], "the same node, the same record: only the new one is checked");
    a.forget();
    {
        let _action = crate::action::open(Some(keep.clone()));
        indexed_by(&index);
        assert_eq!(alone(&a, 2_000).len(), 3);
    }
    assert!(a.receipts().is_empty(), "read again with nothing new: no receipt asked");
    {
        let _action = crate::action::open(Some(keep.clone()));
        indexed_by(&index);
        assert_eq!(alone(&b, 2_000).len(), 3);
    }
    assert_eq!(b.receipts(), vec![tx(7), tx(300), tx(1_500)], "a node that checked none of them checks them all");
}

#[test]
fn a_log_no_node_holds_makes_each_node_read_its_own_and_the_index_is_named() {
    crate::patience::set_waits(Some(std::time::Duration::ZERO));
    let _action = crate::action::open(None);
    let index = Node::new(INDEX_URL, &[7, 300]);
    indexed_by(&index);
    let a = Node::new("unvouched-a", &[7]);
    let b = Node::new("unvouched-b", &[7]);
    let got = agreed(&[&a, &b]);
    assert!(got.agreed && got.refused.is_empty(), "each node read its own, alike: {got:?}");
    assert_eq!(got.logs.len(), 1, "the log no node holds is not in the answer: {got:?}");
    assert!(a.asked("eth_getLogs") > 0 && b.asked("eth_getLogs") > 0, "each node read the range itself");
    let said: Vec<String> = crate::action::index_misses(CHAIN).iter().map(IndexMiss::evidence).collect();
    assert!(said.iter().any(|s| s.contains("NO_RECEIPT") && s.contains(&tx(300))), "the miss names the node, the transaction and what lacked: {said:?}");
}

#[test]
fn a_node_that_no_longer_keeps_a_receipt_leaves_the_read_and_the_index_is_not_doubted() {
    crate::patience::set_waits(Some(std::time::Duration::ZERO));
    for first in [true, false] {
        let _action = crate::action::open(None);
        let index = Node::new(INDEX_URL, &[7, 300]);
        indexed_by(&index);
        let keeps = Node::new("keeps-a", &[7, 300]);
        let mut prunes = Node::new("prunes-b", &[7, 300]);
        prunes.prunes = true;
        let got = if first { agreed(&[&prunes, &keeps]) } else { agreed(&[&keeps, &prunes]) };
        assert_eq!(got.logs.len(), 2, "victim: a reader whose anchors are not read for one node that keeps no old receipts: {got:?}");
        assert!(got.refused.iter().any(|(p, r)| p == &prunes.place && matches!(r, Refusal::Unanswered { asked: Asked::NoReceipt(_), .. })), "that node is named, and what it lacked: {got:?}");
        assert!(got.refused.iter().all(|(p, _)| p != &keeps.place) && !got.agreed, "one node alone gives it: {got:?}");
        assert_eq!((keeps.asked("eth_getLogs"), prunes.asked("eth_getLogs")), (0, 0), "an empty answer is no evidence against the index: no node reads the range itself");
        assert!(crate::action::index_misses(CHAIN).is_empty(), "the index is not said to lack anything");
        assert_eq!(alone(&keeps, 1_000).len(), 2);
        assert_eq!(keeps.asked("eth_getLogs"), 0, "read again in the same task, still through the index");
    }
}

#[test]
fn an_index_doubted_on_one_node_still_serves_another() {
    crate::patience::set_waits(Some(std::time::Duration::ZERO));
    let _action = crate::action::open(None);
    let index = Node::new(INDEX_URL, &[7, 300]);
    indexed_by(&index);
    let lacks = Node::new("doubts-a", &[7]);
    let holds = Node::new("trusts-b", &[7, 300]);
    assert_eq!(alone(&lacks, 1_000).len(), 1, "its own block does not list the transaction: it reads its own");
    assert!(lacks.asked("eth_getLogs") > 0);
    assert_eq!(alone(&holds, 1_000).len(), 2);
    assert_eq!(holds.asked("eth_getLogs"), 0, "the other node's receipts hold the index's logs");
}

#[test]
fn a_node_a_block_behind_the_index_reads_its_own_and_is_not_said_to_refuse() {
    crate::patience::set_waits(Some(std::time::Duration::ZERO));
    let _action = crate::action::open(None);
    let index = Node::new(INDEX_URL, &[7, 300]);
    indexed_by(&index);
    let a = Node::new("ahead-a", &[7, 300]);
    let behind = Node::new("behind-b", &[7]);
    behind.head.store(299, std::sync::atomic::Ordering::SeqCst);
    let got = agreed(&[&a, &behind]);
    assert!(got.refused.iter().all(|(p, _)| p != &behind.place), "the node behind is not said to refuse: {:?}", got.refused);
    let spans = behind.spans.lock().unwrap().clone();
    assert!(!spans.is_empty() && spans.iter().all(|(from, _)| *from == 300), "it is asked from the block it could not check, never the range over again: {spans:?}");
    assert!(crate::action::index_misses(CHAIN).is_empty(), "and the index is not said to lack anything");
}

fn remembered(n: &Node) -> Box<dyn Endpoint + Send> {
    crate::endpoints::remembering(&n.place, Box::new(n.clone()))
}

fn receipt_of(n: &Node, b: u64) -> W {
    remembered(n).call("eth_getTransactionReceipt", &Value::Arr(vec![Value::Str(tx(b))])).expect("a receipt")
}

#[test]
fn a_receipt_taken_before_its_block_was_sealed_is_asked_anew_before_the_index_is_doubted() {
    crate::patience::set_waits(Some(std::time::Duration::ZERO));
    let _action = crate::action::open(None);
    let index = Node::new(INDEX_URL, &[7, 300]);
    indexed_by(&index);
    let (a, b) = (Node::new("early-a", &[7, 300]), Node::new("early-b", &[7, 300]));
    for n in [&a, &b] {
        n.early.store(1, std::sync::atomic::Ordering::SeqCst);
        assert_ne!(receipt_of(n, 300).member("blockHash").and_then(W::as_str), Some(tx(300).as_str()), "a hash of a block not sealed yet");
    }
    b.early.store(2, std::sync::atomic::Ordering::SeqCst);
    let read = |n: &Node| logs_over_window(&mut *remembered(n), CHAIN, &filter(REGISTRY), 0, 1_000).expect("read").len();
    assert_eq!(read(&a), 2, "victim: one who sends and reads the ledger in one action");
    assert_eq!(a.asked("eth_getLogs"), 0, "the index gave it all");
    assert_eq!(receipt_of(&a, 300).member("blockHash").and_then(W::as_str), Some(tx(300).as_str()), "the action keeps the receipt of the sealed block");
    let refused = logs_over_window(&mut *remembered(&b), CHAIN, &filter(REGISTRY), 0, 1_000);
    assert!(matches!(refused, Err(Refusal::Unanswered { asked: Asked::NoReceipt(_), .. })), "a receipt that does not fit the node's own block is that node's: {refused:?}");
    assert_eq!(read(&b), 2, "and once it has turned, that node reads through the index too");
    assert!(crate::action::index_misses(CHAIN).is_empty(), "the index was never doubted");
}

#[test]
fn a_receipt_whose_block_the_node_has_not_sealed_leaves_only_the_tail_to_the_node() {
    crate::patience::set_waits(Some(std::time::Duration::ZERO));
    let _action = crate::action::open(None);
    let index = Node::new(INDEX_URL, &[7, 300]);
    indexed_by(&index);
    let a = Node::new("unsealed-a", &[7, 300]);
    a.early.store(9, std::sync::atomic::Ordering::SeqCst);
    a.head.store(299, std::sync::atomic::Ordering::SeqCst);
    index.blocks.lock().unwrap().retain(|b| *b != 7);
    a.blocks.lock().unwrap().retain(|b| *b != 7);
    let _ = logs_over_window(&mut *remembered(&a), CHAIN, &filter(REGISTRY), 0, 1_000).expect("read");
    let spans = a.spans.lock().unwrap().clone();
    assert!(!spans.is_empty() && spans.iter().all(|(from, _)| *from == 300), "{spans:?}");
    assert!(crate::action::index_misses(CHAIN).is_empty());
}

#[test]
fn a_log_the_receipt_of_a_sealed_block_does_not_hold_still_doubts_the_index() {
    crate::patience::set_waits(Some(std::time::Duration::ZERO));
    let _action = crate::action::open(None);
    let mut index = Node::new(INDEX_URL, &[7, 300]);
    index.tampers = true;
    indexed_by(&index);
    let a = Node::new("sealed-a", &[7, 300]);
    let logs = logs_over_window(&mut *remembered(&a), CHAIN, &filter(REGISTRY), 0, 1_000).expect("read");
    assert!(logs.len() == 2 && logs.iter().all(|l| l.member("data").and_then(W::as_str) == Some("0x")), "the node's own logs, not the index's: {logs:?}");
    assert!(a.spans.lock().unwrap().iter().any(|(from, _)| *from == 0), "on proof, the whole range is read again");
    let said: Vec<String> = crate::action::index_misses(CHAIN).iter().map(IndexMiss::evidence).collect();
    assert!(said.iter().any(|s| s.contains("LOG_NOT_IN_RECEIPT")), "{said:?}");
}

#[test]
fn a_filter_the_index_failed_alone_is_asked_ahead_of_the_nodes() {
    crate::patience::set_waits(Some(std::time::Duration::ZERO));
    let _action = crate::action::open(None);
    let mut index = Node::new(INDEX_URL, &[7]);
    index.refuses_for = Some(OTHER);
    indexed_by(&index);
    let a = Node::new("ahead-filter-a", &[7]);
    let mut n = a.clone();
    let _ = logs_over_window(&mut n, CHAIN, &filter(OTHER), 0, 1_000);
    assert!(!crate::action::index_misses(CHAIN).is_empty(), "the index failed the other filter");
    let asks = log_asks(&a, CHAIN, &filter(REGISTRY), 0, 1_000, None);
    assert!(asks.iter().all(|(m, _)| *m != "eth_getLogs"), "a filter the index still serves is not asked ahead of the node: {asks:?}");
    let asks = log_asks(&a, CHAIN, &filter(OTHER), 0, 1_000, None);
    assert!(asks.iter().any(|(m, _)| *m == "eth_getLogs"), "the filter it failed is asked ahead of the node");
}

fn topic_only() -> LogFilter {
    LogFilter { addresses: Vec::new(), topics: vec![Topic::One([0xaa; 32])] }
}

#[test]
fn a_question_with_no_address_falls_back_to_no_node_and_names_the_log_index() {
    crate::patience::set_waits(Some(std::time::Duration::ZERO));
    for form in ["refuses", "unvouched", "behind"] {
        let refusing = form;
        let _action = crate::action::open(None);
        let mut index = Node::new(INDEX_URL, &[7, 300]);
        match form {
            "refuses" => index.refuses_for = Some(REGISTRY),
            "behind" => index.head = Arc::new(std::sync::atomic::AtomicU64::new(0)),
            _ => {}
        }
        indexed_by(&index);
        let a = Node::new("no-address-a", &[7]);
        let b = Node::new("no-address-b", &[7]);
        let eps: Vec<Box<dyn Endpoint + Send>> = [&a, &b].iter().map(|n| Box::new((*n).clone()) as Box<dyn Endpoint + Send>).collect();
        let got = logs_agreed(eps, CHAIN, &topic_only(), 10, 1_000);
        assert_eq!((a.asked("eth_getLogs"), b.asked("eth_getLogs")), (0, 0), "refusing {refusing}: a question with no address is never put to a node; victim: a host reading by event alone, refused by every node and read single-source");
        assert!(!got.agreed && got.refused.iter().all(|(_, r)| matches!(r, Refusal::Unanswered { asked: Asked::NoAddress, .. })), "refusing {refusing}: read as not read: {got:?}");
        assert!(!crate::action::index_misses(CHAIN).is_empty(), "refusing {refusing}: the log index is named");
    }
    let _action = crate::action::open(None);
    let mut index = Node::new(INDEX_URL, &[7]);
    index.refuses_for = Some(REGISTRY);
    indexed_by(&index);
    let a = Node::new("with-address-a", &[7]);
    let b = Node::new("with-address-b", &[7]);
    let got = agreed(&[&a, &b]);
    assert!(got.agreed && got.logs.len() == 1 && a.asked("eth_getLogs") > 0, "a question with an address falls back to the nodes as before: {got:?}");
}

#[test]
fn an_index_log_with_no_transaction_hash_is_named_as_such_and_no_hash_of_zeros() {
    crate::patience::set_waits(Some(std::time::Duration::ZERO));
    let _action = crate::action::open(None);
    let mut index = Node::new(INDEX_URL, &[7]);
    index.tx_less = true;
    indexed_by(&index);
    let a = Node::new("tx-less-a", &[7]);
    let b = Node::new("tx-less-b", &[7]);
    let got = agreed(&[&a, &b]);
    assert!(got.agreed, "each node read its own: {got:?}");
    let said: Vec<String> = crate::action::index_misses(CHAIN).iter().map(IndexMiss::evidence).collect();
    assert!(said.iter().any(|s| s.contains("NO_TX_HASH")), "its own word: {said:?}");
    assert!(said.iter().all(|s| !s.contains(&format!("0x{}", "0".repeat(64))) && !s.contains("LOG_NOT_IN_RECEIPT")), "victim: a reader told of a transaction of all zeros: {said:?}");
}

#[test]
fn a_read_says_whether_the_log_index_gave_it_and_an_index_behind_the_window_is_named() {
    crate::patience::set_waits(Some(std::time::Duration::ZERO));
    {
        let _action = crate::action::open(None);
        let index = Node::new(INDEX_URL, &[7, 600]);
        indexed_by(&index);
        let a = Node::new("source-a", &[7, 600]);
        let b = Node::new("source-b", &[7, 600]);
        let got = agreed(&[&a, &b]);
        assert!(got.agreed && got.by_index, "read through the log index, and said so: {got:?}");
    }
    let _action = crate::action::open(None);
    let index = Node::new(INDEX_URL, &[600]);
    index.head.store(100, std::sync::atomic::Ordering::SeqCst);
    indexed_by(&index);
    let a = Node::new("behind-index-a", &[600]);
    let b = Node::new("behind-index-b", &[600]);
    let eps: Vec<Box<dyn Endpoint + Send>> = [&a, &b].iter().map(|n| Box::new((*n).clone()) as Box<dyn Endpoint + Send>).collect();
    let got = logs_agreed(eps, CHAIN, &filter(REGISTRY), 500, 1_000);
    assert!(got.agreed && got.logs.len() == 1 && !got.by_index, "read by the nodes, and said so: {got:?}");
    let said: Vec<String> = crate::action::index_misses(CHAIN).iter().map(IndexMiss::evidence).collect();
    assert!(said.iter().any(|s| s.contains(LOG_INDEX) && s.contains("BEHIND 100")), "an index behind the window is named, apart from one that failed; victim: one whose reads all go to the public nodes without a word: {said:?}");
}

#[test]
fn a_question_with_no_address_on_a_chain_with_no_log_index_is_asked_of_the_nodes_as_before() {
    crate::patience::set_waits(Some(std::time::Duration::ZERO));
    let _action = crate::action::open(None);
    let a = Node::new("plain-a", &[7]);
    let b = Node::new("plain-b", &[7]);
    let eps: Vec<Box<dyn Endpoint + Send>> = [&a, &b].iter().map(|n| Box::new((*n).clone()) as Box<dyn Endpoint + Send>).collect();
    let got = logs_agreed(eps, CHAIN, &topic_only(), 0, 1_000);
    assert!(got.agreed && got.logs.len() == 1, "no log index on this chain: read by the nodes as before; victim: a host reading by event on its own chain, refused outright: {got:?}");
    assert!(a.asked("eth_getLogs") > 0 && b.asked("eth_getLogs") > 0);
    let asks = log_asks(&a, CHAIN, &topic_only(), 0, 1_000, None);
    assert!(asks.iter().any(|(m, _)| *m == "eth_getLogs"), "asked ahead of the nodes as before: {asks:?}");
}

#[test]
fn a_question_with_no_address_waits_for_the_log_index_to_reach_the_window_and_never_asks_a_node_for_logs() {
    crate::patience::set_waits(Some(std::time::Duration::ZERO));
    {
        let _action = crate::action::open(None);
        let mut index = Node::new(INDEX_URL, &[7, 1_000]);
        index.head.store(999, std::sync::atomic::Ordering::SeqCst);
        index.rises = 1;
        indexed_by(&index);
        let a = Node::new("tail-a", &[7, 1_000]);
        let b = Node::new("tail-b", &[7, 1_000]);
        let eps: Vec<Box<dyn Endpoint + Send>> = [&a, &b].iter().map(|n| Box::new((*n).clone()) as Box<dyn Endpoint + Send>).collect();
        let got = logs_agreed(eps, CHAIN, &topic_only(), 0, 1_000);
        assert!(got.agreed && got.logs.len() == 2, "the index caught up a block later: read whole, the tail from the index; victim: a host reading by event whose tail went to a node refusing it: {got:?}");
        assert_eq!((a.asked("eth_getLogs"), b.asked("eth_getLogs")), (0, 0), "no node asked for logs; only receipts");
        assert!(a.asked("eth_getTransactionReceipt") > 0, "the tail's logs checked against the nodes' receipts");
    }
    {
        let _action = crate::action::open(None);
        let index = Node::new(INDEX_URL, &[7, 1_000]);
        index.head.store(999, std::sync::atomic::Ordering::SeqCst);
        indexed_by(&index);
        let a = Node::new("stuck-a", &[7, 1_000]);
        let b = Node::new("stuck-b", &[7, 1_000]);
        let eps: Vec<Box<dyn Endpoint + Send>> = [&a, &b].iter().map(|n| Box::new((*n).clone()) as Box<dyn Endpoint + Send>).collect();
        let got = logs_agreed(eps, CHAIN, &topic_only(), 0, 1_000);
        assert!(!got.agreed && got.refused.iter().all(|(_, r)| matches!(r, Refusal::Unanswered { asked: Asked::NoAddress, .. })), "never caught up: not read; victim: one read single-source by the one node that answers: {got:?}");
        assert_eq!((a.asked("eth_getLogs"), b.asked("eth_getLogs")), (0, 0), "and no node asked for logs");
        let said: Vec<String> = crate::action::index_misses(CHAIN).iter().map(IndexMiss::evidence).collect();
        assert!(said.iter().any(|s| s.contains(LOG_INDEX) && s.contains("eth_blockNumber") && s.contains("BEHIND 999")), "the index named behind: {said:?}");
        assert!(index.asked("eth_blockNumber") > 2, "the index asked again through the wait");
    }
    let _action = crate::action::open(None);
    let index = Node::new(INDEX_URL, &[7, 1_000]);
    index.head.store(999, std::sync::atomic::Ordering::SeqCst);
    indexed_by(&index);
    let a = Node::new("addressed-a", &[7, 1_000]);
    let b = Node::new("addressed-b", &[7, 1_000]);
    let eps: Vec<Box<dyn Endpoint + Send>> = [&a, &b].iter().map(|n| Box::new((*n).clone()) as Box<dyn Endpoint + Send>).collect();
    let got = logs_agreed(eps, CHAIN, &filter(REGISTRY), 0, 1_000);
    assert!(got.agreed && got.logs.len() == 2 && a.asked("eth_getLogs") > 0, "with an address the tail is the nodes' as before: {got:?}");
    assert_eq!(index.asked("eth_blockNumber"), 1, "and no wait on the index");
}

fn indexed_remembering(index: &Node) {
    let one = index.clone();
    crate::action::read_logs_at(crate::action::LogIndexes { nodes: vec![(CHAIN, INDEX_URL.to_string())], seeded: Vec::new(), open: Arc::new(move |_| Some(crate::endpoints::remembering(INDEX_URL, Box::new(one.clone())))) });
}

#[test]
fn a_wait_for_the_log_index_asks_its_head_again_even_where_the_host_keeps_the_index_answers_in_the_action() {
    crate::patience::set_waits(Some(std::time::Duration::ZERO));
    for kept in [true, false] {
        let _action = crate::action::open(None);
        let mut index = Node::new(INDEX_URL, &[7, 1_000]);
        index.head.store(999, std::sync::atomic::Ordering::SeqCst);
        index.rises = 1;
        if kept { indexed_remembering(&index) } else { indexed_by(&index) }
        let a = Node::new("kept-a", &[7, 1_000]);
        let b = Node::new("kept-b", &[7, 1_000]);
        let eps: Vec<Box<dyn Endpoint + Send>> = [&a, &b].iter().map(|n| Box::new((*n).clone()) as Box<dyn Endpoint + Send>).collect();
        let got = logs_agreed(eps, CHAIN, &topic_only(), 0, 1_000);
        assert!(got.agreed && got.logs.len() == 2, "kept {kept}: the index reached the window's end on the second ask: read whole; victim: a host that keeps the index's answers in the action, told the index is behind while it had caught up: {got:?}");
        assert!(index.asked("eth_blockNumber") >= 2, "kept {kept}: the index's head asked again after the wait, not taken from the action's answers: asked {}", index.asked("eth_blockNumber"));
        assert_eq!((a.asked("eth_getLogs"), b.asked("eth_getLogs")), (0, 0), "kept {kept}: no node asked for logs");
    }
}

#[test]
fn an_index_that_never_reaches_the_window_is_named_behind_at_the_head_it_gave_last() {
    crate::patience::set_waits(Some(std::time::Duration::ZERO));
    for kept in [true, false] {
        let _action = crate::action::open(None);
        let mut index = Node::new(INDEX_URL, &[7]);
        index.head.store(900, std::sync::atomic::Ordering::SeqCst);
        index.rises = 1;
        if kept { indexed_remembering(&index) } else { indexed_by(&index) }
        let a = Node::new("never-a", &[7]);
        let b = Node::new("never-b", &[7]);
        let eps: Vec<Box<dyn Endpoint + Send>> = [&a, &b].iter().map(|n| Box::new((*n).clone()) as Box<dyn Endpoint + Send>).collect();
        let got = logs_agreed(eps, CHAIN, &topic_only(), 0, 1_000);
        assert!(!got.agreed && got.refused.iter().all(|(_, r)| matches!(r, Refusal::Unanswered { asked: Asked::NoAddress, .. })), "kept {kept}: the index never reached the window: not read: {got:?}");
        let last = index.head.load(std::sync::atomic::Ordering::SeqCst) - 1;
        assert!(last > 900 && index.asked("eth_blockNumber") > 2, "kept {kept}: the head asked through the wait: last {last}, asked {}", index.asked("eth_blockNumber"));
        let said: Vec<String> = crate::action::index_misses(CHAIN).iter().map(IndexMiss::evidence).collect();
        assert!(said.iter().any(|s| s.contains(LOG_INDEX) && s.contains(&format!("BEHIND {last}"))), "kept {kept}: named behind at the head it gave last; victim: one told the index stood where it stood a minute before: {said:?}");
    }
}

fn indexed_at(index: &Node, url: &str, kept: bool) {
    let one = index.clone();
    let at = url.to_string();
    crate::action::read_logs_at(crate::action::LogIndexes {
        nodes: vec![(CHAIN, url.to_string())],
        seeded: Vec::new(),
        open: Arc::new(move |_| Some(if kept { crate::endpoints::remembering(&at, Box::new(one.clone())) } else { Box::new(one.clone()) as Box<dyn Endpoint + Send> })),
    });
}

fn narrow_index(url: &str, widest: u64, blocks: &[u64]) -> Node {
    crate::patience::forget_answered(url);
    let mut index = Node::new(url, blocks);
    index.widest = Some(widest);
    index
}

fn halves(from: u64, to: u64, width: u64, widest: u64) -> Vec<(u64, u64)> {
    let (mut at, mut width, mut out) = (from, width, Vec::new());
    while at <= to {
        let end = at + width.min(to - at + 1) - 1;
        out.push((at, end));
        if end - at + 1 > widest {
            width = (end - at + 1).div_ceil(2);
        } else {
            at = end + 1;
        }
    }
    out
}

const SAID_WIDTHS: [(&str, u64, u64); 4] = [
    ("maximum 1 block per query", 1, 15),
    ("Under the Free tier plan, you can make eth_getLogs requests with up to a 10 block range.", 10, 29),
    ("ranges over 300 blocks are not supported on freetier", 300, 999),
    ("Under the Free tier plan, you can make eth_getLogs requests with up to a 10 block range.", 10, 29),
];

#[test]
fn a_node_refusing_a_range_with_a_number_of_blocks_in_its_words_is_asked_in_halves() {
    crate::patience::set_waits(Some(std::time::Duration::ZERO));
    for (i, (words, widest, to)) in SAID_WIDTHS.iter().enumerate() {
        let place = format!("said-node-{i}");
        crate::patience::forget_answered(&place);
        let _action = crate::action::open(None);
        let mut node = Node::new(&place, &[0, *to]);
        node.widest = Some(*widest);
        node.says = Some(words);
        let got = alone(&node, *to);
        assert_eq!(got.len(), 2, "{words}: read whole");
        let asked: Vec<(u64, u64)> = node.spans.lock().unwrap().iter().copied().filter(|s| *s != (0, *to)).collect();
        assert_eq!(asked, halves(0, *to, (to + 1).div_ceil(2), *widest), "{words}: each refused piece asked again in half, the number in the words not read; victim: the sealed halving law, and a host that asks by a number the node never meant");
    }
}

#[test]
fn an_index_refusing_a_wide_range_is_asked_that_whole_range_once_and_named_with_its_words() {
    crate::patience::set_waits(Some(std::time::Duration::ZERO));
    let wide: [(&str, u64, u64); 5] = [SAID_WIDTHS[0], SAID_WIDTHS[1], SAID_WIDTHS[2], ("at most 100 blocks per request", 100, 299), ("at most 10 blocks per request", 10, 999)];
    for (i, (words, widest, to)) in wide.iter().enumerate() {
        for kept in [true, false] {
            let url = format!("https://logs.whole-{i}-{kept}.test/index");
            {
                let _action = crate::action::open(None);
                let mut index = narrow_index(&url, *widest, &[0, *to]);
                index.says = Some(words);
                indexed_at(&index, &url, kept);
                let a = Node::new(&format!("whole-a-{i}-{kept}"), &[0, *to]);
                let b = Node::new(&format!("whole-b-{i}-{kept}"), &[0, *to]);
                let eps: Vec<Box<dyn Endpoint + Send>> = [&a, &b].iter().map(|n| Box::new((*n).clone()) as Box<dyn Endpoint + Send>).collect();
                let got = logs_agreed(eps, CHAIN, &topic_only(), 0, *to);
                assert!(!got.agreed && got.refused.iter().all(|(_, r)| matches!(r, Refusal::Unanswered { asked: Asked::NoAddress, .. })), "{words} kept {kept}: no address: not read; victim: a reader told a partial read was whole: {got:?}");
                assert_eq!(*index.spans.lock().unwrap(), [(0, *to)], "{words} kept {kept}: the log index asked the whole range once and nothing narrower; victim: a reader whose log index is asked in pieces it never serves");
                assert_eq!((a.asked("eth_getLogs"), b.asked("eth_getLogs")), (0, 0), "{words} kept {kept}: no node asked for logs");
                assert!(crate::action::index_misses(CHAIN).iter().any(|m| m.evidence().contains(crate::scan::LOG_INDEX) && m.evidence().contains("eth_getLogs") && m.evidence().contains(*words)), "{words} kept {kept}: the log index named with its own words");
            }
            let _action = crate::action::open(None);
            let mut index = narrow_index(&url, *widest, &[0, *to]);
            index.says = Some(words);
            indexed_at(&index, &url, kept);
            let a = Node::new(&format!("whole-addressed-a-{i}-{kept}"), &[0, *to]);
            let b = Node::new(&format!("whole-addressed-b-{i}-{kept}"), &[0, *to]);
            let eps: Vec<Box<dyn Endpoint + Send>> = [&a, &b].iter().map(|n| Box::new((*n).clone()) as Box<dyn Endpoint + Send>).collect();
            let got = logs_agreed(eps, CHAIN, &filter(REGISTRY), 0, *to);
            assert!(got.agreed && got.logs.len() == 2 && !got.by_index, "{words} kept {kept}: with an address the nodes read it as before: {got:?}");
            assert_eq!(*index.spans.lock().unwrap(), [(0, *to)], "{words} kept {kept}: the log index asked the whole range once");
            assert!(a.asked("eth_getLogs") > 0 && b.asked("eth_getLogs") > 0, "{words} kept {kept}: the nodes read the logs themselves");
            assert!(crate::action::index_misses(CHAIN).iter().any(|m| m.evidence().contains(*words)), "{words} kept {kept}: the log index named with its own words");
        }
    }
}

#[test]
fn an_index_refusing_for_another_reason_is_named_and_read_as_before() {
    crate::patience::set_waits(Some(std::time::Duration::ZERO));
    for kept in [true, false] {
        let url = format!("https://logs.other-refusal-{kept}.test/index");
        {
            let _action = crate::action::open(None);
            let mut index = Node::new(&url, &[7]);
            index.refuses_for = Some(REGISTRY);
            indexed_at(&index, &url, kept);
            let a = Node::new(&format!("other-a-{kept}"), &[7]);
            let b = Node::new(&format!("other-b-{kept}"), &[7]);
            let eps: Vec<Box<dyn Endpoint + Send>> = [&a, &b].iter().map(|n| Box::new((*n).clone()) as Box<dyn Endpoint + Send>).collect();
            let got = logs_agreed(eps, CHAIN, &topic_only(), 0, 1_000);
            assert!(!got.agreed && got.refused.iter().all(|(_, r)| matches!(r, Refusal::Unanswered { asked: Asked::NoAddress, .. })), "kept {kept}: no address: not read: {got:?}");
            assert_eq!(index.asked("eth_getLogs"), 1, "kept {kept}: asked once, not cut");
            assert_eq!((a.asked("eth_getLogs"), b.asked("eth_getLogs")), (0, 0));
            assert!(crate::action::index_misses(CHAIN).iter().any(|m| m.evidence().contains("query limit exceeded")), "kept {kept}: the index named with its words");
        }
        let _action = crate::action::open(None);
        let mut index = Node::new(&url, &[7]);
        index.refuses_for = Some(REGISTRY);
        indexed_at(&index, &url, kept);
        let a = Node::new(&format!("other-addressed-a-{kept}"), &[7]);
        let b = Node::new(&format!("other-addressed-b-{kept}"), &[7]);
        let got = agreed(&[&a, &b]);
        assert!(got.agreed && got.logs.len() == 1 && a.asked("eth_getLogs") > 0 && index.asked("eth_getLogs") == 1, "kept {kept}: with an address the nodes read it as before: {got:?}");
    }
}

#[test]
fn a_question_with_no_address_waits_for_an_index_whose_head_is_below_the_window() {
    crate::patience::set_waits(Some(std::time::Duration::ZERO));
    for kept in [true, false] {
        {
            let _action = crate::action::open(None);
            let mut index = Node::new(INDEX_URL, &[7, 600]);
            index.head.store(400, std::sync::atomic::Ordering::SeqCst);
            index.rises = 600;
            if kept { indexed_remembering(&index) } else { indexed_by(&index) }
            let a = Node::new("below-a", &[7, 600]);
            let b = Node::new("below-b", &[7, 600]);
            let eps: Vec<Box<dyn Endpoint + Send>> = [&a, &b].iter().map(|n| Box::new((*n).clone()) as Box<dyn Endpoint + Send>).collect();
            let got = logs_agreed(eps, CHAIN, &topic_only(), 500, 1_000);
            assert!(got.agreed && got.logs.len() == 1, "kept {kept}: the index's head below the window, then at its end: read; victim: a read right after the last, refused at once: {got:?}");
            assert_eq!((a.asked("eth_getLogs"), b.asked("eth_getLogs")), (0, 0), "kept {kept}: no node asked for logs");
        }
        {
            let _action = crate::action::open(None);
            let mut index = Node::new(INDEX_URL, &[600]);
            index.head.store(400, std::sync::atomic::Ordering::SeqCst);
            index.rises = 1;
            if kept { indexed_remembering(&index) } else { indexed_by(&index) }
            let a = Node::new("never-below-a", &[600]);
            let b = Node::new("never-below-b", &[600]);
            let eps: Vec<Box<dyn Endpoint + Send>> = [&a, &b].iter().map(|n| Box::new((*n).clone()) as Box<dyn Endpoint + Send>).collect();
            let got = logs_agreed(eps, CHAIN, &topic_only(), 500, 1_000);
            assert!(!got.agreed && got.refused.iter().all(|(_, r)| matches!(r, Refusal::Unanswered { asked: Asked::NoAddress, .. })), "kept {kept}: never reached the window: not read: {got:?}");
            let last = index.head.load(std::sync::atomic::Ordering::SeqCst) - 1;
            let said: Vec<String> = crate::action::index_misses(CHAIN).iter().map(IndexMiss::evidence).collect();
            assert!(last > 400 && said.iter().any(|s| s.contains(LOG_INDEX) && s.contains("eth_blockNumber") && s.contains(&format!("BEHIND {last}"))), "kept {kept}: named behind at the head it gave last: {said:?}");
        }
        let _action = crate::action::open(None);
        let index = Node::new(INDEX_URL, &[600]);
        index.head.store(400, std::sync::atomic::Ordering::SeqCst);
        if kept { indexed_remembering(&index) } else { indexed_by(&index) }
        let a = Node::new("addressed-below-a", &[600]);
        let b = Node::new("addressed-below-b", &[600]);
        let eps: Vec<Box<dyn Endpoint + Send>> = [&a, &b].iter().map(|n| Box::new((*n).clone()) as Box<dyn Endpoint + Send>).collect();
        let got = logs_agreed(eps, CHAIN, &filter(REGISTRY), 500, 1_000);
        assert!(got.agreed && got.logs.len() == 1 && a.asked("eth_getLogs") > 0, "kept {kept}: with an address the nodes read it, as before: {got:?}");
        assert_eq!(index.asked("eth_blockNumber"), 1, "kept {kept}: and no wait on the index");
    }
}

#[test]
fn an_action_asks_the_log_index_its_head_once_for_every_question_it_already_covers() {
    crate::patience::set_waits(Some(std::time::Duration::ZERO));
    let _action = crate::action::open(None);
    let mut index = Node::new(INDEX_URL, &[7, 300]);
    index.head.store(990, std::sync::atomic::Ordering::SeqCst);
    index.rises = 5;
    indexed_by(&index);
    let a = Node::new("many-a", &[7, 300]);
    let read = |f: &LogFilter, from: u64, to: u64| logs_over_window(&mut a.clone(), CHAIN, f, from, to).expect("read").len();
    for n in 1..=4u8 {
        let mut f = filter(REGISTRY);
        f.topics = vec![Topic::One([n; 32])];
        read(&f, 0, 980);
    }
    assert_eq!((index.asked("eth_blockNumber"), index.asked("eth_getLogs")), (1, 4), "victim: one whose action asks many questions, waiting for the same one before each");
    assert_eq!(index.asked("eth_chainId"), 1, "and its chain once");
    assert_eq!(read(&topic_only(), 0, 980), 2);
    assert_eq!(index.asked("eth_blockNumber"), 1, "a read with no address too, where the head heard covers it whole");
    read(&filter(REGISTRY), 0, 1_000);
    assert_eq!(index.asked("eth_blockNumber"), 1, "with an address, what lies past that head is the nodes' to read");
    let mut late = filter(REGISTRY);
    late.topics = vec![Topic::One([9; 32])];
    read(&late, 992, 995);
    assert_eq!(index.asked("eth_blockNumber"), 2, "a range that starts past the head heard asks it anew, and the index is not said to be behind");
    assert!(crate::action::index_misses(CHAIN).is_empty());
    assert_eq!(read(&topic_only(), 0, 1_000), 2, "and one with no address still waits for the index to reach the end");
    assert!(index.asked("eth_blockNumber") > 2);
    assert_eq!(index.asked("eth_chainId"), 1, "the chain is not asked again while it is waited for");
}
