use crate::chainx::Endpoint;
use crate::fault::{Fault, Known};
use crate::home::Home;
use crate::key::Address;
use zikaron::json::Value;
use zikaron::v2::tokens::{Key, Label};
use zikaron_anchor::rpc;
use zikaron_glue::book;
use zikaron_anchor::scan::{self, Scanned};

pub fn complete() -> &'static str {
    Label::Complete.as_str()
}

pub fn whole(label: &str, asked: usize, unanswered: &[String]) -> bool {
    zikaron_send::keep::whole(label, asked, !unanswered.is_empty())
}

pub struct Verdict {
    pub label: String,
    pub complete: bool,
    pub report: Value,
    pub book: Option<book::Ledger>,
    pub entries: usize,
    pub unanswered: Vec<String>,
    pub unproven: Vec<zikaron_send::Why>,
    pub asked: usize,
    pub single_source: bool,
    pub fragment: Value,
    pub root: String,
}

impl Verdict {
    pub fn tag(&self) -> Option<Label> {
        Label::parse(&self.label)
    }

    pub fn broken(&self) -> bool {
        self.tag() == Some(Label::BrokenChain)
    }

    pub fn lacks_anchored(&self) -> bool {
        !rows_of(&self.report, Key::Missing).is_empty()
    }
}

pub const ITEMS: [Key; 16] = [
    Key::Root,
    Key::Basis,
    Key::Entries,
    Key::Findings,
    Key::Missing,
    Key::Anchored,
    Key::Unanchored,
    Key::Excluded,
    Key::Retired,
    Key::UnknownType,
    Key::Malformed,
    Key::Unproven,
    Key::Void,
    Key::Discarded,
    Key::Continues,
    Key::LabelKey,
];

pub struct Item {
    pub key: &'static str,
    pub count: Option<usize>,
    pub said: String,
}

pub fn items(report: &Value) -> Vec<Item> {
    ITEMS
        .into_iter()
        .map(|k| {
            let name = k.as_str();
            match member(report, name) {
                Some(Value::Arr(a)) => Item { key: name, count: Some(a.len()), said: String::new() },
                Some(Value::Str(s)) => Item { key: name, count: None, said: s.clone() },
                Some(Value::Int(n)) => Item { key: name, count: None, said: n.to_string() },
                Some(Value::Obj(m)) => Item { key: name, count: Some(m.len()), said: String::new() },
                Some(other) => Item { key: name, count: None, said: format!("{other:?}") },
                None => Item { key: name, count: None, said: String::new() },
            }
        })
        .collect()
}

pub fn rows_of(report: &Value, k: Key) -> Vec<Value> {
    rows_in(report, k).to_vec()
}

pub fn rows_in(report: &Value, k: Key) -> &[Value] {
    match member(report, k.as_str()) {
        Some(Value::Arr(a)) => a,
        _ => &[],
    }
}

pub fn same_but_height(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Obj(x), Value::Obj(y)) => x.len() == y.len() && x.iter().zip(y).all(|((k, v), (l, w))| k == l && (k == "toBlock" || same_but_height(v, w))),
        (Value::Arr(x), Value::Arr(y)) => x.len() == y.len() && x.iter().zip(y).all(|(v, w)| same_but_height(v, w)),
        _ => a == b,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Unknown {
    pub convention: usize,
    pub faces: usize,
    pub left: usize,
}

pub fn unknown_of(report: &Value, rows: &[crate::ledgerx::Row]) -> Unknown {
    let count = items(report).iter().find(|i| i.key == Key::UnknownType.as_str()).and_then(|i| i.count).unwrap_or(0);
    let convention = crate::retractx::old_retractions(rows);
    let faces = rows.iter().filter(|r| r.law == zikaron_glue::book::Law::Two && r.kind == zikaron_glue::book::Kind::Face).count();
    Unknown { convention, faces, left: count.saturating_sub(convention + faces) }
}

