use crate::endpoints::{self, distinct_places, Disagreement};
use crate::rpc::Trouble;
use crate::wire::{self, W};
use std::time::Duration;
use zikaron::json::Value;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Rule {
    Same,
    Facts(Facts),
    Reached,
    Most(Option<&'static str>),
    Middle(Statistic),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Statistic {
    PaidTip,
}

impl Statistic {
    pub fn facts(self, tables: &FactTables) -> Facts {
        match self {
            Statistic::PaidTip => compared(tables.fee_history, &FEE_HISTORY_FACTS),
        }
    }

    pub fn of(self, v: &Value) -> Option<u128> {
        match self {
            Statistic::PaidTip => crate::send::tip_of(v).map(u128::from),
        }
    }
}

pub const BLOCK_FACTS: [&str; 1] = ["baseFeePerGas"];

pub const FEE_HISTORY_FACTS: [&str; 1] = ["reward"];

pub const TX_FACTS: [&str; 3] = ["blockNumber", "from", "input"];

pub const RECEIPT_FACTS: [&str; 2] = ["blockNumber", "status"];

pub const RECEIPT_MAYBE: [&str; 1] = ["l1Fee"];

pub type Facts = Vec<&'static str>;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct FactTables {
    pub block: &'static [&'static str],
    pub fee_history: &'static [&'static str],
    pub tx: &'static [&'static str],
    pub receipt: &'static [&'static str],
    pub receipt_maybe: &'static [&'static str],
    pub receipt_logs: &'static [&'static str],
}

fn compared(given: &[&'static str], own: &[&'static str]) -> Facts {
    if given.is_empty() { own.to_vec() } else { given.to_vec() }
}

pub const NOT_YET_METHODS: [&str; 2] = ["eth_getTransactionByHash", "eth_getTransactionReceipt"];

pub const NOT_YET_PAUSES: [Duration; 4] = [Duration::from_millis(500), Duration::from_millis(1500), Duration::from_secs(4), Duration::from_secs(7)];

fn not_yet(method: &str, v: &Value) -> bool {
    matches!(v, Value::Null) || (NOT_YET_METHODS.contains(&method) && matches!(v.member("blockNumber"), Some(Value::Null)))
}

pub fn reached<T: AsRef<str>, H: Ord + Copy>(heights: &[(T, H)]) -> Option<(usize, H)> {
    let all = distinct_places(heights.iter().map(|(n, _)| n.as_ref()));
    let need = all.min(2);
    let mut order: Vec<usize> = (0..heights.len()).collect();
    order.sort_by(|a, b| heights[*b].1.cmp(&heights[*a].1));
    let mut seen: Vec<&str> = Vec::new();
    for i in order {
        seen.push(heights[i].0.as_ref());
        if need > 0 && distinct_places(seen.iter().copied()) >= need {
            return Some((i, heights[i].1));
        }
    }
    None
}

pub fn maybe_of(tables: &FactTables, method: &str) -> Facts {
    match method {
        "eth_getTransactionReceipt" => compared(tables.receipt_maybe, &RECEIPT_MAYBE),
        _ => Vec::new(),
    }
}

pub fn facts_of(tables: &FactTables, method: &str, params: &Value) -> Option<Facts> {
    match rule_of(tables, method, params) {
        Rule::Facts(mut facts) => {
            facts.extend(maybe_of(tables, method));
            facts.sort_unstable();
            facts.dedup();
            Some(facts)
        }
        Rule::Middle(s) => Some(s.facts(tables)),
        _ => None,
    }
}

pub fn read_named(facts: &[&str], w: &W) -> Option<Value> {
    wire::to_core(&wire::project(w, facts))
}

pub fn judge_named(facts: &[&str], answers: Vec<(String, Result<W, Missing>)>) -> Result<Judged, NoReading> {
    let mut runs: Vec<Named> = Vec::new();
    let mut missing: Vec<(String, Missing)> = Vec::new();
    for (name, got) in answers {
        match got.map(|w| read_named(facts, &w).ok_or_else(|| Missing::Unreadable(wire::write(&w)))) {
            Ok(Ok(v)) => runs.push((name, v)),
            Ok(Err(m)) | Err(m) => missing.push((name, m)),
        }
    }
    if runs.is_empty() {
        return Err(NoReading::NoneAnswered(missing));
    }
    let (later, has): (Vec<Named>, Vec<Named>) = runs.into_iter().partition(|(_, v)| matches!(v, Value::Null) || matches!(v.member("blockNumber"), Some(Value::Null)));
    let (runs, later) = if has.is_empty() { (later, Vec::new()) } else { (has, later) };
    let names: Vec<String> = runs.iter().map(|(n, _)| n.clone()).collect();
    match endpoints::agree(runs) {
        Ok(r) if !later.is_empty() && distinct_places(r.sources.iter().map(String::as_str)) < 2 => Err(NoReading::NotYet { has: r.sources, not_yet: later.into_iter().map(|(n, _)| n).collect() }),
        Ok(r) => {
            let differed = endpoints::left_out(&names, &r);
            Ok(stood(Judged { value: r.fragment, single_source: r.single_source, sources: r.sources, missing, differed }))
        }
        Err(d) => Err(NoReading::Differ(d)),
    }
}

