use super::words::{first_anchor_say, human_summary, lamp_label, lamp_mark, lamp_pill, matches, row_face, type_words};
use super::{b, details, len, list, marked, obj, opt, s, shade, state, text, Mark, PillTone, Seen, Val};
use crate::lang::{fill1, fill2, t, Key};
use crate::ledgerx::{Lamp, Row};
use zikaron::json::Value;

#[derive(Clone)]
pub struct WorkLine {
    pub name: String,
    pub work: String,
    pub id: String,
    pub seq: u64,
    pub lamp: Lamp,
    pub deleted: Option<u64>,
    pub row: Row,
}

pub fn work_state(w: &WorkLine, at: Option<u64>) -> (String, PillTone, bool) {
    match w.deleted {
        Some(_) => (t(Key::V2Deleted).to_string(), PillTone::Grey, false),
        None => {
            let (tone, live) = lamp_pill(w.lamp);
            (lamp_label(w.lamp, false, at), tone, live)
        }
    }
}

pub struct WorkRow {
    pub id: String,
    pub name: String,
    pub word: String,
    pub tone: PillTone,
    pub live: bool,
    pub first: String,
    pub gone: bool,
    pub line: WorkLine,
}

pub struct Works {
    pub none: bool,
    pub rows: Vec<WorkRow>,
}

pub struct PendingRow {
    pub id: String,
    pub seq: Option<u64>,
    pub tag: String,
    pub summary: String,
    pub at: String,
    pub lamp: Lamp,
}

pub struct LastBatch {
    pub mark: Mark,
    pub said: String,
    pub chain: u64,
    pub tx: String,
}

impl LastBatch {
    pub fn place(&self) -> String {
        format!("{} \u{b7} {}", self.chain, self.tx)
    }
}

pub enum Anchoring {
    At(String),
    Not { word: String, tone: PillTone, why: Option<String>, first: Option<String> },
}

pub fn anchoring(lamp: Lamp, anchored_at: Option<u64>, at: Option<u64>, refused: Option<&str>) -> Anchoring {
    match anchored_at {
        Some(a) if lamp == Lamp::Anchored => Anchoring::At(crate::when::when(a)),
        _ => Anchoring::Not {
            word: lamp_label(lamp, true, at),
            tone: lamp_pill(lamp).0,
            why: match (lamp, refused) {
                (Lamp::Refused, Some(code)) => Some(crate::fault::refusal_words(code)),
                _ => None,
            },
            first: anchored_at.map(crate::when::when),
        },
    }
}

pub struct DetailActs {
    pub chain: Option<Option<usize>>,
    pub kit: bool,
    pub grant: Option<(bool, &'static str, Key)>,
    pub annotate: bool,
}

pub struct Detail {
    pub id: String,
    pub title: String,
    pub sub: String,
    pub gone: bool,
    pub pill: (String, PillTone, bool),
    pub note: Option<String>,
    pub anchoring: Anchoring,
    pub no: Option<String>,
    pub files: String,
    pub queued: Option<Queued>,
    pub acts: Option<DetailActs>,
    pub delete: bool,
    pub details: Vec<(&'static str, Val)>,
}

pub struct Queued {
    pub at: String,
    pub with: Option<String>,
}

pub fn hero(lamp: Lamp, at: Option<u64>) -> (String, PillTone, bool) {
    let (tone, live) = lamp_pill(lamp);
    (lamp_label(lamp, false, at), tone, live)
}

impl Seen<'_> {
    pub fn remembered_at(&self) -> Option<u64> {
        self.shell.remembered.as_ref().map(|r| r.at)
    }

    pub fn hides_local(&self) -> bool {
        self.shell.settings.hide_local_deletions
    }

    pub fn work_lines(&self) -> Vec<WorkLine> {
        let chain_now = self.shell.chain_now();
        let Some((rows, _)) = self.shell.rows.as_ref() else { return Vec::new() };
        let reading = crate::retractx::read(rows);
        let mut out: Vec<WorkLine> = rows
            .iter()
            .filter(|r| r.kind == zikaron_glue::book::Kind::History)
            .filter_map(|r| {
                let work = r.work.clone()?;
                let deleted = crate::retractx::deleted_by(rows, &reading, &r.id);
                Some(WorkLine { name: human_summary(r, chain_now), work, id: r.id.clone(), seq: r.seq, lamp: r.lamp, deleted, row: r.clone() })
            })
            .collect();
        out.sort_by(|a, b| b.row.pos().cmp(&a.row.pos()));
        out
    }

