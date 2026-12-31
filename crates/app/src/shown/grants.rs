use super::words::{badge_key, badge_tone, exclusive_key, first_anchor_say, head_tail, lamp_label, lamp_mark, lamp_pill, matches, type_words, window_long};
use super::{b, datepick, details, lasts, list, marked, obj, opt, s, shade, state, text, Mark, PillTone, Seen, Val};
use crate::lang::{fill1, fill2, t, Key};
use crate::ledgerx::Lamp;
use zikaron::json::Value;

pub fn ymd(secs: u64) -> datepick::Day {
    ymd_in(crate::when::zone(), secs)
}

fn ymd_in(zone: crate::when::Zone, secs: u64) -> datepick::Day {
    datepick::parse(&crate::when::day_in(zone, secs)).unwrap_or((1970, 1, 1))
}

fn month_short(m: u32) -> &'static str {
    const MONTHS: [Key; 12] = [
        Key::MonthShort1,
        Key::MonthShort2,
        Key::MonthShort3,
        Key::MonthShort4,
        Key::MonthShort5,
        Key::MonthShort6,
        Key::MonthShort7,
        Key::MonthShort8,
        Key::MonthShort9,
        Key::MonthShort10,
        Key::MonthShort11,
        Key::MonthShort12,
    ];
    t(MONTHS[(m.clamp(1, 12) - 1) as usize])
}

pub fn span_say(w: Option<(u64, u64)>) -> String {
    window_long(w, crate::when::zone())
}

pub fn days_say(a: u64, b: u64) -> String {
    match b.saturating_sub(a).div_ceil(86_400) {
        1 => t(Key::SpanOneDay).to_string(),
        n => fill1(Key::SpanDays, &n.to_string()),
    }
}

