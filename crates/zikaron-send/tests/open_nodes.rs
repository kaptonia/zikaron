use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use zikaron::json::Value;
use zikaron_anchor::wire::W;
use zikaron_anchor::{action, patience, rpc, scan};
use zikaron_send::node::{self, Endpoint, NodeAddr};
use zikaron_send::one::{self, Call, PlainSigner, Through};
use zikaron_send::Code;

const CHAIN: u64 = 31337;
const SLOW: &str = "http://127.0.0.1:9/slow";
const TAKES: Duration = Duration::from_secs(8);
const KEY: [u8; 32] = [7; 32];

static DIALLED: AtomicUsize = AtomicUsize::new(0);
static LANDED: AtomicBool = AtomicBool::new(false);
static ASKED: Mutex<Vec<(String, String, Option<Duration>)>> = Mutex::new(Vec::new());

fn listening(scheme: &str) -> String {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("{scheme}://{}", l.local_addr().expect("addr"));
    std::thread::spawn(move || {
        for _ in l.incoming() {
            DIALLED.fetch_add(1, Ordering::SeqCst);
        }
    });
    url
}

struct Stand(String);

impl Stand {
    fn answer(&self, method: &str, params: &Value, within: Option<Duration>) -> Result<W, rpc::Trouble> {
        ASKED.lock().unwrap().push((self.0.clone(), method.to_string(), within));
        if self.0 == SLOW && method != "eth_chainId" && within.is_some_and(|w| w < TAKES) {
            return Err(rpc::late(&self.0, within.unwrap_or_default()));
        }
        let landed = LANDED.load(Ordering::SeqCst);
        let said = match method {
            "eth_chainId" => format!("\"0x{CHAIN:x}\""),
            "eth_blockNumber" => "\"0x40\"".to_string(),
            "eth_getBlockByNumber" => "{\"baseFeePerGas\":\"0x3b9aca00\",\"number\":\"0x40\",\"timestamp\":\"0x64\"}".to_string(),
            "eth_feeHistory" => "{\"oldestBlock\":\"0x2d\",\"reward\":[[\"0x5f5e100\"]]}".to_string(),
            "eth_estimateGas" => "\"0x5208\"".to_string(),
            "eth_getCode" => "\"0x\"".to_string(),
            "eth_getBalance" => "\"0xde0b6b3a7640000\"".to_string(),
            "eth_getTransactionCount" => "\"0x5\"".to_string(),
            "eth_getLogs" => "[]".to_string(),
            "eth_getProof" => "{\"storageHash\":\"0x01\",\"storageProof\":[]}".to_string(),
            "eth_getTransactionReceipt" if landed => "{\"blockNumber\":\"0x41\",\"gasUsed\":\"0x5208\",\"status\":\"0x1\"}".to_string(),
            rpc::BROADCAST => {
                let Value::Arr(ps) = params else { panic!("{params:?}") };
                let raw = ps[0].as_str().and_then(zikaron::hexfmt::decode).expect("raw bytes");
                LANDED.store(true, Ordering::SeqCst);
                format!("\"{}\"", zikaron::hexfmt::encode(&zikaron::cryptox::keccak256(&raw)))
            }
            _ => "null".to_string(),
        };
        Ok(zikaron_anchor::wire::parse(said.as_bytes()).expect("an answer"))
    }
}

impl rpc::Endpoint for Stand {
    fn call(&mut self, method: &str, params: &Value) -> Result<W, rpc::Trouble> {
        self.answer(method, params, None)
    }
    fn call_within(&mut self, method: &str, params: &Value, within: Duration) -> Result<W, rpc::Trouble> {
        self.answer(method, params, Some(within))
    }
    fn name(&self) -> String {
        zikaron_net::sayable(&self.0)
    }
    fn place(&self) -> String {
        zikaron_anchor::endpoints::place_of(&self.0)
    }
}

fn given() -> (bool, bool) {
    static GIVEN: std::sync::OnceLock<(bool, bool)> = std::sync::OnceLock::new();
    *GIVEN.get_or_init(|| {
        let first = node::open_nodes_with(Arc::new(|url: &str| Some(Box::new(Stand(url.to_string())) as Box<dyn rpc::Endpoint + Send>)));
        (first, node::open_nodes_with(Arc::new(|_: &str| None)))
    })
}

struct Signer;

