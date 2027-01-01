use crate::judge::Missing;
use crate::machine::{ms, Port, Ported};
use crate::patience::{self, Class};
use crate::rpc::{Broke, Trouble};
use crate::scan::{FromIndex, IndexMiss};
use crate::settled::{Entry, Key};
use crate::wire::W;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use zikaron::json::Value;

pub trait Keep {
    fn load(&self, part: &str) -> Option<Vec<u8>>;
    fn save(&self, part: &str, plain: &[u8]);
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Table {
    pub chain: u64,
    pub nodes: Vec<String>,
    pub indexes: Vec<String>,
    pub deployed: Vec<([u8; 20], u64)>,
}

impl Table {
    pub(crate) fn logs_from(&self, addresses: &[[u8; 20]], from: u64) -> u64 {
        let deployed: Option<Vec<u64>> = addresses.iter().map(|a| self.deployed.iter().filter(|(at, _)| at == a).map(|(_, b)| *b).min()).collect();
        deployed.and_then(|d| d.into_iter().min()).map_or(from, |d| from.max(d))
    }
}

struct Limit {
    said: Trouble,
    rest: Option<(u64, u64)>,
    run: Option<(usize, u64)>,
}

#[derive(Default)]
pub(crate) struct Page {
    tickets: u64,
    limits: BTreeMap<(String, String), Limit>,
    pub(crate) serves: BTreeMap<(String, u64), u64>,
    pub(crate) unheard: BTreeMap<String, BTreeSet<u64>>,
    pub(crate) widths: BTreeMap<String, u64>,
}

pub(crate) enum Gate {
    Open,
    Probe,
    Rests(Trouble),
}

type Question = (String, String, Vec<u8>);

#[derive(Clone)]
pub(crate) enum Indexed {
    Asking,
    Read(Rc<FromIndex>),
    Unread,
}

pub(crate) struct Memory {
    answers: BTreeMap<Question, (W, bool)>,
    floors: BTreeMap<String, u64>,
    broadcast_heads: BTreeMap<[u8; 32], u64>,
    heads: BTreeMap<String, u64>,
    out: BTreeSet<[u8; 32]>,
    split: BTreeMap<String, usize>,
    pub(crate) heard: BTreeMap<String, String>,
    unnamed: BTreeMap<String, Trouble>,
    pub(crate) indexed: BTreeMap<(u64, String, u64), Indexed>,
    pub(crate) index_missed: Vec<IndexMiss>,
    pub(crate) asks: u64,
}

impl Default for Memory {
    fn default() -> Memory {
        Memory {
            answers: BTreeMap::new(),
            floors: BTreeMap::new(),
            broadcast_heads: BTreeMap::new(),
            heads: BTreeMap::new(),
            out: BTreeSet::new(),
            split: BTreeMap::new(),
            heard: BTreeMap::new(),
            unnamed: BTreeMap::new(),
            indexed: BTreeMap::new(),
            index_missed: Vec::new(),
            asks: crate::action::ASKS_DEFAULT,
        }
    }
}

impl Memory {
    pub(crate) fn answered(&self, at: &str, method: &str, params: &Value) -> Option<W> {
        if let Some((w, _)) = self.answers.get(&question(at, method, params)) {
            return Some(w.clone());
        }
        if method != crate::rpc::GET_LOGS {
            return None;
        }
        let (from, to) = crate::action::logs_range(params)?;
        let rest = crate::action::filter_rest(params)?;
        self.answers
            .iter()
            .filter(|((node, m, _), _)| node == at && m == method)
            .find_map(|((_, _, wider), (w, _))| {
                let p = zikaron::json::parse(wider).ok()?;
                let (f, t) = crate::action::logs_range(&p)?;
                (f <= from && to <= t && crate::action::filter_rest(&p).as_ref() == Some(&rest)).then(|| crate::action::logs_within(w, from, to))?
            })
    }

    pub(crate) fn note(&mut self, at: &str, method: &str, params: &Value, answer: &W) {
        use crate::action::Stands;
        if method == "eth_getTransactionReceipt" {
            if let Some(block) = crate::tx::qty_u64(answer, "blockNumber") {
                self.landed(at, block);
                if let Some(tx) = crate::action::asked_hash(params) {
                    self.out.remove(&tx);
                }
            }
        }
        let moving = match crate::action::stands(method, params, answer) {
            Stands::Not => return,
            Stands::Pinned => false,
            Stands::Moving => true,
        };
        if method == "eth_blockNumber" {
            if let Some(h) = crate::action::height(answer) {
                let was = self.heads.entry(at.to_string()).or_insert(h);
                *was = (*was).max(h);
            }
            if !self.out.is_empty() {
                return;
            }
        }
        self.answers.insert(question(at, method, params), (answer.clone(), moving));
    }

