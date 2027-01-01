use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use zikaron::json::Value;
use zikaron_anchor::node::{Endpoint, NodeAddr};
use zikaron_anchor::{action, endpoints, node as theirs, patience, rpc, send, settled, trouble, wire};
use zikaron_webread::{Action, Came, Keep, Machine, Outcome, Question, Reader, Request, Table, Told};

#[derive(Clone, Debug, PartialEq)]
pub enum Say {
    Ok(String),
    Err(String),
    Http(u16),
    Late,
    Cut(&'static str),
    Never,
}

pub fn ok(json: &str) -> Say {
    Say::Ok(json.to_string())
}

pub fn quoted(s: &str) -> Say {
    Say::Ok(format!("\"{s}\""))
}

pub fn err(code: i64, message: &str) -> Say {
    Say::Err(format!("{{\"code\":{code},\"message\":\"{message}\"}}"))
}

pub struct Ask<'a> {
    pub node: usize,
    pub index: bool,
    pub method: &'a str,
    pub params: &'a Value,
    pub nth: usize,
}

impl Ask<'_> {
    pub fn first(&self) -> &str {
        self.params.as_arr().and_then(|a| a.first()).and_then(Value::as_str).unwrap_or_default()
    }

    pub fn block(&self, k: &str) -> u64 {
        let at = self.params.as_arr().and_then(|a| a.first()).and_then(|f| f.member(k)).and_then(Value::as_str).unwrap_or_default();
        u64::from_str_radix(at.trim_start_matches("0x"), 16).unwrap_or(0)
    }
}

pub type Script = Arc<dyn Fn(&Ask) -> (u64, Say) + Send + Sync>;

pub type Heard = Vec<(String, String, String)>;

#[derive(Default)]
struct Side {
    counts: BTreeMap<(String, String), usize>,
    asked: Heard,
    at: BTreeMap<Asked, u64>,
}

#[derive(Clone)]
pub struct World {
    pub chain: u64,
    pub nodes: Vec<String>,
    pub indexes: Vec<String>,
    pub deployed: Vec<([u8; 20], u64)>,
    script: Script,
    stretch: u32,
    apart: u32,
    began: Instant,
    ours: Arc<Mutex<Side>>,
    theirs: Arc<Mutex<Side>>,
}

/// Their side runs on real threads and a real clock, where a sleep can end tens of milliseconds late
/// and two answers meant a few apart go out the other way round. So each further attempt runs that
/// whole clock slower.
const STRETCHES: [u32; 4] = [1, 4, 12, 40];

/// Where their waits keep their full length the clock cannot be slowed. There our side is handed each
/// answer at the moment it went out on theirs, and each further attempt spaces the answers otherwise,
/// in hundredths: an answer that fell beside the end of a wait no longer does.
const APART: [u32; 4] = [100, 125, 190, 210];

static WORLDS: Mutex<BTreeMap<String, World>> = Mutex::new(BTreeMap::new());

static NEXT: AtomicUsize = AtomicUsize::new(0);

pub static WAITS: OnceLock<Option<Duration>> = OnceLock::new();

fn at_full_length() -> bool {
    matches!(WAITS.get(), Some(None))
}

fn opened() {
    static OPENED: OnceLock<()> = OnceLock::new();
    OPENED.get_or_init(|| {
        patience::set_waits(*WAITS.get_or_init(|| Some(Duration::ZERO)));
        assert!(theirs::open_nodes_with(Arc::new(stand)));
    });
}

fn stand(url: &str) -> Option<Box<dyn rpc::Endpoint + Send>> {
    let world = WORLDS.lock().unwrap().get(url).cloned()?;
    Some(Box::new(Stand { url: url.to_string(), world }))
}

fn asked_in(side: &Mutex<Side>, url: &str, method: &str, params: &Value) -> (usize, Asked) {
    let mut s = side.lock().unwrap();
    let whole = (url.to_string(), method.to_string(), String::from_utf8(zikaron::json::canon_bytes(params)).unwrap());
    s.asked.push(whole.clone());
    let times = s.asked.iter().filter(|q| **q == whole).count();
    let n = s.counts.entry((url.to_string(), method.to_string())).or_insert(0);
    *n += 1;
    (*n - 1, (whole, times))
}

