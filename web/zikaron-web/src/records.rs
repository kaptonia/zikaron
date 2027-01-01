use crate::chain::Checked;
use crate::say::{int, list, maybe, obj, text, Fault};
use crate::sends::{waiting, Road};
use crate::site::Do;
use crate::web::{read_value, Go, Picked, Web};
use crate::who::Who;
use std::collections::BTreeMap;
use zikaron::hexfmt;
use zikaron::json::Value;
use zikaron_ledger::anchoredon::AnchoredOn;
use zikaron_ledger::book::{self, Entry, Kind};
use zikaron_ledger::pack::{self, Anchor, Bundle};
use zikaron_ledger::{container, kitnames, recordcheck, recording, retraction, select};
use zikaron_vault::crypto::Digest;
use zikaron_vault::unfetched;
use zikaron_webread::wire::W;

pub const FILE_MOST: usize = 512 << 20;
pub const KIT_ORIGINAL_MOST: usize = 256 << 20;

const PART: usize = 8 << 20;
const NAME_CAP: usize = 48;
const RECENT: usize = 20;

pub(crate) struct Original {
    record: Option<String>,
    name: String,
    digest: [u8; 32],
    bytes: Vec<u8>,
}

pub(crate) struct Taking {
    pub id: u64,
    pub name: String,
    pub bytes: Vec<u8>,
    done: usize,
    digest: Digest,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Of {
    Record,
    Compare,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Stood {
    at: u64,
    tx: String,
}

#[derive(Clone, Debug)]
pub(crate) struct Kit {
    record: String,
    anchors: Vec<Anchor>,
    made: bool,
}

pub(crate) fn size_words(n: usize) -> String {
    format!("{} MB", n >> 20)
}

pub(crate) fn too_long() -> Fault {
    Fault::new("WFileTooLarge").args(vec![size_words(FILE_MOST)])
}

fn line_of(s: &str) -> Option<String> {
    let one = s.lines().next().unwrap_or_default().trim();
    let cut: String = one.chars().take(NAME_CAP).collect();
    (!one.is_empty()).then(|| if cut.len() < one.len() { format!("{cut}\u{2026}") } else { cut })
}

pub fn record_name(e: &Entry) -> String {
    let note = e.body.member(retraction::NOTE_MD).and_then(Value::as_str).and_then(line_of);
    note.unwrap_or_else(|| format!("0x{}", digest_of(e).chars().take(8).collect::<String>()))
}

pub(crate) fn digest_of(e: &Entry) -> String {
    recordcheck::work_of(e.kind, &e.body).unwrap_or_default().trim_start_matches("0x").to_ascii_lowercase()
}

pub fn work_body(content: &[u8; 32], label: &str, of: Option<(&str, &str, &str)>) -> Value {
    let s = |x: &str| Value::Str(x.to_string());
    let mode = Value::Obj(vec![("mark".into(), s(recording::FAMILY)), ("toolchain".into(), Value::Str(hexfmt::encode(&recording::toolchain())))]);
    let mut body = vec![("content".to_string(), Value::Str(hexfmt::encode(content))), ("mode".into(), mode)];
    if !label.trim().is_empty() {
        body.push((retraction::NOTE_MD.into(), s(label)));
    }
    if let Some((app, identity, reference)) = of {
        body.push(("for".into(), Value::Obj(vec![("app".into(), s(app)), ("identity".into(), s(identity)), ("ref".into(), s(reference))])));
    }
    Value::Obj(body)
}

pub fn kit_name(digest: &str, whole: bool) -> String {
    let stem: String = digest.trim_start_matches("0x").chars().take(8).collect();
    format!("kit-{stem}{}.{}", if whole { "-with-original" } else { "" }, container::EXT_KIT)
}

pub struct Pick<'a> {
    pub record: &'a str,
    pub anchored_on: AnchoredOn,
    pub anchors: Vec<Anchor>,
    pub original: Option<(&'a str, &'a [u8])>,
}

pub fn kit_of(pile: &[Vec<u8>], p: Pick) -> Result<(Vec<u8>, usize), pack::Trouble> {
    let chosen = select::choose(pile, &select::Selection { ids: vec![p.record.to_ascii_lowercase()], ..Default::default() });
    let mut b = Bundle { entries: chosen.items, root: book::root_of(pile).ok(), anchored_on: Some(p.anchored_on), anchors: p.anchors, ..Default::default() };
    if let Some((name, bytes)) = p.original {
        let (landed, _) = kitnames::landed(&[(name.to_string(), ())], false, &[]).remove(0);
        kitnames::put_original(&landed, bytes.to_vec(), &mut b).map_err(pack::Trouble::BadPath)?;
    }
    let (pairs, landed) = pack::enumerate(b)?;
    Ok((container::encode(&pairs), landed.entries))
}

fn anchors_in(pile: &[Vec<u8>], fragment: &Value) -> Vec<Anchor> {
    let read = book::read(pile, fragment).map(|l| book::earliest_anchors(&l.rows("anchored"))).unwrap_or_default();
    read.into_iter().map(|(entry_id, (chain_id, tx))| Anchor { entry_id, chain_id, tx }).collect()
}

fn records_of(who: &Who) -> Vec<Entry> {
    let gone = retraction::read_items(&who.items).1.deleted;
    let mut out: Vec<Entry> = who.items.iter().filter_map(|b| book::check(b).ok()).filter(|e| e.kind == Kind::History && !gone.keys().any(|g| g.eq_ignore_ascii_case(&e.id_hex()))).collect();
    out.sort_by_key(|e| (e.law, e.seq));
    out
}

fn waits(who: &Who, id: &str) -> bool {
    who.queue.items.iter().any(|q| q.id.eq_ignore_ascii_case(id))
}

impl Web {
    pub(crate) fn pending(&self) -> (Value, usize) {
        let Some(who) = self.who.as_ref() else { return (Value::Arr(Vec::new()), 0) };
        let w = waiting(who, self.chain());
        let row = |kind: &str, name: Option<String>, role: Option<String>, platform: Option<String>, handle: Option<String>, record: Option<String>| {
            obj(vec![("kind", text(kind)), ("name", maybe(name, text)), ("role", maybe(role, text)), ("platform", maybe(platform, text)), ("handle", maybe(handle, text)), ("record", maybe(record, text))])
        };
        let mut out: Vec<Value> = w.works().map(|e| row("work", Some(record_name(e)), None, None, None, Some(e.id_hex()))).collect();
        let named = w.links().filter_map(|e| crate::links::named_in(&e.body)).chain(who.plan.0.iter().filter_map(crate::links::named_by));
        out.extend(named.filter_map(|n| match n {
            zikaron_ledger::face::Named::Account { platform, handle } => Some(row("account", None, None, Some(platform), Some(handle), None)),
            zikaron_ledger::face::Named::Key { role, .. } => Some(row("bind", None, Some(role), None, None, None)),
            _ => None,
        }));
        (Value::Arr(out), w.elsewhere)
    }

