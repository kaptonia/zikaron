use super::words::{first_anchor_say, gap_note, hhmm_of, matches, window_long, window_short};
use super::{b, details, list, obj, opt, s, shade, state, text, width, Mark, PillTone, Seen, Val};
use crate::lang::{fill1, t, Key};
use zikaron::json::Value;

pub fn card_verdict(c: &crate::vaultx::Card) -> (Key, PillTone, Mark) {
    if c.undecided.is_some() {
        return (Key::OsOpen, PillTone::Warn, Mark::Warn);
    }
    let face = verdict_face(&c.verdict, &crate::vaultx::states(&c.checks));
    let gaps = c.gaps();
    if face.0 == Key::U3CheckSomeMissing && !gaps.is_empty() && gaps.iter().all(|g| *g == crate::checkx::Gap::LedgerBehind) {
        return (Key::GapLedgerBehind, PillTone::Warn, Mark::Warn);
    }
    face
}

fn undecided_note(u: zikaron_glue::book::Undecided) -> Key {
    match u {
        zikaron_glue::book::Undecided::OldLaw => Key::VaultOldLawNote,
        zikaron_glue::book::Undecided::Continued => Key::VaultContinuedNote,
    }
}

pub fn verdict_face(verdict: &str, states: &[(String, String)]) -> (Key, PillTone, Mark) {
    use zikaron_kit::tokens::CheckVerdict as V;
    let revoked = crate::vaultx::revoked_in(states);
    if verdict == V::Green.as_str() {
        (Key::U3CheckAllPass, PillTone::Ok, Mark::Ok)
    } else if revoked {
        (Key::U4Revoked, PillTone::Bad, Mark::Bad)
    } else if verdict == V::Fail.as_str() {
        (Key::U3CheckFail, PillTone::Bad, Mark::Bad)
    } else {
        (Key::U3CheckSomeMissing, PillTone::Warn, Mark::Warn)
    }
}

pub fn countdown_say(c: &crate::vaultx::Countdown) -> String {
    use crate::vaultx::Countdown as K;
    match c {
        K::NoWindow => t(Key::CountdownNoWindow).to_string(),
        K::NoNow => t(Key::U4NoChainTime).to_string(),
        K::NotYet { starts_in } => fill1(Key::U4StartsInDays, &days_of(*starts_in)),
        K::Live { remaining } => fill1(Key::U4EndsInDays, &days_of(*remaining)),
        K::Expired { since } => fill1(Key::U4ExpiredDays, &days_of(*since)),
    }
}

pub fn days_of(secs: u64) -> String {
    secs.div_ceil(86_400).to_string()
}

pub fn anchor_age_say(secs: u64) -> String {
    match secs / 86_400 {
        0 => t(Key::U4AnchorAgeToday).to_string(),
        n => fill1(Key::U4AnchorAgeDays, &n.to_string()),
    }
}

pub struct HeldRow {
    pub id: String,
    pub name: String,
    pub issuer: String,
    pub span: String,
    pub first: String,
    pub first_read: bool,
    pub verdict: String,
    pub tone: PillTone,
    pub mark: Mark,
}

pub struct Holdings {
    pub words: Vec<String>,
    pub tables: Vec<(Option<String>, Vec<HeldRow>)>,
}

pub enum Note {
    Revoked(String),
    Say(&'static str),
    Missed(String),
}

pub struct Made {
    pub hops: String,
    pub text: String,
    pub image: String,
    pub modules: Vec<Vec<bool>>,
}

pub struct HeldDetail {
    pub id: String,
    pub name: String,
    pub issuer: String,
    pub author: String,
    pub pill: (String, PillTone),
    pub judged: bool,
    pub notes: Vec<Note>,
    pub window: Option<(u64, u64)>,
    pub first: String,
    pub remaining: String,
    pub upstream: Option<String>,
    pub green: bool,
    pub saved_dir: Option<String>,
    pub details: Vec<(String, Val)>,
}

pub enum Stop {
    Key,
    Fetch(String),
    Genesis,
}

pub struct Relicense {
    pub upstream: String,
    pub name: String,
    pub issuer: String,
    pub author: String,
    pub window: Option<(u64, u64)>,
    pub stop: Option<Stop>,
}

impl<'a> Seen<'a> {
    pub fn badge_made(&self, id: &str) -> Option<&'a crate::badgex::Made> {
        self.shell.badge.as_ref().filter(|b| b.grant.eq_ignore_ascii_case(id))
    }
}

