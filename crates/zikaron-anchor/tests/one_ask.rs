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
    Upon(Option<u64>),
}

#[derive(Clone, Copy)]
enum Upon {
    Asked(usize),
    Answered(usize),
}

#[derive(Default)]
struct Log {
    asked: Vec<(&'static str, Option<Duration>, std::time::Instant)>,
    answered: usize,
    out: [usize; 2],
    overlapped: usize,
}

struct Script {
    name: &'static str,
    receipts: Vec<Act>,
    heads: Vec<Act>,
    log: std::sync::Mutex<Log>,
    moved: std::sync::Condvar,
    upon: std::sync::OnceLock<(Node, Upon)>,
}

#[derive(Clone)]
struct Node(std::sync::Arc<Script>);

impl Node {
    fn new(name: &'static str, receipts: Vec<Act>, heads: Vec<Act>) -> Node {
        Node(std::sync::Arc::new(Script { name, receipts, heads, log: std::sync::Mutex::new(Log::default()), moved: std::sync::Condvar::new(), upon: std::sync::OnceLock::new() }))
    }
    fn upon(self, other: &Node, at: Upon) -> Node {
        let _ = self.0.upon.set((other.clone(), at));
        self
    }
    fn asked(&self, what: &str) -> Vec<(Option<Duration>, std::time::Instant)> {
        self.0.log.lock().expect("log").asked.iter().filter(|(m, _, _)| *m == what).map(|(_, d, t)| (*d, *t)).collect()
    }
    fn order(&self) -> Vec<&'static str> {
        self.0.log.lock().expect("log").asked.iter().map(|(m, _, _)| *m).collect()
    }
    fn beats(&self) -> Vec<Duration> {
        self.asked("receipt").into_iter().filter_map(|(d, _)| d).collect()
    }
    fn overlapped(&self) -> usize {
        self.0.log.lock().expect("log").overlapped
    }
    fn until(&self, done: impl Fn(&Log) -> bool) {
        let log = self.0.log.lock().expect("log");
        let _ = self.0.moved.wait_timeout_while(log, ONE_ASK, |l| !done(l));
    }
    fn reached(&self, at: Upon) {
        self.until(|l| match at {
            Upon::Asked(n) => l.asked.iter().filter(|(m, _, _)| *m == "receipt").count() >= n,
            Upon::Answered(n) => l.answered >= n,
        });
    }
    fn ask(&self, method: &str, within: Option<Duration>) -> Result<W, Trouble> {
        let (what, script, k) = match method {
            "eth_getTransactionReceipt" => ("receipt", &self.0.receipts, 0),
            "eth_blockNumber" => ("head", &self.0.heads, 1),
            _ => return Ok(W::of(Body::Null)),
        };
        let n = {
            let mut l = self.0.log.lock().expect("log");
            let n = l.asked.iter().filter(|(m, _, _)| *m == what).count();
            l.asked.push((what, within, std::time::Instant::now()));
            if l.out[k] > 0 {
                l.overlapped += 1;
            }
            l.out[k] += 1;
            n
        };
        self.0.moved.notify_all();
        let receipt = |b: u64| wire::parse(format!("{{\"blockHash\":\"0x{}\",\"blockNumber\":\"0x{b:x}\",\"status\":\"0x1\"}}", "ab".repeat(32)).as_bytes()).expect("json");
        let r = match script.get(n).or(script.last()).copied().unwrap_or(Act::Null) {
            Act::Null => Ok(W::of(Body::Null)),
            Act::Block(b) => Ok(receipt(b)),
            Act::Head(h) => Ok(W::of(Body::Str(format!("0x{h:x}")))),
            Act::Hang => {
                let d = within.unwrap_or(LONG).min(ONE_ASK);
                std::thread::sleep(d);
                Err(Trouble::Transport(Broke::Late { node: self.0.name.into(), deadline: d }))
            }
            Act::Fail => Err(Trouble::Node("{\"code\":-32000,\"message\":\"unavailable\"}".into())),
            Act::Upon(block) => {
                if let Some((other, at)) = self.0.upon.get() {
                    other.reached(*at);
                }
                Ok(block.map_or_else(|| W::of(Body::Null), receipt))
            }
        };
        {
            let mut l = self.0.log.lock().expect("log");
            l.out[k] -= 1;
            if k == 0 {
                l.answered += 1;
            }
        }
        self.0.moved.notify_all();
        r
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
    for n in [&first, &a, &b] {
        n.reached(Upon::Asked(1));
    }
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
    a.until(|l| l.asked.iter().any(|(m, _, _)| *m == "head"));
    let receipts = a.asked("receipt");
    assert_eq!((receipts.len(), a.asked("head").len(), a.order().first().copied()), (2, 1, Some("receipt")), "the head watched at every node, the receipt asked again once one passed the broadcast's");
    let passed = a.asked("head").into_iter().chain(b.asked("head")).map(|(_, t)| t).min().expect("a head asked");
    assert!(receipts[1].1 > passed, "the receipt asked again only after a head passed the broadcast's");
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

fn asked_once_a_beat(run: usize, clock: &[&Node], other: &Node, out_at: Option<usize>) {
    for n in clock.iter().copied().chain([other]) {
        assert_eq!(n.overlapped(), 0, "run {run}: {} never asked again while its question is out", n.0.name);
        let beats = n.beats();
        assert!(beats.windows(2).all(|w| w[0] > w[1]), "run {run}: {} asked at most once a beat: {beats:?}", n.0.name);
    }
    let beats = clock[0].beats();
    assert!(clock.iter().all(|n| n.beats() == beats), "run {run}: the nodes that answer within the beat are asked at every beat");
    let theirs = other.beats();
    assert_eq!(theirs.first(), beats.first(), "run {run}: {} asked at the first beat with the others", other.0.name);
    assert!(theirs.iter().all(|b| beats.contains(b)), "run {run}: {} asked only at the beats: {theirs:?} of {beats:?}", other.0.name);
    if let Some(k) = out_at {
        assert!(beats.get(k).is_some_and(|b| !theirs.contains(b)), "run {run}: {} not asked at the beat its question was out: {theirs:?} of {beats:?}", other.0.name);
    }
    if beats.len() >= out_at.unwrap_or(0) + 3 {
        assert!(theirs.len() >= 2, "run {run}: {} asked again once its answer is in: {theirs:?} of {beats:?}", other.0.name);
    }
}

#[test]
fn the_answer_at_the_deadline_does_not_hang_on_which_node_answered_first() {
    let wait = Duration::from_millis(500);
    let beat = [Duration::from_millis(100)];
    for run in 0..10 {
        let none = Node::new("none", vec![Act::Null], vec![]);
        let has = Node::new("has", vec![Act::Upon(Some(0x11))], vec![]).upon(&none, Upon::Asked(2));
        let got = confirm_each(&mut [&mut has.clone(), &mut none.clone()], &[8; 32], wait, &beat);
        assert_eq!(got, split(&["has"], &["none"]), "run {run}: a sender whose receipt came after the not-yet, past the beat, is told both by name");
        asked_once_a_beat(run, &[&none], &has, Some(1));
        let has = Node::new("has", vec![Act::Block(0x11)], vec![]);
        let none = Node::new("none", vec![Act::Upon(None)], vec![]).upon(&has, Upon::Answered(1));
        let got = confirm_each(&mut [&mut has.clone(), &mut none.clone()], &[8; 32], wait, &beat);
        assert_eq!(got, split(&["has"], &["none"]), "run {run}: a sender whose receipt came before the not-yet is told the same");
        asked_once_a_beat(run, &[&none], &has, None);
    }
}

#[test]
fn a_late_receipt_beside_two_quick_not_yets_is_named_at_the_deadline() {
    let wait = Duration::from_millis(500);
    let beat = [Duration::from_millis(100)];
    for run in 0..10 {
        let (b, c) = (Node::new("b", vec![Act::Null], vec![]), Node::new("c", vec![Act::Null], vec![]));
        let has = Node::new("has", vec![Act::Upon(Some(0x11))], vec![]).upon(&b, Upon::Asked(2));
        let got = confirm_each(&mut [&mut has.clone(), &mut b.clone(), &mut c.clone()], &[9; 32], wait, &beat);
        assert_eq!(got, split(&["has"], &["b", "c"]), "run {run}: the receipt that came after the beat closed is kept");
        asked_once_a_beat(run, &[&b, &c], &has, Some(1));
    }
}
