use crate::chainx::{Endpoint, NodeAddr};
use crate::fault::{Fault, Known};
use crate::home::{Home, Slot};
use zikaron::json::Value;
use zikaron_ethbridge::host::{Book, Chains, Decimal, Log, Reads, Receipt, Said, Seen, Sender};
use zikaron_ethbridge::judge::{self, Judged, State};
use zikaron_ethbridge::table::{self as eb, EthLane};
use zikaron_ethbridge::{abi, deposit, find};

pub type Flow = eb::Flow<Value>;

pub use zikaron_vault::rooms::FLOWS_FILE as FILE;
pub const SCAN_BLOCKS: u64 = 7_200;
pub const REREAD_SECS: u64 = 30;
pub const ALL: &str = "all";
const SEND_WAIT: std::time::Duration = std::time::Duration::from_secs(60);

const M_RECEIPT: &str = "eth_getTransactionReceipt";
const M_TX: &str = "eth_getTransactionByHash";
const M_CODE: &str = "eth_getCode";
const RECEIPT_READ: [&str; 3] = ["blockNumber", "logs", "status"];
const TX_READ: [&str; 4] = ["blockNumber", "from", "input", "value"];

const N_UNSAVED: &str = "BRIDGE_UNSAVED";

mod key {
    pub const FLOWS: &str = "flows";
    pub const ID: &str = "id";
    pub const KIND: &str = "kind";
    pub const FROM: &str = "from";
    pub const TO: &str = "to";
    pub const COIN: &str = "coin";
    pub const AMOUNT: &str = "amount";
    pub const KEY: &str = "key";
    pub const STEPS: &str = "steps";
    pub const STEP: &str = "step";
    pub const CHAIN: &str = "chain";
    pub const STATE: &str = "state";
    pub const TX: &str = "tx";
    pub const KEEP: &str = "keep";
    pub const NEXT_AT: &str = "nextAt";
    pub const HANDS: &str = "hands";
    pub const BEGAN: &str = "began";
    pub const HANDED: &str = "handed";
    pub const EXTRA: &str = "extra";
    pub const ARRIVE_TX: &str = "arriveTx";
    pub const EXPECT_AT: &str = "expectAt";
    pub const UNREAD: &str = "unread";
    pub const FEE_CAP: &str = "feeCap";
    pub const HELD: &str = "held";
    pub const BRIDGE: &str = "bridge";
    pub const FROM_CHAIN: &str = "fromChain";
    pub const TO_CHAIN: &str = "toChain";
    pub const EXPECT_SECS: &str = "expectSecs";
    pub const FOUND: &str = "found";
    pub const ADDED: &str = "added";
    pub const FROM_BLOCK: &str = "fromBlock";
    pub const TO_BLOCK: &str = "toBlock";
    pub const SCANNED: &str = "scanned";
}

fn obj(m: Vec<(&str, Value)>) -> Value {
    let mut m: Vec<(String, Value)> = m.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
    m.sort_by(|a, b| a.0.cmp(&b.0));
    Value::Obj(m)
}

fn s(x: &str) -> Value {
    Value::Str(x.to_string())
}

fn flow_face(f: &Flow) -> Value {
    let step = |x: &eb::FlowStep| obj(vec![(key::STEP, s(&x.step)), (key::CHAIN, Value::Int(x.chain)), (key::STATE, s(&x.state)), (key::TX, s(&x.tx))]);
    obj(vec![
        (key::ID, s(&f.id)),
        (key::KIND, s(&f.kind)),
        (key::FROM, Value::Int(f.from)),
        (key::TO, Value::Int(f.to)),
        (key::COIN, s(&f.coin)),
        (key::AMOUNT, s(&f.amount)),
        (key::KEY, s(&f.key)),
        (key::STEPS, Value::Arr(f.steps.iter().map(step).collect())),
        (key::KEEP, Value::Obj(f.keep.iter().map(|(k, v)| (k.clone(), s(v))).collect())),
        (key::NEXT_AT, f.next_at.map_or(Value::Null, Value::Int)),
        (key::HANDS, Value::Bool(f.hands)),
        (key::BEGAN, Value::Int(f.began)),
        (key::HANDED, Value::Bool(f.handed)),
        (key::EXTRA, Value::Obj(f.extra.clone())),
    ])
}

fn flow_of(v: &Value) -> Option<Flow> {
    let text = |k: &str| v.member(k).and_then(Value::as_str).map(str::to_string);
    let int = |k: &str| match v.member(k) {
        Some(Value::Int(n)) => Some(*n),
        _ => None,
    };
    let flag = |k: &str| match v.member(k) {
        Some(Value::Bool(b)) => Some(*b),
        _ => None,
    };
    let steps = v
        .member(key::STEPS)?
        .as_arr()?
        .iter()
        .map(|x| {
            let t = |k: &str| x.member(k).and_then(Value::as_str).map(str::to_string);
            let chain = match x.member(key::CHAIN) {
                Some(Value::Int(n)) => *n,
                _ => return None,
            };
            Some(eb::FlowStep { step: t(key::STEP)?, chain, state: t(key::STATE)?, tx: t(key::TX)? })
        })
        .collect::<Option<Vec<_>>>()?;
    let keep = match v.member(key::KEEP) {
        Some(Value::Obj(m)) => m.iter().map(|(k, x)| x.as_str().map(|x| (k.clone(), x.to_string()))).collect::<Option<Vec<_>>>()?,
        _ => return None,
    };
    let extra = match v.member(key::EXTRA) {
        Some(Value::Obj(m)) => m.clone(),
        _ => return None,
    };
    let next_at = match v.member(key::NEXT_AT) {
        Some(Value::Int(n)) => Some(*n),
        Some(Value::Null) => None,
        _ => return None,
    };
    Some(Flow {
        id: text(key::ID)?,
        kind: text(key::KIND)?,
        from: int(key::FROM)?,
        to: int(key::TO)?,
        coin: text(key::COIN)?,
        amount: text(key::AMOUNT)?,
        key: text(key::KEY)?,
        steps,
        keep,
        next_at,
        hands: flag(key::HANDS)?,
        began: int(key::BEGAN)?,
        handed: flag(key::HANDED)?,
        extra,
    })
}

pub fn path_of(home: &Home) -> std::path::PathBuf {
    home.dir(Slot::Settings).join(FILE)
}

fn unread_file(home: &Home) -> Fault {
    Fault::known(Known::BridgeUnread, path_of(home).display().to_string())
}

pub fn rows_of(bytes: &[u8]) -> Option<Vec<Flow>> {
    let v = zikaron::json::parse(bytes).ok()?;
    v.member(key::FLOWS)?.as_arr()?.iter().map(flow_of).collect()
}

