use zikaron::json::Value;
use zikaron_kit::tokens::Check;

use super::{deals, facts};
use crate::checkx::{light_tone, Gap, Tone};
use crate::fault::{Fault, Known};
use crate::lang::{fill1, fill2, t, Key};
use crate::shell::Shell;
use crate::shown::{self, b, len, list, obj, opt, s, text};
use crate::task::Kind;
use crate::vaultx::{Card, Held};

pub struct Tip {
    pub kind: &'static str,
    pub bad: bool,
    pub head: String,
    pub next: String,
    pub raw: String,
    pub go: Option<&'static str>,
}

pub fn halves(whole: &str) -> (String, String) {
    for cut in ["\u{ff1a}", ": ", ". "] {
        if let Some((head, rest)) = whole.split_once(cut) {
            return (head.to_string(), rest.to_string());
        }
    }
    match whole.split_once(':') {
        Some((head, rest)) => (head.to_string(), rest.to_string()),
        None => (whole.to_string(), String::new()),
    }
}

pub fn gap_tip(g: &Gap) -> Tip {
    let (head, next) = halves(t(shown::words::gap_note(g)));
    let (kind, next, go) = match g {
        Gap::NoLedger => ("noledger", t(Key::HeldNoLedgerNext).to_string(), None),
        Gap::LedgerRefused(_) => ("broken", next, None),
        Gap::LedgerBehind => ("newer", next, None),
        Gap::NoNode => ("nonode", next, Some("net")),
        Gap::ChainUnread(_) => ("chain", next, None),
        Gap::NotYetAnchored => ("unanch", next, None),
        Gap::NoTime => ("notime", next, Some("net")),
        Gap::NoticesUnread(_) => ("notice", t(Key::FaultNextNotIncluded).to_string(), None),
        Gap::Undecided(_) => ("pending", next, Some("verify")),
    };
    let raw = match g {
        Gap::LedgerRefused(x) | Gap::ChainUnread(x) | Gap::NoticesUnread(x) => x.clone(),
        _ => String::new(),
    };
    Tip { kind, bad: false, head, next, raw, go }
}

pub fn red_tip(token: &str, raw: &str) -> Option<Tip> {
    let (kind, head, next) = if token == Check::BadSig.as_str() {
        ("sig", Key::GrantSigBad, Key::GrantSigBadNext)
    } else if token == Check::BrokenLedger.as_str() {
        ("ledger", Key::IssuerLedgerBroken, Key::IssuerLedgerBrokenNext)
    } else if token == Check::Expired.as_str() {
        ("expired", Key::GrantExpired, Key::GrantExpiredNext)
    } else if token == Check::Revoked.as_str() {
        ("revoked", Key::U4RevokedWhat, Key::GrantRevokedNext)
    } else {
        return None;
    };
    Some(Tip { kind, bad: true, head: t(head).to_string(), next: t(next).to_string(), raw: raw.to_string(), go: None })
}

pub fn tip_out(x: &Tip) -> Value {
    obj(vec![("kind", s(x.kind)), ("bad", b(x.bad)), ("head", s(&x.head)), ("next", s(&x.next)), ("raw", s(&x.raw)), ("go", text(x.go))])
}

pub fn lamps(states: &[(String, String)]) -> Value {
    list(states, |(token, state)| {
        let word = match light_tone(state) {
            Tone::Green => ("ok", Key::AuditPass),
            Tone::Red => ("bad", Key::U3CheckFail),
            _ => ("open", Key::CheckUndecided),
        };
        obj(vec![("name", s(t(shown::words::u3_check_name(token)))), ("kind", s(word.0)), ("state", s(t(word.1)))])
    })
}

pub fn issuer(sh: &Shell, author: &str) -> String {
    let a = crate::lastread::issuer_form(author);
    let noted = sh.settings.issuer_notes.iter().any(|(x, n)| *x == a && !n.trim().is_empty());
    if noted || author.trim().is_empty() { shown::seen(sh).issuer_name(author) } else { shown::words::head_tail(author.trim()) }
}