fn days_from_civil((y, m, d): datepick::Day) -> i64 {
    let y = i64::from(if m <= 2 { y - 1 } else { y });
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = i64::from(if m > 2 { m - 3 } else { m + 9 });
    let doy = (153 * mp + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn local_in(zone: crate::when::Zone, at: u64) -> i64 {
    let shown = crate::when::when_in(zone, at);
    let num = |a: usize, b: usize| shown.get(a..b).and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
    days_from_civil(ymd_in(zone, at)) * 86_400 + num(11, 13) * 3600 + num(14, 16) * 60 + num(17, 19)
}

fn at_local(day: datepick::Day, of_day: u64, zone: crate::when::Zone) -> u64 {
    let here = days_from_civil(day) * 86_400 + of_day as i64;
    let offset = |at: i64| local_in(zone, at.max(0) as u64) - at.max(0);
    let first = here - offset(here);
    (here - offset(first)).max(0) as u64
}

pub const GRANT_START: [(Key, u64, u64); 2] = [(Key::GrantHour, 23, 3_600), (Key::GrantMinute, 59, 60)];

pub const GRANT_LASTS: [(Key, u64, u64); 3] = [(Key::CliLastsDays, zikaron::json::MAX_INT / 86_400, 86_400), (Key::CliLastsHours, 23, 3_600), (Key::CliLastsMinutes, 59, 60)];

pub fn lasts_from(start: u64) -> [(Key, u64, u64); 3] {
    let tail: u64 = GRANT_LASTS[1..].iter().map(|(_, most, unit)| most * unit).sum();
    let mut table = GRANT_LASTS;
    table[0].1 = zikaron::json::MAX_INT.saturating_sub(start).saturating_sub(tail) / GRANT_LASTS[0].2;
    table
}

pub fn parts_of<const N: usize>(table: &[(Key, u64, u64); N]) -> [(u64, u64); N] {
    table.map(|(_, most, unit)| (most, unit))
}

pub fn custom_start(day: &str, at: &[String; 2], today: datepick::Day, zone: crate::when::Zone) -> Option<u64> {
    use lasts::Read;
    let of_day = match lasts::read(at, &parts_of(&GRANT_START)) {
        Read::Empty => 0,
        Read::Total(n) => n,
        Read::Over(_) => return None,
    };
    Some(at_local(datepick::parse(day).unwrap_or(today), of_day, zone))
}

pub fn custom_window(day: &str, at: &[String; 2], lasts: &[String; 3], today: datepick::Day, zone: crate::when::Zone) -> Option<(u64, u64)> {
    let start = custom_start(day, at, today, zone)?;
    match lasts::read(lasts, &parts_of(&lasts_from(start))) {
        lasts::Read::Total(n) if n > 0 => Some((start, start + n)),
        _ => None,
    }
}

pub fn lasts_of(n: u64) -> [String; 3] {
    [(n / 86_400).to_string(), (n % 86_400 / 3_600).to_string(), (n % 3_600 / 60).to_string()]
}

pub fn lasts_to(day: &str, at: &[String; 2], end: datepick::Day, today: datepick::Day, zone: crate::when::Zone) -> Option<[String; 3]> {
    let start = custom_start(day, at, today, zone)?;
    let local_of = |at: u64| local_in(zone, at);
    let stop = at_local(end, local_of(start).rem_euclid(86_400) as u64, zone);
    (stop > start).then(|| lasts_of(stop - start))
}

pub fn custom_of((a, b): (u64, u64), zone: crate::when::Zone) -> (String, [String; 2], [String; 3]) {
    let of_day = local_in(zone, a).rem_euclid(86_400) as u64;
    (datepick::fmt(ymd_in(zone, a)), [(of_day / 3_600).to_string(), (of_day % 3_600 / 60).to_string()], lasts_of(b.saturating_sub(a)))
}

fn block_words(secs: u64, cross: bool) -> (String, String) {
    let (y, m, d) = ymd(secs);
    let month = if cross { fill2(Key::SpanBlockYear, month_short(m), &y.to_string()) } else { month_short(m).to_string() };
    (month, d.to_string())
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Replaces,
    ReplacedBy,
}

pub fn other_of<'a>(all: &'a [crate::grantx::Row], g: &crate::grantx::Row) -> Option<(Side, String, Option<&'a crate::grantx::Row>)> {
    let (side, id) = match (&g.supersedes, &g.superseded_by) {
        (Some(x), _) => (Side::Replaces, x.clone()),
        (None, Some(x)) => (Side::ReplacedBy, x.clone()),
        (None, None) => return None,
    };
    let row = all.iter().find(|r| r.id.eq_ignore_ascii_case(&id));
    Some((side, id, row))
}

pub fn link_say(all: &[crate::grantx::Row], g: &crate::grantx::Row) -> Option<String> {
    let (side, id, row) = other_of(all, g)?;
    let no = row.map(|r| format!("#{}", r.seq)).unwrap_or_else(|| head_tail(&id));
    Some(fill1(if side == Side::Replaces { Key::GrantReplacesNo } else { Key::GrantReplacedByNo }, &no))
}

pub fn revoke_also(all: &[crate::grantx::Row], g: &crate::grantx::Row, story: bool) -> Option<String> {
    let (side, _, row) = other_of(all, g)?;
    let key = match (side, story) {
        (Side::Replaces, false) => Key::RevokeAlsoReplaced,
        (Side::ReplacedBy, false) => Key::RevokeAlsoReplacing,
        (Side::Replaces, true) => Key::StoryAlsoReplaced,
        (Side::ReplacedBy, true) => Key::StoryAlsoReplacing,
    };
    Some(fill1(key, &format!("#{}", row?.seq)))
}

pub fn work_why(w: &super::works::WorkLine) -> (bool, Option<(&'static str, PillTone)>) {
    use crate::ledgerx::Lamp;
    match (w.deleted, w.lamp) {
        (Some(_), _) => (false, Some((t(Key::V2Deleted), PillTone::Grey))),
        (None, Lamp::Anchored) => (true, None),
        (None, Lamp::Submitted | Lamp::Included) => (false, Some((t(Key::V2OnChainWait), PillTone::Warn))),
        (None, Lamp::Remembered | Lamp::RememberedStale) => (false, Some((t(Key::V2AwaitThisCheck), PillTone::Warn))),
        (None, _) => (false, None),
    }
}

pub struct GrantRow {
    pub id: String,
    pub work: String,
    pub link: Option<String>,
    pub grantee: String,
    pub span: String,
    pub no: String,
    pub badge: crate::grantx::Badge,
    pub lamp: Lamp,
}

pub struct Grants {
    pub empty: Option<bool>,
    pub rows: Vec<GrantRow>,
    pub migratable: usize,
}

impl Grants {
    pub fn empty_said(&self) -> &'static str {
        match self.empty {
            None => t(Key::WbNotRead),
            Some(true) => t(Key::U3NoGrants),
            Some(false) => t(Key::SearchNone),
        }
    }
}

pub struct Other {
    pub side: Side,
    pub id: String,
    pub row: Option<(u64, String)>,
}

impl Other {
    pub fn label(&self) -> &'static str {
        t(if self.side == Side::Replaces { Key::GrantReplaces } else { Key::GrantReplacedBy })
    }

    pub fn line(&self) -> String {
        match &self.row {
            Some((seq, _)) => format!("#{seq} \u{b7} {}", head_tail(&self.id)),
            None => head_tail(&self.id),
        }
    }
}