/// What was asked of whom, and how often by then.
type Asked = ((String, String, String), usize);

impl World {
    pub fn new(chain: u64, nodes: usize, script: impl Fn(&Ask) -> (u64, Say) + Send + Sync + 'static) -> World {
        World::with_index(chain, nodes, 0, script)
    }

    pub fn with_index(chain: u64, nodes: usize, indexes: usize, script: impl Fn(&Ask) -> (u64, Say) + Send + Sync + 'static) -> World {
        World::at(chain, (0..nodes).map(|i| format!("https://#n{i}.test/")).collect(), (0..indexes).map(|i| format!("https://#x{i}.test/")).collect(), script)
    }

    pub fn at(chain: u64, nodes: Vec<String>, indexes: Vec<String>, script: impl Fn(&Ask) -> (u64, Say) + Send + Sync + 'static) -> World {
        World { chain, nodes, indexes, deployed: Vec::new(), script: Arc::new(script), stretch: 1, apart: 100, began: Instant::now(), ours: Arc::default(), theirs: Arc::default() }
    }

    pub fn fresh(&self) -> World {
        self.stretched(1, 100)
    }

    fn stretched(&self, stretch: u32, apart: u32) -> World {
        let id = format!("w{}-", NEXT.fetch_add(1, Ordering::SeqCst));
        let named = |urls: &[String]| urls.iter().map(|u| u.replace('#', &id)).collect();
        let w = World { nodes: named(&self.nodes), indexes: named(&self.indexes), stretch, apart, began: Instant::now(), ours: Arc::default(), theirs: Arc::default(), ..self.clone() };
        for url in w.nodes.iter().chain(&w.indexes) {
            WORLDS.lock().unwrap().insert(url.clone(), w.clone());
        }
        w
    }

    fn says(&self, url: &str, method: &str, params: &Value, nth: usize) -> (u64, Say) {
        let index = self.indexes.iter().position(|u| u == url);
        let node = index.or_else(|| self.nodes.iter().position(|u| u == url)).expect("a node of this world");
        (self.script)(&Ask { node, index: index.is_some(), method, params, nth })
    }

    pub fn table(&self) -> Table {
        Table { chain: self.chain, nodes: self.nodes.clone(), indexes: self.indexes.clone(), deployed: self.deployed.clone() }
    }

    pub fn eps(&self) -> Vec<Endpoint> {
        self.nodes.iter().map(|u| Endpoint::at(self.chain, NodeAddr::new(u.clone()))).collect()
    }

    pub fn our_asks(&self) -> Heard {
        self.ours.lock().unwrap().asked.clone()
    }

    pub fn ours(&self, method: &str) -> usize {
        self.our_asks().iter().filter(|(_, m, _)| m == method).count()
    }

    fn note(&self, asked: &Asked, more: Duration) {
        let at = (self.began.elapsed() + more).as_micros() as u64;
        self.theirs.lock().unwrap().at.insert(asked.clone(), at);
    }

    /// When the answer comes, in microseconds of the question `began` opened, and the answer.
    pub fn answer(&self, r: &Request, began: u64, now: u64) -> (u64, Came) {
        let (nth, asked) = asked_in(&self.ours, &r.url, &r.method, &r.params);
        let (delay, say) = self.says(&r.url, &r.method, &r.params, nth);
        let noted = at_full_length().then(|| self.theirs.lock().unwrap().at.get(&asked).map(|at| (began + at).max(now))).flatten();
        let delay = noted.unwrap_or(now + delay * 1_000);
        let body = |inner: String| Came::Answer { status: 200, body: format!("{{\"id\":{},\"jsonrpc\":\"2.0\",{inner}}}", r.ticket).into_bytes() };
        (delay, match say {
            Say::Ok(json) => body(format!("\"result\":{json}")),
            Say::Err(json) => body(format!("\"error\":{json}")),
            Say::Http(status) => Came::Answer { status, body: b"no".to_vec() },
            Say::Late => Came::Late,
            Say::Cut(said) => Came::Cut(said.to_string()),
            Say::Never => return (u64::MAX, Came::Late),
        })
    }
}

