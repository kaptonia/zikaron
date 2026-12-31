use std::collections::BTreeMap;

use zikaron::json::Value;
use zikaron_glue::book::Kind as E;

use super::answer::fault_out;
use crate::fault::Known;
use crate::lang::{fill1, t, Key};
use crate::ledgerx::{Lamp, Row};
use crate::originals;
use crate::shell::Shell;
use crate::shown::words::{human_summary, lamp_label, row_face, row_kind_key, size_say};
use crate::shown::{self, b, len, list, n, obj, opt, s, text, Val};
use crate::task::{Kind, Offer};

struct Explorer {
    chain: u64,
    at: &'static str,
}

const EXPLORERS: [Explorer; 7] = [
    Explorer { chain: 1, at: "etherscan.io" },
    Explorer { chain: 10, at: "optimistic.etherscan.io" },
    Explorer { chain: 11_155_111, at: "sepolia.etherscan.io" },
    Explorer { chain: 11_155_420, at: "sepolia-optimism.etherscan.io" },
    Explorer { chain: 42_161, at: "arbiscan.io" },
    Explorer { chain: 8453, at: "basescan.org" },
    Explorer { chain: 84_532, at: "sepolia.basescan.org" },
];

pub fn explorer(chain: u64, tx: &str) -> Option<String> {
    let shaped = tx.strip_prefix("0x").is_some_and(|h| h.len() == 64 && h.bytes().all(|c| c.is_ascii_hexdigit()));
    EXPLORERS.iter().find(|x| x.chain == chain && shaped).map(|x| format!("https://{}/tx/{tx}", x.at))
}

const PICTURES: [&str; 9] = ["jpg", "jpeg", "png", "webp", "heic", "heif", "gif", "bmp", "avif"];

fn ending(name: &str) -> String {
    name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default()
}

pub fn is_picture(name: &str) -> bool {
    PICTURES.contains(&ending(name).as_str())
}

pub fn kind_of(name: &str, dir: bool) -> &'static str {
    if dir {
        return "folder";
    }
    match ending(name).as_str() {
        "wav" | "mp3" | "m4a" | "flac" | "aac" | "ogg" | "opus" => "audio",
        "mov" | "mp4" | "mkv" | "webm" | "3gp" | "avi" => "video",
        "pdf" => "pdf",
        "tif" | "tiff" => "image",
        _ if is_picture(name) => "image",
        _ => "file",
    }
}

pub fn stage_out(sh: &Shell, k: crate::task::Kind) -> Value {
    if !sh.tasks.in_flight(k) {
        return Value::Null;
    }
    let at = crate::task::stage(k);
    obj(vec![
        ("at", len(at.map_or(0, |x| usize::from(x.at)))),
        ("done", len(at.map_or(0, |x| x.done as usize))),
        ("of", len(at.map_or(0, |x| x.total as usize))),
        ("steps", list(shown::words::stage_words(k), |k| s(t(*k)))),
    ])
}

pub fn minute(secs: u64) -> String {
    crate::when::when(secs).chars().take(16).collect()
}

pub fn type_name(r: &Row) -> &'static str {
    if crate::retractx::is_retraction(r) {
        return "retract";
    }
    if shown::words::closes(r) {
        return "upgrade";
    }
    match r.kind {
        E::Genesis => "genesis",
        E::History => "history",
        E::Grant => "grant",
        E::Revocation => "revoke",
        E::Retraction => "retract",
        E::Annotation => "note",
        E::Face => "persona",
        E::Succession => "transfer",
        E::Migration => "leave",
        E::Adoption => "adopt",
        E::Other => "unknown",
    }
}

pub struct Kept(BTreeMap<String, originals::Row>);

pub fn kept() -> Kept {
    let mut by: BTreeMap<String, originals::Row> = BTreeMap::new();
    for r in originals::all().unwrap_or_default() {
        let key = r.content.to_ascii_lowercase();
        let better = by.get(&key).is_none_or(|had| (r.dir || originals::here(&r), r.signed) > (had.dir || originals::here(had), had.signed));
        if better {
            by.insert(key, r);
        }
    }
    Kept(by)
}

impl Kept {
    pub fn files(&self) -> impl Iterator<Item = &originals::Row> {
        self.0.values().filter(|r| r.signed && !r.dir && originals::here(r))
    }

    fn of(&self, r: &Row) -> Option<&originals::Row> {
        self.0.get(&r.work.as_ref()?.to_ascii_lowercase())
    }