pub fn read_as_decided(tables: &FactTables, method: &str, params: &Value, w: &W) -> Option<Value> {
    match facts_of(tables, method, params) {
        Some(facts) => wire::to_core(&log_facts(tables, method, wire::project(w, &facts))),
        None => wire::to_core(w),
    }
}

fn log_facts(tables: &FactTables, method: &str, mut read: W) -> W {
    if method != "eth_getTransactionReceipt" || tables.receipt_logs.is_empty() {
        return read;
    }
    if let wire::Body::Obj(members) = &mut read.body {
        for logs in members.iter_mut().filter(|(k, _)| k == "logs").map(|(_, v)| v) {
            if let wire::Body::Arr(all) = &mut logs.body {
                for log in all.iter_mut() {
                    *log = wire::project(log, tables.receipt_logs);
                }
            }
        }
    }
    read
}

pub fn rule_of(tables: &FactTables, method: &str, params: &Value) -> Rule {
    let first = match params {
        Value::Arr(a) => a.first(),
        _ => None,
    };
    match method {
        "eth_blockNumber" => Rule::Reached,
        "eth_getTransactionCount" => Rule::Most(None),
        "eth_estimateGas" => Rule::Most(None),
        "eth_getBlockByNumber" if matches!(first, Some(Value::Str(s)) if s == "latest") => Rule::Most(Some("number")),
        "eth_getBlockByNumber" => Rule::Facts(compared(tables.block, &BLOCK_FACTS)),
        "eth_feeHistory" => Rule::Middle(Statistic::PaidTip),
        "eth_getTransactionByHash" => Rule::Facts(compared(tables.tx, &TX_FACTS)),
        "eth_getTransactionReceipt" => {
            let mut facts = compared(tables.receipt, &RECEIPT_FACTS);
            if !tables.receipt_logs.is_empty() && !facts.contains(&"logs") {
                facts.push("logs");
            }
            Rule::Facts(facts)
        }
        _ => Rule::Same,
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Missing {
    Trouble(Trouble),
    Unreadable(String),
}

impl From<Trouble> for Missing {
    fn from(t: Trouble) -> Missing {
        Missing::Trouble(t)
    }
}

enum Read {
    Value(Value),
    Shapeless(String),
    NotNumber(String),
}

fn read_by_rule(tables: &FactTables, method: &str, params: &Value, w: &W) -> Read {
    let rule = rule_of(tables, method, params);
    let Some(v) = read_as_decided(tables, method, params, w) else { return Read::Shapeless(wire::write(w)) };
    if matches!(rule, Rule::Reached | Rule::Most(_) | Rule::Middle(_)) && number_of(&rule, &v).is_none() {
        return Read::NotNumber(String::from_utf8_lossy(&zikaron::json::canon_bytes(&v)).into_owned());
    }
    Read::Value(v)
}

fn number_of(rule: &Rule, v: &Value) -> Option<u128> {
    match rule {
        Rule::Most(Some(member)) => v.member(member).and_then(quantity),
        Rule::Middle(s) => s.of(v),
        _ => quantity(v),
    }
}

pub fn unreadable(tables: &FactTables, method: &str, params: &Value, w: &W) -> Option<Missing> {
    match read_by_rule(tables, method, params, w) {
        Read::Value(_) => None,
        Read::NotNumber(_) if matches!(rule_of(tables, method, params), Rule::Middle(_)) => None,
        Read::Shapeless(text) | Read::NotNumber(text) => Some(Missing::Unreadable(text)),
    }
}

#[derive(Clone, Debug)]
pub struct Judged {
    pub value: Value,
    pub sources: Vec<String>,
    pub missing: Vec<(String, Missing)>,
    pub single_source: bool,
    pub differed: Vec<String>,
}

#[derive(Clone, Debug)]
pub enum NoReading {
    NoneAnswered(Vec<(String, Missing)>),
    Differ(Disagreement),
    NotYet { has: Vec<String>, not_yet: Vec<String> },
}

type Named = (String, Value);

fn quantity(v: &Value) -> Option<u128> {
    let s = v.as_str()?.strip_prefix("0x")?;
    if s.is_empty() || s.len() > 32 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u128::from_str_radix(s, 16).ok()
}

pub fn judge_read(tables: &FactTables, method: &str, params: &Value, answers: Vec<(String, Result<W, Missing>)>) -> Result<Judged, NoReading> {
    judged(tables, method, params, answers, true)
}

pub fn judge_settled(tables: &FactTables, method: &str, params: &Value, answers: Vec<(String, Result<W, Missing>)>) -> Result<Judged, NoReading> {
    judged(tables, method, params, answers, false)
}

fn judged(tables: &FactTables, method: &str, params: &Value, answers: Vec<(String, Result<W, Missing>)>, waiting: bool) -> Result<Judged, NoReading> {
    let rule = rule_of(tables, method, params);
    let mut read: Vec<(String, Value)> = Vec::new();
    let mut missing: Vec<(String, Missing)> = Vec::new();
    let mut not_numbers: Vec<(String, Missing)> = Vec::new();
    for (name, got) in answers {
        match got {
            Err(m) => missing.push((name, m)),
            Ok(w) => match read_by_rule(tables, method, params, &w) {
                Read::Value(v) => read.push((name, v)),
                Read::Shapeless(text) => missing.push((name, Missing::Unreadable(text))),
                Read::NotNumber(text) => not_numbers.push((name, Missing::Unreadable(text))),
            },
        }
    }
    missing.extend(not_numbers);
    let behind: Vec<String> = if waiting && crate::action::names_a_block(method, params) { missing.iter().filter(|(_, m)| matches!(m, Missing::Trouble(t) if crate::said::block_not_there(t))).map(|(n, _)| n.clone()).collect() } else { Vec::new() };
    if matches!(rule, Rule::Reached | Rule::Most(_) | Rule::Middle(_)) {
        let good = read;
        let key = |v: &Value| number_of(&rule, v);
        let chosen = match &rule {
            Rule::Reached => {
                let heights: Vec<(&str, u128)> = good.iter().map(|(n, v)| (n.as_str(), key(v).unwrap_or(0))).collect();
                reached(&heights).and_then(|(i, _)| good.get(i))
            }
            Rule::Middle(_) => {
                let mut order: Vec<&Named> = good.iter().collect();
                order.sort_by_key(|(_, v)| key(v));
                order.get(order.len().saturating_sub(1) / 2).copied()
            }
            _ => good.iter().max_by_key(|(_, v)| key(v)),
        };
        let Some((_, value)) = chosen else { return Err(NoReading::NoneAnswered(missing)) };
        let sources: Vec<String> = good.iter().map(|(n, _)| n.clone()).collect();
        let single_source = distinct_places(sources.iter().map(String::as_str)) < 2;
        return Ok(stood(Judged { value: value.clone(), sources, missing, single_source, differed: Vec::new() }));
    }
    if read.is_empty() {
        return Err(NoReading::NoneAnswered(missing));
    }
    let (later, has): (Vec<Named>, Vec<Named>) = read.into_iter().partition(|(_, v)| not_yet(method, v));
    if has.is_empty() {
        if later.iter().any(|(_, v)| matches!(v, Value::Null)) && later.iter().any(|(_, v)| !matches!(v, Value::Null)) {
            let sources: Vec<String> = later.iter().map(|(n, _)| n.clone()).collect();
            let single_source = distinct_places(sources.iter().map(String::as_str)) < 2;
            return Ok(stood(Judged { value: Value::Null, sources, missing, single_source, differed: Vec::new() }));
        }
        let names: Vec<String> = later.iter().map(|(n, _)| n.clone()).collect();
        let runs: Vec<(String, Value)> = match &rule {
            Rule::Facts(facts) => later.into_iter().map(|(n, v)| (n, endpoints::project(&v, &facts))).collect(),
            _ => later,
        };
        return match endpoints::agree(runs) {
            Ok(r) => {
                let differed = endpoints::left_out(&names, &r);
                Ok(stood(Judged { value: r.fragment, single_source: r.single_source, sources: r.sources, missing, differed }))
            }
            Err(d) => Err(NoReading::Differ(d)),
        };
    }
    let whole: Vec<Named> = if maybe_of(tables, method).is_empty() { Vec::new() } else { has.clone() };
    let runs: Vec<(String, Value)> = match &rule {
        Rule::Facts(facts) => has.into_iter().map(|(n, v)| (n, endpoints::project(&v, &facts))).collect(),
        _ => has,
    };
    let names: Vec<String> = runs.iter().map(|(n, _)| n.clone()).collect();
    let waits = |sources: &[String]| (waiting || NOT_YET_METHODS.contains(&method)) && (!later.is_empty() || !behind.is_empty()) && distinct_places(sources.iter().map(String::as_str)) < 2;
    match endpoints::agree(runs) {
        Ok(r) if waits(&r.sources) => Err(NoReading::NotYet { has: r.sources, not_yet: later.into_iter().map(|(n, _)| n).chain(behind).collect() }),
        Ok(r) => {
            let differed = endpoints::left_out(&names, &r);
            let value = with_maybe(tables, method, r.fragment, &whole, &r.sources);
            Ok(stood(Judged { value, single_source: r.single_source, sources: r.sources, missing, differed }))
        }
        Err(_) if NOT_YET_METHODS.contains(&method) && !later.is_empty() => Err(NoReading::NotYet { has: names, not_yet: later.into_iter().map(|(n, _)| n).collect() }),
        Err(d) => Err(NoReading::Differ(d)),
    }
}

fn with_maybe(tables: &FactTables, method: &str, fragment: Value, whole: &[Named], sources: &[String]) -> Value {
    let Value::Obj(mut kept) = fragment else { return fragment };
    for f in maybe_of(tables, method) {
        let carried: Vec<(&str, &Value)> = whole.iter().filter(|(n, _)| sources.contains(n)).filter_map(|(n, v)| v.member(f).map(|x| (n.as_str(), x))).collect();
        let Some((_, first)) = carried.first() else { continue };
        if carried.iter().all(|(_, v)| v == first) && distinct_places(carried.iter().map(|(n, _)| *n)) >= 2 {
            kept.push((f.to_string(), (*first).clone()));
        }
    }
    kept.sort_by(|a, b| a.0.cmp(&b.0));
    Value::Obj(kept)
}

fn stood(j: Judged) -> Judged {
    if j.single_source {
        return j;
    }
    Judged { missing: Vec::new(), differed: Vec::new(), ..j }
}

pub fn enough(tables: &FactTables, method: &str, params: &Value, arrived: &[(String, Result<W, Missing>)], floor: Option<u64>) -> bool {
    let rule = rule_of(tables, method, params);
    let read: Vec<(&str, Value)> = arrived
        .iter()
        .filter_map(|(n, a)| match a {
            Ok(w) => match read_by_rule(tables, method, params, w) {
                Read::Value(v) => Some((n.as_str(), v)),
                _ => None,
            },
            Err(_) => None,
        })
        .collect();
    match &rule {
        Rule::Reached | Rule::Most(_) | Rule::Middle(_) => {
            let numbered = read.iter().filter(|(_, v)| number_of(&rule, v).is_some_and(|x| floor.is_none_or(|f| x >= u128::from(f)))).map(|(n, _)| *n);
            distinct_places(numbered) >= 2
        }
        _ => {
            let answered: Vec<&(&str, Value)> = read.iter().filter(|(_, v)| !not_yet(method, v)).collect();
            let facts: Vec<(&str, Vec<u8>)> = answered.iter().map(|(n, v)| (*n, zikaron::json::canon_bytes(&match &rule { Rule::Facts(f) => endpoints::project(v, f), _ => v.clone() }))).collect();
            let Some(at) = alike_among(&facts) else { return false };
            let alike: Vec<(&str, &Value)> = answered.iter().zip(&facts).filter(|(_, (_, b))| *b == facts[at].1).map(|((n, v), _)| (*n, v)).collect();
            maybe_of(tables, method).iter().all(|f| maybe_settled(f, &alike))
        }
    }
}

fn maybe_settled(field: &str, alike: &[(&str, &Value)]) -> bool {
    let carried: Vec<(&str, &Value)> = alike.iter().filter_map(|(n, v)| v.member(field).map(|x| (*n, x))).collect();
    carried.is_empty() || carried.len() == alike.len() || carried.iter().any(|(_, x)| distinct_places(carried.iter().filter(|(_, y)| y == x).map(|(n, _)| *n)) >= 2)
}

pub fn two_places_alike<N: AsRef<str>>(answers: &[(N, Vec<u8>)]) -> bool {
    alike_among(answers).is_some()
}

pub fn alike_among<N: AsRef<str>>(answers: &[(N, Vec<u8>)]) -> Option<usize> {
    answers.iter().position(|(_, b)| distinct_places(answers.iter().filter(|(_, x)| x == b).map(|(n, _)| n.as_ref())) >= 2)
}