    pub(crate) fn recent(&self) -> (Value, bool) {
        let Some(who) = self.who.as_ref().filter(|w| w.checked()) else { return (Value::Arr(Vec::new()), false) };
        let stood: Vec<Entry> = records_of(who).into_iter().rev().filter(|e| !waits(who, &e.id_hex())).take(RECENT).collect();
        let unread = stood.iter().any(|e| self.stood_at(&e.id_hex()).is_none());
        let row = |e: &Entry| obj(vec![("name", text(record_name(e))), ("record", text(e.id_hex())), ("at", maybe(self.stood_at(&e.id_hex()).map(|s| s.at), int))]);
        (list(&stood, row), unread)
    }

    fn stood_at(&self, id: &str) -> Option<&Stood> {
        self.stood.get(&id.to_ascii_lowercase())
    }

    pub(crate) fn note_stood(&mut self, c: &Checked) {
        let Some(who) = self.who.as_ref() else { return };
        let judged = recordcheck::judged(&who.items, Some(&c.fragment));
        let read: BTreeMap<String, Stood> = judged.first().into_iter().flatten().map(|(id, f)| (id.to_ascii_lowercase(), Stood { at: f.block_timestamp, tx: f.tx.clone() })).collect();
        self.stood.extend(read);
    }

    pub(crate) fn read_stood(&mut self) {
        if self.looking("stood") {
            return;
        }
        let Some((pile, own)) = self.who.as_ref().map(|w| (w.items.clone(), w.office.current)) else { return };
        self.look_for(
            "stood",
            move |look| async move { look.ledger(&pile, &own).await },
            |w, got, _| {
                if let Ok(c) = got {
                    w.note_stood(&c);
                    w.mark_home();
                    w.mark_kit();
                }
            },
        );
    }