pub fn entry_ids(report: &Value, k: Key) -> std::collections::BTreeSet<String> {
    rows_in(report, k)
        .iter()
        .filter_map(|r| match r {
            Value::Str(id) => Some(id.to_ascii_lowercase()),
            other => member(other, "entry_id").and_then(|v| v.as_str()).map(str::to_ascii_lowercase),
        })
        .collect()
}

pub fn held_on(report: &Value, chain: u64, id: &str, by: &str) -> bool {
    if anchored_on(report, chain).contains(&id.to_ascii_lowercase()) {
        return true;
    }
    let text = |row: &Value, k: &str| member(row, k).and_then(|v| v.as_str()).map(str::to_ascii_lowercase);
    matches!(member(report, "discarded"), Some(Value::Arr(rows)) if rows.iter().any(|r| {
        (chain == 0 || matches!(member(r, "chainId"), Some(Value::Int(c)) if *c == chain))
            && text(r, "hash").as_deref() == Some(id.to_ascii_lowercase().as_str())
            && text(r, "sender").as_deref() == Some(by.to_ascii_lowercase().as_str())
    }))
}

pub fn anchored_on(report: &Value, chain: u64) -> std::collections::BTreeSet<String> {
    book::anchored_on(report, chain)
}

fn member<'a>(v: &'a Value, k: &str) -> Option<&'a Value> {
    match v {
        Value::Obj(m) => m.iter().find(|(n, _)| n == k).map(|(_, x)| x),
        _ => None,
    }
}

fn empty_basis() -> Value {
    Value::Obj(vec![("chains".to_string(), Value::Arr(Vec::new()))])
}

fn no_root(n: book::NoRoot) -> Fault {
    match n {
        book::NoRoot::Empty => Fault::known(Known::NoGenesis, crate::lang::both_of(|| crate::fault::spoken(crate::fault::translate(Known::NoGenesis)))),
        book::NoRoot::Forked(n) => Fault::known(Known::ForkedRoot, crate::lang::both_of(|| crate::lang::filln(crate::lang::Key::Tail079, &[&(n).to_string()]))),
    }
}

fn unread(u: book::Unread) -> Fault {
    match u {
        book::Unread::Root(n) => no_root(n),
        book::Unread::Fragment => Fault::known(Known::AuditInput, crate::lang::both_of(|| crate::lang::t(crate::lang::Key::Tail080).to_string())),
        book::Unread::Domain(t) => Fault::known(Known::AuditInput, crate::lang::both_of(|| format!("{} · {t}", crate::lang::t(crate::lang::Key::Tail081)))),
        book::Unread::NoLabel => Fault::known(Known::AuditInput, crate::lang::both_of(|| crate::lang::t(crate::lang::Key::Tail081).to_string())),
    }
}

pub fn root_of(items: &[Vec<u8>]) -> Result<String, Fault> {
    book::root_of(items).map_err(no_root)
}

pub fn ledger_of(items: &[Vec<u8>], want: &str, author: &str) -> Option<Vec<Vec<u8>>> {
    book::ledger_of(items, want, author)
}

pub fn offline(home: &Home) -> Result<Verdict, Fault> {
    let ledger = home.ledger()?;
    let pile = ledger
        .pile()?;
    ask(&pile.items, &Scanned { anchors: Vec::new(), basis: empty_basis(), candidates: Vec::new() })
}

pub fn offline_items(items: &[Vec<u8>]) -> Result<Verdict, Fault> {
    ask(items, &Scanned { anchors: Vec::new(), basis: empty_basis(), candidates: Vec::new() })
}

pub fn ask(items: &[Vec<u8>], scanned: &Scanned) -> Result<Verdict, Fault> {
    ask_from(items, &scan::fragment(scanned), Vec::new(), 0, false)
}

pub fn ask_from(
    items: &[Vec<u8>],
    fragment: &Value,
    unanswered: Vec<String>,
    asked: usize,
    single_source: bool,
) -> Result<Verdict, Fault> {
    let read = book::read(items, fragment).map_err(unread)?;
    let label = read.label.as_str().to_string();
    Ok(Verdict {
        complete: label == complete(),
        label,
        report: read.merged(),
        entries: items.len(),
        root: read.root.clone(),
        book: Some(read),
        unanswered,
        unproven: Vec::new(),
        asked,
        single_source,
        fragment: fragment.clone(),
    })
}