pub enum OnChain {
    Queued(String),
    At(String),
    Waiting,
}

pub struct GrantDetail {
    pub id: String,
    pub record: String,
    pub sub: String,
    pub grantee: String,
    pub window: Option<(u64, u64)>,
    pub exclusive: String,
    pub doc: Option<String>,
    pub other: Option<Other>,
    pub on_chain: OnChain,
    pub lamp: Lamp,
    pub pills: Vec<(String, PillTone, bool)>,
    pub history: Option<String>,
    pub live: bool,
    pub details: Vec<(&'static str, Val)>,
}

pub struct Form<'a> {
    pub grantee: &'a str,
    pub work: &'a str,
    pub terms: &'a str,
    pub upstream: &'a str,
    pub scope: &'a str,
    pub exclusive: bool,
    pub from: &'a str,
    pub to: &'a str,
    pub days: u32,
    pub terms_file: Option<&'a str>,
}

pub struct Judged {
    pub grantee_mixed: bool,
    pub terms_mixed: bool,
    pub upstream_mixed: bool,
    pub grantee_shape: bool,
    pub ready: bool,
    pub why: String,
    pub window: Option<(u64, u64)>,
    pub from_words: (String, String),
    pub to_words: (String, String),
    pub between: String,
    pub no_span: Option<&'static str>,
    pub clash: (Mark, String),
    pub more: String,
    pub adv: String,
    pub stale: Option<String>,
}

pub fn span_of(days: u32, chain_now: Option<u64>, custom: Option<(u64, u64)>) -> (String, String) {
    let span = if days > 0 { chain_now.map(|n| (n, n + u64::from(days) * 86_400)) } else { custom };
    span.map(|(a, b)| (a.to_string(), b.to_string())).unwrap_or_default()
}

