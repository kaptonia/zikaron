use crate::chain::{address_of, bare, Look, Missed, Read};
use crate::records::{record_name, too_long, Taking};
use crate::say::{int, list, maybe, obj, text, Fault};
use crate::web::{read_value, Go, Picked, Web};
use std::collections::BTreeSet;
use zikaron::hexfmt;
use zikaron::json::Value;
use zikaron_kit::tokens::{BadgeDecodeToken, Check, CheckVerdict, Key as K, State};
use zikaron_kit::v2::dispatch::{read_kit, KitReading, Law};
use zikaron_kit::v2::doc::{badge_decode, DecodeReject};
use zikaron_kit::v2::kit::{Enumeration, KitVerdict};
use zikaron_kit::v2::tokens::KitToken;
use zikaron_ledger::anchoredon::{self, AnchoredOn};
use zikaron_ledger::book::{self, Kind};
use zikaron_ledger::grantfile::{self, Opened, Refused};
use zikaron_ledger::onefile::{self, Caps};
use zikaron_ledger::recordcheck::{self, OnChain, Original};
use zikaron_ledger::{basis, container, kitnames, names, notices, recording};
use zikaron_webread::wire::W;

const ADDRESSED: &[u8] = b"zikaron-kit-addressed\n";
const ENTRY_HEAD: &[u8] = b"{\"author\"";
const SIX: [Check; 6] = [Check::BadSig, Check::NotInLedger, Check::BrokenLedger, Check::Unanchored, Check::Expired, Check::Revoked];