    fn from_site(&self) -> bool {
        self.task.as_ref().is_some_and(|t| t.act == Do::Record)
    }

    fn slot(&mut self, of: Of) -> &mut Option<Taking> {
        match of {
            Of::Record => &mut self.taking,
            Of::Compare => &mut self.verify.comparing,
        }
    }

    pub(crate) fn open_record(&mut self) {
        self.taking = None;
        self.picked = None;
        self.set("record", "", vec![("name", Value::Null), ("size", Value::Null), ("percent", int(0u64)), ("digest", Value::Null), ("big", Value::Bool(false))]);
    }

    pub(crate) fn fingerprint(&mut self, name: String, bytes: Vec<u8>, then: impl FnOnce(&mut Web, [u8; 32]) + 'static) {
        self.take_in(Of::Compare, name, bytes, |w, o| then(w, o.digest));
    }

    fn take_in(&mut self, of: Of, name: String, bytes: Vec<u8>, then: impl FnOnce(&mut Web, Original) + 'static) {
        self.serial += 1;
        let id = self.serial;
        *self.slot(of) = Some(Taking { id, name, bytes, done: 0, digest: Digest::default() });
        self.aside(move |w| w.take_part(of, id, then));
    }

    fn take_part(&mut self, of: Of, id: u64, then: impl FnOnce(&mut Web, Original) + 'static) -> Go {
        let Some(t) = self.slot(of).as_mut().filter(|t| t.id == id) else { return Go::Done };
        let part = &t.bytes[t.done..t.bytes.len().min(t.done + PART)];
        t.digest.more(part);
        t.done += part.len();
        if t.done < t.bytes.len() {
            let percent = (t.done as u128 * 100 / t.bytes.len() as u128) as u64;
            if of == Of::Record && self.at("record") == "hashing" {
                self.set("record", "hashing", vec![("percent", int(percent))]);
            }
            return Go::Then(Box::new(move |w| w.take_part(of, id, then)));
        }
        if let Some(t) = self.slot(of).take() {
            then(self, Original { record: None, name: t.name, digest: t.digest.done(), bytes: t.bytes });
        }
        Go::Done
    }