pub fn record(sh: &Shell, grant: &str) -> String {
    let seen = shown::seen(sh);
    let held = || sh.held.as_ref()?.iter().find(|h| h.id.eq_ignore_ascii_case(grant));
    seen.held_record_named(grant).unwrap_or_else(|| held().map_or_else(|| shown::words::unnamed(None), |h| seen.record_name_of(&h.work, None)))
}

#[derive(Default)]
pub struct Past {
    who: String,
    grant: Option<(bool, String)>,
    file: Option<(bool, String)>,
    kits: Vec<(String, bool, String)>,
}

const KITS_KEPT: usize = 3;

fn judged(x: &crate::checkx::Checked) -> (bool, String) {
    use crate::checkx::Summary;
    let (bad, k) = match crate::checkx::summary(x) {
        Summary::AllMatch => (false, Key::U3CheckAllPass),
        Summary::Mismatched(_) => (true, Key::U3CheckFail),
        Summary::Incomplete => (false, Key::U3CheckSomeMissing),
        Summary::Undecided => (false, Key::CheckUndecided),
    };
    (bad, t(k).to_string())
}

fn compared(x: &crate::checkx::Checked) -> Option<(bool, String)> {
    let crate::checkx::Side::Compared(d) = &x.file else { return None };
    Some(if d.matched() { (false, t(Key::DeliveryMatch).to_string()) } else { (true, t(Key::DeliveryMismatch).to_string()) })
}

fn kit_told(v: &crate::verifyx::Verified) -> (String, bool, String) {
    let kind = super::checks::head(v).kind;
    let k = match kind {
        "bad" => Key::U3CheckFail,
        "ok" => Key::U4NoMismatch,
        _ => Key::U3CheckSomeMissing,
    };
    (shown::width::file_name(&v.path), kind == "bad", t(k).to_string())
}

impl Past {
    fn of(&mut self, sh: &Shell) {
        let who = who(sh);
        if self.who != who {
            *self = Past { who, ..Past::default() };
        }
    }

    pub fn checked(&mut self, sh: &Shell, x: &crate::checkx::Checked) {
        self.of(sh);
        self.grant = Some(judged(x));
        self.file = compared(x).or(self.file.take());
    }

    pub fn verified(&mut self, sh: &Shell, v: &crate::verifyx::Verified) {
        self.of(sh);
        let row = kit_told(v);
        self.kits.retain(|k| k.0 != row.0);
        self.kits.insert(0, row);
        self.kits.truncate(KITS_KEPT);
    }
}

fn who(sh: &Shell) -> String {
    sh.seated().map(|(r, _)| r.id.clone()).unwrap_or_default()
}

fn reviewed(cards: &[Card]) -> Option<(bool, String)> {
    let green = zikaron_kit::tokens::CheckVerdict::Green.as_str();
    let red = |c: &Card| crate::vaultx::states(&c.checks).iter().any(|(_, st)| light_tone(st) == Tone::Red);
    let told: Vec<&Card> = cards.iter().filter(|c| c.told()).collect();
    if told.is_empty() {
        return None;
    }
    let (bad, k) = if told.iter().any(|c| red(c)) { (true, Key::U3CheckFail) } else if told.iter().all(|c| c.verdict == green) { (false, Key::U3CheckAllPass) } else { (false, Key::U3CheckSomeMissing) };
    Some((bad, t(k).to_string()))
}