#[derive(Default)]
pub(crate) struct Verify {
    pub comparing: Option<Taking>,
    kit: Option<(String, Vec<u8>)>,
    compare: Option<(String, Option<[u8; 32]>)>,
    works: Option<Vec<String>>,
    grant: Option<Given>,
    asked: Option<Given>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wrong {
    pub what: &'static str,
    pub name: Option<String>,
    pub detail: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub name: String,
    pub record: String,
    pub original: bool,
    pub chain: OnChain,
    pub withdrawn: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Package {
    pub entries: Vec<Vec<u8>>,
    pub held: BTreeSet<String>,
    pub wrong: Vec<Wrong>,
    pub on: Option<AnchoredOn>,
}

pub fn is_record(bytes: &[u8]) -> bool {
    let white = |b: &u8| matches!(b, b' ' | b'\t' | b'\n' | b'\r');
    let mut rest = bytes.iter().copied().skip_while(white);
    let brace = rest.next();
    container::is_container(bytes) || bytes.starts_with(ADDRESSED) || zikaron_ledger::sealed::is_sealed(bytes) || brace.into_iter().chain(rest.skip_while(white)).take(ENTRY_HEAD.len()).eq(ENTRY_HEAD.iter().copied())
}

fn held_in(files: &Enumeration, manifest: &[u8]) -> BTreeSet<String> {
    let contents = recordcheck::contents_of(manifest);
    let mut held: BTreeSet<String> = contents.iter().map(|(c, _)| c.clone()).collect();
    if zikaron_kit::v2::dispatch::manifest_law(Some(manifest)) == Law::Kit2 {
        return held;
    }
    let table = files.get(&format!("{}/{}", names::FILES_DIR, kitnames::NAMES_FILE)).map(|b| kitnames::names_read(b)).unwrap_or_default();
    let mut folders: std::collections::BTreeMap<String, Vec<recording::DirRow>> = Default::default();
    for (content, path) in &contents {
        let had = table.iter().find(|(_, to)| to == path).map_or(path, |(from, _)| from);
        if let Some((top, rel)) = had.split_once('/').filter(|_| path.contains('/')) {
            folders.entry(top.to_string()).or_default().push((rel.to_string(), content.clone()));
        }
    }
    held.extend(folders.values().flat_map(|rows| recording::dir_contents(rows)).map(|(d, _)| hexfmt::encode(&d)));
    held
}

fn other(name: Option<&str>, detail: String) -> Wrong {
    Wrong { what: "other", name: name.map(str::to_string), detail: Some(detail) }
}

pub fn opened(bytes: &[u8]) -> Package {
    match files_of(bytes) {
        Ok(files) => read_files(&files),
        Err(p) => p,
    }
}

fn files_of(bytes: &[u8]) -> Result<Enumeration, Package> {
    let alone = |r: Result<(), String>| match r {
        Ok(()) => Package { entries: vec![bytes.to_vec()], ..Package::default() },
        Err(why) => Package { wrong: vec![other(None, why)], ..Package::default() },
    };
    if !container::is_container(bytes) {
        return Err(alone(book::check(bytes).map(|_| ()).map_err(|t| t.as_str().to_string())));
    }
    let read = onefile::decode_from(&mut &bytes[..], container::SHAPE, Caps::default());
    read.map(|p| p.into_iter().collect()).map_err(|b| alone(Err(format!("{} {}", b.code(), b.subject()))))
}

fn read_files(files: &Enumeration) -> Package {
    let mut out = Package::default();
    let failed = match read_kit(files) {
        KitReading::Kit2(KitVerdict::Fail { token, subject }) => Some((token.as_str(), subject, matches!(token, KitToken::File | KitToken::Content))),
        KitReading::Kit1(zikaron_kit::kitdir::KitVerdict::Fail { verdict, subject }) => Some((verdict.as_str(), subject, false)),
        KitReading::Kit2(_) | KitReading::Kit1(_) => None,
    };
    if let Some((token, subject, original)) = failed {
        out.wrong.push(Wrong { what: if original { "original" } else { "other" }, name: subject, detail: Some(token.to_string()) });
    }
    let room = format!("{}/", names::ENTRIES_DIR);
    for (p, b) in files.iter().filter(|(p, _)| p.starts_with(&room)) {
        match book::check(b) {
            Ok(_) => out.entries.push(b.clone()),
            Err(t) => out.wrong.push(other(Some(p), t.as_str().to_string())),
        }
    }
    let manifest = files.get(names::MANIFEST).map(Vec::as_slice).unwrap_or_default();
    if out.wrong.is_empty() {
        out.held = held_in(files, manifest);
    }
    out.on = anchoredon::of_manifest(manifest).1;
    out
}

pub fn rows(o: &Package, fragment: Option<&Value>) -> Vec<Row> {
    let judged = recordcheck::judged(&o.entries, fragment);
    let given: Vec<(String, Option<Vec<u8>>)> = Vec::new();
    let named = |id: &str| o.entries.iter().filter_map(|b| book::check(b).ok()).find(|e| e.id_hex() == id);
    let records = recordcheck::records(&o.entries, &given, judged.first());
    if records.is_empty() {
        let row = |(id, chain): (String, OnChain)| Row { name: named(&id).map(|e| e.entry_type).unwrap_or_default(), record: id, original: false, chain: judged.mark(chain), withdrawn: false };
        return recordcheck::on_chain(&o.entries, judged.first()).into_iter().map(row).collect();
    }
    let row = |r: recordcheck::RecordRow| Row { name: named(&r.id).map(|e| record_name(&e)).unwrap_or_default(), original: r.original == Original::Match || o.held.contains(&r.content), record: r.id, chain: judged.mark(r.chain), withdrawn: r.deleted.is_some() };
    records.into_iter().map(row).collect()
}

async fn key_of(look: &Look, root: &str) -> Result<Option<String>, Missed> {
    let Some(at) = address_of(root) else { return Ok(None) };
    if !look.is_the_book().await? {
        return Ok(None);
    }
    look.in_office(&at).await.map(|(_, now)| Some(hexfmt::encode(&now)))
}

fn window(look: &Look, to: u64, senders: &[String], elsewhere: Option<&AnchoredOn>) -> Value {
    let row = look.row();
    let registries: Vec<String> = row.registries().iter().map(|r| hexfmt::encode(r)).collect();
    let mut windows = vec![basis::Window { chain: row.chain, registries: &registries, from_block: row.from_block, to_block: to, senders }];
    if let Some(o) = elsewhere {
        windows.push(basis::Window { chain: o.chain_id, registries: &[], from_block: o.from_block, to_block: o.from_block, senders });
    }
    basis::basis_of_all(&windows)
}

fn sorted(mut senders: Vec<String>) -> Vec<String> {
    senders.iter_mut().for_each(|s| *s = format!("0x{}", bare(s)));
    senders.sort();
    senders.dedup();
    senders
}

async fn read_anchors(look: &Look, senders: Vec<String>, only: Option<Vec<[u8; 32]>>, elsewhere: Option<&AnchoredOn>) -> Result<Value, Missed> {
    let senders = sorted(senders);
    let to = look.head().await?.max(look.row().from_block);
    let at: Vec<[u8; 20]> = senders.iter().filter_map(|s| address_of(s)).collect();
    let read = look.anchors_of(&at, only, look.row().from_block, to).await?;
    Ok(Value::Obj(vec![("anchors".into(), Value::Arr(read.into_iter().map(|a| a.value).collect())), ("basis".into(), window(look, to, &senders, elsewhere))]))
}

pub async fn read_records(look: &Look, o: &Package) -> Result<Value, Missed> {
    let Ok(root) = book::root_of(&o.entries) else { return Ok(book::empty_fragment()) };
    let key = key_of(look, &root).await?;
    let senders = book::senders_of(&o.entries).into_iter().chain(key).collect();
    let only = o.entries.iter().map(|b| book::entry_id(b)).collect();
    let elsewhere = o.on.as_ref().filter(|a| a.chain_id != look.row().chain);
    read_anchors(look, senders, Some(only), elsewhere).await
}

#[derive(Clone, Debug)]
pub struct Given {
    pub hops: Vec<Vec<u8>>,
    pub file: Option<(String, Opened)>,
    pub on: Option<AnchoredOn>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotAGrant {
    Signature(String),
    Other(String),
}

fn refused(r: DecodeReject) -> NotAGrant {
    use zikaron::tokens::Token as T;
    let said = format!("{}{}", r.token.as_str(), r.inner.map(|t| format!(" {}", t.as_str())).unwrap_or_default());
    match (r.token, r.inner) {
        (BadgeDecodeToken::Entry, Some(T::SigForm | T::SigV | T::SigRange | T::SigHighS | T::SigRecover | T::SigSigner)) => NotAGrant::Signature(said),
        _ => NotAGrant::Other(said),
    }
}

fn unseen(c: char) -> bool {
    matches!(c, '\u{200B}'..='\u{200D}' | '\u{2060}' | '\u{00AD}' | '\u{FEFF}')
}

impl Given {
    pub fn of_code(typed: &str) -> Result<Given, NotAGrant> {
        let code: String = typed.chars().filter(|c| !c.is_whitespace() && !unseen(*c)).collect();
        let hops = badge_decode(code.as_bytes()).map_err(refused)?.iter().map(|e| e.bytes().to_vec()).collect();
        Ok(Given { hops, file: None, on: None })
    }

    pub fn of_file(name: &str, bytes: &[u8]) -> Result<Given, NotAGrant> {
        if !container::is_container(bytes) {
            return match book::check(bytes) {
                Ok(e) if e.kind == Kind::Grant => Ok(Given { hops: vec![bytes.to_vec()], file: None, on: None }),
                _ => std::str::from_utf8(bytes).map_err(|_| NotAGrant::Other("UTF-8".into())).and_then(Given::of_code),
            };
        }
        let pairs = container::decode(bytes).map_err(|b| NotAGrant::Other(format!("{} {}", b.code(), b.subject())))?;
        Given::of_pairs(name, &pairs)
    }

    fn of_pairs(name: &str, pairs: &[(String, Vec<u8>)]) -> Result<Given, NotAGrant> {
        let o = grantfile::open_pairs(pairs).map_err(|r| match r {
            Refused::Code(d) => refused(d),
            Refused::Kit(t, s) | Refused::Package(t, s) => NotAGrant::Other(format!("{t} {}", s.unwrap_or_default())),
            Refused::NoCode(at) | Refused::Uncarried(at) => NotAGrant::Other(at),
            Refused::Shape(b) => NotAGrant::Other(b.code().to_string()),
        })?;
        let on = pairs.iter().find(|(p, _)| p == names::MANIFEST).and_then(|(_, b)| anchoredon::of_manifest(b).1);
        Ok(Given { hops: o.hops.clone(), file: Some((name.to_string(), o)), on })
    }

    fn pile(&self, i: usize) -> Option<Vec<Vec<u8>>> {
        let (_, o) = self.file.as_ref().filter(|(_, o)| !o.ledger.is_empty())?;
        let e = book::check(&self.hops[i]).ok()?;
        book::ledger_of(&o.ledger, &e.id_hex(), &e.author)
    }

    fn stated(&self, i: usize) -> Option<String> {
        self.file.as_ref().and_then(|(_, o)| grantfile::hop_root(&o.hops, &o.ledger, o.root.as_deref(), i))
    }

    pub fn elsewhere(&self, chain: u64) -> Option<u64> {
        let named = self.hops.iter().filter_map(|h| notices::chain_of(h)).chain(self.on.as_ref().map(|a| a.chain_id));
        named.into_iter().find(|c| *c != chain)
    }
}

#[derive(Clone, Debug)]
pub struct GrantRead {
    pub fragment: Value,
    pub now: u64,
    pub notices: Vec<Option<Value>>,
    pub late: Vec<bool>,
}

pub async fn read_grant(look: &Look, g: &Given) -> Result<GrantRead, Missed> {
    let (now, _) = look.head_time().await?;
    let chain = look.row().chain;
    let mine: Vec<&[u8]> = g.hops.iter().filter(|h| notices::chain_of(h) == Some(chain)).map(Vec::as_slice).collect();
    let read = if mine.is_empty() { None } else { Some(look.notices(&mine).await?) };
    let mut out = GrantRead { fragment: Value::Null, now, notices: Vec::new(), late: Vec::new() };
    let mut senders: Vec<String> = Vec::new();
    for (i, h) in g.hops.iter().enumerate() {
        let Ok(e) = book::check(h) else { continue };
        let pile = g.pile(i);
        let named = || e.body.member("ledger").and_then(Value::as_str).map_or(e.author.clone(), str::to_string);
        let root = pile.as_ref().and_then(|p| book::root_of(p).ok()).unwrap_or_else(named);
        let key = key_of(look, &root).await?;
        out.late.push(pile.as_ref().is_some_and(|p| !notices::copy_stands(h, p, key.as_deref())));
        senders.extend(pile.iter().flat_map(|p| book::senders_of(p)).chain([e.author.clone()]).chain(key));
        let note = read.as_ref().filter(|_| notices::chain_of(h) == Some(chain)).cloned();
        if notices::carries(h) {
            senders.extend(notices::root_for(h, note.as_ref()).iter().flat_map(|r| notices::lineage(h, r, note.as_ref())));
        }
        out.notices.push(note);
    }
    out.fragment = read_anchors(look, senders, None, g.on.as_ref().filter(|a| a.chain_id != chain)).await?;
    Ok(out)
}

pub fn judge(g: &Given, r: Option<&GrantRead>) -> Value {
    let empty = book::empty_fragment();
    let fragment = r.map_or(&empty, |r| &r.fragment);
    let input = |i: usize| -> Option<Value> {
        let (h, pile) = (&g.hops[i], g.pile(i));
        if notices::carries(h) {
            pile.as_ref().or(r.map(|_| &EMPTY))?;
            let note = r.and_then(|r| r.notices[i].as_ref());
            let root = g.stated(i).map(|s| s.to_ascii_lowercase()).or_else(|| notices::root_for(h, note))?;
            return book::input_of(&root, pile.as_deref().unwrap_or_default(), fragment).ok();
        }
        let pile = pile.filter(|_| !r.is_some_and(|r| r.late[i]))?;
        book::input_of(&book::root_of(&pile).ok()?, &pile, fragment).ok()
    };
    let note = |i: usize| r.and_then(|r| r.notices[i].clone());
    let now = r.map(|r| r.now);
    match g.hops.as_slice() {
        [one] => book::grant_check(one, input(0).as_ref(), note(0).as_ref(), now),
        all => book::chain_check(&all.iter().enumerate().map(|(i, h)| (h.clone(), input(i), note(i))).collect::<Vec<_>>(), now),
    }
}

static EMPTY: Vec<Vec<u8>> = Vec::new();

pub fn lights(v: &Value) -> [State; 6] {
    let t = |x: &Value, k: K| x.member(k.as_str()).and_then(Value::as_str).unwrap_or_default().to_string();
    let hops: Vec<&Value> = match v.member(K::Hops.as_str()) {
        Some(Value::Arr(a)) => a.iter().collect(),
        _ => vec![v],
    };
    SIX.map(|c| {
        let said: Vec<String> = hops.iter().map(|h| h.member(K::Checks.as_str()).and_then(Value::as_arr).into_iter().flatten().find(|r| t(r, K::Token) == c.as_str()).map(|r| t(r, K::State)).unwrap_or_default()).collect();
        if said.iter().any(|s| s == State::Fail.as_str()) {
            State::Fail
        } else if said.iter().all(|s| s == State::Pass.as_str()) {
            State::Pass
        } else {
            State::Unknown
        }
    })
}

fn begins_later(g: &Given, now: u64) -> bool {
    g.hops.iter().filter_map(|h| book::check(h).ok()).filter_map(|e| e.body.member("window")?.member("from")?.as_int()).any(|from| now < from)
}

pub fn said_of(g: &Given, now: u64, v: &Value) -> &'static str {
    let [_, _, _, _, window, revoked] = lights(v);
    let verdict = v.member(K::Verdict.as_str()).and_then(Value::as_str).unwrap_or_default();
    if verdict == CheckVerdict::Green.as_str() {
        "live"
    } else if revoked == State::Fail {
        "revoked"
    } else if window == State::Fail && !begins_later(g, now) && lights(v).iter().filter(|s| **s == State::Fail).count() == 1 {
        "expired"
    } else {
        "undecided"
    }
}

fn why_not(g: &Given, r: &GrantRead, v: &Value, chain: u64) -> Option<Fault> {
    let [_, in_ledger, ledger, anchored, window, _] = lights(v);
    if ledger == State::Fail {
        return Some(Fault::new("IssuerLedgerBroken").next("IssuerLedgerBrokenNext"));
    }
    if window == State::Fail {
        return Some(Fault::new("OutsideWindow"));
    }
    if v.member(K::Verdict.as_str()).and_then(Value::as_str) == Some(CheckVerdict::Fail.as_str()) {
        let failed = [(in_ledger, Check::NotInLedger), (anchored, Check::Unanchored)].into_iter().find(|(s, _)| *s == State::Fail).map(|(_, c)| c.as_str());
        return Some(Fault::new("OsInvalid").detail(failed.unwrap_or_else(|| Check::NotInLedger.as_str())));
    }
    if r.late.iter().any(|l| *l) {
        return Some(Fault::new("LedgerBehindBook"));
    }
    let elsewhere = g.elsewhere(chain).map(|c| Fault::new("WChainNotServed").args(vec![c.to_string()]));
    elsewhere.or_else(|| (g.file.is_some() && anchored == State::Unknown).then(|| Fault::new("CodeNotYet")))
}

impl Web {
    pub(crate) fn open_verify(&mut self) {
        if self.looking("verify") || self.at("verify") == "checking" {
            return;
        }
        self.verify = Verify::default();
        self.show_verify("", None);
    }

    fn show_verify(&mut self, sub: &str, read: Option<&Read>) {
        let fields = vec![
            ("kit", maybe(self.verify.kit.as_ref().map(|(n, _)| n.clone()), text)),
            ("file", maybe(self.verify.compare.as_ref().map(|(n, _)| n.clone()), text)),
            ("compare", self.compared()),
            ("records", Value::Arr(Vec::new())),
            ("wrong", Value::Arr(Vec::new())),
            ("read", maybe(read, read_value)),
        ];
        self.set("verify", sub, fields);
    }

    fn compared(&self) -> Value {
        let digest = self.verify.compare.as_ref().and_then(|(_, d)| *d).map(|d| hexfmt::encode(&d));
        maybe(self.verify.works.as_ref().zip(digest), |(w, d)| text(if w.iter().any(|x| x.eq_ignore_ascii_case(&d)) { "hit" } else { "miss" }))
    }

    pub(crate) fn act_verify(&mut self, name: &str, args: &W) -> bool {
        match (name, self.at("verify")) {
            ("pick-kit", "" | "picked" | "good" | "bad" | "not-record") => {
                let Some(p) = self.picked_in(args) else { return false };
                (self.verify.kit, self.verify.works) = (None, None);
                match p {
                    Picked::TooLong { .. } => {
                        self.show_verify("", None);
                        self.refuse(too_long());
                    }
                    Picked::File(name, bytes) => {
                        let ours = is_record(&bytes);
                        let shut = bytes.starts_with(ADDRESSED);
                        self.verify.kit = Some((name, bytes));
                        self.show_verify(if ours && !shut { "picked" } else { "not-record" }, None);
                        if shut {
                            self.refuse(Fault::new("WKitSealed"));
                        }
                    }
                }
            }
            ("pick-compare", at @ ("" | "picked" | "good" | "bad" | "not-record")) => {
                let at = at.to_string();
                let Some(p) = self.picked_in(args) else { return false };
                match p {
                    Picked::TooLong { .. } => self.refuse(too_long()),
                    Picked::File(name, bytes) => {
                        self.verify.compare = Some((name.clone(), None));
                        self.set("verify", &at, vec![("file", text(name.clone())), ("compare", Value::Null)]);
                        self.fingerprint(name.clone(), bytes, move |w, digest| {
                            if w.verify.compare.as_ref().is_some_and(|(n, d)| *n == name && d.is_none()) {
                                w.verify.compare = Some((name, Some(digest)));
                                let (at, said) = (w.at("verify").to_string(), w.compared());
                                w.set("verify", &at, vec![("compare", said)]);
                            }
                        });
                    }
                }
            }
            ("VerifyWork", "picked" | "good" | "bad") if self.verify.kit.is_some() => {
                self.verify.works = None;
                self.show_verify("checking", None);
                self.work(Web::verify_kit);
            }
            _ => return false,
        }
        true
    }

    fn verify_kit(&mut self) -> Go {
        let Some((name, bytes)) = self.verify.kit.as_ref() else { return Go::Done };
        let files = files_of(bytes);
        let grant = files.as_ref().is_ok_and(|f| f.contains_key(&format!("{}/{}", names::FILES_DIR, grantfile::CODE_FILE)));
        if let Some(g) = grant.then(|| Given::of_file(name, bytes).ok()).flatten() {
            self.verify.grant = Some(g);
            self.show_verify("picked", None);
            self.go("verify", "verify-grant");
            return Go::Done;
        }
        let o = files.map_or_else(|p| p, |f| read_files(&f));
        self.verify.works = Some(o.entries.iter().filter_map(|b| book::check(b).ok()).filter_map(|e| recordcheck::work_of(e.kind, &e.body)).collect());
        if o.entries.is_empty() {
            self.verified(&o, None, None);
            return Go::Done;
        }
        let given = o.clone();
        let started = self.look_out("verify", move |look| async move { read_records(&look, &given).await }, move |w, got, read| w.verified(&o, got.ok(), Some(read)));
        if !started {
            self.show_verify("picked", None);
        }
        Go::Done
    }

    fn verified(&mut self, o: &Package, fragment: Option<Value>, read: Option<Read>) {
        let row = self.site.as_ref().and_then(|s| s.row());
        let elsewhere = o.on.as_ref().filter(|a| row.is_none_or(|r| a.chain_id != r.chain || address_of(&a.registry) != Some(r.registry_at()))).map(|a| match a.chain_id == self.chain() {
            true => Fault::new("WOtherRegistry").args(vec![a.registry.clone()]),
            false => Fault::new("WChainNotServed").args(vec![a.chain_id.to_string()]),
        });
        let mut rows = rows(o, fragment.as_ref());
        if elsewhere.is_some() {
            rows.iter_mut().filter(|r| r.chain == OnChain::NotAnchored).for_each(|r| r.chain = OnChain::Unread);
        }
        let mut wrong = o.wrong.clone();
        if !wrong.is_empty() {
            wrong.extend(rows.iter().filter(|r| r.chain == OnChain::NotAnchored).map(|r| Wrong { what: "unanchored", name: Some(r.name.clone()), detail: None }));
        }
        let word = |c: OnChain| match c {
            OnChain::Anchored { .. } => "yes",
            OnChain::NotAnchored => "no",
            OnChain::Unread | OnChain::NeedsLedger => "unread",
        };
        let row = |r: &Row| obj(vec![("name", text(r.name.clone())), ("record", text(r.record.clone())), ("original", Value::Bool(r.original)), ("anchored", text(word(r.chain))), ("at", maybe(r.chain.first_at(), int)), ("withdrawn", Value::Bool(r.withdrawn))]);
        let not = |x: &Wrong| obj(vec![("what", text(x.what)), ("name", maybe(x.name.clone(), text)), ("detail", maybe(x.detail.clone(), text))]);
        self.show_verify(if wrong.is_empty() { "good" } else { "bad" }, read.as_ref());
        self.set("verify", if wrong.is_empty() { "good" } else { "bad" }, vec![("records", list(&rows, row)), ("wrong", list(&wrong, not))]);
        if let Some(f) = elsewhere {
            self.refuse_on("verify", f);
        } else if rows.iter().any(|r| r.chain == OnChain::NeedsLedger) {
            self.refuse_on("verify", Fault::new("NotAlone").next("GiveLedgerOrKit"));
        }
    }

    pub(crate) fn open_grant(&mut self) {
        if let Some(g) = self.verify.grant.take() {
            return self.check_grant(g);
        }
        if self.looking("grant") {
            return;
        }
        self.verify.asked = None;
        self.show_grant("", None, None);
    }

    fn show_grant(&mut self, sub: &str, said: Option<(&Given, &Value)>, read: Option<(&Read, Option<u64>)>) {
        let word = |s: State| match s {
            State::Pass => "pass",
            State::Fail => "fail",
            State::Unknown => "open",
        };
        let last = said.and_then(|(g, _)| g.hops.last()).and_then(|h| book::check(h).ok());
        let span = |k: &str| last.as_ref().and_then(|e| e.body.member("window")?.member(k)?.as_int());
        let fields = vec![
            ("file", maybe(self.verify.asked.as_ref().or(said.map(|(g, _)| g)).and_then(|g| g.file.as_ref()).map(|(n, _)| n.clone()), text)),
            ("checks", maybe(said, |(_, v)| list(lights(v), |s| text(word(s)))).or_empty()),
            ("grantor", maybe(last.as_ref().map(|e| e.author.clone()), text)),
            ("from", maybe(span("from"), int)),
            ("until", maybe(span("to"), int)),
            ("asOf", maybe(read.and_then(|(_, now)| now), int)),
            ("read", maybe(read.map(|(r, _)| r), read_value)),
        ];
        self.set("verify-grant", sub, fields);
    }

    pub(crate) fn act_grant(&mut self, name: &str, args: &W) -> bool {
        if self.at("verify-grant") == "checking" {
            return false;
        }
        let given = match name {
            "CheckPayload" => Given::of_code(args.member("code").and_then(W::as_str).unwrap_or_default()),
            "pick-grant" => match self.picked_in(args) {
                None => return false,
                Some(Picked::TooLong { .. }) => {
                    self.verify.asked = None;
                    self.show_grant("not-grant", None, None);
                    self.refuse(too_long());
                    return true;
                }
                Some(Picked::File(name, bytes)) => Given::of_file(&name, &bytes),
            },
            "refresh" if self.at("verify-grant") == "unread" => match self.verify.asked.clone() {
                Some(g) => Ok(g),
                None => return false,
            },
            _ => return false,
        };
        match given {
            Ok(g) => self.check_grant(g),
            Err(why) => {
                self.verify.asked = None;
                self.show_grant(if matches!(why, NotAGrant::Signature(_)) { "bad-sig" } else { "not-grant" }, None, None);
            }
        }
        true
    }

    fn check_grant(&mut self, g: Given) {
        self.verify.asked = Some(g.clone());
        self.show_grant("checking", None, None);
        let given = g.clone();
        let started = self.look_out(
            "grant",
            move |look| async move { read_grant(&look, &given).await },
            move |w, got, read| match got {
                Err(_) => {
                    let v = judge(&g, None);
                    w.show_grant("unread", Some((&g, &v)), Some((&read, None)));
                }
                Ok(r) => {
                    let v = judge(&g, Some(&r));
                    let sub = said_of(&g, r.now, &v);
                    w.show_grant(sub, Some((&g, &v)), Some((&read, Some(r.now))));
                    if let Some(f) = why_not(&g, &r, &v, w.chain()).filter(|_| sub == "undecided") {
                        w.refuse_on("verify-grant", f);
                    }
                }
            },
        );
        if !started {
            self.show_grant("", None, None);
        }
    }
}

trait OrEmpty {
    fn or_empty(self) -> Value;
}

impl OrEmpty for Value {
    fn or_empty(self) -> Value {
        if self == Value::Null { Value::Arr(Vec::new()) } else { self }
    }
}