    pub(crate) fn act_record(&mut self, name: &str, args: &W) -> bool {
        match (name, self.at("record")) {
            ("pick-file", "" | "hashing" | "ready" | "unreadable") => {
                let Some(p) = self.picked_in(args) else { return false };
                self.open_record();
                match p {
                    Picked::TooLong { name, size } => {
                        self.set("record", "unreadable", vec![("name", text(name)), ("size", int(size))]);
                        self.refuse(too_long());
                    }
                    Picked::File(name, bytes) => {
                        let big = bytes.len() > KIT_ORIGINAL_MOST;
                        self.set("record", "hashing", vec![("name", text(name.clone())), ("size", int(bytes.len())), ("big", Value::Bool(big))]);
                        self.take_in(Of::Record, name, bytes, |w, o| {
                            if w.at("record") == "hashing" {
                                w.set("record", "ready", vec![("percent", int(100u64)), ("digest", text(hexfmt::encode(&o.digest).trim_start_matches("0x")))]);
                                w.picked = Some(o);
                            }
                        });
                    }
                }
            }
            ("RecordWork", "ready") => {
                if let Err(f) = self.may_write() {
                    self.refuse(f);
                    return true;
                }
                let Some(o) = self.picked.as_ref() else { return false };
                let given = args.member("label").and_then(W::as_str).unwrap_or_default().trim().to_string();
                let label = if given.is_empty() { o.name.clone() } else { given };
                let of = self.task.as_ref().filter(|_| self.from_site()).and_then(|t| t.reference.clone());
                let app = self.site.as_ref().and_then(|s| s.app.clone()).unwrap_or_default();
                let id = self.who.as_ref().map(|w| w.id.clone()).unwrap_or_default();
                let body = work_body(&o.digest, &label, of.as_deref().map(|r| (app.as_str(), id.as_str(), r)));
                if zikaron::v2::entry::body_fault(zikaron::v2::tokens::EntryType::History, &body).is_some() {
                    self.refuse(Fault::new("FaultWhatForCell").args(vec![of.unwrap_or_default()]));
                    return true;
                }
                self.set("record", "busy", Vec::new());
                self.work(move |w| w.write_work(body));
            }
            _ => return false,
        }
        true
    }

    fn write_work(&mut self, body: Value) -> Go {
        let (shelf, now) = (self.shelf.clone(), self.secs());
        let Some(who) = self.who.as_mut() else { return Go::Done };
        let id = match who.write(&shelf, Kind::History.as_str(), body, now) {
            Ok(id) => id,
            Err(t) => {
                self.back();
                return self.failed("record", "ready", t);
            }
        };
        Web::save_then(
            move |w| {
                w.original = w.picked.take().filter(|o| o.bytes.len() <= KIT_ORIGINAL_MOST).map(|o| Original { record: Some(id.clone()), ..o });
                w.kit_of = Some(id);
                w.go("record", "record-send");
                Go::Done
            },
            |w| {
                w.back();
                w.set("record", "ready", Vec::new());
                w.refuse(Fault::new("WNotStored").next("WNotStoredNext"));
                Go::Done
            },
        )
    }

    fn held(&self, id: &str) -> Option<&Original> {
        self.original.as_ref().filter(|o| o.record.as_deref().is_some_and(|r| r.eq_ignore_ascii_case(id)))
    }

    pub(crate) fn open_kit(&mut self, asked: Option<&str>) {
        self.resume();
        let id = asked.map(str::to_string).or(self.kit_of.clone());
        let e = self.who.as_ref().zip(id).and_then(|(w, id)| records_of(w).into_iter().find(|e| e.id_hex().eq_ignore_ascii_case(&id)));
        let Some(e) = e else { return self.go("record-kit", "home") };
        let id = e.id_hex();
        if let Some(road) = self.sending(&id) {
            return self.go("record-kit", road.go());
        }
        if self.kit.as_ref().is_some_and(|k| k.record == id && (self.looking("kit") || self.busy())) {
            return;
        }
        self.look_no_more("kit");
        self.kit_of = Some(id.clone());
        self.kit = None;
        let not_sent = self.who.as_ref().is_some_and(|w| waits(w, &id));
        let original = self.held(&id).map(|o| o.name.clone());
        let sub = if not_sent { "not-anchored" } else if original.is_some() { "" } else { "pick-original" };
        let stood = self.stood_at(&id).cloned();
        let tx = stood.as_ref().map(|s| s.tx.clone()).or_else(|| self.who.as_ref().and_then(|w| w.queue.block_of(&id)).map(|b| b.tx.clone()));
        let fields = vec![
            ("record", text(id)),
            ("name", text(record_name(&e))),
            ("digest", text(digest_of(&e))),
            ("tx", maybe(tx, text)),
            ("at", maybe(stood.as_ref().map(|s| s.at), int)),
            ("original", maybe(original, text)),
            ("newer", int(0u64)),
            ("read", Value::Null),
            ("kit", Value::Null),
            ("entries", int(0u64)),
            ("files", int(0u64)),
        ];
        self.set("record-kit", sub, fields);
        if !not_sent && stood.is_none() {
            self.read_stood();
        }
    }