impl Seen<'_> {
    pub fn grants(&self, query: &str, range: &(String, String)) -> Grants {
        let chain_now = self.shell.chain_now();
        let all = self.shell.grants.as_deref();
        let rows = self.shell.rows.as_ref().map(|(rs, _)| rs.as_slice()).unwrap_or_default();
        let entry = |id: &str| rows.iter().find(|r| r.id.eq_ignore_ascii_case(id));
        let shown = all
            .unwrap_or_default()
            .iter()
            .rev()
            .filter(|row| {
                let badge = row.badge(chain_now);
                let link = all.and_then(|a| link_say(a, row)).unwrap_or_default();
                matches(query, &[&row.grantee, &self.work_label(&row.work), &row.work, t(badge_key(badge)), &format!("#{}", row.seq), &link])
            })
            .filter(|row| crate::when::within(entry(&row.id).and_then(|r| r.anchored_at), &range.0, &range.1))
            .map(|g| GrantRow {
                id: g.id.clone(),
                work: self.work_label(&g.work),
                link: all.and_then(|a| link_say(a, g)),
                grantee: g.grantee.clone(),
                span: span_say(g.window),
                no: format!("#{}", g.seq),
                badge: g.badge(chain_now),
                lamp: rows.iter().find(|r| r.id == g.id).map(|r| r.lamp).unwrap_or(Lamp::Queued),
            })
            .collect();
        Grants { empty: all.map(<[crate::grantx::Row]>::is_empty), rows: shown, migratable: all.map(|g| g.iter().filter(|r| r.migratable(chain_now)).count()).unwrap_or(0) }
    }

    pub fn grant(&self, row: &crate::ledgerx::Row) -> GrantDetail {
        let g = self.shell.grants.as_ref().and_then(|g| g.iter().find(|x| x.id == row.id));
        let badge = g.map(|x| x.badge(self.shell.chain_now()));
        let at = self.remembered_at();
        let record = g.map(|x| self.work_label(&x.work)).unwrap_or_else(|| t(Key::WbNotRead).to_string());
        let all: &[crate::grantx::Row] = self.shell.grants.as_deref().unwrap_or_default();
        let other = g.and_then(|x| other_of(all, x)).map(|(side, id, r)| Other { side, id, row: r.map(|r| (r.seq, r.id.clone())) });
        let inq = self.shell.queue.items.iter().filter(|q| !q.step.in_flight()).any(|q| q.id == row.id);
        let hero = |l: Lamp| {
            let (tone, live) = lamp_pill(l);
            (lamp_label(l, false, at), tone, live)
        };
        let mut pills = vec![hero(row.lamp)];
        pills.extend(badge.map(|b| (t(badge_key(b)).to_string(), badge_tone(b), false)));
        let grantee = g.map(|x| x.grantee.clone()).unwrap_or_default();
        let mut kv_rows = vec![
            (t(Key::U3ToWhom), Val::mono(grantee.clone())),
            (t(Key::U3TermsHash), Val::mono(g.map(|x| x.terms.clone()).unwrap_or_default())),
            (t(Key::DetailPick), Val::mono(row.id.clone())),
            (t(Key::U3RawType), Val::text(t(type_words(row).0))),
            (t(Key::U3RawSeq), Val::figure(row.seq.to_string())),
            (t(Key::EntryAuthor), Val::mono(row.author.clone())),
            (t(Key::EntryPrev), row.prev.clone().map(Val::mono).unwrap_or_else(|| Val::text(t(Key::None_)))),
            (t(Key::CanonBytes), Val::figure(row.bytes.to_string())),
        ];
        if let Some((chain, tx)) = row.tx.clone() {
            kv_rows.push((t(Key::AnchorTx), Val::mono(format!("{chain} \u{b7} {tx}"))));
        }
        if let Some(x) = g.and_then(|x| x.supersedes.clone()) {
            kv_rows.push((t(Key::GrantReplaces), Val::mono(x)));
        }
        let history = self.shell.story.as_ref().filter(|(a, _, _)| a.eq_ignore_ascii_case(&row.id)).map(|(_, _, revs)| {
            if revs.is_empty() {
                return t(Key::StoryNone).to_string();
            }
            let rows_all: &[crate::ledgerx::Row] = self.shell.rows.as_ref().map(|(r, _)| r.as_slice()).unwrap_or_default();
            let mut said: Vec<String> = revs
                .iter()
                .map(|(id, _)| {
                    let r = rows_all.iter().find(|x| x.id.eq_ignore_ascii_case(id));
                    let said = fill1(Key::StoryRevokedBy, &r.map(|x| x.seq.to_string()).unwrap_or_default());
                    format!("{said} \u{b7} {}", first_anchor_say(r.and_then(|x| x.anchored_at)))
                })
                .collect();
            said.extend(g.and_then(|x| revoke_also(all, x, true)));
            said.join(t(Key::ListJoin))
        });
        GrantDetail {
            id: row.id.clone(),
            record,
            sub: format!("#{} \u{b7} {}", row.seq, t(Key::KindGrant)),
            grantee,
            window: g.and_then(|x| x.window),
            exclusive: g.map(|x| t(exclusive_key(x.exclusive_from)).to_string()).unwrap_or_else(|| t(Key::WbNotRead).to_string()),
            doc: g.and_then(|x| x.doc_name.clone()),
            other,
            on_chain: match (row.anchored_at, inq) {
                (_, true) => OnChain::Queued(lamp_label(row.lamp, true, at)),
                (Some(x), false) => OnChain::At(crate::when::when(x)),
                (None, false) => OnChain::Waiting,
            },
            lamp: row.lamp,
            pills,
            history,
            live: g.map(|x| !x.revoked).unwrap_or(false),
            details: kv_rows,
        }
    }

    pub fn grant_form(&self, f: &Form<'_>) -> Judged {
        let chain_now = self.shell.chain_now();
        let mixed = |x: &str| x.trim().strip_prefix("0x").map(|h| h.bytes().any(|b| b.is_ascii_uppercase())).unwrap_or(false);
        let (grantee_mixed, terms_mixed, upstream_mixed) = (mixed(f.grantee), mixed(f.terms), mixed(f.upstream));
        let grantee_shape = crate::grantx::grantee_shape_bad(f.grantee);
        let need: Vec<&str> = [(f.grantee.trim().is_empty(), Key::U3ToWhom), (f.work.trim().is_empty(), Key::U3Work), (f.terms.trim().is_empty(), Key::U3TermsFile)]
            .into_iter()
            .filter(|(missing, _)| *missing)
            .map(|(_, k)| t(k))
            .collect();
        let why = if grantee_mixed || terms_mixed || upstream_mixed {
            t(Key::U3AddrMixedCase).to_string()
        } else if grantee_shape {
            t(Key::KitToWhyAddress).to_string()
        } else if !need.is_empty() {
            fill1(Key::GrantStillNeed, &need.join(t(Key::ListJoin)))
        } else if f.days > 0 && chain_now.is_none() {
            t(Key::U3NoChainTimeForPreset).to_string()
        } else {
            String::new()
        };
        let window = match (f.from.trim().parse::<u64>(), f.to.trim().parse::<u64>()) {
            (Ok(a), Ok(b)) => Some((a, b)),
            _ => None,
        };
        let custom = f.days == 0;
        let cross = window.is_some_and(|(a, b)| ymd(a).0 != ymd(b).0);
        let cell_words = |s: &str| s.trim().parse::<u64>().ok().map(|x| block_words(x, cross)).unwrap_or_else(|| (String::new(), "\u{2013}".to_string()));
        let n = self.shell.clash.len();
        let (fs, ts) = (f.from.trim(), f.to.trim());
        let window_ok = (fs.is_empty() && ts.is_empty()) || (fs.parse::<u64>().is_ok() && ts.parse::<u64>().is_ok());
        let waiting = self.shell.clash_unsettled;
        let clash = if f.work.trim().is_empty() || !window_ok {
            (Mark::Todo, t(Key::U3ClashNotYet).to_string())
        } else if n == 0 && waiting > 0 {
            (Mark::Warn, fill1(Key::U3ClashUnsettled, &waiting.to_string()))
        } else {
            (if n == 0 { Mark::Ok } else { Mark::Bad }, fill1(Key::U3ClashLine, &n.to_string()))
        };
        let more = [
            t(if f.exclusive { Key::ExclusiveMark } else { Key::GrantSumNonExclusive }).to_string(),
            if f.upstream.trim().is_empty() { t(Key::GrantSumNoUpstream).to_string() } else { head_tail(f.upstream.trim()) },
            t(if f.scope.trim().is_empty() { Key::GrantSumNoScope } else { Key::GrantSumScope }).to_string(),
        ]
        .join(" \u{b7} ");
        let from_card = f.terms_file.map(|x| x == f.terms.trim()).unwrap_or(false);
        let adv = if from_card {
            t(Key::U3TermsFilled).to_string()
        } else if f.terms.trim().is_empty() {
            t(Key::SetNone).to_string()
        } else {
            head_tail(f.terms.trim())
        };
        let stale = match (chain_now, self.shell.failed.contains_key(&crate::task::Kind::ChainTime), self.shell.tasks.in_flight(crate::task::Kind::ChainTime)) {
            (Some(at), true, false) => Some(fill1(Key::GrantChainTimeStale, &crate::when::day(at))),
            _ => None,
        };
        Judged {
            grantee_mixed,
            terms_mixed,
            upstream_mixed,
            grantee_shape,
            ready: crate::grantx::draft_ready(f.grantee, f.work, f.terms, f.upstream, f.days, chain_now),
            why,
            window,
            from_words: cell_words(f.from),
            to_words: cell_words(f.to),
            between: window.map(|(a, b)| days_say(a, b)).unwrap_or_default(),
            no_span: match window {
                Some(_) => None,
                None if !custom && chain_now.is_none() => Some(t(Key::U3NoChainTimeForPreset)),
                None if !custom => Some(t(Key::CountdownNoWindow)),
                None => None,
            },
            clash,
            more,
            adv,
            stale,
        }
    }

    pub fn anchor_key(&self) -> Key {
        if self.shell.settings.auto_anchor {
            Key::AnchorNowKey
        } else {
            Key::AddToLedgerKey
        }
    }
}

