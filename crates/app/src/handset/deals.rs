use zikaron::json::Value;
use zikaron_ui::{datepick, lasts};

use super::facts::{self, body_of};
use crate::grantx::{Badge, Row};
use crate::lang::{fill1, fill2, t, Key};
use crate::shell::Shell;
use crate::shown::grants::{custom_window, lasts_from, lasts_to, parts_of, span_of, GRANT_LASTS, GRANT_START};
use crate::shown::{self, b, list, obj, opt, s, text};

pub const SOON: u64 = 30 * 86_400;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cells {
    pub days: u32,
    pub none: bool,
    pub day: String,
    pub at: [String; 2],
    pub lasts: [String; 3],
    pub end: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Span {
    pub from: String,
    pub to: String,
    pub lasts: [String; 3],
    pub start_why: [String; 2],
    pub lasts_why: [String; 3],
    pub missing: bool,
}

impl Span {
    pub fn bad(&self) -> bool {
        self.missing || self.start_why.iter().chain(&self.lasts_why).any(|w| !w.is_empty())
    }
}

fn over<const N: usize>(cells: &[String; N], table: &[(Key, u64, u64); N]) -> [String; N] {
    let bad = match lasts::read(cells, &parts_of(table)) {
        lasts::Read::Over(which) => which,
        _ => Vec::new(),
    };
    std::array::from_fn(|i| if bad.get(i).copied().unwrap_or(false) { fill2(Key::CliLastsAtMost, t(table[i].0), &table[i].1.to_string()) } else { String::new() })
}

pub fn span(chain_now: Option<u64>, clock: u64, c: &Cells) -> Span {
    if c.days > 0 {
        let (from, to) = span_of(c.days, chain_now, None);
        return Span { from, to, lasts: c.lasts.clone(), ..Span::default() };
    }
    if c.none {
        return Span { lasts: c.lasts.clone(), ..Span::default() };
    }
    let zone = crate::when::zone();
    let today = shown::grants::ymd(chain_now.unwrap_or(clock));
    let start_why = over(&c.at, &GRANT_START);
    let lasts = datepick::parse(&c.end).and_then(|end| lasts_to(&c.day, &c.at, end, today, zone)).unwrap_or_else(|| c.lasts.clone());
    let start = shown::grants::custom_start(&c.day, &c.at, today, zone);
    let table = start.map_or(GRANT_LASTS, lasts_from);
    let lasts_why = over(&lasts, &table);
    let window = custom_window(&c.day, &c.at, &lasts, today, zone);
    let (from, to) = window.map(|(a, b)| (a.to_string(), b.to_string())).unwrap_or_default();
    Span { from, to, missing: window.is_none(), lasts, start_why, lasts_why }
}

pub fn span_out(x: &Span, window: Option<(u64, u64)>) -> Value {
    let side = |at: Option<u64>| opt(at, |at| obj(vec![("day", s(crate::when::day(at))), ("hm", s(crate::when::when(at).chars().skip(11).take(5).collect::<String>()))]));
    obj(vec![
        ("from", s(&x.from)),
        ("to", s(&x.to)),
        ("lasts", list(&x.lasts, s)),
        ("startWhy", list(&x.start_why, s)),
        ("lastsWhy", list(&x.lasts_why, s)),
        ("missing", b(x.missing)),
        ("bad", b(x.bad())),
        ("start", side(window.map(|(a, _)| a))),
        ("end", side(window.map(|(_, b)| b))),
        ("for", text(window.map(|(a, b)| lasting(b.saturating_sub(a))))),
    ])
}

fn lasting(secs: u64) -> String {
    shown::grants::lasts_of(secs)
        .iter()
        .zip(GRANT_LASTS)
        .filter(|(n, _)| *n != "0")
        .map(|(n, (k, _, _))| format!("{n} {}", t(k)))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn days_left(now: u64, to: u64) -> Option<String> {
    let today = to.saturating_sub(now) < 86_400 && crate::when::day(now) == crate::when::day(to);
    (!today).then(|| shown::held::days_of(to.saturating_sub(now).max(1)))
}

pub fn left(now: Option<u64>, window: Option<(u64, u64)>) -> Option<String> {
    let (now, (a, z)) = (now?, window?);
    if now < a || now > z || z - now > SOON {
        return None;
    }
    Some(days_left(now, z).map_or_else(|| t(Key::GrantEndsToday).to_string(), |days| fill1(Key::U4EndsInDays, &days)))
}

pub fn name_of(sh: &Shell, address: &str) -> Option<String> {
    let a = crate::lastread::issuer_form(address);
    sh.settings.issuer_notes.iter().find(|(x, n)| *x == a && !n.trim().is_empty()).map(|(_, n)| n.clone())
}

fn record_of<'a>(sh: &'a Shell, work: &str) -> Option<&'a crate::ledgerx::Row> {
    let (rows, _) = sh.rows.as_ref()?;
    rows.iter().find(|r| r.kind == zikaron_glue::book::Kind::History && r.work.as_deref().is_some_and(|w| w.eq_ignore_ascii_case(work)))
}