#[derive(Clone)]
struct Stand {
    url: String,
    world: World,
}

impl Stand {
    fn asked(&self, method: &str, params: &Value, within: Duration) -> Result<wire::W, rpc::Trouble> {
        let (nth, asked) = asked_in(&self.world.theirs, &self.url, method, params);
        let (delay, say) = self.world.says(&self.url, method, params, nth);
        let within = Duration::from_millis((within.as_millis() as u64).div_ceil(500) * 500);
        let delay = Duration::from_millis(if say == Say::Never { 1500 } else { delay }) * self.world.stretch * self.world.apart / 100;
        self.world.note(&asked, delay);
        std::thread::sleep(delay);
        self.world.note(&asked, Duration::ZERO);
        match say {
            Say::Ok(json) => Ok(wire::parse(json.as_bytes()).expect("an answer in json")),
            Say::Err(json) => Err(rpc::Trouble::Node(wire::write(&wire::parse(json.as_bytes()).expect("an error in json")))),
            Say::Http(status) => Err(rpc::status(&self.url, status)),
            Say::Late | Say::Never => Err(rpc::late(&self.url, within)),
            Say::Cut(said) => Err(rpc::Trouble::Transport(rpc::Broke::Said(format!("{}: {said}", rpc::Endpoint::name(self))))),
        }
    }
}

impl rpc::Endpoint for Stand {
    fn call(&mut self, method: &str, params: &Value) -> Result<wire::W, rpc::Trouble> {
        self.asked(method, params, Duration::from_secs(30))
    }
    fn call_within(&mut self, method: &str, params: &Value, within: Duration) -> Result<wire::W, rpc::Trouble> {
        self.asked(method, params, within)
    }
    fn another(&self) -> Option<Box<dyn rpc::Endpoint + Send>> {
        Some(Box::new(self.clone()))
    }
    fn name(&self) -> String {
        zikaron_webread::address::sayable(&self.url)
    }
    fn place(&self) -> String {
        endpoints::place_of(&self.url)
    }
}

pub fn drive(world: &World, machine: &mut Machine<Outcome>, now: &mut u64) -> Outcome {
    let began = *now * 1_000;
    let mut at_us = began;
    let mut due: BTreeMap<(u64, u64), Came> = BTreeMap::new();
    let mut turn = machine.tick(*now);
    loop {
        for r in &turn.ask {
            let (at, came) = world.answer(r, began, at_us);
            if at != u64::MAX {
                due.insert((at, r.ticket), came);
            }
        }
        due.retain(|(_, t), _| !turn.drop.contains(t));
        if let Some(done) = turn.done {
            return done;
        }
        let next = due.keys().next().copied();
        turn = match (next, turn.wake_ms) {
            (Some((at, ticket)), wake) if wake.is_none_or(|w| at <= w * 1_000) => {
                (at_us, *now) = (at, at / 1_000);
                let came = due.remove(&(at, ticket)).expect("due");
                machine.answer(ticket, came, *now)
            }
            (_, Some(wake)) => {
                (at_us, *now) = (at_us.max(wake * 1_000), wake);
                machine.tick(wake)
            }
            _ => panic!("nothing out and nothing to wait for"),
        };
    }
}

#[derive(Default)]
pub struct Shelf(pub RefCell<BTreeMap<String, Vec<u8>>>);

impl Keep for Shelf {
    fn load(&self, part: &str) -> Option<Vec<u8>> {
        self.0.borrow().get(part).cloned()
    }
    fn save(&self, part: &str, plain: &[u8]) {
        self.0.borrow_mut().insert(part.to_string(), plain.to_vec());
    }
}

#[derive(Default)]
pub struct TheirShelf(pub Mutex<BTreeMap<String, Vec<u8>>>);