pub fn row_out(r: &GrantRow, at: Option<u64>) -> Value {
    obj(vec![
        ("id", s(&r.id)),
        ("work", s(&r.work)),
        ("link", text(r.link.as_ref())),
        ("grantee", s(&r.grantee)),
        ("span", s(&r.span)),
        ("no", s(&r.no)),
        ("state", state(t(badge_key(r.badge)), shade(badge_tone(r.badge)), badge_kind(r.badge))),
        ("onChain", state(lamp_label(r.lamp, false, at), super::mark_shade(lamp_mark(r.lamp)), r.lamp.as_str())),
    ])
}

pub fn badge_kind(b: crate::grantx::Badge) -> &'static str {
    match b {
        crate::grantx::Badge::Live => "live",
        crate::grantx::Badge::Expired => "expired",
        crate::grantx::Badge::NotYet => "notYet",
        crate::grantx::Badge::Revoked => "revoked",
        crate::grantx::Badge::Unnoticed => "unnoticed",
        crate::grantx::Badge::Unknown => "unknown",
    }
}

pub fn detail_out(d: &GrantDetail) -> Value {
    let on_chain = match &d.on_chain {
        OnChain::Queued(w) => obj(vec![("state", state(w, "grey", "queued")), ("send", b(true))]),
        OnChain::At(w) => obj(vec![("state", state(w, super::mark_shade(lamp_mark(d.lamp)), "at"))]),
        OnChain::Waiting => obj(vec![("state", state(&d.pills[0].0, shade(d.pills[0].1), "waiting"))]),
    };
    obj(vec![
        ("id", s(&d.id)),
        ("record", s(&d.record)),
        ("sub", s(&d.sub)),
        ("grantee", s(&d.grantee)),
        ("span", s(span_say(d.window))),
        ("days", text(d.window.map(|(a, b)| days_say(a, b)))),
        ("exclusive", s(&d.exclusive)),
        ("doc", text(d.doc.as_ref())),
        ("other", opt(d.other.as_ref(), |o| obj(vec![("label", s(o.label())), ("said", s(o.line())), ("id", text(o.row.as_ref().map(|(_, id)| id)))]))),
        ("onChain", on_chain),
        ("states", list(&d.pills, |(w, tone, live)| state(w, shade(*tone), if *live { "moving" } else { "still" }))),
        ("history", text(d.history.as_ref())),
        ("revoke", b(d.live)),
        ("details", details(&d.details)),
    ])
}