    pub fn row(&self, content: &str) -> Option<originals::Row> {
        self.0.get(&content.to_ascii_lowercase()).cloned()
    }
}

pub fn original_of(kept: &Kept, r: &Row) -> Value {
    original_out(kept, r)
}

fn original_out(kept: &Kept, r: &Row) -> Value {
    let row = kept.of(r);
    let name = row.map(|o| o.name.clone()).or_else(|| r.facts.file.clone());
    let dir = row.is_some_and(|o| o.dir);
    obj(vec![
        ("here", b(row.is_some_and(originals::here))),
        ("dir", b(dir)),
        ("photo", b(!dir && name.as_deref().is_some_and(is_picture))),
        ("kind", s(kind_of(name.as_deref().unwrap_or_default(), dir))),
        ("name", text(name)),
        ("size", text(row.filter(|o| !o.dir).map(|o| size_say(o.size)))),
        ("content", text(r.work.as_ref())),
    ])
}

fn at_of(r: &Row) -> Option<u64> {
    r.anchored_at.filter(|_| r.lamp == Lamp::Anchored)
}

fn state_out(sh: &Shell, r: &Row, struck: bool, detail: bool) -> Value {
    let at = sh.remembered.as_ref().map(|x| x.at);
    let gone_here = struck && r.lamp == Lamp::Deleted;
    let stuck = r.lamp == Lamp::Submitted && sh.stuck.as_ref().is_some_and(|x| matches!(x.offer, Offer::Unheld { .. })) && in_stuck(sh, &r.id);
    let word = match (struck, gone_here, stuck) {
        (true, true, _) if detail => t(Key::LampDeletedDetail).to_string(),
        (true, _, _) => t(Key::V2Deleted).to_string(),
        (_, _, true) => t(Key::NotOnChain).to_string(),
        _ => lamp_label(r.lamp, detail, at),
    };
    let run = !struck && !stuck && matches!(r.lamp, Lamp::Submitted | Lamp::Included) && sh.resume_blocked.is_none();
    let bad = !struck && (stuck || matches!(r.lamp, Lamp::Reverted | Lamp::Refused));
    let quiet = !struck && r.lamp == Lamp::Anchored;
    obj(vec![("word", s(word)), ("kind", s(r.lamp.as_str())), ("run", b(run)), ("bad", b(bad)), ("quiet", b(quiet))])
}

fn in_stuck(sh: &Shell, id: &str) -> bool {
    let Some(stuck) = sh.stuck.as_ref() else { return false };
    sh.queue.items.iter().any(|q| q.id.eq_ignore_ascii_case(id) && q.step.awaited().is_some_and(|(txs, _)| txs == stuck.txs))
}

fn queued_at(sh: &Shell, id: &str) -> Option<u64> {
    sh.queue.items.iter().find(|q| q.id.eq_ignore_ascii_case(id)).map(|q| q.at)
}

fn brief(sh: &Shell, kept: &Kept, r: &Row, struck: bool) -> Value {
    obj(vec![
        ("type", s(type_name(r))),
        ("tag", s(t(row_kind_key(r)))),
        ("when", text(at_of(r).map(minute))),
        ("queuedAt", text(queued_at(sh, &r.id).map(minute))),
        ("state", state_out(sh, r, struck, false)),
        ("original", if r.kind == E::History { original_out(kept, r) } else { Value::Null }),
    ])
}

pub fn briefs(sh: &Shell, wanted: impl Fn(&Row) -> bool) -> Value {
    let Some((rows, _)) = sh.rows.as_ref() else { return Value::Obj(Vec::new()) };
    let reading = crate::retractx::read(rows);
    let kept = kept();
    let mut out: Vec<(String, Value)> = rows.iter().filter(|r| wanted(r)).map(|r| (r.id.clone(), brief(sh, &kept, r, r.kind == E::History && reading.is_deleted(&r.id)))).collect();
    out.sort_by(|x, y| x.0.cmp(&y.0));
    Value::Obj(out)
}

pub fn deletion(sh: &Shell, r: &Row) -> (&'static str, Option<String>) {
    let Some((rows, _)) = sh.rows.as_ref() else { return ("no", None) };
    if r.kind != E::History {
        return ("no", None);
    }
    if let Err(f) = sh.may_write_entries_shown() {
        return ("no", Some(f.human().to_string()));
    }
    match crate::retractx::may_retract(rows, &r.id) {
        Err(crate::retractx::Invalid::Repeated) => return ("gone", None),
        Err(_) => return ("no", None),
        Ok(_) => {}
    }
    let last: Option<Vec<String>> = sh.remembered.as_ref().map(|a| a.rows.iter().map(|(id, _)| id.clone()).collect());
    match sh.queue.retracting(&r.id, last.as_deref(), sh.settings.ground().can_anchor()) {
        None => ("unchecked", None),
        Some(plan) if plan.publish => ("chain", None),
        Some(_) => ("local", None),
    }
}