impl settled::Keep for TheirShelf {
    fn load(&self, part: &str) -> Option<Vec<u8>> {
        self.0.lock().unwrap().get(part).cloned()
    }
    fn save(&self, part: &str, plain: &[u8]) -> Result<(), settled::Unkept> {
        self.0.lock().unwrap().insert(part.to_string(), plain.to_vec());
        Ok(())
    }
}

pub struct Ours {
    pub reader: Reader,
    pub action: Action,
    pub now: u64,
}

impl Ours {
    pub fn new(keep: Option<Rc<Shelf>>) -> Ours {
        let reader = Reader::new();
        let action = reader.action(keep.map(|k| k as Rc<dyn Keep>));
        Ours { reader, action, now: 1_000 }
    }

    pub fn ask(&mut self, world: &World, q: Question) -> Outcome {
        let mut m = self.action.ask(&world.table(), q);
        drive(world, &mut m, &mut self.now)
    }
}

fn whys(all: &[String]) -> String {
    all.join(" | ")
}

pub fn said_ours(o: &Outcome) -> String {
    use zikaron_webread::trouble::said;
    let reading = |r: &zikaron_webread::Reading| {
        let left: Vec<String> = o.left.iter().chain(&r.unanswered).map(said).collect();
        format!("{} from {} single={} silent[{}] apart[{}]", String::from_utf8(zikaron::json::canon_bytes(&r.value)).unwrap(), r.sources.len(), r.single_source, whys(&left), whys(&r.differed.iter().map(said).collect::<Vec<_>>()))
    };
    match &o.told {
        Err(t) => format!("{} {}", t.code.as_str(), said(&t.why)),
        Ok(Told::Reading(r)) => reading(r),
        Ok(Told::Balance { wei, reading: r }) => format!("{wei} {}", reading(r)),
        Ok(Told::Logs { read: l, .. }) => {
            let refused: Vec<String> = l.refused.iter().map(|(p, r)| format!("{p} {}", r.detail())).collect();
            let missed: Vec<String> = o.index_missed.iter().map(|m| m.evidence()).collect();
            logs_said(&l.logs.iter().map(zikaron_webread::wire::write).collect::<Vec<_>>(), l.answered, l.agreed, l.by_index, &refused, &missed)
        }
        Ok(Told::Fees(f)) => format!("base={:?} {:?}", f.base, f.fees),
        Ok(Told::Sent(Ok(_))) => "sent".into(),
        Ok(Told::Sent(Err(u))) => format!("{} {}", u.trouble.code.as_str(), said(&u.trouble.why)),
        Ok(Told::Nonce { next, .. }) => format!("Nonce({next})"),
        Ok(Told::Receipt { read, .. }) => format!("Receipt({read:?})"),
        Ok(other) => format!("{other:?}"),
    }
}

fn logs_said(logs: &[String], answered: usize, agreed: bool, by_index: bool, refused: &[String], missed: &[String]) -> String {
    format!("[{}] answered={answered} agreed={agreed} index={by_index} refused[{}] missed[{}]", logs.join(","), whys(refused), whys(missed))
}

pub fn filter_theirs(f: &zikaron_webread::scan::LogFilter) -> zikaron_anchor::scan::LogFilter {
    use zikaron_anchor::scan::Topic as T;
    use zikaron_webread::scan::Topic;
    zikaron_anchor::scan::LogFilter {
        addresses: f.addresses.clone(),
        topics: f
            .topics
            .iter()
            .map(|t| match t {
                Topic::Any => T::Any,
                Topic::One(x) => T::One(*x),
                Topic::AnyOf(xs) => T::AnyOf(xs.clone()),
            })
            .collect(),
    }
}

fn own_theirs(own: &[zikaron_webread::nonce::Own]) -> Vec<zikaron_anchor::nonce::Own> {
    own.iter().map(|o| zikaron_anchor::nonce::Own { chain: o.chain, from: o.from, nonce: o.nonce, tx: o.tx }).collect()
}

fn failed(t: &trouble::Trouble) -> String {
    format!("{} {}", t.code.as_str(), trouble::said(&t.why))
}