pub fn file_bytes(rows: &[Flow]) -> Vec<u8> {
    zikaron::json::canon_bytes(&obj(vec![(key::FLOWS, Value::Arr(rows.iter().map(flow_face).collect()))]))
}

pub fn flows(home: &Home) -> Result<Vec<Flow>, Fault> {
    let Some(bytes) = crate::local::read(&path_of(home), crate::local::Doc::Flows)? else { return Ok(Vec::new()) };
    rows_of(&bytes).ok_or_else(|| unread_file(home))
}

static AMEND: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn rewrite(home: &Home, mut change: impl FnMut(&mut Vec<Flow>)) -> Result<(), Fault> {
    let _g = AMEND.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let before = flows(home)?;
    let mut rows = before.clone();
    change(&mut rows);
    if rows == before {
        return Ok(());
    }
    crate::local::put(&home.dir(Slot::Settings), FILE, crate::local::Doc::Flows, &file_bytes(&rows))
}

static SIGNING: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

struct Signing(String);

impl Signing {
    fn now(id: &str) -> Signing {
        SIGNING.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(id.to_string());
        Signing(id.to_string())
    }
}

impl Drop for Signing {
    fn drop(&mut self) {
        let mut v = SIGNING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(i) = v.iter().position(|x| *x == self.0) {
            v.remove(i);
        }
    }
}

fn signing_here(id: &str) -> bool {
    SIGNING.lock().unwrap_or_else(std::sync::PoisonError::into_inner).iter().any(|x| x == id)
}

fn said_of(f: &Fault) -> Said {
    (f.which().map(Known::as_str).unwrap_or(judge::E_FLOW_UNREAD).to_string(), f.tail().to_string())
}

#[derive(Clone, Default)]
struct Told(std::rc::Rc<std::cell::RefCell<Vec<(Said, Fault)>>>);

impl Told {
    fn keep(&self, said: Said, f: Fault) -> Said {
        self.0.borrow_mut().push((said.clone(), f));
        said
    }

    fn fault(&self, said: Said) -> Fault {
        let kept = self.0.borrow().iter().rev().find(|(x, _)| *x == said).map(|(_, f)| f.clone());
        kept.unwrap_or_else(|| fault_of(said))
    }
}

pub fn fault_of((name, detail): Said) -> Fault {
    match Known::of_str(&name) {
        Some(k) => Fault::known(k, detail),
        None => Fault::known(Known::BridgeUnread, if detail.is_empty() { name } else { detail }),
    }
}

pub struct Kept<'a> {
    pub home: &'a Home,
    pub mine: Option<Flow>,
    pub writes: bool,
}

impl Kept<'_> {
    fn amend(&self, change: impl FnMut(&mut Vec<Flow>)) -> Result<(), Fault> {
        if !self.writes {
            return Ok(());
        }
        rewrite(self.home, change)
    }
}

impl Book for Kept<'_> {
    type X = Value;
    fn flows(&self) -> Result<Vec<Flow>, Said> {
        flows(self.home).map_err(|f| said_of(&f))
    }
    fn begin(&self, f: Flow) -> Result<(), Said> {
        self.amend(|rows| {
            if !rows.iter().any(|x| x.id == f.id) {
                rows.push(f.clone());
            }
        })
        .map_err(|f| (N_UNSAVED.to_string(), f.tail().to_string()))
    }
    fn change(&self, id: &str, f: &mut dyn FnMut(&mut Flow)) -> Result<(), String> {
        self.amend(|rows| {
            if let Some(m) = self.mine.as_ref().filter(|m| m.id == id && !rows.iter().any(|x| x.id == id)) {
                rows.push(m.clone());
            }
            rows.iter_mut().filter(|x| x.id == id).for_each(&mut *f);
        })
        .map_err(|f| f.tail().to_string())
    }
    fn done(&self, id: &str) -> Result<(), String> {
        self.amend(|rows| rows.retain(|x| x.id != id)).map_err(|f| f.tail().to_string())
    }
    fn found(&self, step: &str, tx: &str, f: Flow) -> Result<(), Said> {
        self.amend(|rows| {
            if !find::known_tx(rows, step, tx) {
                rows.push(f.clone());
            }
        })
        .map_err(|f| (N_UNSAVED.to_string(), f.tail().to_string()))
    }
}

pub struct On {
    pub chain: u64,
    pub eps: Vec<Endpoint>,
    told: Told,
}

fn quantity(v: Option<&Value>) -> Option<u64> {
    let t = v?.as_str()?.strip_prefix("0x")?;
    if t.is_empty() || t.len() > 16 {
        return None;
    }
    u64::from_str_radix(t, 16).ok()
}

fn hex32(v: Option<&Value>) -> Option<[u8; 32]> {
    v.and_then(Value::as_str).and_then(zikaron::hexfmt::decode).and_then(|b| b.try_into().ok())
}

pub fn word_of(hex: &str) -> Option<[u8; 32]> {
    let digits = hex.trim().strip_prefix("0x")?;
    if digits.is_empty() || digits.len() > 64 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    zikaron::hexfmt::decode(&format!("0x{digits:0>64}")).and_then(|b| b.try_into().ok())
}

impl On {
    fn kept(&self, f: Fault) -> Said {
        self.told.keep(said_of(&f), f)
    }

    fn read(&self, method: &str, params: Vec<Value>, facts: &[&str]) -> Result<Value, Said> {
        crate::chainx::ask_named(&self.eps, method, &Value::Arr(params), facts).map(|r| r.value).map_err(|f| self.kept(f))
    }

    pub fn has_code(&self, at: &str) -> Result<bool, Fault> {
        let code = crate::chainx::ask(&self.eps, M_CODE, &Value::Arr(vec![s(at), s("latest")]))?;
        Ok(code.value.as_str().and_then(zikaron::hexfmt::decode).is_some_and(|c| !c.is_empty()))
    }

    pub fn held(&self, who: &crate::key::Address) -> Result<u128, Fault> {
        crate::chainx::balance(&self.eps, self.chain, who).map(|(n, _)| n)
    }

    pub fn head(&self) -> Result<u64, Fault> {
        crate::chainx::head_block(&self.eps, self.chain).map(|(h, _)| h)
    }

    pub fn sender_of(&self, tx: &str) -> Result<Option<String>, Said> {
        let t = self.read(M_TX, vec![s(tx)], &TX_READ)?;
        Ok(t.member("from").and_then(Value::as_str).map(str::to_ascii_lowercase))
    }

    fn urls(&self) -> Vec<NodeAddr> {
        self.eps.iter().map(|e| e.url.clone()).collect()
    }
}

