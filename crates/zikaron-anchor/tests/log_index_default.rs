use std::sync::{Arc, Mutex};
use zikaron::json::Value;
use zikaron_anchor::action::{self, LogIndexes};
use zikaron_anchor::rpc::{Endpoint, Trouble};
use zikaron_anchor::scan::{logs_agreed, LogFilter};
use zikaron_anchor::wire::W;

const CHAIN: u64 = 31337;
const REGISTRY: [u8; 20] = [0x11; 20];
const INDEX_URL: &str = "https://logs.default.test/index";

static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn log(b: u64) -> String {
    let at: String = REGISTRY.iter().map(|x| format!("{x:02x}")).collect();
    format!(r#"{{"address":"0x{at}","blockHash":"0x{b:064x}","blockNumber":"0x{b:x}","data":"0x","logIndex":"0x0","topics":[],"transactionHash":"0x{b:064x}","transactionIndex":"0x0"}}"#)
}

#[derive(Clone)]
struct Node {
    place: String,
    blocks: Vec<u64>,
    asked: Arc<Mutex<Vec<String>>>,
}

impl Node {
    fn new(place: &str) -> Node {
        Node { place: place.to_string(), blocks: vec![7, 300], asked: Default::default() }
    }
    fn asked(&self, method: &str) -> usize {
        self.asked.lock().unwrap().iter().filter(|m| *m == method).count()
    }
}

impl Endpoint for Node {
    fn call(&mut self, method: &str, params: &Value) -> Result<W, Trouble> {
        self.asked.lock().unwrap().push(method.to_string());
        let first = params.as_arr().and_then(|p| p.first()).cloned().unwrap_or(Value::Null);
        let n = |v: Option<&Value>| v.and_then(Value::as_str).and_then(|x| u64::from_str_radix(x.trim_start_matches("0x"), 16).ok()).unwrap_or(0);
        let text = match method {
            "eth_chainId" => format!("\"0x{CHAIN:x}\""),
            "eth_blockNumber" => "\"0x3e8\"".to_string(),
            "eth_getLogs" => {
                let (from, to) = (n(first.member("fromBlock")), n(first.member("toBlock")));
                format!("[{}]", self.blocks.iter().filter(|b| (from..=to).contains(*b)).map(|b| log(*b)).collect::<Vec<_>>().join(","))
            }
            "eth_getTransactionReceipt" => {
                let b = n(Some(&first));
                format!(r#"{{"blockHash":"0x{b:064x}","blockNumber":"0x{b:x}","logs":[{}],"status":"0x1","transactionHash":"0x{b:064x}"}}"#, log(b))
            }
            "eth_getBlockByNumber" => {
                let b = n(Some(&first));
                format!(r#"{{"hash":"0x{b:064x}","number":"0x{b:x}"}}"#)
            }
            _ => "null".to_string(),
        };
        Ok(zikaron_anchor::wire::parse(text.as_bytes()).expect("json"))
    }
    fn name(&self) -> String {
        self.place.clone()
    }
    fn place(&self) -> String {
        self.place.clone()
    }
}

fn table(index: &Node) -> LogIndexes {
    let one = index.clone();
    LogIndexes { nodes: vec![(CHAIN, INDEX_URL.to_string())], seeded: Vec::new(), open: Arc::new(move |_| Some(Box::new(one.clone()) as Box<dyn Endpoint + Send>)) }
}

fn read(nodes: &[&Node], addressed: bool) -> zikaron_anchor::scan::AgreedLogs {
    let eps: Vec<Box<dyn Endpoint + Send>> = nodes.iter().map(|n| Box::new((*n).clone()) as Box<dyn Endpoint + Send>).collect();
    let filter = LogFilter { addresses: if addressed { vec![REGISTRY] } else { Vec::new() }, topics: Vec::new() };
    logs_agreed(eps, CHAIN, &filter, 0, 1_000)
}

fn by_default_then(index: &Node, addressed: bool, open: bool) -> (Node, Node) {
    zikaron_anchor::patience::set_waits(Some(std::time::Duration::ZERO));
    action::read_logs_by_default(table(index));
    let (a, b) = (Node::new("default-a"), Node::new("default-b"));
    let got = {
        let _action = open.then(|| action::open(None));
        read(&[&a, &b], addressed)
    };
    assert!(got.logs.len() == 2, "the read is whole: {got:?}");
    (a, b)
}

#[test]
fn a_read_with_an_address_in_an_action_that_named_no_log_index_asks_the_process_default_first() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let index = Node::new(INDEX_URL);
    let (a, b) = by_default_then(&index, true, true);
    assert!(index.asked("eth_getLogs") >= 1, "victim: a reader whose host named no index for this action, sent to scan the public nodes");
    assert_eq!((a.asked("eth_getLogs"), b.asked("eth_getLogs")), (0, 0), "the public nodes are asked receipts alone");
}

#[test]
fn a_read_naming_no_address_in_an_action_that_named_no_log_index_asks_the_process_default_first() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let index = Node::new(INDEX_URL);
    let (a, b) = by_default_then(&index, false, true);
    assert!(index.asked("eth_getLogs") >= 1, "victim: an event reader whose host named no index for this action");
    assert_eq!((a.asked("eth_getLogs"), b.asked("eth_getLogs")), (0, 0), "no public node is asked a range of logs");
}

#[test]
fn a_read_with_no_action_open_asks_the_process_default_first() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let index = Node::new(INDEX_URL);
    let (a, b) = by_default_then(&index, true, false);
    assert!(index.asked("eth_getLogs") >= 1, "victim: a read started on a thread the host opened no action on");
    assert_eq!((a.asked("eth_getLogs"), b.asked("eth_getLogs")), (0, 0), "the public nodes are asked receipts alone");
}

#[test]
fn an_action_that_names_an_empty_table_asks_no_log_index() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    zikaron_anchor::patience::set_waits(Some(std::time::Duration::ZERO));
    let index = Node::new(INDEX_URL);
    action::read_logs_by_default(table(&index));
    let (a, b) = (Node::new("named-a"), Node::new("named-b"));
    let got = {
        let _action = action::open(None);
        action::read_logs_at(LogIndexes { nodes: Vec::new(), seeded: Vec::new(), open: Arc::new(|_| None) });
        read(&[&a, &b], true)
    };
    assert!(got.logs.len() == 2, "the read is whole: {got:?}");
    assert_eq!(index.asked("eth_getLogs") + index.asked("eth_blockNumber") + index.asked("eth_chainId"), 0, "victim: a host that said this action reads without an index, overruled by the default");
    assert!(a.asked("eth_getLogs") >= 1 && b.asked("eth_getLogs") >= 1, "the nodes read the logs themselves");
}
