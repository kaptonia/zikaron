use zikaron::json::Value;

use super::holds::{gap_tip, tip_out, Tip};
use super::{deals, facts};
use crate::checkx::{light_tone, Gap, Side, Tone};
use crate::fault::{Fault, Known};
use crate::lang::{fill1, t, Key};
use crate::shell::Shell;
use crate::shown::{self, b, len, list, obj, opt, s, text};
use crate::task::Kind;
use crate::verifyx::{FileSeen, OnChain, Original, Source, Verified};

pub fn go_of(f: &Fault) -> &'static str {
    match f.which() {
        Some(Known::RemoteUnreachable | Known::RemoteTimeout | Known::RemoteStatus | Known::RemoteCert | Known::RemoteKit | Known::RemoteRedirect | Known::RemoteTooLarge) => "retry",
        Some(Known::Locked | Known::KeyboxLocked) => "unlock",
        Some(Known::AddressedElsewhere) => "record",
        Some(Known::NoEndpoint | Known::NoRegistry | Known::NoChainId) => "net",
        Some(Known::NoHome | Known::NoGenesis) => "genesis",
        _ => "edit",
    }
}

fn failed(sh: &Shell, k: Kind) -> Value {
    opt(sh.failed.get(&k), |f| {
        let place = f.which().map(|k| k.as_str()).unwrap_or_default();
        obj(vec![("said", s(f.human())), ("next", s(f.next())), ("raw", s(f.shown())), ("go", s(go_of(f))), ("code", s(place))])
    })
}

pub fn chain_unread(x: &Verified) -> bool {
    x.review.is_err() || !x.missed.is_empty() || !x.unanswered.is_empty() || x.records.iter().any(|r| r.chain == OnChain::Unread) || x.on_chain.iter().any(|(_, c)| *c == OnChain::Unread)
}

fn alone(x: &Verified) -> bool {
    x.kit.is_none() && crate::verifyx::needs_ledger(&x.records, &x.on_chain)
}

#[derive(Debug, PartialEq, Eq)]
pub struct Head {
    pub kind: &'static str,
    pub title: String,
    pub sub: String,
}

pub fn head(x: &Verified) -> Head {
    let of = |kind, title: String, sub: &str| Head { kind, title, sub: sub.to_string() };
    let whole = t(if x.kit.is_some() { Key::U4KitGood } else { Key::EntriesSigned });
    let tone = x.grant.as_ref().map(|g| if g.package.is_err() { Tone::Red } else { crate::checkx::tone(g.verdict.as_deref().unwrap_or_default()) });
    if !x.mismatches.is_empty() {
        return of("bad", fill1(Key::MismatchCount, &x.mismatches.len().to_string()), t(Key::U4MismatchNext));
    }
    if alone(x) {
        return of("alone", t(Key::NotAlone).to_string(), t(Key::GiveLedgerOrKit));
    }
    if tone == Some(Tone::Red) {
        return of("bad", t(Key::GrantVoid).to_string(), whole);
    }
    if chain_unread(x) {
        return of("unread", t(Key::U4AnchorsUnread).to_string(), whole);
    }
    match x.grant.as_ref() {
        Some(g) if g.undecided => of("open", t(Key::GrantUndecided).to_string(), whole),
        Some(_) if tone != Some(Tone::Green) => of("open", t(Key::GrantPending).to_string(), whole),
        _ => of("ok", if x.kit.is_some() { whole.to_string() } else { t(Key::U4NoMismatch).to_string() }, ""),
    }
}

pub fn head_out(h: &Head) -> Value {
    obj(vec![("kind", s(h.kind)), ("title", s(&h.title)), ("sub", s(&h.sub))])
}

fn record_named(r: &crate::verifyx::RecordRow) -> String {
    r.name.clone().filter(|n| !n.trim().is_empty()).unwrap_or_else(|| shown::words::unnamed(Some(&r.content)))
}