impl Reads for On {
    fn receipt(&self, tx: &str) -> Result<Option<Receipt>, Said> {
        let v = self.read(M_RECEIPT, vec![s(tx)], &RECEIPT_READ)?;
        if v == Value::Null {
            return Ok(None);
        }
        let bad = |k: &str| (judge::E_FLOW_UNREAD.to_string(), format!("{tx} {k}"));
        let status = quantity(v.member("status")).ok_or_else(|| bad("status"))?;
        let block = quantity(v.member("blockNumber")).ok_or_else(|| bad("blockNumber"))?;
        let mut logs = Vec::new();
        for l in v.member("logs").and_then(Value::as_arr).map(Vec::as_slice).unwrap_or_default() {
            let address = l.member("address").and_then(Value::as_str).unwrap_or_default().to_ascii_lowercase();
            let topics = l.member("topics").and_then(Value::as_arr).map(Vec::as_slice).unwrap_or_default().iter().filter_map(|t| hex32(Some(t))).collect();
            let data = l.member("data").and_then(Value::as_str).and_then(zikaron::hexfmt::decode).unwrap_or_default();
            let index = quantity(l.member("logIndex")).ok_or_else(|| bad("logIndex"))?;
            let block_hash = hex32(l.member("blockHash")).ok_or_else(|| bad("blockHash"))?;
            logs.push(Log { address, topics, data, index, block_hash });
        }
        Ok(Some(Receipt { status, block, logs }))
    }

    fn value(&self, tx: &str) -> Result<Option<[u8; 32]>, Said> {
        let t = self.read(M_TX, vec![s(tx)], &TX_READ)?;
        Ok(t.member("value").and_then(Value::as_str).and_then(word_of))
    }

    fn logs(&self, at: &str, topics: Vec<Vec<String>>, _index: usize, from: u64, to: u64) -> Result<Vec<Seen>, Said> {
        use zikaron_anchor::scan::{LogFilter, Topic};
        let unread = |why: String| (judge::E_FLOW_UNREAD.to_string(), why);
        let address = crate::key::Address::parse(at).ok_or_else(|| unread(at.to_string()))?.0;
        let topic = |t: &Vec<String>| -> Result<Topic, Said> {
            let words: Vec<[u8; 32]> = t.iter().map(|x| word_of(x).ok_or_else(|| unread(x.clone()))).collect::<Result<_, _>>()?;
            Ok(match words.as_slice() {
                [] => Topic::Any,
                [one] => Topic::One(*one),
                _ => Topic::AnyOf(words),
            })
        };
        let filter = LogFilter { addresses: vec![address], topics: topics.iter().map(topic).collect::<Result<_, _>>()? };
        let mine = self.eps.iter().filter(|e| e.chain == self.chain).count();
        let nodes: Vec<Box<dyn zikaron_anchor::rpc::Endpoint + Send>> = (0..mine).filter_map(|k| zikaron_send::agree::open_nth(&self.eps, self.chain, k)).collect();
        if nodes.is_empty() {
            return Err(unread(self.chain.to_string()));
        }
        let got = zikaron_anchor::scan::logs_agreed(nodes, self.chain, &filter, from, to);
        if got.answered == 0 || (!got.agreed && got.answered > 1) {
            let why = got.refused.iter().map(|(p, r)| format!("{p} {}", Fault::scan_tail(r))).chain(zikaron_anchor::action::index_misses(self.chain).iter().map(|m| m.evidence())).collect::<Vec<_>>().join(" · ");
            return Err(unread(if why.is_empty() { self.chain.to_string() } else { why }));
        }
        Ok(got
            .logs
            .iter()
            .filter_map(zikaron_anchor::wire::to_core)
            .map(|l| Seen {
                tx: l.member("transactionHash").and_then(Value::as_str).unwrap_or_default().to_ascii_lowercase(),
                data: l.member("data").and_then(Value::as_str).and_then(zikaron::hexfmt::decode).unwrap_or_default(),
            })
            .collect())
    }
}

pub struct Wired<'a> {
    eps: &'a [Endpoint],
    told: Told,
}

impl<'a> Wired<'a> {
    pub fn new(eps: &'a [Endpoint]) -> Wired<'a> {
        Wired { eps, told: Told::default() }
    }

    pub fn fault(&self, said: Said) -> Fault {
        self.told.fault(said)
    }

    fn opened(&self, chain: u64) -> Result<On, Fault> {
        self.on(chain).map_err(|why| self.fault((judge::E_FLOW_UNREAD.to_string(), why)))
    }
}

impl Chains for Wired<'_> {
    type On = On;
    fn on(&self, chain: u64) -> Result<On, String> {
        let eps: Vec<Endpoint> = self.eps.iter().filter(|e| e.chain == chain).cloned().collect();
        if eps.is_empty() {
            let f = Fault::known(Known::NoEndpoint, chain.to_string());
            let why = f.tail().to_string();
            self.told.keep((judge::E_FLOW_UNREAD.to_string(), why.clone()), f);
            return Err(why);
        }
        Ok(On { chain, eps, told: self.told.clone() })
    }
}

pub struct Dec;

impl Decimal for Dec {
    fn decimal(&self, word: &[u8; 32]) -> String {
        decimal_of(word)
    }
}

struct Funnel<'a> {
    on: &'a On,
    secret: &'a crate::key::Secret,
    fees: zikaron_anchor::send::Fees,
    pass: &'a zikaron_send::gate::Pass,
}

impl Sender for Funnel<'_> {
    type Sent = zikaron_send::one::Fell;
    type Fail = Fault;
    fn send(&self, call: &abi::Call, value: &str, note: &dyn Fn(&str) -> Result<(), String>) -> Result<Self::Sent, Fault> {
        let to = crate::key::Address::parse(&call.to).ok_or_else(|| Fault::known(Known::BridgeNoBridge, call.to.clone()))?.0;
        let value: u128 = value.parse().map_err(|_| Fault::known(Known::BridgeAmount, value.to_string()))?;
        let c = zikaron_send::one::Call { chain: self.on.chain, to, value, data: call.data.clone(), again: zikaron_send::one::Again::Another };
        let once = || -> Result<(zikaron_send::one::Fell, Option<String>), Fault> {
            let noted: std::cell::RefCell<Option<String>> = std::cell::RefCell::new(None);
            let note: &dyn Fn(&str) -> Result<(), String> = &|tx: &str| {
                *noted.borrow_mut() = Some(tx.to_string());
                note(tx)
            };
            let machine = crate::home::machine_dir()?;
            let fell = zikaron_send::one::send_noted(zikaron_send::one::Through::Gate(self.pass), &machine, &self.on.urls(), &c, self.secret, self.fees, SEND_WAIT, note).map_err(|s| match s {
                zikaron_send::one::Stopped::Send(t) => Fault::from(t),
                zikaron_send::one::Stopped::Unnoted(why) => Fault::known(Known::BridgeUnsaved, why),
            })?;
            Ok((fell, noted.into_inner()))
        };
        let (fell, noted) = once()?;
        if fell.status != 1 && !noted.is_some_and(|tx| tx.eq_ignore_ascii_case(&fell.tx)) {
            return once().map(|(f, _)| f);
        }
        Ok(fell)
    }
    fn tx_of(&self, sent: &Self::Sent) -> String {
        sent.tx.clone()
    }
}

