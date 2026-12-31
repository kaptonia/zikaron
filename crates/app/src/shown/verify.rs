use super::grants::link_say;
use super::words::{first_anchor_say, gap_note, gap_words, human_summary, label_human, lamp_label, lamp_mark, level_key, mismatch_said, row_face, side_face, state_human, state_mark, tone_mark, u3_check_name, unnamed, verdict_human, window_short};
use super::works::anchoring_out;
use super::{b, details, list, marked, obj, opt, s, shade, short, state, text, width, Mark, PillTone, Seen, Val};
use crate::checkx::{Gap, Side, Summary, Tone};
use crate::lang::{fill1, fill2, fill3, t, Key};
use crate::sendx::behind::State;
use crate::task::Done;
use crate::verifyx::{FileSeen, OnChain, Original, Source, Verified};
use zikaron::json::Value;

pub type AuditState = State<crate::checkx::Audit, crate::fault::Fault>;

fn record_named(x: &crate::verifyx::Verified, id: &str) -> String {
    x.records.iter().find(|r| r.id.eq_ignore_ascii_case(id)).and_then(|r| r.name.clone()).filter(|n| !n.trim().is_empty()).unwrap_or_else(|| short(id))
}

fn file_mark(x: &crate::verifyx::Verified, g: &crate::verifyx::GivenFile) -> (Mark, String) {
    use crate::verifyx::FileSeen;
    match &g.seen {
        FileSeen::Reading => (Mark::Busy, t(Key::U3Hashing).to_string()),
        FileSeen::Unread(f) => (Mark::Todo, format!("{} \u{b7} {}", t(Key::OsUnread), f.human())),
        FileSeen::Read { entry: Some(id), .. } => (Mark::Ok, fill1(Key::VerifyFileMatch, &record_named(x, id))),
        FileSeen::Read { entry: None, .. } => (Mark::Bad, t(Key::U4MismatchWorkAbsent).to_string()),
    }
}

fn file_rows(x: &crate::verifyx::Verified, g: &crate::verifyx::GivenFile) -> Vec<(&'static str, Val)> {
    use crate::anchorx::Source;
    use crate::verifyx::FileSeen;
    let kind = match g.source {
        Some(Source::File) => t(Key::SourceBytes),
        Some(Source::Dir) => t(Key::Folder),
        Some(Source::Git) => t(Key::VerifyFileRepo),
        None => "",
    };
    let name = width::file_name(&g.path);
    match &g.seen {
        FileSeen::Reading => vec![(t(Key::VerifyFileGiven), Val::text(name))],
        FileSeen::Unread(f) => vec![(t(Key::VerifyFileGiven), Val::text(format!("{name} \u{b7} {}", f.human())))],
        FileSeen::Read { digest, entry } => vec![
            (t(Key::VerifyFileGiven), Val::text(format!("{name} \u{b7} {kind}"))),
            (t(Key::VerifyFileDigest), Val::mono(digest.clone())),
            (t(Key::VerifyFileRecord), Val::text(entry.as_deref().map(|id| format!("{} \u{b7} {}", record_named(x, id), short(id))).unwrap_or_else(|| t(Key::Nothing).to_string()))),
        ],
    }
}

pub fn kit_said(x: &crate::verifyx::Verified) -> (Mark, String) {
    match &x.kit {
        Some(k) if k.ok => (Mark::Ok, t(Key::U4KitGood).to_string()),
        Some(k) => (Mark::Bad, fill1(Key::U4KitBad, &width::file_name(&k.subject))),
        None => (Mark::Todo, t(Key::U4NotAKit).to_string()),
    }
}

pub fn verified_head(x: &crate::verifyx::Verified) -> (String, Mark) {
    if !x.mismatches.is_empty() {
        (fill1(Key::U4Mismatches, &x.mismatches.len().to_string()), Mark::Bad)
    } else if x.kit.is_some() {
        let (m, s) = kit_said(x);
        (s, m)
    } else {
        (t(Key::U4NoMismatch).to_string(), Mark::Ok)
    }
}

fn source_key(s: &crate::verifyx::Source) -> Key {
    match s {
        Source::Kit(_) => Key::SourceKit,
        Source::Bytes(_) => Key::SourceBytes,
        Source::File(_) => Key::SourceGrantFile,
        Source::Addressed(_) => Key::SourceAddressed,
        Source::Remote(_) => Key::SetPublish,
    }
}

pub fn extract_why(takes: &Option<Result<zikaron_glue::extract::Plan, zikaron_glue::extract::Refused>>) -> Option<&'static str> {
    use zikaron_glue::extract::Refused;
    match takes {
        Some(Ok(p)) if !p.take.is_empty() => None,
        Some(Ok(_)) | Some(Err(Refused::Nothing)) => Some(t(Key::ExtractWhyNone)),
        Some(Err(r @ (Refused::Name(_) | Refused::Clash(_) | Refused::Path(_)))) => Refused::words(r).map(|(zh, en)| match crate::lang::lang() {
            crate::lang::Lang::Zh => zh,
            crate::lang::Lang::En => en,
        }),
        Some(Err(_)) | None => Some(t(Key::ExtractWhyKit)),
    }
}