impl PlainSigner for Signer {
    fn from(&self) -> Option<[u8; 20]> {
        zikaron::cryptox::address_of_privkey(&KEY)
    }
    fn sign_plain(&self, chain: u64, to: [u8; 20], value: u128, data: &[u8], fees: zikaron_anchor::send::Fees, nonce: u64) -> Result<(Vec<u8>, [u8; 32]), rpc::Trouble> {
        zikaron_anchor::send::sign_plain(&KEY, chain, to, value, data, fees, nonce)
    }
    fn seal_at(&self, dir: &std::path::Path) -> Option<zikaron_send::sent::Seal> {
        Some(zikaron_send::sent::Seal::of(&KEY, dir))
    }
}

struct Scratch(std::path::PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn asked_since(from: usize) -> Vec<(String, String, Option<Duration>)> {
    ASKED.lock().unwrap()[from..].to_vec()
}

fn count() -> usize {
    ASKED.lock().unwrap().len()
}

#[test]
fn a_way_to_open_nodes_given_once_opens_every_node_the_process_asks_and_is_never_replaced() {
    patience::set_waits(Some(Duration::ZERO));
    assert_eq!(given(), (true, false), "the first is taken, a second is refused");

    let (a, b, index, rest) = (listening("http"), listening("https"), listening("http"), listening("https"));
    let rest = NodeAddr::rest(&rest, CHAIN);
    let eps = vec![Endpoint::at(CHAIN, NodeAddr::new(a.clone())), Endpoint::at(CHAIN, NodeAddr::new(b.clone())), Endpoint { chain: CHAIN, url: rest.clone() }];
    let urls: Vec<NodeAddr> = eps.iter().map(|e| e.url.clone()).collect();
    let who = [0x22u8; 20];
    let hash = [0xab; 32];
    let none = Value::Arr(Vec::new());
    let at_block = |m: &str| Value::Arr(vec![Value::Str(m.into()), Value::Str("0x40".into())]);
    let _action = action::open(None);

    let through = |what: &str, ask: &dyn Fn() -> bool| {
        action::new_head();
        let from = count();
        assert!(ask(), "{what}: read");
        assert!(count() > from, "{what}: asked of the stand-in; victim: a host replaying a recording whose question goes out to a public node");
    };
    through("serving", &|| node::serving(&eps, CHAIN).is_ok_and(|(kept, left)| kept.len() == 3 && left.is_empty()));
    through("ask", &|| node::ask(&eps, "eth_getBalance", &at_block("0x01")).is_ok_and(|r| !r.single_source));
    through("ask_call", &|| node::ask_call(&eps, "eth_call", &at_block("0x02")).is_ok());
    through("ask_named", &|| node::ask_named(&eps, "eth_getBlockByNumber", &at_block("0x03"), &["number", "timestamp"]).is_ok());
    through("ask_named_within", &|| node::ask_named_within(&eps, "eth_getProof", &at_block("0x04"), &["storageHash", "storageProof"], None).is_ok());
    through("head_block", &|| node::head_block(&eps, CHAIN).is_ok_and(|(h, n)| h == 0x40 && n >= 2));
    through("head_time", &|| node::head_time(&eps, CHAIN).is_ok_and(|(t, h, _)| (t, h) == (0x64, 0x40)));
    through("head_time_now", &|| node::head_time_now(&eps, CHAIN).is_ok_and(|t| t == 0x64));
    through("block_time", &|| node::block_time(&eps, CHAIN, 0x3f).is_ok_and(|t| t == 0x64));
    through("balance", &|| node::balance(&eps, CHAIN, &who).is_ok_and(|(n, _)| n == 1_000_000_000_000_000_000));
    through("caught_up", &|| node::caught_up(&eps, CHAIN, &who, 1, 2) == 1_000_000_000_000_000_000);
    through("fees", &|| node::fees(&eps, CHAIN).0.from_chain);
    through("tx_known", &|| !node::tx_known(&urls, CHAIN, &hash));
    through("tx_as_held", &|| node::tx_as_held(&urls, CHAIN, &zikaron::hexfmt::encode(&hash)) == node::AsHeld::Nobody);
    through("a table asked as one node", &|| rpc::Endpoint::call(&mut node::Table::new(eps.clone(), CHAIN), "eth_getBalance", &at_block("0x05")).is_ok());
    through("ask_ahead", &|| {
        node::ask_ahead(&eps, CHAIN, &|_, lowest, _| vec![("eth_getBalance", at_block(&format!("0x{lowest:x}")))]);
        true
    });
    through("endpoint_at", &|| node::endpoint_at(&a).is_some_and(|mut ep| patience::ask(ep.as_mut(), "eth_gasPrice", &none).is_ok()));
    through("open_each", &|| {
        let (nodes, left) = node::open_each(&eps, CHAIN).expect("opened");
        assert_eq!((nodes.iter().map(|(u, _)| u.as_str()).collect::<Vec<_>>(), left.len()), (vec![a.as_str(), b.as_str(), rest.for_transport()], 0));
        nodes.into_iter().all(|(_, mut ep)| patience::ask(ep.as_mut(), "debug_traceTransaction", &none).is_ok())
    });

    node::read_index_table(node::IndexTable { nodes: vec![(CHAIN, index.clone())], seeded: Vec::new() });
    through("logs, the log index first", &|| {
        let from = count();
        let nodes = node::open_each(&eps, CHAIN).expect("opened").0.into_iter().map(|(_, ep)| ep).collect();
        let got = scan::logs_agreed(nodes, CHAIN, &scan::LogFilter { addresses: vec![who], topics: Vec::new() }, 1, 0x30);
        assert!(got.logs.is_empty() && got.refused.is_empty(), "{:?}", got.refused);
        asked_since(from).iter().any(|(u, m, _)| *u == index && m == "eth_getLogs")
    });

    let machine = Scratch(std::env::temp_dir().join(format!("zikaron-open-nodes-{}", std::process::id())));
    let call = Call::transfer(CHAIN, who, 5);
    let from = zikaron::cryptox::address_of_privkey(&KEY).expect("an address");
    let (gas, fees) = one::estimate(&eps, &from, &call).expect("estimated");
    assert_eq!(gas, 21_000);
    through("a send", &|| {
        let from = count();
        let fell = one::send(Through::Folder, &machine.0, &urls, &call, &Signer, fees, Duration::ZERO).expect("sent");
        assert_eq!((fell.block, fell.status, fell.gas_used), (0x41, 1, Some(0x5208)));
        asked_since(from).iter().filter(|(_, m, _)| m == rpc::BROADCAST).count() == 1
    });

    assert_eq!(DIALLED.load(Ordering::SeqCst), 0, "no address of the table was dialled");
}

#[test]
fn a_heavy_read_is_given_the_time_its_caller_names_and_a_light_one_five_seconds() {
    given();
    let slow = [Endpoint::at(CHAIN, NodeAddr::new(SLOW))];
    let q = Value::Arr(vec![Value::Str("0x40".into())]);
    let given = |method: &str| ASKED.lock().unwrap().iter().filter(|(u, m, _)| u == SLOW && m == method).map(|(_, _, w)| *w).collect::<Vec<_>>();
    let facts = ["storageHash", "storageProof"];
    for (method, light) in [("eth_getProof", node::ask_named(&slow, "eth_getProof", &q, &facts)), ("eth_getCode", node::ask(&slow, "eth_getCode", &q))] {
        assert_eq!(light.expect_err("given up").code, Code::NodeTimeout, "{method}");
        assert_eq!(given(method), [Some(node::ONE_ASK)], "{method}: a light read is given up after one ask's time");
    }
    assert!(node::ask_named_within(&slow, "eth_getProof", &q, &facts, Some(Duration::from_secs(7))).is_err(), "seven seconds named, eight needed");
    assert!(node::ask_named_within(&slow, "eth_getProof", &q, &facts, Some(Duration::from_secs(9))).is_ok(), "nine named; victim: whoever asks a storage proof of a node that takes eight seconds to build it");
    assert!(node::ask_named_within(&slow, "eth_getProof", &q, &facts, None).is_ok(), "none named");
    assert_eq!(given("eth_getProof")[1..], [Some(Duration::from_secs(7)), Some(Duration::from_secs(9)), Some(Duration::from_secs(30))]);
}

#[path = "../../app/tests/support/without_test_items.rs"]
mod left_out;

#[test]
fn the_sender_opens_no_node_past_the_one_place_a_given_way_reaches() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found: Vec<String> = Vec::new();
    for e in std::fs::read_dir(&src).expect("the source").flatten() {
        let text = std::fs::read_to_string(e.path()).expect("a source file");
        let shipped = left_out::without_test_items(&text);
        let mut within = String::new();
        for line in shipped.lines() {
            let t = line.trim_start();
            if let Some(rest) = ["pub(crate) fn ", "pub fn ", "fn "].iter().find_map(|p| t.strip_prefix(p)) {
                within = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            }
            if ["Http::new(", "Https::new(", "Rest::open("].iter().any(|w| line.contains(w)) {
                found.push(format!("{} {within}", e.file_name().to_string_lossy()));
            }
        }
    }
    found.sort();
    found.dedup();
    assert_eq!(found, ["kitsindex.rs base_url"], "a node opened past the reading crate's one place; the kits index is a web address, not a node");
}
