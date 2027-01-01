mod common;

use common::ground::{Ask, Ground, Say, BLOCK_SECS, CHAIN};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::future::Future;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use zikaron::cryptox::{address_of_privkey, sign_digest};
use zikaron::hexfmt::encode;
use zikaron::json::{canon_bytes, Value};
use zikaron_anchor::node::{self as theirs, Endpoint, NodeAddr};
use zikaron_anchor::revoke::Sites;
use zikaron_anchor::{action, endpoints, patience, rpc, wire};
use zikaron_ledger::{book, face};
use zikaron_web::chain::{Known, Lane, Look, Missed, Read};
use zikaron_web::deploy::{ROWS, Row};
use zikaron_web::reads::Reads;
use zikaron_web::site::Site;
use zikaron_webread::{Came, Request};

type Address = [u8; 20];

const ROOT: [u8; 32] = [0x31; 32];
const NEXT: [u8; 32] = [0x32; 32];
const OTHER: [u8; 32] = [0x33; 32];
const SITE: [u8; 32] = [0x34; 32];

static WORLDS: Mutex<BTreeMap<String, (Ground, usize)>> = Mutex::new(BTreeMap::new());

struct Stand {
    url: String,
    ground: Ground,
    node: usize,
}

impl Stand {
    fn waits(&self) {
        if LATE_ONES.lock().expect("late").contains(&self.url) {
            std::thread::sleep(LATE);
        }
    }

