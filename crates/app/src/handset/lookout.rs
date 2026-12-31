use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use zikaron::json::Value;

use super::Hand;
use crate::chainx::Endpoint;
use crate::key::Address;
use crate::lang::{fill1, t, Key, Lang};
use crate::rotatex::Stage;
use crate::shell::Shell;
use crate::shown::{self, b, list, n, obj, s};

pub const LOGICAL: &str = "watch.json";

const TITLE_UNITS: usize = 24;
const SILENT_ROUNDS: u64 = 2;
const BROKEN: &str = "broken";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reach {
    pub chain: u64,
    pub name: String,
    pub nodes: Vec<String>,
    pub indexes: Vec<String>,
    pub seeded: Vec<String>,
    pub revocations: Option<[u8; 20]>,
    pub revocations_from: u64,
    pub book: Option<[u8; 20]>,
    pub book_from: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Term {
    pub id: String,
    pub title: String,
    pub to: Option<u64>,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sent {
    pub id: String,
    pub title: String,
    pub chain: u64,
    pub txs: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Turning {
    pub id: String,
    pub root: String,
    pub before: String,
    pub next: String,
    pub given: bool,
    pub awaits: String,
    pub chain: u64,
    pub txs: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct List {
    pub who: String,
    pub lang: String,
    pub all: bool,
    pub route: Option<String>,
    pub reach: Vec<Reach>,
    pub grants: Vec<Term>,
    pub held: Vec<Term>,
    pub sent: Vec<Sent>,
    pub turning: Option<Turning>,
    pub silent: BTreeMap<u64, u64>,
    pub told: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub id: String,
    pub title: String,
    pub body: String,
    pub go: String,
    acts: bool,
}

pub fn clipped(name: &str) -> String {
    let unit = |c: char| if c.is_ascii() { 1 } else { 2 };
    if name.chars().map(unit).sum::<usize>() <= TITLE_UNITS {
        return name.to_string();
    }
    let mut used = 1;
    let mut out: String = name
        .chars()
        .take_while(|c| {
            used += unit(*c);
            used <= TITLE_UNITS
        })
        .collect();
    out.push('\u{2026}');
    out
}

fn note(id: String, title: &str, body: String, go: String, acts: bool) -> Note {
    Note { id, title: clipped(title), body, go, acts }
}

fn terms_out(all: &[Term]) -> Value {
    list(all, |x| obj(vec![("id", s(&x.id)), ("title", s(&x.title)), ("to", x.to.map_or(Value::Null, n)), ("bytes", s(zikaron::hexfmt::encode(&x.bytes)))]))
}

impl List {
    fn bytes(&self) -> Vec<u8> {
        let hex = |a: &Option<[u8; 20]>| a.map_or(Value::Null, |a| s(zikaron::hexfmt::encode(&a)));
        let texts = |v: &[String]| list(v, s);
        zikaron::json::canon_bytes(&obj(vec![
            ("who", s(&self.who)),
            ("lang", s(&self.lang)),
            ("all", b(self.all)),
            ("route", self.route.as_ref().map_or(Value::Null, s)),
            (
                "reach",
                list(&self.reach, |r| {
                    obj(vec![
                        ("chain", n(r.chain)),
                        ("name", s(&r.name)),
                        ("nodes", texts(&r.nodes)),
                        ("indexes", texts(&r.indexes)),
                        ("seeded", texts(&r.seeded)),
                        ("revocations", hex(&r.revocations)),
                        ("revocationsFrom", n(r.revocations_from)),
                        ("book", hex(&r.book)),
                        ("bookFrom", n(r.book_from)),
                    ])
                }),
            ),
            ("grants", terms_out(&self.grants)),
            ("held", terms_out(&self.held)),
            ("sent", list(&self.sent, |x| obj(vec![("id", s(&x.id)), ("title", s(&x.title)), ("chain", n(x.chain)), ("txs", texts(&x.txs))]))),
            (
                "turning",
                self.turning.as_ref().map_or(Value::Null, |x| {
                    obj(vec![("id", s(&x.id)), ("root", s(&x.root)), ("before", s(&x.before)), ("next", s(&x.next)), ("given", b(x.given)), ("awaits", s(&x.awaits)), ("chain", n(x.chain)), ("txs", texts(&x.txs))])
                }),
            ),
            ("silent", list(&self.silent, |(c, k)| obj(vec![("chain", n(*c)), ("rounds", n(*k))]))),
            ("told", texts(&self.told)),
        ]))
    }

    fn read(bytes: &[u8]) -> Option<List> {
        let v = zikaron::json::parse(bytes).ok()?;
        let word = |v: &Value, k: &str| v.member(k).and_then(Value::as_str).map(str::to_string);
        let whole = |v: &Value, k: &str| v.member(k).and_then(Value::as_int).unwrap_or_default();
        let rows = |v: &Value, k: &str| v.member(k).and_then(Value::as_arr).cloned().unwrap_or_default();
        let texts = |v: &Value, k: &str| rows(v, k).iter().filter_map(|x| x.as_str().map(str::to_string)).collect::<Vec<_>>();
        let at = |v: &Value, k: &str| word(v, k).and_then(|x| Address::parse(&x)).map(|a| a.0);
        let terms = |k: &str| {
            rows(&v, k).iter().filter_map(|x| Some(Term { id: word(x, "id")?, title: word(x, "title")?, to: x.member("to").and_then(Value::as_int), bytes: word(x, "bytes").and_then(|h| zikaron::hexfmt::decode(&h)).unwrap_or_default() })).collect::<Vec<_>>()
        };
        Some(List {
            who: word(&v, "who")?,
            lang: word(&v, "lang")?,
            all: v.member("all") == Some(&Value::Bool(true)),
            route: word(&v, "route"),
            reach: rows(&v, "reach")
                .iter()
                .map(|r| Reach {
                    chain: whole(r, "chain"),
                    name: word(r, "name").unwrap_or_default(),
                    nodes: texts(r, "nodes"),
                    indexes: texts(r, "indexes"),
                    seeded: texts(r, "seeded"),
                    revocations: at(r, "revocations"),
                    revocations_from: whole(r, "revocationsFrom"),
                    book: at(r, "book"),
                    book_from: whole(r, "bookFrom"),
                })
                .collect(),
            grants: terms("grants"),
            held: terms("held"),
            sent: rows(&v, "sent").iter().filter_map(|x| Some(Sent { id: word(x, "id")?, title: word(x, "title")?, chain: whole(x, "chain"), txs: texts(x, "txs") })).collect(),
            turning: v.member("turning").filter(|x| x.is_obj()).and_then(|x| {
                Some(Turning { id: word(x, "id")?, root: word(x, "root")?, before: word(x, "before")?, next: word(x, "next")?, given: x.member("given") == Some(&Value::Bool(true)), awaits: word(x, "awaits")?, chain: whole(x, "chain"), txs: texts(x, "txs") })
            }),
            silent: rows(&v, "silent").iter().map(|x| (whole(x, "chain"), whole(x, "rounds"))).collect(),
            told: texts(&v, "told"),
        })
    }

    fn until(&self, now: u64) -> Vec<Note> {
        let mut out = Vec::new();
        for (terms, days, today, go) in [(&self.grants, Key::WatchGrantDays, Key::WatchGrantToday, "grant"), (&self.held, Key::WatchHeldDays, Key::WatchHeldToday, "held")] {
            for x in terms {
                let Some(to) = x.to.filter(|to| now <= *to && to - now <= crate::watchx::SOON_SECS) else { continue };
                let (at, body) = super::deals::days_left(now, to).map_or_else(|| ("today", t(today).to_string()), |left| ("soon", fill1(days, &left)));
                out.push(note(format!("until:{}:{to}:{at}", x.id), &x.title, body, format!("{go}:{}", x.id), true));
            }
        }
        out
    }

    fn kept(&self, all: Vec<Note>) -> Vec<Note> {
        all.into_iter().filter(|x| (x.acts || self.all) && !self.told.contains(&x.id)).collect()
    }
}

fn ident() -> zikaron_seal::envelope::Ident {
    use zikaron_seal::envelope::{Doc, Ident, Owner};
    Ident { owner: Owner::Machine, doc: Doc::Checked, logical: LOGICAL.to_string() }
}

pub fn write(path: &Path, key: &[u8; 32], list: &List) -> Result<(), String> {
    use zikaron_seal::envelope;
    let mut nonce = [0u8; envelope::NONCE];
    zikaron_seal::trouble::fill_random(&mut nonce).map_err(|e| e.tail)?;
    let sealed = envelope::envelope(key, &ident(), &nonce, &list.bytes()).map_err(|e| e.tail)?;
    let next = path.with_extension("next");
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    std::fs::write(&next, sealed).map_err(|e| e.to_string())?;
    std::fs::rename(&next, path).map_err(|e| e.to_string())
}

pub fn read(path: &Path, key: &[u8; 32]) -> Result<List, String> {
    use zikaron_seal::envelope::{self, Doc, Expect, Owner};
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let expect = Expect { owner: Some(Owner::Machine), doc: Doc::Checked, rel: Some(LOGICAL.to_string()) };
    let plain = envelope::unseal(key, &expect, &bytes, LOGICAL, None).map_err(|e| e.tail)?;
    List::read(&plain).ok_or_else(|| "the watch list does not read".to_string())
}

pub fn drop_file(path: &Path) {
    let _ = std::fs::remove_file(path);
    let _ = std::fs::remove_file(path.with_extension("next"));
}

struct Chains<'a> {
    list: &'a List,
    eps: Vec<Endpoint>,
    went: BTreeMap<u64, bool>,
}

impl Chains<'_> {
    fn heard<T>(&mut self, chain: u64, got: Result<T, crate::fault::Fault>) -> Option<T> {
        *self.went.entry(chain).or_default() |= got.is_ok();
        got.ok()
    }

    fn mine(&self, chain: u64) -> Vec<Endpoint> {
        self.eps.iter().filter(|e| e.chain == chain).cloned().collect()
    }

    fn landed(&mut self, chain: u64, txs: &[String]) -> bool {
        let mine = self.mine(chain);
        if mine.is_empty() {
            return false;
        }
        txs.iter().any(|tx| {
            let got = crate::chainx::ask(&mine, "eth_getTransactionReceipt", &Value::Arr(vec![s(tx)]));
            self.heard(chain, got).is_some_and(|r| r.value.member("status").and_then(Value::as_str) == Some("0x1"))
        })
    }

    fn in_book(&mut self, chain: u64, call: zikaron_anchor::book::Call, who: &str) -> Option<String> {
        let at = self.list.reach.iter().find(|r| r.chain == chain)?.book?;
        let who = Address::parse(who)?;
        let got = crate::chainx::book::address(&self.mine(chain), chain, &at, call, &who.0).map_err(crate::fault::Fault::from);
        self.heard(chain, got).map(|a| Address(a).hex())
    }

    fn turning(&mut self) -> Option<Note> {
        use zikaron_anchor::book::Call;
        let x = self.list.turning.clone()?;
        let is = |got: Option<String>| got.is_some_and(|a| a.eq_ignore_ascii_case(&x.next));
        let (stands, body, acts) = match x.awaits.as_str() {
            "declare" => (is(self.in_book(x.chain, Call::Pending, &x.before)), Key::WatchKeyDeclared, true),
            "anchoring" if x.given => (self.landed(x.chain, &x.txs), Key::WatchKeyOut, false),
            "anchoring" => (self.landed(x.chain, &x.txs), Key::WatchKeyTake, true),
            "accede" => (is(self.in_book(x.chain, Call::Current, &x.root)), Key::WatchKeyDone, false),
            _ => return None,
        };
        stands.then(|| note(format!("turn:{}:{}", x.id, x.awaits), t(Key::RotTitle), t(body).to_string(), "rotate".to_string(), acts))
    }

    fn revoked(&mut self) -> Vec<Note> {
        let held: Vec<&Term> = self.list.held.iter().filter(|x| zikaron_glue::notices::chain_of(&x.bytes).is_some_and(|c| self.eps.iter().any(|e| e.chain == c))).collect();
        if held.is_empty() {
            return Vec::new();
        }
        let sites = |chain: u64| {
            let r = self.list.reach.iter().find(|r| r.chain == chain);
            zikaron_anchor::revoke::Sites { revocations: r.and_then(|r| r.revocations), revocations_from: r.map_or(0, |r| r.revocations_from), book: r.and_then(|r| r.book), book_from: r.map_or(0, |r| r.book_from) }
        };
        let bytes: Vec<&[u8]> = held.iter().map(|x| x.bytes.as_slice()).collect();
        let notes = crate::noticex::for_grants(&bytes, &self.eps, &sites);
        let mut out = Vec::new();
        for (x, got) in held.into_iter().zip(notes.per) {
            if let Some(chain) = zikaron_glue::notices::chain_of(&x.bytes) {
                *self.went.entry(chain).or_default() |= got.is_some();
            }
            if got.is_some_and(|g| zikaron_glue::book::withdrawing_notice(&x.bytes, &g).is_some()) {
                out.push(revoked_note(&x.id, &x.title));
            }
        }
        out
    }
}

fn revoked_note(id: &str, title: &str) -> Note {
    note(format!("revoked:{id}"), title, t(Key::AlarmRevoked).to_string(), format!("held:{id}"), true)
}

pub fn round(list: &List, now: u64) -> (Vec<Note>, List) {
    if let Some(l) = Lang::ALL.into_iter().find(|l| l.as_str() == list.lang) {
        crate::lang::set(l);
    }
    zikaron_net::open_up();
    zikaron_net::read_choice(crate::machine::proxy_now);
    let _road = crate::machine::take_road(crate::chainx::route_of(list.route.as_deref()));
    let indexes = crate::chainx::IndexTable {
        nodes: list.reach.iter().flat_map(|r| r.indexes.iter().map(|u| (r.chain, u.clone()))).collect(),
        seeded: list.reach.iter().flat_map(|r| r.seeded.iter().map(|u| (r.chain, u.clone()))).collect(),
    };
    crate::chainx::read_index_table_by_default(indexes);
    let eps = list.reach.iter().flat_map(|r| r.nodes.iter().filter_map(|u| crate::chainx::typed(&format!("{}={u}", r.chain)).ok())).collect();
    let mut chains = Chains { list, eps, went: BTreeMap::new() };
    let mut all = list.until(now);
    all.extend(chains.revoked());
    all.extend(chains.turning());
    for x in &list.sent {
        if chains.landed(x.chain, &x.txs) {
            all.push(anchored_note(&x.id, &x.title));
        }
    }
    let mut next = list.clone();
    for (chain, went) in chains.went {
        if went {
            next.silent.remove(&chain);
            next.told.retain(|k| *k != format!("silent:{chain}"));
            continue;
        }
        let rounds = next.silent.entry(chain).or_default();
        *rounds += 1;
        if *rounds >= SILENT_ROUNDS {
            let name = list.reach.iter().find(|r| r.chain == chain).map(|r| r.name.clone()).unwrap_or_default();
            all.push(note(format!("silent:{chain}"), &name, t(Key::NodesSilent).to_string(), "net".to_string(), true));
        }
    }
    (next.kept(all), next)
}

fn anchored_note(id: &str, title: &str) -> Note {
    note(format!("anchored:{id}"), title, t(Key::LampAnchored).to_string(), format!("entry:{id}"), false)
}

pub fn posted(list: &List, ids: &[String]) -> List {
    let mut next = list.clone();
    next.told.extend(ids.iter().filter(|x| !list.told.contains(x)).cloned());
    next
}

pub(super) struct Watch {
    path: PathBuf,
    key: [u8; 32],
    pub(super) list: List,
    pub(super) fresh: bool,
}

fn who(sh: &Shell) -> Option<String> {
    let (row, _) = sh.seated()?;
    Some(format!("{}:{}", row.id, sh.settings.role.as_str()))
}

fn reach(sh: &Shell) -> Vec<Reach> {
    let table = crate::chainx::index_table(&sh.settings);
    let of = |all: &[(u64, String)], chain: u64| all.iter().filter(|(c, _)| *c == chain).map(|(_, u)| u.clone()).collect::<Vec<_>>();
    sh.settings
        .chains
        .iter()
        .filter(|c| !c.nodes.is_empty())
        .map(|c| {
            let sites = sh.settings.sites(c.chain_id);
            Reach {
                chain: c.chain_id,
                name: crate::readnets::chain_name(c.chain_id, c.name.as_deref()),
                nodes: c.nodes.clone(),
                indexes: of(&table.nodes, c.chain_id),
                seeded: of(&table.seeded, c.chain_id),
                revocations: sites.revocations,
                revocations_from: sites.revocations_from,
                book: sites.book,
                book_from: sites.book_from,
            }
        })
        .collect()
}

fn turning(sh: &Shell) -> Option<Turning> {
    let r = shown::seen(sh).rotation(true);
    let (row, seat) = sh.seated()?;
    let root = crate::action::ledger_root_read(sh).or(row.address(seat))?.hex();
    let next = r.made.or(r.given).or(r.current)?.hex();
    let writes = sh.settings.chain_id()?;
    let txs = |id: &str| sh.queue.items.iter().find(|q| q.id.eq_ignore_ascii_case(id)).and_then(|q| q.step.awaited()).map(|(txs, _)| txs).unwrap_or_default();
    let (id, awaits, chain, txs) = match &r.stage {
        Stage::Declare { chain } => (next.clone(), "declare", *chain, Vec::new()),
        Stage::Anchoring { id } => (id.clone(), "anchoring", writes, txs(id)),
        Stage::Accede { chain } => (next.clone(), "accede", *chain, Vec::new()),
        _ => return None,
    };
    let before = if r.stage.step() == Some(1) { r.current?.hex() } else { root.clone() };
    Some(Turning { id: format!("{id}:{chain}"), root, before, next, given: r.handed.is_some(), awaits: awaits.to_string(), chain, txs })
}

fn listed(sh: &Shell, was: &List, all: bool) -> Option<List> {
    let who = who(sh)?;
    let seen = shown::seen(sh);
    let same = was.who == who;
    let kept = |x: &Vec<Term>| if same { x.clone() } else { Vec::new() };
    let author = sh.settings.role == crate::roles::Role::Author;
    let grants = match (&sh.grants, author) {
        (_, false) => Vec::new(),
        (None, _) => kept(&was.grants),
        (Some(g), _) => g.iter().filter(|x| !x.revoked && x.window.is_some()).map(|x| Term { id: x.id.clone(), title: clipped(&seen.work_label(&x.work)), to: x.window.map(|w| w.1), bytes: Vec::new() }).collect(),
    };
    let gone = |id: &str| sh.cards.as_ref().is_some_and(|(c, _)| c.iter().any(|c| c.id.eq_ignore_ascii_case(id) && c.failed.iter().any(|x| x == zikaron_kit::tokens::Check::Revoked.as_str())));
    let held = match (&sh.held, author) {
        (_, true) => Vec::new(),
        (None, _) => kept(&was.held),
        (Some(h), _) => h.iter().filter(|x| !gone(&x.id)).map(|x| Term { id: x.id.clone(), title: clipped(&seen.held_record_name(&x.id)), to: x.window.map(|w| w.1), bytes: x.bytes.clone() }).collect(),
    };
    let sent = sh.queue.items.iter().filter_map(|q| q.step.awaited().map(|(txs, chain)| Sent { id: q.id.clone(), title: clipped(&crate::shown::persona::row_named(sh, &q.id)), chain, txs })).collect();
    Some(List {
        who,
        lang: crate::lang::lang().as_str().to_string(),
        all,
        route: sh.machine.proxy.clone(),
        reach: reach(sh),
        grants,
        held,
        sent,
        turning: turning(sh),
        silent: if same { was.silent.clone() } else { BTreeMap::new() },
        told: if same { was.told.iter().filter(|x| x.as_str() != BROKEN || sh.ledger_verdict() != Some(crate::shell::Verdict::Normal)).cloned().collect() } else { Vec::new() },
    })
}

fn seen_here(sh: &Shell, was: &List, now: &List, clock: u64) -> Vec<Note> {
    let mut all = now.until(clock);
    for x in was.held.iter().filter(|x| !now.held.iter().any(|y| y.id == x.id)) {
        if sh.held.as_ref().is_some_and(|h| h.iter().any(|y| y.id == x.id)) {
            all.push(revoked_note(&x.id, &x.title));
        }
    }
    for x in was.sent.iter().filter(|x| !now.sent.iter().any(|y| y.id == x.id)) {
        if sh.queue.anchored_here(&x.id) {
            all.push(anchored_note(&x.id, &x.title));
        }
    }
    if let Some(x) = was.turning.as_ref() {
        let to = now.turning.as_ref().map(|y| y.awaits.as_str());
        let stage = crate::action::rotation_stage(sh);
        let done = match (x.awaits.as_str(), to) {
            ("declare", None) if stage == Some(Stage::Write) => Some((Key::WatchKeyDeclared, true)),
            ("anchoring", _) if to != Some("anchoring") && x.given => Some((Key::WatchKeyOut, false)),
            ("anchoring", Some("accede")) => Some((Key::WatchKeyTake, true)),
            ("accede", None) if stage == Some(Stage::Done) || matches!(stage, Some(Stage::Sweep { then: None, .. })) => Some((Key::WatchKeyDone, false)),
            _ => None,
        };
        if let Some((body, acts)) = done {
            all.push(note(format!("turn:{}:{}", x.id, x.awaits), t(Key::RotTitle), t(body).to_string(), "rotate".to_string(), acts));
        }
    }
    if sh.settings.role == crate::roles::Role::Author && sh.ledger_verdict() == Some(crate::shell::Verdict::Abnormal) {
        all.push(note(BROKEN.to_string(), t(Key::NavLogView), t(Key::LedgerBrokenShort).to_string(), "ledger".to_string(), true));
    }
    all
}

impl Hand {
    pub fn watch(&mut self, path: &str, key: Option<&[u8]>) -> Result<(), String> {
        let path = PathBuf::from(path);
        let Some(key) = key else {
            drop_file(&path);
            self.watch = None;
            return Ok(());
        };
        let key = <[u8; 32]>::try_from(key).map_err(|_| "the watch key is not 32 bytes".to_string())?;
        let list = read(&path, &key).unwrap_or_default();
        self.watch = Some(Watch { path, key, list, fresh: true });
        if self.shell.unlocked() && !self.write_list() {
            drop_file(&self.watch.take().map(|w| w.path).unwrap_or_default());
            return Err("there is no identity to watch for".to_string());
        }
        Ok(())
    }

    pub fn watch_kind(&mut self, all: bool) -> Result<(), String> {
        let w = self.watch.as_mut().ok_or("the watch is off")?;
        w.list.all = all;
        w.fresh = true;
        write(&w.path, &w.key, &w.list)
    }

    fn write_list(&mut self) -> bool {
        let Some(w) = self.watch.as_mut() else { return false };
        let Some(now) = listed(&self.shell, &w.list, w.list.all) else { return false };
        if now == w.list && w.path.exists() {
            return true;
        }
        w.list = now;
        if let Err(e) = write(&w.path, &w.key, &w.list) {
            self.shell.faults.push(crate::fault::Fault::unknown(e));
        }
        true
    }

    pub(super) fn watch_turn(&mut self, arrived: Vec<Note>) -> (Vec<Note>, bool) {
        let gone = self.shell.vault.absent() || (self.shell.unlocked() && who(&self.shell).is_none() && self.shell.identities.is_some());
        let Some(w) = self.watch.as_mut() else { return (Vec::new(), false) };
        if gone {
            drop_file(&w.path);
            self.watch = None;
            return (Vec::new(), true);
        }
        if !self.shell.unlocked() {
            return (Vec::new(), false);
        }
        w.fresh = false;
        if let Ok(on_disk) = read(&w.path, &w.key) {
            w.list.told = on_disk.told;
            w.list.silent = on_disk.silent;
        }
        let was = w.list.clone();
        let Some(now) = listed(&self.shell, &was, was.all) else { return (Vec::new(), false) };
        let mut all = if was.who == now.who { seen_here(&self.shell, &was, &now, (self.shell.clock)()) } else { now.until((self.shell.clock)()) };
        all.extend(arrived);
        let notes = now.kept(all);
        let ids: Vec<String> = notes.iter().map(|x| x.id.clone()).collect();
        w.list = posted(&now, &ids);
        if w.list != was || !w.path.exists() {
            if let Err(e) = write(&w.path, &w.key, &w.list) {
                self.shell.faults.push(crate::fault::Fault::unknown(e));
            }
        }
        (notes, false)
    }

    pub(super) fn watch_out(&self) -> Value {
        obj(vec![("on", b(self.watch.is_some())), ("all", b(self.watch.as_ref().is_some_and(|w| w.list.all)))])
    }
}

pub(super) fn arrived_note(shell: &Shell, row: &str, to: u64, amount: &str) -> Note {
    note(format!("arrived:{row}"), &fill1(Key::SaidBridgeArrived, &shown::seen(shell).chain_label(to)), amount.to_string(), "net".to_string(), false)
}

pub(super) fn update_note(id: &str, said: &str) -> Note {
    note(format!("update:{id}"), t(Key::UpdateRow), said.to_string(), "about".to_string(), true)
}

pub fn note_out(x: &Note) -> Value {
    obj(vec![("id", s(&x.id)), ("title", s(&x.title)), ("body", s(&x.body)), ("go", s(&x.go))])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ledger_that_breaks_again_is_said_again() {
        let mut sh = Shell::boot(zikaron_ui::skin::Dressed { found: zikaron_ui::fonts::Found::none(), missing: Vec::new() });
        sh.seat_identities(Some(crate::identity::Registry { current: Some((ROW.into(), crate::roles::Role::Author)), rows: vec![one_row()], left: Vec::new() }));
        let audit = |broken: bool| crate::shell::AuditRead { label: String::new(), complete: true, broken, entries: 1, report: Value::Null, unanswered: Vec::new(), unproven: Vec::new(), asked: 1, single_source: false, fragment: Value::Null, at: 0.0, mark: 0, seen: None, rows_gen: 0, nodes: Vec::new() };
        let mut list = listed(&sh, &List::default(), false).expect("someone to watch for");
        let mut told = |ok: bool| {
            sh.audit = Some(audit(!ok));
            sh.ledger_ok = Some(ok);
            let was = list.clone();
            let now = listed(&sh, &was, false).expect("a list");
            let notes = now.kept(seen_here(&sh, &was, &now, 1));
            list = posted(&now, &notes.iter().map(|x| x.id.clone()).collect::<Vec<_>>());
            notes.into_iter().map(|x| x.go).collect::<Vec<_>>()
        };
        assert_eq!(told(false), ["ledger"], "victim: one who taps the notice and lands where they already were");
        assert!(told(false).is_empty(), "said once while it stands");
        assert!(told(true).is_empty());
        assert_eq!(told(false), ["ledger"], "victim: one whose ledger breaks a second time and hears nothing");
    }

    const ROW: &str = "0x1111111111111111111111111111111111111111";

    fn one_row() -> crate::identity::Row {
        crate::identity::Row {
            id: ROW.into(),
            keys: crate::identity::Keys::One { seat: crate::roles::Role::Author, addr: Address([0x11; 20]) },
            author_office: None,
            grantee_office: None,
            author_home: String::new(),
            grantee_home: String::new(),
            backed_words: false,
            backed_file: false,
            backup_at: String::new(),
            label: String::new(),
            created: String::new(),
            network: None,
            unread_network: None,
            reroot_of: None,
            last_seat: None,
        }
    }

    #[test]
    fn a_title_is_cut_at_twelve_wide_or_twenty_four_narrow() {
        assert_eq!(clipped("雪山日出第一组全景照片"), "雪山日出第一组全景照片");
        let cut = clipped("雪山日出第一组全景照片原始文件");
        assert!(cut.ends_with('\u{2026}') && cut.chars().count() <= 12, "victim: one whose lock screen shows a whole note: {cut}");
        assert_eq!(clipped("dawn.jpg"), "dawn.jpg");
        assert_eq!(clipped(&"a".repeat(40)).chars().count(), 24);
    }

    #[test]
    fn a_list_reads_back_as_written() {
        let l = List {
            who: "x:author".into(),
            lang: "zh".into(),
            all: true,
            route: Some("none".into()),
            reach: vec![Reach { chain: 10, name: "OP".into(), nodes: vec!["https://a.example".into()], book: Some([7; 20]), book_from: 9, ..Reach::default() }],
            grants: vec![Term { id: "0x01".into(), title: "a".into(), to: Some(9), bytes: Vec::new() }],
            held: vec![Term { id: "0x02".into(), title: "b".into(), to: None, bytes: vec![1, 2] }],
            sent: vec![Sent { id: "0x03".into(), title: "c".into(), chain: 10, txs: vec!["0x04".into()] }],
            turning: Some(Turning { id: "0x05:10".into(), root: "0x06".into(), before: "0x07".into(), next: "0x08".into(), given: true, awaits: "anchoring".into(), chain: 10, txs: vec!["0x09".into()] }),
            silent: [(10, 1)].into(),
            told: vec!["until:0x01:9:soon".into()],
        };
        assert_eq!(List::read(&l.bytes()), Some(l));
    }
}