fn handed(urls: &[NodeAddr], chain: u64, raw: &[u8]) -> Result<(), trouble::Trouble> {
    let hash = zikaron::cryptox::keccak256(raw);
    let mut last = None;
    for u in urls {
        let mut ep = theirs::endpoint_at(u.for_transport()).expect("opened");
        let Err(e) = send::submit(ep.as_mut(), raw, &hash) else { return Ok(()) };
        let t = theirs::said_trouble(u.for_transport(), &e);
        if theirs::already_taken(&t) && theirs::tx_known(urls, chain, &hash) {
            return Ok(());
        }
        if theirs::next_after(&t) == theirs::Next::Stop {
            return Err(t);
        }
        last = Some(t);
    }
    if theirs::tx_known(urls, chain, &hash) { Ok(()) } else { Err(last.expect("one refused")) }
}

fn said_theirs(world: &World, q: &Question) -> String {
    let (eps, chain) = (world.eps(), world.chain);
    let shown = |v: &Value| String::from_utf8(zikaron::json::canon_bytes(v)).unwrap();
    let logs = matches!(q, Question::Logs { .. });
    let opened = if logs { theirs::open_each(&eps, chain).map(|(nodes, left)| (nodes, eps.clone(), left)) } else { theirs::serving(&eps, chain).map(|(eps, left)| (Vec::new(), eps, left)) };
    let (nodes, eps, left) = match opened {
        Ok(x) => x,
        Err(t) => return failed(&t),
    };
    let reading = |r: &theirs::Reading| {
        let silent: Vec<String> = left.iter().chain(&r.unanswered).map(trouble::said).collect();
        format!("{} from {} single={} silent[{}] apart[{}]", shown(&r.value), r.sources, r.single_source, whys(&silent), whys(&r.differed.iter().map(trouble::said).collect::<Vec<_>>()))
    };
    let urls: Vec<NodeAddr> = eps.iter().map(|e| e.url.clone()).collect();
    let got: Result<String, trouble::Trouble> = theirs::one_read(|| match q {
        Question::Nodes => Ok("Nodes".into()),
        Question::Ask { method, params, how } => match how.named {
            Some(facts) => theirs::ask_named(&eps, method, params, facts),
            None => theirs::ask(&eps, method, params),
        }
        .map(|r| reading(&r)),
        Question::Head => theirs::head_block(&eps, chain).map(|(block, nodes)| format!("Head {{ block: {block}, nodes: {nodes} }}")),
        Question::HeadTime => theirs::head_time(&eps, chain).map(|(time, block, nodes)| format!("HeadTime {{ time: {time}, block: {block}, nodes: {nodes} }}")),
        Question::HeadTimeNow => theirs::head_time_now(&eps, chain).map(|t| format!("Time({t})")),
        Question::BlockTime(n) => theirs::block_time(&eps, chain, *n).map(|t| format!("Time({t})")),
        Question::Balance(who) => theirs::balance(&eps, chain, who).map(|(wei, r)| format!("{wei} {}", reading(&r))),
        Question::Fees => {
            let f = theirs::fee_reading(&eps, chain);
            Ok(format!("base={:?} {:?}", f.base, f.fees))
        }
        Question::Logs { filter, from, to } => {
            let nodes = nodes.into_iter().map(|(_, ep)| ep).collect();
            let l = zikaron_anchor::scan::logs_agreed(nodes, chain, &filter_theirs(filter), *from, *to);
            let refused: Vec<String> = l.refused.iter().map(|(p, r)| format!("{p} {}", r.detail())).collect();
            let missed: Vec<String> = action::index_misses(chain).iter().map(|m| m.evidence()).collect();
            Ok(logs_said(&l.logs.iter().map(wire::write).collect::<Vec<_>>(), l.answered, l.agreed, l.by_index, &refused, &missed))
        }
        Question::Nonce { from, own } => zikaron_anchor::nonce::next(&eps, chain, from, &own_theirs(own)).map(|n| format!("Nonce({n})")),
        Question::Gap { from, own, nonce } => Ok(format!("Gap({:?})", zikaron_anchor::nonce::gap(&eps, chain, from, &own_theirs(own), *nonce))),
        Question::Gas { call, .. } => {
            use trouble::{Code, Trouble, Why};
            send::estimate_gas(|| theirs::head_block(&eps, chain).map(|(h, _)| h).map_err(|t| (t, false)), |p| theirs::ask_call(&eps, "eth_estimateGas", p).map(|r| r.value), call.clone(), |(_, about): &(Trouble, bool)| !about)
                .map(|n| format!("Gas({n})"))
                .map_err(|no| match no {
                    send::NoGas::Network((t, _)) => t,
                    send::NoGas::Refused((t, _)) => Trouble::new(Code::GasRefused, t.why),
                    send::NoGas::NotText(v) => Trouble::new(Code::ChainShape, Why::GasNotText(format!("{v:?}"))),
                    send::NoGas::Unreadable(h) => Trouble::new(Code::ChainShape, Why::GasNotQty(h)),
                    send::NoGas::OverCap(n) => Trouble::text(Code::GasRefused, format!("{n} > {}", send::GAS_MAX)),
                })
        }
        Question::DataFee(payload) => {
            let mut signed = payload.clone();
            assert_eq!(signed.remove(0), 2);
            let list = zikaron_anchor::rlp::decode_all(&signed).expect("a list");
            let cell = |i: usize| list.list().unwrap()[i].u64().unwrap();
            let bytes = |i: usize| list.list().unwrap()[i].bytes().unwrap().to_vec();
            let tx = send::Unsigned { chain_id: cell(0), nonce: cell(1), max_priority_fee: cell(2), max_fee: cell(3), gas: cell(4), to: bytes(5).try_into().unwrap(), value: u128::from(cell(6)), data: bytes(7) };
            assert_eq!(&tx.payload(), payload, "the same unsigned bytes");
            let mut ask = |m: &str, p: &Value| theirs::ask(&eps, m, p).map(|r| r.value);
            send::data_fee(&tx, &mut ask, &|m, _| trouble::Trouble::text(trouble::Code::ChainShape, format!("UNREAD {m}"))).map(|n| format!("DataFee({n})"))
        }
        Question::Send { raw, .. } => handed(&urls, chain, raw).map(|()| "sent".into()),
        Question::Receipt { tx, wait, beats } => {
            let mut opened: Vec<Box<dyn rpc::Endpoint + Send>> = urls.iter().filter_map(|u| theirs::endpoint_at(u.for_transport())).collect();
            let mut refs: Vec<&mut dyn rpc::Endpoint> = opened.iter_mut().map(|b| b.as_mut() as &mut dyn rpc::Endpoint).collect();
            let beats: Vec<Duration> = beats.iter().map(|b| *b * world.stretch).collect();
            Ok(format!("Receipt({:?})", send::confirm_each(&mut refs, tx, *wait * world.stretch, &beats)))
        }
        Question::Held(tx) => Ok(format!("Held({:?})", theirs::tx_as_held(&urls, chain, &zikaron::hexfmt::encode(tx)))),
    });
    got.unwrap_or_else(|t| failed(&trouble::with_left(t, &left)))
}