pub fn recent(sh: &Shell, past: &Past) -> Value {
    let none = Past::default();
    let past = if past.who == who(sh) { past } else { &none };
    let row = |kind: &str, bad: bool, said: String, go: &str, held: &str| obj(vec![("kind", s(kind)), ("bad", b(bad)), ("said", s(said)), ("go", s(go)), ("held", s(held))]);
    let mut rows: Vec<Value> = Vec::new();
    let cards = sh.cards.as_ref().map(|(c, _)| c.as_slice()).unwrap_or_default();
    match sh.checked.as_ref().map(judged).or_else(|| past.grant.clone()) {
        Some((bad, said)) => rows.push(row("check", bad, fill1(Key::U4RecentChecked, &said), "grant", "")),
        None => rows.extend(reviewed(cards).map(|(bad, said)| row("check", bad, fill1(Key::U4RecentChecked, &said), "held", ""))),
    }
    let alarmed = |id: &str| sh.alarms.iter().any(|a| a.kind == crate::sentinelx::Kind::Revoked && a.grant.eq_ignore_ascii_case(id));
    rows.extend(cards.iter().filter(|c| c.revoked() && !alarmed(&c.id)).map(|c| row("revoked", true, fill1(Key::U4RecentRevoked, &record(sh, &c.id)), "held", &c.id)));
    rows.extend(sh.alarms.iter().map(|a| match a.kind {
        crate::sentinelx::Kind::Revoked => row("revoked", true, fill1(Key::U4RecentRevoked, &record(sh, &a.grant)), "held", &a.grant),
        crate::sentinelx::Kind::Handed => row("handed", true, fill1(Key::U4RecentHanded, &record(sh, &a.grant)), "held", &a.grant),
    }));
    let now = sh.verified.as_ref().map(kit_told);
    let before = past.kits.iter().filter(|k| now.as_ref().is_none_or(|n| n.0 != k.0)).cloned();
    rows.extend(now.clone().into_iter().chain(before).map(|(name, bad, said)| row("kit", bad, fill2(Key::U4RecentVerified, &name, &said), "kit", "")));
    let behind = crate::queue::density(sh.rows.as_ref().map(|(r, _)| r.as_slice()), sh.queue.len()).behind;
    if behind > 0 {
        rows.push(row("wait", false, fill1(Key::U4RecentQueued, &behind.to_string()), "queue", ""));
    }
    let file = sh.checked.as_ref().and_then(compared).or_else(|| past.file.clone());
    obj(vec![("rows", Value::Arr(rows)), ("none", b(sh.held.as_ref().is_some_and(|h| h.is_empty()))), ("file", opt(file, |(bad, said)| obj(vec![("bad", b(bad)), ("said", s(said))])))])
}

fn found_wrong(said: &str) -> Option<Fault> {
    [Known::NotThisLedger, Known::BookNotWhole, Known::EntriesUnreadable, Known::NotHisBook].into_iter().find(|k| said.starts_with(k.as_str())).map(|k| Fault::known(k, said.to_string()))
}

fn tips(sh: &Shell, h: &Held, card: Option<&Card>, states: &[(String, String)]) -> Vec<Tip> {
    let raw = card.map(|c| c.said.clone()).unwrap_or_default();
    let mut out: Vec<Tip> = Vec::new();
    let red = |token: &str| states.iter().any(|(k, st)| k == token && light_tone(st) == Tone::Red);
    let worst = [Check::Revoked, Check::BadSig, Check::BrokenLedger, Check::Expired].into_iter().find(|k| red(k.as_str()));
    match worst {
        Some(k) => out.extend(red_tip(k.as_str(), &raw)),
        None => {
            if let Some(c) = card {
                let gaps = c.gaps();
                let wrong = found_wrong(&raw).filter(|_| c.from.is_none());
                if let Some(u) = c.undecided {
                    out.push(gap_tip(&Gap::Undecided(u)));
                } else if let (Some(f), Some(_)) = (wrong, sh.settings.upstreams.iter().find(|(g, _)| g.eq_ignore_ascii_case(&h.id))) {
                    out.push(Tip { kind: "upstream", bad: false, head: f.human().to_string(), next: f.next(), raw: f.shown(), go: None });
                } else if let Some(g) = gaps.first() {
                    out.push(gap_tip(g));
                }
            }
        }
    }
    if let Some(c) = card.filter(|c| c.handed.is_some()) {
        out.push(Tip { kind: "handed", bad: false, head: t(Key::AlarmHandedPlain).to_string(), next: t(Key::AskIssuerNewKey).to_string(), raw: c.handed.clone().unwrap_or_default(), go: None });
    }
    if let Some(c) = card.filter(|c| !c.missed.is_empty()) {
        let names = c.missed.iter().map(|m| format!("{} {}", m.name, t(m.key()))).collect::<Vec<_>>().join(t(Key::ListJoin));
        out.push(Tip { kind: "missed", bad: false, head: names, next: t(Key::SwapThoseNodes).to_string(), raw: String::new(), go: Some("net") });
    }
    out
}