fn word(v: Option<&Value>, k: &str) -> Option<String> {
    v?.member(k).and_then(Value::as_str).filter(|x| !x.trim().is_empty()).map(str::to_string)
}

fn row_more(sh: &Shell, g: &Row) -> Value {
    let now = sh.chain_now();
    obj(vec![
        ("label", text(name_of(sh, &g.grantee))),
        ("left", text((g.badge(now) == Badge::Live).then(|| left(now, g.window)).flatten())),
        ("superseded", b(g.superseded_by.is_some())),
        ("name", s(seat_name(sh, &g.work, &g.id))),
        ("up", text(up_state(sh, &g.id))),
    ])
}

pub fn work_named(sh: &Shell, work: &str) -> Option<String> {
    word(Some(&facts::one(sh, &record_of(sh, work)?.id)), "name")
}

fn seat_name(sh: &Shell, work: &str, id: &str) -> String {
    if sh.settings.role == crate::roles::Role::Author {
        return shown::seen(sh).work_label(work);
    }
    let up = word(body_of(sh, id).as_ref(), "upstream");
    let held = up.and_then(|up| sh.held.as_ref()?.iter().find(|h| h.id.eq_ignore_ascii_case(&up)).map(|h| h.id.clone()));
    held.map_or_else(|| shown::seen(sh).work_label(work), |h| shown::seen(sh).held_record_name(&h))
}

fn up_state(sh: &Shell, id: &str) -> Option<&'static str> {
    if sh.settings.role == crate::roles::Role::Author {
        return None;
    }
    let up = word(body_of(sh, id).as_ref(), "upstream")?;
    let card = sh.cards.as_ref()?.0.iter().find(|c| c.id.eq_ignore_ascii_case(&up))?;
    card.revoked().then(|| t(Key::UpstreamRevokedHere))
}

fn renews(sh: &Shell, g: &Row) -> bool {
    let record = record_of(sh, &g.work).is_some_and(|r| !sh.rows.as_ref().is_some_and(|(rows, _)| crate::retractx::read(rows).is_deleted(&r.id)));
    record && !g.revoked && !g.unnoticed && g.superseded_by.is_none() && matches!(g.badge(sh.chain_now()), Badge::Live | Badge::Expired | Badge::Unknown)
}

pub fn sends(sh: &Shell, grant: &str) -> bool {
    let pile = sh.home.as_ref().and_then(|h| h.ledger().ok()).and_then(|l| l.pile().ok());
    pile.is_some_and(|p| crate::sendx::withdrawal_of(&p.items, grant).is_some())
}