pub fn cmp_out(x: &Verified) -> Value {
    let Some(g) = &x.file else { return Value::Null };
    let name = shown::width::file_name(&g.path);
    let row = |kind: &str, said: String, id: Option<&str>| obj(vec![("kind", s(kind)), ("name", s(&name)), ("path", s(&g.path)), ("said", s(said)), ("entry", text(id))]);
    match &g.seen {
        FileSeen::Reading => row("reading", t(Key::U3Hashing).to_string(), None),
        FileSeen::Unread(f) => row("unread", f.human().to_string(), None),
        FileSeen::Read { entry: Some(id), .. } => {
            let named = x.records.iter().find(|r| r.id.eq_ignore_ascii_case(id)).map_or_else(|| shown::words::unnamed(None), record_named);
            row("ok", fill1(Key::VerifyFileMatch, &named), Some(id))
        }
        FileSeen::Read { entry: None, .. } => row("no", t(Key::U4MismatchWorkAbsent).to_string(), None),
    }
}

pub fn issuer_of(x: &Verified) -> Option<String> {
    if matches!(x.source, Source::Remote(_) | Source::Addressed(_)) {
        return None;
    }
    let (bytes, _) = crate::verifyx::bytes_at(&x.source).ok()?;
    crate::auditx::root_of(&bytes).ok()
}

fn takes_out(x: &Verified) -> Value {
    let local = matches!(x.source, Source::Kit(_) | Source::File(_) | Source::Addressed(_));
    let Some(Ok(plan)) = x.takes.as_ref().filter(|_| local) else { return Value::Null };
    if plan.take.is_empty() {
        return Value::Null;
    }
    plan_out(plan)
}

fn plan_out(plan: &zikaron_glue::extract::Plan) -> Value {
    use zikaron_glue::extract::Why;
    obj(vec![
        ("take", list(&plan.take, |o| obj(vec![("name", s(o.landing_name())), ("renamed", b(o.landing_name() != o.name))]))),
        ("left", list(&plan.left, |l| obj(vec![("name", s(l.name.clone().unwrap_or_else(|| shown::words::head_tail(&l.content)))), ("mismatch", b(l.why == Why::Mismatch))]))),
    ])
}

fn record(sh: &Shell, x: &Verified, issuer: Option<&str>) -> Value {
    let alive: Vec<u64> = x.records.iter().filter(|r| r.deleted.is_none()).filter_map(|r| r.chain.first_at()).collect();
    let hit = match x.file.as_ref().map(|g| &g.seen) {
        Some(FileSeen::Read { entry: Some(id), .. }) => Some(id.clone()),
        _ => None,
    };
    let (first, last) = (alive.iter().min(), alive.iter().max());
    let on = x.records.iter().filter(|r| r.chain.first_at().is_some()).count();
    let n = x.records.len();
    let seen = if n == 0 {
        String::new()
    } else {
        let said = match (on, chain_unread(x)) {
            (k, _) if k == n => t(Key::AllAnchored).to_string(),
            (0, true) => t(Key::U4ChainUnread).to_string(),
            (0, false) => t(Key::V2StateLanded).to_string(),
            (k, _) => fill1(Key::SomeAnchored, &k.to_string()),
        };
        format!("{} \u{b7} {said}", fill1(Key::CleanCount, &n.to_string()))
    };
    obj(vec![
        ("head", head_out(&head(x))),
        ("path", s(&x.path)),
        ("name", s(if let Source::Remote(u) = &x.source { host_of(u.as_str()) } else { shown::width::file_name(&x.path) })),
        ("url", text(if let Source::Remote(u) = &x.source { Some(u.as_str()) } else { None })),
        ("from", text(matches!(x.source, Source::Remote(_)).then(|| fill1(Key::FilesVerified, &x.kit.as_ref().map(|k| k.entries + k.files + k.proofs + 1).unwrap_or(0).to_string())))),
        ("issuer", text(issuer)),
        ("label", text(issuer.and_then(|a| deals::name_of(sh, a)))),
        ("first", text(first.map(|t| crate::when::when(*t)))),
        ("more", b(first != last)),
        ("cmp", cmp_out(x)),
        ("kit", b(x.kit.is_some())),
        ("alone", b(alone(x))),
        ("unread", b(chain_unread(x))),
        ("bad", len(x.mismatches.len())),
        ("said", list(crate::verifyx::mismatch_list(x.kit.as_ref(), &x.rejected, &x.review, x.work_found, x.file.as_ref()), |m| s(shown::words::mismatch_said(&m)))),
        ("seen", s(seen)),
        ("good", b(on == n)),
        ("missed", list(&x.missed, |m| obj(vec![("name", s(&m.name)), ("said", s(t(m.key())))]))),
        (
            "records",
            list(&x.records, |r| {
                let name = record_named(r);
                obj(vec![
                    ("id", s(&r.id)),
                    ("at", text(r.chain.first_at().map(facts::minute))),
                    ("kind", s(facts::kind_of(&name, false))),
                    ("original", s(match r.original {
                        Original::Match => "ok",
                        Original::Mismatch => "bad",
                        Original::Missing => "missing",
                    })),
                    ("hit", b(hit.as_deref().is_some_and(|h| h.eq_ignore_ascii_case(&r.id)))),
                    ("deletedBy", text(r.deleted.as_ref().map(|d| fill1(Key::U4DeletedBy, &d.seq.to_string())))),
                ])
            }),
        ),
        ("grant", opt(x.grant.as_ref(), grant_in_kit)),
        ("takes", takes_out(x)),
        ("filed", text(x.filed.as_ref().and_then(|f| f.as_ref().ok()))),
    ])
}