    pub fn works(&self, query: &str, range: &(String, String), at: Option<u64>, hide: bool) -> Works {
        let works = self.work_lines();
        let rows = works
            .iter()
            .filter(|w| !(hide && w.lamp.local()))
            .filter(|w| matches(query, &[&w.name, &w.work, &format!("#{}", w.seq), &work_state(w, at).0]))
            .filter(|w| crate::when::within(w.row.anchored_at, &range.0, &range.1))
            .map(|w| {
                let (word, tone, live) = work_state(w, at);
                WorkRow { id: w.id.clone(), name: w.name.clone(), word, tone, live, first: first_anchor_say(w.row.anchored_at), gone: w.deleted.is_some(), line: w.clone() }
            })
            .collect();
        Works { none: works.is_empty(), rows }
    }

    pub fn works_empty(&self, none: bool) -> &'static str {
        t(if self.shell.rows.is_none() {
            Key::WbNotRead
        } else if none {
            Key::V2WorksEmpty
        } else {
            Key::SearchNone
        })
    }

    pub fn pending(&self, query: &str) -> Vec<PendingRow> {
        let chain_now = self.shell.chain_now();
        let rows_all: &[Row] = self.shell.rows.as_ref().map(|(r, _)| r.as_slice()).unwrap_or_default();
        let reading = crate::retractx::read(rows_all);
        self.shell
            .queue
            .items
            .iter()
            .map(|q| (q, rows_all.iter().find(|x| x.id == q.id)))
            .filter_map(|(q, row)| {
                let face = row.map(|x| row_face(rows_all, &reading, x, chain_now));
                let seq = row.map(|x| format!("#{}", x.seq)).unwrap_or_default();
                if !matches(query, &[&seq, face.as_ref().map(|f| f.0).unwrap_or(""), face.as_ref().map(|f| f.1.as_str()).unwrap_or(""), &q.id]) {
                    return None;
                }
                let (tag, summary) = face.map(|f| (f.0.to_string(), f.1)).unwrap_or_else(|| (t(Key::None_).to_string(), t(Key::UnnamedRecord).to_string()));
                let lamp = row.map(|x| x.lamp).unwrap_or(Lamp::Queued);
                Some(PendingRow { id: q.id.clone(), seq: row.map(|x| x.seq), tag, summary, at: crate::when::when(q.at), lamp })
            })
            .collect()
    }