pub(super) fn body_of(sh: &Shell, id: &str) -> Option<Value> {
    crate::ledgerx::detail(sh.home.as_ref()?, id).ok().map(|d| d.body)
}

fn line_of(sh: &Shell, kept: &Kept, rows: &[Row], reading: &crate::retractx::Reading, r: &Row) -> Value {
    let (tag, name, struck) = row_face(rows, reading, r, sh.chain_now());
    obj(vec![
        ("id", s(&r.id)),
        ("no", s(format!("#{}", r.seq))),
        ("name", s(name)),
        ("tag", s(tag)),
        ("gone", b(struck)),
        ("when", text(at_of(r).map(minute))),
        ("queuedAt", text(queued_at(sh, &r.id).map(minute))),
        ("type", s(type_name(r))),
        ("original", if r.kind == E::History { original_out(kept, r) } else { Value::Null }),
    ])
}

fn sent_with(sh: &Shell, r: &Row) -> Option<String> {
    if r.lamp == Lamp::Submitted {
        return Some(t(if in_stuck(sh, &r.id) && sh.stuck.as_ref().is_some_and(|x| matches!(x.offer, Offer::Unheld { .. })) { Key::BatchNotOnChain } else { Key::U3Submitted }).to_string());
    }
    let waits = sh.queue.items.iter().any(|q| q.id.eq_ignore_ascii_case(&r.id) && !q.step.in_flight());
    waits.then(|| match sh.next_batch(usize::MAX).iter().position(|x| x.eq_ignore_ascii_case(&r.id)) {
        Some(k) => fill1(Key::U3FirstN, &(k + 1).to_string()),
        None => t(Key::U3GoesLater).to_string(),
    })
}

fn txs_of(sh: &Shell, r: &Row) -> Vec<(u64, String)> {
    let seen = sh.audit.as_ref().map(|a| crate::ledgerx::anchors_of(&a.report, &r.id)).filter(|x| !x.is_empty());
    let mut all = seen.or_else(|| r.tx.clone().map(|x| vec![x])).unwrap_or_default();
    if all.is_empty() {
        all.extend(sh.queue.items.iter().find(|q| q.id.eq_ignore_ascii_case(&r.id)).and_then(|q| q.step.awaited()).and_then(|(txs, chain)| Some((chain, txs.last()?.clone()))));
    }
    all
}

fn tx_out(sh: &Shell, chain: u64, tx: &str) -> Value {
    obj(vec![("chain", s(shown::seen(sh).chain_label(chain))), ("tx", s(tx)), ("url", text(explorer(chain, tx)))])
}