impl Seen<'_> {
    pub fn held_face(&self, id: &str) -> (String, PillTone, Mark) {
        let card = self.shell.cards.as_ref().and_then(|(cards, _)| cards.iter().find(|x| x.id.eq_ignore_ascii_case(id) && x.told()).cloned());
        if let Some(k) = card {
            let (key, tone, m) = card_verdict(&k);
            return (t(key).to_string(), tone, m);
        }
        match self.shell.verdicts.iter().find(|(x, _)| x.eq_ignore_ascii_case(id)).map(|(_, v)| v.clone()) {
            Some(v) => {
                let (key, tone, m) = if v.undecided.is_some() { (Key::OsOpen, PillTone::Warn, Mark::Warn) } else { verdict_face(&v.verdict, &v.checks) };
                let stale = crate::lastread::stale(v.at, (self.shell.clock)());
                (format!("{} \u{b7} {}", t(key), fill1(Key::LastChecked, &hhmm_of(v.at))), if stale { PillTone::Grey } else { tone }, if stale { Mark::Todo } else { m })
            }
            None if self.shell.tasks.in_flight(crate::task::Kind::Review) => (t(Key::U4Checking).to_string(), PillTone::Grey, Mark::Work),
            None => (t(Key::U4NotChecked).to_string(), PillTone::Grey, Mark::Todo),
        }
    }

    pub fn rejected(&self) -> Vec<(String, String, String)> {
        self.shell.held_rejected.iter().map(|x| (x.file.clone(), fill1(Key::VaultRejected, &width::file_name(&x.file)), x.why.clone())).collect()
    }

    pub fn holdings(&self, query: &str, range: &(String, String), by_issuer: bool) -> Holdings {
        let (cards, chain_now) = self.shell.cards.clone().unwrap_or((Vec::new(), None));
        let held: &[crate::vaultx::Held] = self.shell.held.as_deref().unwrap_or_default();
        type Face<'h> = (&'h crate::vaultx::Held, String, String, (String, PillTone, Mark));
        let faces: Vec<Face> = held
            .iter()
            .map(|h| {
                let name = self.held_record_name(&h.id);
                let issuer = self.issuer_name(&h.author);
                let face = self.held_face(&h.id);
                (h, name, issuer, face)
            })
            .collect();
        let shell = self.shell;
        let anchored_say = |id: &str| shell.held_anchored_at(id).map(crate::when::when).unwrap_or_else(|| t(Key::U4AnchorAgeUnread).to_string());
        let shown = |f: &Face| matches(query, &[&f.1, &f.2, &f.0.author, &(f.3).0]) && crate::when::within(shell.held_anchored_at(&f.0.id), &range.0, &range.1);
        let rows_of = |members: &[&Face]| -> Vec<HeldRow> {
            members
                .iter()
                .map(|(h, name, issuer, (verdict, tone, mark))| HeldRow {
                    id: h.id.clone(),
                    name: name.clone(),
                    issuer: issuer.clone(),
                    span: window_short(h.window, chain_now, crate::when::zone()),
                    first: anchored_say(&h.id),
                    first_read: shell.held_anchored_at(&h.id).is_some(),
                    verdict: verdict.clone(),
                    tone: *tone,
                    mark: *mark,
                })
                .collect()
        };
        let mut tables: Vec<(Option<String>, Vec<HeldRow>)> = Vec::new();
        if by_issuer {
            for g in crate::vaultx::groups(&cards, chain_now) {
                let members: Vec<&Face> = g.cards.iter().filter_map(|k| faces.iter().find(|f| f.0.id.eq_ignore_ascii_case(&k.id))).filter(|f| shown(f)).collect();
                if members.is_empty() {
                    continue;
                }
                let age = g.anchor_age.map(anchor_age_say).unwrap_or_else(|| t(Key::U4AnchorAgeUnread).to_string());
                tables.push((Some(format!("{} \u{b7} {age}", self.issuer_name(&g.author))), rows_of(&members)));
            }
            let loose: Vec<&Face> = faces.iter().filter(|f| !cards.iter().any(|k| k.id.eq_ignore_ascii_case(&f.0.id))).filter(|f| shown(f)).collect();
            if !loose.is_empty() {
                tables.push((None, rows_of(&loose)));
            }
        } else {
            let members: Vec<&Face> = faces.iter().filter(|f| shown(f)).collect();
            tables.push((None, rows_of(&members)));
        }
        Holdings { words: faces.into_iter().map(|f| (f.3).0).collect(), tables }
    }

    pub fn upstream_dir(&self, id: &str) -> Option<String> {
        self.shell.settings.upstreams.iter().find(|(g, _)| g.eq_ignore_ascii_case(id)).map(|(_, d)| d.clone())
    }

    pub fn holding(&self, h: &crate::vaultx::Held) -> HeldDetail {
        let id = h.id.as_str();
        let card = self.shell.cards.as_ref().and_then(|(cards, _)| cards.iter().find(|x| x.id.eq_ignore_ascii_case(id)));
        let last = if card.is_none() { self.shell.verdicts.iter().find(|(x, _)| x.eq_ignore_ascii_case(id)).map(|(_, v)| v) } else { None };
        let (verdict, tone, _) = self.held_face(id);
        let mut notes: Vec<Note> = Vec::new();
        if let (None, Some(u)) = (card, last.and_then(|v| v.undecided)) {
            notes.push(Note::Say(t(undecided_note(u))));
        }
        if let Some(k) = card {
            let (key, _, _) = card_verdict(k);
            if key == Key::U4Revoked {
                notes.push(Note::Revoked(k.said.clone()));
            } else if let Some(u) = k.undecided {
                notes.push(Note::Say(t(undecided_note(u))));
            } else if let Some(g) = k.gaps().first() {
                notes.push(Note::Say(t(gap_note(g))));
            }
            if k.handed.is_some() {
                notes.push(Note::Say(t(Key::AlarmHandedPlain)));
            }
            notes.extend(k.missed.iter().map(|m| Note::Missed(format!("{} {}", m.name, t(m.key())))));
        }
        let remaining = match (card, last) {
            (Some(k), _) if k.undecided.is_some() => match self.shell.verdicts.iter().find(|(x, _)| x.eq_ignore_ascii_case(id)) {
                Some((_, v)) => format!("{} \u{b7} {}", t(Key::U4NotChecked), fill1(Key::LastChecked, &hhmm_of(v.at))),
                None => t(Key::U4NotChecked).to_string(),
            },
            (Some(k), _) => match self.shell.verdicts.iter().find(|(x, _)| x.eq_ignore_ascii_case(id)) {
                Some((_, v)) => format!("{} \u{b7} {}", countdown_say(&k.countdown), fill1(Key::LastChecked, &hhmm_of(v.at))),
                None => countdown_say(&k.countdown),
            },
            (None, Some(v)) if v.undecided.is_some() || crate::lastread::stale(v.at, (self.shell.clock)()) => format!("{} \u{b7} {}", t(Key::U4NotChecked), fill1(Key::LastChecked, &hhmm_of(v.at))),
            (None, Some(v)) => format!("{} \u{b7} {}", countdown_say(&crate::vaultx::countdown(h.window, v.chain_now)), fill1(Key::LastChecked, &hhmm_of(v.at))),
            (None, None) => t(Key::U4NotChecked).to_string(),
        };
        let undecided = card.map(|k| k.undecided).unwrap_or_else(|| last.and_then(|v| v.undecided));
        let first = if undecided.is_some() { t(Key::FirstAnchorNotRead).to_string() } else { first_anchor_say(card.and_then(|k| k.anchored_at)) };
        let saved_dir = self.upstream_dir(&h.id);
        let mut rows: Vec<(String, Val)> = vec![
            (t(Key::U3Issuer).to_string(), Val::mono(h.author.clone())),
            (t(Key::U4ToMe).to_string(), Val::mono(h.grantee.clone())),
            (t(Key::DetailPick).to_string(), Val::mono(h.id.clone())),
            (t(Key::U3TermsHash).to_string(), Val::mono(h.terms.clone())),
            (t(Key::ContentHash).to_string(), Val::mono(h.work.clone())),
        ];
        if let Some(d) = saved_dir.as_ref() {
            rows.push((t(Key::UpstreamDirName).to_string(), Val::mono(d.clone())));
        }
        if let Some(k) = card {
            rows.push((t(Key::U3Verdict).to_string(), Val::figure(k.verdict.clone())));
            for (tok, st) in crate::vaultx::states(&k.checks) {
                rows.push((tok, Val::figure(st)));
            }
        }
        if let Some(b) = self.badge_made(id) {
            rows.push((t(Key::U4BadgeText).to_string(), Val::mono(b.txt.display().to_string())));
            rows.push((t(Key::U4BadgeImage).to_string(), Val::mono(b.svg.display().to_string())));
        }
        HeldDetail {
            id: h.id.clone(),
            name: self.held_record_name(id),
            issuer: self.issuer_name(&h.author),
            author: h.author.clone(),
            pill: (verdict, tone),
            judged: card.is_some(),
            notes,
            window: h.window,
            first,
            remaining,
            upstream: h.upstream.clone(),
            green: card.map(|k| k.verdict == zikaron_kit::tokens::CheckVerdict::Green.as_str()).unwrap_or(false),
            saved_dir,
            details: rows,
        }
    }

    pub fn relicense(&self, upstream: &str) -> Relicense {
        let held = self.shell.held.as_deref().unwrap_or_default().iter().find(|h| h.id.eq_ignore_ascii_case(upstream));
        let stop = match crate::relicx::guide(self.shell.anchor.is_some(), self.shell.rooted) {
            crate::relicx::Guide::Ready => None,
            crate::relicx::Guide::NeedKey => Some(Stop::Key),
            crate::relicx::Guide::NeedGenesis => Some(self.marked_title().map_or(Stop::Genesis, Stop::Fetch)),
        };
        Relicense {
            upstream: upstream.to_string(),
            name: self.held_record_name(upstream),
            issuer: held.map(|h| self.issuer_name(&h.author)).unwrap_or_else(|| t(Key::UnnamedIssuer).to_string()),
            author: held.map(|h| h.author.clone()).unwrap_or_default(),
            window: held.and_then(|h| h.window),
            stop,
        }
    }
}

