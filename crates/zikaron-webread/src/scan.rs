use crate::rpc::{Broke, Trouble};
use crate::tx;
use crate::wire::W;
use zikaron::hexfmt;
use zikaron::json::Value;

pub const OVER_ASKS: &str = "OVER_ASKS";

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Refusal {
    pub chain: u64,
    pub asked: Asked,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Asked {
    Declined { method: String, said: String, width: Option<(u64, u64)> },
    Broke { method: String, broke: Broke },
    NotLogs,
    OverAsks { cap: u64, said: Option<String> },
    NoAddress,
}

impl Asked {
    pub fn evidence(&self) -> String {
        match self {
            Asked::Declined { method, said, .. } => format!("{method} {said}"),
            Asked::Broke { method, broke } => format!("{method} {}", broke.evidence()),
            Asked::NotLogs => "eth_getLogs NOT_LOGS".to_string(),
            Asked::OverAsks { cap, said: None } => format!("eth_getLogs {OVER_ASKS} {cap}"),
            Asked::OverAsks { cap, said: Some(said) } => format!("eth_getLogs {OVER_ASKS} {cap} {said}"),
            Asked::NoAddress => "eth_getLogs NO_ADDRESS".to_string(),
        }
    }
}

impl Refusal {
    pub fn cut(&self) -> bool {
        matches!(self.asked, Asked::Declined { width: Some(_), .. })
    }

    pub fn detail(&self) -> String {
        format!("chain {} {}", self.chain, self.asked.evidence())
    }
}

pub fn endpoint_serves(served: &W, declared: u64) -> bool {
    chain_served(served) == Some(declared)
}

pub fn chain_served(served: &W) -> Option<u64> {
    tx::hex_qty(served)
}

pub fn serves_another(served: Option<u64>, given: u64) -> Option<u64> {
    served.filter(|s| *s != given)
}

pub fn hex_quantity(x: u64) -> String {
    format!("0x{x:x}")
}

pub(crate) fn hex20(a: &[u8; 20]) -> String {
    hexfmt::encode(a)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogFilter {
    pub addresses: Vec<[u8; 20]>,
    pub topics: Vec<Topic>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Topic {
    Any,
    One([u8; 32]),
    AnyOf(Vec<[u8; 32]>),
}

impl LogFilter {
    pub fn at(&self, from: u64, to: u64) -> Value {
        let topic = |t: &Topic| match t {
            Topic::Any => Value::Null,
            Topic::One(x) => Value::Str(hexfmt::encode(x)),
            Topic::AnyOf(xs) => Value::Arr(xs.iter().map(|x| Value::Str(hexfmt::encode(x))).collect()),
        };
        Value::Obj(vec![
            ("address".into(), Value::Arr(self.addresses.iter().map(|r| Value::Str(hex20(r))).collect())),
            ("fromBlock".into(), Value::Str(hex_quantity(from))),
            ("toBlock".into(), Value::Str(hex_quantity(to))),
            ("topics".into(), Value::Arr(self.topics.iter().map(topic).collect())),
        ])
    }
}

pub const SUBJECT_GROUP: usize = 32;

pub fn subject_groups(filter: &LogFilter) -> Vec<LogFilter> {
    let Some(at) = filter.topics.iter().position(|t| matches!(t, Topic::AnyOf(xs) if xs.len() > SUBJECT_GROUP)) else { return vec![filter.clone()] };
    let Topic::AnyOf(xs) = &filter.topics[at] else { return vec![filter.clone()] };
    let mut once: Vec<[u8; 32]> = Vec::new();
    for x in xs {
        if !once.contains(x) {
            once.push(*x);
        }
    }
    if once.len() <= SUBJECT_GROUP {
        return vec![filter.clone()];
    }
    once.chunks(SUBJECT_GROUP)
        .map(|g| {
            let mut f = filter.clone();
            f.topics[at] = Topic::AnyOf(g.to_vec());
            f
        })
        .collect()
}

pub(crate) fn merged(parts: Vec<Vec<W>>) -> Vec<W> {
    let mut all: Vec<W> = parts.into_iter().flatten().collect();
    let index = |l: &W| l.member("logIndex").and_then(crate::tx::hex_qty).unwrap_or(0);
    all.sort_by_key(|l| (crate::settled::block_of(l).unwrap_or(0), index(l)));
    all
}

pub(crate) fn logs_question(filter: &LogFilter, from: u64, to: u64) -> Value {
    Value::Arr(vec![filter.at(from, to)])
}

pub(crate) fn block_params(n: u64) -> Vec<Value> {
    vec![Value::Str(hex_quantity(n)), Value::Bool(false)]
}

pub(crate) fn span_of(from: u64, to: u64) -> u64 {
    to.saturating_sub(from).saturating_add(1)
}

pub(crate) fn logs_bytes(logs: &[W]) -> Vec<u8> {
    logs.iter().flat_map(|l| crate::wire::write(&crate::wire::project(l, &crate::settled::LOG_FACTS)).into_bytes().into_iter().chain(std::iter::once(b'\n'))).collect()
}

#[derive(Clone, Debug)]
pub struct AgreedLogs {
    pub logs: Vec<W>,
    pub answered: usize,
    pub agreed: bool,
    pub refused: Vec<(String, Refusal)>,
    pub by_index: bool,
}

pub(crate) fn filter_key(filter: &LogFilter) -> String {
    let at = filter.at(0, 0);
    let kept = match at {
        Value::Obj(ms) => Value::Obj(ms.into_iter().filter(|(k, _)| k == "address" || k == "topics").collect()),
        other => other,
    };
    String::from_utf8(zikaron::json::canon_bytes(&kept)).unwrap_or_default()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexMiss {
    pub chain: u64,
    pub node: String,
    pub method: &'static str,
    pub said: IndexSaid,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IndexSaid {
    Trouble(Trouble),
    OtherChain(String),
    NotNumber,
    NotLogs,
    Unopened,
    Behind { head: u64 },
}

pub const LOG_INDEX: &str = "LOG_INDEX";

impl IndexMiss {
    pub fn evidence(&self) -> String {
        let said = match &self.said {
            IndexSaid::Trouble(Trouble::Node(s)) => s.clone(),
            IndexSaid::Trouble(Trouble::Transport(b)) => b.evidence(),
            IndexSaid::OtherChain(served) => format!("chain {} served {served}", self.chain),
            IndexSaid::NotNumber => "NOT_NUMBER".to_string(),
            IndexSaid::NotLogs => "NOT_LOGS".to_string(),
            IndexSaid::Unopened => "NOT_ADDRESS".to_string(),
            IndexSaid::Behind { head } => format!("BEHIND {head}"),
        };
        format!("{} {LOG_INDEX} {} {said}", crate::address::sayable(&self.node), self.method)
    }
}

#[derive(Debug)]
pub struct FromIndex {
    pub logs: Vec<W>,
    pub through: u64,
}

pub(crate) enum Unindexed {
    Missed(&'static str, IndexSaid),
}

pub(crate) fn logs_to(logs: &[W], through: u64) -> Vec<W> {
    logs.iter().filter(|l| crate::settled::block_of(l).is_some_and(|b| b <= through)).cloned().collect()
}

pub const INDEX_TAIL_FLOOR_MS: u64 = 13_000;

pub const INDEX_TAIL_CEILING_MS: u64 = 60_000;

pub fn index_tail_pauses(chain: u64, behind: u64) -> Vec<std::time::Duration> {
    let budget = behind.saturating_mul(crate::deploy::block_ms(chain)).saturating_mul(2).clamp(INDEX_TAIL_FLOOR_MS, INDEX_TAIL_CEILING_MS);
    let mut out: Vec<std::time::Duration> = Vec::new();
    let mut spent = 0u64;
    let base = crate::judge::NOT_YET_PAUSES;
    let mut next = base.iter().copied().chain(std::iter::repeat(base[base.len() - 1]));
    while spent < budget {
        let Some(p) = next.next() else { break };
        spent = spent.saturating_add(p.as_millis() as u64);
        out.push(p);
    }
    out
}

pub(crate) enum Cut {
    Over { cap: u64, said: Option<String> },
    NotLogs,
    Refused(Trouble),
}