    fn landed(&mut self, at: &str, block: u64) {
        let was = self.floors.entry(at.to_string()).or_insert(block);
        *was = (*was).max(block);
        self.answers.retain(|(_, m, _), (w, moving)| !*moving || m != "eth_blockNumber" || crate::action::height(w).is_some_and(|h| h >= block));
        self.heads.retain(|_, h| *h >= block);
    }

    pub(crate) fn head_of(&self, at: &str) -> Option<u64> {
        self.heads.get(at).copied()
    }

    pub(crate) fn sent_on(&mut self, tx: Option<&[u8; 32]>, head: Option<u64>) {
        if let Some(tx) = tx {
            self.out.insert(*tx);
            if let Some(head) = head {
                let was = self.broadcast_heads.entry(*tx).or_insert(head);
                *was = (*was).max(head);
            }
        }
        self.new_head();
    }

    pub(crate) fn head_at_broadcast(&self, tx: &[u8; 32]) -> Option<u64> {
        self.broadcast_heads.get(tx).copied()
    }

    pub(crate) fn new_head(&mut self) {
        self.answers.retain(|_, (_, moving)| !*moving);
        self.heads.clear();
    }

    pub(crate) fn floor_among(&self, nodes: &[String]) -> Option<u64> {
        nodes.iter().filter_map(|n| self.floors.get(n).copied()).max()
    }

    pub(crate) fn unnamed(&self, place: &str) -> Option<Trouble> {
        self.unnamed.get(place).cloned()
    }

    pub(crate) fn chain_asked(&mut self, place: &str, said: &Result<W, Trouble>) {
        match said {
            Err(t) if !patience::lacks_the_method(patience::CHAIN_ID, t) => {
                self.unnamed.insert(place.to_string(), t.clone());
            }
            _ => {
                self.unnamed.remove(place);
            }
        }
    }

    pub(crate) fn splits(&self, place: &str) -> bool {
        self.split.contains_key(place)
    }

    pub(crate) fn index_unread(&self, chain: u64, filter: &str) -> bool {
        self.indexed.iter().any(|((c, f, _), x)| *c == chain && f == filter && matches!(x, Indexed::Unread))
    }

    pub(crate) fn miss(&mut self, m: IndexMiss) {
        if !self.index_missed.contains(&m) {
            self.index_missed.push(m);
        }
    }
}

fn question(at: &str, method: &str, params: &Value) -> Question {
    (at.to_string(), method.to_string(), zikaron::json::canon_bytes(params))
}

#[derive(Clone, Debug)]
pub enum Said {
    Answer(W),
    None(Missing),
    Unwaited,
}

#[derive(Clone, Debug)]
pub struct Asked {
    pub method: String,
    pub params: Value,
    pub nodes: Vec<(usize, Said)>,
}

pub(crate) struct Ctx {
    pub(crate) port: Port,
    page: Rc<RefCell<Page>>,
    memory: Rc<RefCell<Memory>>,
    keep: Option<Rc<dyn Keep>>,
    pub(crate) table: Table,
    passed: RefCell<Vec<(String, Missing)>>,
    pub(crate) told: RefCell<Vec<Asked>>,
}

impl Ported for Ctx {
    fn port(&self) -> &Port {
        &self.port
    }
}

impl Ctx {
    pub(crate) fn new(page: Rc<RefCell<Page>>, memory: Rc<RefCell<Memory>>, keep: Option<Rc<dyn Keep>>, table: Table) -> Ctx {
        Ctx { port: Port::default(), page, memory, keep, table, passed: RefCell::default(), told: RefCell::default() }
    }

    pub(crate) fn chain(&self) -> u64 {
        self.table.chain
    }

    pub(crate) fn row(&self, url: &str) -> usize {
        self.table.nodes.iter().position(|n| n == url).unwrap_or(usize::MAX)
    }

    pub(crate) fn page<R>(&self, f: impl FnOnce(&mut Page) -> R) -> R {
        f(&mut self.page.borrow_mut())
    }

    pub(crate) fn memory<R>(&self, f: impl FnOnce(&mut Memory) -> R) -> R {
        f(&mut self.memory.borrow_mut())
    }

    pub(crate) fn ticket(&self) -> u64 {
        self.page(|p| {
            p.tickets += 1;
            p.tickets
        })
    }

    pub(crate) fn passed_over(&self, url: &str) -> Option<Missing> {
        let place = crate::endpoints::place_of(url);
        self.passed.borrow().iter().find(|(k, _)| *k == place).map(|(_, m)| m.clone())
    }

    pub(crate) fn pass_over(&self, url: &str, m: &Missing) {
        let place = crate::endpoints::place_of(url);
        let mut p = self.passed.borrow_mut();
        if !p.iter().any(|(k, _)| *k == place) {
            p.push((place, m.clone()));
        }
    }

    pub(crate) fn gate(&self, place: &str, method: &str) -> Gate {
        let now = self.port.now();
        self.page(|p| {
            let Some(x) = p.limits.get_mut(&key(place, method)) else { return Gate::Open };
            let Some((until, length)) = x.rest.as_mut() else { return Gate::Open };
            if now < *until {
                return Gate::Rests(x.said.clone());
            }
            *until = now + *length;
            Gate::Probe
        })
    }