fn why_red(states: &[(String, String)]) -> &'static str {
    use zikaron_kit::tokens::Check;
    let red = |k: Check| states.iter().any(|(t, st)| t == k.as_str() && light_tone(st) == Tone::Red);
    t(if red(Check::Revoked) {
        Key::U4Revoked
    } else if red(Check::Expired) {
        Key::OutsideWindow
    } else if red(Check::BrokenLedger) {
        Key::IssuerLedgerPartial
    } else {
        Key::U3CheckFail
    })
}

fn lamps_of(states: &[(String, String)], gap: impl Fn(&str, &str) -> Option<Gap>) -> (Value, String) {
    let tone = |st: &str| light_tone(st);
    let (red, open) = (states.iter().filter(|(_, st)| tone(st) == Tone::Red).count(), states.iter().filter(|(_, st)| !matches!(tone(st), Tone::Red | Tone::Green)).count());
    let said = match (red, open) {
        (0, 0) => t(Key::U3CheckAllPass).to_string(),
        (0, n) => fill1(Key::LampsOpen, &n.to_string()),
        (n, _) => fill1(Key::LampsFailed, &n.to_string()),
    };
    let rows = list(states, |(k, st)| {
        let kind = match tone(st) {
            Tone::Green => "ok",
            Tone::Red => "bad",
            _ => "gap",
        };
        let why = match kind {
            "bad" => t(Key::U3CheckFail).to_string(),
            "gap" => gap(k, st).map(|g| gap_tip(&g).head).unwrap_or_else(|| t(Key::CheckUndecided).to_string()),
            _ => String::new(),
        };
        obj(vec![("name", s(t(shown::words::u3_check_name(k)))), ("kind", s(kind)), ("why", s(why))])
    });
    (rows, said)
}