pub fn to_me(sh: &Shell, grantee: &str) -> bool {
    let Some((row, _)) = sh.identities.as_ref().and_then(crate::identity::now_row) else { return true };
    let role = crate::roles::Role::Grantee;
    let Some(root) = row.address(role) else { return true };
    let office = row.office(role);
    let mut mine = vec![root.hex()];
    mine.extend(office.iter().flat_map(|o| std::iter::once(o.current).chain(o.former.iter().copied())).map(|k| crate::key::Address(k).hex()));
    mine.iter().any(|a| a.eq_ignore_ascii_case(grantee))
}

pub struct Kept {
    pub hops: usize,
    pub upstream: Option<String>,
    pub doc: Option<String>,
}

pub fn read_kept(sh: &Shell, h: &Held) -> Kept {
    let home = sh.home.as_ref();
    let chain = home.and_then(|home| crate::badgex::pool(home).ok()).and_then(|pool| crate::badgex::chain_for(&pool, &h.id).ok()).unwrap_or_default();
    let up = chain.iter().rev().nth(1).and_then(|b| zikaron_glue::book::check(b).ok());
    let name = up.map(|e| format!("{} \u{b7} {}", shown::seen(sh).record_name_of(&h.work, None), issuer(sh, &e.author)));
    let prefix = format!("{}/{}/", crate::termsx::ROOM, h.terms.trim().trim_start_matches("0x").to_ascii_lowercase());
    let doc = home
        .and_then(|home| crate::grantfilex::kept(home).ok())
        .into_iter()
        .flatten()
        .filter(|(_, o)| o.hops.iter().any(|b| zikaron_glue::book::check(b).is_ok_and(|e| e.id_hex().eq_ignore_ascii_case(&h.id))))
        .flat_map(|(_, o)| o.terms)
        .find_map(|(rel, _)| rel.strip_prefix(&prefix).map(str::to_string));
    Kept { hops: chain.len(), upstream: name.or_else(|| h.upstream.as_deref().map(shown::words::head_tail)), doc }
}

fn anchor_tx(card: Option<&Card>, id: &str) -> Option<(u64, String)> {
    let rows = card?.input.as_ref()?.member("anchors")?.as_arr()?;
    rows.iter().find(|r| r.member("hash").and_then(Value::as_str).is_some_and(|h| h.eq_ignore_ascii_case(id))).and_then(|r| Some((r.member("chainId")?.as_int()?, r.member("tx")?.as_str()?.to_string())))
}