    pub fn pending_empty(&self) -> &'static str {
        t(if self.shell.queue.items.is_empty() { Key::U3QueueEmpty } else { Key::SearchNone })
    }

    pub fn batch_said(&self) -> String {
        let can = self.shell.queue.sendable();
        match self.shell.gas {
            Some((n, g)) if n == can && n > 0 => fill2(Key::U3BatchEstimate, &n.to_string(), &g.to_string()),
            _ => fill1(Key::U3BatchNoEstimate, &can.to_string()),
        }
    }

    pub fn last_batch(&self) -> Option<LastBatch> {
        let b = crate::queue::last_batch(&self.shell.queue, self.shell.sent.as_ref())?;
        let count = |n: usize| fill1(Key::U3EntriesCount, &n.to_string());
        let (mark, said) = match b.stands {
            crate::queue::Stands::Awaited(n) => (Mark::Busy, format!("{} \u{b7} {}", t(Key::LampSubmitted), count(n))),
            crate::queue::Stands::Included(n) => (Mark::Ok, format!("{} \u{b7} {}", t(Key::LampAnchored), count(n))),
            crate::queue::Stands::Ended { confirmed, sent, dropped } => (if confirmed { Mark::Ok } else { Mark::Busy }, fill2(Key::U3SentSay, &sent.to_string(), &dropped.to_string())),
        };
        Some(LastBatch { mark, said, chain: b.chain, tx: b.tx.to_string() })
    }

    pub fn no_node(&self) -> Option<String> {
        self.shell.resume_blocked.map(|chain| fill1(Key::QueueResumeNoNode, &chain.to_string()))
    }

    fn queued_place(&self, id: &str) -> Option<usize> {
        self.shell.queue.items.iter().filter(|q| !q.step.in_flight()).position(|q| q.id == id)
    }

    pub fn work(&self, w: &WorkLine, files: &[String]) -> Detail {
        let queued_at = if w.lamp == Lamp::Submitted { None } else { self.queued_place(&w.id) };
        let at = self.remembered_at();
        let (label, tone, live) = work_state(w, at);
        let anchored = queued_at.is_none() && w.lamp == Lamp::Anchored;
        let remembered = matches!(w.lamp, Lamp::Remembered | Lamp::RememberedStale);
        let why = if anchored { "" } else { t(if queued_at.is_none() && remembered { Key::V2AwaitThisCheck } else { Key::V2AnchorFirstHint }) };
        let mut rows = vec![
            (t(Key::ContentHash), Val::mono(w.work.clone())),
            (t(Key::DetailPick), Val::mono(w.id.clone())),
            (t(Key::EntryPrev), w.row.prev.clone().map(Val::mono).unwrap_or_else(|| Val::text(t(Key::None_)))),
            (t(Key::CanonBytes), Val::figure(w.row.bytes.to_string())),
        ];
        if let Some((chain, tx)) = w.row.tx.clone() {
            rows.push((t(Key::AnchorTx), Val::mono(format!("{chain} \u{b7} {tx}"))));
        }
        Detail {
            id: w.id.clone(),
            title: w.name.clone(),
            sub: format!("#{} \u{b7} {}", w.seq, t(Key::TagAnchor)),
            gone: w.deleted.is_some(),
            pill: (label, tone, live),
            note: w.deleted.map(|n| fill1(Key::V2DeletedNote, &n.to_string())),
            anchoring: anchoring(w.lamp, w.row.anchored_at, at, crate::ledgerx::refusal_of(&w.id, &self.shell.queue)),
            no: Some(format!("#{}", w.seq)),
            files: files.join(", "),
            queued: None,
            acts: w.deleted.is_none().then_some(DetailActs { chain: queued_at.map(|i| Some(i + 1)), kit: true, grant: Some((anchored, why, Key::V2GrantToOthers)), annotate: false }),
            delete: w.deleted.is_none(),
            details: rows,
        }
    }

    pub fn waiting(&self, q: &crate::queue::Queued) -> Detail {
        let chain_now = self.shell.chain_now();
        let rows_all: &[Row] = self.shell.rows.as_ref().map(|(r, _)| r.as_slice()).unwrap_or_default();
        let reading = crate::retractx::read(rows_all);
        let row = rows_all.iter().find(|x| x.id == q.id);
        let (tag, summary) = row
            .map(|x| {
                let f = row_face(rows_all, &reading, x, chain_now);
                (f.0.to_string(), f.1)
            })
            .unwrap_or_else(|| (t(Key::None_).to_string(), t(Key::UnnamedRecord).to_string()));
        let lamp = row.map(|x| x.lamp).unwrap_or(Lamp::Queued);
        let at = self.remembered_at();
        let with = self.queued_place(&q.id).map(|_| {
            let batch = self.shell.next_batch(usize::MAX);
            match batch.iter().position(|b| b.eq_ignore_ascii_case(&q.id)) {
                Some(k) => fill1(Key::U3FirstN, &(k + 1).to_string()),
                None => t(Key::U3GoesLater).to_string(),
            }
        });
        let mut raw = Vec::new();
        if let Some(w) = row.and_then(|r| r.work.clone()) {
            raw.push((t(Key::ContentHash), Val::mono(w)));
        }
        raw.push((t(Key::DetailPick), Val::mono(q.id.clone())));
        if let Some(r) = row {
            raw.push((t(Key::EntryPrev), r.prev.clone().map(Val::mono).unwrap_or_else(|| Val::text(t(Key::None_)))));
            raw.push((t(Key::CanonBytes), Val::figure(r.bytes.to_string())));
        }
        Detail {
            id: q.id.clone(),
            title: summary,
            sub: row.map(|x| format!("#{} \u{b7} {tag}", x.seq)).unwrap_or_else(|| tag.clone()),
            gone: false,
            pill: hero(lamp, at),
            note: None,
            anchoring: anchoring(lamp, row.and_then(|r| r.anchored_at), at, crate::ledgerx::refusal_of(&q.id, &self.shell.queue)),
            no: row.map(|r| format!("#{}", r.seq)),
            files: String::new(),
            queued: Some(Queued { at: crate::when::when(q.at), with }),
            acts: None,
            delete: false,
            details: raw,
        }
    }

    pub fn entry(&self, row: &Row, files: &[String]) -> Detail {
        use zikaron_glue::book::Kind as E;
        let chain_now = self.shell.chain_now();
        let rows_all: &[Row] = self.shell.rows.as_ref().map(|(r, _)| r.as_slice()).unwrap_or_default();
        let reading = crate::retractx::read(rows_all);
        let (tag, summary, struck) = row_face(rows_all, &reading, row, chain_now);
        let at = self.remembered_at();
        let offer = !matches!(
            row.lamp,
            Lamp::Anchored | Lamp::Remembered | Lamp::RememberedStale | Lamp::Included | Lamp::Submitted | Lamp::Deleted | Lamp::LocalDeletion
        );
        let pos = self.queued_place(&row.id);
        let anchored = row.lamp == Lamp::Anchored;
        let record = row.kind == E::History && !struck;
        let remembered = matches!(row.lamp, Lamp::Remembered | Lamp::RememberedStale);
        let why = if anchored { "" } else { t(if remembered { Key::V2AwaitThisCheck } else { Key::V2AnchorFirstHint }) };
        let mut kv = Vec::new();
        if let Some(w) = row.work.clone() {
            kv.push((t(Key::ContentHash), Val::mono(w)));
        }
        kv.extend([
            (t(Key::DetailPick), Val::mono(row.id.clone())),
            (t(Key::U3RawType), Val::text(t(type_words(row).0))),
            (t(Key::U3RawSeq), Val::figure(row.seq.to_string())),
            (t(Key::EntryAuthor), Val::mono(row.author.clone())),
            (t(Key::EntryPrev), row.prev.clone().map(Val::mono).unwrap_or_else(|| Val::text(t(Key::None_)))),
            (t(Key::CanonBytes), Val::figure(row.bytes.to_string())),
        ]);
        if let Some(raw) = type_words(row).1 {
            kv.push((t(Key::U3TypeAsWritten), Val::mono(raw)));
        }
        let anchors = self.shell.audit.as_ref().map(|a| crate::ledgerx::anchors_of(&a.report, &row.id)).filter(|x| !x.is_empty());
        for (chain, tx) in anchors.or_else(|| row.tx.clone().map(|x| vec![x])).unwrap_or_default() {
            kv.push((t(Key::AnchorTx), Val::mono(format!("{} \u{b7} {tx}", self.chain_label(chain)))));
        }
        Detail {
            id: row.id.clone(),
            title: summary,
            sub: format!("#{} \u{b7} {tag}", row.seq),
            gone: struck,
            pill: if struck { (t(Key::V2Deleted).to_string(), PillTone::Grey, false) } else { hero(row.lamp, at) },
            note: None,
            anchoring: anchoring(row.lamp, row.anchored_at, at, crate::ledgerx::refusal_of(&row.id, &self.shell.queue)),
            no: Some(format!("#{}", row.seq)),
            files: files.join(", "),
            queued: None,
            acts: Some(DetailActs { chain: offer.then_some(pos.map(|i| i + 1)), kit: record, grant: record.then_some((anchored, why, Key::U3UseForGrant)), annotate: !offer && anchored && !matches!(row.kind, E::History) }),
            delete: record,
            details: kv,
        }
    }
}