fn grant_in_kit(g: &crate::verifyx::GrantRead) -> Value {
    let verdict = crate::checkx::tone(g.verdict.as_deref().unwrap_or_default());
    let states: Vec<(String, String)> = g.lights.iter().flatten().cloned().collect();
    let (kind, said) = match (&g.package, verdict) {
        (Err(_), _) => ("bad", format!("{} \u{b7} {}", t(Key::OsInvalid), t(Key::U3CheckFail))),
        _ if g.undecided => ("open", t(Key::CheckUndecided).to_string()),
        (_, Tone::Red) => ("bad", format!("{} \u{b7} {}", t(Key::OsInvalid), why_red(&states))),
        (_, Tone::Green) => ("ok", t(Key::BadgeLive).to_string()),
        _ => ("open", format!("{} \u{b7} {}", t(Key::OsOpen), t(Key::U3CheckSomeMissing))),
    };
    let hops: Vec<(usize, &Vec<(String, String)>)> = g.lights.iter().enumerate().collect();
    obj(vec![
        ("kind", s(kind)),
        ("said", s(said)),
        ("delivers", b(g.delivers)),
        ("undecided", b(g.undecided)),
        ("behind", b(g.behind)),
        (
            "hops",
            list(hops, |(i, states)| {
                let (rows, said) = lamps_of(states, |k, st| crate::checkx::notices_gap(&g.notes, i, k, st));
                obj(vec![("lamps", rows), ("said", s(said))])
            }),
        ),
    ])
}

pub fn host_of(url: &str) -> String {
    crate::chainx::https(url).map(|h| {
        let (host, port, _) = h.parts();
        if port == 443 { host.to_string() } else { format!("{host}:{port}") }
    }).unwrap_or_else(|| url.to_string())
}

fn side_out(x: &Side, path: &str, running: bool) -> Value {
    let name = shown::width::file_name(path);
    let (kind, said) = match x {
        _ if running => ("run", t(Key::U3Hashing).to_string()),
        Side::NotGiven => ("none", String::new()),
        Side::Compared(c) if c.matched() => ("ok", t(Key::DeliveryMatch).to_string()),
        Side::Compared(_) => ("bad", t(Key::DeliveryMismatch).to_string()),
        Side::Refused(f) => ("unread", f.human().to_string()),
    };
    obj(vec![("kind", s(kind)), ("name", s(if path.is_empty() { String::new() } else { name })), ("said", s(said))])
}

fn source_out(x: &crate::checkx::Checked, i: usize) -> Value {
    let src = x.found.get(i).cloned().unwrap_or_default();
    let supply = shown::verify::supply(x, i);
    let (level, place) = src.from.as_ref().map(|(l, p)| (t(shown::words::level_key(*l)).to_string(), p.clone())).unwrap_or_else(|| (t(Key::None_).to_string(), String::new()));
    let url = place.starts_with("https://");
    let own = src.from.as_ref().is_some_and(|(l, _)| shown::words::level_key(*l) == Key::SourceLocal);
    let said = if own { String::new() } else if url { format!("{} \u{b7} {}", host_of(&place), fill1(Key::FilesVerified, &src.files.unwrap_or(0).to_string())) } else { shown::width::file_name(&place) };
    obj(vec![("level", s(level)), ("said", s(if place.is_empty() { String::new() } else { said })), ("found", b(src.from.is_some())), ("settled", b(supply.settled)), ("misses", list(&supply.misses, s))])
}