pub const DECIMALS: u32 = 18;

pub fn wei_of(text: &str) -> Result<u128, Fault> {
    let bad = || Fault::known(Known::BridgeAmount, text.to_string());
    let t = text.trim();
    let (whole, frac) = t.split_once('.').unwrap_or((t, ""));
    if (whole.is_empty() && frac.is_empty()) || !whole.bytes().chain(frac.bytes()).all(|b| b.is_ascii_digit()) || frac.len() > DECIMALS as usize {
        return Err(bad());
    }
    let unit = 10u128.pow(DECIMALS);
    let whole: u128 = if whole.is_empty() { 0 } else { whole.parse().map_err(|_| bad())? };
    let frac: u128 = if frac.is_empty() { 0 } else { format!("{frac:0<18}").parse().map_err(|_| bad())? };
    whole.checked_mul(unit).and_then(|w| w.checked_add(frac)).ok_or_else(bad)
}

pub fn decimal_of(word: &[u8; 32]) -> String {
    let mut n = word.to_vec();
    let mut digits = Vec::new();
    while n.iter().any(|b| *b != 0) {
        let mut rest = 0u32;
        for b in n.iter_mut() {
            let cur = (rest << 8) | u32::from(*b);
            *b = (cur / 10) as u8;
            rest = cur % 10;
        }
        digits.push(b'0' + rest as u8);
    }
    if digits.is_empty() {
        return "0".to_string();
    }
    digits.reverse();
    String::from_utf8(digits).unwrap_or_default()
}