pub fn detail(sh: &Shell, id: &str) -> Value {
    let Some(g) = sh.grants.as_ref().and_then(|g| g.iter().find(|g| g.id.eq_ignore_ascii_case(id))) else { return Value::Null };
    let body = body_of(sh, &g.id);
    let now = sh.chain_now();
    let record = record_of(sh, &g.work);
    obj(vec![
        ("one", facts::one(sh, &g.id)),
        ("grantee", s(&g.grantee)),
        ("label", text(name_of(sh, &g.grantee))),
        ("name", s(seat_name(sh, &g.work, &g.id))),
        ("badge", s(shown::grants::badge_kind(g.badge(now)))),
        ("badgeSaid", s(t(shown::words::badge_key(g.badge(now))))),
        ("left", text((g.badge(now) == Badge::Live).then(|| left(now, g.window)).flatten())),
        ("window", opt(g.window, |(a, z)| obj(vec![("said", s(shown::grants::span_say(g.window))), ("for", s(lasting(z.saturating_sub(a))))]))),
        ("workEntry", text(record.map(|r| r.id.clone()))),
        ("work", s(&g.work)),
        ("terms", s(&g.terms)),
        ("doc", text(g.doc_name.as_ref())),
        ("docKept", b(g.doc.is_some())),
        ("exclusive", b(g.exclusive)),
        ("scope", text(word(body.as_ref(), "scope_md"))),
        ("upstream", text(word(body.as_ref(), "upstream"))),
        ("up", text(up_state(sh, &g.id))),
        ("superseded", b(g.superseded_by.is_some())),
        ("sends", b(!g.revoked && sends(sh, &g.id))),
        ("renews", b(renews(sh, g))),
        ("original", original(sh, &g.work)),
    ])
}

pub const PACKAGE: u64 = zikaron_glue::container::MAX_TOTAL;

pub fn original(sh: &Shell, work: &str) -> Value {
    let Some(r) = record_of(sh, work) else { return Value::Null };
    let deleted = sh.rows.as_ref().is_some_and(|(rows, _)| crate::retractx::read(rows).is_deleted(&r.id));
    let row = facts::kept().row(work);
    let here = row.as_ref().is_some_and(crate::originals::here) && !deleted;
    let whole = row.as_ref().is_some_and(|o| !o.dir);
    let large = row.as_ref().is_some_and(|o| o.size > PACKAGE);
    let why = if !here || !whole { Some(t(Key::KitOriginalGone)) } else { large.then(|| t(Key::OriginalTooLarge)) };
    obj(vec![("content", s(work)), ("name", text(row.as_ref().map(|o| o.name.clone()))), ("size", text(row.as_ref().map(|o| shown::words::size_say(o.size)))), ("ok", b(why.is_none())), ("why", text(why))])
}

pub struct Pick<'a> {
    pub query: &'a str,
    pub range: (String, String),
}

fn works(sh: &Shell, p: &Pick<'_>) -> Value {
    let seen = shown::seen(sh);
    let lines = seen.work_lines();
    let shown: Vec<_> = lines.iter().rev().filter(|w| shown::words::matches(p.query, &[&w.name, &w.work, &format!("#{}", w.seq)]) && crate::when::within(w.row.anchored_at, &p.range.0, &p.range.1)).collect();
    let kept = facts::kept();
    list(shown, |w| {
        let (open, why) = shown::grants::work_why(w);
        let said = why.map(|(w, _)| w).or_else(|| (!open).then(|| t(Key::V2StateLanded)));
        obj(vec![
            ("id", s(&w.id)),
            ("work", s(&w.work)),
            ("name", s(&w.name)),
            ("open", b(open)),
            ("gone", b(w.deleted.is_some())),
            ("why", text(said)),
            ("first", text(w.row.anchored_at.map(crate::when::when))),
            ("original", facts::original_of(&kept, &w.row)),
        ])
    })
}