    pub(crate) fn resting(&self, place: &str, method: &str) -> bool {
        let now = self.port.now();
        self.page(|p| p.limits.get(&key(place, method)).is_some_and(|x| x.rest.is_some_and(|(until, _)| now < until)))
    }

    pub(crate) fn rest(&self, place: &str, method: &str, said: &Trouble) {
        let now = self.port.now();
        self.limit(place, method, said, |x| begin_rest(x, now));
    }

    fn limit(&self, place: &str, method: &str, said: &Trouble, then: impl FnOnce(&mut Limit)) {
        self.page(|p| {
            let x = p.limits.entry(key(place, method)).or_insert_with(|| Limit { said: said.clone(), rest: None, run: None });
            x.said = said.clone();
            then(x);
        })
    }

    pub(crate) fn heard(&self, place: &str, method: &str, params: &Value, got: &Result<W, Trouble>, probe: bool) {
        let now = self.port.now();
        let clear = || {
            self.page(|p| {
                if let Some(x) = p.limits.get_mut(&key(place, method)) {
                    x.rest = None;
                    x.run = None;
                }
            })
        };
        let longer = |t: &Trouble| {
            self.limit(place, method, t, |x| {
                if let Some((until, length)) = x.rest.as_mut() {
                    *length = length.saturating_mul(2).min(ms(crate::endpoints::REST_MOST));
                    *until = now + *length;
                }
            })
        };
        let t = match got {
            Ok(_) => return clear(),
            Err(t) => t,
        };
        let lacks = matches!(t, Trouble::Node(said) if patience::lacks_the_method(method, t) && !over_blocks_by_code(method, params, said));
        let class = patience::class_of(t);
        match t {
            Trouble::Transport(Broke::Late { deadline, .. }) if !probe && *deadline >= crate::machine::TRANSPORT => self.rest(place, method, t),
            _ if lacks && probe => longer(t),
            _ if lacks => self.rest(place, method, t),
            _ if probe && matches!(class, Class::RateLimited | Class::Timeout) => longer(t),
            _ if class == Class::RateLimited => self.limit(place, method, t, |x| limited_in_a_row(x, now)),
            _ if probe => clear(),
            _ => {}
        }
    }

    pub(crate) fn cut_at(&self, places: &[String]) -> Cutting<'_> {
        self.memory(|m| {
            for p in places {
                *m.split.entry(p.clone()).or_insert(0) += 1;
            }
        });
        Cutting { cx: self, places: places.to_vec() }
    }

    pub(crate) fn keeps(&self) -> bool {
        self.keep.is_some()
    }

    pub(crate) fn entry(&self, key: &Key) -> Option<Entry> {
        self.keep.as_ref()?.load(&crate::settled::part_of(key)).and_then(|b| crate::settled::parse_entry(&b)).filter(|(named, _)| named == key).map(|(_, e)| e)
    }

    pub(crate) fn keep_on(&self, key: &Key, e: &Entry, base: Option<(u64, u64)>) {
        let Some(keep) = &self.keep else { return };
        if let Some(e) = crate::settled::carried_on(self.entry(key).as_ref(), e, base) {
            keep.save(&crate::settled::part_of(key), &crate::settled::render_entry(key, &e));
        }
    }
}

pub(crate) struct Cutting<'a> {
    cx: &'a Ctx,
    places: Vec<String>,
}

impl Drop for Cutting<'_> {
    fn drop(&mut self) {
        self.cx.memory(|m| {
            for p in &self.places {
                if let Some(n) = m.split.get_mut(p) {
                    *n -= 1;
                    if *n == 0 {
                        m.split.remove(p);
                    }
                }
            }
        })
    }
}

fn key(place: &str, method: &str) -> (String, String) {
    (place.to_string(), method.to_string())
}

fn begin_rest(x: &mut Limit, now: u64) {
    if x.rest.is_none_or(|(until, _)| now >= until) {
        let length = x.rest.map_or(ms(crate::endpoints::REST_FIRST), |(_, length)| length);
        x.rest = Some((now + length, length));
        x.run = None;
    }
}

fn limited_in_a_row(x: &mut Limit, now: u64) {
    if x.rest.is_some() {
        return;
    }
    let (count, from) = x.run.map_or((1, now), |(n, from)| (n + 1, from));
    x.run = Some((count, from));
    if crate::endpoints::limits_rest(count, std::time::Duration::from_millis(now.saturating_sub(from)), &patience::RATE_LIMITED) {
        begin_rest(x, now);
    }
}

fn over_blocks_by_code(method: &str, params: &Value, said: &str) -> bool {
    patience::log_span(method, params).is_some_and(|n| n > 1) && crate::said::lack_said(said) == Some(crate::said::LackSaid::Code)
}