fn check(sh: &Shell, x: &crate::checkx::Checked, sides: &(String, String), running: bool) -> Value {
    let state_of = sh.audits.state(&x.audit_key);
    let x = crate::checkx::as_shown(x, &state_of);
    let summary = crate::checkx::summary(&x);
    let (kind, said) = match summary {
        crate::checkx::Summary::AllMatch => ("ok", t(Key::U4NoMismatch).to_string()),
        crate::checkx::Summary::Mismatched(n) => ("bad", fill1(Key::OsMismatchN, &n.to_string())),
        crate::checkx::Summary::Undecided => ("open", t(Key::CheckUndecided).to_string()),
        crate::checkx::Summary::Incomplete => ("open", t(Key::OsIncomplete).to_string()),
    };
    let mut tips: Vec<(usize, Tip)> = Vec::new();
    let mut chain_out = false;
    for (i, h) in x.judged.hops.iter().enumerate() {
        for (k, st) in &h.lights {
            if let Some(g) = crate::checkx::gap(&x, i, k, st) {
                let tip = gap_tip(&g);
                chain_out |= g.chain_unread();
                if !tips.iter().any(|(_, y)| y.kind == tip.kind) {
                    tips.push((i, tip));
                }
            }
        }
    }
    if tips.iter().any(|(_, y)| matches!(y.kind, "nonode" | "chain")) {
        tips.retain(|(_, y)| y.kind != "notime");
    }
    let red = crate::checkx::tone(&x.judged.verdict) == Tone::Red;
    let green = crate::checkx::tone(&x.judged.verdict) == Tone::Green;
    let last = x.judged.hops.last();
    let when = sh.check_asked.as_ref().and_then(|a| a.injected);
    let states: Vec<(String, String)> = x.judged.hops.iter().flat_map(|h| h.lights.iter().cloned()).collect();
    let grant = if red {
        Some(format!("{} \u{b7} {}", t(Key::OsInvalid), why_red(&states)))
    } else if !x.undecided.is_empty() {
        Some(t(Key::CheckUndecided).to_string())
    } else {
        (!green).then(|| format!("{} \u{b7} {}", t(Key::OsOpen), t(Key::U3CheckSomeMissing)))
    };
    obj(vec![
        ("head", obj(vec![("kind", s(kind)), ("title", s(said)), ("sub", s(last.map(|h| deals::work_named(sh, &h.work).unwrap_or_else(|| shown::seen(sh).record_name_of(&h.work, x.record.as_deref()))).unwrap_or_default()))])),
        ("grant", text(grant)),
        ("red", b(red)),
        ("issuer", text(last.map(|h| h.author.clone()))),
        ("label", text(last.and_then(|h| deals::name_of(sh, &h.author)))),
        ("span", s(shown::grants::span_say(last.and_then(|h| h.window)))),
        ("when", text(when.map(crate::when::day))),
        ("first", text(last.and_then(|h| h.anchored_at).map(crate::when::when))),
        ("file", side_out(&x.file, &sides.0, running && matches!(x.file, Side::NotGiven) && !sides.0.is_empty())),
        ("terms", side_out(&x.terms, &sides.1, running && matches!(x.terms, Side::NotGiven) && !sides.1.is_empty())),
        ("tips", list(tips, |(i, tip)| obj(vec![("hop", len(i)), ("tip", tip_out(&tip)), ("ledger", b(matches!(tip.kind, "noledger" | "broken" | "newer")))]))),
        ("missed", list(&x.missed, |m| obj(vec![("name", s(&m.name)), ("said", s(t(m.key())))]))),
        ("chainOut", b(chain_out || !x.missed.is_empty())),
        ("undecided", b(!x.undecided.is_empty())),
        (
            "hops",
            list(x.judged.hops.iter().enumerate(), |(i, h)| {
                let (rows, said) = lamps_of(&h.lights, |k, st| crate::checkx::gap(&x, i, k, st));
                obj(vec![("who", s(super::holds::issuer(sh, &h.author))), ("lamps", rows), ("said", s(said)), ("source", source_out(&x, i))])
            }),
        ),
        ("links", list(x.judged.chain.iter().flat_map(|c| c.links.iter()), |l| s(match l {
            Some(true) => "ok",
            Some(false) => "bad",
            None => "open",
        }))),
        ("takes", opt(x.takes.as_ref().and_then(|(_, p)| p.as_ref()).and_then(|p| p.as_ref().ok()).filter(|p| !p.take.is_empty()), plan_out)),
        ("takesFrom", text(x.takes.as_ref().map(|(from, _)| from.clone()))),
    ])
}