pub fn one(sh: &Shell, id: &str) -> Value {
    let Some((rows, _)) = sh.rows.as_ref() else { return Value::Null };
    let Some(r) = rows.iter().find(|r| r.id.eq_ignore_ascii_case(id)) else { return Value::Null };
    let reading = crate::retractx::read(rows);
    let kept = kept();
    let (tag, name, struck) = row_face(rows, &reading, r, sh.chain_now());
    let body = body_of(sh, &r.id);
    let member = |v: &Value, k: &str| v.member(k).and_then(Value::as_str).filter(|x| !x.trim().is_empty()).map(str::to_string);
    let note = body.as_ref().and_then(|x| member(x, crate::entryx::NOTE_MD).or_else(|| member(x, "statement_md")));
    let made_for = body.as_ref().and_then(|x| x.member("for")).map(|f| obj(["app", "identity", "ref", "seat"].iter().map(|k| (*k, text(member(f, k)))).collect()));
    let find = |x: &str| rows.iter().find(|r| r.id.eq_ignore_ascii_case(x));
    let target = r.facts.subject.as_deref().and_then(find);
    let by = rows.iter().find(|x| crate::retractx::is_retraction(x) && struck && reading.deleted.iter().any(|(k, (_, by))| k.eq_ignore_ascii_case(&r.id) && by.eq_ignore_ascii_case(&x.id)));
    let refused = crate::ledgerx::refusal_of(&r.id, &sh.queue).map(crate::fault::refusal_words);
    let why = match r.lamp {
        _ if struck => None,
        Lamp::Refused => refused,
        Lamp::Reverted => Some(t(Key::FaultWhatSendFailed).to_string()),
        _ => None,
    };
    let record = r.kind == E::History;
    let quiet = matches!(r.lamp, Lamp::Anchored | Lamp::Remembered | Lamp::RememberedStale | Lamp::Included | Lamp::Submitted | Lamp::Deleted | Lamp::LocalDeletion | Lamp::Sealed);
    let waits = sh.queue.items.iter().any(|q| q.id.eq_ignore_ascii_case(&r.id) && !q.step.in_flight());
    let (del, del_why) = deletion(sh, r);
    let notes: Vec<Value> = rows.iter().filter(|x| x.kind == E::Annotation && x.facts.subject.as_deref().is_some_and(|x| x.eq_ignore_ascii_case(&r.id))).map(|x| line_of(sh, &kept, rows, &reading, x)).collect();
    let (_, raw_type) = shown::words::type_words(r);
    let txs = txs_of(sh, r);
    obj(vec![
        ("id", s(&r.id)),
        ("no", s(format!("#{}", r.seq))),
        ("type", s(type_name(r))),
        ("tag", s(tag)),
        ("name", s(name)),
        ("full", text(note.filter(|_| r.kind == E::Annotation || r.kind == E::Genesis))),
        ("gone", b(struck)),
        ("goneBy", opt(by, |x| obj(vec![("id", s(&x.id)), ("no", s(format!("#{}", x.seq)))]))),
        ("state", state_out(sh, r, struck, true)),
        ("why", text(why)),
        ("first", text(at_of(r).map(crate::when::when))),
        ("queuedAt", text(queued_at(sh, &r.id).map(crate::when::when))),
        ("with", text((!struck).then(|| sent_with(sh, r)).flatten())),
        ("original", if record { original_out(&kept, r) } else { Value::Null }),
        ("target", opt(target, |x| line_of(sh, &kept, rows, &reading, x))),
        ("notes", Value::Arr(notes)),
        ("for", made_for.unwrap_or(Value::Null)),
        ("content", text(r.work.as_ref())),
        ("prev", text(r.prev.as_ref())),
        ("author", s(&r.author)),
        ("rawType", text(raw_type)),
        ("bytes", len(r.bytes)),
        ("txs", list(&txs, |(c, tx)| tx_out(sh, *c, tx))),
        ("sends", b(!struck && waits)),
        ("queues", b(!struck && !waits && !quiet)),
        ("notable", b(!struck && r.kind != E::Adoption && (record || r.lamp == Lamp::Anchored))),
        ("sealed", b(r.lamp == Lamp::Sealed)),
        ("memo", b(matches!(r.lamp, Lamp::Remembered | Lamp::RememberedStale))),
        ("del", s(del)),
        ("delWhy", text(del_why)),
    ])
}

pub fn last_out(sh: &Shell) -> Value {
    let seen = shown::seen(sh);
    let Some(l) = seen.last_batch() else { return Value::Null };
    let stuck = sh.stuck.as_ref().filter(|x| x.txs.last().is_some_and(|tx| *tx == l.tx));
    let strip = seen.strip().last;
    let (offer, why) = match (&strip, stuck.map(|x| &x.offer)) {
        (crate::shown::ledger::Last::Bump { unheld: true, .. }, _) => ("unheld", Some(t(Key::U3Unheld).to_string())),
        (crate::shown::ledger::Last::Bump { .. }, _) => ("resend", None),
        (crate::shown::ledger::Last::Spent(said), _) => ("spent", Some(said.clone())),
        (crate::shown::ledger::Last::Unpriced(said), _) => ("unpriced", Some(said.to_string())),
        _ => ("", None),
    };
    let txs = stuck.map(|x| x.txs.clone()).unwrap_or_else(|| vec![l.tx.clone()]);
    obj(vec![
        ("said", s(&l.said)),
        ("run", b(l.mark == crate::shown::Mark::Busy && sh.resume_blocked.is_none())),
        ("offer", s(offer)),
        ("why", text(why)),
        ("tx", s(&l.tx)),
        ("txs", list(&txs, |tx| tx_out(sh, l.chain, tx))),
    ])
}

