use crate::deploy::{self, Row};
use crate::reads::{all, Asker, Part};
use crate::site::Site;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use zikaron::cryptox::keccak256;
use zikaron::hexfmt;
use zikaron::json::Value;
use zikaron::tokens::Verdict;
use zikaron_ledger::face::{self, Basis};
use zikaron_ledger::{basis, book};
use zikaron_webread::endpoints::distinct_places;
use zikaron_webread::proof::{self, Header};
use zikaron_webread::rpc::Trouble as Raw;
use zikaron_webread::scan::{LogFilter, Topic};
use zikaron_webread::trouble::{said, Code, Trouble, Why};
use zikaron_webread::wire::{self, W};
use zikaron_webread::{judge::Missing, tx, LogsSaid, Outcome, Question, Said, Silence, Table, Told};

const ANCHORED: &str = "Anchored(address,bytes32)";
const ACCEDED: &str = "Acceded(address,address,address)";
const REVOKED: &str = "Revoked(address,bytes32)";
const AT_ONCE: usize = 8;

type Word = [u8; 32];
type Address = [u8; 20];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fact {
    pub sender: Address,
    pub hash: Word,
    pub time: u64,
    pub verdict: Verdict,
    pub input: Vec<u8>,
}

pub type Known = Rc<RefCell<BTreeMap<(Word, Word, u64), Fact>>>;

#[derive(Clone)]
pub struct Lane {
    pub site: Rc<Site>,
    pub row: Row,
    pub table: Table,
    pub known: Known,
}

