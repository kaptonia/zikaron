use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use zikaron::json::Value;
use zikaron_anchor::endpoints::{move_limit_clock, remembering, resting, table_is, REST_MOST, WHOLE_AT};
use zikaron_anchor::node::{self, NodeAddr};
use zikaron_anchor::rpc::{Endpoint, Trouble};
use zikaron_anchor::wire::{Body, W};
use zikaron_anchor::{action, endpoints, patience};

const CHAIN: u64 = 31337;

static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn alone() -> std::sync::MutexGuard<'static, ()> {
    ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner())
}

struct Node {
    at: node::Endpoint,
    url: String,
    asked: Arc<Mutex<Vec<String>>>,
    limits: Arc<AtomicBool>,
}

impl Node {
    fn posts(&self) -> usize {
        self.asked.lock().unwrap().len()
    }
}

fn serve(chain: u64) -> Node {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://{}", l.local_addr().expect("addr"));
    let (asked, limits): (Arc<Mutex<Vec<String>>>, Arc<AtomicBool>) = Default::default();
    let (kept, refuses) = (asked.clone(), limits.clone());
    std::thread::spawn(move || {
        for mut s in l.incoming().flatten() {
            let (kept, refuses) = (kept.clone(), refuses.clone());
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
                let (status, body) = if refuses.load(Ordering::SeqCst) {
                    ("429 Too Many Requests", String::new())
                } else {
                    let said = match method.as_str() {
                        "eth_chainId" => format!("\"0x{chain:x}\""),
                        "eth_blockNumber" => "\"0x40\"".into(),
                        "eth_getBalance" => "\"0x5\"".into(),
                        "eth_getCode" => "\"0x6001\"".into(),
                        "eth_sendRawTransaction" => format!("\"0x{:064x}\"", 7),
                        _ => "\"0x1\"".into(),
                    };
                    ("200 OK", format!("{{\"id\":{id},\"jsonrpc\":\"2.0\",\"result\":{said}}}"))
                };
                let _ = s.write_all(format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes());
            });
        }
    });
    Node { at: node::Endpoint::at(CHAIN, NodeAddr::new(url.clone())), url, asked, limits }
}

