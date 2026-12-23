use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;
use zikaron::json::Value;
use zikaron_anchor::node::{self, Endpoint, NodeAddr};
use zikaron_anchor::trouble::{Code, Why};
use zikaron_anchor::{action, endpoints, patience};

const CHAIN: u64 = 31337;

#[derive(Default)]
struct Gate(Mutex<bool>, Condvar);

impl Gate {
    fn open(&self) {
        *self.0.lock().unwrap() = true;
        self.1.notify_all();
    }
    fn pass(&self) {
        let shut = self.0.lock().unwrap();
        let _ = self.1.wait_timeout_while(shut, Duration::from_secs(20), |open| !*open).unwrap();
    }
}

struct Told {
    chain: String,
    balance: &'static str,
    chain_waits: Option<Arc<Gate>>,
    balance_waits: Option<Arc<Gate>>,
}

type Asked = Arc<Mutex<Vec<String>>>;

fn serve(told: Told) -> (Endpoint, Asked) {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://{}", l.local_addr().expect("addr"));
    let asked: Asked = Asked::default();
    let (kept, told) = (asked.clone(), Arc::new(told));
    std::thread::spawn(move || {
        for mut s in l.incoming().flatten() {
            let (kept, told) = (kept.clone(), told.clone());
            std::thread::spawn(move || {
                let (mut raw, mut buf) = (Vec::new(), [0u8; 4096]);
                let body = loop {
                    match s.read(&mut buf) {
                        Ok(0) | Err(_) => return,
                        Ok(n) => raw.extend_from_slice(&buf[..n]),
                    }
                    let text = String::from_utf8_lossy(&raw).to_string();
                    if let Some((head, body)) = text.split_once("\r\n\r\n") {
                        let len: usize = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|n| n.trim().parse().ok())).unwrap_or(0);
                        if body.len() >= len {
                            break body.to_string();
                        }
                    }
                };
                let one = |ask: &Value| {
                    let method = ask.member("method").and_then(|m| m.as_str()).unwrap_or("").to_string();
                    let id = if let Some(Value::Int(n)) = ask.member("id") { n.to_string() } else { "1".to_string() };
                    kept.lock().unwrap().push(method.clone());
                    let (waits, said) = match method.as_str() {
                        "eth_chainId" => (&told.chain_waits, told.chain.clone()),
                        "eth_getBalance" => (&told.balance_waits, format!("\"{}\"", told.balance)),
                        "eth_blockNumber" => (&None, "\"0x40\"".to_string()),
                        _ => (&None, "null".to_string()),
                    };
                    if let Some(g) = waits {
                        g.pass();
                    }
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
    (Endpoint::at(CHAIN, NodeAddr::new(url)), asked)
}

fn id(chain: u64) -> String {
    format!("\"0x{chain:x}\"")
}

fn balance_at(eps: &[Endpoint]) -> Result<node::Reading, zikaron_anchor::trouble::Trouble> {
    node::ask(eps, "eth_getBalance", &Value::Arr(vec![Value::Str("0x01".into()), Value::Str("0x40".into())]))
}

fn count(l: &Asked, method: &str) -> usize {
    l.lock().unwrap().iter().filter(|m| *m == method).count()
}

#[test]
fn nodes_whose_chain_is_not_heard_yet_make_no_agreement_and_one_late_on_the_right_chain_still_counts() {
    patience::set_waits(Some(Duration::ZERO));
    let (late, right) = (Arc::new(Gate::default()), Arc::new(Gate::default()));
    let good = || serve(Told { chain: id(CHAIN), balance: "0x5", chain_waits: None, balance_waits: Some(right.clone()) });
    let astray = || serve(Told { chain: id(10), balance: "0x9", chain_waits: Some(late.clone()), balance_waits: None });
    let ((a, _), (b, _), (c, asked_c), (d, asked_d)) = (good(), good(), astray(), astray());
    let eps = [a.clone(), b.clone(), c.clone(), d.clone()];
    {
        let _action = action::open(None);
        let (kept, left) = node::serving(&eps, CHAIN).expect("two serve the chain");
        assert_eq!((kept.len(), left.len()), (4, 0), "the two not heard yet stay to be asked");
        let after = right.clone();
        let slow = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            after.open();
        });
        let r = balance_at(&kept).expect("read");
        slow.join().unwrap();
        assert_eq!((r.value, r.sources, r.single_source), (Value::Str("0x5".into()), 2, false), "victim: one whose table holds two nodes of another chain, slow to name it, given that chain's value as agreed by two");
        assert_eq!((count(&asked_c, "eth_getBalance"), count(&asked_d, "eth_getBalance")), (0, 0), "nothing is asked of a node before its chain is known");
    }
    late.open();
    let _action = action::open(None);
    let alone = balance_at(&[a.clone(), c.clone()]).expect("read");
    assert_eq!((alone.value, alone.single_source), (Value::Str("0x5".into()), true), "the one on the chain, alone");
    assert!(matches!(alone.unanswered.as_slice(), [Why::Node { .. }]), "the other is named: {:?}", alone.unanswered);
    let wrong = balance_at(&[c.clone(), d.clone()]).expect_err("neither is on the chain");
    assert_eq!(wrong.code, Code::WrongChain, "{wrong:?}");
    let (kept, left) = node::serving(&eps, CHAIN).expect("two serve the chain");
    assert_eq!(kept.len(), 2);
    assert!(left.iter().all(|w| matches!(w, Why::WrongChainNode { serves: 10, chain: CHAIN, .. })) && left.len() == 2, "{left:?}");

    let slow = Arc::new(Gate::default());
    let (e, _) = serve(Told { chain: id(CHAIN), balance: "0x5", chain_waits: Some(slow.clone()), balance_waits: None });
    node::forget_serving();
    let (kept, _) = node::serving(&[a.clone(), b.clone(), e.clone()], CHAIN).expect("three");
    assert_eq!(kept.len(), 3, "victim: one whose third node is slow to name its chain, left with two");
    slow.open();
    let r = balance_at(&[a, e]).expect("read");
    assert_eq!((r.value, r.sources), (Value::Str("0x5".into()), 2), "heard late, on the chain: it counts");

    let (m, asked_m) = serve(Told { chain: "null".into(), balance: "0x5", chain_waits: None, balance_waits: None });
    let _ = node::serving(std::slice::from_ref(&m), CHAIN).expect("a node that names no chain");
    let asks = count(&asked_m, "eth_chainId");
    assert!(balance_at(std::slice::from_ref(&m)).is_ok() && count(&asked_m, "eth_chainId") == asks, "a node that answered without a chain is read as before, not asked again before each question");
}

#[test]
fn the_wait_for_a_second_node_goes_with_the_action_to_every_thread_that_works_for_it() {
    let first = Duration::from_millis(1);
    let there = |n: u64| endpoints::until_enough(vec![0u64, 1], move |_| endpoints::grace_after(first).as_millis() as u64, || 0, endpoints::every, |_: &u64| true) == vec![Some(n), Some(n)];
    let own = endpoints::GRACE_LEAST.as_millis() as u64;
    let _action = action::open(None);
    assert!(there(own), "none set: the formula");
    endpoints::set_grace(Some(Duration::from_secs(600)));
    assert!(there(600_000), "victim: a host that must wait for its second node, answered by one after three seconds because the read was made on a thread of these crates");
    let carried = action::current().map(|a| a.worker());
    let far = std::thread::spawn(move || action::within(carried, || endpoints::grace_after(first))).join().unwrap();
    assert_eq!(far, Duration::from_secs(600), "and to a host's own thread that carries the action");
    {
        let _inner = action::open(None);
        assert_eq!(endpoints::grace_after(first), Duration::from_secs(600), "an action opened inside waits as long");
        endpoints::set_grace(None);
        assert_eq!(endpoints::grace_after(first), endpoints::GRACE_LEAST);
    }
    assert_eq!(endpoints::grace_after(first), Duration::from_secs(600), "what the inner one set ends with it");
    endpoints::set_grace(None);
    assert!(there(own), "none set: the formula again");
}
