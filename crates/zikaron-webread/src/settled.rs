use crate::wire::W;
use zikaron::json::{self, Value};

pub const MARGIN: u64 = 64;

pub const MARGIN_MS: u64 = MARGIN * crate::deploy::BLOCK_MS_UNLISTED;

pub fn margin_of(chain: u64) -> u64 {
    crate::deploy::blocks_in(chain, MARGIN_MS)
}

pub const FORM: &str = "zikaron.settled-logs/2";

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Key {
    pub chain: u64,
    pub nodes: String,
    pub filter: String,
}

pub fn nodes_of<'a>(places: impl IntoIterator<Item = &'a str>) -> String {
    let mut p: Vec<&str> = places.into_iter().collect();
    p.sort_unstable();
    p.dedup();
    p.join(" ")
}

pub fn places_in(nodes: &str) -> usize {
    nodes.split(' ').filter(|p| !p.is_empty()).count()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub from: u64,
    pub settled: u64,
    pub logs: Vec<W>,
    pub single_source: bool,
}

pub fn block_of(log: &W) -> Option<u64> {
    log.member("blockNumber").and_then(crate::tx::hex_qty)
}

fn int(x: Option<&Value>) -> Option<u64> {
    match x {
        Some(Value::Int(n)) => Some(*n),
        _ => None,
    }
}

pub fn part_of(key: &Key) -> String {
    let named = json::canon_bytes(&Value::Obj(vec![("chainId".into(), Value::Int(key.chain)), ("filter".into(), Value::Str(key.filter.clone())), ("nodes".into(), Value::Str(key.nodes.clone()))]));
    let d = zikaron::cryptox::sha256(&named);
    zikaron::hexfmt::encode(&d[..16]).trim_start_matches("0x").to_string()
}

pub fn render_entry(key: &Key, e: &Entry) -> Vec<u8> {
    json::canon_bytes(&Value::Obj(vec![
        ("chainId".into(), Value::Int(key.chain)),
        ("filter".into(), Value::Str(key.filter.clone())),
        ("form".into(), Value::Str(FORM.into())),
        ("from".into(), Value::Int(e.from)),
        ("logs".into(), Value::Arr(e.logs.iter().map(|l| Value::Str(crate::wire::write(l))).collect())),
        ("nodes".into(), Value::Str(key.nodes.clone())),
        ("settled".into(), Value::Int(e.settled)),
        ("singleSource".into(), Value::Bool(e.single_source)),
    ]))
}

pub fn parse_entry(b: &[u8]) -> Option<(Key, Entry)> {
    let e = json::parse(b).ok()?;
    if e.member("form").and_then(Value::as_str) != Some(FORM) {
        return None;
    }
    let key = Key { chain: int(e.member("chainId"))?, nodes: e.member("nodes")?.as_str()?.to_string(), filter: e.member("filter")?.as_str()?.to_string() };
    let (from, settled) = (int(e.member("from"))?, int(e.member("settled"))?);
    let single_source = match e.member("singleSource") {
        Some(Value::Bool(b)) => *b,
        _ => return None,
    };
    let logs: Vec<W> = e.member("logs")?.as_arr()?.iter().map(|l| crate::wire::parse(l.as_str()?.as_bytes())).collect::<Option<_>>()?;
    if settled < from || logs.iter().any(|l| !block_of(l).is_some_and(|b| (from..=settled).contains(&b))) {
        return None;
    }
    Some((key, Entry { from, settled, logs, single_source }))
}

pub(crate) fn carried_on(kept: Option<&Entry>, e: &Entry, base: Option<(u64, u64)>) -> Option<Entry> {
    if let Some((from, settled)) = base {
        if !kept.is_some_and(|h| h.from == from && h.settled >= settled) {
            return None;
        }
    }
    match kept {
        Some(h) if h.from <= e.from && h.settled >= e.settled => None,
        _ => Some(e.clone()),
    }
}

#[derive(Clone, Debug)]
pub struct Settling {
    pub key: Key,
    pub entry: Option<Entry>,
    pub served_single: bool,
    pub base: Option<(u64, u64)>,
    pub indexed: bool,
}

pub const LOG_FACTS: [&str; 8] = ["address", "blockHash", "blockNumber", "data", "logIndex", "topics", "transactionHash", "transactionIndex"];

pub fn same_logs(a: &[W], b: &[W]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| crate::wire::write(&crate::wire::project(x, &LOG_FACTS)) == crate::wire::write(&crate::wire::project(y, &LOG_FACTS)))
}

pub(crate) fn decided(runs: &[Vec<Settling>], held_back: &[u64]) -> Vec<(Key, Entry, Option<(u64, u64)>)> {
    let mut out = Vec::new();
    let mut keys: Vec<&Key> = runs.iter().flatten().filter(|s| s.entry.is_some()).map(|s| &s.key).collect();
    keys.sort();
    keys.dedup();
    for key in keys {
        let settlings: Vec<&Settling> = runs.iter().filter_map(|r| r.iter().find(|s| &s.key == key)).filter(|s| s.entry.is_some()).collect();
        let said: Vec<&Entry> = settlings.iter().filter_map(|s| s.entry.as_ref()).collect();
        let Some(first) = said.first() else { continue };
        let base = settlings.first().and_then(|s| s.base);
        if places_in(&key.nodes) < 2 {
            out.push((key.clone(), Entry { single_source: true, ..(*first).clone() }, base));
            continue;
        }
        let read_it = runs.iter().filter(|r| r.iter().any(|s| &s.key == key)).count();
        let alike = said.len() == read_it && said.iter().all(|e| e.from == first.from && e.settled == first.settled && same_logs(&e.logs, &first.logs));
        if alike && !held_back.contains(&key.chain) {
            let single_source = read_it < 2 || settlings.iter().any(|s| s.served_single);
            out.push((key.clone(), Entry { single_source, ..(*first).clone() }, base));
        }
    }
    out
}