fn asks() -> [(&'static str, Value); 4] {
    let at = |x: &str| Value::Arr(vec![Value::Str("0x01".into()), Value::Str(x.into())]);
    [("eth_getBalance", at("0x40")), ("eth_getCode", at("0x40")), ("eth_getTransactionCount", at("0x40")), ("eth_gasPrice", Value::Arr(Vec::new()))]
}

fn whole(n: &Node) -> bool {
    endpoints::resting(&n.at.url.place(), "eth_never_asked").is_some()
}

#[test]
fn a_node_that_limits_everything_rests_whole_beside_another_and_never_where_it_is_the_only_one_serving() {
    let _alone = alone();
    patience::set_waits(Some(Duration::ZERO));
    endpoints::set_grace(Some(Duration::from_secs(5)));
    let (good, bad) = (serve(CHAIN), serve(CHAIN));
    let eps = [good.at.clone(), bad.at.clone()];
    let _action = action::open(None);
    let (kept, _) = node::serving(&eps, CHAIN).expect("both serve");
    assert_eq!(kept.len(), 2);
    bad.limits.store(true, Ordering::SeqCst);
    for (m, p) in &asks()[..3] {
        let r = node::ask(&kept, m, p).expect("one answers");
        assert!(r.single_source && r.unanswered.len() == 1, "{m}: the limited one is named, not taken for an answer: {:?}", r.unanswered);
    }
    assert!(whole(&bad) && !whole(&good), "three methods limited with no answer between");
    let before = bad.posts();
    let (m, p) = &asks()[3];
    let r = node::ask(&kept, m, p).expect("the other answers");
    assert_eq!(bad.posts(), before, "a fourth is not sent into the same wall");
    assert!(r.single_source && format!("{:?}", r.unanswered).contains("429"), "and it is said as limited, not as silent; victim: one told a node did not answer: {:?}", r.unanswered);
    let _ = node::ask(&kept, zikaron_anchor::rpc::BROADCAST, &Value::Arr(vec![Value::Str("0x02".into())]));
    assert!(bad.asked.lock().unwrap().iter().any(|m| m == zikaron_anchor::rpc::BROADCAST), "a transaction is handed to it all the same");

    let astray = serve(10);
    let _ = node::serving(&[bad.at.clone(), astray.at.clone()], CHAIN).expect("one serves the chain");
    assert!(!whole(&bad), "beside a node of another chain it is the only one: rested method by method; victim: one refused unasked by the only node that serves the chain");
    let _ = node::serving(&eps, CHAIN);
    assert!(whole(&bad), "beside the good one again");
    node::forget_serving();
    assert!(!whole(&bad), "the nodes changed: nothing is known of the table until it is read again");
    bad.limits.store(false, Ordering::SeqCst);
    assert!(node::ask(std::slice::from_ref(&bad.at), "eth_gasPrice", &Value::Arr(Vec::new())).is_ok(), "{}: asked alone, it answers", bad.url);
}

#[derive(Clone)]
struct Limiting {
    place: String,
    limits: Arc<Mutex<bool>>,
    asked: Arc<Mutex<usize>>,
}

impl Limiting {
    fn new(place: &str) -> Limiting {
        Limiting { place: place.to_string(), limits: Arc::new(Mutex::new(true)), asked: Default::default() }
    }
    fn asked(&self) -> usize {
        *self.asked.lock().unwrap()
    }
    fn lets_go(&self) {
        *self.limits.lock().unwrap() = false;
    }
}

const WORDS: &str = r#"{"code":-32005,"message":"rate limit exceeded"}"#;

impl Endpoint for Limiting {
    fn call(&mut self, _: &str, _: &Value) -> Result<W, Trouble> {
        *self.asked.lock().unwrap() += 1;
        if *self.limits.lock().unwrap() {
            Err(Trouble::Node(WORDS.into()))
        } else {
            Ok(W::of(Body::Str("0x1".into())))
        }
    }
    fn name(&self) -> String {
        self.place.clone()
    }
    fn place(&self) -> String {
        self.place.clone()
    }
}

fn opened(node: &Limiting) -> Box<dyn Endpoint + Send> {
    remembering(&node.place, Box::new(node.clone()))
}

const KINDS: [&str; 8] = ["eth_blockNumber", "eth_getBlockByNumber", "eth_getCode", "eth_getLogs", "eth_call", "eth_getBalance", "eth_getTransactionReceipt", "eth_getTransactionByHash"];

fn whole_rests_now(place: &str) -> bool {
    resting(place, "eth_never_asked").is_some()
}

fn table(chain: u64, places: &[&str]) {
    table_is(chain, places.iter().map(|p| p.to_string()).collect());
}

#[test]
fn a_node_that_limits_every_method_rests_as_one_and_is_asked_a_few_dozen_times_in_nine_minutes() {
    let _alone = alone();
    zikaron_anchor::patience::set_waits(Some(std::time::Duration::ZERO));
    let q = Value::Arr(Vec::new());
    let nine_minutes = |chain: u64, places: &[&str]| {
        table(chain, places);
        let node = Limiting::new(places[0]);
        let mut ep = opened(&node);
        for second in 0..540 {
            assert!(zikaron_anchor::patience::ask(ep.as_mut(), KINDS[second % KINDS.len()], &q).is_err());
            move_limit_clock(std::time::Duration::from_secs(1));
        }
        node.asked()
    };
    let beside = nine_minutes(901, &["refuses-all", "good-one"]);
    let alone = nine_minutes(902, &["refuses-alone"]);
    assert!(beside < 40, "victim: one whose table holds a node that never answers, each read a beat late for it: asked {beside} times");
    assert!(alone > 100 && !whole_rests_now("refuses-alone"), "one node alone rests method by method as before, never refused unasked for another method's limit: {alone}");
}

#[test]
fn a_rest_of_the_whole_node_probes_once_doubles_to_thirty_seconds_and_ends_whole_at_an_answer() {
    let _alone = alone();
    zikaron_anchor::patience::set_waits(Some(std::time::Duration::ZERO));
    table(903, &["whole-node", "whole-good"]);
    let node = Limiting::new("whole-node");
    let mut ep = opened(&node);
    let q = Value::Arr(Vec::new());
    for (n, m) in KINDS[..WHOLE_AT].iter().enumerate() {
        assert!(!whole_rests_now("whole-node"), "after {n} methods");
        assert!(zikaron_anchor::patience::ask(ep.as_mut(), m, &q).is_err());
    }
    let mut lengths = Vec::new();
    for _ in 0..6 {
        let before = node.asked();
        assert!(matches!(zikaron_anchor::patience::ask(ep.as_mut(), KINDS[5], &q), Err(t) if zikaron_anchor::patience::class_of(&t) == zikaron_anchor::patience::Class::RateLimited), "said as the limit it is, in the node's words");
        assert_eq!(node.asked(), before, "a method never asked is not sent into the same wall");
        assert!(ep.call(zikaron_anchor::rpc::BROADCAST, &q).is_err());
        assert_eq!(node.asked(), before + 1, "a transaction goes to every node whatever rests; victim: a sender whose transaction one node fewer hears");
        let mut waited = 0;
        while whole_rests_now("whole-node") {
            move_limit_clock(std::time::Duration::from_secs(1));
            waited += 1;
        }
        lengths.push(waited);
        let before = node.asked();
        for m in &KINDS[5..] {
            assert!(zikaron_anchor::patience::ask(ep.as_mut(), m, &q).is_err());
        }
        assert_eq!(node.asked(), before + 1, "one question tries it");
    }
    assert_eq!(lengths, [2, 4, 8, 16, 30, 30]);
    table(903, &["whole-node"]);
    assert!(!whole_rests_now("whole-node"), "the others taken out of the table: it stands alone and is not kept from being asked");
    table(903, &["whole-node", "whole-good"]);
    table(906, &["whole-node"]);
    assert!(!whole_rests_now("whole-node"), "alone on another chain: asked there; victim: one whose only node for a chain is refused unasked");
    table(906, &[]);
    move_limit_clock(REST_MOST);
    node.lets_go();
    for m in KINDS {
        assert!(zikaron_anchor::patience::ask(ep.as_mut(), m, &q).is_ok(), "{m}: an answer lets the whole node go");
    }
}

#[test]
fn a_batch_sent_to_a_node_resting_whole_carries_one_question() {
    let _alone = alone();
    zikaron_anchor::patience::set_waits(Some(std::time::Duration::ZERO));
    #[derive(Clone)]
    struct Counted(Limiting, Arc<Mutex<Vec<usize>>>);
    impl Endpoint for Counted {
        fn call(&mut self, m: &str, p: &Value) -> Result<W, Trouble> {
            self.0.call(m, p)
        }
        fn call_batch(&mut self, asks: &[zikaron_anchor::rpc::Ask<'_>]) -> Option<Result<zikaron_anchor::rpc::Batched, Trouble>> {
            self.1.lock().unwrap().push(asks.len());
            Some(Ok(asks.iter().map(|(m, p)| Some(self.0.call(m, p))).collect()))
        }
        fn name(&self) -> String {
            self.0.name()
        }
        fn place(&self) -> String {
            self.0.place()
        }
    }
    table(905, &["whole-batch", "batch-good"]);
    let node = Counted(Limiting::new("whole-batch"), Default::default());
    let mut ep = remembering("whole-batch", Box::new(node.clone()));
    let q = Value::Arr(Vec::new());
    for m in &KINDS[..WHOLE_AT] {
        assert!(zikaron_anchor::patience::ask(ep.as_mut(), m, &q).is_err());
    }
    let asks: Vec<zikaron_anchor::rpc::Ask<'_>> = KINDS[3..].iter().map(|m| (*m, q.clone())).collect();
    let got = ep.call_batch(&asks).expect("a batch").expect("said for each");
    assert!(got.iter().all(|a| matches!(a, Some(Err(t)) if zikaron_anchor::patience::class_of(t) == zikaron_anchor::patience::Class::RateLimited)) && node.1.lock().unwrap().is_empty(), "resting: nothing is sent, each question said as limited");
    while whole_rests_now("whole-batch") {
        move_limit_clock(std::time::Duration::from_secs(1));
    }
    let _ = ep.call_batch(&asks);
    assert_eq!(*node.1.lock().unwrap(), [1], "the rest over, one question tries it");
}

#[test]
fn a_node_limiting_one_method_or_answering_between_limits_never_rests_whole() {
    let _alone = alone();
    zikaron_anchor::patience::set_waits(Some(std::time::Duration::ZERO));
    table(904, &["one-method", "one-good"]);
    let node = Limiting::new("one-method");
    let mut ep = opened(&node);
    let q = Value::Arr(Vec::new());
    for m in KINDS {
        assert!(zikaron_anchor::patience::ask(ep.as_mut(), m, &q).is_err());
        node.lets_go();
        assert!(zikaron_anchor::patience::ask(ep.as_mut(), "eth_chainId", &q).is_ok(), "{m}: the node answers another method: victim: one losing a good node for one method's limit");
        *node.limits.lock().unwrap() = true;
        assert!(!whole_rests_now("one-method"), "{m}");
    }
}