fn row_out(r: &HeldRow) -> Value {
    obj(vec![
        ("id", s(&r.id)),
        ("name", s(&r.name)),
        ("issuer", s(&r.issuer)),
        ("span", s(&r.span)),
        ("first", s(&r.first)),
        ("state", state(&r.verdict, shade(r.tone), r.mark.as_str())),
    ])
}

fn detail_out(seen: &Seen<'_>, d: &HeldDetail) -> Value {
    let made = seen.badge_made(&d.id);
    obj(vec![
        ("id", s(&d.id)),
        ("name", s(&d.name)),
        ("issuer", s(&d.issuer)),
        ("author", s(&d.author)),
        ("state", state(&d.pill.0, shade(d.pill.1), if d.judged { "judged" } else { "last" })),
        (
            "notes",
            list(&d.notes, |n| match n {
                Note::Revoked(raw) => obj(vec![("kind", s("revoked")), ("said", s(t(Key::U4RevokedWhat))), ("next", s(t(Key::U4RevokedNext))), ("raw", s(raw))]),
                Note::Say(x) => obj(vec![("kind", s("note")), ("said", s(*x))]),
                Note::Missed(x) => obj(vec![("kind", s("missed")), ("said", s(x))]),
            }),
        ),
        ("span", s(window_long(d.window, crate::when::zone()))),
        ("first", s(&d.first)),
        ("remaining", s(&d.remaining)),
        ("upstream", text(d.upstream.as_ref())),
        ("relicense", b(d.green)),
        ("dir", text(d.saved_dir.as_ref())),
        ("badge", opt(made, |m| obj(vec![("hops", s(fill1(Key::CheckHopsCount, &m.hops.to_string()))), ("text", s(m.txt.display().to_string())), ("image", s(m.svg.display().to_string()))]))),
        ("details", details(&d.details)),
    ])
}