fn book(sh: &Shell, v: &shown::verify::OtherView, open: &str, hop: usize) -> Value {
    use zikaron::v2::tokens::Label;
    let supply = match (&v.dil, sh.book.as_ref()) {
        (Some(x), _) => x.from.clone(),
        (None, Some(crate::task::Done::Book { from, .. })) => from.clone(),
        _ => None,
    };
    let files = v.dil.as_ref().map_or_else(|| if let Some(crate::task::Done::Book { files, .. }) = sh.book.as_ref() { *files } else { None }, |x| x.files);
    let label = v.done().map(|a| a.label.clone());
    let reading = crate::retractx::read(&v.timeline);
    let now = sh.chain_now();
    let named = |work: &str| v.timeline.iter().find(|r| r.kind == zikaron_glue::book::Kind::History && r.work.as_deref().is_some_and(|w| w.eq_ignore_ascii_case(work))).map(|r| shown::words::human_summary(r, now));
    let works: Vec<&crate::ledgerx::Row> = v.timeline.iter().rev().filter(|r| r.kind == zikaron_glue::book::Kind::History && !reading.is_deleted(&r.id)).collect();
    let row = v.timeline.iter().find(|r| r.id.eq_ignore_ascii_case(open));
    let grant = |r: &crate::ledgerx::Row| v.grants.iter().find(|g| g.id.eq_ignore_ascii_case(&r.id));
    let face = match sh.book.as_ref() {
        Some(crate::task::Done::Book { face, moves, .. }) if v.dil.is_none() => Some((face, moves)),
        _ => None,
    };
    let (work, window) = v.dil.as_ref().map(|x| (x.work.clone(), x.window)).unwrap_or_default();
    obj(vec![
        ("who", s(&v.who)),
        ("label", text(deals::name_of(sh, &v.who))),
        ("kept", b(sh.settings.book.iter().any(|a| a.eq_ignore_ascii_case(&v.who)))),
        ("audited", b(v.done().is_some())),
        ("bad", b(label.as_deref() == Some(Label::BrokenChain.as_str()))),
        ("only", b(v.entries == 0 && supply.is_some())),
        (
            "from",
            opt(supply.as_ref(), |(level, place)| {
                let url = place.starts_with("https://");
                obj(vec![
                    ("level", s(t(shown::words::level_key(*level)))),
                    ("name", s(if shown::words::level_key(*level) == Key::SourceLocal { String::new() } else if url { host_of(place) } else { shown::width::file_name(place) })),
                    ("said", text(url.then(|| fill1(Key::FilesVerified, &files.unwrap_or(0).to_string())))),
                ])
            }),
        ),
        ("rows", Value::Obj(v.timeline.iter().map(|r| {
                let g = grant(r);
                let name = g.map(|g| named(&g.work).unwrap_or_else(|| shown::words::unnamed(Some(&g.work))));
                (r.id.clone(), obj(vec![("type", s(facts::type_name(r))), ("name", text(name)), ("span", text(g.map(|g| shown::grants::span_say(g.window))))]))
            }).collect())),
        (
            "one",
            opt(row, |r| {
                let at = v.seen.as_ref().and_then(|x| x.row(&r.id));
                obj(vec![
                    ("id", s(&r.id)),
                    ("no", s(format!("#{}", r.seq))),
                    ("author", s(&r.author)),
                    ("span", text(grant(r).map(|g| shown::grants::span_say(g.window)))),
                    ("name", text(grant(r).and_then(|g| named(&g.work)))),
                    ("content", text(r.work.as_ref())),
                    ("deletedBy", text(reading.deleted.iter().find(|(k, _)| k.eq_ignore_ascii_case(&r.id)).and_then(|(_, (_, by))| v.timeline.iter().find(|x| x.id.eq_ignore_ascii_case(by))).map(|x| fill1(Key::U4DeletedBy, &x.seq.to_string())))),
                    ("state", s(at.map_or_else(|| t(Key::AuditNone).to_string(), |(l, _)| shown::words::lamp_label(l, false, None)))),
                    ("first", text(at.and_then(|(_, at)| at).map(crate::when::when))),
                ])
            }),
        ),
        ("works", list(works, |r| obj(vec![("id", s(&r.id)), ("work", text(r.work.as_ref())), ("name", s(shown::words::human_summary(r, now))), ("no", s(format!("#{}", r.seq)))]))),
        ("work", s(&work)),
        ("workName", text((!work.is_empty()).then(|| named(&work)).flatten())),
        ("window", opt(window, |(a, z)| obj(vec![("from", s(crate::when::day(a))), ("to", s(crate::when::day(z))), ("said", s(shown::grants::span_say(Some((a, z)))))]))),
        ("snapshot", s(format!("snapshot-{}.json", v.who.trim_start_matches("0x").chars().take(10).collect::<String>()))),
        ("face", opt(face, |(first, moves)| shown::persona::block_out(&shown::persona::other_block(sh, first, moves, hop)))),
        ("faceHops", opt(face, |(_, moves)| len(moves.len()))),
    ])
}

