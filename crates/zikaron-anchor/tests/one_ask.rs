use zikaron::json::Value;
use zikaron_anchor::rpc::{Broke, Endpoint, Trouble};
use zikaron_anchor::send::{confirm_each, Confirm, ONE_ASK};
use zikaron_anchor::wire::{self, Body, W};
use std::time::Duration;

const LONG: Duration = Duration::from_secs(30);

struct Hung {
    name: &'static str,
    hangs_receipt: bool,
    hangs_head: bool,
    receipt: Option<u64>,
    given: Vec<(&'static str, Option<Duration>)>,
}

impl Hung {
    fn new(name: &'static str, hangs_receipt: bool, hangs_head: bool, receipt: Option<u64>) -> Hung {
        Hung { name, hangs_receipt, hangs_head, receipt, given: Vec::new() }
    }
    fn ask(&mut self, method: &str, within: Option<Duration>) -> Result<W, Trouble> {
        let late = || Trouble::Transport(Broke::Late { node: self.name.into(), deadline: within.unwrap_or(LONG) });
        match method {
            "eth_blockNumber" => {
                self.given.push(("head", within));
                if self.hangs_head {
                    return Err(late());
                }
                Ok(W::of(Body::Str("0x10".into())))
            }
            "eth_getTransactionReceipt" => {
                let headed = self.given.iter().any(|(m, _)| *m == "head");
                self.given.push(("receipt", within));
                if self.hangs_receipt {
                    return Err(late());
                }
                Ok(match self.receipt.filter(|_| headed || !self.hangs_head) {
                    Some(b) => wire::parse(format!("{{\"blockHash\":\"0x{}\",\"blockNumber\":\"0x{b:x}\",\"status\":\"0x1\"}}", "ab".repeat(32)).as_bytes()).expect("json"),
                    None => W::of(Body::Null),
                })
            }
            _ => Ok(W::of(Body::Null)),
        }
    }
    fn given(&self, what: &str) -> Vec<Option<Duration>> {
        self.given.iter().filter(|(m, _)| *m == what).map(|(_, d)| *d).collect()
    }
}

impl Endpoint for Hung {
    fn call(&mut self, method: &str, _: &Value) -> Result<W, Trouble> {
        self.ask(method, None)
    }
    fn call_within(&mut self, method: &str, _: &Value, within: Duration) -> Result<W, Trouble> {
        self.ask(method, Some(within))
    }
    fn name(&self) -> String {
        self.name.into()
    }
    fn place(&self) -> String {
        self.name.into()
    }
}

#[test]
fn a_node_hung_on_the_receipt_costs_one_ask_and_the_others_are_asked() {
    let mut first = Hung::new("first", true, false, None);
    let mut second = Hung::new("second", false, false, Some(0x11));
    let mut third = Hung::new("third", false, false, Some(0x11));
    let got = confirm_each(&mut [&mut first, &mut second, &mut third], &[1; 32], LONG, &[]);
    assert_eq!(got, Confirm::Included { status: 1, block_number: 0x11 }, "the others' receipt, never out of sight");
    let asked = first.given("receipt");
    assert_eq!(asked.len(), 1, "one round: {asked:?}");
    assert!(asked.iter().all(|d| d.is_some_and(|d| d <= ONE_ASK)), "one question, one ask: {asked:?}");
    assert_eq!((second.given("receipt").len(), third.given("receipt").len()), (1, 1), "both others asked in that round");
}

#[test]
fn a_node_hung_on_the_head_costs_one_ask_and_the_receipt_is_asked_next() {
    let _action = zikaron_anchor::action::open(None);
    zikaron_anchor::action::note("held", "eth_blockNumber", &Value::Arr(Vec::new()), &W::of(Body::Str("0x10".into())));
    zikaron_anchor::action::sent("held", Some(&[1; 32]));
    let mut first = Hung::new("first", false, true, Some(0x11));
    let got = confirm_each(&mut [&mut first], &[1; 32], LONG, &[]);
    assert_eq!(got, Confirm::Included { status: 1, block_number: 0x11 });
    assert_eq!(first.given.iter().map(|(m, _)| *m).collect::<Vec<_>>(), ["receipt", "head", "receipt"], "the receipt asked after the head");
    let heads = first.given("head");
    assert!(heads.iter().all(|d| d.is_some_and(|d| d <= ONE_ASK)), "one head question, one ask: {heads:?}");
}

#[test]
fn a_question_is_never_given_more_than_the_wait_left() {
    let wait = Duration::from_secs(1);
    let mut first = Hung::new("first", true, false, None);
    let mut second = Hung::new("second", false, false, Some(0x11));
    let got = confirm_each(&mut [&mut first, &mut second], &[1; 32], wait, &[]);
    assert_eq!(got, Confirm::Included { status: 1, block_number: 0x11 });
    let asked = first.given("receipt");
    assert!(!asked.is_empty() && asked.iter().all(|d| d.is_some_and(|d| d <= wait)), "never past the wait: {asked:?}");
    let mut first = Hung::new("first", true, false, None);
    let mut second = Hung::new("second", false, false, Some(0x11));
    let _ = confirm_each(&mut [&mut first, &mut second], &[1; 32], Duration::ZERO, &[]);
    assert_eq!(first.given("receipt"), [None], "a look with no wait: the channel's own deadline");
}

#[derive(Clone, Copy)]
enum Act {
    Null,
    Block(u64),
    Head(u64),
    Hang,
    Fail,
    After(u64, Option<u64>),
}

struct Script {
    name: &'static str,
    receipts: Vec<Act>,
    heads: Vec<Act>,
    asked: std::sync::Mutex<Vec<(&'static str, Option<Duration>, std::time::Instant)>>,
}

#[derive(Clone)]
struct Node(std::sync::Arc<Script>);

impl Node {
    fn new(name: &'static str, receipts: Vec<Act>, heads: Vec<Act>) -> Node {
        Node(std::sync::Arc::new(Script { name, receipts, heads, asked: std::sync::Mutex::new(Vec::new()) }))
    }
    fn asked(&self, what: &str) -> Vec<(Option<Duration>, std::time::Instant)> {
        self.0.asked.lock().expect("asked").iter().filter(|(m, _, _)| *m == what).map(|(_, d, t)| (*d, *t)).collect()
    }
    fn order(&self) -> Vec<&'static str> {
        self.0.asked.lock().expect("asked").iter().map(|(m, _, _)| *m).collect()
    }
    fn ask(&self, method: &str, within: Option<Duration>) -> Result<W, Trouble> {
        let (what, script) = match method {
            "eth_getTransactionReceipt" => ("receipt", &self.0.receipts),
            "eth_blockNumber" => ("head", &self.0.heads),
            _ => return Ok(W::of(Body::Null)),
        };
        let n = {
            let mut a = self.0.asked.lock().expect("asked");
            let n = a.iter().filter(|(m, _, _)| *m == what).count();
            a.push((what, within, std::time::Instant::now()));
            n
        };
        match script.get(n).or(script.last()).copied().unwrap_or(Act::Null) {
            Act::Null => Ok(W::of(Body::Null)),
            Act::Block(b) => Ok(wire::parse(format!("{{\"blockHash\":\"0x{}\",\"blockNumber\":\"0x{b:x}\",\"status\":\"0x1\"}}", "ab".repeat(32)).as_bytes()).expect("json")),
            Act::Head(h) => Ok(W::of(Body::Str(format!("0x{h:x}")))),
            Act::Hang => {
                let d = within.unwrap_or(LONG).min(ONE_ASK);
                std::thread::sleep(d);
                Err(Trouble::Transport(Broke::Late { node: self.0.name.into(), deadline: d }))
            }
            Act::Fail => Err(Trouble::Node("{\"code\":-32000,\"message\":\"unavailable\"}".into())),
            Act::After(ms, block) => {
                std::thread::sleep(Duration::from_millis(ms));
                Ok(match block {
                    Some(b) => wire::parse(format!("{{\"blockHash\":\"0x{}\",\"blockNumber\":\"0x{b:x}\",\"status\":\"0x1\"}}", "ab".repeat(32)).as_bytes()).expect("json"),
                    None => W::of(Body::Null),
                })
            }
        }
    }
}

impl Endpoint for Node {
    fn call(&mut self, method: &str, _: &Value) -> Result<W, Trouble> {
        self.ask(method, None)
    }
    fn call_within(&mut self, method: &str, _: &Value, within: Duration) -> Result<W, Trouble> {
        self.ask(method, Some(within))
    }
    fn another(&self) -> Option<Box<dyn Endpoint + Send>> {
        Some(Box::new(self.clone()))
    }
    fn name(&self) -> String {
        self.0.name.into()
    }
    fn place(&self) -> String {
        self.0.name.into()
    }
}

fn broadcast_at(head: u64, tx: &[u8; 32]) -> zikaron_anchor::action::Opened {
    let a = zikaron_anchor::action::open(None);
    zikaron_anchor::action::note("held", "eth_blockNumber", &Value::Arr(Vec::new()), &W::of(Body::Str(format!("0x{head:x}"))));
    zikaron_anchor::action::sent("held", Some(tx));
    a
}

#[test]
fn two_alike_receipts_answer_at_once_beside_a_node_hung_on_its_question() {
    let (mut first, mut a, mut b) = (Node::new("first", vec![Act::Hang], vec![]), Node::new("a", vec![Act::Block(0x11)], vec![]), Node::new("b", vec![Act::Block(0x11)], vec![]));
    let began = std::time::Instant::now();
    let got = confirm_each(&mut [&mut first, &mut a, &mut b], &[1; 32], LONG, &[]);
    assert_eq!(got, Confirm::Included { status: 1, block_number: 0x11 }, "a sender whose first node hangs: the send is read as landed");
    assert!(began.elapsed() < ONE_ASK / 2, "the hung node's ask does not hold the answer: {:?}", began.elapsed());
    assert_eq!((first.asked("receipt").len(), a.asked("receipt").len(), b.asked("receipt").len()), (1, 1, 1), "each node asked once, all at once");
}

#[test]
fn a_first_node_that_always_says_not_yet_keeps_none_of_the_others_unasked() {
    let wait = Duration::from_secs(2);
    let beat = [Duration::from_millis(10)];
    let (mut first, mut a, mut b) = (Node::new("first", vec![Act::Null], vec![Act::Head(0x20)]), Node::new("a", vec![Act::Block(0x11)], vec![]), Node::new("b", vec![Act::Block(0x11)], vec![]));
    let began = std::time::Instant::now();
    let got = confirm_each(&mut [&mut first, &mut a, &mut b], &[2; 32], wait, &beat);
    assert_eq!(got, Confirm::Included { status: 1, block_number: 0x11 }, "a sender whose first node is behind: two others give the receipt, the send landed");
    assert!(began.elapsed() < wait / 2, "in the first beat: {:?}", began.elapsed());
    assert_eq!((a.asked("receipt").len(), b.asked("receipt").len()), (1, 1));
}

#[test]
fn a_first_node_stuck_below_the_broadcast_keeps_none_of_the_others_unasked() {
    let tx = [3u8; 32];
    let _action = broadcast_at(0x10, &tx);
    let wait = Duration::from_secs(2);
    let beat = [Duration::from_millis(10)];
    let mut first = Node::new("first", vec![Act::Null], vec![Act::Head(0x10)]);
    let mut a = Node::new("a", vec![Act::Null, Act::Block(0x11)], vec![Act::Head(0x11)]);
    let mut b = Node::new("b", vec![Act::Null, Act::Block(0x11)], vec![Act::Head(0x11)]);
    let began = std::time::Instant::now();
    let got = confirm_each(&mut [&mut first, &mut a, &mut b], &tx, wait, &beat);
    assert_eq!(got, Confirm::Included { status: 1, block_number: 0x11 }, "a sender whose first node makes no block: the others' heads move on and their receipts count");
    assert!(began.elapsed() < wait / 2, "long before the deadline: {:?}", began.elapsed());
    assert_eq!(a.order(), ["receipt", "head", "receipt"], "the head watched at every node, the receipt asked once one passed the broadcast's");
}

#[test]
fn one_receipt_with_no_other_answer_counts_and_a_hung_node_costs_at_most_the_grace() {
    let (mut a, mut b, mut c) = (Node::new("a", vec![Act::Block(0x11)], vec![]), Node::new("b", vec![Act::Fail], vec![]), Node::new("c", vec![Act::Fail], vec![]));
    assert_eq!(confirm_each(&mut [&mut a, &mut b, &mut c], &[4; 32], LONG, &[]), Confirm::Included { status: 1, block_number: 0x11 }, "no other node answered: the one receipt is the word");
    zikaron_anchor::endpoints::set_grace(Some(Duration::from_millis(50)));
    let (mut a, mut hung) = (Node::new("a", vec![Act::Block(0x11)], vec![]), Node::new("hung", vec![Act::Hang], vec![]));
    let began = std::time::Instant::now();
    let got = confirm_each(&mut [&mut hung, &mut a], &[4; 32], LONG, &[]);
    zikaron_anchor::endpoints::set_grace(None);
    assert_eq!(got, Confirm::Included { status: 1, block_number: 0x11 }, "the hung node gave nothing: the one receipt is the word");
    assert!(began.elapsed() < ONE_ASK / 2, "the hung node waited for the grace, not its ask: {:?}", began.elapsed());
}

#[test]
fn once_no_two_can_agree_a_beat_does_not_wait_for_the_hung_node() {
    let wait = Duration::from_millis(600);
    let beat = [Duration::from_millis(50)];
    let (mut hung, mut b, mut c) = (Node::new("hung", vec![Act::Hang], vec![]), Node::new("b", vec![Act::Null], vec![]), Node::new("c", vec![Act::Null], vec![]));
    let began = std::time::Instant::now();
    let got = confirm_each(&mut [&mut hung, &mut b, &mut c], &[5; 32], wait, &beat);
    assert_eq!(got, Confirm::NotYet);
    assert!(began.elapsed() < wait + Duration::from_millis(500), "{:?}", began.elapsed());
    assert!(b.asked("receipt").len() >= 3, "a sender with one node hung: the others asked beat after beat, {:?}", b.asked("receipt").len());
}

#[test]
fn a_wait_spent_asks_nothing_more_and_a_silent_first_beside_a_not_yet_is_not_yet() {
    let wait = Duration::from_millis(300);
    let beat = [Duration::from_millis(20)];
    let (mut hung, mut empty) = (Node::new("hung", vec![Act::Hang], vec![]), Node::new("empty", vec![Act::Null], vec![]));
    let began = std::time::Instant::now();
    let got = confirm_each(&mut [&mut hung, &mut empty], &[6; 32], wait, &beat);
    assert_eq!(got, Confirm::NotYet, "one node said not yet: not yet, never out of reach");
    for n in [&hung, &empty] {
        for (d, at) in n.asked("receipt") {
            assert!(d.is_some_and(|d| d <= wait) && at.duration_since(began) < wait, "every question within the wait and asked before it ran out");
        }
    }
    assert!(!empty.asked("receipt").is_empty());
    let (mut x, mut y) = (Node::new("x", vec![Act::Hang], vec![]), Node::new("y", vec![Act::Hang], vec![]));
    assert!(matches!(confirm_each(&mut [&mut x, &mut y], &[6; 32], wait, &beat), Confirm::Unreachable(_)), "no node said a word: out of reach");
}

#[test]
fn the_head_is_watched_once_every_node_that_answered_says_not_yet() {
    let tx = [7u8; 32];
    let _action = broadcast_at(0x10, &tx);
    let beat = [Duration::from_millis(10)];
    let mut dark = Node::new("dark", vec![Act::Fail], vec![Act::Head(0x10)]);
    let mut b = Node::new("b", vec![Act::Null, Act::Block(0x11)], vec![Act::Head(0x10), Act::Head(0x11)]);
    let got = confirm_each(&mut [&mut dark, &mut b], &tx, Duration::from_secs(2), &beat);
    assert_eq!(got, Confirm::Included { status: 1, block_number: 0x11 });
    assert_eq!(b.order(), ["receipt", "head", "head", "receipt"], "the first node refusing: the head is watched on the word of the node that answered");
}

fn split(has: &[&str], not_yet: &[&str]) -> Confirm {
    Confirm::Split { has: has.iter().map(|s| s.to_string()).collect(), not_yet: not_yet.iter().map(|s| s.to_string()).collect() }
}

#[test]
fn the_answer_at_the_deadline_does_not_hang_on_which_node_answered_first() {
    let wait = Duration::from_millis(250);
    let beat = [Duration::from_millis(100)];
    for (has_act, none_act) in [(Act::After(50, Some(0x11)), Act::Null), (Act::Block(0x11), Act::After(50, None))] {
        for run in 0..20 {
            let (mut has, mut none) = (Node::new("has", vec![has_act], vec![]), Node::new("none", vec![none_act], vec![]));
            let got = confirm_each(&mut [&mut has, &mut none], &[8; 32], wait, &beat);
            assert_eq!(got, split(&["has"], &["none"]), "run {run}: a sender with one node holding the receipt and one without is told so by name, whichever answers first");
            assert_eq!(has.asked("receipt").len(), none.asked("receipt").len(), "run {run}: each node asked once a beat");
        }
    }
}

#[test]
fn a_late_receipt_beside_two_quick_not_yets_is_named_at_the_deadline() {
    let wait = Duration::from_millis(250);
    let beat = [Duration::from_millis(100)];
    for run in 0..20 {
        let (mut has, mut b, mut c) = (Node::new("has", vec![Act::After(50, Some(0x11))], vec![]), Node::new("b", vec![Act::Null], vec![]), Node::new("c", vec![Act::Null], vec![]));
        let got = confirm_each(&mut [&mut has, &mut b, &mut c], &[9; 32], wait, &beat);
        assert_eq!(got, split(&["has"], &["b", "c"]), "run {run}: the receipt that came after the beat closed is kept");
        assert_eq!((has.asked("receipt").len(), b.asked("receipt").len()), (c.asked("receipt").len(), c.asked("receipt").len()), "run {run}");
    }
}
