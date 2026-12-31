use super::words::{first_anchor_say, label_human, lamp_mark, matches, row_face};
use super::works::{detail_out, last_out, LastBatch};
use super::{b, details, list, marked, n, obj, opt, s, text, Mark, Seen, Val};
use crate::lang::{fill1, fill2, t, Key};
use crate::ledgerx::{Lamp, Row};
use crate::shell::{AuditRead, SendNow, SetUp, Verdict};
use crate::task::Offer;
use zikaron::json::Value;

pub struct EntryRow {
    pub id: String,
    pub seq: u64,
    pub tag: &'static str,
    pub summary: String,
    pub first: String,
    pub lamp: Lamp,
    pub struck: bool,
    pub old: bool,
}

pub struct Entries {
    pub none: bool,
    pub rows: Vec<EntryRow>,
}

impl Entries {
    pub fn split(&self) -> bool {
        self.rows.iter().any(|r| r.old) && self.rows.iter().any(|r| !r.old)
    }
}

pub enum Last {
    Bump { tx: String, unheld: bool },
    Spent(String),
    Unpriced(&'static str),
    Batch(Option<LastBatch>),
}

pub struct Strip {
    pub mark: Mark,
    pub state: &'static str,
    pub total: String,
    pub sendable: bool,
    pub ready: bool,
    pub upgrade: bool,
    pub root_missing: bool,
    pub last: Last,
    pub summary: String,
}

pub enum OnOffer {
    Create,
    Fetch(String),
}

fn unpriced_key(u: crate::task::Unpriced) -> Key {
    match u {
        crate::task::Unpriced::NoNode => Key::U3UnpricedNoNode,
        crate::task::Unpriced::OtherChain => Key::U3UnpricedOtherChain,
        crate::task::Unpriced::Unread => Key::U3UnpricedUnread,
    }
}

impl Seen<'_> {
    pub fn entry_row(&self, rows: &[Row], reading: &crate::retractx::Reading, r: &Row) -> EntryRow {
        let (tag, summary, struck) = row_face(rows, reading, r, self.shell.chain_now());
        EntryRow { id: r.id.clone(), seq: r.seq, tag, summary, first: first_anchor_say(r.anchored_at), lamp: r.lamp, struck, old: r.law != zikaron_glue::book::Law::Two }
    }

    pub fn entries(&self, query: &str, range: &(String, String), hide: bool, filter: usize) -> Entries {
        let chain_now = self.shell.chain_now();
        let rows: &[Row] = self.shell.rows.as_ref().map(|(r, _)| r.as_slice()).unwrap_or_default();
        let reading = crate::retractx::read(rows);
        let shown: Vec<&Row> = rows
            .iter()
            .filter(|r| !(hide && r.lamp.local()))
            .filter(|r| match filter {
                1 => !r.lamp.confirmed(),
                2 => r.kind == zikaron_glue::book::Kind::Grant,
                _ => true,
            })
            .filter(|row| {
                let (tag, summary, _) = row_face(rows, &reading, row, chain_now);
                matches(query, &[&format!("#{}", row.seq), tag, &summary, &row.id])
            })
            .filter(|row| crate::when::within(row.anchored_at, &range.0, &range.1))
            .collect();
        Entries { none: rows.is_empty(), rows: shown.into_iter().map(|r| self.entry_row(rows, &reading, r)).collect() }
    }