pub fn form_out(x: &Judged) -> Value {
    let words = |(m, d): &(String, String)| obj(vec![("month", s(m)), ("day", s(d))]);
    obj(vec![
        ("ready", b(x.ready)),
        ("why", s(&x.why)),
        ("granteeWhy", text(if x.grantee_mixed { Some(t(Key::U3AddrMixedCase)) } else { x.grantee_shape.then(|| t(Key::KitToWhyAddress)) })),
        ("termsWhy", text(x.terms_mixed.then(|| t(Key::U3AddrMixedCase)))),
        ("upstreamWhy", text(x.upstream_mixed.then(|| t(Key::U3AddrMixedCase)))),
        ("from", opt(x.window, |(a, _)| super::n(a))),
        ("to", opt(x.window, |(_, b)| super::n(b))),
        ("fromWords", words(&x.from_words)),
        ("toWords", words(&x.to_words)),
        ("between", s(&x.between)),
        ("noSpan", text(x.no_span)),
        ("clash", marked(x.clash.0, &x.clash.1)),
        ("more", s(&x.more)),
        ("terms", s(&x.adv)),
        ("stale", text(x.stale.as_ref())),
    ])
}

pub struct View<'a> {
    pub query: &'a str,
    pub range: (String, String),
    pub open: &'a str,
    pub form: Option<Form<'a>>,
}