pub fn may_out(asked: Result<(), crate::fault::Fault>) -> Value {
    match asked {
        Ok(()) => obj(vec![("ok", b(true))]),
        Err(f) => obj(vec![("ok", b(false)), ("why", s(f.human()))]),
    }
}

pub fn queue_bad(sh: &Shell) -> Value {
    opt(sh.faults.iter().rev().find(|f| f.which() == Some(Known::QueueShape)), fault_out)
}

pub fn no_nodes(sh: &Shell) -> bool {
    sh.settings.chain_id().is_none() || sh.settings.registry().is_none() || sh.endpoints.is_empty()
}

fn first_id(sh: &Shell, a: &crate::shell::AuditRead, tok: zikaron::v2::tokens::Key) -> Option<String> {
    let row = crate::auditx::rows_of(&a.report, tok).first().cloned()?;
    let seq = row.member("seq").and_then(Value::as_int);
    let named = ["entryId", "id"].iter().find_map(|k| row.member(k).and_then(Value::as_str)).map(str::to_string);
    let rows = &sh.rows.as_ref()?.0;
    rows.iter().find(|r| named.as_ref().is_some_and(|id| id.eq_ignore_ascii_case(&r.id))).or_else(|| rows.iter().find(|r| Some(r.seq) == seq)).map(|r| r.id.clone())
}

pub fn check_out(sh: &Shell, now: f64) -> Value {
    use zikaron::v2::tokens::Key as T;
    let seen = shown::seen(sh);
    let running = sh.tasks.in_flight(Kind::Audit);
    let failed = sh.failed.get(&Kind::Audit);
    let kind = if no_nodes(sh) {
        "nonode"
    } else if running {
        "run"
    } else if failed.is_some() {
        "fail"
    } else if sh.audit.is_none() {
        "never"
    } else {
        "done"
    };
    let done = sh.audit.as_ref().map(|a| {
        let handed = matches!(sh.ledger_verdict(), Some(crate::shell::Verdict::HandedOn(_)));
        let whole = a.label == zikaron::v2::tokens::Label::Complete.as_str();
        let silent = whole && !a.unanswered.is_empty();
        let word = if handed { t(Key::V2HandedOn) } else if silent { t(Key::ReadShort) } else { shown::words::verdict_human(&a.label) };
        let bad = !handed && a.label == zikaron::v2::tokens::Label::BrokenChain.as_str();
        let good = handed || (whole && !silent);
        let open = t(Key::U3AuUnanchored);
        let goes = [(Key::U3AuExcluded, T::Excluded), (Key::U3AuRetired, T::Retired), (Key::U3AuDiscarded, T::Discarded)];
        let rows = seen.audit_body(a).into_iter().map(|(m, label, count)| {
            let zero = count.as_deref() == Some("0");
            let to = goes.iter().find(|(k, _)| t(*k) == label).and_then(|(_, tok)| first_id(sh, a, *tok));
            let waiting = label == open && !zero;
            obj(vec![("label", s(label)), ("count", text(count)), ("bad", b(m == crate::shown::Mark::Bad)), ("open", b(waiting)), ("go", text(to.filter(|_| !zero)))])
        });
        let details = seen.audit_details(a, now);
        let said = |k: Key| details.iter().find(|(label, _)| *label == t(k)).map(|(_, v)| match v {
            Val::Text(x) | Val::Mono(x) | Val::Figure(x) | Val::Quiet(x) | Val::Mark(_, x) => x.clone(),
            Val::Amount(x) => x.shown.clone(),
            Val::Loading(_) => String::new(),
        });
        obj(vec![
            ("word", s(word)),
            ("bad", b(bad)),
            ("good", b(good)),
            ("handed", b(handed)),
            ("at", text(said(Key::AuLastRun))),
            ("rows", Value::Arr(rows.collect())),
            ("basis", text(said(Key::AuBasis))),
            ("entries", text(said(Key::LedgerEntries))),
            ("head", text(said(Key::AuHead))),
            ("root", text(said(Key::AuRoot))),
        ])
    });
    obj(vec![
        ("kind", s(kind)),
        ("fault", opt(failed.filter(|_| !running), fault_out)),
        ("done", done.unwrap_or(Value::Null)),
        ("lag", text(lagging(sh))),
    ])
}

pub fn lagging(sh: &Shell) -> Option<String> {
    let ids = sh.audit_lag_stopped()?;
    let seen = shown::seen(sh);
    let mut named: Vec<String> = ids.iter().take(3).map(|id| seen.entry_say(id)).collect();
    if ids.len() > 3 {
        named.push(format!("+{}", ids.len() - 3));
    }
    Some(fill1(Key::LagStoppedPhone, &named.join(t(Key::ListJoin))))
}