pub struct View<'a> {
    pub query: &'a str,
    pub range: (String, String),
    pub by_issuer: bool,
    pub open: &'a str,
    pub upstream: &'a str,
}

pub fn out(shell: &crate::shell::Shell, v: &View<'_>) -> Value {
    let seen = super::seen(shell);
    let all = seen.holdings(v.query, &v.range, v.by_issuer);
    let open = shell.held.as_deref().unwrap_or_default().iter().find(|h| h.id.eq_ignore_ascii_case(v.open));
    let relicense = (!v.upstream.is_empty()).then(|| seen.relicense(v.upstream));
    let none = shell.held.as_ref().is_none_or(|h| h.is_empty());
    obj(vec![
        ("read", b(shell.held.is_some())),
        ("none", b(none)),
        ("empty", s(t(if shell.held.is_none() { Key::WbNotRead } else if none { Key::U4VaultEmpty } else { Key::SearchNone }))),
        ("rejected", list(seen.rejected(), |(file, said, why)| obj(vec![("file", s(file)), ("said", s(said)), ("raw", s(why))]))),
        ("groups", list(&all.tables, |(title, rows)| obj(vec![("title", text(title.as_ref().map(String::as_str).or(v.by_issuer.then(|| t(Key::U4NotChecked))))), ("rows", list(rows, row_out))]))),
        ("checking", b(shell.tasks.in_flight(crate::task::Kind::Review))),
        ("detail", opt(open, |h| detail_out(&seen, &seen.holding(h)))),
        (
            "relicense",
            opt(relicense.as_ref(), |r| {
                let (stop, said) = match &r.stop {
                    None => (None, None),
                    Some(Stop::Key) => (Some("key"), Some(t(Key::U4NeedKeyWhat).to_string())),
                    Some(Stop::Fetch(x)) => (Some("fetch"), Some(x.clone())),
                    Some(Stop::Genesis) => (Some("genesis"), Some(t(Key::U4NeedLedgerWhat).to_string())),
                };
                obj(vec![("upstream", s(&r.upstream)), ("name", s(&r.name)), ("issuer", s(&r.issuer)), ("author", s(&r.author)), ("span", s(window_long(r.window, crate::when::zone()))), ("stop", text(stop)), ("stopSaid", text(said))])
            }),
        ),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn how_long_ago_rounds_down_and_the_countdown_up() {
        let said = |secs: u64| crate::lang::both_of(|| anchor_age_say(secs));
        assert_eq!(said(240), crate::lang::both_of(|| t(Key::U4AnchorAgeToday).to_string()));
        assert_eq!(said(0), said(86_399));
        assert_eq!(said(90_000), crate::lang::both_of(|| fill1(Key::U4AnchorAgeDays, "1")));
        assert_eq!(said(86_400 * 3 + 5), crate::lang::both_of(|| fill1(Key::U4AnchorAgeDays, "3")));
        assert_eq!((days_of(240), days_of(90_000)), ("1".to_string(), "2".to_string()), "the countdown rounds up");
    }

    #[test]
    fn a_short_window_drops_the_years_only_within_this_year() {
        use super::super::words::window_short;
        let utc = crate::when::Zone::Utc;
        let day = |y: u32, m: u32, d: u32| -> u64 {
            match (y, m, d) {
                (2023, 11, 14) => 1_699_963_200,
                (2033, 1, 22) => 1_990_008_000,
                (2026, 2, 1) => 1_769_947_200,
                (2026, 11, 30) => 1_796_040_000,
                (2026, 11, 21) => 1_795_262_400,
                _ => 1_799_150_400,
            }
        };
        let ten_years = Some((day(2023, 11, 14), day(2033, 1, 22)));
        let this_year = Some((day(2026, 2, 1), day(2026, 11, 30)));
        let now = Some(day(2026, 11, 21));
        let both = |w, n| crate::lang::both_of(|| window_short(w, n, utc));
        let long = |w| crate::lang::both_of(|| super::super::words::window_long(w, utc));
        assert_eq!(both(ten_years, now), long(ten_years), "ends in other years: both years said");
        assert_eq!(both(ten_years, None), long(ten_years));
        assert_eq!(both(this_year, None), long(this_year), "this year not known: the years said");
        let short = both(this_year, now);
        assert_ne!(short, long(this_year), "both ends this year: no years");
        assert!(short.zh.starts_with("02-01") && short.en.starts_with("02-01"), "{short:?}");
        assert_eq!(both(Some((day(2026, 2, 1), day(2027, 1, 5))), now), long(Some((day(2026, 2, 1), day(2027, 1, 5)))), "one end next year");
        assert_eq!(both(None, now), crate::lang::both_of(|| t(Key::CountdownNoWindow).to_string()));
    }
}