pub fn out(shell: &crate::shell::Shell, v: &View<'_>) -> Value {
    let seen = super::seen(shell);
    let at = seen.remembered_at();
    let all = seen.grants(v.query, &v.range);
    let open = shell.rows.as_ref().and_then(|(rows, _)| rows.iter().find(|r| r.kind == zikaron_glue::book::Kind::Grant && r.id.eq_ignore_ascii_case(v.open)));
    obj(vec![
        ("rows", list(&all.rows, |r| row_out(r, at))),
        ("empty", s(all.empty_said())),
        ("migratable", super::len(all.migratable)),
        ("migrate", text((all.migratable > 0).then(|| fill1(Key::MigrateGo, &all.migratable.to_string())))),
        ("detail", opt(open, |r| detail_out(&seen.grant(r)))),
        ("recent", list(seen.recent_addresses(), s)),
        (
            "works",
            list(seen.work_lines(), |w| {
                let (open, why) = work_why(&w);
                obj(vec![
                    ("id", s(&w.id)),
                    ("work", s(&w.work)),
                    ("name", s(&w.name)),
                    ("no", s(format!("#{}", w.seq))),
                    ("first", s(w.row.anchored_at.map(crate::when::when).unwrap_or_else(|| t(Key::V2StateLanded).to_string()))),
                    ("open", b(open)),
                    ("why", opt(why, |(w, tone)| state(w, shade(tone), "why"))),
                ])
            }),
        ),
        ("form", opt(v.form.as_ref(), |f| form_out(&seen.grant_form(f)))),
    ])
}

#[cfg(test)]
mod tests {
    use super::{custom_of, custom_start, custom_window, lasts_from, lasts_of, lasts_to, parts_of};

    fn s3(a: &str, b: &str, c: &str) -> [String; 3] {
        [a.to_string(), b.to_string(), c.to_string()]
    }

