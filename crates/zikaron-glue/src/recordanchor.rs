use crate::book::{self, Entry, Kind};
use zikaron::json::Value;
use zikaron_kit::v2::dispatch::{read_kit_file, KitReading};

pub const NAME_CAP: usize = 48;

pub fn line_of(s: &str, cap: usize) -> String {
    let one: String = s.lines().next().unwrap_or("").trim().to_string();
    if one.chars().count() <= cap {
        return one;
    }
    let cut: String = one.chars().take(cap).collect();
    format!("{cut}…")
}

pub fn digest_short(digest: &str) -> Option<String> {
    let hex = digest.strip_prefix("0x")?;
    (hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit())).then(|| format!("0x{}", &hex[..8].to_ascii_lowercase()))
}

pub fn record_name(note: Option<&str>, file: Option<&str>, content: Option<&str>) -> Option<String> {
    let said = |x: Option<&str>| x.filter(|n| !n.trim().is_empty()).map(str::to_string);
    said(note).or_else(|| said(file)).or_else(|| content.and_then(digest_short))
}

pub fn name_of(e: &Entry) -> Option<String> {
    let work = crate::recordcheck::work_of(e.kind, &e.body)?;
    let note = e.body.member(crate::retraction::NOTE_MD).and_then(Value::as_str).map(|s| line_of(s, NAME_CAP)).filter(|s| !s.is_empty());
    record_name(note.as_deref(), None, Some(&work))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked<'a> {
    pub root: &'a str,
    pub chain: u64,
    pub registry: &'a str,
    pub name: &'a str,
    pub digest: &'a str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Miss {
    OtherLedger,
    NoSuchName,
    OtherDigest,
    NotAnchored,
    Elsewhere,
    SenderOutside,
}

impl Miss {
    pub const ALL: [Miss; 6] = [Miss::OtherLedger, Miss::NoSuchName, Miss::OtherDigest, Miss::NotAnchored, Miss::Elsewhere, Miss::SenderOutside];