pub fn row_out(r: &WorkRow) -> Value {
    obj(vec![
        ("id", s(&r.id)),
        ("name", s(&r.name)),
        ("no", s(format!("#{}", r.line.seq))),
        ("work", s(&r.line.work)),
        ("state", state(&r.word, shade(r.tone), if r.gone { "deleted" } else { r.line.lamp.as_str() })),
        ("moving", b(r.live)),
        ("first", s(&r.first)),
        ("gone", b(r.gone)),
    ])
}

pub fn last_out(l: &LastBatch) -> Value {
    obj(vec![("state", marked(l.mark, &l.said)), ("chain", super::n(l.chain)), ("tx", s(&l.tx))])
}

pub fn anchoring_out(a: &Anchoring) -> Value {
    match a {
        Anchoring::At(when) => obj(vec![("state", marked(Mark::Ok, when)), ("first", s(when))]),
        Anchoring::Not { word, tone, why, first } => obj(vec![("state", state(word, shade(*tone), "waiting")), ("why", text(why.as_ref())), ("first", text(first.as_ref()))]),
    }
}

pub fn detail_out(d: &Detail) -> Value {
    let acts = |a: &DetailActs| {
        obj(vec![
            ("send", b(matches!(a.chain, Some(Some(_))))),
            ("queue", b(a.chain == Some(None))),
            ("kit", b(a.kit)),
            ("grant", opt(a.grant, |(on, why, word)| obj(vec![("on", b(on)), ("why", s(why)), ("word", s(t(word)))]))),
            ("annotate", b(a.annotate)),
        ])
    };
    obj(vec![
        ("id", s(&d.id)),
        ("title", s(&d.title)),
        ("sub", s(&d.sub)),
        ("gone", b(d.gone)),
        ("state", state(&d.pill.0, shade(d.pill.1), if d.gone { "deleted" } else { "entry" })),
        ("moving", b(d.pill.2)),
        ("note", text(d.note.as_ref())),
        ("anchoring", anchoring_out(&d.anchoring)),
        ("no", text(d.no.as_ref())),
        ("files", s(&d.files)),
        ("queued", opt(d.queued.as_ref(), |q| obj(vec![("at", s(&q.at)), ("with", text(q.with.as_ref()))]))),
        ("acts", opt(d.acts.as_ref(), acts)),
        ("delete", b(d.delete)),
        ("details", details(&d.details)),
    ])
}