pub struct View<'a> {
    pub query: &'a str,
    pub range: (String, String),
    pub open: &'a str,
    pub pick: Pick<'a>,
    pub span: Option<(Span, Option<(u64, u64)>)>,
    pub revoking: Option<(&'a str, u8)>,
}

pub fn kind(read: bool, whole: usize, shown: usize) -> Value {
    s(match (read, whole, shown) {
        (false, ..) => "unread",
        (true, 0, _) => "none",
        (true, _, 0) => "nohit",
        _ => "some",
    })
}

pub fn out(sh: &Shell, v: &View<'_>) -> Value {
    let seen = shown::seen(sh);
    let all = sh.grants.as_deref();
    let rows = seen.grants(v.query, &v.range).rows;
    let on = |id: &str| all.unwrap_or_default().iter().find(|g| g.id.eq_ignore_ascii_case(id));
    let people = seen.recent_addresses();
    obj(vec![
        ("kind", kind(all.is_some(), all.map_or(0, <[Row]>::len), rows.len())),
        ("rows", Value::Obj(rows.iter().filter_map(|r| on(&r.id).map(|g| (g.id.clone(), row_more(sh, g)))).collect())),
        ("one", detail(sh, v.open)),
        ("works", works(sh, &v.pick)),
        ("worksRead", b(sh.rows.is_some())),
        ("worksAll", shown::len(seen.work_lines().len())),
        ("people", list(people, |a| obj(vec![("label", text(name_of(sh, &a))), ("address", s(a))]))),
        ("span", opt(v.span.as_ref(), |(x, w)| span_out(x, *w))),
        ("clash", list(&sh.clash, |g| obj(vec![("id", s(&g.id)), ("label", text(name_of(sh, &g.grantee))), ("grantee", s(&g.grantee)), ("span", s(shown::grants::span_say(g.window)))]))),
        ("clashHalf", b(sh.clash.is_empty() && sh.clash_unsettled > 0)),
        ("clashes", shown::len(sh.clash.len())),
        ("moving", b(sh.tasks.in_flight(crate::task::Kind::Gate))),
        ("revoking", opt(v.revoking, |(id, step)| obj(vec![("id", s(id)), ("step", shown::len(usize::from(step)))]))),
    ])
}

pub struct Renewal {
    pub out: Value,
}

pub fn renewal(sh: &Shell, grant: &str, room: impl FnOnce() -> Result<String, String>) -> Result<Renewal, String> {
    let not = || super::act::not_taken("renew");
    let g = sh.grants.as_ref().and_then(|g| g.iter().find(|g| g.id.eq_ignore_ascii_case(grant))).filter(|g| renews(sh, g)).ok_or_else(not)?.clone();
    let body = body_of(sh, &g.id).ok_or_else(not)?;
    let home = sh.home.as_ref().ok_or_else(not)?;
    let now = sh.chain_now();
    let start = starts(now.unwrap_or((sh.clock)()), g.window);
    let zone = crate::when::zone();
    let (day, at, lasts) = shown::grants::custom_of((start, start + 30 * 86_400), zone);
    let kept = crate::termsx::record(home, &g.id).ok().flatten().and_then(|r| crate::termsx::doc_bytes(home, &r).ok().flatten().map(|(_, bytes)| (r.name.clone(), bytes)));
    let file = match kept {
        Some((name, bytes)) => {
            let name = name.or_else(|| g.doc_name.clone()).unwrap_or_else(|| "terms".to_string());
            let at = std::path::Path::new(&room()?).join(crate::shown::width::file_name(&name));
            std::fs::write(&at, &bytes).map_err(|e| format!("{}: {e}", at.display()))?;
            Some((at.display().to_string(), name, bytes.len() as u64))
        }
        None => None,
    };
    let after = g.window.is_some_and(|(_, z)| start > z && now.is_none_or(|n| n <= z));
    Ok(Renewal {
        out: obj(vec![
            ("grantee", s(&g.grantee)),
            ("work", s(&g.work)),
            ("terms", s(&g.terms)),
            ("scope", s(word(Some(&body), "scope_md").unwrap_or_default())),
            ("upstream", s(word(Some(&body), "upstream").unwrap_or_default())),
            ("exclusive", b(g.exclusive)),
            ("day", s(day)),
            ("at", list(&at, s)),
            ("lasts", list(&lasts, s)),
            ("after", b(after)),
            ("file", opt(file, |(path, name, size)| obj(vec![("path", s(path)), ("name", s(name)), ("size", s(shown::words::size_say(size)))]))),
        ]),
    })
}