fn detail(sh: &Shell, h: &Held, kept: Option<&Kept>) -> Value {
    let card = sh.cards.as_ref().and_then(|(cards, _)| cards.iter().find(|c| c.id.eq_ignore_ascii_case(&h.id)));
    let last = sh.verdicts.iter().find(|(x, _)| x.eq_ignore_ascii_case(&h.id)).map(|(_, v)| v);
    let states = card.map(|c| crate::vaultx::states(&c.checks)).or_else(|| last.map(|v| v.checks.clone())).unwrap_or_default();
    let now = sh.chain_now().or_else(|| last.and_then(|v| v.chain_now));
    let countdown = crate::vaultx::countdown(h.window, now);
    let tx = anchor_tx(card, &h.id);
    let notes = &sh.settings;
    let id = crate::lastread::grant_form(&h.id);
    let author = crate::lastread::issuer_form(&h.author);
    obj(vec![
        ("name", s(record(sh, &h.id))),
        ("issuer", s(issuer(sh, &h.author))),
        ("tips", list(tips(sh, h, card, &states), |x| tip_out(&x))),
        ("lamps", lamps(&states)),
        ("judged", b(card.is_some())),
        ("last", text(last.map(|v| facts::minute(v.at)))),
        ("left", s(if card.is_none() && last.is_none() { t(Key::U4NotChecked).to_string() } else { shown::held::countdown_say(&countdown) })),
        ("over", b(matches!(countdown, crate::vaultx::Countdown::Expired { .. }))),
        ("first", text(card.filter(|c| c.undecided.is_none()).and_then(|c| c.anchored_at).or_else(|| last.and_then(|v| v.anchored_at)).map(crate::when::when))),
        ("notMine", b(!to_me(sh, &h.grantee))),
        ("hops", opt(kept, |k| len(k.hops))),
        ("upName", text(kept.filter(|_| h.upstream.is_some()).and_then(|k| k.upstream.clone()))),
        ("doc", text(kept.and_then(|k| k.doc.clone()))),
        ("explorer", text(tx.and_then(|(chain, tx)| facts::explorer(chain, &tx)))),
        ("note", text(notes.grant_notes.iter().find(|(x, _)| *x == id).map(|(_, n)| n))),
        ("issuerNote", text(notes.issuer_notes.iter().find(|(x, _)| *x == author).map(|(_, n)| n))),
        ("grantee", s(&h.grantee)),
        ("work", s(&h.work)),
        ("terms", s(&h.terms)),
        ("dirName", text(shown::seen(sh).upstream_dir(&h.id).map(|d| shown::width::file_name(&d)))),
    ])
}

pub struct View<'a> {
    pub query: &'a str,
    pub range: (String, String),
    pub open: &'a str,
    pub upstream: &'a str,
    pub kept: Option<&'a Kept>,
    pub add: Option<Option<Result<(usize, usize), Fault>>>,
    pub adding: bool,
}

