use std::collections::BTreeMap;
use std::path::Path;
use zikaron::audit::Outcome;
use zikaron::json::Value;

pub fn first_anchored(outcome: &Outcome) -> Vec<(String, u64)> {
    let lines = zikaron_kit::reading::Lines::of(&outcome.ledger);
    let bounds = zikaron_kit::reading::bounds(outcome, &lines);
    bounds.iter().enumerate().filter_map(|(i, t)| t.map(|t| (lines.id(i).to_string(), t))).collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FirstAnchor {
    pub chain_id: u64,
    pub block_number: u64,
    pub block_timestamp: u64,
    pub tx: String,
    pub hash: String,
    pub registry: Option<String>,
}

pub fn first_anchors(outcome: &Outcome, fragment: &Value) -> Vec<(String, FirstAnchor)> {
    let lines = zikaron_kit::reading::Lines::of(&outcome.ledger);
    let bounds = zikaron_kit::reading::bounds(outcome, &lines);
    let int = |v: &Value, k: &str| match v.member(k) {
        Some(Value::Int(n)) => Some(*n),
        _ => None,
    };
    let text = |v: &Value, k: &str| match v.member(k) {
        Some(Value::Str(s)) => Some(s.clone()),
        _ => None,
    };
    let rows: Vec<FirstAnchor> = match fragment.member("anchors") {
        Some(Value::Arr(a)) => a
            .iter()
            .filter(|r| text(r, "verdict").as_deref() == Some(zikaron::tokens::Verdict::Counted.as_str()))
            .filter(|r| text(r, "sender").map(|s| outcome.lineage.iter().any(|l| l.eq_ignore_ascii_case(&s))).unwrap_or(false))
            .filter_map(|r| {
                Some(FirstAnchor {
                    chain_id: int(r, "chainId")?,
                    block_number: int(r, "blockNumber")?,
                    block_timestamp: int(r, "blockTimestamp")?,
                    tx: text(r, "tx")?,
                    hash: text(r, "hash")?,
                    registry: None,
                })
            })
            .collect(),
        _ => Vec::new(),
    };
    let mut held: BTreeMap<(String, u64), Vec<&FirstAnchor>> = BTreeMap::new();
    for r in &rows {
        held.entry((r.hash.to_ascii_lowercase(), r.block_timestamp)).or_default().push(r);
    }
    let mut order: Vec<(usize, &FirstAnchor)> = Vec::new();
    for a in &outcome.counted {
        let Some(p) = lines.position(&a.hash) else { continue };
        order.extend(held.get(&(a.hash.to_ascii_lowercase(), a.block_timestamp)).into_iter().flatten().map(|r| (p, *r)));
    }
    let when = |r: &FirstAnchor| (r.block_timestamp, r.chain_id, r.block_number);
    order.sort_by(|(_, x), (_, y)| (when(x), &x.tx).cmp(&(when(y), &y.tx)));
    let mut firsts: Vec<Option<&FirstAnchor>> = vec![None; outcome.ledger.len()];
    for (from, r) in order {
        let mut cur = Some(from);
        while let Some(i) = cur.filter(|i| firsts[*i].is_none()) {
            firsts[i] = Some(r);
            cur = outcome.ledger[i].prev.as_deref().and_then(|p| lines.position(p));
        }
    }
    let mut out = Vec::new();
    for (i, (t, first)) in bounds.iter().zip(firsts).enumerate() {
        if let Some(f) = first.filter(|f| Some(f.block_timestamp) == *t) {
            out.push((lines.id(i).to_string(), f.clone()));
        }
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Original {
    Match,
    Mismatch,
    Missing,
}

impl Original {
    pub fn word(self) -> &'static str {
        match self {
            Original::Match => "match",
            Original::Mismatch => "mismatch",
            Original::Missing => "missing",
        }
    }

    pub fn of_word(w: &str) -> Option<Original> {
        [Original::Match, Original::Mismatch, Original::Missing].into_iter().find(|o| o.word() == w)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnChain {
    Anchored { first_at: u64 },
    NotAnchored,
    Unread,
    NeedsLedger,
}

impl OnChain {
    pub fn word(self) -> &'static str {
        match self {
            OnChain::Anchored { .. } => "anchored",
            OnChain::NotAnchored => "notAnchored",
            OnChain::Unread => "unread",
            OnChain::NeedsLedger => "needsLedger",
        }
    }

    pub fn of_word(w: &str, first_at: Option<u64>) -> Option<OnChain> {
        match (w, first_at) {
            ("anchored", Some(t)) => Some(OnChain::Anchored { first_at: t }),
            ("notAnchored", None) => Some(OnChain::NotAnchored),
            ("unread", None) => Some(OnChain::Unread),
            ("needsLedger", None) => Some(OnChain::NeedsLedger),
            _ => None,
        }
    }

    pub fn first_at(self) -> Option<u64> {
        match self {
            OnChain::Anchored { first_at } => Some(first_at),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordRow {
    pub id: String,
    pub content: String,
    pub original: Original,
    pub chain: OnChain,
    pub first: Option<FirstAnchor>,
    pub deleted: Option<Withdrawn>,
    pub notes: Vec<NoteOn>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Withdrawn {
    pub by: String,
    pub seq: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoteOn {
    pub id: String,
    pub seq: u64,
    pub note: String,
}

pub fn contents_of(manifest: &[u8]) -> Vec<(String, String)> {
    contents_named(manifest).into_iter().map(|(c, p, _)| (c, p)).collect()
}

pub fn contents_named(manifest: &[u8]) -> Vec<(String, String, Option<String>)> {
    use crate::names::Field;
    let Ok(v) = zikaron::json::parse(manifest) else { return Vec::new() };
    let Some(Value::Arr(rows)) = v.member(Field::Contents.as_str()) else { return Vec::new() };
    rows.iter()
        .filter_map(|r| {
            let content = match r.member(Field::Content.as_str()) {
                Some(Value::Str(s)) => s.to_ascii_lowercase(),
                _ => return None,
            };
            let path = match r.member(Field::Path.as_str()) {
                Some(Value::Str(s)) => s.clone(),
                _ => return None,
            };
            let name = match r.member(Field::NameMd.as_str()) {
                Some(Value::Str(s)) => Some(s.clone()),
                _ => None,
            };
            Some((content, path, name))
        })
        .collect()
}

pub fn originals_in_dir(dir: &Path) -> Vec<(String, Option<Vec<u8>>)> {
    crate::extract::originals_in_dir(dir).into_iter().map(|(o, b)| (o.content, b)).collect()
}

pub fn originals_in_pairs(pairs: &[(String, Vec<u8>)]) -> Vec<(String, Option<Vec<u8>>)> {
    crate::extract::originals_in_pairs(pairs).into_iter().map(|(o, b)| (o.content, b)).collect()
}

pub fn records(
    bytes: &[Vec<u8>],
    originals: &[(String, Option<Vec<u8>>)],
    read: Option<&std::collections::BTreeMap<String, FirstAnchor>>,
) -> Vec<RecordRow> {
    crate::seam_v2();
    let (entries, reading) = crate::retraction::read_items(bytes);
    let deleted = |id: &str| -> Option<Withdrawn> {
        let (_, (_, by)) = reading.deleted.iter().find(|(h, _)| h.eq_ignore_ascii_case(id))?;
        let seq = entries.iter().find(|e| e.id_hex().eq_ignore_ascii_case(by))?.seq;
        Some(Withdrawn { by: by.clone(), seq })
    };
    let text = |body: &Value, k: &str| match body {
        Value::Obj(m) => m.iter().find(|(x, _)| x == k).and_then(|(_, v)| v.as_str()).map(str::to_string),
        _ => None,
    };
    let notes = |id: &str| -> Vec<NoteOn> {
        entries
            .iter()
            .filter(|e| e.kind == crate::book::Kind::Annotation && text(&e.body, "subject").is_some_and(|s| s.eq_ignore_ascii_case(id)))
            .map(|e| NoteOn { id: e.id_hex(), seq: e.seq, note: text(&e.body, crate::retraction::NOTE_MD).unwrap_or_default() })
            .collect()
    };
    bytes
        .iter()
        .filter_map(|b| crate::book::check(b).ok())
        .filter_map(|e| work_of(e.kind, &e.body).map(|c| (e.id_hex(), c.to_ascii_lowercase())))
        .map(|(id, content)| {
            let original = original_of(&content, originals);
            let found = read.map(|m| m.iter().find(|(h, _)| h.eq_ignore_ascii_case(&id)).map(|(_, f)| f.clone()));
            let chain = match &found {
                None => OnChain::Unread,
                Some(Some(f)) => OnChain::Anchored { first_at: f.block_timestamp },
                Some(None) => OnChain::NotAnchored,
            };
            let first = found.flatten();
            let (deleted, notes) = (deleted(&id), notes(&id));
            RecordRow { id, content, original, chain, first, deleted, notes }
        })
        .collect()
}

pub fn original_of(content: &str, originals: &[(String, Option<Vec<u8>>)]) -> Original {
    let mine: Vec<&Option<Vec<u8>>> = originals.iter().filter(|(c, _)| *c == content).map(|(_, b)| b).collect();
    if mine.iter().any(|b| b.as_ref().map(|x| zikaron::hexfmt::encode(&crate::recording::content_of(x)).eq_ignore_ascii_case(content)).unwrap_or(false)) {
        Original::Match
    } else if mine.iter().any(|b| b.is_some()) {
        Original::Mismatch
    } else {
        Original::Missing
    }
}

pub fn work_of(kind: crate::book::Kind, body: &Value) -> Option<String> {
    if kind != crate::book::Kind::History {
        return None;
    }
    match body.member("content") {
        Some(Value::Str(s)) => Some(s.clone()),
        _ => None,
    }
}

pub fn loose_at(typed: &str) -> bool {
    let p = Path::new(typed);
    !crate::doorverbs::is_address(typed) && !crate::addressed::is_addressed_at(p) && !crate::container::is_container_at(p) && !p.join(crate::names::MANIFEST).is_file() && matches!(is_record_at(p), Ok(true))
}

pub fn is_record_at(p: &Path) -> std::io::Result<bool> {
    let md = std::fs::metadata(p)?;
    if md.is_dir() {
        return Ok(p.join(crate::names::MANIFEST).is_file() || holds_entry_file(p));
    }
    if !md.is_file() {
        return Ok(false);
    }
    use std::io::Read;
    let mut f = std::fs::File::open(p)?;
    let mut head = [0u8; 64];
    let mut got = 0;
    while got < head.len() {
        match f.read(&mut head[got..])? {
            0 => break,
            n => got += n,
        }
    }
    let head = &head[..got];
    if crate::container::is_container(head) || crate::addressed::is_addressed(head) || crate::sealed::is_sealed(head) {
        return Ok(true);
    }
    let mut bytes = head.iter().copied().chain(std::io::BufReader::new(f).bytes().map_while(Result::ok));
    let white = |b: &u8| matches!(b, b' ' | b'\t' | b'\n' | b'\r');
    if bytes.by_ref().find(|b| !white(b)) != Some(b'{') {
        return Ok(false);
    }
    let first = bytes.by_ref().find(|b| !white(b));
    Ok(first == Some(b'"') && bytes.take(ENTRY_HEAD.len() - 1).eq(ENTRY_HEAD[1..].iter().copied()))
}

const ENTRY_HEAD: &[u8] = b"\"author\"";

fn holds_entry_file(dir: &Path) -> bool {
    let mut stack = vec![dir.to_path_buf()];
    while let Some(at) = stack.pop() {
        let Ok(listing) = std::fs::read_dir(&at) else { return true };
        for e in listing {
            let Ok(e) = e else { return true };
            let q = e.path();
            let Ok(m) = std::fs::symlink_metadata(&q) else { return true };
            if m.is_dir() {
                stack.push(q);
            } else if m.is_file() && q.file_name().and_then(|n| n.to_str()).and_then(zikaron_store::layout::parse_entry_file).is_some() {
                return true;
            }
        }
    }
    false
}

pub enum Unread<E> {
    Token(zikaron::tokens::Token),
    Io(std::io::Error),
    Sealed(E),
}

pub type EntriesRead<E> = (Vec<Vec<u8>>, Vec<(std::path::PathBuf, Unread<E>)>);

pub fn entries_at<E>(p: &Path, open: &mut dyn FnMut(&Path, &[u8]) -> Result<Vec<u8>, E>) -> Result<EntriesRead<E>, (std::path::PathBuf, std::io::Error)> {
    let mut good: Vec<Vec<u8>> = Vec::new();
    let mut bad: Vec<(std::path::PathBuf, Unread<E>)> = Vec::new();
    let md = std::fs::metadata(p).map_err(|e| (p.to_path_buf(), e))?;
    let mut files: Vec<(std::path::PathBuf, std::path::PathBuf)> = Vec::new();
    if md.is_file() {
        let at = std::fs::canonicalize(p).map_err(|e| (p.to_path_buf(), e))?;
        files.push((p.to_path_buf(), at));
    } else {
        let mut stack = vec![p.to_path_buf()];
        while let Some(at) = stack.pop() {
            let listing = match std::fs::read_dir(&at) {
                Ok(l) => l,
                Err(e) => {
                    bad.push((at, Unread::Io(e)));
                    continue;
                }
            };
            let mut names: Vec<std::path::PathBuf> = listing.filter_map(|e| e.ok().map(|e| e.path())).collect();
            names.sort();
            for q in names {
                let m = match std::fs::symlink_metadata(&q) {
                    Ok(m) => m,
                    Err(e) => {
                        bad.push((q, Unread::Io(e)));
                        continue;
                    }
                };
                if m.is_dir() {
                    stack.push(q);
                    continue;
                }
                if !m.is_file() {
                    continue;
                }
                let name = q.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
                if zikaron_store::layout::parse_entry_file(&name).is_some() {
                    files.push((q.clone(), q));
                }
            }
        }
    }
    for (f, at) in files {
        let bytes = std::fs::read(&at).map_err(|e| (f.clone(), e))?;
        let bytes = if crate::sealed::is_sealed(&bytes) {
            match open(&at, &bytes) {
                Ok(plain) => plain,
                Err(e) => {
                    bad.push((f, Unread::Sealed(e)));
                    continue;
                }
            }
        } else {
            bytes
        };
        match crate::book::check(&bytes) {
            Ok(_) => good.push(bytes),
            Err(t) => bad.push((f, Unread::Token(t))),
        }
    }
    Ok((good, bad))
}

#[derive(Clone, Debug, PartialEq)]
pub enum Judged {
    NotRead,
    Read(std::collections::BTreeMap<String, FirstAnchor>),
    NeedsLedger,
    Unread(crate::book::Unread),
}

impl Judged {
    pub fn first(&self) -> Option<&std::collections::BTreeMap<String, FirstAnchor>> {
        match self {
            Judged::Read(m) => Some(m),
            _ => None,
        }
    }

    pub fn mark(&self, chain: OnChain) -> OnChain {
        match (self, chain) {
            (Judged::NeedsLedger, OnChain::Unread) => OnChain::NeedsLedger,
            (_, c) => c,
        }
    }
}

pub fn judged(bytes: &[Vec<u8>], fragment: Option<&Value>) -> Judged {
    let Some(f) = fragment else { return Judged::NotRead };
    match crate::book::read(bytes, f) {
        Ok(l) => Judged::Read(l.first),
        Err(crate::book::Unread::Root(crate::book::NoRoot::Empty)) => Judged::NeedsLedger,
        Err(u) => Judged::Unread(u),
    }
}

pub fn on_chain(bytes: &[Vec<u8>], read: Option<&std::collections::BTreeMap<String, FirstAnchor>>) -> Vec<(String, OnChain)> {
    bytes
        .iter()
        .filter_map(|b| crate::book::check(b).ok())
        .map(|e| {
            let id = e.id_hex();
            let found = read.map(|m| m.iter().find(|(h, _)| h.eq_ignore_ascii_case(&id)).map(|(_, f)| f.block_timestamp));
            let chain = match found {
                Some(Some(first_at)) => OnChain::Anchored { first_at },
                Some(None) => OnChain::NotAnchored,
                _ => OnChain::Unread,
            };
            (id, chain)
        })
        .collect()
}