    #[test]
    fn an_end_day_writes_the_length_the_window_reads_back() {
        let utc = crate::when::Zone::Utc;
        let at = ["10".to_string(), "30".to_string()];
        let day = 86_400;
        let l = lasts_to("2026-10-03", &at, (2026, 11, 5), (2026, 1, 1), utc).expect("a later day");
        assert_eq!(l, s3("33", "0", "0"));
        let (a, b) = custom_window("2026-10-03", &at, &l, (2026, 1, 1), utc).expect("a window");
        assert_eq!((b - a, crate::when::when_in(utc, b)), (33 * day, "2026-11-05 10:30:00".to_string()));
        assert_eq!(lasts_to("2026-10-03", &at, (2026, 10, 4), (2026, 1, 1), utc), Some(s3("1", "0", "0")), "the day after");
        assert_eq!(lasts_to("2026-10-03", &at, (2026, 10, 3), (2026, 1, 1), utc), None, "the start's own day");
        assert_eq!(lasts_to("2026-10-03", &at, (2026, 9, 30), (2026, 1, 1), utc), None, "a day before the start");
        let far = lasts_to("2026-10-03", &at, (2029, 7, 1), (2026, 1, 1), utc).expect("a later day");
        assert_eq!(far, s3("1002", "0", "0"));
        let (a, b) = custom_window("2026-10-03", &at, &far, (2026, 1, 1), utc).expect("past 999 days: a window, as the command line takes it");
        assert_eq!(b - a, 1002 * day);
        let (a, b) = custom_window("2026-10-03", &at, &s3("3357", "0", "0"), (2026, 1, 1), utc).expect("3357 days");
        assert_eq!((b - a, crate::when::when_in(utc, b)), (3357 * day, "2035-12-12 10:30:00".to_string()), "victim: one who signs a long grant in the window and cannot, though the command line can");
        let start = custom_start("2026-10-03", &at, (2026, 1, 1), utc).expect("a start");
        let most = lasts_from(start)[0].1;
        assert!(custom_window("2026-10-03", &at, &s3(&most.to_string(), "23", "59"), (2026, 1, 1), utc).is_some_and(|(_, b)| b <= zikaron::json::MAX_INT), "the most the days cell takes ends within the law's integer bound");
        let past = s3(&(most + 1).to_string(), "0", "0");
        assert_eq!(custom_window("2026-10-03", &at, &past, (2026, 1, 1), utc), None, "an end past the law's integer bound is no window, as the command line refuses it");
        assert_eq!(super::lasts::read(&past, &parts_of(&lasts_from(start))), super::lasts::Read::Over(vec![true, false, false]), "and the days cell says so, never a grant signed without its window");
        assert_eq!(custom_window("2026-10-03", &at, &s3(&(zikaron::json::MAX_INT / day + 1).to_string(), "0", "0"), (2026, 1, 1), utc), None, "nor a day count past it");
        assert_eq!(lasts_to("2026-10-03", &["24".to_string(), String::new()], (2026, 11, 5), (2026, 1, 1), utc), None, "the start does not read");
        assert_eq!(lasts_to("", &at, (2026, 1, 3), (2026, 1, 1), utc), Some(s3("2", "0", "0")));
    }

    #[test]
    fn a_length_is_its_days_hours_and_minutes() {
        let utc = crate::when::Zone::Utc;
        assert_eq!(lasts_of(0), s3("0", "0", "0"));
        assert_eq!(lasts_of(86_400 + 3_600 + 61), s3("1", "1", "1"));
        assert_eq!(lasts_of(1_000 * 86_400), s3("1000", "0", "0"));
        let w = (1_790_000_000, 1_790_000_000 + 30 * 86_400);
        let (day, at, lasts) = custom_of(w, utc);
        let back = custom_window(&day, &at, &lasts, (2026, 1, 1), utc).expect("a window");
        assert_eq!(back.1 - back.0, w.1 - w.0);
    }
}