pub fn input_of(items: &[Vec<u8>], fragment: &Value) -> Result<Value, Fault> {
    let root = root_of(items)?;
    book::input_of(&root, items, fragment).map_err(unread)
}

pub fn hop_root(grant: &[u8], stated: Option<&str>, notices: Option<&Value>) -> Result<String, Fault> {
    match stated {
        Some(r) => Ok(r.to_ascii_lowercase()),
        None => zikaron_glue::notices::root_for(grant, notices).ok_or_else(|| Fault::known(Known::NotAGrant, String::new())),
    }
}

pub fn input_for(grant: &[u8], items: &[Vec<u8>], fragment: &Value, stated: Option<&str>, notices: Option<&Value>) -> Result<Value, Fault> {
    book::input_of(&hop_root(grant, stated, notices)?, items, fragment).map_err(unread)
}

pub fn first_anchored_under(root: &str, items: &[Vec<u8>], fragment: &Value) -> Option<Vec<(String, u64)>> {
    let read = book::read_under(root, items, fragment).ok()?;
    Some(read.first.iter().map(|(id, f)| (id.clone(), f.block_timestamp)).collect())
}

pub fn read(items: &[Vec<u8>], fragment: &Value) -> Result<book::Ledger, Fault> {
    book::read(items, fragment).map_err(unread)
}

pub use zikaron_glue::recordcheck::FirstAnchor;

pub fn first_anchored(items: &[Vec<u8>], fragment: &Value) -> Option<Vec<(String, u64)>> {
    let read = read(items, fragment).ok()?;
    Some(read.first.iter().map(|(id, f)| (id.clone(), f.block_timestamp)).collect())
}

pub fn anchored_at(copy: Option<&[Vec<u8>]>, under: Option<&str>, fragment: &Value, id: &str, author: &str) -> Option<u64> {
    let held = |items: &[Vec<u8>]| items.iter().any(|b| zikaron::hexfmt::encode(&zikaron::entry::entry_id(b)).eq_ignore_ascii_case(id));
    match copy {
        Some(items) if held(items) => {
            let read = match under {
                Some(root) => first_anchored_under(root, items, fragment),
                None => first_anchored(items, fragment),
            };
            read.and_then(|at| at.into_iter().find(|(i, _)| i.eq_ignore_ascii_case(id)).map(|(_, t)| t))
        }
        _ => first_anchor_by(fragment, id, author),
    }
}

pub fn first_anchor_by(fragment: &Value, id: &str, author: &str) -> Option<u64> {
    let bare = |x: &str| x.trim().trim_start_matches("0x").to_ascii_lowercase();
    let Some(Value::Arr(anchors)) = fragment.member("anchors") else { return None };
    anchors
        .iter()
        .filter(|a| a.member("hash").and_then(Value::as_str).is_some_and(|h| bare(h) == bare(id)))
        .filter(|a| a.member("sender").and_then(Value::as_str).is_some_and(|x| bare(x) == bare(author)))
        .filter_map(|a| match a.member("blockTimestamp") {
            Some(Value::Int(t)) if *t <= zikaron::json::MAX_INT => Some(*t),
            _ => None,
        })
        .min()
}

pub fn first_anchors(items: &[Vec<u8>], fragment: &Value) -> Option<Vec<(String, FirstAnchor)>> {
    let read = read(items, fragment).ok()?;
    Some(read.first.into_iter().collect())
}

pub fn name_registry(first: &mut FirstAnchor, emitters: &zikaron_anchor::scan::Emitters) {
    let h32 = |s: &str| -> Option<[u8; 32]> { zikaron::hexfmt::decode(s)?.try_into().ok() };
    let (Some(tx), Some(hash)) = (h32(&first.tx), h32(&first.hash)) else { return };
    if let Some(set) = emitters.get(&(first.chain_id, first.block_number, tx, hash)) {
        first.registry = set.iter().next().map(|a| zikaron::hexfmt::encode(a));
    }
}