pub fn out(sh: &Shell, v: &View<'_>) -> Value {
    let seen = shown::seen(sh);
    let held = sh.held.as_deref().unwrap_or_default();
    let faces: Vec<shown::held::HeldRow> = seen.holdings(v.query, &v.range, false).tables.into_iter().flat_map(|(_, rows)| rows).collect();
    let (cards, now) = sh.cards.clone().unwrap_or_default();
    let on = |id: &str| faces.iter().any(|f| f.id.eq_ignore_ascii_case(id));
    let groups = crate::vaultx::groups(&cards, now);
    let grouped: Vec<Value> = groups
        .iter()
        .filter_map(|g| {
            let ids: Vec<String> = g.cards.iter().map(|c| c.id.clone()).filter(|id| on(id)).collect();
            let age = g.anchor_age.map(shown::held::anchor_age_say).unwrap_or_else(|| t(Key::U4AnchorAgeUnread).to_string());
            (!ids.is_empty()).then(|| obj(vec![("name", s(issuer(sh, &g.author))), ("said", s(if g.red { t(Key::LedgerBrokenShort).to_string() } else { age })), ("bad", b(g.red)), ("ids", list(&ids, s))]))
        })
        .collect();
    let loose: Vec<String> = faces.iter().filter(|f| !cards.iter().any(|c| c.id.eq_ignore_ascii_case(&f.id))).map(|f| f.id.clone()).collect();
    let last = sh.verdicts.iter().filter(|(id, _)| held.iter().any(|h| h.id.eq_ignore_ascii_case(id))).map(|(_, v)| v.at).max();
    let strange: Vec<&Held> = held.iter().filter(|h| !to_me(sh, &h.grantee)).collect();
    let open = held.iter().find(|h| h.id.eq_ignore_ascii_case(v.open));
    let up = held.iter().find(|h| h.id.eq_ignore_ascii_case(v.upstream));
    obj(vec![
        ("kind", deals::kind(sh.held.is_some(), held.len(), faces.len())),
        ("groups", Value::Arr(grouped)),
        ("rows", Value::Obj(held.iter().filter(|h| on(&h.id)).map(|h| (h.id.to_ascii_lowercase(), obj(vec![("name", s(record(sh, &h.id))), ("issuer", s(issuer(sh, &h.author)))]))).collect())),
        ("loose", list(&loose, s)),
        ("last", text(last.map(facts::minute))),
        ("review", facts::stage_out(sh, Kind::Review)),
        ("notMine", list(strange, |h| s(&h.id))),
        ("one", opt(open, |h| detail(sh, h, v.kept))),
        ("relicense", opt(up, |h| obj(vec![("work", s(&h.work)), ("name", s(record(sh, &h.id))), ("issuer", s(issuer(sh, &h.author))), ("waits", len(sh.queue.len()))]))),
        (
            "add",
            match (v.adding, &v.add) {
                (false, _) => Value::Null,
                (true, None) => obj(vec![("kind", s("reading"))]),
                (true, Some(None)) => obj(vec![("kind", s("bad")), ("said", s(t(Key::FaultWhatGrantFileBad)))]),
                (true, Some(Some(Err(f)))) => obj(vec![("kind", s("bad")), ("said", s(f.human())), ("next", s(f.next()))]),
                (true, Some(Some(Ok((hops, terms))))) => obj(vec![("kind", s("ok")), ("said", s(fill2(Key::GrantFileHolds, &hops.to_string(), &terms.to_string())))]),
            },
        ),
        ("hopsSaid", text(v.kept.filter(|k| k.hops > 0).map(|k| fill1(Key::CheckHopsCount, &k.hops.to_string())))),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_package_is_told_afterwards_as_its_own_page_told_it() {
        use zikaron_kit::tokens::CheckVerdict as V;
        let said = |f: &dyn Fn(&mut crate::verifyx::Verified)| {
            let mut x = super::super::checks::tests::read();
            f(&mut x);
            let (_, bad, said) = kit_told(&x);
            (bad, said)
        };
        let grant = |verdict: &str| crate::verifyx::GrantRead { package: Ok(()), verdict: Some(verdict.into()), failed: Vec::new(), delivers: true, behind: false, lights: Vec::new(), notes: Default::default(), undecided: false };
        assert_eq!(said(&|_| {}), (false, t(Key::U4NoMismatch).to_string()));
        assert_eq!(said(&|x| x.grant = Some(grant(V::Fail.as_str()))), (true, t(Key::U3CheckFail).to_string()), "victim: one whose home page says a package holds after its own page said the grant in it is void");
        assert_eq!(said(&|x| x.unanswered = vec!["1".into()]), (false, t(Key::U3CheckSomeMissing).to_string()), "victim: one told all is well though a chain was not read");
        assert_eq!(said(&|x| x.mismatches = vec!["kit".into()]).0, true);
    }

    #[test]
    fn a_gap_is_told_in_two_parts_in_either_language() {
        for g in [Gap::LedgerRefused(String::new()), Gap::LedgerBehind, Gap::NoNode, Gap::ChainUnread(String::new()), Gap::NotYetAnchored, Gap::NoTime] {
            let both = crate::lang::both_of(|| {
                let x = gap_tip(&g);
                format!("{}|{}", x.head, x.next)
            });
            for said in [&both.zh, &both.en] {
                let (head, next) = said.split_once('|').expect("two parts");
                assert!(!head.is_empty() && !next.is_empty(), "{g:?}: {said}");
            }
        }
    }
}
