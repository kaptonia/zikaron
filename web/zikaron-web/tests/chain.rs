mod common;

use common::*;
use std::cell::RefCell;
use std::rc::Rc;
use zikaron::json::Value;
use zikaron_web::reads::Reads;
use zikaron_web::site::Site;
use zikaron_webread::{Came, Question, Table, Told};

fn ok(v: &str) -> Came {
    Came::Answer { status: 200, body: format!("result:{v}").into_bytes() }
}

type Said = Rc<RefCell<Vec<(&'static str, bool)>>>;

fn node(up: Said) -> Node {
    let asked = Rc::new(RefCell::new(0u64));
    Box::new(move |url: &str, params: &Value| {
        let host = if url.contains("a.example") { "a" } else { "b" };
        if !up.borrow().iter().any(|(h, on)| *h == host && *on) {
            return Came::Cut("refused".into());
        }
        *asked.borrow_mut() += 1;
        let named = params.as_arr().and_then(|a| a.first()).and_then(Value::as_str).map(str::to_string);
        match named {
            Some(_) => ok(&format!(r#"{{"number":"0x64","hash":"0x{0}","parentHash":"0x{0}","timestamp":"0x6b3a0000"}}"#, "11".repeat(32))),
            None => ok(if params.as_arr().is_some_and(Vec::is_empty) { "\"0x1\"" } else { "null" }),
        }
    })
}

#[test]
fn a_look_at_the_chain_says_who_answered_and_who_did_not() {
    let _one = fast();
    let up: Said = Rc::new(RefCell::new(vec![("a", false), ("b", false)]));
    let mut p = Page::fresh();
    p.made();
    p.node = Some(node(up.clone()));
    let read = |p: &Page| p.page("zk").member("read").cloned().unwrap_or(Value::Null);
    let word = |v: &Value, k: &str| v.member(k).and_then(Value::as_str).unwrap_or_default().to_string();
    assert_eq!(read(&p), Value::Null);
    p.open("home");
    assert!(p.step("refresh", "{}"));
    assert_eq!(p.state("home"), "home.syncing");
    p.settle();
    assert_eq!((p.state("home").as_str(), word(&read(&p), "state").as_str()), ("home", "down"));
    assert_eq!(read(&p).member("silent").and_then(Value::as_arr).map(Vec::len), Some(2));
    assert!(p.asked.iter().all(|a| a.starts_with("https://a.example ") || a.starts_with("https://b.example ")), "{:?}", p.asked);
}

#[test]
fn several_questions_are_asked_at_once_and_each_hears_its_own_answers() {
    let table = |chain: u64| Table { chain, nodes: vec![format!("https://a{chain}.example"), format!("https://b{chain}.example")], ..Table::default() };
    let mut reads: Reads<(u64, u64)> = Reads::default();
    reads.start(None, move |asker| async move {
        let (one, two) = (asker.ask(&table(1), Question::Head), asker.ask(&table(10), Question::Head));
        let head = |o: zikaron_webread::Outcome| match o.told {
            Ok(Told::Head { block, .. }) => block,
            other => panic!("{other:?}"),
        };
        let first = head(one.await);
        (first, head(two.await))
    });
    let mut open = reads.beat(0, None);
    let mut done = Vec::new();
    let mut now = 0;
    for _ in 0..200 {
        done.append(&mut open.done);
        if reads.idle() {
            break;
        }
        let Some(r) = open.ask.pop() else {
            now = open.wake_ms.map_or(now + 1, |w| w.max(now));
            open = reads.beat(now, None);
            continue;
        };
        let chain: u64 = if r.url.contains("10.example") { 10 } else { 1 };
        let result = if r.method == "eth_chainId" { format!("0x{chain:x}") } else { format!("0x{:x}", chain * 100) };
        let body = format!(r#"{{"jsonrpc":"2.0","id":{},"result":"{result}"}}"#, r.ticket).into_bytes();
        let mut next = reads.beat(now, Some((r.ticket, Came::Answer { status: 200, body })));
        open.ask.retain(|a| !next.drop.contains(&a.ticket));
        open.ask.append(&mut next.ask);
        open.wake_ms = next.wake_ms;
        open.done.append(&mut next.done);
    }
    assert_eq!(done, vec![(100, 1000)]);
    let late = reads.beat(now, Some((1, Came::Late)));
    assert!(late.ask.is_empty() && late.done.is_empty(), "an answer to a question no longer open moves nothing");
}

#[test]
fn a_site_with_nodes_of_its_own_alone_asks_no_public_index() {
    let of = |rpc: &str| {
        let w = zikaron_webread::wire::parse(format!(r#"{{"chain":{{"id":1,"name":"x","rpc":[{rpc}]}},"logIndex":["https://logs.example/m"]}}"#).as_bytes()).expect("json");
        Site::read(&w, false).expect("a site").table().indexes.len()
    };
    assert_eq!(of(r#""http://127.0.0.1:8545","http://10.0.0.2:8545","http://node.lan""#), 0, "victim: one whose own nodes keep to himself what he looks up, and a public index that hears it");
    assert_eq!(of(r#""http://127.0.0.1:8545","https://eth.example""#), 1);
}

#[test]
fn the_deployments_and_what_is_near_are_the_desktops() {
    for r in zikaron_web::deploy::ROWS {
        let d = zikaron_anchor::deploy::ROWS.iter().find(|d| d.chain_id == r.chain).expect("the desktop's row");
        assert_eq!((r.name, r.registry, r.from_block), (d.name, d.registry, d.from_block));
    }
    for host in ["localhost", "x.localhost", "127.0.0.1", "0.0.0.0", "10.1.2.3", "172.16.0.1", "172.32.0.1", "192.168.1.9", "169.254.1.1", "100.64.0.1", "100.128.0.1", "8.8.8.8", "[::1]", "[fe80::1]", "[fd00::1]", "[2001:db8::1]", "[::ffff:10.0.0.1]", "nas", "nas.local", "a.internal", "a.lan", "a.home.arpa", "rpc.example.com", "rpc.example.com."] {
        assert_eq!(zikaron_web::deploy::nearby(host), zikaron_net::only_nearby(host), "{host}");
    }
}