    fn mark_home(&mut self) {
        if self.at("home").is_empty() && self.page("home").is_some() {
            let (recent, _) = self.recent();
            self.set("home", "", vec![("recent", recent)]);
        }
    }

    fn kit_here(&self) -> Option<String> {
        self.page("record-kit")?.member("record").and_then(Value::as_str).map(str::to_string)
    }

    fn mark_kit(&mut self) {
        let Some(s) = self.kit_here().and_then(|id| self.stood_at(&id)).cloned() else { return };
        if self.page("record-kit").is_some() {
            let sub = self.at("record-kit").to_string();
            if ["", "pick-original", "mismatch", "unread", "behind", "made"].contains(&sub.as_str()) {
                self.set("record-kit", &sub, vec![("at", int(s.at)), ("tx", text(s.tx))]);
            }
        }
    }

    pub(crate) fn act_kit(&mut self, name: &str, args: &W) -> bool {
        let Some(id) = self.kit_here() else { return false };
        match (name, self.at("record-kit")) {
            ("pick-original", "pick-original" | "mismatch") => {
                let Some(p) = self.picked_in(args) else { return false };
                match p {
                    Picked::File(name, bytes) if bytes.len() <= KIT_ORIGINAL_MOST => self.take_in(Of::Record, name, bytes, move |w, o| w.is_the_original(&id, o)),
                    Picked::TooLong { .. } => self.refuse(too_long()),
                    Picked::File(..) => self.refuse(Fault::new("LimitedOriginals")),
                }
            }
            ("ExportKit", "" | "pick-original" | "mismatch") => {
                let bare = args.member("bare").map_or(self.from_site(), |b| zikaron_webread::wire::write(b) == "true");
                if !bare && self.held(&id).is_none() {
                    self.set("record-kit", "pick-original", Vec::new());
                } else {
                    self.export_kit(id, bare);
                }
            }
            ("refresh", "unread") => {
                let bare = self.bare;
                self.export_kit(id, bare);
            }
            ("save-again", "made") => {
                let bare = self.bare;
                self.work(move |w| w.give_kit(id, bare));
            }
            ("save-with-original", "made") if self.held(&id).is_some() => self.work(move |w| w.give_kit(id, false)),
            _ => return false,
        }
        true
    }

    fn is_the_original(&mut self, id: &str, o: Original) {
        if self.kit_here().as_deref() != Some(id) || !["pick-original", "mismatch"].contains(&self.at("record-kit")) {
            return;
        }
        if hexfmt::encode(&o.digest).trim_start_matches("0x") != self.page("record-kit").and_then(|p| p.member("digest").and_then(Value::as_str).map(str::to_string)).unwrap_or_default() {
            return self.set("record-kit", "mismatch", vec![("original", Value::Null)]);
        }
        self.set("record-kit", "", vec![("original", text(o.name.clone()))]);
        self.original = Some(Original { record: Some(id.to_string()), ..o });
    }

    fn export_kit(&mut self, id: String, bare: bool) {
        self.bare = bare;
        self.set("record-kit", "checking", vec![("read", Value::Null), ("newer", int(0u64))]);
        if let Some(f) = self.unserved_fault() {
            self.set("record-kit", "unread", Vec::new());
            return self.refuse(f);
        }
        let Some((pile, own)) = self.who.as_ref().map(|w| (w.items.clone(), w.office.current)) else { return };
        self.kit = Some(Kit { record: id.clone(), anchors: Vec::new(), made: false });
        self.look_for(
            "kit",
            move |look| async move { look.ledger(&pile, &own).await },
            move |w, got, read| {
                w.set("record-kit", "checking", vec![("read", read_value(&read))]);
                match got {
                    Err(_) => w.set("record-kit", "unread", Vec::new()),
                    Ok(c) => w.work(move |w| w.vetted(id, bare, c)),
                }
            },
        );
    }