pub fn eth_text(wei: u128) -> String {
    let unit = 10u128.pow(DECIMALS);
    let frac = format!("{:018}", wei % unit);
    let frac = frac.trim_end_matches('0');
    if frac.is_empty() { (wei / unit).to_string() } else { format!("{}.{frac}", wei / unit) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Amount {
    All,
    Wei(u128),
}

impl Amount {
    pub fn of(text: &str) -> Result<Amount, Fault> {
        match text.trim() {
            ALL => Ok(Amount::All),
            t => wei_of(t).map(Amount::Wei),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Gate {
    Open { to: u64 },
    NoLane,
    NotHome { to: u64 },
    NoBridge { to: u64 },
    InFlight { to: u64 },
    Unread { to: u64, why: Fault },
}

impl Gate {
    pub fn to(&self) -> Option<u64> {
        match self {
            Gate::NoLane => None,
            Gate::Open { to } | Gate::NotHome { to } | Gate::NoBridge { to } | Gate::InFlight { to } | Gate::Unread { to, .. } => Some(*to),
        }
    }

    pub fn refusal(&self) -> Option<Fault> {
        match self {
            Gate::Open { .. } => None,
            Gate::NoLane => Some(Fault::known(Known::BridgeNoLane, String::new())),
            Gate::NotHome { to } => Some(Fault::known(Known::BridgeNotHome, to.to_string())),
            Gate::NoBridge { to } => Some(Fault::known(Known::BridgeNoBridge, to.to_string())),
            Gate::InFlight { to } => Some(Fault::known(Known::BridgeInFlight, to.to_string())),
            Gate::Unread { why, .. } => Some(Fault::known(Known::BridgeUnread, why.tail().to_string())),
        }
    }
}

pub fn from_of(home: &[u64], write: Option<u64>) -> Option<u64> {
    write.filter(|w| !eb::targets(*w).is_empty()).or_else(|| home.iter().copied().find(|c| !eb::targets(*c).is_empty()))
}

pub fn lane_of(home: &[u64], from: u64, to: Option<u64>) -> Result<EthLane, Gate> {
    let to = match to {
        Some(t) => t,
        None => crate::ethbridge::to_of(home, from).ok_or(Gate::NoLane)?,
    };
    let lane = eb::lane(from, to).ok_or(Gate::NoLane)?;
    if !home.contains(&from) || !home.contains(&to) {
        return Err(Gate::NotHome { to });
    }
    Ok(lane)
}

pub fn gate_here(home: &[u64], from: u64, to: Option<u64>, live: &[Flow]) -> Result<EthLane, Gate> {
    let lane = lane_of(home, from, to)?;
    if deposit::in_flight(live, lane.from, lane.to) {
        return Err(Gate::InFlight { to: lane.to });
    }
    Ok(lane)
}

pub fn gate_on(on: &On, lane: &EthLane) -> Gate {
    match on.has_code(lane.bridge.send) {
        Ok(true) => Gate::Open { to: lane.to },
        Ok(false) => Gate::NoBridge { to: lane.to },
        Err(why) => Gate::Unread { to: lane.to, why },
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    pub home: Vec<u64>,
    pub eps: Vec<Endpoint>,
    pub from: u64,
    pub to: Option<u64>,
}

impl Ask {
    pub fn of(settings: &crate::settings::Settings, eps: &[Endpoint], from: Option<u64>, to: Option<u64>) -> Result<Ask, Fault> {
        let read = Ask::read(settings, eps);
        let from = from.or_else(|| from_of(&read.home, settings.chain_id())).ok_or_else(|| Fault::known(Known::BridgeNoLane, String::new()))?;
        Ok(Ask { from, to, ..read })
    }

    pub fn read(settings: &crate::settings::Settings, eps: &[Endpoint]) -> Ask {
        let home: Vec<u64> = settings.chains.iter().map(|c| c.chain_id).collect();
        let g = settings.ground();
        let mut all = eps.to_vec();
        for c in &home {
            if !all.iter().any(|e| e.chain == *c) {
                all.extend(zikaron_send::node::nodes_of(&g, *c));
            }
        }
        Ask { home, eps: all, from: 0, to: None }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trial {
    pub from: u64,
    pub to: u64,
    pub amount: u128,
    pub fee_cap: u128,
    pub held: u128,
    pub expect_secs: u64,
    pub bridge: String,
}

impl Trial {
    pub fn face(&self) -> Vec<(&'static str, Value)> {
        vec![
            (key::AMOUNT, s(&self.amount.to_string())),
            (key::BRIDGE, s(&self.bridge.to_ascii_lowercase())),
            (key::EXPECT_SECS, Value::Int(self.expect_secs)),
            (key::FEE_CAP, s(&self.fee_cap.to_string())),
            (key::FROM_CHAIN, Value::Int(self.from)),
            (key::HELD, s(&self.held.to_string())),
            (key::TO_CHAIN, Value::Int(self.to)),
        ]
    }
}

fn opened(home: &Home, ask: &Ask) -> Result<(EthLane, On), Fault> {
    let live = flows(home)?;
    let lane = gate_here(&ask.home, ask.from, ask.to, &live).map_err(|g| g.refusal().unwrap_or_else(|| Fault::known(Known::BridgeNoLane, String::new())))?;
    let on = Wired::new(&ask.eps).on(lane.from).map_err(|why| Fault::known(Known::BridgeUnread, why))?;
    if let Some(f) = gate_on(&on, &lane).refusal() {
        return Err(f);
    }
    Ok((lane, on))
}

fn priced(on: &On, lane: &EthLane, me: &crate::key::Address, amount: Amount) -> Result<(u128, zikaron_anchor::send::Fees, u128, abi::Call), Fault> {
    let call = deposit::call_for(lane.bridge.kind, lane.bridge.send).map_err(|why| Fault::known(Known::BridgeNoBridge, why))?;
    let to = crate::key::Address::parse(&call.to).ok_or_else(|| Fault::known(Known::BridgeNoBridge, call.to.clone()))?.0;
    let ask = |value: u128| zikaron_send::one::estimate(&on.eps, &me.0, &zikaron_send::one::Call { chain: on.chain, to, value, data: call.data.clone(), again: zikaron_send::one::Again::Another }).map_err(Fault::from);
    let short = |held: u128, need: u128| Fault::known(Known::BridgeShort, format!("{held} < {need}"));
    if amount == Amount::Wei(0) {
        return Err(Fault::known(Known::BridgeZero, String::new()));
    }
    let held = on.held(me)?;
    match amount {
        Amount::All => {
            if held == 0 {
                return Err(short(0, 1));
            }
            let opening = crate::rotatex::sweep_opening(held);
            let (_, fees) = ask(opening)?;
            match crate::rotatex::sweep_amount(held, fees, (opening, fees.gas_limit), |v| ask(v).map(|(_, f)| f.gas_limit))? {
                crate::rotatex::Amount::Send { value, limit } => Ok((value, zikaron_anchor::send::Fees { gas_limit: limit, ..fees }, held, call)),
                crate::rotatex::Amount::Short { cost } => Err(short(held, cost)),
                crate::rotatex::Amount::Unsettled => Err(Fault::known(Known::BridgeAllUnsettled, held.to_string())),
            }
        }
        Amount::Wei(value) => {
            if held < value {
                return Err(short(held, value));
            }
            let (_, fees) = ask(value)?;
            let need = fees.cap_wei().saturating_add(value);
            if held < need {
                return Err(short(held, need));
            }
            Ok((value, fees, held, call))
        }
    }
}

pub fn trial(home: &Home, ask: &Ask, me: &crate::key::Address, amount: Amount) -> Result<Trial, Fault> {
    let (lane, on) = opened(home, ask)?;
    let (amount, fees, held, _) = priced(&on, &lane, me, amount)?;
    Ok(Trial { from: lane.from, to: lane.to, amount, fee_cap: fees.cap_wei(), held, expect_secs: lane.expect_secs, bridge: lane.bridge.send.to_string() })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sent {
    pub id: String,
    pub tx: String,
    pub from: u64,
    pub to: u64,
    pub amount: u128,
}

impl Sent {
    pub fn face(&self) -> Value {
        obj(vec![
            (key::ID, s(&self.id)),
            (key::TX, s(&self.tx)),
            (key::FROM_CHAIN, Value::Int(self.from)),
            (key::TO_CHAIN, Value::Int(self.to)),
            (key::AMOUNT, s(&self.amount.to_string())),
        ])
    }
}

pub fn send(home: &Home, ask: &Ask, secret: &crate::key::Secret, gate: &crate::exitgate::Ask, amount: Amount, now: u64) -> Result<Sent, Fault> {
    let me = secret.address().ok_or_else(|| Fault::known(Known::KeyMalformed, String::new()))?;
    let (lane, on) = opened(home, ask)?;
    let (value, fees, _, call) = priced(&on, &lane, &me, amount)?;
    let pass = crate::exitgate::pass_touching(gate, &crate::exitgate::Touches::None)?;
    let me_hex = me.hex().to_ascii_lowercase();
    let value_text = value.to_string();
    let id = find::id_of(&me_hex, now, &value_text);
    let f: Flow = eb::deposit(&id, lane.from, lane.to, &me_hex, &value_text, now);
    let _signing = Signing::now(&id);
    let book = Kept { home, mine: Some(f.clone()), writes: true };
    match deposit::send(&book, &Funnel { on: &on, secret, fees, pass: &pass }, f, &call, &value_text) {
        Ok(fell) if fell.status == 1 => Ok(Sent { id, tx: fell.tx, from: lane.from, to: lane.to, amount: value }),
        Ok(fell) => {
            deposit::reverted(&book, &id);
            Err(Fault::known(Known::BridgeReverted, fell.tx))
        }
        Err(deposit::Failed::Unsaved(said)) => Err(fault_of(said)),
        Err(deposit::Failed::Send(f)) => Err(f),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub flow: Flow,
    pub state: State,
    pub unread: Option<Fault>,
}

impl Row {
    pub fn tx(&self) -> String {
        eb::step(&self.flow, eb::STEP_DEPOSIT).map(|x| x.tx.clone()).unwrap_or_default()
    }

    pub fn expect_at(&self) -> u64 {
        let secs = eb::lane(self.flow.from, self.flow.to).map_or(0, |l| l.expect_secs);
        self.flow.began.saturating_add(secs)
    }

    pub fn face(&self) -> Value {
        let f = &self.flow;
        let arrive = eb::step(f, eb::STEP_ARRIVE).map(|x| x.tx.clone()).unwrap_or_default();
        obj(vec![
            (key::ID, s(&f.id)),
            (key::FROM, Value::Int(f.from)),
            (key::TO, Value::Int(f.to)),
            (key::AMOUNT, s(&f.amount)),
            (key::KEY, s(&f.key)),
            (key::STATE, s(word(self.state))),
            (key::TX, s(&self.tx())),
            (key::ARRIVE_TX, s(&arrive)),
            (key::BEGAN, Value::Int(f.began)),
            (key::EXPECT_AT, Value::Int(self.expect_at())),
            (key::UNREAD, self.unread.as_ref().map_or(Value::Null, |f| s(&f.raw()))),
        ])
    }
}

pub fn word(s: State) -> &'static str {
    match s {
        State::Signing => "signing",
        State::Sent => "sent",
        State::Late => "late",
        State::Arriving => "arriving",
        State::Unfinished => "unfinished",
        State::Failed => "failed",
    }
}

fn unsent(f: &Flow) -> bool {
    eb::step(f, eb::STEP_DEPOSIT).is_none_or(|x| x.tx.is_empty())
}

pub fn unsent_here(home: &Home) -> bool {
    flows(home).is_ok_and(|rows| rows.iter().any(|f| unsent(f) && !signing_here(&f.id)))
}

fn recover(home: &Home, eps: &[Endpoint], secret: &crate::key::Secret) {
    use zikaron_send::one::PlainSigner;
    let Ok(known) = flows(home) else { return };
    let Ok(machine) = crate::home::machine_dir() else { return };
    let Some(me) = secret.address() else { return };
    for f in known.iter().filter(|f| unsent(f) && !signing_here(&f.id) && f.key.eq_ignore_ascii_case(&me.hex())) {
        let Some(lane) = eb::lane(f.from, f.to) else { continue };
        let Ok(call) = deposit::call_for(lane.bridge.kind, lane.bridge.send) else { continue };
        let Some(to) = crate::key::Address::parse(&call.to) else { continue };
        let dir = zikaron_send::sent::place(&machine, f.from, &me.0, &to.0, &call.data);
        let Some(seal) = secret.seal_at(&dir) else { continue };
        let Ok(held) = zikaron_send::sent::read(&dir, &seal) else { continue };
        let Ok(on) = Wired::new(eps).on(f.from) else { continue };
        let urls = on.urls();
        let out = held.iter().rev().map(|(_, h)| zikaron::hexfmt::encode(h)).find(|tx| matches!(on.receipt(tx), Ok(Some(_))) || zikaron::hexfmt::decode(tx).and_then(|b| <[u8; 32]>::try_from(b).ok()).is_some_and(|h| crate::chainx::tx_known(&urls, f.from, &h)));
        let id = f.id.clone();
        let _ = match out {
            Some(tx) => rewrite(home, |rows| {
                if !find::known_tx(rows, eb::STEP_DEPOSIT, &tx) {
                    rows.iter_mut().filter(|x| x.id == id && unsent(x)).for_each(|x| eb::sent(x, &tx));
                }
            }),
            None => rewrite(home, |rows| rows.retain(|x| x.id != id || !unsent(x) || signing_here(&x.id))),
        };
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Rows {
    pub rows: Vec<Row>,
    pub arrived: Vec<u64>,
    pub reverted: Vec<String>,
}

pub fn hands_tx(s: State) -> bool {
    matches!(s, State::Late | State::Unfinished | State::Failed)
}

pub fn judge_all(home: &Home, eps: &[Endpoint], secret: Option<&crate::key::Secret>, now: u64, writes: bool) -> Result<Rows, Fault> {
    if let (Some(k), true) = (secret, writes) {
        recover(home, eps, k);
    }
    let (chains, book) = (Wired::new(eps), Kept { home, mine: None, writes });
    let mut out = Rows { rows: Vec::new(), arrived: Vec::new(), reverted: Vec::new() };
    for mut f in flows(home)? {
        match judge::judge(&chains, &book, now, &mut f) {
            Judged::NoLane => out.rows.push(Row { flow: f, state: State::Sent, unread: None }),
            Judged::Gone if !writes => {}
            Judged::Gone => match eb::step(&f, eb::STEP_ARRIVE).filter(|x| !x.tx.is_empty()) {
                Some(_) => out.arrived.push(f.to),
                None => out.reverted.push(eb::step(&f, eb::STEP_DEPOSIT).map(|x| x.tx.clone()).unwrap_or_default()),
            },
            Judged::At(state, unread) => out.rows.push(Row { flow: f, state, unread: unread.map(|u| chains.fault(u)) }),
        }
    }
    Ok(out)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scanned {
    pub chain: u64,
    pub to: u64,
    pub from_block: u64,
    pub to_block: u64,
    pub found: usize,
    pub added: usize,
}

impl Scanned {
    pub fn face(&self) -> Value {
        obj(vec![
            (key::CHAIN, Value::Int(self.chain)),
            (key::TO, Value::Int(self.to)),
            (key::FROM_BLOCK, Value::Int(self.from_block)),
            (key::TO_BLOCK, Value::Int(self.to_block)),
            (key::FOUND, Value::Int(self.found as u64)),
            (key::ADDED, Value::Int(self.added as u64)),
        ])
    }
}

pub fn scan(home: &Home, ask: &Ask, me: &crate::key::Address, now: u64) -> Result<Vec<Scanned>, Fault> {
    let (chains, book) = (Wired::new(&ask.eps), Kept { home, mine: None, writes: true });
    let me = me.hex().to_ascii_lowercase();
    let mut out = Vec::new();
    for from in &ask.home {
        let lanes: Vec<EthLane> = eb::targets(*from).into_iter().filter_map(|to| lane_of(&ask.home, *from, Some(to)).ok()).collect();
        if lanes.is_empty() {
            continue;
        }
        let on = chains.opened(*from)?;
        let head = on.head()?;
        let start = head.saturating_sub(SCAN_BLOCKS);
        for lane in lanes {
            let known = flows(home)?;
            let (found, added) = find::scan_lane(&on, &chains, &book, &Dec, &lane, &me, start, head, &known, now).map_err(|u| chains.fault(u))?;
            out.push(Scanned { chain: *from, to: lane.to, from_block: start, to_block: head, found, added });
        }
    }
    Ok(out)
}

pub fn find_tx(home: &Home, ask: &Ask, me: &crate::key::Address, chain: u64, tx: &str, now: u64) -> Result<String, Fault> {
    let tx = tx.trim().to_ascii_lowercase();
    let me = me.hex().to_ascii_lowercase();
    let chains = Wired::new(&ask.eps);
    let on = chains.opened(chain)?;
    let got = on.receipt(&tx).map_err(|u| chains.fault(u))?.ok_or_else(|| Fault::known(Known::BridgeFindPending, tx.clone()))?;
    let from = on.sender_of(&tx).map_err(|u| chains.fault(u))?.unwrap_or_default();
    if !from.eq_ignore_ascii_case(&me) {
        return Err(Fault::known(Known::BridgeFindOther, format!("{tx} {from}")));
    }
    let kind_no = || Fault::known(Known::BridgeFindKind, tx.clone());
    if got.status != 1 {
        return Err(kind_no());
    }
    let known = flows(home)?;
    if let Some(f) = known.iter().find(|f| f.steps.iter().any(|x| x.tx.eq_ignore_ascii_case(&tx))) {
        return Ok(f.id.clone());
    }
    let mut hit: Option<(EthLane, Flow)> = None;
    for to in eb::targets(chain) {
        let Some(l) = eb::lane(chain, to) else { continue };
        if let Some(f) = find::find_one(&on, &Dec, &l, &got, &me, &tx, now).map_err(|u| chains.fault(u))? {
            hit = Some((l, f));
            break;
        }
    }
    let (lane, f) = hit.ok_or_else(kind_no)?;
    if let Err(g) = lane_of(&ask.home, lane.from, Some(lane.to)) {
        return Err(g.refusal().unwrap_or_else(kind_no));
    }
    let id = f.id.clone();
    Kept { home, mine: None, writes: true }.found(eb::STEP_DEPOSIT, &tx, f).map_err(fault_of)?;
    Ok(id)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub home: std::path::PathBuf,
    pub chains: Vec<u64>,
    pub rows: Result<Vec<Row>, Fault>,
    pub arrived: Vec<u64>,
    pub reverted: Vec<String>,
    pub gates: Vec<(u64, Gate)>,
    pub at: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reread {
    Now,
    In(u64),
    No,
}

pub fn reread(shown: Option<&Shown>, here: &std::path::Path, chains: &[u64], reading: bool, now: u64) -> Reread {
    if reading {
        return Reread::No;
    }
    let Some(s) = shown.filter(|s| s.home == here && s.chains == chains) else { return Reread::Now };
    if s.rows.as_ref().is_ok_and(|r| r.is_empty()) && !s.gates.iter().any(|(_, g)| matches!(g, Gate::Unread { .. })) {
        return Reread::No;
    }
    match REREAD_SECS.saturating_sub(now.abs_diff(s.at)) {
        0 => Reread::Now,
        left => Reread::In(left),
    }
}

impl Shown {
    pub fn gates_on(&self, chain: u64) -> Vec<&Gate> {
        self.gates.iter().filter(|(c, _)| *c == chain).map(|(_, g)| g).collect()
    }

    pub fn on(&self, chain: u64) -> Vec<&Row> {
        self.rows.as_ref().map(|r| r.iter().filter(|x| x.flow.from == chain).collect()).unwrap_or_default()
    }
}

pub fn listed(shown: &Shown, found: Option<&str>, scanned: &[Scanned]) -> (Value, bool) {
    let rows = shown.rows.as_ref().map(|r| r.iter().map(Row::face).collect()).unwrap_or_default();
    let mut m = vec![(key::FLOWS, Value::Arr(rows)), (key::SCANNED, Value::Arr(scanned.iter().map(Scanned::face).collect()))];
    if let Some(id) = found {
        m.push((key::FOUND, s(id)));
    }
    if let Err(f) = &shown.rows {
        m.push((key::UNREAD, s(&f.raw())));
    }
    (obj(m), shown.rows.is_err() || shown.rows.as_ref().is_ok_and(|r| r.iter().any(|x| x.unread.is_some())))
}

pub fn seen(home: &Home, ask: &Ask, secret: Option<&crate::key::Secret>, now: u64, writes: bool) -> Shown {
    let judged = judge_all(home, &ask.eps, secret, now, writes);
    let arrived = judged.as_ref().map(|r| r.arrived.clone()).unwrap_or_default();
    let reverted = judged.as_ref().map(|r| r.reverted.clone()).unwrap_or_default();
    let rows = judged.map(|r| r.rows);
    let live: Vec<Flow> = rows.as_ref().map(|r| r.iter().map(|x| x.flow.clone()).collect()).unwrap_or_default();
    let chains = Wired::new(&ask.eps);
    let mut gates = Vec::new();
    for from in &ask.home {
        let tos = eb::targets(*from);
        let here: Vec<u64> = tos.iter().copied().filter(|t| ask.home.contains(t)).collect();
        match (tos.first(), here.is_empty()) {
            (None, _) => continue,
            (Some(first), true) => gates.push((*from, Gate::NotHome { to: *first })),
            (Some(_), false) => {
                for to in here {
                    let g = match (gate_here(&ask.home, *from, Some(to), &live), &rows) {
                        (Err(g), _) => g,
                        (Ok(lane), Err(why)) => Gate::Unread { to: lane.to, why: why.clone() },
                        (Ok(lane), Ok(_)) => match chains.on(*from) {
                            Ok(on) => gate_on(&on, &lane),
                            Err(why) => Gate::Unread { to: lane.to, why: chains.fault((judge::E_FLOW_UNREAD.to_string(), why)) },
                        },
                    };
                    gates.push((*from, g));
                }
            }
        }
    }
    Shown { home: home.root().to_path_buf(), chains: ask.home.clone(), rows, arrived, reverted, gates, at: now }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sheet {
    pub from: u64,
    pub to: u64,
    pub typed: String,
    pub all: bool,
    pub trial: Option<(Amount, Result<Trial, String>)>,
    pub said: Option<String>,
}

impl Sheet {
    pub fn new(from: u64, to: u64) -> Sheet {
        Sheet { from, to, typed: String::new(), all: false, trial: None, said: None }
    }

    pub fn asked(&self) -> Result<Option<Amount>, String> {
        if self.all {
            return Ok(Some(Amount::All));
        }
        if self.typed.trim().is_empty() {
            return Ok(None);
        }
        wei_of(&self.typed).map(|w| Some(Amount::Wei(w))).map_err(|f| f.human().to_string())
    }

    pub fn tried(&self) -> Option<&Result<Trial, String>> {
        let asked = self.asked().ok().flatten()?;
        self.trial.as_ref().filter(|(a, _)| *a == asked).map(|(_, t)| t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(n: u128) -> [u8; 32] {
        let mut w = [0u8; 32];
        w[16..].copy_from_slice(&n.to_be_bytes());
        w
    }

    #[test]
    fn an_eth_amount_reads_to_the_wei_and_every_other_form_is_refused_by_name() {
        assert_eq!(wei_of("1").ok(), Some(10u128.pow(18)));
        assert_eq!(wei_of(" 0.5 ").ok(), Some(5 * 10u128.pow(17)), "spaces around are trimmed");
        assert_eq!(wei_of("0.000000000000000001").ok(), Some(1), "the eighteenth place is one wei");
        assert_eq!(wei_of(".25").ok(), Some(25 * 10u128.pow(16)));
        assert_eq!(wei_of("2.").ok(), Some(2 * 10u128.pow(18)));
        assert_eq!(wei_of("0").ok(), Some(0), "zero reads; the send refuses it as zero");
        let max = format!("{}.{:018}", u128::MAX / 10u128.pow(18), u128::MAX % 10u128.pow(18));
        assert_eq!(wei_of(&max).ok(), Some(u128::MAX), "the largest amount 128 bits hold");
        for bad in ["", " ", ".", "1.0000000000000000001", "-1", "1e18", "0x10", "1,5", "1.2.3", "一", "340282366920938463464"] {
            assert_eq!(wei_of(bad).err().and_then(|f| f.which()), Some(Known::BridgeAmount), "victim: a deposit of an amount the user did not type: {bad:?}");
        }
        assert_eq!(Amount::of(" all ").ok(), Some(Amount::All));
    }

    #[test]
    fn a_word_reads_to_its_decimal_wei_whole_and_back() {
        assert_eq!(decimal_of(&[0u8; 32]), "0");
        assert_eq!(decimal_of(&word(1)), "1");
        assert_eq!(decimal_of(&word(1_234_567_890_123_456_789)), "1234567890123456789");
        assert_eq!(decimal_of(&word(u128::MAX)), u128::MAX.to_string());
        assert_eq!(decimal_of(&[0xff; 32]), "115792089237316195423570985008687907853269984665640564039457584007913129639935", "a word past 128 bits is read whole");
        assert_eq!(eth_text(wei_of("1.25").expect("reads")), "1.25");
        assert_eq!(word_of("0x0de0b6b3a7640000").map(|w| decimal_of(&w)).as_deref(), Some("1000000000000000000"));
        assert_eq!(word_of("0x"), None);
        assert_eq!(word_of(&format!("0x{}", "1".repeat(65))), None);
    }

    #[test]
    fn a_record_reads_back_as_written_and_keeps_what_this_version_does_not_know() {
        let mut f: Flow = eb::deposit("ab12", 1, 10, "0xAA", "5", 7);
        eb::sent(&mut f, "0xbb");
        f.extra.push(("later".into(), Value::Obj(vec![("deep".into(), Value::Arr(vec![Value::Int(1)]))])));
        f.put("名", "值");
        let bytes = file_bytes(&[f.clone()]);
        assert_eq!(rows_of(&bytes), Some(vec![f]), "victim: a deposit in flight lost from the list after a rewrite");
        assert_eq!(rows_of(b"{\"flows\":[{\"id\":\"x\"}]}"), None, "a row short of a member is no record");
        assert_eq!(rows_of(b"[]"), None);
    }

    fn shown_at(rows: Result<Vec<Row>, Fault>, at: u64) -> Shown {
        Shown { home: "/h".into(), chains: vec![1, 10], rows, arrived: Vec::new(), reverted: Vec::new(), gates: Vec::new(), at }
    }

    fn in_flight() -> Vec<Row> {
        vec![Row { flow: eb::deposit("ab12", 1, 10, "0xAA", "5", 7), state: State::Sent, unread: None }]
    }

    #[test]
    fn an_in_flight_deposit_is_judged_again_each_thirty_seconds_and_with_none_nothing_is_read_on_a_timer() {
        let here = std::path::Path::new("/h");
        let s = shown_at(Ok(in_flight()), 1000);
        assert_eq!(reread(Some(&s), here, &[1, 10], false, 1000 + REREAD_SECS), Reread::Now);
        assert_eq!(reread(Some(&s), here, &[1, 10], false, 1010), Reread::In(REREAD_SECS - 10), "victim: a user watching an arrived deposit that never leaves the list");
        assert_eq!(reread(Some(&s), here, &[1, 10], true, 5000), Reread::No, "a read still running is not started again");
        assert_eq!(reread(Some(&shown_at(Ok(Vec::new()), 1000)), here, &[1, 10], false, 9000), Reread::No);
        assert_eq!(reread(Some(&shown_at(Ok(Vec::new()), 1000)), here, &[1, 10, 42_161], false, 1001), Reread::Now, "a chain added is read at once");
        assert_eq!(reread(Some(&shown_at(Ok(Vec::new()), 1000)), std::path::Path::new("/other"), &[1, 10], false, 1001), Reread::Now, "another home is read at once");
        assert_eq!(reread(None, here, &[1, 10], false, 0), Reread::Now);
        let mut unread = shown_at(Ok(Vec::new()), 1000);
        unread.gates = vec![(1, Gate::Unread { to: 10, why: Fault::known(Known::Unreachable, "x".to_string()) })];
        assert_eq!(reread(Some(&unread), here, &[1, 10], false, 1000 + REREAD_SECS), Reread::Now, "victim: one whose node did not answer as the network page opened, left with the deposit key grey");
        assert_eq!(reread(Some(&unread), here, &[1, 10], false, 1010), Reread::In(REREAD_SECS - 10), "an unread gate is read again on the same beat");
        let mut absent = shown_at(Ok(Vec::new()), 1000);
        absent.gates = vec![(1, Gate::NoBridge { to: 10 })];
        assert_eq!(reread(Some(&absent), here, &[1, 10], false, 9000), Reread::No, "a bridge read and found absent is not read on a timer");
    }

    #[test]
    fn the_copy_key_is_handed_on_the_rows_one_goes_to_look_up() {
        for (s, given) in [(State::Signing, false), (State::Sent, false), (State::Arriving, false), (State::Late, true), (State::Unfinished, true), (State::Failed, true)] {
            assert_eq!(hands_tx(s), given, "{s:?}; victim: one whose deposit did not arrive and who goes to an explorer with its hash");
        }
    }

    #[test]
    fn the_route_is_chosen_from_the_chains_of_the_home_and_every_gate_is_named() {
        assert_eq!(from_of(&[1, 10], Some(1)), Some(1));
        assert_eq!(from_of(&[10, 1], Some(10)), Some(1), "an L2 writing chain deposits from the mainnet in the home");
        assert_eq!(from_of(&[10, 42_161], Some(10)), None);
        assert_eq!(lane_of(&[1, 10], 1, None).map(|l| l.to), Ok(10));
        assert_eq!(lane_of(&[1, 42_161], 1, None).map(|l| l.to), Ok(42_161));
        assert_eq!(lane_of(&[1], 1, None), Err(Gate::NotHome { to: 10 }));
        assert_eq!(lane_of(&[1, 10], 1, Some(42_161)), Err(Gate::NotHome { to: 42_161 }));
        assert_eq!(lane_of(&[1, 10], 10, None), Err(Gate::NoLane));
        assert_eq!(lane_of(&[1, 10], 1, Some(11_155_420)), Err(Gate::NoLane));
        assert_eq!(lane_of(&[11_155_111, 11_155_420], 11_155_111, None).map(|l| l.to), Ok(11_155_420));
        let live = vec![eb::deposit::<Value>("f", 1, 10, "0xaa", "5", 7)];
        assert_eq!(gate_here(&[1, 10, 42_161], 1, None, &live), Err(Gate::InFlight { to: 10 }));
        assert_eq!(gate_here(&[1, 10, 42_161], 1, Some(42_161), &live).map(|l| l.to), Ok(42_161), "one deposit in flight holds its own route only");
        for (g, k) in [(Gate::NoLane, Known::BridgeNoLane), (Gate::NotHome { to: 10 }, Known::BridgeNotHome), (Gate::NoBridge { to: 10 }, Known::BridgeNoBridge), (Gate::InFlight { to: 10 }, Known::BridgeInFlight), (Gate::Unread { to: 10, why: Fault::known(Known::Unreachable, "x".to_string()) }, Known::BridgeUnread)] {
            assert_eq!(g.refusal().and_then(|f| f.which()), Some(k));
        }
        assert!(Gate::Open { to: 10 }.refusal().is_none());
    }
}