    pub fn entries_empty(&self, none: bool, query: &str, range: &(String, String)) -> &'static str {
        if self.shell.rows.is_none() {
            t(Key::WbNotRead)
        } else if none {
            t(Key::WbRecentNone)
        } else if !query.trim().is_empty() || !range.0.is_empty() || !range.1.is_empty() {
            t(Key::SearchNone)
        } else {
            t(Key::U3NoneOfThisKind)
        }
    }

    pub fn on_offer(&self) -> Option<OnOffer> {
        match if self.shell.rows.is_some() { self.shell.set_up() } else { None } {
            Some(SetUp::Fetch) => Some(self.shell.unfetched.as_ref().map_or(OnOffer::Create, |x| OnOffer::Fetch(super::alerts::mark_title(x)))),
            Some(SetUp::Create) => Some(OnOffer::Create),
            None => None,
        }
    }

    pub fn verdict(&self) -> Option<(Mark, &'static str)> {
        Some(match self.shell.ledger_verdict()? {
            Verdict::HandedOn(_) => (Mark::Ok, t(Key::V2HandedOn)),
            Verdict::Normal if !crate::own::silent(self.shell).is_empty() => (Mark::Warn, t(Key::ReadShort)),
            Verdict::Normal => (Mark::Ok, t(Key::V2Normal)),
            Verdict::Abnormal => (Mark::Bad, t(Key::V2Abnormal)),
        })
    }

    pub fn total(&self) -> String {
        match self.shell.ledger_verdict() {
            Some(Verdict::HandedOn(n)) => fill1(Key::V2HandedLater, &n.to_string()),
            Some(Verdict::Normal | Verdict::Abnormal) | None => self.shell.rows.as_ref().map(|(r, _)| fill1(Key::U3EntriesTotal, &r.len().to_string())).unwrap_or_default(),
        }
    }

    pub fn strip(&self) -> Strip {
        let (mark, state) = match self.verdict() {
            Some(v) => v,
            None if self.shell.settings.chain_id().is_none() || self.shell.settings.registry().is_none() || self.shell.endpoints.is_empty() => (Mark::Warn, t(Key::U3AuditChipNoNetwork)),
            None => (Mark::Todo, t(Key::U3AuditChipNever)),
        };
        let stuck = self.shell.stuck.as_ref();
        let bump = stuck.filter(|s| matches!(s.offer, Offer::Resend { .. } | Offer::Unheld { .. })).and_then(|s| s.txs.last().cloned());
        let last = if let Some(tx) = bump {
            Last::Bump { tx, unheld: stuck.is_some_and(|s| matches!(s.offer, Offer::Unheld { .. })) }
        } else if stuck.is_some_and(|s| s.offer == Offer::Spent) {
            Last::Spent(fill1(Key::U3BumpSpent, &crate::queue::RESENDS_MAX.to_string()))
        } else if let Some(k) = stuck.and_then(|s| s.unpriced).map(unpriced_key) {
            Last::Unpriced(t(k))
        } else {
            Last::Batch(self.last_batch())
        };
        Strip {
            mark,
            state,
            total: self.total(),
            sendable: !self.unanchored_now().is_empty(),
            ready: self.send_all_ready(),
            upgrade: self.shell.upgrade.as_ref().is_some_and(crate::upgradex::Stage::pending),
            root_missing: self.shell.rows.as_ref().and_then(|(r, _)| crate::ledgerx::root_anchored(r)) == Some(false),
            last,
            summary: self.shell.audit.as_ref().map(|a| self.own_audit_said(&a.label).0).unwrap_or_else(|| t(Key::U3AuditChipNever).to_string()),
        }
    }

    pub fn unanchored_now(&self) -> Vec<(String, bool)> {
        self.shell.rows.as_ref().map(|(r, _)| crate::kitx::unanchored(&r.iter().collect::<Vec<_>>()).1).unwrap_or_default()
    }

    pub fn send_now(&self) -> SendNow {
        self.shell.send_now()
    }

    pub fn send_all_ready(&self) -> bool {
        self.unanchored_now().iter().any(|(_, fresh)| *fresh) || matches!(self.send_now(), SendNow::Can(_))
    }

    pub fn send_waits(&self) -> Option<&'static str> {
        match self.send_now() {
            SendNow::Reading => Some(t(Key::SendableReading)),
            SendNow::Out => Some(t(Key::SendWaitOut)),
            SendNow::Can(_) | SendNow::Nothing => None,
        }
    }

    pub fn audit_body(&self, a: &crate::shell::AuditRead) -> Vec<(Mark, String, Option<String>)> {
        use zikaron::v2::tokens::Key as T;
        let items = crate::auditx::items(&a.report);
        let unknown = self.shell.rows.as_ref().map(|(r, _)| crate::auditx::unknown_of(&a.report, r));
        let unanchored: Vec<String> = crate::auditx::rows_of(&a.report, T::Unanchored).iter().filter_map(|v| v.as_str().map(str::to_string)).collect();
        let local: Option<usize> = self.shell.rows.as_ref().map(|(r, _)| unanchored.iter().filter(|id| r.iter().any(|x| x.lamp.local() && x.id.eq_ignore_ascii_case(id))).count());
        let lists: [(T, Key, bool); 11] = [
            (T::Anchored, Key::LampAnchored, true),
            (T::Unanchored, Key::U3AuUnanchored, false),
            (T::Missing, Key::U3AuMissing, false),
            (T::Findings, Key::U3AuFindings, false),
            (T::Excluded, Key::U3AuExcluded, false),
            (T::Retired, Key::U3AuRetired, false),
            (T::UnknownType, Key::U3AuUnknownType, false),
            (T::Malformed, Key::U3AuMalformed, false),
            (T::Unproven, Key::U3AuUnproven, false),
            (T::Void, Key::U3AuVoid, false),
            (T::Discarded, Key::U3AuDiscarded, false),
        ];
        let mut rows: Vec<(Mark, String, Option<String>)> = lists
            .iter()
            .map(|(tok, k, good)| {
                let n = items.iter().find(|i| i.key == tok.as_str()).and_then(|i| i.count);
                let n = match (tok, n, local) {
                    (T::Unanchored, Some(all), Some(l)) => Some(all.saturating_sub(l)),
                    _ => n,
                };
                if let Some(u) = unknown.filter(|u| *tok == T::UnknownType && n.is_some_and(|n| n > 0) && u.left == 0) {
                    return (Mark::Ok, if u.faces == 0 { fill1(Key::V2ConventionEntries, &u.convention.to_string()) } else { crate::lang::filln(Key::AuKnownTypes, &[&u.convention.to_string(), &u.faces.to_string()]) }, None);
                }
                let m = match (n, good) {
                    (None, _) => Mark::Todo,
                    (Some(0), true) => Mark::Todo,
                    (Some(_), true) => Mark::Ok,
                    (Some(0), false) => Mark::Ok,
                    (Some(_), false) => {
                        if matches!(tok, T::Unanchored | T::Excluded | T::Retired | T::Discarded) {
                            Mark::Warn
                        } else {
                            Mark::Bad
                        }
                    }
                };
                let first = match tok {
                    T::Excluded | T::Retired | T::Discarded => crate::auditx::rows_of(&a.report, *tok).first().map(first_row),
                    _ => None,
                };
                let count = n.map(|x| x.to_string()).unwrap_or_else(|| t(Key::None_).to_string());
                (m, t(*k).to_string(), Some(match first {
                    Some(f) => format!("{count} \u{b7} {f}"),
                    None => count,
                }))
            })
            .collect();
        if let Some(l) = local {
            let at = rows.iter().position(|(_, label, _)| label == t(Key::U3AuUnanchored)).map(|i| (i + 2).min(rows.len())).unwrap_or(rows.len());
            rows.insert(at, (Mark::Todo, t(Key::LampLocalDeletion).to_string(), Some(l.to_string())));
        }
        let old = self.shell.rows.as_ref().map(|(r, _)| r.iter().any(|x| x.law == zikaron_glue::book::Law::One)).unwrap_or(false);
        let continued = a.report.member(T::Continues.as_str()).is_some_and(|c| !matches!(c, zikaron::json::Value::Null));
        if old && !continued {
            rows.insert(0, (Mark::Warn, t(Key::U3AuPending).to_string(), None));
        }
        for node in crate::own::silent_in(a).into_iter().rev() {
            rows.insert(0, (Mark::Warn, t(Key::NodesSilent).to_string(), Some(node)));
        }
        rows
    }

    pub fn audit_details(&self, a: &AuditRead, now: f64) -> Vec<(&'static str, Val)> {
        use zikaron::v2::tokens::Key as T;
        let items = crate::auditx::items(&a.report);
        let said = |tok: T| items.iter().find(|i| i.key == tok.as_str()).map(|i| i.said.clone()).filter(|x| !x.is_empty());
        let rows = self.shell.rows.as_ref().map(|(r, _)| r.as_slice()).unwrap_or(&[]);
        let mut out: Vec<(&'static str, Val)> = vec![(t(Key::AuditLabel), Val::text(if a.label == zikaron::v2::tokens::Label::Complete.as_str() && !a.unanswered.is_empty() { t(Key::ReadShort).to_string() } else { label_human(&a.label) }))];
        if let Some(head) = rows.first() {
            out.push((t(Key::AuHead), Val::mono(head.id.clone())));
        }
        if let Some(root) = said(T::Root) {
            out.push((t(Key::AuRoot), Val::mono(root)));
        }
        let chains = crate::ledgerx::chains_checked(&a.report);
        if !chains.is_empty() {
            let each: Vec<String> = chains.iter().map(|(c, n)| fill2(Key::AuChainOn, &self.chain_label(*c), &n.to_string())).collect();
            out.push((t(Key::AuBasis), Val::text(each.join("\n"))));
        }
        out.push((t(Key::LedgerEntries), Val::text(said(T::Entries).unwrap_or_else(|| a.entries.to_string()))));
        let ago = (now - a.at).max(0.0) as u64;
        out.push((t(Key::AuLastRun), Val::text(crate::when::when((self.shell.clock)().saturating_sub(ago)))));
        out
    }
}