    fn vetted(&mut self, id: String, bare: bool, c: Checked) -> Go {
        if self.kit_here().as_deref() != Some(id.as_str()) {
            return Go::Done;
        }
        if !c.missing.is_empty() {
            let (shelf, newer) = (self.shelf.clone(), c.missing.len());
            if self.who.as_mut().is_some_and(|w| w.mark_as(&shelf, Some(unfetched::State::lacking(&c.missing))).is_err()) {
                self.back();
            }
            self.set("record-kit", "behind", vec![("newer", int(newer))]);
            return Go::Save(Box::new(|w, took| {
                if !took {
                    w.back();
                }
                Go::Done
            }));
        }
        self.note_stood(&c);
        self.set("record-kit", "checking", Vec::new());
        if self.stood_at(&id).is_none() {
            self.set("record-kit", "not-anchored", Vec::new());
            return Go::Done;
        }
        let anchors = self.who.as_ref().map(|w| anchors_in(&w.items, &c.fragment)).unwrap_or_default();
        self.kit = Some(Kit { record: id.clone(), anchors, made: false });
        self.give_kit(id, bare)
    }

    fn give_kit(&mut self, id: String, bare: bool) -> Go {
        let row = self.site.as_ref().and_then(|s| s.row());
        let (Some(who), Some(k), Some(row)) = (self.who.as_ref(), self.kit.clone().filter(|k| k.record == id), row) else { return Go::Done };
        let original = self.held(&id).filter(|_| !bare).map(|o| (o.name.as_str(), o.bytes.as_slice()));
        let whole = original.is_some();
        let on = AnchoredOn { chain_id: row.chain, from_block: row.from_block, registry: hexfmt::encode(&row.registry_at()) };
        let made = kit_of(&who.items, Pick { record: &id, anchored_on: on, anchors: k.anchors.clone(), original });
        let digest = records_of(who).iter().find(|e| e.id_hex() == id).map(digest_of).unwrap_or_default();
        let (bytes, entries) = match made {
            Ok(x) => x,
            Err(t) => {
                self.not_given(&id, k.made);
                self.refuse_on("record-kit", Fault::new("FaultWhatWorkerPanicked").detail(format!("{} {}", t.code(), t.subject())));
                return Go::Done;
            }
        };
        let first = !k.made;
        let name = kit_name(&digest, whole && self.from_site());
        Go::Give(
            name.clone(),
            bytes,
            Box::new(move |w, took| {
                if w.kit_here().as_deref() != Some(id.as_str()) {
                    return Go::Done;
                }
                if !took {
                    w.not_given(&id, !first);
                    w.refuse_on("record-kit", Fault::new("WAllowDownload"));
                    return Go::Done;
                }
                if first {
                    if let Some(k) = w.kit.as_mut() {
                        k.made = true;
                    }
                    w.set("record-kit", "made", vec![("kit", text(name)), ("entries", int(entries)), ("files", int(u64::from(whole)))]);
                    w.mark_kit();
                }
                Go::Done
            }),
        )
    }

    fn not_given(&mut self, id: &str, made: bool) {
        let sub = match (made, self.held(id)) {
            (true, _) => "made",
            (_, Some(_)) => "",
            _ => "pick-original",
        };
        self.set("record-kit", sub, Vec::new());
    }

    pub(crate) fn act_send_all(&mut self) {
        let to = if self.due(Road::Link).is_empty() { Road::Record } else { Road::Link };
        self.go("home", to.send());
    }
}