    fn says(&self, method: &str, params: &Value) -> Result<wire::W, rpc::Trouble> {
        match self.ground.says(self.node, method, params) {
            Say::Ok(v) => Ok(wire::parse(v.as_bytes()).expect("json")),
            Say::Err(code, m) => Err(rpc::Trouble::Node(format!(r#"{{"code":{code},"message":"{m}"}}"#))),
            Say::Cut => Err(rpc::Trouble::Transport(rpc::Broke::Said("refused".into()))),
        }
    }
}

impl rpc::Endpoint for Stand {
    fn call(&mut self, method: &str, params: &Value) -> Result<wire::W, rpc::Trouble> {
        self.waits();
        self.says(method, params)
    }
    fn call_within(&mut self, method: &str, params: &Value, _: Duration) -> Result<wire::W, rpc::Trouble> {
        self.call(method, params)
    }
    fn call_batch(&mut self, asks: &[rpc::Ask<'_>]) -> Option<Result<rpc::Batched, rpc::Trouble>> {
        self.waits();
        Some(Ok(asks.iter().map(|(m, p)| Some(self.says(m, p))).collect()))
    }
    fn another(&self) -> Option<Box<dyn rpc::Endpoint + Send>> {
        stand(&self.url)
    }
    fn name(&self) -> String {
        zikaron_net::sayable(&self.url)
    }
    fn place(&self) -> String {
        endpoints::place_of(&self.url)
    }
}

fn stand(url: &str) -> Option<Box<dyn rpc::Endpoint + Send>> {
    let (ground, node) = WORLDS.lock().expect("worlds").get(url).cloned()?;
    Some(Box::new(Stand { url: url.into(), ground, node }))
}

fn opened() {
    static OPENED: OnceLock<()> = OnceLock::new();
    OPENED.get_or_init(|| {
        patience::set_waits(Some(Duration::ZERO));
        assert!(theirs::open_nodes_with(Arc::new(stand)));
    });
}

struct Nodes {
    ground: Ground,
    nodes: Vec<String>,
    index: Option<String>,
    late: Option<usize>,
}

const LATE: Duration = Duration::from_millis(400);

static LATE_ONES: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

impl Nodes {
    fn of(ground: &Ground, nodes: usize, index: bool) -> Nodes {
        static NEXT_WORLD: AtomicUsize = AtomicUsize::new(0);
        let id = NEXT_WORLD.fetch_add(1, Ordering::SeqCst);
        let all: Vec<String> = (0..=nodes).map(|i| format!("https://w{id}-{i}.test/")).collect();
        for (i, u) in all.iter().enumerate() {
            WORLDS.lock().expect("worlds").insert(u.clone(), (ground.clone(), i));
        }
        Nodes { ground: ground.clone(), nodes: all[..nodes].to_vec(), index: index.then(|| all[nodes].clone()), late: None }
    }

    fn last(self, late: usize) -> Nodes {
        LATE_ONES.lock().expect("late").insert(self.nodes[late].clone());
        Nodes { late: Some(late), ..self }
    }

    fn eps(&self) -> Vec<Endpoint> {
        self.nodes.iter().map(|u| Endpoint::at(CHAIN, NodeAddr::new(u.clone()))).collect()
    }

    fn desk<T>(&self, read: impl FnOnce() -> T) -> T {
        opened();
        let _action = action::open(None);
        endpoints::set_grace(Some(Duration::from_secs(20)));
        action::read_logs_at(action::LogIndexes { nodes: self.index.iter().map(|u| (CHAIN, u.clone())).collect(), seeded: Vec::new(), open: Arc::new(stand) });
        read()
    }

    fn page<T: 'static, F: Future<Output = Result<T, Missed>> + 'static>(&self, work: impl FnOnce(Look) -> F) -> (Result<T, Missed>, Read) {
        let site = Site { chain: CHAIN, chain_name: "x".into(), nodes: self.nodes.clone(), indexes: self.index.iter().cloned().collect(), app: None, quick: false };
        let lane = Lane::of(&site, Known::default()).expect("a row");
        let mut reads: Reads<(Result<T, Missed>, Read)> = Reads::default();
        reads.start(None, |asker| {
            let look = Look::new(asker, lane);
            let work = work(look.clone());
            async move {
                let got = work.await;
                let read = look.read(got.as_ref().err());
                (got, read)
            }
        });
        let mut now = 1_000;
        let mut out: VecDeque<Request> = VecDeque::new();
        let mut beat = reads.beat(now, None);
        for _ in 0..1_000_000 {
            out.extend(std::mem::take(&mut beat.ask));
            out.retain(|r| !beat.drop.contains(&r.ticket));
            if let Some(done) = beat.done.pop() {
                return done;
            }
            let node_of = |r: &Request| WORLDS.lock().expect("worlds")[&r.url].1;
            let next = out.iter().position(|r| Some(node_of(r)) != self.late).unwrap_or(0);
            beat = match out.remove(next) {
                Some(r) => {
                    let node = WORLDS.lock().expect("worlds")[&r.url].1;
                    let came: Came = self.ground.came(node, &r.method, &r.params, r.ticket);
                    reads.beat(now, Some((r.ticket, came)))
                }
                None => {
                    now = beat.wake_ms.expect("something to wait for").max(now);
                    reads.beat(now, None)
                }
            };
        }
        panic!("it never ends")
    }
}

struct Pen {
    key: [u8; 32],
    items: Vec<Vec<u8>>,
}

fn address(key: &[u8; 32]) -> Address {
    address_of_privkey(key).expect("a key")
}

impl Pen {
    fn begins() -> Pen {
        let mut p = Pen { key: ROOT, items: Vec::new() };
        let e = p.sealed("genesis", 0, None, book::genesis_body("s", None));
        p.items.push(e);
        p
    }

    fn sealed(&self, entry_type: &str, seq: u64, prev: Option<&str>, body: Value) -> Vec<u8> {
        let made = book::seal::<()>(book::Law::Two, &encode(&address(&self.key)), entry_type, seq, prev, body, |pre, d| {
            let (_, digest) = zikaron::entry::presig_and_digest(pre, d);
            let (r, s, v) = sign_digest(&self.key, &digest).ok_or(())?;
            Ok(encode(&[&r[..], &s[..], &[v]].concat()))
        });
        match made {
            book::Sealed::Done(e) => e.bytes,
            _ => panic!("sealed"),
        }
    }

    fn writes(&mut self, entry_type: &str, body: Value) -> Vec<u8> {
        let (seq, prev) = book::tip(&encode(&address(&ROOT)), &self.items).expect("a tip");
        let e = self.sealed(entry_type, seq, Some(&prev), body);
        self.items.push(e.clone());
        e
    }

    fn face(&mut self, of: impl FnOnce(&face::Writer) -> Result<Value, face::Unwritten>) -> Vec<u8> {
        let body = of(&face::Writer::of(&self.items).expect("a root")).expect("a body");
        self.writes(face::ENTRY_TYPE, body)
    }

    fn passes_to(&mut self, next: [u8; 32]) -> Vec<u8> {
        let e = self.writes("succession", Value::Obj(vec![("effective".into(), Value::Int(0)), ("kind".into(), Value::Str("handover".into())), ("statement_md".into(), Value::Str(String::new())), ("to".into(), Value::Str(encode(&address(&next))))]));
        self.key = next;
        e
    }
}

fn links(ground: &Ground) -> Pen {
    let mut p = Pen::begins();
    ground.anchors(&ROOT, &p.items[0], false);
    let sig = zikaron_face::consent::sign(&SITE, &encode(&address(&ROOT)), &encode(&address(&SITE)), "nedavah").expect("signed");
    let home = p.face(|w| w.home(CHAIN));
    let account = p.face(|w| w.account("youtube", "a channel", None));
    let bind = p.face(|w| w.key(&address(&SITE), "nedavah", &sig, None));
    for e in [home, account, bind] {
        ground.anchors(&ROOT, &e, true);
    }
    ground.passes(BLOCK_SECS * 3);
    p
}

fn text(v: &Value) -> String {
    String::from_utf8(canon_bytes(v)).expect("text")
}

struct Seen {
    faces: Result<face::Table, bool>,
    missing: Result<Vec<String>, bool>,
    read: Read,
}

struct Desk {
    pile: Vec<Vec<u8>>,
}

impl zikaron_send::Facts for Desk {
    fn known(&self) -> zikaron_anchor::scan::Known {
        Default::default()
    }
    fn add(&self, _: &[(Vec<u64>, zikaron_anchor::scan::Sightings)], _: &[u64]) {}
}

impl zikaron_send::gate::Held for Desk {
    type Fail = zikaron_send::Trouble;
    fn pile(&self) -> Result<Vec<Vec<u8>>, Self::Fail> {
        Ok(self.pile.clone())
    }
    fn behind(&self, lacks: &[String]) -> Self::Fail {
        zikaron_send::Trouble::text(zikaron_send::Code::ContentShape, lacks.join(" "))
    }
    fn unread(&self, f: Self::Fail) -> Self::Fail {
        f
    }
}

fn row() -> Row {
    ROWS[0]
}

fn alike(form: &str, at: &Nodes, own: &[u8; 32], pile: &[Vec<u8>]) -> Seen {
    let (root, own) = (address(&ROOT), address(own));
    let desk = at.desk(|| {
        let lane = zikaron_send::face::Lane { chain: CHAIN, registry: row().registry_at(), from_block: row().from_block, sites: Sites::table(CHAIN) };
        zikaron_send::face::input(&at.eps(), &root, &[lane], pile, &zikaron_send::Bare)
    });
    let given = pile.to_vec();
    let (page, read) = at.page(move |look| async move { look.faces(&root, &given).await });
    let faces = match (desk, page) {
        (Ok(d), Ok(p)) => {
            assert_eq!(text(&p.input), text(&d.input), "{form}: what the table is read from");
            assert_eq!((text(&p.table.value), p.moment, vec![(CHAIN, p.end)]), (text(&d.table.value), d.moment, d.ends), "{form}: the table");
            Ok(p.table)
        }
        (Err(d), Err(p)) => {
            assert_eq!(p.apart, ["differ", "no records at"].iter().any(|w| d.said().contains(w)), "{form}: {} and {}", d.said(), p.why);
            Err(p.apart)
        }
        (d, p) => panic!("{form}: the desktop read {:?} and the page {:?}", d.map(|d| text(&d.input)), p.map(|p| text(&p.input))),
    };
    let ask = |pile: &[Vec<u8>]| (zikaron_send::gate::Ask { root: Default::default(), lanes: vec![zikaron_send::gate::Lane { chain: CHAIN, registry: row().registry_at(), from_block: row().from_block, eps: at.eps(), sites: Sites::table(CHAIN) }], own: Some(encode(&own)) }, Desk { pile: pile.to_vec() });
    let desk = at.desk(|| {
        let (a, end) = ask(pile);
        zikaron_send::gate::read(&a, &end)
    });
    let given = pile.to_vec();
    let (page, _) = at.page(move |look| async move { look.ledger(&given, &own).await });
    let missing = match (desk, page) {
        (Ok(d), Ok(p)) => {
            assert_eq!(p.missing, d.missing, "{form}: which records are not here");
            assert_eq!(p.first.keys().cloned().collect::<Vec<_>>(), d.anchored, "{form}: which are on the chain");
            for (id, (_, tx)) in &d.earliest {
                assert_eq!(p.first[&zikaron_web::chain::bare(id)].tx, *tx, "{form}: where each first stands");
            }
            let basis = canon_bytes(p.fragment.member("basis").expect("a basis"));
            let Ok(zikaron_send::agree::Scan::Basis(a)) = at.desk(|| zikaron_send::agree::scan(&at.eps(), &basis, &zikaron_send::Bare)) else { panic!("{form}: a scan") };
            assert_eq!(text(p.fragment.member("anchors").expect("anchors")), text(a.fragment.member("anchors").expect("anchors")), "{form}: each record of the chain");
            Ok(p.missing)
        }
        (Err(_), Err(p)) => Err(p.apart),
        (d, p) => panic!("{form}: the desktop read {:?} and the page {:?}", d.map(|d| d.missing), p.map(|p| p.missing)),
    };
    Seen { faces, missing, read }
}

fn bound(t: &face::Table) -> usize {
    t.faces.iter().filter(|r| r.bound).count()
}

#[test]
fn an_identity_is_read_as_the_desktop_reads_it() {
    let g = Ground::default();
    let fresh = Pen::begins();
    let at = Nodes::of(&g, 2, false);
    let s = alike("nothing on the chain", &at, &ROOT, &fresh.items);
    assert_eq!((s.faces.as_ref().map(|t| (t.home, bound(t))), s.missing), (Ok((None, 0)), Ok(vec![])));
    let s = alike("no ledger here", &at, &ROOT, &[]);
    assert_eq!(s.missing, Ok(vec![]));

    let g = Ground::default();
    let mut p = links(&g);
    g.anchors(&OTHER, b"another's", false);
    for (nodes, index) in [(2, false), (2, true), (3, true), (1, false)] {
        let at = Nodes::of(&g, nodes, index);
        let s = alike(&format!("a home and two links, {nodes} nodes, index {index}"), &at, &ROOT, &p.items);
        assert_eq!((s.faces.as_ref().map(|t| (t.home, bound(t))), s.missing, s.read.state), (Ok((Some(CHAIN), 2)), Ok(vec![]), if nodes == 1 { "single" } else { "agreed" }));
    }
    let at = Nodes::of(&g, 2, true);
    let s = alike("a ledger that lacks the last two", &at, &ROOT, &p.items[..2]);
    assert_eq!((s.missing.map(|m| m.len()), s.faces.map(|t| bound(&t))), (Ok(2), Ok(2)), "victim: one told his older copy is whole");
    let s = alike("the words alone", &at, &ROOT, &[]);
    assert_eq!(s.missing.map(|m| m.len()), Ok(4));

    let bind = encode(&book::entry_id(&p.items[2]));
    let off = p.face(|w| w.release(&zikaron::hexfmt::decode(&bind).and_then(|b| b.try_into().ok()).expect("an id"), None));
    g.anchors(&ROOT, &off, true);
    let bare = p.face(|w| w.account("x", "not carried", None));
    g.anchors(&ROOT, &bare, false);
    g.passes(BLOCK_SECS * 2);
    let s = alike("one taken off, one not carried", &Nodes::of(&g, 2, true), &ROOT, &p.items);
    assert_eq!(s.faces.map(|t| bound(&t)), Ok(2));
    let s = alike("the same without its bytes", &Nodes::of(&g, 2, false), &ROOT, &p.items[..5]);
    assert_eq!((s.faces.map(|t| bound(&t)), s.missing.map(|m| m.len())), (Ok(1), Ok(1)), "an entry whose bytes neither the ledger nor the transaction has is no link");
}

#[test]
fn a_key_handed_on_is_followed_as_the_desktop_follows_it() {
    let g = Ground::default();
    let mut p = links(&g);
    let old = p.items.clone();
    let hand = p.passes_to(NEXT);
    g.anchors(&ROOT, &hand, false);
    g.hands_over(&ROOT, &NEXT);
    let after = p.face(|w| w.account("web", "creator.example", None));
    g.anchors(&NEXT, &after, true);
    g.passes(BLOCK_SECS * 2);
    let at = Nodes::of(&g, 2, true);
    let s = alike("the whole ledger", &at, &NEXT, &p.items);
    assert_eq!((s.faces.as_ref().map(|t| (t.office.clone(), bound(t))), s.missing), (Ok((encode(&address(&NEXT)), 3)), Ok(vec![])));
    let s = alike("a copy older than the change of key", &at, &ROOT, &old);
    assert!(s.missing.is_ok_and(|m| !m.is_empty()), "victim: one whose old copy writes on under a key no longer in office");
    alike("a copy with the change and nothing after", &at, &NEXT, &p.items[..old.len() + 1]);
}

fn historical(a: &Ask) -> bool {
    ["eth_getCode", "eth_getProof"].contains(&a.method) && a.params.as_arr().and_then(|p| p.get(1)).and_then(Value::as_str) != Some("latest") && a.params.as_arr().and_then(|p| p.first()).and_then(Value::as_str).is_some_and(|w| ROWS.iter().all(|r| ![r.registry, r.revocations, r.book].iter().any(|c| c.eq_ignore_ascii_case(w))))
}

fn other_hashes(said: &Say) -> Say {
    let Say::Ok(v) = said else { return said.clone() };
    const END: &str = r#""],"transactionHash""#;
    let mut parts: Vec<String> = v.split(END).map(str::to_string).collect();
    let last = parts.len() - 1;
    for p in &mut parts[..last] {
        let digit = if p.pop() == Some('5') { '6' } else { '5' };
        p.push(digit);
    }
    Say::Ok(parts.join(END))
}

#[test]
fn nodes_that_fail_lie_or_forget_end_as_on_the_desktop() {
    let gone = |a: &Ask| historical(a).then(|| Say::Err(-32000, "missing trie node".into()));
    type Bend = Box<dyn Fn(&Ask) -> Option<Say> + Send>;
    let changed = |a: &Ask, from: &str, to: &str| match a.said {
        Say::Ok(v) => Some(Say::Ok(v.replace(from, to))),
        _ => None,
    };
    let strange = r#"[{"address":"0x36ea8a857a5fe813429d4d9947000c644a88809a","blockHash":"0x11","blockNumber":"0x1943fd0","data":"0x01","logIndex":"0x0","topics":[],"transactionHash":"0x11","transactionIndex":"0x0"},"#;
    let another_time = move |a: &Ask| (a.node == 2 && a.method == "eth_getBlockByNumber" && a.params.as_arr().and_then(|p| p.first()).and_then(Value::as_str) != Some("latest")).then(|| changed(a, r#""timestamp":"0x6"#, r#""timestamp":"0x5"#))?;
    let cases: Vec<(&str, usize, Bend, &str)> = vec![
        ("one node down", 2, Box::new(|a: &Ask| (a.node == 1).then_some(Say::Cut)), "single"),
        ("all down", 2, Box::new(|_: &Ask| Some(Say::Cut)), "down"),
        ("one node without its logs", 2, Box::new(|a: &Ask| (a.node == 1 && a.method == "eth_getLogs").then(|| Say::Ok("[]".into()))), "disagree"),
        ("one of three without its logs", 3, Box::new(|a: &Ask| (a.node == 1 && a.method == "eth_getLogs").then(|| Say::Ok("[]".into()))), "agreed"),
        ("no node keeps old states", 2, Box::new(gone), "agreed"),
        ("one node keeps old states", 2, Box::new(move |a: &Ask| gone(a).filter(|_| a.node == 0)), "agreed"),
        ("one node keeps old states and one of three is down", 3, Box::new(move |a: &Ask| gone(a).filter(|_| a.node == 0).or((a.node == 2).then_some(Say::Cut))), "agreed"),
        ("a receipt that failed", 2, Box::new(move |a: &Ask| (a.method == "eth_getTransactionReceipt").then(|| changed(a, r#""status":"0x1""#, r#""status":"0x0""#))?), "agreed"),
        ("a transaction that is not itself", 2, Box::new(move |a: &Ask| (a.method == "eth_getTransactionByHash").then(|| changed(a, r#""input":"0xeecdf927"#, r#""input":"0xeecdf928"#))?), "down"),
        ("logs of no shape beside", 2, Box::new(move |a: &Ask| (a.method == "eth_getLogs" && *a.said != Say::Ok("[]".into())).then(|| match a.said { Say::Ok(v) => Say::Ok(v.replacen('[', strange, 1)), other => other.clone() })), "agreed"),
        ("no logs at all", 2, Box::new(|a: &Ask| (a.method == "eth_getLogs").then(|| Say::Err(-32601, "method not found".into()))), "down"),
        ("logs that name what their transaction does not carry", 2, Box::new(move |a: &Ask| (a.method == "eth_getLogs").then(|| other_hashes(a.said))), "agreed"),
        ("the transactions are forgotten", 2, Box::new(|a: &Ask| (a.method == "eth_getTransactionByHash").then(|| Say::Ok("null".into()))), "agreed"),
    ];
    let bare_word = |a: &Ask| (a.method == "eth_getProof").then(|| Say::Err(-32601, "method not found".into()));
    let ordered: Vec<(&str, usize, Bend, &str, Option<usize>)> = vec![
        ("one of three says another time, last", 3, Box::new(another_time), "agreed", Some(2)),
        ("one of three says another time, before an honest one", 3, Box::new(another_time), "disagree", Some(1)),
        ("one node keeps old states and proves none", 2, Box::new(move |a: &Ask| bare_word(a).or_else(|| gone(a).filter(|_| a.node == 0))), "disagree", None),
        ("one of three keeps old states and proves none", 3, Box::new(move |a: &Ask| bare_word(a).or_else(|| gone(a).filter(|_| a.node != 1))), "agreed", Some(1)),
        ("one of three keeps old states, one is down, and none proves", 3, Box::new(move |a: &Ask| bare_word(a).or_else(|| gone(a).filter(|_| a.node == 0)).or((a.node == 2).then_some(Say::Cut))), "disagree", None),
    ];
    for (form, nodes, bend, state, late) in cases.into_iter().map(|(f, n, b, s)| (f, n, b, s, None)).chain(ordered) {
        let g = Ground::default();
        let p = links(&g);
        g.bend(bend);
        let at = Nodes::of(&g, nodes, false);
        let at = match late {
            Some(n) => at.last(n),
            None => at,
        };
        let s = alike(form, &at, &ROOT, &p.items[..3]);
        assert_eq!(s.read.state, state, "{form}");
        let stopped = ["down", "disagree"].contains(&state);
        assert_eq!((s.faces.is_err(), s.missing.is_err()), (stopped, stopped && !form.contains("before an honest one")), "{form}");
    }
    let g = Ground::default();
    let p = links(&g);
    g.code_of(&encode(&address(&ROOT)), Some(&[1]));
    g.bend(|a| (a.method == "eth_getProof").then(|| Say::Err(-32601, "method not found".into())));
    let s = alike("the writer is a contract", &Nodes::of(&g, 2, false), &ROOT, &p.items);
    assert_eq!(s.faces.map(|t| (t.home, bound(&t))), Ok((None, 0)), "what a contract sent proves no key");
    let g = Ground::default();
    let mut p = links(&g);
    let stolen = p.face(|w| w.account("web", "stolen", None));
    g.anchors(&OTHER, &stolen, true);
    g.says_it_was(&ROOT);
    g.passes(BLOCK_SECS * 2);
    let s = alike("a log that says another sender than its transaction's", &Nodes::of(&g, 2, false), &ROOT, &p.items);
    assert_eq!(s.faces.map(|t| bound(&t)), Ok(2), "victim: one in whose name a stranger links");
    let g = Ground::default();
    let p = links(&g);
    g.code_of(row().book, Some(&[1]));
    assert!(alike_faces_fail(&g, &p), "a book that is not the one pinned gives no table");
}

fn alike_faces_fail(g: &Ground, p: &Pen) -> bool {
    let at = Nodes::of(g, 2, false);
    let root = address(&ROOT);
    let desk = at.desk(|| {
        let lane = zikaron_send::face::Lane { chain: CHAIN, registry: row().registry_at(), from_block: row().from_block, sites: Sites::table(CHAIN) };
        zikaron_send::face::input(&at.eps(), &root, &[lane], &p.items, &zikaron_send::Bare)
    });
    let given = p.items.clone();
    let (page, _) = at.page(move |look| async move { look.faces(&root, &given).await });
    desk.is_err() && page.is_err()
}

#[test]
fn a_transaction_is_signed_and_filled_as_the_desktop_does() {
    use zikaron_anchor::send as desk;
    let entry = b"an entry";
    let hashes: Vec<[u8; 32]> = (0u8..3).map(|i| [i; 32]).collect();
    assert_eq!(zikaron_web::pay::carried_calldata(entry), desk::carried_calldata(entry));
    for n in [1, 2, 3] {
        assert_eq!(zikaron_web::pay::registry_calldata(&hashes[..n]), desk::registry_calldata(&hashes[..n]));
    }
    for (nonce, value, data) in [(0u64, 0u128, Vec::new()), (1, 0, vec![0u8]), (300, 1, entry.to_vec()), (u64::MAX - 1, u128::MAX, vec![7; 400])] {
        let ours = zikaron_webread::send::Unsigned { chain_id: CHAIN, nonce, max_priority_fee: 1, max_fee: 3_000_000_000, gas: 60_000, to: [5; 20], value, data: data.clone() };
        let same = desk::Unsigned { chain_id: CHAIN, nonce, max_priority_fee: 1, max_fee: 3_000_000_000, gas: 60_000, to: [5; 20], value, data };
        for key in [ROOT, NEXT, OTHER] {
            assert_eq!(zikaron_web::pay::signed(&ours, &key), same.sign(&key), "victim: one whose transaction no node takes");
        }
    }
    for wei in [0u128, 1, 999, 1_234_567_890, 302_000_000_000_000, 1_000_000_000_000_000_000, 1_234_500_000_000_000_001] {
        assert_eq!((zikaron_web::pay::at_most(wei), zikaron_web::pay::at_least(wei)), (format!("{} ETH", app::shown::words::eth_cap(wei)), format!("{} ETH", app::shown::words::eth_held(wei))));
    }
}

#[test]
fn the_contracts_and_their_code_are_the_desktops() {
    for r in ROWS {
        let s = Sites::table(r.chain);
        assert_eq!((Some(r.book_at()), r.book_from), (s.book, s.book_from), "{}", r.name);
        assert_eq!((r.registries(), r.revocations_from), (s.registries(&[r.registry_at()]), s.revocations_from), "{}", r.name);
        for (at, from) in r.deployed() {
            assert_eq!(zikaron_anchor::deploy::deployed_at(r.chain, &at), Some(from), "{}", r.name);
        }
    }
    assert_eq!((zikaron_web::deploy::REGISTRY_CODE, zikaron_web::deploy::BOOK_CODE, zikaron_web::deploy::REVOCATIONS_CODE), (zikaron_anchor::deploy::CODE_HASH, zikaron_anchor::book::CODE_HASH, zikaron_anchor::revoke::CODE_HASH));
}

use app::checkx::{Form, Hops};
use common::{fast, Page, NOW, PASSWORD};
use zikaron_ledger::{container, grantfile, pack};
use zikaron_web::verify::{self, Given};

fn granted(pen: &mut Pen, window: Option<(u64, u64)>, member: bool) -> Vec<u8> {
    let s = |x: String| Value::Str(x);
    let mut body = vec![("grantee".to_string(), s(encode(&address(&OTHER)))), ("terms".into(), s(format!("0x{}", "71".repeat(32)))), ("work".into(), s(format!("0x{}", "72".repeat(32))))];
    if let Some((from, to)) = window {
        body.push(("window".into(), Value::Obj(vec![("from".into(), Value::Int(from)), ("to".into(), Value::Int(to))])));
    }
    if member {
        body.push(("revocation".into(), Value::Obj(vec![("at".into(), s(row().revocations.to_ascii_lowercase())), ("chain".into(), Value::Int(CHAIN))])));
    }
    pen.writes("grant", Value::Obj(body))
}

fn packed(pen: &Pen, hop: &[u8]) -> Vec<u8> {
    let code = zikaron_kit::v2::doc::badge_encode(&[hop.to_vec()]).expect("a code");
    let parts = grantfile::Parts { hops: vec![hop.to_vec()], ledger: pen.items.clone(), root: Some(encode(&address(&ROOT))), code, ..Default::default() };
    grantfile::lay(parts).unwrap_or_else(|e| panic!("{e:?}")).0
}

fn checked_alike(form: &str, at: &Nodes, g: &Given) -> (&'static str, Read) {
    let given = g.clone();
    let (page, read) = at.page(move |look| async move { verify::read_grant(&look, &given).await });
    let file = g.file.as_ref().map(|(n, o)| (n.into(), app::grantfilex::Opened { hops: o.hops.clone(), ledger: o.ledger.clone(), terms: Vec::new(), publish: None, root: o.root.clone(), contents: Vec::new(), kit_id: o.kit_id.clone(), files: o.files }));
    let hops = Hops { form: if file.is_some() { Form::GrantFile } else { Form::Payload }, hops: g.hops.clone(), file };
    let ground = app::auditx::Ground { chain: CHAIN, registry: app::key::Address(row().registry_at()), from_block: row().from_block, to_block: 0, senders: Vec::new(), earlier: Vec::new(), sites: Sites::table(CHAIN) };
    let desk = at.desk(|| app::checkx::run_whole(hops, Default::default(), at.eps(), Ok(ground), None, Some(CHAIN)));
    match page {
        Ok(r) => {
            let v = verify::judge(g, Some(&r));
            assert_eq!(text(&v), text(&desk.judged.value), "{form}: every light, the basis it stands on and the verdict");
            assert_eq!((desk.now, desk.basis.as_ref().map(|b| b.single_source)), (Some(r.now), Ok(read.state == "single")), "{form}");
            (verify::said_of(g, r.now, &v), read)
        }
        Err(_) => {
            assert!(desk.basis.is_err(), "{form}: the desktop read {:?}", desk.basis);
            ("unread", read)
        }
    }
}

#[test]
fn a_grant_is_judged_as_the_desktop_judges_it() {
    let long = Some((NOW - 1_000_000, NOW + 100_000_000));
    for (form, window, member, revoke, want) in [
        ("in force", long, true, false, "live"),
        ("in force and of no end", None, true, false, "live"),
        ("its days are over", Some((1, 2)), true, false, "expired"),
        ("its days have not begun", Some((NOW + 90_000_000, NOW + 100_000_000)), true, false, "undecided"),
        ("withdrawn", long, true, true, "revoked"),
        ("of the older kind, in force", long, false, false, "live"),
        ("of the older kind, withdrawn", long, false, true, "revoked"),
    ] {
        let g = Ground::default();
        let mut p = links(&g);
        let hop = granted(&mut p, window, member);
        g.anchors(&ROOT, &hop, false);
        let id = book::entry_id(&hop);
        if revoke {
            let e = p.writes("revocation", Value::Obj(vec![("grant".into(), Value::Str(encode(&id)))]));
            match member {
                true => g.revokes(&ROOT, &e, &id),
                false => g.anchors(&ROOT, &e, false),
            }
        }
        g.passes(BLOCK_SECS * 2);
        let file = Given::of_file("a.zkgrant", &packed(&p, &hop)).expect("a grant file");
        for nodes in [2, 1] {
            let (said, read) = checked_alike(form, &Nodes::of(&g, nodes, false), &file);
            assert_eq!((said, read.state), (want, if nodes == 1 { "single" } else { "agreed" }), "{form}");
        }
        let code = Given::of_code(&zikaron_kit::v2::doc::badge_encode(&[hop.clone()]).expect("a code")).expect("reads");
        let (said, _) = checked_alike(form, &Nodes::of(&g, 2, false), &code);
        assert_eq!(said, if member && ["revoked", "expired"].contains(&want) { want } else if want == "expired" { "expired" } else { "undecided" }, "{form}: the code alone");
        g.bend(|_| Some(Say::Cut));
        assert_eq!(checked_alike(form, &Nodes::of(&g, 2, false), &file).0, "unread", "victim: one told a grant is in force that no one could look up");
        g.bend(|a| (a.node == 1 && a.method == "eth_getLogs").then(|| Say::Ok("[]".into())));
        let (said, read) = checked_alike(form, &Nodes::of(&g, 2, false), &file);
        assert_eq!((said, read.state), ("unread", "disagree"), "{form}");
    }
}

#[test]
fn a_grant_not_on_the_chain_or_of_a_ledger_left_behind_is_no_more_in_force_here_than_there() {
    let g = Ground::default();
    let mut p = links(&g);
    let hop = granted(&mut p, None, true);
    let file = Given::of_file("a.zkgrant", &packed(&p, &hop)).expect("a grant file");
    assert_eq!(checked_alike("not on the chain", &Nodes::of(&g, 2, false), &file).0, "undecided");
    let g = Ground::default();
    let mut p = links(&g);
    let hop = granted(&mut p, None, true);
    g.anchors(&ROOT, &hop, false);
    g.revokes(&OTHER, b"a stranger's", &book::entry_id(&hop));
    g.passes(BLOCK_SECS * 2);
    let file = Given::of_file("a.zkgrant", &packed(&p, &hop)).expect("a grant file");
    assert_eq!(checked_alike("withdrawn by a stranger", &Nodes::of(&g, 2, false), &file).0, "live", "victim: one whose grant anyone at all takes back");
    g.says_it_was(&ROOT);
    assert_eq!(checked_alike("withdrawn by a stranger in the issuer's name", &Nodes::of(&g, 2, false), &file).0, "live");
    let g = Ground::default();
    let mut p = links(&g);
    let hop = granted(&mut p, None, false);
    g.anchors(&ROOT, &hop, false);
    let old = packed(&p, &hop);
    let hand = p.passes_to(NEXT);
    g.anchors(&ROOT, &hand, false);
    g.hands_over(&ROOT, &NEXT);
    g.passes(BLOCK_SECS * 2);
    let file = Given::of_file("a.zkgrant", &old).expect("a grant file");
    assert_eq!(checked_alike("a copy older than the change of key", &Nodes::of(&g, 2, false), &file).0, "undecided", "victim: one who relies on a ledger its owner has gone on from");
    let file = Given::of_file("a.zkgrant", &packed(&p, &hop)).expect("a grant file");
    assert_eq!(checked_alike("the whole ledger after it", &Nodes::of(&g, 2, false), &file).0, "live");
    let mut stranger = p.items.clone();
    stranger.retain(|b| book::check(b).is_ok_and(|e| e.seq != 1));
    let gap = Pen { key: ROOT, items: stranger };
    let file = Given::of_file("a.zkgrant", &packed(&gap, &hop)).expect("a grant file");
    assert_ne!(checked_alike("a ledger with an entry missing", &Nodes::of(&g, 2, false), &file).0, "live");
}

fn unpacked(at: &std::path::Path) -> (app::verifyx::KitFacts, Vec<Vec<u8>>, Vec<app::verifyx::RecordRow>) {
    let out = zikaron_glue::read::unpack(at).unwrap_or_else(|b| panic!("victim: one whose kit from a page the desktop does not open: {}", b.code()));
    let facts = app::verifyx::verify_kit_at(&out.dir);
    let (bytes, rejected) = app::verifyx::kit_entries(&out.dir).expect("entries");
    assert!(rejected.is_empty());
    let held = app::verifyx::originals_in_dir(&out.dir);
    let rows = app::verifyx::records(&bytes, &held, None);
    (facts, bytes, rows)
}

fn read_by_both(form: &str, at: &Nodes, kit: &[u8]) -> Vec<verify::Row> {
    let o = verify::opened(kit);
    assert!(o.wrong.is_empty(), "{form}: {:?}", o.wrong);
    let given = o.clone();
    let (page, _) = at.page(move |look| async move { verify::read_records(&look, &given).await });
    let fragment = page.expect("read");
    let basis = canon_bytes(fragment.member("basis").expect("a basis"));
    let ids: Vec<[u8; 32]> = o.entries.iter().map(|b| book::entry_id(b)).collect();
    let Ok(zikaron_send::agree::Scan::Basis(a)) = at.desk(|| zikaron_send::agree::scan(&at.eps(), &basis, &zikaron_send::Bare)) else { panic!("{form}: a scan") };
    let file = std::env::temp_dir().join(format!("zk-web-kit-{}-{}.zkit", std::process::id(), ids.len()));
    std::fs::write(&file, kit).expect("written");
    let (facts, bytes, _) = unpacked(&file);
    assert!(facts.ok, "{form}: {} {}", facts.verdict, facts.subject);
    let out = zikaron_glue::read::unpack(&file).unwrap_or_else(|_| panic!("opens"));
    let theirs = app::verifyx::records(&bytes, &app::verifyx::originals_in_dir(&out.dir), Some(&a.fragment));
    let _ = std::fs::remove_file(&file);
    let mine = verify::rows(&o, Some(&fragment));
    assert_eq!(mine.len(), theirs.len(), "{form}");
    for (m, t) in mine.iter().zip(&theirs) {
        assert_eq!((&m.record, Some(&m.name), m.original, m.chain, m.withdrawn), (&t.id, t.name.as_ref(), t.original == app::verifyx::Original::Match, t.chain, t.deleted.is_some()), "{form}");
    }
    mine
}

#[test]
fn a_kit_made_here_is_read_by_a_desktop_and_a_desktops_is_read_here() {
    let _one = fast();
    let mut p = Page::fresh();
    p.made();
    p.backed_up();
    let g = p.on_chain();
    g.fund(&p.text("zk", "identity"), common::ground::ETH);
    let work = b"the bytes of a picture".to_vec();
    p.open("record");
    p.pick("pick-file", "\u{753b} one.png", work.clone());
    p.act("RecordWork", r#"{"label":"  "}"#);
    p.open("record-send");
    p.act("SendBatch", "{}");
    p.open("record-kit");
    let mut kits = Vec::new();
    for bare in ["false", "true"] {
        p.act("ExportKit", &format!(r#"{{"bare":{bare}}}"#));
        kits.push(p.given.last().expect("a kit").1.clone());
        p.open("record-kit");
    }
    let at = Nodes::of(&g, 2, false);
    for (kit, original) in kits.iter().zip([true, false]) {
        let rows = read_by_both("made in a page", &at, kit);
        assert_eq!((rows.len(), rows[0].original, rows[0].name.as_str(), rows[0].chain.word()), (1, original, "\u{753b} one.png", "anchored"));
    }

    let backup = p.backed_up();
    let own = encode(&p.whose().office.current);
    zikaron_vault::keybox::lock();
    let machine = std::env::temp_dir().join(format!("zk-web-kits-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&machine);
    std::fs::create_dir_all(&machine).expect("a machine folder");
    app::places::set(app::places::Places { key_account: app::places::ACCOUNT.to_string(), machine_dir: Some(machine.clone()), user_home: None });
    let file = machine.join("a.zikaron");
    std::fs::write(&file, &backup).expect("written");
    app::keybox::set_pin(common::OTHER_PIN).expect("a passcode");
    app::backup::restore(&file, PASSWORD, app::backup::From::FirstRun).unwrap_or_else(|f| panic!("{f:?}"));
    let reg = app::register::read().expect("the register").expect("listed");
    let home = app::home::Home::open(&reg.rows[0].home(app::roles::Role::Author).expect("a home")).expect("opens");
    let original = machine.join("\u{753b} one.png");
    std::fs::write(&original, &work).expect("written");
    let pile = home.ledger().expect("a ledger").pile().expect("reads").items;
    let ask = zikaron_send::gate::Ask { root: Default::default(), lanes: vec![zikaron_send::gate::Lane { chain: CHAIN, registry: row().registry_at(), from_block: row().from_block, eps: at.eps(), sites: Sites::table(CHAIN) }], own: Some(own) };
    let pass = at.desk(|| zikaron_send::gate::pass(&ask, &Desk { pile: pile.clone() }, &zikaron_send::gate::Touches::All)).expect("not behind");
    let ids = pile.iter().filter_map(|b| book::check(b).ok()).filter(|e| e.kind == book::Kind::History).map(|e| e.id_hex()).collect();
    for (name, attached) in [("whole.zkit", vec![original.display().to_string()]), ("bare.zkit", Vec::new())] {
        let out = machine.join(name);
        app::kitx::export(&pass, &home, &app::kitx::Pick { from: None, to: None, ids: Vec::clone(&ids) }, &attached, "", &out, pack::Form::File).unwrap_or_else(|f| panic!("{f:?}"));
        let kit = std::fs::read(&out).expect("a kit");
        let rows = read_by_both(name, &at, &kit);
        assert_eq!((rows.len(), rows[0].original, rows[0].chain.word()), (1, !attached.is_empty(), "anchored"), "{name}");
        let same = |k: &[u8]| container::decode(k).expect("pairs").into_iter().filter(|(p, _)| p.starts_with("entries/") || p.starts_with("files/")).collect::<Vec<_>>();
        assert_eq!(same(&kit), same(&kits[usize::from(attached.is_empty())]), "{name}: the same entries and the same files, whichever made it");
        let mut q = Page::on(Default::default());
        q.now_ms = p.now_ms;
        q.chain = Some(g.clone());
        q.start("null", false);
        q.open("verify");
        q.pick("pick-kit", name, kit);
        q.act("VerifyWork", "{}");
        assert_eq!(q.state("verify"), "verify.good", "{:?}", q.page("verify"));
    }
    app::keybox::lock();
    let _ = std::fs::remove_dir_all(&machine);
}

#[test]
fn an_older_kit_with_a_folder_and_what_is_a_record_at_all_are_told_as_on_the_desktop() {
    let mut p = Pen::begins();
    let rows = vec![("a.txt".to_string(), encode(&zikaron::cryptox::sha256(b"a"))), ("b/c.txt".to_string(), encode(&zikaron::cryptox::sha256(b"c")))];
    let folder = zikaron_ledger::recording::dir_content(&rows).0;
    let old = |pen: &Pen, law, kind: &str, seq, prev: Option<&str>, body| match book::seal::<()>(law, &encode(&address(&pen.key)), kind, seq, prev, body, |pre, d| {
        let (_, digest) = zikaron::entry::presig_and_digest(pre, d);
        let (r, s, v) = sign_digest(&pen.key, &digest).ok_or(())?;
        Ok(encode(&[&r[..], &s[..], &[v]].concat()))
    }) {
        book::Sealed::Done(e) => e.bytes,
        _ => panic!("sealed"),
    };
    let first = old(&p, book::Law::One, "genesis", 0, None, book::genesis_body("old", None));
    let record = old(&p, book::Law::One, "history", 1, Some(&encode(&book::entry_id(&first))), zikaron_web::records::work_body(&folder, "a folder", None));
    p.items = vec![first, record];
    let files = vec![("set/a.txt".to_string(), b"a".to_vec()), ("set/b/c.txt".into(), b"c".to_vec())];
    let b = pack::Bundle { entries: p.items.clone(), files, contents: vec!["set".into()], ..Default::default() };
    let kit = pack::companion_bytes(&pack::companion_v1(&b).expect("an older kit")).unwrap_or_else(|t| panic!("{t:?}"));
    let file = std::env::temp_dir().join(format!("zk-web-old-{}.zkit", std::process::id()));
    std::fs::write(&file, &kit).expect("written");
    let (facts, _, theirs) = unpacked(&file);
    let o = verify::opened(&kit);
    let mine = verify::rows(&o, None);
    assert_eq!((facts.ok, o.wrong.len(), mine.len(), mine[0].original), (true, 0, theirs.len(), theirs[0].original == app::verifyx::Original::Match));
    assert!(mine[0].original, "victim: one told the folder is not in the kit that holds it");
    let entry = &p.items[1];
    let spaced = [b" \n{ ".to_vec(), entry[1..].to_vec()].concat();
    for bytes in [kit.clone(), entry.clone(), spaced, b"{}".to_vec(), b"".to_vec(), b"a picture".to_vec(), br#"{"authors":1}"#.to_vec(), br#"{"author"  :1}"#.to_vec(), b"zikaron-local/2\n..".to_vec(), kit[..5].to_vec()] {
        std::fs::write(&file, &bytes).expect("written");
        assert_eq!(verify::is_record(&bytes), zikaron_glue::recordcheck::is_record_at(&file).expect("read"), "{:?}", String::from_utf8_lossy(&bytes[..bytes.len().min(30)]));
    }
    let _ = std::fs::remove_file(&file);
}