impl Lane {
    pub fn of(site: &Site, known: Known) -> Option<Lane> {
        Some(Lane { row: site.row()?, table: site.table(), site: Rc::new(site.clone()), known })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Tally {
    heard: BTreeSet<usize>,
    silent: BTreeSet<usize>,
    alone: bool,
    beside: BTreeSet<usize>,
}

impl Tally {
    fn add(&mut self, other: Tally) {
        self.heard.extend(other.heard);
        self.silent.extend(other.silent);
        self.alone |= other.alone;
        self.beside.extend(other.beside);
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Read {
    pub state: &'static str,
    pub agreed: usize,
    pub silent: Vec<String>,
    pub at: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Missed {
    pub apart: bool,
    pub why: String,
}

fn in_words(w: &Why) -> String {
    match w {
        Why::Each(all) => all.iter().map(in_words).collect::<Vec<_>>().join("; "),
        Why::Node { node, trouble } => {
            let words = match trouble {
                Raw::Node(said) => wire::parse(said.as_bytes()).and_then(|v| v.member("message")?.as_str().map(str::to_string)).unwrap_or_else(|| said.clone()),
                Raw::Transport(b) => b.evidence(),
            };
            format!("{}: {words}", deploy::host_of(node))
        }
        other => said(other),
    }
}

pub fn words_of(t: &Trouble) -> String {
    in_words(&t.why)
}

impl Missed {
    pub fn of(t: &Trouble) -> Missed {
        Missed { apart: t.code == Code::Disagree, why: words_of(t) }
    }

    fn shape(why: impl Into<String>) -> Missed {
        Missed { apart: false, why: why.into() }
    }
}

#[derive(Clone)]
pub struct Look {
    asker: Asker,
    lane: Lane,
    tally: Rc<RefCell<Tally>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Anchor {
    pub value: Value,
    pub input: Vec<u8>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct First {
    pub time: u64,
    pub block: u64,
    pub tx: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Checked {
    pub fragment: Value,
    pub missing: Vec<String>,
    pub first: BTreeMap<String, First>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Faces {
    pub input: Value,
    pub table: face::Table,
    pub moment: u64,
    pub end: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Coded {
    Bare,
    Contract,
    Forgotten,
    Apart,
}

type Placed = Vec<((u64, u64, u64), Value)>;

fn topic(signature: &str) -> Word {
    keccak256(signature.as_bytes())
}

fn padded(a: &Address) -> Word {
    let mut w = [0u8; 32];
    w[12..].copy_from_slice(a);
    w
}

fn word(v: &W) -> Option<Word> {
    hexfmt::decode(v.as_str()?)?.try_into().ok()
}

fn address_in(w: &Word) -> Option<Address> {
    w[..12].iter().all(|x| *x == 0).then(|| w[12..].try_into().ok()).flatten()
}

pub fn address_of(hex: &str) -> Option<Address> {
    hexfmt::decode(hex)?.try_into().ok()
}

pub fn bare(s: &str) -> String {
    s.trim().trim_start_matches("0x").to_ascii_lowercase()
}

struct Log {
    emitter: Address,
    topics: Vec<Word>,
    tx: Word,
    in_block: Option<Word>,
    block: u64,
    index: Option<u64>,
    place: Option<u64>,
}

fn log_of(l: &W, t0: &Word, topics: usize) -> Option<Log> {
    let read: Vec<Word> = l.member("topics")?.as_arr()?.iter().map(word).collect::<Option<_>>()?;
    if read.len() != topics || read[0] != *t0 || l.member("data")?.as_str()? != "0x" {
        return None;
    }
    Some(Log {
        emitter: address_of(l.member("address")?.as_str()?)?,
        topics: read,
        tx: l.member("transactionHash").and_then(word)?,
        in_block: l.member("blockHash").and_then(word),
        block: l.member("blockNumber").and_then(tx::hex_qty)?,
        index: l.member("logIndex").and_then(tx::hex_qty),
        place: l.member("transactionIndex").and_then(tx::hex_qty),
    })
}

fn carries(input: &[u8], hash: &Word) -> bool {
    [0usize, 4].iter().any(|base| input.get(*base..).is_some_and(|rest| rest.chunks_exact(32).any(|w| w == hash)))
}

impl Look {
    pub fn new(asker: Asker, lane: Lane) -> Look {
        Look { asker, lane, tally: Rc::default() }
    }

    pub fn anew(&self) -> Look {
        Look::new(self.asker.anew(), self.lane.clone())
    }

    pub fn asker(&self) -> &Asker {
        &self.asker
    }

    pub fn row(&self) -> &Row {
        &self.lane.row
    }

    pub fn read(&self, missed: Option<&Missed>) -> Read {
        let t = self.tally.borrow();
        let nodes = &self.lane.site.nodes;
        let named = |of: &BTreeSet<usize>| -> Vec<String> { of.iter().filter_map(|i| nodes.get(*i)).map(|n| deploy::host_of(n)).collect() };
        let at = Some(self.asker.now() / 1000);
        let never: BTreeSet<usize> = t.silent.difference(&t.heard).copied().collect();
        match missed {
            Some(m) if m.apart => Read { state: "disagree", agreed: t.heard.len(), silent: named(&never), at },
            Some(_) => Read { state: "down", agreed: 0, silent: nodes.iter().map(|n| deploy::host_of(n)).collect(), at: None },
            None if t.alone || t.heard.len() < 2 => Read { state: "single", agreed: 1, silent: named(&never.union(&t.beside).copied().collect()), at },
            None => Read { state: "agreed", agreed: t.heard.len(), silent: named(&never), at },
        }
    }

    pub async fn ask(&self, q: Question) -> Outcome {
        let o = self.asker.ask(&self.lane.table, q).await;
        self.note(&o);
        o
    }

    fn note(&self, o: &Outcome) {
        let mut t = self.tally.borrow_mut();
        let mut silent = BTreeSet::new();
        for (i, said) in o.asked.iter().flat_map(|a| &a.nodes) {
            match said {
                Said::Answer(_) => {
                    t.heard.insert(*i);
                }
                Said::None(m) if Silence::of(m) != Silence::Reverted => {
                    silent.insert(*i);
                }
                Said::None(_) | Said::Unwaited => {}
            }
        }
        let alone = match &o.told {
            Ok(Told::Reading(r) | Told::Balance { reading: r, .. }) => r.single_source,
            Ok(Told::Head { nodes, .. } | Told::HeadTime { nodes, .. }) => *nodes < 2,
            Ok(Told::Logs { read, each }) => {
                for (i, s) in each {
                    match s {
                        LogsSaid::Read(_) => {
                            t.heard.insert(*i);
                        }
                        LogsSaid::Refused(_) => {
                            silent.insert(*i);
                        }
                        LogsSaid::Unwaited => {}
                    }
                }
                read.answered == 1
            }
            Ok(Told::Time(time)) => {
                let said = |s: &Said| matches!(s, Said::Answer(w) if tx::qty_u64(w, "timestamp") == Some(*time));
                let (by, not): (Vec<_>, Vec<_>) = o.asked.iter().filter(|a| a.method == "eth_getBlockByNumber").flat_map(|a| &a.nodes).filter(|(_, s)| matches!(s, Said::Answer(_))).partition(|(_, s)| said(s));
                silent.extend(not.iter().map(|(i, _)| *i));
                distinct_places(by.iter().filter_map(|(i, _)| self.lane.table.nodes.get(*i)).map(String::as_str)) < 2
            }
            _ => false,
        };
        if alone {
            t.alone = true;
            t.beside.extend(silent.iter().copied());
        }
        t.silent.extend(silent);
    }

    async fn value(&self, method: &str, params: Vec<Value>) -> Result<Value, Missed> {
        match self.ask(Question::Ask { method: method.into(), params: Value::Arr(params), how: Default::default() }).await.told {
            Ok(Told::Reading(r)) => Ok(r.value),
            Ok(_) => Err(Missed::shape(method)),
            Err(t) => Err(Missed::of(&t)),
        }
    }

    pub async fn head(&self) -> Result<u64, Missed> {
        match self.ask(Question::Head).await.told {
            Ok(Told::Head { block, .. }) => Ok(block),
            Ok(_) => Err(Missed::shape("head")),
            Err(t) => Err(Missed::of(&t)),
        }
    }

    pub async fn head_time(&self) -> Result<(u64, u64), Missed> {
        match self.ask(Question::HeadTime).await.told {
            Ok(Told::HeadTime { time, block, .. }) => Ok((time, block)),
            Ok(_) => Err(Missed::shape("head time")),
            Err(t) => Err(Missed::of(&t)),
        }
    }

    async fn time_at(&self, block: u64) -> Result<u64, Missed> {
        match self.ask(Question::BlockTime(block)).await.told {
            Ok(Told::Time(t)) => Ok(t),
            Ok(_) => Err(Missed::shape("block time")),
            Err(t) => Err(Missed::of(&t)),
        }
    }

    async fn time_of(&self, l: &Log) -> Result<u64, Missed> {
        let told = self.time_at(l.block).await;
        let Some((h, _)) = l.in_block.zip(told.as_ref().err().filter(|m| m.apart)) else { return told };
        let proved = self.header(&h).await.filter(|x| x.number == l.block).map(|x| x.timestamp);
        proved.map_or(told, Ok)
    }

    async fn code_at(&self, who: &Address, at: Value) -> Result<Vec<u8>, Missed> {
        let v = self.value("eth_getCode", vec![Value::Str(hexfmt::encode(who)), at]).await?;
        v.as_str().and_then(hexfmt::decode).ok_or_else(|| Missed::shape("eth_getCode"))
    }

    async fn coded(&self, who: &Address, block: u64) -> Result<(Coded, Outcome), Missed> {
        let params = Value::Arr(vec![Value::Str(hexfmt::encode(who)), Value::Str(format!("0x{block:x}"))]);
        let o = self.asker.ask(&self.lane.table, Question::Ask { method: "eth_getCode".into(), params, how: Default::default() }).await;
        let refused = |s: &Said| matches!(s, Said::None(m @ Missing::Trouble(Raw::Node(_))) if Silence::of(m) != Silence::Limited);
        let forgot = o.asked.last().map_or(0, |a| distinct_places(a.nodes.iter().filter(|(_, s)| refused(s)).filter_map(|(i, _)| self.lane.table.nodes.get(*i)).map(String::as_str)));
        let coded = match &o.told {
            Ok(Told::Reading(r)) if r.single_source && forgot > 1 => Ok(Coded::Forgotten),
            Ok(Told::Reading(r)) if r.single_source && forgot > 0 => Ok(Coded::Apart),
            Ok(Told::Reading(r)) => r.value.as_str().and_then(hexfmt::decode).map(|b| if b.is_empty() { Coded::Bare } else { Coded::Contract }).ok_or_else(|| Missed::shape("eth_getCode")),
            Ok(_) => Err(Missed::shape("eth_getCode")),
            Err(t) if t.code != Code::Disagree && forgot > 0 => Ok(Coded::Forgotten),
            Err(t) => Err(Missed::of(t)),
        };
        if coded.is_err() {
            self.note(&o);
        }
        coded.map(|c| (c, o))
    }

    async fn given(&self, method: &str, params: Vec<Value>) -> Vec<W> {
        let o = self.asker.ask(&self.lane.table, Question::Ask { method: method.into(), params: Value::Arr(params), how: Default::default() }).await;
        let answer = |s: Said| match s {
            Said::Answer(w) => Some(w),
            _ => None,
        };
        o.asked.into_iter().flat_map(|a| a.nodes).filter_map(|(_, s)| answer(s)).collect()
    }

    async fn header(&self, hash: &Word) -> Option<Header> {
        self.given("eth_getBlockByHash", vec![Value::Str(hexfmt::encode(hash)), Value::Bool(false)]).await.iter().find_map(|w| proof::header_of(w, hash).ok())
    }

    async fn code_proved(&self, who: &Address, h: &Header) -> Option<bool> {
        let given = self.given("eth_getProof", vec![Value::Str(hexfmt::encode(who)), Value::Arr(Vec::new()), Value::Str(format!("0x{:x}", h.number))]).await;
        given.iter().find_map(|w| {
            let nodes: Vec<Vec<u8>> = w.member("accountProof")?.as_arr()?.iter().map(|n| hexfmt::decode(n.as_str()?)).collect::<Option<_>>()?;
            proof::code_in(&h.state_root, who, &nodes).ok()
        })
    }

    async fn code_by_proof(&self, who: &Address, block: u64, in_block: &Word) -> Option<bool> {
        let here = self.header(in_block).await.filter(|h| h.number == block)?;
        let mut coded = self.code_proved(who, &here).await?;
        if block > 0 {
            let before = self.header(&here.parent).await?;
            coded |= self.code_proved(who, &before).await?;
        }
        Some(coded)
    }

    async fn verdict(&self, who: &Address, block: u64, in_block: Option<Word>) -> Result<Verdict, Missed> {
        let blocks: Vec<u64> = block.checked_sub(1).into_iter().chain([block]).collect();
        let said: Vec<(Coded, Outcome)> = all(blocks.iter().map(|b| Box::pin(self.coded(who, *b)) as Part<'_, _>).collect(), 2).await.into_iter().collect::<Result<Vec<_>, _>>()?;
        let by_two = said.iter().all(|(_, o)| matches!(&o.told, Ok(Told::Reading(r)) if !r.single_source));
        if !by_two {
            if let Some(h) = in_block {
                if let Some(coded) = self.code_by_proof(who, block, &h).await {
                    return Ok(if coded { Verdict::Void } else { Verdict::Counted });
                }
            }
        }
        said.iter().filter(|(c, _)| *c != Coded::Forgotten).for_each(|(_, o)| self.note(o));
        let any = |c: Coded| said.iter().any(|(x, _)| *x == c);
        if any(Coded::Apart) {
            return Err(Missed { apart: true, why: "eth_getCode".into() });
        }
        if any(Coded::Forgotten) {
            return Ok(Verdict::Unproven);
        }
        Ok(if any(Coded::Contract) { Verdict::Void } else { Verdict::Counted })
    }

    async fn succeeded(&self, hash: &Word) -> Result<bool, Missed> {
        let r = self.value("eth_getTransactionReceipt", vec![Value::Str(hexfmt::encode(hash))]).await?;
        if r == Value::Null {
            return Err(Missed::shape(format!("NO_RECEIPT {}", hexfmt::encode(hash))));
        }
        Ok(tx::qty_u64(&wire::from_core(&r), "status") == Some(1))
    }

    async fn proved(&self, hash: &Word) -> Result<Option<tx::Tx>, Missed> {
        let params = Value::Arr(vec![Value::Str(hexfmt::encode(hash))]);
        let o = self.ask(Question::Ask { method: "eth_getTransactionByHash".into(), params, how: Default::default() }).await;
        let given = o.asked.iter().rev().flat_map(|a| &a.nodes).filter_map(|(_, s)| match s {
            Said::Answer(w) if !w.is_null() => Some(w),
            _ => None,
        });
        match &o.told {
            Ok(Told::Reading(r)) if r.value == Value::Null => Ok(None),
            Ok(Told::Reading(_)) => given.filter_map(|w| tx::read(w).ok()).find(|t| t.hash == *hash).map(Some).ok_or_else(|| Missed::shape(format!("NOT_ITSELF {}", hexfmt::encode(hash)))),
            Ok(_) => Err(Missed::shape("transaction")),
            Err(t) => Err(Missed::of(t)),
        }
    }

    async fn logs(&self, filter: LogFilter, from: u64, to: u64) -> Result<Vec<W>, Missed> {
        let o = self.ask(Question::Logs { filter, from, to }).await;
        match o.told {
            Ok(Told::Logs { read, .. }) if read.answered == 0 => Err(Missed::shape(read.refused.iter().map(|(p, r)| format!("{p} {}", r.detail())).chain(o.index_missed.iter().map(|m| m.evidence())).collect::<Vec<_>>().join("; "))),
            Ok(Told::Logs { read, .. }) if read.answered > 1 && !read.agreed => Err(Missed { apart: true, why: "eth_getLogs".into() }),
            Ok(Told::Logs { read, .. }) => Ok(read.logs),
            Ok(_) => Err(Missed::shape("eth_getLogs")),
            Err(t) => Err(Missed::of(&t)),
        }
    }

    async fn record(&self, l: &Log) -> Result<Option<Fact>, Missed> {
        let (Some(sender), hash) = (address_in(&l.topics[1]), l.topics[2]) else { return Ok(None) };
        let key = l.in_block.zip(l.index).map(|(b, i)| (b, l.tx, i));
        let known = key.and_then(|k| self.lane.known.borrow().get(&k).cloned());
        if let Some(f) = known.filter(|f| f.sender == sender && f.hash == hash) {
            return Ok(Some(f));
        }
        let own = Look { tally: Rc::default(), ..self.clone() };
        let read = own.record_read(l, sender, hash).await;
        let mine = own.tally.take();
        let by_two = !mine.alone && mine.heard.len() > 1;
        self.tally.borrow_mut().add(mine);
        let f = read?;
        if let Some((k, f)) = key.zip(f.as_ref()).filter(|(_, f)| by_two && f.verdict != Verdict::Unproven) {
            self.lane.known.borrow_mut().insert(k, f.clone());
        }
        Ok(f)
    }

    async fn record_read(&self, l: &Log, sender: Address, hash: Word) -> Result<Option<Fact>, Missed> {
        let Some(t) = self.proved(&l.tx).await? else { return Ok(None) };
        if !self.succeeded(&l.tx).await? || !carries(&t.input, &hash) || t.sender != Some(sender) || t.chain_id != Some(self.lane.row.chain) || t.to.is_none() {
            return Ok(None);
        }
        Ok(Some(Fact { sender, hash, time: self.time_of(l).await?, verdict: self.verdict(&sender, l.block, l.in_block).await?, input: t.input }))
    }

    pub async fn anchors(&self, senders: &[Address], from: u64, to: u64) -> Result<Vec<Anchor>, Missed> {
        self.anchors_of(senders, None, from, to).await
    }

    pub async fn anchors_of(&self, senders: &[Address], only: Option<Vec<Word>>, from: u64, to: u64) -> Result<Vec<Anchor>, Missed> {
        let (t0, registries) = (topic(ANCHORED), self.lane.row.registries());
        let mut topics = vec![Topic::One(t0), Topic::AnyOf(senders.iter().map(padded).collect())];
        topics.extend(only.map(Topic::AnyOf));
        let filter = LogFilter { addresses: registries.clone(), topics };
        let wanted = |l: &Log| (from..=to).contains(&l.block) && registries.contains(&l.emitter) && address_in(&l.topics[1]).is_some_and(|a| senders.contains(&a));
        let logs: Vec<Log> = self.logs(filter, from, to).await?.iter().filter_map(|l| log_of(l, &t0, 3)).filter(wanted).collect();
        let facts: Vec<Result<Option<Fact>, Missed>> = all(logs.iter().map(|l| Box::pin(self.record(l)) as Part<'_, _>).collect(), AT_ONCE).await;
        let mut out: Vec<((u64, Word, Word), Anchor)> = Vec::new();
        for (l, f) in logs.iter().zip(facts) {
            let Some(f) = f? else { continue };
            let value = Value::Obj(vec![
                ("blockNumber".into(), Value::Int(l.block)),
                ("blockTimestamp".into(), Value::Int(f.time)),
                ("chainId".into(), Value::Int(self.lane.row.chain)),
                ("hash".into(), Value::Str(hexfmt::encode(&f.hash))),
                ("sender".into(), Value::Str(hexfmt::encode(&f.sender))),
                ("tx".into(), Value::Str(hexfmt::encode(&l.tx))),
                ("verdict".into(), Value::Str(f.verdict.as_str().into())),
            ]);
            out.push(((l.block, l.tx, f.hash), Anchor { value, input: f.input }));
        }
        out.sort_by_key(|(at, _)| *at);
        out.dedup_by_key(|(at, _)| *at);
        Ok(out.into_iter().map(|(_, a)| a).collect())
    }

    pub async fn accessions(&self, root: &Address, from: u64, to: u64) -> Result<Vec<Value>, Missed> {
        if to < from {
            return Ok(Vec::new());
        }
        let (t0, at) = (topic(ACCEDED), self.lane.row.book_at());
        let filter = LogFilter { addresses: vec![at], topics: vec![Topic::One(t0), Topic::Any, Topic::Any, Topic::One(padded(root))] };
        let mut out: Vec<((u64, u64, u64), Value)> = Vec::new();
        for l in self.logs(filter, from, to).await?.iter().filter_map(|l| log_of(l, &t0, 4)).filter(|l| l.emitter == at) {
            let (Some(holder), Some(to_key), Some(of)) = (address_in(&l.topics[1]), address_in(&l.topics[2]), address_in(&l.topics[3])) else { continue };
            if of != *root {
                continue;
            }
            let (Some(place), Some(index)) = (l.place, l.index) else { return Err(Missed::shape("log position")) };
            if !(from..=to).contains(&l.block) || !self.succeeded(&l.tx).await? {
                continue;
            }
            let value = Value::Obj(vec![
                ("blockNumber".into(), Value::Int(l.block)),
                ("blockTimestamp".into(), Value::Int(self.time_at(l.block).await?)),
                ("chainId".into(), Value::Int(self.lane.row.chain)),
                ("holder".into(), Value::Str(hexfmt::encode(&holder))),
                ("logIndex".into(), Value::Int(index)),
                ("root".into(), Value::Str(hexfmt::encode(&of))),
                ("to".into(), Value::Str(hexfmt::encode(&to_key))),
                ("tx".into(), Value::Str(hexfmt::encode(&l.tx))),
                ("txIndex".into(), Value::Int(place)),
            ]);
            out.push(((l.block, place, index), value));
        }
        out.sort_by_key(|(at, _)| *at);
        out.dedup_by_key(|(at, _)| *at);
        Ok(out.into_iter().map(|(_, v)| v).collect())
    }

    async fn acceded(&self, topics: Vec<Topic>, from: u64, to: u64) -> Result<Placed, Missed> {
        let (t0, at) = (topic(ACCEDED), self.lane.row.book_at());
        let mut out = Vec::new();
        let filter = LogFilter { addresses: vec![at], topics: [vec![Topic::One(t0)], topics].concat() };
        for l in self.logs(filter, from, to).await?.iter().filter_map(|l| log_of(l, &t0, 4)).filter(|l| l.emitter == at && (from..=to).contains(&l.block)) {
            let (Some(holder), Some(to_key), Some(of)) = (address_in(&l.topics[1]), address_in(&l.topics[2]), address_in(&l.topics[3])) else { continue };
            if !self.succeeded(&l.tx).await? {
                continue;
            }
            let s = |a: &Address| Value::Str(hexfmt::encode(a));
            out.push(self.placed(&l, vec![("holder", s(&holder)), ("root", s(&of)), ("to", s(&to_key))])?);
        }
        Ok(out)
    }

    fn placed(&self, l: &Log, more: Vec<(&str, Value)>) -> Result<((u64, u64, u64), Value), Missed> {
        let (Some(place), Some(index)) = (l.place, l.index) else { return Err(Missed::shape("log position")) };
        let at = vec![("blockNumber", Value::Int(l.block)), ("chainId", Value::Int(self.lane.row.chain)), ("logIndex", Value::Int(index)), ("txIndex", Value::Int(place))];
        Ok(((l.block, place, index), Value::Obj(at.into_iter().chain(more).map(|(k, v)| (k.to_string(), v)).collect())))
    }

    async fn revoked(&self, grants: Vec<Word>, from: u64, to: u64) -> Result<Placed, Missed> {
        let (t0, at) = (topic(REVOKED), self.lane.row.revocations_at());
        let filter = LogFilter { addresses: vec![at], topics: vec![Topic::One(t0), Topic::Any, Topic::AnyOf(grants)] };
        let mut out = Vec::new();
        for l in self.logs(filter, from, to).await?.iter().filter_map(|l| log_of(l, &t0, 3)).filter(|l| l.emitter == at && (from..=to).contains(&l.block)) {
            let Some(sender) = address_in(&l.topics[1]) else { continue };
            let Some(t) = self.proved(&l.tx).await? else { return Err(Missed::shape(format!("NO_TX {}", hexfmt::encode(&l.tx)))) };
            if !self.succeeded(&l.tx).await? || t.sender != Some(sender) || t.chain_id != Some(self.lane.row.chain) || t.to.is_none() || !carries(&t.input, &l.topics[2]) {
                continue;
            }
            let verdict = self.verdict(&sender, l.block, l.in_block).await?;
            let s = |b: &[u8]| Value::Str(hexfmt::encode(b));
            out.push(self.placed(&l, vec![("grant", s(&l.topics[2])), ("sender", s(&sender)), ("tx", s(&l.tx)), ("verdict", Value::Str(verdict.as_str().into()))])?);
        }
        Ok(out)
    }

    pub async fn notices(&self, grants: &[&[u8]]) -> Result<Value, Missed> {
        let (row, head) = (&self.lane.row, self.head().await?);
        let there = self.code_at(&row.revocations_at(), Value::Str(format!("0x{head:x}"))).await?;
        if hexfmt::encode(&keccak256(&there)) != deploy::REVOCATIONS_CODE || !self.is_the_book().await? {
            return Err(Missed::shape("CONTRACT_WRONG"));
        }
        let (from, book_from) = (row.revocations_from.min(head), row.book_from.min(head));
        let read: Vec<book::Entry> = grants.iter().filter_map(|g| book::check(g).ok()).collect();
        let once = |mut a: Vec<Address>| {
            a.sort_unstable();
            a.dedup();
            a
        };
        let keys = once(read.iter().filter_map(|e| address_of(&e.author)).collect());
        let roots = once(read.iter().filter_map(|e| address_of(e.body.member("ledger").and_then(Value::as_str).unwrap_or(&e.author))).collect());
        let words = |a: &[Address]| Topic::AnyOf(a.iter().map(padded).collect());
        let notices = self.revoked(read.iter().map(|e| e.id).collect(), from, head).await?;
        let mut accessions = self.acceded(vec![Topic::Any, words(&keys)], book_from, head).await?;
        let found = once(accessions.iter().filter_map(|(_, v)| v.member("root").and_then(Value::as_str).and_then(address_of)).filter(|r| !roots.contains(r)).collect());
        for some in [roots, found].iter().filter(|r| !r.is_empty()) {
            accessions.extend(self.acceded(vec![Topic::Any, Topic::Any, words(some)], book_from, head).await?);
        }
        let by_place = |mut p: Placed| {
            p.sort_by_key(|(at, _)| *at);
            p.dedup_by_key(|(at, _)| *at);
            Value::Arr(p.into_iter().map(|(_, v)| v).collect())
        };
        let s = |a: &Address| Value::Str(hexfmt::encode(a));
        let basis = Value::Obj(vec![
            ("book".into(), s(&row.book_at())),
            ("bookFromBlock".into(), Value::Int(book_from)),
            ("chainId".into(), Value::Int(row.chain)),
            ("fromBlock".into(), Value::Int(from)),
            ("revocationContract".into(), s(&row.revocations_at())),
            ("toBlock".into(), Value::Int(head)),
        ]);
        Ok(Value::Obj(vec![("accessions".into(), by_place(accessions)), ("basis".into(), basis), ("revocations".into(), by_place(notices))]))
    }

    async fn book_view(&self, call: &str, who: &Address, head: u64) -> Result<Address, Missed> {
        let data = [&topic(call)[..4], &padded(who)[..]].concat();
        let call = Value::Obj(vec![("data".into(), Value::Str(hexfmt::encode(&data))), ("to".into(), Value::Str(hexfmt::encode(&self.lane.row.book_at())))]);
        let v = self.value("eth_call", vec![call, Value::Str(format!("0x{head:x}"))]).await?;
        v.as_str().and_then(hexfmt::decode).and_then(|b| address_in(&b.try_into().ok()?)).ok_or_else(|| Missed::shape("eth_call"))
    }

    pub async fn is_the_book(&self) -> Result<bool, Missed> {
        let head = self.head().await?;
        Ok(hexfmt::encode(&keccak256(&self.code_at(&self.lane.row.book_at(), Value::Str(format!("0x{head:x}"))).await?)) == deploy::BOOK_CODE)
    }

    pub async fn is_the_registry(&self) -> Result<bool, Missed> {
        Ok(hexfmt::encode(&keccak256(&self.code_at(&self.lane.row.registry_at(), Value::Str("latest".into())).await?)) == deploy::REGISTRY_CODE)
    }

    pub async fn in_office(&self, root: &Address) -> Result<(Address, Address), Missed> {
        let head = self.head().await?;
        Ok((self.book_view("root(address)", root, head).await?, self.book_view("current(address)", root, head).await?))
    }

    async fn moved_to(&self, pile: &[Vec<u8>], own: &Address) -> Option<String> {
        if self.is_the_book().await != Ok(true) {
            return None;
        }
        let head = self.head().await.ok()?;
        let now = self.book_view("current(address)", own, head).await.ok()?;
        Some(hexfmt::encode(&now)).filter(|k| now != *own && book::behind_book(pile, Some(k)))
    }

    pub async fn ledger(&self, pile: &[Vec<u8>], own: &Address) -> Result<Checked, Missed> {
        let moved = self.moved_to(pile, own).await;
        let own = hexfmt::encode(own);
        let entries: Vec<book::Entry> = pile.iter().filter_map(|b| book::check(b).ok()).collect();
        let mut senders: Vec<String> = entries.iter().map(|e| e.author.clone()).chain([own.clone()]).chain(moved.clone()).map(|s| format!("0x{}", bare(&s))).collect();
        senders.sort();
        senders.dedup();
        let (row, head) = (&self.lane.row, self.head().await?);
        let to = head.max(row.from_block);
        let read = self.anchors(&senders.iter().filter_map(|s| address_of(s)).collect::<Vec<_>>(), row.from_block, to).await?;
        let registries: Vec<String> = row.registries().iter().map(|r| hexfmt::encode(r)).collect();
        let window = basis::Window { chain: row.chain, registries: &registries, from_block: row.from_block, to_block: to, senders: &senders };
        let fragment = Value::Obj(vec![("anchors".into(), Value::Arr(read.into_iter().map(|a| a.value).collect())), ("basis".into(), basis::basis_of(&window))]);
        let owners: Vec<&str> = std::iter::once(own.as_str()).chain(moved.as_deref()).collect();
        let verified: BTreeSet<String> = entries.iter().map(|e| bare(&e.id_hex())).collect();
        Ok(Checked { missing: missing_in(pile, &fragment, &owners, &verified), first: first_of(&fragment), fragment })
    }

    async fn last_by(&self, head: u64, moment: u64) -> Result<Option<u64>, Missed> {
        let (mut low, mut high) = (None, head);
        let mut step = 1u64;
        while low.is_none() {
            let probe = high.saturating_sub(step);
            if self.time_at(probe).await? <= moment {
                low = Some(probe);
            } else if probe == 0 {
                return Ok(None);
            } else {
                high = probe;
                step = step.saturating_mul(2);
            }
        }
        let mut low = low.unwrap_or(0);
        while high - low > 1 {
            let mid = low + (high - low) / 2;
            if self.time_at(mid).await? <= moment {
                low = mid;
            } else {
                high = mid;
            }
        }
        Ok(Some(low))
    }

    pub async fn faces(&self, root: &Address, pile: &[Vec<u8>]) -> Result<Faces, Missed> {
        if !self.is_the_book().await? {
            return Err(Missed::shape("BOOK_WRONG"));
        }
        let (time, head) = self.head_time().await?;
        let moment = face::moment(&[time]).ok_or_else(|| Missed::shape("NO_BLOCK_BY"))?;
        let end = self.last_by(head, moment).await?.ok_or_else(|| Missed::shape("NO_BLOCK_BY"))?;
        let row = &self.lane.row;
        let window = Basis { chain: row.chain, from_block: row.from_block.min(row.revocations_from).min(end), to_block: end, registries: row.registries(), book: row.book_at(), book_from_block: row.book_from.min(end) };
        let accessions = self.accessions(root, window.book_from_block, end).await?;
        let anchors = self.anchors(&face::keys_in_reach(root, &accessions), window.from_block, end).await?;
        let have: BTreeSet<Word> = pile.iter().map(|b| zikaron::cryptox::sha256(b)).collect();
        let lacks = |a: &&Anchor| a.value.member("hash").and_then(Value::as_str).and_then(hexfmt::decode).is_some_and(|h| !have.iter().any(|x| x[..] == h[..]));
        let more = anchors.iter().filter(lacks).filter_map(|a| face::carried(&a.input).map(<[u8]>::to_vec));
        let pile: Vec<Vec<u8>> = pile.iter().cloned().chain(more).collect();
        let values: Vec<Value> = anchors.iter().map(|a| a.value.clone()).collect();
        let input = face::input(root, std::slice::from_ref(&window), &values, &accessions, &pile);
        let table = face::read(&input).map_err(|_| Missed::shape("NO_TABLE"))?;
        Ok(Faces { input, table, moment, end })
    }
}

fn first_of(fragment: &Value) -> BTreeMap<String, First> {
    let mut out: BTreeMap<String, First> = BTreeMap::new();
    for a in fragment.member("anchors").and_then(Value::as_arr).into_iter().flatten() {
        let (text, int) = (|k: &str| a.member(k).and_then(Value::as_str).unwrap_or_default().to_string(), |k: &str| a.member(k).and_then(Value::as_int).unwrap_or_default());
        let one = First { time: int("blockTimestamp"), block: int("blockNumber"), tx: text("tx") };
        let kept = out.entry(bare(&text("hash"))).or_insert_with(|| one.clone());
        if (one.time, one.block) < (kept.time, kept.block) {
            *kept = one;
        }
    }
    out
}

pub fn missing_in(pile: &[Vec<u8>], fragment: &Value, owners: &[&str], verified: &BTreeSet<String>) -> Vec<String> {
    let hash = |r: &Value, k: &str| r.member(k).and_then(Value::as_str).map(bare);
    let mut out: Vec<String> = match book::read(pile, fragment) {
        Err(_) => fragment.member("anchors").and_then(Value::as_arr).into_iter().flatten().filter_map(|a| hash(a, "hash")).filter(|h| !verified.contains(h)).collect(),
        Ok(read) => {
            let held: BTreeSet<String> = pile.iter().map(|b| bare(&hexfmt::encode(&book::entry_id(b)))).collect();
            let mut out: Vec<String> = read.rows("missing").iter().filter_map(|r| hash(r, "hash").or_else(|| r.as_str().map(bare))).chain(read.rows("unproven").iter().filter_map(|r| hash(r, "hash"))).filter(|h| !held.contains(h)).collect();
            for own in owners.iter().map(|o| bare(o)).filter(|o| !read.lineage.iter().any(|k| bare(k) == *o)) {
                out.extend(read.rows("discarded").iter().filter(|r| hash(r, "sender").as_deref() == Some(own.as_str())).filter_map(|r| hash(r, "hash")));
            }
            out
        }
    };
    out.sort();
    out.dedup();
    out
}