pub struct View<'a> {
    pub open: &'a str,
    pub hop: usize,
    pub issuer: Option<&'a str>,
    pub code: Option<&'a str>,
    pub sides: &'a (String, String),
    pub siding: bool,
}

pub fn out(sh: &Shell, v: &View<'_>) -> Value {
    let seen = shown::seen(sh);
    let reader = if sh.settings.role == crate::roles::Role::Grantee { Kind::Diligence } else { Kind::Book };
    let kit = sh.verified.as_ref().filter(|x| v.code != Some(x.path.as_str()));
    let write = sh.settings.chain_id();
    let nodes: Vec<String> = sh.endpoints.iter().filter(|e| Some(e.chain) == write).map(|e| e.url.to_string()).collect();
    obj(vec![
        ("kit", opt(kit, |x| record(sh, x, v.issuer))),
        ("kitFailed", failed(sh, Kind::Verify)),
        ("kitStage", facts::stage_out(sh, Kind::Verify)),
        ("grant", opt(sh.checked.as_ref(), |x| check(sh, x, v.sides, v.siding))),
        ("grantFailed", failed(sh, Kind::Check)),
        ("grantStage", facts::stage_out(sh, Kind::Check)),
        ("book", opt(seen.other().as_ref(), |x| book(sh, x, v.open, v.hop))),
        ("bookFailed", failed(sh, reader)),
        ("bookStage", facts::stage_out(sh, reader)),
        ("addresses", list(&sh.settings.book, |a| obj(vec![("address", s(a)), ("label", text(deals::name_of(sh, a)))]))),
        ("nodes", list(&nodes, s)),
        ("fromBlock", s(sh.settings.from_block().to_string())),
        ("extracting", b(sh.tasks.in_flight(Kind::Extract))),
    ])
}

pub fn nodes_typed(sh: &Shell, typed: &str) -> String {
    let told = |l: &str| l.split_once('=').is_some_and(|(c, _)| c.trim().parse::<u64>().is_ok());
    let line = |l: &str| match sh.settings.chain_id() {
        Some(c) if !told(l) => format!("{c}={l}"),
        _ => l.to_string(),
    };
    typed.lines().map(str::trim).filter(|l| !l.is_empty()).map(line).collect::<Vec<_>>().join("\n")
}

pub fn cells(kit_url: &str, hash: &str, book: &str, nodes: &str, registry: &str, from: &str) -> Value {
    let url = |x: &str| {
        let x = x.trim();
        (!x.is_empty() && !"https://".starts_with(&x.to_ascii_lowercase()) && crate::fetchx::base_of(x).is_err()).then(|| t(Key::FaultWhatRemoteNotHttps))
    };
    let whole = |x: &str| !x.trim().is_empty() && !zikaron::hexfmt::is_hex32(&x.trim().to_ascii_lowercase());
    let bad = nodes.lines().map(str::trim).filter(|l| !l.is_empty()).any(|l| crate::chainx::typed(l).is_err());
    obj(vec![
        ("url", text(url(kit_url))),
        ("hash", text(whole(hash).then(|| t(Key::FaultWhatContentShape)))),
        ("address", text(crate::addressedx::not_address(book, crate::addressedx::Takes::OrMarker).then(|| t(Key::KitToWhyAddress)))),
        ("nodes", text(bad.then(|| t(Key::FaultWhatSettingsShape)))),
        ("registry", text(crate::addressedx::not_address(registry, crate::addressedx::Takes::Address).then(|| t(Key::KitToWhyAddress)))),
        ("from", text((!from.trim().is_empty() && from.trim().parse::<u64>().map_or(true, |n| n == 0)).then(|| t(Key::BatchSizeHint)))),
    ])
}