pub fn revocation_contract(sites: &zikaron_anchor::revoke::Sites, at: &str) -> bool {
    sites.revocations.is_some_and(|r| zikaron::hexfmt::decode(at).is_some_and(|a| a.as_slice() == r.as_slice()))
}

pub fn empty_fragment() -> Value {
    scan::fragment(&Scanned { anchors: Vec::new(), basis: empty_basis(), candidates: Vec::new() })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ground {
    pub chain: u64,
    pub registry: Address,
    pub from_block: u64,
    pub to_block: u64,
    pub senders: Vec<String>,
    pub earlier: Vec<Window>,
    pub sites: zikaron_anchor::revoke::Sites,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Window {
    pub chain: u64,
    pub registry: Address,
    pub from_block: u64,
    pub to_block: u64,
    pub sites: zikaron_anchor::revoke::Sites,
}

impl Ground {
    pub fn only(&self, w: Option<&Window>) -> Ground {
        match w {
            None => Ground { earlier: Vec::new(), ..self.clone() },
            Some(w) => Ground { chain: w.chain, registry: w.registry, from_block: w.from_block, to_block: w.to_block, senders: self.senders.clone(), earlier: Vec::new(), sites: w.sites },
        }
    }

    pub fn sites_of(&self, chain: u64) -> zikaron_anchor::revoke::Sites {
        if chain == self.chain {
            return self.sites;
        }
        self.earlier.iter().find(|w| w.chain == chain).map_or_else(|| zikaron_anchor::revoke::Sites::table(chain), |w| w.sites)
    }
}

pub fn senders_of(items: &[Vec<u8>]) -> Vec<String> {
    zikaron_glue::basis::senders_of(items)
}

pub fn basis_of(g: &Ground) -> Value {
    let registries = zikaron_glue::notices::registries_of(&g.sites, &g.registry.hex());
    zikaron_glue::basis::basis_of(&zikaron_glue::basis::Window { chain: g.chain, registries: &registries, from_block: g.from_block, to_block: g.to_block, senders: &g.senders })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facts {
    Local,
    Bare,
}

impl Facts {
    fn known_single(self) -> scan::Known {
        match self {
            Facts::Local => crate::checkedx::read_single(),
            Facts::Bare => scan::Known::default(),
        }
    }
}

pub struct Scanned1 {
    pub anchors: usize,
    pub asked: usize,
    pub fragment: zikaron::json::Value,
}

pub fn scan_once(eps: &[Endpoint], g: &Ground) -> Result<Scanned1, Fault> {
    scan_once_noting(eps, g).map(|(s, _)| s)
}

pub fn scan_once_noting(eps: &[Endpoint], g: &Ground) -> Result<(Scanned1, scan::Emitters), Fault> {
    scan_once_heard(eps, g).map(|(s, e, _)| (s, e)).map_err(Fault::from)
}

pub fn scan_once_heard(eps: &[Endpoint], g: &Ground) -> Result<(Scanned1, scan::Emitters, Vec<String>), Unread> {
    scan_table(eps, &zikaron::json::canon_bytes(&basis_of(g)))
}

pub fn scan_first(eps: &[Endpoint], basis_bytes: &[u8]) -> Result<(Scanned1, scan::Emitters), Fault> {
    scan_table(eps, basis_bytes).map(|(s, e, _)| (s, e)).map_err(Fault::from)
}

pub struct Unread {
    pub fault: Fault,
    pub unanswered: Vec<String>,
}

impl From<Unread> for Fault {
    fn from(u: Unread) -> Fault {
        u.fault
    }
}

pub fn scan_table(eps: &[Endpoint], basis_bytes: &[u8]) -> Result<(Scanned1, scan::Emitters, Vec<String>), Unread> {
    scan_table_picked(eps, basis_bytes, &scan::Pick::All)
}

pub fn scan_table_picked(eps: &[Endpoint], basis_bytes: &[u8], pick: &scan::Pick) -> Result<(Scanned1, scan::Emitters, Vec<String>), Unread> {
    zikaron_send::node::stand_together(eps);
    let mut chains: Vec<u64> = eps.iter().map(|e| e.chain).collect();
    chains.sort_unstable();
    chains.dedup();
    type Read = (Scanned1, scan::Emitters);
    let round = |k: usize, asked: &mut usize| -> Option<(Vec<(u64, String)>, Result<Result<Read, ()>, scan::Refusal>)> {
        let (mut used, mut https): (Vec<(u64, String)>, Vec<(u64, Box<dyn rpc::Endpoint + Send>)>) = (Vec::new(), Vec::new());
        for c in &chains {
            crate::chainx::speak();
            let Some(url) = zikaron_send::agree::nth_for(eps, *c, k) else { continue };
            if let Some(h) = zikaron_send::node::endpoint_at(&url) {
                used.push((*c, url));
                https.push((*c, h));
            }
        }
        if https.is_empty() {
            return None;
        }
        *asked += https.len();
        let mut handed: Vec<(u64, &mut (dyn rpc::Endpoint + Send))> = https.iter_mut().map(|(c, h)| (*c, &mut **h as &mut (dyn rpc::Endpoint + Send))).collect();
        let got = match scan::run_knowing_picked(basis_bytes, &mut handed, &Facts::Local.known_single(), pick) {
            Ok(Ok((s, emitters, seen))) => {
                let _ = crate::checkedx::add_single(&seen);
                Ok(Ok((Scanned1 { anchors: s.anchors.len() + s.candidates.len(), asked: 0, fragment: scan::fragment(&s) }, emitters)))
            }
            Ok(Err(_)) => Ok(Err(())),
            Err(r) => Err(r),
        };
        Some((used, got))
    };
    let no_label = || Fault::known(Known::AuditInput, crate::lang::both_of(|| crate::lang::t(crate::lang::Key::Tail083).to_string()));
    type Tried = (usize, Vec<(u64, String)>, Result<Result<Read, ()>, scan::Refusal>);
    let words = |tried: &[Tried]| tried.iter().filter_map(|(_, used, r)| r.as_ref().err().map(|r| refused_words(used, r))).collect::<Vec<String>>();
    let mut tried: Vec<Tried> = Vec::new();
    let mut asked = 0usize;
    for k in 0..zikaron_send::agree::rounds(eps) {
        match round(k, &mut asked) {
            None => {}
            Some((_, Ok(Ok((mut s, emitters))))) => {
                s.asked = asked;
                return Ok((s, emitters, words(&tried)));
            }
            Some((_, Ok(Err(())))) => return Err(Unread { fault: no_label(), unanswered: words(&tried) }),
            Some((used, Err(r))) => tried.push((k, used, Err(r))),
        }
    }
    if tried.is_empty() {
        let fault = Fault::known(Known::NoEndpoint, crate::lang::both_of(|| crate::lang::t(crate::lang::Key::Tail082).to_string()));
        return Err(Unread { fault, unanswered: Vec::new() });
    }
    zikaron_anchor::action::cut_and_ask(
        &mut tried,
        |_, (_, used, _)| used.iter().map(|(_, u)| zikaron_anchor::endpoints::place_of(u)).collect(),
        |(_, _, r)| r.is_ok(),
        |(_, _, r)| r.as_ref().err().is_some_and(scan::Refusal::cut),
        |idx, tried| {
            let mut out = Vec::new();
            for i in idx {
                let k = tried[*i].0;
                let Some((used, got)) = round(k, &mut asked) else {
                    let kept = match &tried[*i].2 {
                        Err(r) => Err(r.clone()),
                        Ok(_) => Err(scan::Refusal::Unanswered { chain: 0, asked: scan::Asked::Short }),
                    };
                    out.push((k, tried[*i].1.clone(), kept));
                    continue;
                };
                let read = got.is_ok();
                out.push((k, used, got));
                if read {
                    break;
                }
            }
            out
        },
    );
    if let Some(i) = tried.iter().position(|(_, _, r)| r.is_ok()) {
        let before = words(&tried[..i]);
        return match tried.swap_remove(i).2 {
            Ok(Ok((mut s, emitters))) => {
                s.asked = asked;
                Ok((s, emitters, before))
            }
            _ => Err(Unread { fault: no_label(), unanswered: before }),
        };
    }
    let mut said = words(&tried);
    said.extend(chains.iter().flat_map(|c| zikaron_anchor::action::index_misses(*c)).map(|m| format!("{} {}", m.chain, m.evidence())));
    let refused: Vec<scan::Refusal> = tried.into_iter().filter_map(|(_, _, r)| r.err()).collect();
    Err(Unread { fault: Fault::scan_refused(said.join("; "), &refused), unanswered: said })
}

fn refused_words(used: &[(u64, String)], r: &scan::Refusal) -> String {
    let chain = match r {
        scan::Refusal::Unanswered { chain, .. } | scan::Refusal::NoEndpoint(chain) => Some(*chain),
        scan::Refusal::ChainIdMismatch { declared, .. } => Some(*declared),
        scan::Refusal::TxNotItself(_) | scan::Refusal::Malformed(_) => None,
    };
    let node = chain.and_then(|c| used.iter().find(|(x, _)| *x == c)).or(used.first()).map(|(_, u)| zikaron_net::sayable(u));
    match node {
        Some(n) => format!("{n} {}", Fault::scan_tail(r)),
        None => Fault::scan_tail(r),
    }
}

pub struct Agreed {
    pub fragment: Value,
    pub unanswered: Vec<String>,
    pub unproven: Vec<zikaron_send::Why>,
    pub asked: usize,
    pub single_source: bool,
}

pub enum Scan {
    Basis(Agreed),
    NoLabel { report: Value, unanswered: Vec<String>, asked: usize },
}

pub fn scan_agreed(eps: &[Endpoint], g: &Ground) -> Result<Scan, Fault> {
    scan_agreed_with(eps, g, Facts::Local)
}

pub fn scan_agreed_with(eps: &[Endpoint], g: &Ground, facts: Facts) -> Result<Scan, Fault> {
    scan_agreed_bytes_with(eps, &zikaron::json::canon_bytes(&basis_of(g)), facts)
}

pub fn scan_agreed_bytes(eps: &[Endpoint], basis_bytes: &[u8]) -> Result<Scan, Fault> {
    scan_agreed_bytes_with(eps, basis_bytes, Facts::Local)
}

pub fn scan_agreed_bytes_with(eps: &[Endpoint], basis_bytes: &[u8], facts: Facts) -> Result<Scan, Fault> {
    scan_agreed_bytes_picked(eps, basis_bytes, facts, &zikaron_anchor::scan::Pick::All)
}

pub fn scan_agreed_picked(eps: &[Endpoint], g: &Ground, facts: Facts, pick: &zikaron_anchor::scan::Pick) -> Result<Scan, Fault> {
    scan_agreed_bytes_picked(eps, &zikaron::json::canon_bytes(&basis_of(g)), facts, pick)
}

pub fn scan_agreed_bytes_picked(eps: &[Endpoint], basis_bytes: &[u8], facts: Facts, pick: &zikaron_anchor::scan::Pick) -> Result<Scan, Fault> {
    crate::chainx::speak();
    let got = match facts {
        Facts::Local => zikaron_send::agree::scan_picked(eps, basis_bytes, &crate::sendx::Local, pick),
        Facts::Bare => zikaron_send::agree::scan_picked(eps, basis_bytes, &zikaron_send::Bare, pick),
    }?;
    let said = |w: &[zikaron_send::Why]| w.iter().map(crate::chainx::said_of).collect::<Vec<String>>();
    Ok(match got {
        zikaron_send::agree::Scan::Basis(a) => Scan::Basis(Agreed { fragment: a.fragment, unanswered: if a.partial { said(&a.unanswered) } else { Vec::new() }, unproven: a.unproven, asked: a.asked, single_source: a.single_source }),
        zikaron_send::agree::Scan::NoLabel { report, unanswered, asked } => Scan::NoLabel { report, unanswered: said(&unanswered), asked },
    })
}

pub fn scan_basis(eps: &[Endpoint], g: &Ground) -> Result<Scan, Fault> {
    if g.earlier.is_empty() {
        return scan_agreed(eps, g);
    }
    let windows: Vec<Ground> = std::iter::once(g.only(None)).chain(g.earlier.iter().map(|w| g.only(Some(w)))).collect();
    let each: Vec<zikaron_anchor::endpoints::Each<(Ground, Vec<Endpoint>)>> =
        windows.iter().map(|w| zikaron_anchor::endpoints::Each::new(w.chain, (w.clone(), eps.iter().filter(|e| e.chain == w.chain).cloned().collect()), None)).collect();
    let total = each.len() as u64;
    let mut landed = 0u64;
    let got = zikaron_anchor::endpoints::each_chain(each, |_, (w, mine): (Ground, Vec<Endpoint>)| scan_agreed(&mine, &w), |_, _| {
        landed += 1;
        crate::task::count(crate::task::Kind::Audit, landed, total);
    });
    let (mut read, mut chains, mut unanswered, mut unproven) = (Vec::new(), Vec::new(), Vec::new(), Vec::<zikaron_send::Why>::new());
    let (mut asked, mut single_source, mut first) = (0usize, false, None);
    for (chain, got) in got {
        match got {
            zikaron_anchor::endpoints::Got::Read(Scan::Basis(a)) => {
                read.push(a.fragment.clone());
                if let Some(Value::Arr(xs)) = member(&a.fragment, "basis").and_then(|b| member(b, "chains")) {
                    chains.extend(xs.iter().cloned());
                }
                asked += a.asked;
                single_source |= a.single_source;
                unanswered.extend(a.unanswered);
                for u in a.unproven {
                    if !unproven.contains(&u) {
                        unproven.push(u);
                    }
                }
            }
            zikaron_anchor::endpoints::Got::Read(nolabel @ Scan::NoLabel { .. }) => return Ok(nolabel),
            zikaron_anchor::endpoints::Got::Failed(f) => {
                unanswered.push(format!("chainId={chain} {}", f.evidence()));
                first.get_or_insert(f);
            }
            zikaron_anchor::endpoints::Got::Late | zikaron_anchor::endpoints::Got::Lost => {
                let f = crate::chainx::late(chain);
                unanswered.push(f.evidence());
                first.get_or_insert(f);
            }
        }
    }
    if chains.is_empty() {
        return Err(first.unwrap_or_else(|| Fault::known(Known::NoEndpoint, String::new())));
    }
    let fragment = zikaron_anchor::scan::joined(&read, zikaron_anchor::scan::basis_of_chains(chains));
    Ok(Scan::Basis(Agreed { fragment, unanswered, unproven, asked, single_source }))
}

pub fn online(home: &Home, eps: &[Endpoint], g: &Ground) -> Result<Verdict, Fault> {
    crate::trace::mark(crate::feature::Feature::W2);
    if eps.is_empty() {
        return Err(Fault::known(Known::NoEndpoint, crate::lang::both_of(|| crate::lang::t(crate::lang::Key::Tail021).to_string())));
    }
    let ledger = home.ledger()?;
    let pile = ledger
        .pile()?;
    match scan_basis(eps, g)? {
        Scan::NoLabel { report, unanswered, asked } => Ok(Verdict {
            label: String::new(),
            complete: false,
            report,
            entries: pile.items.len(),
            unanswered,
            unproven: Vec::new(),
            asked,
            single_source: true,
            fragment: empty_fragment(),
            root: root_of(&pile.items).unwrap_or_default(),
            book: None,
        }),
        Scan::Basis(a) => {
            let mut v = ask_from(&pile.items, &a.fragment, a.unanswered, a.asked, a.single_source)?;
            v.unproven = a.unproven;
            Ok(v)
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pen {
    Granted,
    Held,
}

impl Pen {
    pub fn as_str(self) -> &'static str {
        match self {
            Pen::Granted => "granted",
            Pen::Held => "held",
        }
    }

    pub fn writable(self) -> bool {
        matches!(self, Pen::Granted)
    }
}

#[cfg(test)]
mod contract_name_tests {
    #[test]
    fn a_first_anchors_contract_is_named_by_what_it_is() {
        let sepolia = zikaron::hexfmt::encode(&zikaron_anchor::revoke::at(11_155_111).expect("a row"));
        let t = |c: u64| zikaron_anchor::revoke::Sites::table(c);
        assert!(super::revocation_contract(&t(11_155_111), &sepolia));
        assert!(super::revocation_contract(&t(11_155_111), &sepolia.to_ascii_uppercase().replacen("0X", "0x", 1)));
        assert!(!super::revocation_contract(&t(11_155_111), &format!("0x{}", "11".repeat(20))), "a registry");
        assert!(!super::revocation_contract(&t(31_337), &sepolia), "a chain with no revocation contract");
        assert!(!super::revocation_contract(&t(11_155_111), "0x12"), "out of form");
        let own = zikaron_anchor::revoke::Sites { revocations: Some([0x44; 20]), ..Default::default() };
        assert!(super::revocation_contract(&own, &format!("0x{}", "44".repeat(20))), "the contract a home's record names");
    }
}

#[cfg(test)]
mod held_on_tests {
    #[test]
    fn a_retired_keys_own_record_is_on_chain() {
        let report = zikaron::json::parse(br#"{"anchored":[{"anchors":[{"chainId":7}],"entry_id":"0xab"}],"discarded":[{"chainId":9,"hash":"0xab","sender":"0x01"},{"chainId":8,"hash":"0xab","sender":"0x02"}]}"#).ok().expect("json");
        assert!(super::held_on(&report, 7, "0xAB", "0x01"), "in the report");
        assert!(super::held_on(&report, 9, "0xab", "0x01"), "set aside, its signer's");
        assert!(!super::held_on(&report, 8, "0xab", "0x01"), "set aside, another sender's");
        assert!(!super::held_on(&report, 10, "0xab", "0x01"), "not on that chain");
        assert!(!super::held_on(&report, 9, "0xcd", "0x01"), "another entry");
    }
}

#[cfg(test)]
mod first_anchor_by_tests {
    #[test]
    fn a_hop_with_no_ledger_takes_its_first_anchor_from_the_reading_its_checks_read() {
        let frag = zikaron::json::parse(br#"{"anchors":[{"blockTimestamp":300,"hash":"0xAB","sender":"0x01"},{"blockTimestamp":200,"hash":"0xab","sender":"0x01"},{"blockTimestamp":100,"hash":"0xab","sender":"0x02"},{"blockTimestamp":50,"hash":"0xcd","sender":"0x01"}],"basis":{"chains":[]}}"#).ok().expect("json");
        assert_eq!(super::first_anchor_by(&frag, "0xab", "0x01"), Some(200), "its author's earliest anchor of it");
        assert_eq!(super::first_anchor_by(&frag, "0xef", "0x01"), None, "not anchored");
    }
}

#[cfg(test)]
mod no_root_words {
    #[test]
    fn a_ledger_with_no_creation_entry_is_said_in_both_languages_by_the_one_table() {
        let f = super::root_of(&[]).expect_err("no root");
        let (zh, en) = crate::fault::translate(crate::fault::Known::NoGenesis);
        assert_eq!((f.tail_in(crate::lang::Lang::Zh), f.tail_in(crate::lang::Lang::En)), (zh, en), "the words of the one table, in each language");
        assert!(!f.tail_in(crate::lang::Lang::Zh).contains("创世"), "the word the first page never shows is not said");
    }
}