pub struct Both {
    pub said: Vec<String>,
    pub ours: Heard,
    pub shelf: Option<BTreeMap<String, Vec<u8>>>,
}

impl Both {
    pub fn asked(&self, node: &str, method: &str) -> usize {
        self.ours.iter().filter(|(u, m, _)| u.contains(node) && m == method).count()
    }
}

/// How long a node was given is what was left of its time: compared to the half second, and not at all
/// where their clock runs slower and takes more of it.
fn in_halves(said: &str, stretch: u32) -> String {
    let mut out = String::new();
    for (i, part) in said.split("TIMEOUT ").enumerate() {
        let timed = part.split_once(' ').and_then(|(node, rest)| rest.split_once("ms").and_then(|(n, rest)| Some((node, n.parse::<u64>().ok()?, rest))));
        match timed.filter(|_| i > 0) {
            Some((node, _, rest)) if stretch > 1 => out.push_str(&format!("TIMEOUT {node} ms{rest}")),
            Some((node, n, rest)) => out.push_str(&format!("TIMEOUT {node} {}ms{rest}", n.div_ceil(500) * 500)),
            None if i > 0 => out.push_str(&format!("TIMEOUT {part}")),
            None => out.push_str(part),
        }
    }
    out
}

fn sorted(mut asked: Heard) -> Heard {
    asked.sort();
    asked
}