pub fn start_of(day: &str) -> Option<u64> {
    let day = zikaron_ui::datepick::parse(day)?;
    shown::grants::custom_start(&zikaron_ui::datepick::fmt(day), &[String::new(), String::new()], day, crate::when::zone())
}

pub fn span_secs(from: &str, to: &str) -> (String, String) {
    let secs = |x: Option<u64>, typed: &str| x.map_or_else(|| typed.to_string(), |t| t.to_string());
    (secs(start_of(from), from), secs(end_of(if to.is_empty() { from } else { to }), to))
}

pub fn end_of(day: &str) -> Option<u64> {
    let day = zikaron_ui::datepick::parse(day)?;
    let at = ["23".to_string(), "59".to_string()];
    shown::grants::custom_start(&zikaron_ui::datepick::fmt(day), &at, day, crate::when::zone()).map(|t| t + 59)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    pub(in crate::handset) fn read() -> Verified {
        Verified {
            path: "/app/inbox/pick/1/a.zkit".into(),
            source: Source::Bytes("/app/inbox/pick/1/a.zkit".into()),
            kit: Some(crate::verifyx::KitFacts { ok: true, entries: 2, files: 1, proofs: 0, kit_id: String::new(), verdict: String::new(), subject: String::new(), invalid: Vec::new() }),
            entries: 2,
            rejected: Vec::new(),
            review: Ok(crate::verifyx::AnchorReview { anchors: 1, asked: 1, unanchored: Vec::new(), anchored: 2, unread: Vec::new() }),
            work: String::new(),
            work_found: None,
            file: None,
            works: Vec::new(),
            mismatches: Vec::new(),
            records: Vec::new(),
            on_chain: vec![("0x01".into(), OnChain::Anchored { first_at: 5 })],
            takes: None,
            not_added: None,
            missed: Vec::new(),
            unanswered: Vec::new(),
            read: vec![1],
            basis: Vec::new(),
            grant: None,
            filed: None,
        }
    }

    #[test]
    fn a_first_line_is_good_only_when_every_part_was_read_and_holds() {
        assert_eq!(head(&read()).kind, "ok");
        let with = |f: &dyn Fn(&mut Verified)| {
            let mut x = read();
            f(&mut x);
            head(&x).kind
        };
        assert_eq!(with(&|x| x.review = Err("NO_ENDPOINT".into())), "unread", "victim: one shown a green line though no chain was read");
        assert_eq!(with(&|x| x.unanswered = vec!["1".into()]), "unread");
        assert_eq!(with(&|x| x.on_chain = vec![("0x01".into(), OnChain::Unread)]), "unread");
        assert_eq!(with(&|x| x.mismatches = vec!["kit".into()]), "bad");
        assert_eq!(with(&|x| (x.kit, x.on_chain) = (None, vec![("0x01".into(), OnChain::NeedsLedger)])), "alone");
        let grant = |verdict: &str, undecided| crate::verifyx::GrantRead { package: Ok(()), verdict: Some(verdict.into()), failed: Vec::new(), delivers: true, behind: false, lights: Vec::new(), notes: Default::default(), undecided };
        use zikaron_kit::tokens::CheckVerdict as V;
        assert_eq!(with(&|x| x.grant = Some(grant(V::Fail.as_str(), false))), "bad", "victim: one shown a green line over a package whose grant was withdrawn");
        assert_eq!(with(&|x| x.grant = Some(grant(V::Partial.as_str(), false))), "open");
        assert_eq!(with(&|x| x.grant = Some(grant(V::Partial.as_str(), true))), "open");
        assert_eq!(with(&|x| x.grant = Some(grant(V::Green.as_str(), false))), "ok");
    }

    #[test]
    fn a_day_named_for_a_check_is_taken_to_its_last_second() {
        let at = end_of("2026-12-28").expect("a day");
        assert_eq!(crate::when::when(at), "2026-12-28 23:59:59");
        assert_eq!(end_of("not a day"), None);
    }
}