pub struct View<'a> {
    pub query: &'a str,
    pub range: (String, String),
    pub open: &'a str,
    pub files: &'a [String],
}

pub fn out(shell: &crate::shell::Shell, v: &View<'_>) -> Value {
    let seen = super::seen(shell);
    let at = seen.remembered_at();
    let works = seen.works(v.query, &v.range, at, seen.hides_local());
    let pending = seen.pending(v.query);
    let detail = seen.work_lines().iter().find(|w| w.id.eq_ignore_ascii_case(v.open)).map(|w| seen.work(w, v.files));
    let waiting = shell.queue.items.iter().find(|q| q.id.eq_ignore_ascii_case(v.open)).map(|q| seen.waiting(q));
    obj(vec![
        ("read", b(shell.rows.is_some())),
        ("rows", list(&works.rows, row_out)),
        ("empty", s(seen.works_empty(works.none))),
        ("none", b(works.none)),
        (
            "queue",
            list(&pending, |r| {
                obj(vec![
                    ("id", s(&r.id)),
                    ("no", text(r.seq.map(|n| format!("#{n}")))),
                    ("tag", s(&r.tag)),
                    ("summary", s(&r.summary)),
                    ("at", s(&r.at)),
                    ("state", state(lamp_label(r.lamp, false, at), super::mark_shade(lamp_mark(r.lamp)), r.lamp.as_str())),
                ])
            }),
        ),
        ("queueEmpty", s(seen.pending_empty())),
        ("queued", len(shell.queue.items.len())),
        ("batch", s(seen.batch_said())),
        ("canSend", b(seen.send_all_ready())),
        ("waits", text(seen.send_waits())),
        ("last", opt(seen.last_batch().as_ref(), last_out)),
        ("noNode", text(seen.no_node())),
        ("detail", opt(detail.as_ref(), detail_out)),
        ("waiting", opt(waiting.as_ref(), detail_out)),
    ])
}