fn attempt(world: &World, questions: &[Question], kept: bool, stretch: u32, apart: u32) -> Result<Both, String> {
    let world = &world.stretched(stretch, apart);
    let shelf = Arc::new(TheirShelf::default());
    opened();
    let theirs: Vec<String> = {
        let _action = action::open(kept.then(|| shelf.clone() as Arc<dyn settled::Keep>));
        endpoints::set_grace(WAITS.get().copied().flatten().map(|_| Duration::from_millis(700) * stretch));
        action::read_logs_at(action::LogIndexes { nodes: world.indexes.iter().map(|u| (world.chain, u.clone())).collect(), seeded: Vec::new(), open: Arc::new(stand) });
        questions.iter().map(|q| said_theirs(world, q)).collect()
    };
    let own = Rc::new(Shelf::default());
    let mut us = Ours::new(kept.then(|| own.clone()));
    let ours: Vec<String> = questions.iter().map(|q| in_halves(&said_ours(&us.ask(world, q.clone())), 1)).collect();
    let alike = |said: &[String]| said.iter().map(|s| in_halves(s, stretch)).collect::<Vec<_>>();
    if alike(&ours) != alike(&theirs) {
        return Err(format!("the answers part\n ours   {ours:#?}\n theirs {theirs:#?}"));
    }
    let (mut a, mut b) = (sorted(world.our_asks()), sorted(world.theirs.lock().unwrap().asked.clone()));
    if questions.iter().any(|q| matches!(q, Question::Fees)) {
        a.dedup();
        b.dedup();
    }
    if a != b {
        let times = |x: &Heard, q: &(String, String, String)| x.iter().filter(|p| *p == q).count();
        let only = |x: &Heard, y: &Heard| x.iter().filter(|q| times(x, q) > times(y, q)).cloned().collect::<Vec<_>>();
        return Err(format!("the questions part, {} and {}\n only ours   {:#?}\n only theirs {:#?}", a.len(), b.len(), only(&a, &b), only(&b, &a)));
    }
    if kept {
        let theirs = shelf.0.lock().unwrap();
        for (part, plain) in own.0.borrow().iter() {
            if theirs.get(part) != Some(plain) {
                return Err(format!("the part {part} was kept otherwise:\n ours   {}\n theirs {}", String::from_utf8_lossy(plain), theirs.get(part).map(|b| String::from_utf8_lossy(b).into_owned()).unwrap_or_default()));
            }
        }
        let entries = theirs.values().filter(|b| settled::parse_entry(b).is_some()).count();
        if entries != own.0.borrow().len() {
            return Err(format!("{} parts kept, theirs {entries}", own.0.borrow().len()));
        }
    }
    let shelf = kept.then(|| own.0.borrow().clone());
    Ok(Both { said: ours, ours: world.our_asks(), shelf })
}

pub fn both_kept(world: &World, questions: &[Question], kept: bool) -> Both {
    let mut last = String::new();
    for (stretch, apart) in STRETCHES.into_iter().zip(APART) {
        let (stretch, apart) = if at_full_length() { (1, apart) } else { (stretch, 100) };
        match attempt(world, questions, kept, stretch, apart) {
            Ok(b) => return b,
            Err(why) => last = why,
        }
    }
    panic!("at every pace, {last}");
}

pub fn both(world: &World, questions: &[Question]) -> Both {
    both_kept(world, questions, false)
}

pub fn alone(world: &World, q: Question) -> (Outcome, World) {
    let world = world.fresh();
    (Ours::new(None).ask(&world, q), world)
}