pub fn seat_out(sh: &Shell) -> Value {
    obj(vec![("key", b(sh.anchor.is_some())), ("book", b(sh.rooted))])
}

pub fn read_bad(sh: &Shell) -> Value {
    opt(sh.failed.get(&Kind::Ledger).filter(|_| sh.rows.is_none()), fault_out)
}

pub fn queue_len(sh: &Shell) -> Value {
    n(sh.queue.len() as u64)
}

pub fn name_of(sh: &Shell, id: &str) -> Option<String> {
    let (rows, _) = sh.rows.as_ref()?;
    rows.iter().find(|r| r.id.eq_ignore_ascii_case(id)).map(|r| human_summary(r, sh.chain_now()))
}

pub fn lots(sh: &Shell) -> (usize, Option<String>) {
    let place = sh.queue_places();
    let mut left = sh.queue.clone();
    let mut n = 0;
    let mut next = None;
    while let Some((_, ids)) = left.next_batch(usize::MAX, &place) {
        let gone = |id: &str| ids.iter().any(|x| x.eq_ignore_ascii_case(id));
        let had = left.items.len();
        left.items.retain(|q| !gone(&q.id));
        if left.items.len() == had {
            break;
        }
        if n == 1 {
            next = ids.first().and_then(|id| name_of(sh, id));
        }
        n += 1;
    }
    (n, next)
}

pub fn unqueued(sh: &Shell) -> Value {
    let ids = shown::seen(sh).unanchored_now().into_iter().filter(|(_, fresh)| *fresh).map(|(id, _)| id);
    list(ids, s)
}

pub fn conflict(sh: &Shell) -> Value {
    opt(sh.fetch_conflict.as_ref(), |x| {
        let line = |(r, at): &(Row, Option<u64>)| obj(vec![("name", s(human_summary(r, sh.chain_now()))), ("no", s(format!("#{}", r.seq))), ("tag", s(t(row_kind_key(r)))), ("when", text(at.map(minute)))]);
        obj(vec![("fetched", len(x.fetched)), ("lines", list(&x.rows, line)), ("offline", len(x.offline))])
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_transaction_on_its_way_is_named_by_the_chain_it_went_to() {
        let mut sh = Shell::boot(zikaron_ui::skin::Dressed { found: zikaron_ui::fonts::Found::none(), missing: Vec::new() });
        let (id, tx) = (format!("0x{}", "01".repeat(32)), format!("0x{}", "ab".repeat(32)));
        sh.queue.items.push(zikaron_seal::queue::Queued { id: id.clone(), at: 1, step: zikaron_seal::queue::Step::Submitted { tx: tx.clone(), chain: 1, nonce: None }, chain: 1 });
        let row = Row { law: zikaron_glue::book::Law::Two, seq: 3, kind: E::Face, id, prev: None, author: String::new(), summary: String::new(), lamp: Lamp::Submitted, tx: None, bytes: 0, work: None, facts: Default::default(), anchored_at: None };
        assert_ne!(sh.settings.chain_id(), Some(1));
        assert_eq!(txs_of(&sh, &row), vec![(1, tx)], "victim: one sent to the explorer of another chain, where the transaction is not");
    }

    #[test]
    fn a_transaction_opens_only_on_a_chain_whose_explorer_is_known() {
        let tx = format!("0x{}", "ab".repeat(32));
        assert_eq!(explorer(10, &tx), Some(format!("https://optimistic.etherscan.io/tx/{tx}")));
        for (chain, tx) in [(31_337, tx.as_str()), (1, "0x01"), (1, ""), (1, "javascript:alert(1)")] {
            assert_eq!(explorer(chain, tx), None, "{chain} {tx}");
        }
    }

    #[test]
    fn a_file_is_shown_by_its_kind_and_one_with_no_ending_as_a_file() {
        for (name, kind) in [("a.JPG", "image"), ("a.tiff", "image"), ("a.mov", "video"), ("a.m4a", "audio"), ("a.pdf", "pdf"), ("jpg", "file"), ("", "file"), ("a.", "file")] {
            assert_eq!(kind_of(name, false), kind, "{name}");
        }
        assert_eq!(kind_of("a.jpg", true), "folder");
        assert!(is_picture("海.heic") && !is_picture("a.tiff"), "a picture the phone cannot draw is no picture to open");
    }
}