pub fn starts(now: u64, window: Option<(u64, u64)>) -> u64 {
    let from = match window {
        Some((_, end)) if end >= now => end + 1,
        _ => now,
    };
    from.div_ceil(60) * 60
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cells(day: &str, at: [&str; 2], lasts: [&str; 3]) -> Cells {
        Cells { day: day.into(), at: at.map(str::to_string), lasts: lasts.map(str::to_string), ..Cells::default() }
    }

    #[test]
    fn a_window_off_its_cells_is_said_and_never_taken_for_no_window() {
        let now = Some(1_790_000_000);
        let good = span(now, 0, &cells("2026-10-03", ["10", "30"], ["33", "", ""]));
        assert!(!good.bad() && good.from.parse::<u64>().unwrap_or(0) + 33 * 86_400 == good.to.parse::<u64>().unwrap_or(0));
        let long = span(now, 0, &cells("2026-10-03", ["25", "70"], ["30", "24", ""]));
        assert!(long.bad() && long.from.is_empty(), "victim: a grant signed with no end because an hour was mistyped");
        assert_eq!((long.start_why.iter().filter(|w| !w.is_empty()).count(), long.lasts_why[1].is_empty()), (2, false));
        let empty = span(now, 0, &cells("2026-10-03", ["", ""], ["", "", ""]));
        assert!(empty.missing && empty.bad());
        let none = span(now, 0, &Cells { none: true, ..Cells::default() });
        assert!(!none.bad() && none.from.is_empty());
        let thirty = span(now, 0, &Cells { days: 30, ..Cells::default() });
        assert_eq!((thirty.from.as_str(), thirty.to.as_str()), ("1790000000", "1792592000"));
        assert!(span(None, 5, &Cells { days: 30, ..Cells::default() }).from.is_empty(), "no chain time, no preset");
        let picked = span(now, 0, &Cells { end: "2026-11-05".into(), ..cells("2026-10-03", ["10", "30"], ["1", "", ""]) });
        assert_eq!(picked.lasts[0], "33", "a day picked writes the length");
    }

    #[test]
    fn a_renewal_starts_after_the_old_one_and_within_a_minute() {
        for sec in [0, 1, 59] {
            let end = 1_790_000_040 - 1_790_000_040 % 60 + sec;
            let start = starts(end - 86_400, Some((1, end)));
            assert!(start > end && start - end <= 60 && start % 60 == 0, "victim: a renewal refused by the very grant it renews, or a gap left between the two: {end} {start}");
        }
        assert_eq!(starts(1_790_000_001, Some((1, 5))), 1_790_000_040, "one that has ended starts now, at the next whole minute");
        assert_eq!(starts(1_790_000_001, None), 1_790_000_040);
    }

    #[test]
    fn what_is_left_is_said_in_the_last_thirty_days_only() {
        let day = 86_400;
        let end = 1_790_000_000;
        assert_eq!(left(Some(end - 6 * day), Some((1, end))), Some(fill1(Key::U4EndsInDays, "6")));
        assert_eq!(left(Some(end - 31 * day), Some((1, end))), None);
        assert_eq!(left(Some(end - 10), Some((1, end))), Some(t(Key::GrantEndsToday).to_string()));
        assert_eq!(left(Some(end + 1), Some((1, end))), None);
        assert_eq!(left(None, Some((1, end))), None);
    }
}