fn first_row(r: &zikaron::json::Value) -> String {
    use zikaron::json::Value;
    let text = |k: &str| r.member(k).and_then(Value::as_str).map(crate::ledgerx::short).unwrap_or_default();
    let int = |k: &str| r.member(k).and_then(Value::as_int);
    match (int("seq"), int("blockNumber")) {
        (Some(seq), _) => format!("#{seq} {}", text("author")),
        (None, Some(block)) => format!("{} @{block}", text("sender")),
        _ => String::new(),
    }
}

pub fn entry_out(r: &EntryRow, at: Option<u64>) -> Value {
    obj(vec![
        ("id", s(&r.id)),
        ("no", s(format!("#{}", r.seq))),
        ("tag", s(r.tag)),
        ("summary", s(&r.summary)),
        ("first", s(&r.first)),
        ("state", super::state(super::words::lamp_label(r.lamp, false, at), super::mark_shade(lamp_mark(r.lamp)), r.lamp.as_str())),
        ("gone", b(r.struck)),
        ("old", b(r.old)),
    ])
}

pub struct View<'a> {
    pub query: &'a str,
    pub range: (String, String),
    pub filter: usize,
    pub open: &'a str,
    pub files: &'a [String],
    pub now: f64,
}

pub fn out(shell: &crate::shell::Shell, v: &View<'_>) -> Value {
    let seen = super::seen(shell);
    let at = seen.remembered_at();
    let all = seen.entries(v.query, &v.range, seen.hides_local(), v.filter);
    let strip = seen.strip();
    let open = shell.rows.as_ref().and_then(|(rows, _)| rows.iter().find(|r| r.id.eq_ignore_ascii_case(v.open)));
    let last = match &strip.last {
        Last::Bump { tx, unheld } => obj(vec![("resend", s(tx)), ("unheld", b(*unheld))]),
        Last::Spent(why) => obj(vec![("why", s(why))]),
        Last::Unpriced(why) => obj(vec![("why", s(*why))]),
        Last::Batch(l) => opt(l.as_ref(), last_out),
    };
    let (offer, title) = match seen.on_offer() {
        Some(OnOffer::Create) => (Some("create"), None),
        Some(OnOffer::Fetch(said)) => (Some("fetch"), Some(said)),
        None => (None, None),
    };
    obj(vec![
        ("read", b(shell.rows.is_some())),
        ("rows", list(&all.rows, |r| entry_out(r, at))),
        ("none", b(all.none)),
        ("split", b(all.split())),
        ("empty", s(seen.entries_empty(all.none, v.query, &v.range))),
        ("offer", text(offer)),
        ("offerSaid", text(title)),
        ("state", marked(strip.mark, strip.state)),
        ("total", s(&strip.total)),
        ("sendable", b(strip.sendable)),
        ("ready", b(strip.ready)),
        ("upgrade", b(strip.upgrade)),
        ("rootMissing", b(strip.root_missing)),
        ("last", last),
        ("summary", s(&strip.summary)),
        ("checking", b(shell.tasks.in_flight(crate::task::Kind::Audit))),
        (
            "check",
            opt(shell.audit.as_ref(), |a| {
                obj(vec![
                    ("rows", list(seen.audit_body(a), |(m, word, count)| obj(vec![("state", marked(m, word)), ("count", text(count))]))),
                    ("details", details(&seen.audit_details(a, v.now))),
                    ("entries", n(a.entries as u64)),
                ])
            }),
        ),
        ("detail", opt(open, |r| detail_out(&seen.entry(r, v.files)))),
    ])
}

#[cfg(test)]
mod unpriced {
    use crate::task::Unpriced;

    #[test]
    fn every_reason_a_batch_is_offered_no_price_is_said() {
        let mut said = Vec::new();
        for u in [Unpriced::NoNode, Unpriced::OtherChain, Unpriced::Unread] {
            let k = super::unpriced_key(u);
            let (_, zh, en) = crate::lang::TABLE.iter().find(|(key, _, _)| *key == k).copied().expect("a sentence");
            assert!(!zh.is_empty() && !en.is_empty(), "{u:?}");
            said.push(k);
        }
        said.dedup();
        assert_eq!(said.len(), 3, "each reason its own sentence");
    }
}