pub enum Said {
    File(Mark, String),
    Info(String, Mark, String),
    Head(String),
    Note(&'static str),
    Add(crate::kitsindex::AnchoredOn),
}

pub struct RecordRow {
    pub name: String,
    pub sub: String,
    pub mark: Mark,
    pub word: &'static str,
    pub deleted: bool,
    pub notes: Vec<(String, String)>,
}

pub struct RecordRead {
    pub worst: Option<Mark>,
    pub title: String,
    pub remote: Option<String>,
    pub fetched: String,
    pub local: bool,
    pub take_why: Option<&'static str>,
    pub lines: Vec<Said>,
    pub records: Vec<RecordRow>,
    pub details: Vec<(&'static str, Val)>,
}

pub enum Checked {
    Pill { title: &'static str, sub: String, word: &'static str, tone: PillTone },
    Settings(&'static str),
    Note(&'static str),
    Info(String, Mark, String),
    Hop(Mark, String),
}

pub struct Facts {
    pub grantor: String,
    pub window: String,
    pub first: String,
}

pub struct GrantRead {
    pub mark: Mark,
    pub verdict: String,
    pub record: String,
    pub take_why: Option<Option<&'static str>>,
    pub facts: Option<Facts>,
    pub lines: Vec<Checked>,
    pub details: Vec<(String, Val)>,
}

pub struct Supply {
    pub title: String,
    pub open: &'static str,
    pub mark: Mark,
    pub settled: bool,
    pub remote: Option<String>,
    pub misses: Vec<String>,
}

pub enum AuditSaid {
    None,
    Running,
    Failed(String),
    Done { verdict: Option<(&'static str, PillTone)>, label: Option<(String, String, PillTone)>, to: String },
}

pub fn audit_said(state: &AuditState) -> AuditSaid {
    match state {
        State::Unaudited => AuditSaid::None,
        State::Auditing | State::Before(_) | State::Partial(_) => AuditSaid::Running,
        State::Failed(why) => AuditSaid::Failed(format!("{} \u{b7} {}", t(Key::PsNotReadPill), why.human())),
        State::Done(a) => {
            use zikaron::v2::tokens::Label;
            let (words, tone) = grant_pill(crate::checkx::tone(&a.verdict));
            let label_tone = if a.label == Label::Complete.as_str() {
                PillTone::Ok
            } else if a.label == Label::BrokenChain.as_str() {
                PillTone::Bad
            } else {
                PillTone::Warn
            };
            AuditSaid::Done {
                verdict: (!a.verdict.is_empty()).then(|| (t(words), tone)),
                label: (!a.label.is_empty()).then(|| (fill1(Key::U3EntriesCount, &a.entries.to_string()), label_human(&a.label), label_tone)),
                to: fill2(Key::AuditToAt, &a.at.map(crate::when::when).unwrap_or_default(), &a.block.to_string()),
            }
        }
    }
}

fn grant_pill(tone: Tone) -> (Key, PillTone) {
    match tone {
        Tone::Green => (Key::BadgeLive, PillTone::Ok),
        Tone::Red => (Key::OsInvalid, PillTone::Bad),
        Tone::Amber | Tone::Grey => (Key::OsOpen, PillTone::Warn),
    }
}

pub fn supply(x: &crate::checkx::Checked, hop: usize) -> Supply {
    let src = x.found.get(hop).cloned().unwrap_or_default();
    let (said, open, mark) = match &src.from {
        Some((level, _)) => (t(level_key(*level)).to_string(), Key::U3TermsSwap, Mark::Ok),
        None => (t(Key::Nothing).to_string(), Key::ReadNetAdd, Mark::Warn),
    };
    Supply {
        title: fill1(Key::CheckSourceLine, &said),
        open: t(open),
        mark,
        settled: crate::checkx::source_settled(x, hop),
        remote: match (&src.from, src.files) {
            (Some((crate::supplyx::Level::Remote, url)), Some(n)) => Some(fill2(Key::CheckFromAddress, url, &n.to_string())),
            _ => None,
        },
        misses: src.misses.iter().map(|(level, miss)| fill2(Key::CheckMissRow, t(level_key(*level)), miss.human())).collect(),
    }
}

pub struct OtherView {
    pub who: String,
    pub entries: usize,
    pub timeline: Vec<crate::ledgerx::Row>,
    pub grants: Vec<crate::grantx::Row>,
    pub dil: Option<crate::diligx::Read>,
    pub state: AuditState,
    pub seen: Option<crate::readerx::Audited>,
}

impl OtherView {
    pub fn done(&self) -> Option<&crate::checkx::Audit> {
        match &self.state {
            State::Done(a) => Some(a),
            _ => None,
        }
    }

    pub fn audit(&self) -> Option<&crate::checkx::Audit> {
        match &self.state {
            State::Done(a) | State::Partial(a) => Some(a),
            _ => None,
        }
    }
}

pub type OtherFace = (crate::ledgerx::Row, &'static str, String, bool);

pub fn other_face(v: &OtherView, id: &str, chain_now: Option<u64>) -> Option<OtherFace> {
    let reading = crate::retractx::read(&v.timeline);
    v.timeline.iter().find(|r| r.id.eq_ignore_ascii_case(id)).map(|r| {
        let (tag, summary, struck) = row_face(&v.timeline, &reading, r, chain_now);
        (r.clone(), tag, summary, struck)
    })
}

pub struct OtherRow {
    pub id: String,
    pub seq: u64,
    pub tag: &'static str,
    pub summary: String,
    pub struck: bool,
    pub read: Option<(crate::ledgerx::Lamp, String)>,
}

pub struct OtherGrant {
    pub name: String,
    pub first: String,
    pub span: String,
    pub link: Option<String>,
    pub undecided: Option<String>,
}

pub struct Overview {
    pub mark: Mark,
    pub audit: String,
    pub sub: String,
    pub works: String,
    pub grants: String,
    pub last: String,
    pub unobtained: bool,
    pub sources: Vec<(Mark, String)>,
    pub missed: Vec<(String, &'static str)>,
    pub double: Option<(Mark, String)>,
    pub rows: Vec<OtherGrant>,
    pub details: Vec<(&'static str, Val)>,
}

pub fn newest_first(rows: &[crate::ledgerx::Row]) -> Vec<crate::ledgerx::Row> {
    let mut out = rows.to_vec();
    out.sort_by(|a, b| (b.pos(), &a.id).cmp(&(a.pos(), &b.id)));
    out
}

pub fn others_head(rows: &[crate::ledgerx::Row]) -> Option<String> {
    rows.iter().max_by_key(|r| r.pos()).map(|r| r.id.clone())
}

pub fn others_last(rows: &[crate::ledgerx::Row], anchored: impl Fn(&crate::ledgerx::Row) -> bool) -> Option<u64> {
    rows.iter().filter(|r| anchored(r)).max_by_key(|r| r.pos()).map(|r| r.seq)
}

impl Seen<'_> {
    pub fn record_read(&self, x: &Verified) -> RecordRead {
        let remote = match &x.source {
            Source::Remote(b) => Some(b.as_str().to_string()),
            _ => None,
        };
        let fetched = remote.as_ref().map(|b| fill2(Key::CheckFromAddress, b, &x.kit.as_ref().map(|k| k.entries + k.files + k.proofs + 1).unwrap_or(0).to_string())).unwrap_or_default();
        let kit = kit_said(x);
        let review = match &x.review {
            Ok(_) => (Mark::Ok, String::new()),
            Err(_) if x.not_added.is_some() => (Mark::Warn, t(Key::VerifyNotAdded).to_string()),
            Err(_) if crate::verifyx::needs_ledger(&x.records, &x.on_chain) => (Mark::Todo, t(Key::VerifyNeedsLedger).to_string()),
            Err(_) => (Mark::Todo, t(Key::U4AnchorsUnread).to_string()),
        };
        let (title, title_mark) = verified_head(x);
        let worst = [title_mark, review.0].into_iter().filter(|m| *m != Mark::Todo).max_by_key(|m| match m {
            Mark::Bad => 2,
            Mark::Warn => 1,
            _ => 0,
        });
        let mut lines = Vec::new();
        if let Some(g) = &x.file {
            let (m, said) = file_mark(x, g);
            lines.push(Said::File(m, said));
        }
        if !x.mismatches.is_empty() && kit.0 == Mark::Bad {
            lines.push(Said::Info(t(Key::PageKit).to_string(), kit.0, kit.1.clone()));
        }
        if review.0 != Mark::Ok {
            lines.push(Said::Info(t(Key::NavAnchoring).to_string(), review.0, review.1.clone()));
        }
        if let Some(g) = &x.grant {
            match (&g.package, g.verdict.as_deref()) {
                (Err((token, _)), _) => lines.push(Said::Info(t(Key::PageCheck).to_string(), Mark::Bad, token.to_string())),
                (Ok(()), verdict) => {
                    let (m, words) = match crate::checkx::tone(verdict.unwrap_or_default()) {
                        _ if g.undecided => (Mark::Warn, t(Key::CheckUndecided)),
                        Tone::Green => (Mark::Ok, t(Key::BadgeLive)),
                        Tone::Red => (Mark::Bad, t(Key::OsInvalid)),
                        Tone::Amber | Tone::Grey => (Mark::Warn, t(Key::OsOpen)),
                    };
                    let said = if g.failed.is_empty() { words.to_string() } else { format!("{words} \u{b7} {}", g.failed.join(" ")) };
                    lines.push(Said::Info(t(Key::PageCheck).to_string(), m, said));
                    let several = g.lights.len() > 1;
                    for (i, hop) in g.lights.iter().enumerate() {
                        if several {
                            lines.push(Said::Head(fill1(Key::CheckHop, &(i + 1).to_string())));
                        }
                        for (tok, state) in hop {
                            let gap = crate::checkx::notices_gap(&g.notes, i, tok, state).map(|x| gap_words(&x)).unwrap_or_default();
                            lines.push(Said::Info(t(u3_check_name(tok)).to_string(), state_mark(state), gap));
                        }
                    }
                    if g.behind {
                        lines.push(Said::Note(t(Key::LedgerBehindBook)));
                    }
                    if g.undecided {
                        lines.push(Said::Note(t(Key::VerifyGrantAuditThere)));
                    }
                    let (m, files) = if g.delivers { (Mark::Ok, t(Key::GrantFilesMatch)) } else { (Mark::Todo, t(Key::GrantNoOriginal)) };
                    lines.push(Said::Info(t(Key::GrantFilesRow).to_string(), m, files.to_string()));
                }
            }
        }
        if !x.mismatches.is_empty() {
            lines.push(Said::Note(t(Key::U4MismatchNext)));
        }
        if let Some(at) = &x.not_added {
            lines.push(Said::Add(at.clone()));
        }
        lines.extend(x.missed.iter().map(|m| Said::Info(m.name.clone(), Mark::Warn, t(m.key()).to_string())));
        let records = x
            .records
            .iter()
            .map(|r| {
                let (word, m) = match r.chain {
                    OnChain::Anchored { .. } => (t(Key::LampAnchored), Mark::Ok),
                    OnChain::NotAnchored => (t(Key::V2StateLanded), Mark::Warn),
                    OnChain::Unread => (t(Key::U4ChainUnread), Mark::Todo),
                    OnChain::NeedsLedger => (t(Key::VerifyNeedsLedger), Mark::Todo),
                };
                let (sub, m) = match r.original {
                    Original::Match => (String::new(), m),
                    Original::Mismatch => (format!("{} {}", t(Key::U4RecordOriginal), t(Key::U4OriginalMismatch)), Mark::Bad),
                    Original::Missing => (format!("{} {}", t(Key::U4RecordOriginal), t(Key::U4OriginalMissing)), m),
                };
                let hit = matches!(x.file.as_ref().map(|g| &g.seen), Some(FileSeen::Read { entry: Some(id), .. }) if id.eq_ignore_ascii_case(&r.id));
                let sub = match (hit, sub.is_empty()) {
                    (false, _) => sub,
                    (true, true) => t(Key::VerifyFileHit).to_string(),
                    (true, false) => format!("{} \u{b7} {sub}", t(Key::VerifyFileHit)),
                };
                let name = r.name.clone().filter(|n| !n.trim().is_empty()).unwrap_or_else(|| unnamed(Some(&r.content)));
                let notes = r.notes.iter().map(|n| (n.note.clone(), format!("{} \u{b7} #{}", t(Key::KindAnnotation), n.seq))).collect();
                match &r.deleted {
                    Some(d) => {
                        let by = fill1(Key::U4DeletedBy, &d.seq.to_string());
                        let sub = if sub.is_empty() { by } else { format!("{by} \u{b7} {sub}") };
                        RecordRow { name, sub, mark: Mark::Todo, word: t(Key::V2Deleted), deleted: true, notes }
                    }
                    None => RecordRow { name, sub, mark: m, word, deleted: false, notes },
                }
            })
            .collect();
        RecordRead {
            worst,
            title,
            fetched,
            local: matches!(x.source, Source::Kit(_) | Source::File(_) | Source::Addressed(_)),
            take_why: extract_why(&x.takes),
            lines,
            records,
            details: self.record_details(x, remote.is_some(), &kit.1, &review.1),
            remote,
        }
    }

    fn record_details(&self, x: &Verified, remote: bool, kit: &str, review: &str) -> Vec<(&'static str, Val)> {
        let what = if remote { x.path.clone() } else { format!("{} \u{b7} {}", width::file_name(&x.path), t(source_key(&x.source))) };
        let what = if remote { Val::mono(what) } else { Val::text(what) };
        let mut rows: Vec<(&'static str, Val)> = vec![(t(Key::U4Source), what), (t(Key::LedgerEntries), Val::figure(x.entries.to_string())), (t(Key::U4Rejected), Val::figure(x.rejected.len().to_string()))];
        rows.push((t(Key::PageKit), Val::text(kit.to_string())));
        if x.review.is_err() {
            rows.push((t(Key::NavAnchoring), Val::text(review.to_string())));
        }
        if x.review.is_ok() && !x.read.is_empty() {
            rows.push((t(Key::NetsRead), Val::text(x.read.iter().map(|c| self.chain_label(*c)).collect::<Vec<_>>().join(t(Key::ListJoin)))));
        }
        if x.review.is_ok() && !x.basis.is_empty() {
            let lines = x.basis.iter().map(|b| format!("{} \u{b7} {} \u{b7} {}\u{2013}{}", self.chain_label(b.chain), b.registries.join(" "), b.from_block, b.to_block)).collect::<Vec<_>>().join("\n");
            rows.push((t(Key::BasisRead), Val::mono(lines)));
        }
        let notices = x.grant.iter().flat_map(|g| g.notes.per.iter().flatten()).map(crate::noticex::basis_line).collect::<Vec<_>>();
        if !notices.is_empty() {
            rows.push((t(Key::NoticesBasis), Val::mono(notices.join("\n"))));
        }
        let hashes = x.records.iter().map(|r| r.id.clone()).collect::<Vec<_>>().join("\n");
        if !hashes.is_empty() {
            rows.push((t(Key::DetailPick), Val::mono(hashes)));
        }
        if let Some(g) = &x.file {
            rows.extend(file_rows(x, g));
        }
        if let Some(k) = &x.kit {
            rows.push((t(Key::KitId), Val::mono(k.kit_id.clone())));
            if !k.verdict.is_empty() {
                rows.push((t(Key::U3Verdict), Val::text(fill1(Key::U4KitBad, &width::file_name(&k.subject)))));
            }
        }
        let firsts: Vec<(String, &crate::auditx::FirstAnchor, Option<u64>)> = x
            .records
            .iter()
            .filter_map(|r| {
                let at = match r.chain {
                    crate::verifyx::OnChain::Anchored { first_at } => Some(first_at),
                    _ => None,
                };
                r.first.as_ref().map(|f| (r.name.clone().filter(|n| !n.trim().is_empty()).unwrap_or_else(|| unnamed(Some(&r.content))), f, at))
            })
            .collect();
        let mut chains: Vec<String> = firsts.iter().map(|(_, f, _)| f.chain_id.to_string()).collect();
        chains.dedup();
        let contracts = |revocation: bool| -> Vec<String> {
            let mut at: Vec<String> = firsts.iter().filter_map(|(_, f, _)| f.registry.clone().filter(|r| crate::auditx::revocation_contract(&self.shell.settings.sites(f.chain_id), r) == revocation)).collect();
            at.sort();
            at.dedup();
            at
        };
        if !chains.is_empty() {
            rows.push((t(Key::BasisChain), Val::figure(chains.join("\n"))));
        }
        for (revocation, name) in [(false, Key::SetRegistry), (true, Key::SetRevocation)] {
            let at = contracts(revocation);
            if !at.is_empty() {
                rows.push((t(name), Val::mono(at.join("\n"))));
            }
        }
        if !firsts.is_empty() {
            let placed = firsts
                .iter()
                .map(|(n, f, at)| match at {
                    Some(at) => format!("{n} \u{b7} {} \u{b7} {} \u{b7} {}", crate::when::when(*at), f.block_number, f.tx),
                    None => format!("{n} \u{b7} {} \u{b7} {}", f.block_number, f.tx),
                })
                .collect::<Vec<_>>()
                .join("\n");
            rows.push((t(Key::FirstAnchorWhere), Val::mono(placed)));
        }
        let said: Vec<String> = crate::verifyx::mismatch_list(x.kit.as_ref(), &x.rejected, &x.review, x.work_found, x.file.as_ref()).iter().map(mismatch_said).collect();
        if !said.is_empty() {
            rows.push((t(Key::DeliveryMismatch), Val::text(said.join("\n"))));
        }
        match &x.filed {
            Some(Ok(p)) => rows.push((t(Key::VerifyResultFile), Val::mono(p.clone()))),
            Some(Err(e)) => rows.push((t(Key::VerifyResultFile), Val::mono(e.clone()))),
            None => {}
        }
        rows
    }

    pub fn window_days(&self, w: Option<(u64, u64)>) -> String {
        super::words::window_long(w, crate::when::zone())
    }

    pub fn record_name_of(&self, work: &str, read: Option<&str>) -> String {
        let read = read.map(str::to_string).filter(|n| !n.trim().is_empty());
        let mine = read.or_else(|| self.shell.rows.as_ref().and_then(|(rows, _)| {
            rows.iter()
                .filter(|r| r.kind == zikaron_glue::book::Kind::History)
                .find(|r| r.work.as_deref().map(|w| w.eq_ignore_ascii_case(work)).unwrap_or(false))
                .and_then(|r| r.facts.record_name())
        }));
        let noted = || {
            let held = self.shell.held.as_ref()?.iter().find(|h| h.work.eq_ignore_ascii_case(work))?;
            let g = crate::lastread::grant_form(&held.id);
            self.shell.settings.grant_notes.iter().find(|(x, n)| *x == g && !n.trim().is_empty()).map(|(_, n)| n.clone())
        };
        mine.or_else(noted)
            .or_else(|| {
                self.shell.cards.as_ref().and_then(|(cards, _)| cards.iter().find(|c| c.work.eq_ignore_ascii_case(work)).and_then(|c| c.record_name.clone()))
            })
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| unnamed(Some(work)))
    }

    pub fn grant_read(&self, x: &crate::checkx::Checked) -> GrantRead {
        let grant_tone = crate::checkx::tone(&x.judged.verdict);
        let (mark, verdict) = match crate::checkx::summary(x) {
            Summary::AllMatch => (Mark::Ok, t(Key::U4NoMismatch).to_string()),
            Summary::Mismatched(n) => (Mark::Bad, fill1(Key::OsMismatchN, &n.to_string())),
            Summary::Incomplete => (Mark::Warn, t(Key::OsIncomplete).to_string()),
            Summary::Undecided => (Mark::Warn, t(Key::CheckUndecided).to_string()),
        };
        let mut gaps: Vec<Gap> = Vec::new();
        for (i, h) in x.judged.hops.iter().enumerate() {
            for (tok, state) in &h.lights {
                if let Some(g) = crate::checkx::gap(&x, i, tok, state) {
                    if !gaps.iter().any(|y| std::mem::discriminant(y) == std::mem::discriminant(&g)) {
                        gaps.push(g);
                    }
                }
            }
        }
        let last = x.judged.hops.last();
        let undecided_last = x.undecided.iter().any(|(i, _)| *i + 1 == x.judged.hops.len());
        let mut lines = Vec::new();
        if grant_tone != Tone::Green {
            let (word, tone) = grant_pill(grant_tone);
            lines.push(Checked::Pill { title: t(Key::KindGrant), sub: verdict_human(&x.judged.verdict).to_string(), word: t(word), tone });
        }
        for (side, name) in [(&x.file, Key::U3File), (&x.terms, Key::OsTerms)] {
            if !matches!(side, Side::NotGiven) {
                let (_, p, tone) = side_face(side);
                let sub = match side {
                    Side::Refused(f) => f.human().to_string(),
                    _ => side_face(side).0.unwrap_or_default(),
                };
                lines.push(Checked::Pill { title: t(name), sub, word: t(p), tone });
            }
        }
        lines.extend(gaps.iter().map(|g| if *g == Gap::NoNode { Checked::Settings(t(gap_note(g))) } else { Checked::Note(t(gap_note(g))) }));
        lines.extend(x.missed.iter().map(|m| Checked::Info(m.name.clone(), Mark::Warn, t(m.key()).to_string())));
        lines.extend(x.refused.iter().map(|r| Checked::Info(width::file_name(&r.file), Mark::Warn, r.human())));
        let several = x.judged.hops.len() > 1;
        for (i, h) in x.judged.hops.iter().enumerate() {
            if several {
                lines.push(Checked::Hop(tone_mark(crate::checkx::tone(&h.verdict)), fill3(Key::U3HopHead, &(i + 1).to_string(), &self.issuer_name(&h.author), verdict_human(&h.verdict))));
            }
            for (tok, state) in &h.lights {
                let gap = crate::checkx::gap(x, i, tok, state).map(|g| gap_words(&g)).unwrap_or_default();
                lines.push(Checked::Info(t(u3_check_name(tok)).to_string(), state_mark(state), gap));
            }
        }
        if let (true, Some(ch)) = (several, x.judged.chain.as_ref()) {
            for (k, l) in ch.links.iter().enumerate() {
                let m = match l {
                    Some(true) => Mark::Ok,
                    Some(false) => Mark::Bad,
                    None => Mark::Todo,
                };
                lines.push(Checked::Info(fill2(Key::U3LinkRow, &(k + 1).to_string(), &(k + 2).to_string()), m, String::new()));
            }
        }
        GrantRead {
            mark,
            verdict,
            record: last.map(|h| self.record_name_of(&h.work, x.record.as_deref())).unwrap_or_default(),
            take_why: x.takes.as_ref().map(|(_, plan)| extract_why(plan)),
            facts: last.map(|h| Facts {
                grantor: short(&h.author),
                window: self.window_days(h.window),
                first: if undecided_last { t(Key::FirstAnchorNotRead).to_string() } else { first_anchor_say(h.anchored_at) },
            }),
            lines,
            details: check_details(x),
        }
    }

    pub fn other(&self) -> Option<OtherView> {
        let (mut v, key) = if self.shell.settings.role == crate::roles::Role::Grantee {
            let x = self.shell.diligence.clone()?;
            let key = x.audit_key;
            (OtherView { who: x.who.clone(), entries: x.entries, timeline: x.timeline.clone(), grants: x.grants.clone(), dil: Some(x), state: State::Unaudited, seen: None }, key)
        } else {
            match self.shell.book.clone() {
                Some(Done::Book { who, entries, timeline, grants, audit_key, .. }) => (OtherView { who, entries, timeline, grants, dil: None, state: State::Unaudited, seen: None }, audit_key),
                _ => return None,
            }
        };
        v.state = self.shell.audits.state(&key);
        v.seen = v.audit().and_then(|a| crate::readerx::Audited::of_value(&a.value));
        Some(v)
    }

    pub fn other_rows(&self, v: &OtherView) -> Vec<OtherRow> {
        let chain_now = self.shell.chain_now();
        let timeline = newest_first(&v.timeline);
        let reading = crate::retractx::read(&timeline);
        timeline
            .iter()
            .map(|row| {
                let (tag, summary, struck) = row_face(&timeline, &reading, row, chain_now);
                let read = v.seen.as_ref().and_then(|s| s.row(&row.id)).map(|(lamp, at)| (lamp, first_anchor_say(at)));
                OtherRow { id: row.id.clone(), seq: row.seq, tag, summary, struck, read }
            })
            .collect()
    }

    pub fn overview(&self, v: &OtherView) -> Overview {
        let chain_now = self.shell.chain_now();
        let supply = match (v.dil.is_some(), self.shell.book.as_ref(), v.dil.as_ref()) {
            (false, Some(Done::Book { from, files, misses, .. }), _) => Some((from.clone(), *files, misses.clone())),
            (true, _, Some(x)) => Some((x.from.clone(), x.files, x.misses.clone())),
            _ => None,
        };
        let unobtained = matches!(supply, Some((None, _, _)));
        let deleted = crate::retractx::read(&v.timeline);
        let works = v.timeline.iter().filter(|r| r.kind == zikaron_glue::book::Kind::History && !deleted.is_deleted(&r.id)).count();
        let last = v.seen.as_ref().and_then(|s| others_last(&v.timeline, |r| s.row(&r.id).is_some_and(|(l, _)| l == crate::ledgerx::Lamp::Anchored)));
        let (audit, mark) = match (v.done(), v.entries) {
            (Some(_), 0) => (t(Key::OnlyAnchors).to_string(), Mark::Todo),
            (Some(a), _) => (label_human(&a.label), if a.label == zikaron::v2::tokens::Label::Complete.as_str() { Mark::Ok } else { Mark::Warn }),
            (None, 0) => (t(Key::NotObtained).to_string(), Mark::Todo),
            (None, _) => (t(Key::AuditNone).to_string(), Mark::Todo),
        };
        let count = |n: usize| if unobtained { t(Key::NotObtained).to_string() } else { n.to_string() };
        let source = match &supply {
            Some((Some((level, place)), files, _)) => Some(match (level, files) {
                (crate::supplyx::Level::Remote, Some(n)) => (Mark::Ok, format!("{} \u{b7} {}", t(level_key(*level)), fill2(Key::CheckFromAddress, &width::file_name(place), &n.to_string()))),
                _ => (Mark::Ok, t(level_key(*level)).to_string()),
            }),
            Some((None, _, _)) => Some((Mark::Warn, t(Key::NotObtained).to_string())),
            None => None,
        };
        let mut sources = Vec::new();
        if let Some((_, _, misses)) = supply.as_ref().filter(|(_, _, m)| unobtained || !m.is_empty()) {
            sources.extend(source.as_ref().map(|(m, whence)| (*m, fill1(Key::CheckSourceLine, whence))));
            sources.extend(misses.iter().map(|(level, miss)| (Mark::Warn, fill2(Key::CheckMissRow, t(level_key(*level)), miss.human()))));
        }
        let double = v.seen.as_ref().and_then(|s| s.diligence.as_ref()).map(|x| {
            if x.work.is_empty() {
                (Mark::Todo, t(Key::DoubleSaleNoWork).to_string())
            } else if !x.window {
                (Mark::Todo, t(Key::DoubleSaleNoWindow).to_string())
            } else if x.clash > 0 {
                (Mark::Bad, fill1(Key::DoubleSaleRed, &x.clash.to_string()))
            } else if x.undecided > 0 {
                (Mark::Warn, fill1(Key::DoubleSaleUndecided, &x.undecided.to_string()))
            } else {
                (Mark::Ok, t(Key::DoubleSaleGreen).to_string())
            }
        });
        let name_of = |work: &str| {
            v.timeline
                .iter()
                .find(|r| r.kind == zikaron_glue::book::Kind::History && r.work.as_deref().map(|w| w.eq_ignore_ascii_case(work)).unwrap_or(false))
                .map(|x| human_summary(x, chain_now))
                .unwrap_or_else(|| unnamed(Some(work)))
        };
        let rows = v
            .grants
            .iter()
            .map(|g| OtherGrant {
                name: name_of(&g.work),
                first: first_anchor_say(v.seen.as_ref().and_then(|s| s.row(&g.id)).and_then(|(_, t)| t)),
                span: window_short(g.window, chain_now, crate::when::zone()),
                link: link_say(&v.grants, g),
                undecided: v.seen.as_ref().and_then(|s| s.grant(&g.id)).and_then(|(_, u)| u).map(|u| fill1(Key::WithdrawalUndecided, &crate::grantx::Undecided::words(&u))),
            })
            .collect();
        let mut kv: Vec<(&'static str, Val)> = vec![(t(Key::EntryAuthor), Val::mono(v.who.clone()))];
        if let Some(h) = others_head(&v.timeline) {
            kv.push((t(Key::AuHead), Val::mono(h)));
        }
        if let Some((_, said)) = &source {
            kv.push((t(Key::LedgerSources), Val::text(said.clone())));
        }
        if let Some(a) = v.done() {
            kv.push((t(Key::AuditLabel), Val::figure(a.label.clone())));
        }
        if let Some(x) = v.seen.as_ref().and_then(|s| s.diligence.as_ref()) {
            kv.push((t(Key::Lineage), if x.lineage.is_empty() { Val::text(t(Key::None_)) } else { Val::mono(x.lineage.join(" \u{2192} ")) }));
            if !x.successions.is_empty() {
                kv.push((t(Key::TagHandover), Val::mono(x.successions.iter().map(|(seq, kind, to)| format!("#{seq} \u{b7} {kind} \u{b7} {to}")).collect::<Vec<_>>().join("\n"))));
            }
        }
        Overview {
            mark,
            audit,
            sub: match v.audit() {
                Some(a) => format!("{} \u{b7} {}", short(&v.who), fill1(Key::U3EntriesCount, &a.entries.to_string())),
                None => short(&v.who),
            },
            works: count(works),
            grants: count(v.grants.len()),
            last: match (v.seen.as_ref().map(|s| s.latest.map(crate::when::day)), last) {
                (None, _) => t(Key::AuditNone).to_string(),
                (Some(Some(d)), Some(s)) => format!("{d} \u{b7} #{s}"),
                (Some(Some(d)), None) => d,
                (Some(None), Some(s)) => format!("#{s}"),
                (Some(None), None) => t(Key::None_).to_string(),
            },
            unobtained,
            sources,
            missed: v.seen.iter().flat_map(|s| s.missed.iter()).map(|m| (m.name.clone(), t(m.key()))).collect(),
            double,
            rows,
            details: kv,
        }
    }
}

fn check_details(x: &crate::checkx::Checked) -> Vec<(String, Val)> {
    let several = x.judged.hops.len() > 1;
    let mut rows: Vec<(String, Val)> = Vec::new();
    if let Some(h) = x.judged.hops.last() {
        rows.push((t(Key::OsGrantor).to_string(), Val::mono(h.author.clone())));
        rows.push((t(Key::U3ToWhom).to_string(), Val::mono(h.grantee.clone())));
        rows.push((t(Key::OsWork).to_string(), Val::mono(h.work.clone())));
    }
    rows.push((t(Key::U3Verdict).to_string(), Val::text(verdict_human(&x.judged.verdict).to_string())));
    if let Ok(b) = &x.basis {
        rows.push((t(Key::BasisRead).to_string(), Val::mono(format!("{} \u{b7} {} \u{b7} {}\u{2013}{}", b.chain, b.registry, b.from_block, b.to_block))));
    }
    for (i, n) in x.notes.per.iter().enumerate() {
        if let Some(n) = n {
            let label = if several { format!("{} \u{b7} {}", fill1(Key::CheckHop, &(i + 1).to_string()), t(Key::NoticesBasis)) } else { t(Key::NoticesBasis).to_string() };
            rows.push((label, Val::mono(crate::noticex::basis_line(n))));
        }
    }
    if !x.refused.is_empty() {
        rows.push((t(Key::RefusedFiles).to_string(), Val::text(x.refused.iter().map(|r| format!("{} \u{b7} {}", width::file_name(&r.file), r.human())).collect::<Vec<_>>().join("\n"))));
    }
    for (side, name) in [(&x.file, Key::U3File), (&x.terms, Key::OsTerms)] {
        if let crate::checkx::Side::Refused(f) = side {
            rows.push((t(name).to_string(), Val::mono(f.shown())));
        }
    }
    rows.push((t(Key::EquivalentVerb).to_string(), Val::mono(x.verb().to_string())));
    for (i, h) in x.judged.hops.iter().enumerate() {
        for (tok, state) in &h.lights {
            let name = t(u3_check_name(tok));
            let label = if several { format!("{} \u{b7} {name}", fill1(Key::CheckHop, &(i + 1).to_string())) } else { name.to_string() };
            rows.push((label, Val::text(state_human(state).to_string())));
        }
    }
    if let Some(ch) = x.judged.chain.as_ref() {
        let at = ch.failing_index.map(|i| fill1(Key::CheckHop, &(i + 1).to_string()));
        rows.push((t(Key::U3Hops).to_string(), Val::text([Some(verdict_human(&ch.verdict).to_string()), at].into_iter().flatten().collect::<Vec<_>>().join(" \u{b7} "))));
    }
    for (title, side) in [(Key::U3File, &x.file), (Key::OsTerms, &x.terms)] {
        if let crate::checkx::Side::Compared(d) = side {
            rows.push((t(title).to_string(), Val::mono(format!("{} \u{b7} {} \u{b7} {}", d.bytes, d.got_hex(), d.want_hex()))));
        }
    }
    rows
}

fn audit_out(a: &AuditSaid) -> Value {
    match a {
        AuditSaid::None => obj(vec![("kind", s("none")), ("said", s(t(Key::AuditNone)))]),
        AuditSaid::Running => obj(vec![("kind", s("running")), ("said", s(t(Key::AuditRunning)))]),
        AuditSaid::Failed(why) => obj(vec![("kind", s("failed")), ("said", s(why))]),
        AuditSaid::Done { verdict, label, to } => obj(vec![
            ("kind", s("done")),
            ("verdict", opt(verdict.as_ref(), |(w, tone)| state(*w, shade(*tone), "verdict"))),
            ("ledger", opt(label.as_ref(), |(n, w, tone)| obj(vec![("entries", s(n)), ("state", state(w, shade(*tone), "ledger"))]))),
            ("to", s(to)),
        ]),
    }
}

pub fn record_out(seen: &Seen<'_>, x: &Verified) -> Value {
    let r = seen.record_read(x);
    obj(vec![
        ("path", s(&x.path)),
        ("state", state(&r.title, r.worst.map_or("grey", super::mark_shade), r.worst.map_or("open", Mark::as_str))),
        ("remote", text(r.remote.as_ref())),
        ("fetched", s(&r.fetched)),
        ("extract", b(r.local && r.take_why.is_none())),
        ("extractWhy", text(r.local.then_some(r.take_why).flatten())),
        (
            "lines",
            list(&r.lines, |l| match l {
                Said::File(m, said) => obj(vec![("title", s(t(Key::U3File))), ("state", marked(*m, said))]),
                Said::Info(title, m, said) => obj(vec![("title", s(title)), ("state", marked(*m, said))]),
                Said::Head(title) => obj(vec![("title", s(title))]),
                Said::Note(x) => obj(vec![("note", s(*x))]),
                Said::Add(at) => obj(vec![("title", s(seen.chain_label(at.chain_id))), ("note", s(t(Key::VerifyAuthorSays))), ("add", obj(vec![("chain", super::n(at.chain_id)), ("registry", s(&at.registry)), ("fromBlock", super::n(at.from_block))]))]),
            }),
        ),
        (
            "records",
            list(&r.records, |x| obj(vec![("name", s(&x.name)), ("sub", s(&x.sub)), ("state", marked(x.mark, x.word)), ("gone", b(x.deleted)), ("notes", list(&x.notes, |(a, c)| obj(vec![("note", s(a)), ("said", s(c))])))])),
        ),
        ("details", details(&r.details)),
    ])
}

pub fn check_out(seen: &Seen<'_>, x: &crate::checkx::Checked) -> Value {
    let state_of = seen.shell.audits.state(&x.audit_key);
    let x = crate::checkx::as_shown(x, &state_of);
    let r = seen.grant_read(&x);
    obj(vec![
        ("state", marked(r.mark, &r.verdict)),
        ("record", s(&r.record)),
        ("extract", b(r.take_why == Some(None))),
        ("extractWhy", text(r.take_why.flatten())),
        ("facts", opt(r.facts.as_ref(), |f| obj(vec![("grantor", s(&f.grantor)), ("span", s(&f.window)), ("first", s(&f.first))]))),
        (
            "lines",
            list(&r.lines, |l| match l {
                Checked::Pill { title, sub, word, tone } => obj(vec![("title", s(*title)), ("sub", s(sub)), ("state", state(*word, shade(*tone), "pill"))]),
                Checked::Settings(x) => obj(vec![("note", s(*x)), ("go", s("network"))]),
                Checked::Note(x) => obj(vec![("note", s(*x))]),
                Checked::Info(title, m, said) => obj(vec![("title", s(title)), ("state", marked(*m, said))]),
                Checked::Hop(m, head) => obj(vec![("hop", s(head)), ("state", marked(*m, ""))]),
            }),
        ),
        ("audit", audit_out(&audit_said(&state_of))),
        (
            "sources",
            list(0..x.judged.hops.len(), |i| {
                let y = supply(&x, i);
                obj(vec![("title", s(&y.title)), ("state", marked(y.mark, "")), ("open", text((!y.settled).then_some(y.open))), ("remote", text(y.remote.as_ref())), ("misses", list(&y.misses, s))])
            }),
        ),
        ("details", details(&r.details)),
    ])
}

pub fn other_out(seen: &Seen<'_>, v: &OtherView, open: &str) -> Value {
    let o = seen.overview(v);
    let face = other_face(v, open, seen.shell.chain_now());
    obj(vec![
        ("who", s(&v.who)),
        ("state", marked(o.mark, &o.audit)),
        ("sub", s(&o.sub)),
        ("works", s(&o.works)),
        ("grants", s(&o.grants)),
        ("last", s(&o.last)),
        ("unobtained", b(o.unobtained)),
        ("sources", list(&o.sources, |(m, w)| marked(*m, w))),
        ("missed", list(&o.missed, |(name, w)| obj(vec![("name", s(name)), ("said", s(*w))]))),
        ("audit", audit_out(&audit_said(&v.state))),
        ("double", opt(o.double.as_ref(), |(m, w)| marked(*m, w))),
        (
            "grantRows",
            list(&o.rows, |g| obj(vec![("name", s(&g.name)), ("first", s(&g.first)), ("span", s(&g.span)), ("link", text(g.link.as_ref())), ("undecided", text(g.undecided.as_ref()))])),
        ),
        (
            "rows",
            list(seen.other_rows(v), |r| {
                obj(vec![
                    ("id", s(&r.id)),
                    ("no", s(format!("#{}", r.seq))),
                    ("tag", s(r.tag)),
                    ("summary", s(&r.summary)),
                    ("gone", b(r.struck)),
                    ("first", text(r.read.as_ref().map(|(_, at)| at))),
                    ("state", opt(r.read.as_ref(), |(l, _)| state(lamp_label(*l, false, None), super::mark_shade(lamp_mark(*l)), l.as_str()))),
                ])
            }),
        ),
        (
            "detail",
            opt(face.as_ref(), |(row, tag, summary, struck)| {
                let read = v.seen.as_ref().and_then(|x| x.row(&row.id));
                obj(vec![
                    ("id", s(&row.id)),
                    ("title", s(summary)),
                    ("sub", s(format!("#{} \u{b7} {tag}", row.seq))),
                    ("gone", b(*struck)),
                    ("anchoring", opt(read, |(l, at)| anchoring_out(&super::works::anchoring(l, at, at, None)))),
                    ("author", s(&v.who)),
                ])
            }),
        ),
        ("details", details(&o.details)),
    ])
}

pub struct View<'a> {
    pub open: &'a str,
}

pub fn out(shell: &crate::shell::Shell, v: &View<'_>) -> Value {
    let seen = super::seen(shell);
    let failed = |k: crate::task::Kind| shell.failed.get(&k).map(super::words::fault_out);
    let busy = |k: crate::task::Kind| b(shell.tasks.in_flight(k));
    use crate::task::Kind as K;
    let reader = if shell.settings.role == crate::roles::Role::Grantee { K::Diligence } else { K::Book };
    obj(vec![
        ("checking", busy(K::Check)),
        ("checkFailed", opt(failed(K::Check), |v| v)),
        ("check", opt(shell.checked.as_ref(), |x| check_out(&seen, x))),
        ("verifying", busy(K::Verify)),
        ("verifyFailed", opt(failed(K::Verify), |v| v)),
        ("record", opt(shell.verified.as_ref(), |x| record_out(&seen, x))),
        ("reading", busy(reader)),
        ("readFailed", opt(failed(reader), |v| v)),
        ("addresses", list(&shell.settings.book, s)),
        ("other", opt(seen.other().as_ref(), |x| other_out(&seen, x, v.open))),
    ])
}

#[cfg(test)]
mod extract_why_tests {
    use super::*;
    use zikaron_glue::extract::{words, Refused};

    #[test]
    fn a_package_that_passed_is_not_said_to_have_failed() {
        let why = |r: Refused| extract_why(&Some(Err(r)));
        let said = |w: (&'static str, &'static str)| [Some(w.0), Some(w.1)];
        assert!(said(words::NAME).contains(&why(Refused::Name(vec!["a:b".into()]))));
        assert!(said(words::CLASH).contains(&why(Refused::Clash(vec!["data".into()]))));
        assert!(said(words::PATH).contains(&why(Refused::Path("A".into()))));
        for failed in [why(Refused::Kit { verdict: "E_KIT_FILE".into(), subject: None }), extract_why(&None)] {
            assert!(failed.is_some() && ![words::NAME, words::CLASH, words::PATH].into_iter().any(|w| said(w).contains(&failed)));
        }
    }
}

#[cfg(test)]
pub(crate) mod two_law_tests {
    use zikaron_glue::book::Law;

    pub(crate) fn row(law: Law, seq: u64, id: &str) -> crate::ledgerx::Row {
        crate::ledgerx::Row {
            law,
            seq,
            kind: zikaron_glue::book::Kind::History,
            id: id.to_string(),
            prev: None,
            author: String::new(),
            summary: String::new(),
            lamp: crate::ledgerx::Lamp::Anchored,
            tx: None,
            bytes: 0,
            work: None,
            facts: Default::default(),
            anchored_at: None,
        }
    }

    #[test]
    fn the_last_anchored_of_a_ledger_in_two_segments_is_read_by_place() {
        let mut rows: Vec<crate::ledgerx::Row> = (0..5).map(|n| row(Law::One, n, &format!("0x0{n}"))).collect();
        rows.extend((0..3).map(|n| row(Law::Two, n, &format!("0x1{n}"))));
        assert_eq!(super::others_last(&rows, |_| true), Some(2), "the newer segment's #2, though the old one numbers to #4");
        assert_eq!(super::others_last(&rows, |r| r.law == Law::One), Some(4), "only the old segment anchored: its last");
        assert_eq!(super::others_last(&rows, |r| r.id != "0x12"), Some(1), "the newer segment's last anchored is #1 when #2 is not");
        assert_eq!(super::others_last(&rows, |_| false), None);
        assert_eq!(super::others_last(&rows, |_| true), rows.iter().find(|r| Some(r.id.clone()) == super::others_head(&rows)).map(|r| r.seq), "the same place as the head of the page");
    }
}