    pub fn word(self) -> &'static str {
        match self {
            Miss::OtherLedger => "otherLedger",
            Miss::NoSuchName => "noSuchName",
            Miss::OtherDigest => "otherDigest",
            Miss::NotAnchored => "notAnchored",
            Miss::Elsewhere => "elsewhere",
            Miss::SenderOutside => "senderOutside",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Held {
    Yes { entry: String, block: u64, tx: String },
    No(Miss),
    Unread { token: String, subject: Option<String> },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clue {
    pub entry: String,
    pub chain: u64,
    pub tx: String,
}

#[derive(Clone, Debug)]
pub struct Kit {
    pub entries: Vec<Vec<u8>>,
    pub clues: Vec<Clue>,
}

pub fn read_kit(kit: &[u8]) -> Result<Kit, Held> {
    let unread = |token: &str, subject: Option<String>| Held::Unread { token: token.to_string(), subject };
    match read_kit_file(kit) {
        KitReading::Kit2(zikaron_kit::v2::kit::KitVerdict::Fail { token, subject }) => return Err(unread(token.as_str(), subject)),
        KitReading::Kit1(zikaron_kit::kitdir::KitVerdict::Fail { verdict, subject }) => return Err(unread(verdict.as_str(), subject)),
        KitReading::Kit2(_) | KitReading::Kit1(_) => {}
    }
    let items = zikaron_kit::v2::kit::parse_one_file(kit).map_err(|s| unread(zikaron_kit::v2::tokens::KitToken::Unreadable.as_str(), Some(s)))?;
    let prefix = format!("{}/", crate::names::ENTRIES_DIR);
    let entries: Vec<Vec<u8>> = items.iter().filter(|(p, _)| p.starts_with(&prefix) && p.ends_with(crate::names::ENTRY_SUFFIX)).map(|(_, b)| b.clone()).collect();
    let manifest = items.get(crate::names::MANIFEST).and_then(|b| zikaron::json::parse(b).ok());
    let clues = manifest
        .as_ref()
        .and_then(|m| m.member("anchors"))
        .and_then(Value::as_arr)
        .map(|rows| {
            rows.iter()
                .filter_map(|r| {
                    Some(Clue {
                        entry: r.member("entry_id")?.as_str()?.to_ascii_lowercase(),
                        chain: r.member("chainId")?.as_int()?,
                        tx: r.member("tx")?.as_str()?.to_ascii_lowercase(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(Kit { entries, clues })
}

fn bare(x: &str) -> String {
    x.trim().trim_start_matches("0x").trim_start_matches("0X").to_ascii_lowercase()
}

pub fn named(kit: &Kit, root: &str, name: &str, digest: &str) -> Result<Vec<Entry>, Miss> {
    match book::root_of(&kit.entries) {
        Ok(r) if r.eq_ignore_ascii_case(root) => {}
        _ => return Err(Miss::OtherLedger),
    }
    let by_name: Vec<Entry> = kit.entries.iter().filter_map(|b| book::check(b).ok()).filter(|e| e.kind == Kind::History && name_of(e).as_deref() == Some(name)).collect();
    if by_name.is_empty() {
        return Err(Miss::NoSuchName);
    }
    let want = bare(digest);
    let both: Vec<Entry> = by_name.into_iter().filter(|e| crate::recordcheck::work_of(e.kind, &e.body).is_some_and(|c| bare(&c) == want)).collect();
    if both.is_empty() {
        return Err(Miss::OtherDigest);
    }
    Ok(both)
}

fn int(v: &Value, k: &str) -> Option<u64> {
    v.member(k).and_then(Value::as_int)
}

fn text(v: &Value, k: &str) -> String {
    v.member(k).and_then(Value::as_str).unwrap_or_default().to_ascii_lowercase()
}

fn on_this_registry(fragment: &Value, chain: u64, registry: &str) -> bool {
    let windows: Vec<&Value> = fragment.member("basis").and_then(|b| b.member("chains")).and_then(Value::as_arr).map(|a| a.iter().filter(|w| int(w, "chainId") == Some(chain)).collect()).unwrap_or_default();
    let want = bare(registry);
    !windows.is_empty()
        && windows.iter().all(|w| match w.member("registries").and_then(Value::as_arr) {
            Some(rs) => !rs.is_empty() && rs.iter().all(|r| r.as_str().is_some_and(|r| bare(r) == want)),
            None => false,
        })
}

fn on_chain(fragment: &Value, chain: u64) -> Value {
    let keep = |k: &str, v: &Value| -> Value {
        match v.member(k).and_then(Value::as_arr) {
            Some(a) => Value::Arr(a.iter().filter(|x| int(x, "chainId") == Some(chain)).cloned().collect()),
            None => Value::Arr(Vec::new()),
        }
    };
    let basis = fragment.member("basis").cloned().unwrap_or(Value::Null);
    let chains = keep("chains", &basis);
    let basis = match basis {
        Value::Obj(ms) => Value::Obj(ms.into_iter().map(|(k, v)| if k == "chains" { (k, chains.clone()) } else { (k, v) }).collect()),
        _ => Value::Obj(vec![("chains".to_string(), chains)]),
    };
    Value::Obj(vec![("anchors".to_string(), keep("anchors", fragment)), ("basis".to_string(), basis)])
}

pub fn held_in(kit: &Kit, asked: &Asked, fragment: &Value) -> Held {
    let found = match named(kit, asked.root, asked.name, asked.digest) {
        Ok(f) => f,
        Err(m) => return Held::No(m),
    };
    let ids: Vec<String> = found.iter().map(|e| e.id_hex().to_ascii_lowercase()).collect();
    let rows: Vec<&Value> = fragment.member("anchors").and_then(Value::as_arr).map(|a| a.iter().filter(|r| ids.contains(&text(r, "hash"))).collect()).unwrap_or_default();
    if rows.is_empty() {
        return Held::No(Miss::NotAnchored);
    }
    let here: Vec<&Value> = rows.iter().copied().filter(|r| int(r, "chainId") == Some(asked.chain)).collect();
    if here.is_empty() || !on_this_registry(fragment, asked.chain, asked.registry) {
        return Held::No(Miss::Elsewhere);
    }
    let read = match book::read_under(&format!("0x{}", bare(asked.root)), &kit.entries, &on_chain(fragment, asked.chain)) {
        Ok(r) => r,
        Err(u) => return Held::Unread { token: "fragment".to_string(), subject: Some(format!("{u:?}")) },
    };
    let first = read
        .first
        .iter()
        .filter(|(id, f)| ids.contains(&id.to_ascii_lowercase()) && f.chain_id == asked.chain)
        .min_by(|a, b| (a.1.block_number, &a.1.tx).cmp(&(b.1.block_number, &b.1.tx)));
    if let Some((id, f)) = first {
        return Held::Yes { entry: id.to_ascii_lowercase(), block: f.block_number, tx: f.tx.to_ascii_lowercase() };
    }
    let outside = here.iter().all(|r| !read.lineage.iter().any(|l| l.eq_ignore_ascii_case(&text(r, "sender"))));
    Held::No(if outside { Miss::SenderOutside } else { Miss::NotAnchored })
}

pub fn held(kit: &[u8], asked: &Asked, fragment: &Value) -> Held {
    crate::seam_v2();
    match read_kit(kit) {
        Ok(k) => held_in(&k, asked, fragment),
        Err(h) => h,
    }
}

pub fn clues_for(kit: &Kit, entries: &[Entry], chain: u64) -> Vec<String> {
    let ids: Vec<String> = entries.iter().map(|e| e.id_hex().to_ascii_lowercase()).collect();
    let mut txs: Vec<String> = kit.clues.iter().filter(|c| c.chain == chain && ids.contains(&c.entry)).map(|c| c.tx.clone()).collect();
    txs.sort();
    txs.dedup();
    txs
}
