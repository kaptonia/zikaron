use zikaron::json::Value;

use super::facts;
use crate::lang::{fill1, t, Key};
use crate::roles::Role;
use crate::sentinelx;
use crate::shell::{SendNow, Shell};
use crate::shown::alerts::gap_say;
use crate::shown::{self, b, len, list, obj, opt, s, text};
use crate::watchx::{Item, Light, Say};

pub struct Alert {
    pub kind: &'static str,
    pub bad: bool,
    pub title: String,
    pub said: String,
    pub go: Option<&'static str>,
    pub grant: String,
    pub sends: bool,
}

fn silent_chains(sh: &Shell) -> Vec<String> {
    let Some(a) = sh.audit.as_ref().filter(|a| !a.unanswered.is_empty()) else { return Vec::new() };
    let read = crate::ledgerx::chains_checked(&a.report);
    let seen = shown::seen(sh);
    sh.settings.chains.iter().map(|c| c.chain_id).filter(|c| !read.iter().any(|(x, _)| x == c)).map(|c| seen.chain_label(c)).collect()
}

fn turns(sh: &Shell) -> Option<Key> {
    super::turning::underway(sh)?;
    let stands = matches!(crate::action::rotation_stage(sh), Some(crate::rotatex::Stage::Declared { .. }));
    Some(if stands { Key::RotDeclaredTitle } else { Key::KeyChangeAccede })
}

pub fn alerts(sh: &Shell) -> Vec<Alert> {
    let author = sh.settings.role == Role::Author;
    let sends = matches!(sh.send_now(), SendNow::Can(_)) && sh.may_send_entries().is_ok();
    let mut out: Vec<Alert> = Vec::new();
    let row = |kind, bad, title: &str, said: String, go| Alert { kind, bad, title: title.to_string(), said, go, grant: String::new(), sends: false };
    let mut waits = false;
    for r in crate::watchx::needing_attention(sh.watch_rows()) {
        let bad = r.light == Light::Bad;
        let Some(g) = r.gap else {
            out.push(row("gap", bad, t(shown::words::item_key(r.item)), shown::words::label_human(&r.detail), Some("check")));
            continue;
        };
        match (r.item, g.say) {
            (Item::AuditLabel, Say::AuditBroken) => out.push(row("broken", true, t(Key::LedgerBrokenShort), t(Key::BackupRestoreTitle).to_string(), Some("restore"))),
            (Item::AuditLabel, Say::AuditUnavailable) => {
                let named = Some(silent_chains(sh)).filter(|x| !x.is_empty()).unwrap_or_else(|| crate::own::silent(sh));
                out.push(row("node", false, t(Key::NodesSilent), if named.is_empty() { gap_say(g) } else { named.join(t(Key::ListJoin)) }, Some("net")));
            }
            (Item::AuditLabel, _) => out.push(row("gap", bad, t(Key::ItemAuditLabel), gap_say(g), Some("check"))),
            (Item::Unanchored | Item::QueueBacklog, _) => waits = true,
            (Item::WindowExpiring, _) => out.push(row("due", false, t(Key::ItemWindowExpiring), gap_say(g), Some("grants"))),
            (Item::Revoked | Item::Handed, _) => {}
            (Item::UpstreamRed, _) => out.push(row("odd", true, t(Key::ItemUpstreamRed), gap_say(g), Some("held"))),
            (item, _) => out.push(row("due", bad, t(shown::words::item_key(item)), gap_say(g), Some("held"))),
        }
    }
    if let Some(said) = facts::lagging(sh) {
        out.push(row("lag", false, t(Key::ItemAuditLabel), said, None));
    }
    if let Some(said) = turns(sh) {
        out.push(row("turning", false, t(Key::KeyChangeRuns), t(said).to_string(), Some("rotate")));
    }
    if crate::shown::reroot::flow(sh).is_some_and(|f| f.new.is_some() && f.now < f.steps.len()) {
        out.push(row("rerooting", false, t(Key::RerootRuns), t(Key::RerootFinish).to_string(), Some("reroot")));
    }
    let queued = sh.queue.len();
    if waits && queued > 0 {
        out.push(Alert { sends, go: Some("queue"), ..row("wait", false, t(Key::ItemUnanchored), fill1(Key::GapQueue, &queued.to_string()), None) });
    }
    let off = crate::watchx::unqueued(sh.rows.as_ref().map(|(r, _)| r.as_slice()), queued).unwrap_or(0);
    if author && waits && off > 0 {
        out.push(row("off", false, t(Key::ItemUnanchored), fill1(Key::GapUnanchored, &off.to_string()), Some("open")));
    }
    for a in &sh.alarms {
        let name = super::holds::record(sh, &a.grant);
        let on = |x: Alert| Alert { grant: a.grant.clone(), ..x };
        out.push(on(match a.kind {
            sentinelx::Kind::Revoked => row("revoked", true, t(Key::AlarmRevoked), name, Some("held")),
            sentinelx::Kind::Handed => row("handed", true, t(Key::AlarmHandedPlain), name, Some("held")),
        }));
    }
    out.sort_by_key(|a| ["broken", "gap", "lag", "turning", "rerooting", "wait", "off", "due", "node"].iter().position(|k| *k == a.kind).unwrap_or(9));
    out
}

pub fn out(sh: &Shell) -> Value {
    let rows = alerts(sh);
    obj(vec![
        ("count", len(rows.len())),
        (
            "rows",
            list(&rows, |a| {
                obj(vec![("kind", s(a.kind)), ("bad", b(a.bad)), ("title", s(&a.title)), ("said", s(&a.said)), ("go", text(a.go)), ("grant", s(&a.grant)), ("sends", b(a.sends))])
            }),
        ),
        ("raw", opt(sh.status.as_ref(), |(k, detail)| s(fill1(*k, detail)))),
    ])
}
