use super::words::{item_key, label_human, light_mark};
use super::{b, list, obj, opt, s, text, Mark, Seen};
use crate::lang::{fill1, fill2, t, Key};
use crate::nav::{Place, Section};
use crate::shell::Page;
use zikaron::json::Value;

pub struct AlertLine {
    pub mark: Mark,
    pub title: String,
    pub said: String,
    pub go: Option<Place>,
    pub to: Option<Place>,
    pub item: Option<crate::watchx::Item>,
}

impl AlertLine {
    pub fn sends(&self) -> bool {
        matches!(self.item, Some(crate::watchx::Item::Unanchored | crate::watchx::Item::QueueBacklog))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarGo {
    Back,
    Data,
    Writer,
}

pub struct Bar {
    pub kind: &'static str,
    pub mark: Mark,
    pub word: String,
    pub key: Option<(BarGo, &'static str)>,
}

pub fn gap_say(g: crate::watchx::Gap) -> String {
    use crate::watchx::Say;
    let n = g.n.to_string();
    let days = g.secs.map(|s| s.div_ceil(86_400).max(1).to_string()).unwrap_or_default();
    match g.say {
        Say::UnanchoredRead => fill1(Key::GapUnanchoredRead, &n),
        Say::Unanchored => fill1(Key::GapUnanchored, &n),
        Say::Queue => fill1(Key::GapQueue, &n),
        Say::WindowRead => fill1(Key::GapWindowRead, &n),
        Say::NoChainTime => fill1(Key::GapNoChainTime, &n),
        Say::Window => fill2(Key::GapWindow, &n, &days),
        Say::BackupRead => fill1(Key::GapMirrorRead, &n),
        Say::BackupNever => t(Key::GapBackupNever).to_string(),
        Say::BackupBehind => fill1(Key::GapBackupBehind, &n),
        Say::BackupFailed => t(Key::GapBackupFailed).to_string(),
        Say::AuditRun => fill1(Key::GapAuditRun, &n),
        Say::AuditGaps => fill1(Key::GapAuditGaps, &n),
        Say::AuditUnavailable => fill1(Key::GapAuditUnavailable, &n),
        Say::AuditBroken => fill1(Key::GapAuditBroken, &n),
        Say::HoldingRead => fill1(Key::GapHoldingRead, &n),
        Say::HoldingNoNow => fill1(Key::GapHoldingNoNow, &n),
        Say::HoldingExpired => fill1(Key::GapHoldingExpired, &n),
        Say::HoldingSoon => fill2(Key::GapHoldingSoon, &n, &days),
        Say::Revoked => fill1(Key::GapRevoked, &n),
        Say::Handed => fill1(Key::GapHanded, &n),
        Say::UpstreamRed => fill1(Key::GapUpstreamRed, &n),
    }
}

pub fn gap_place(g: crate::watchx::Gap, role: crate::roles::Role) -> Place {
    match gap_target(g) {
        Place::Page(p) => crate::nav::home_of(p, role),
        other => other,
    }
}

pub fn gap_target(g: crate::watchx::Gap) -> Place {
    use crate::watchx::Say;
    match g.say {
        Say::AuditUnavailable => Place::Settings(Section::Network),
        Say::HoldingNoNow | Say::HoldingExpired | Say::HoldingSoon => Place::Page(Page::Vault),
        _ => Place::Page(g.go),
    }
}

pub fn mark_title(s: &crate::restorex::State) -> String {
    match s {
        crate::restorex::State::Unfetched => t(Key::FetchLedgerTitle).to_string(),
        crate::restorex::State::NewerElsewhere { missing, .. } => fill1(Key::FetchNewerTitle, &missing.to_string()),
    }
}

impl Seen<'_> {
    pub fn bar(&self, on_data: bool) -> Option<Bar> {
        use crate::shell::Banner;
        let look = Some((BarGo::Data, t(Key::NavLook)));
        let bar = |kind, mark, word: String, key| Some(Bar { kind, mark, word, key });
        if let Some(v) = self.shell.old_view.as_ref() {
            return bar("old", Mark::Bad, fill1(Key::OldDataBar, &crate::when::day(v.at)), Some((BarGo::Back, t(Key::OldDataBack))));
        }
        match self.shell.banner() {
            Banner::None => None,
            Banner::Handed(_) => bar("handed", Mark::Todo, t(Key::HandedBarPlain).to_string(), None),
            Banner::HandedOff => bar("handedOff", Mark::Todo, t(Key::PenAwayBar).to_string(), None),
            Banner::Unfetched(_) if on_data => None,
            Banner::Unfetched(s) => bar("unfetched", Mark::Bad, mark_title(&s), look),
            Banner::Broken => bar("broken", Mark::Bad, t(Key::BrokenBar).to_string(), Some((BarGo::Data, t(Key::DoRecover)))),
            which @ (Banner::OtherMachine | Banner::MarkUnread) => {
                let say = if which == Banner::MarkUnread { Key::SetMarkUnread } else { Key::SetOtherMachine };
                bar("otherMachine", Mark::Warn, t(say).to_string(), Some((BarGo::Writer, t(Key::SetTakeWriter))))
            }
            Banner::ReadOnly(who) => {
                let why = if who.is_empty() { t(Key::HomeNoLock).to_string() } else { who };
                bar("readOnly", Mark::Todo, fill1(Key::ReadOnlyBar, &why), None)
            }
        }
    }

    pub fn alert_lines(&self, rows: Vec<crate::watchx::Row>) -> Vec<AlertLine> {
        let role = self.shell.settings.role;
        let mut out: Vec<AlertLine> = Vec::new();
        let mut above: Option<(String, Option<Place>)> = None;
        for row in crate::watchx::needing_attention(rows) {
            let said = match (row.gap, row.item) {
                (Some(g), _) if g.say == crate::watchx::Say::AuditUnavailable => Some(crate::own::silent(self.shell)).filter(|x| !x.is_empty()).map_or_else(|| gap_say(g), |x| fill1(Key::NodesSilentOf, &x.join(t(Key::ListJoin)))),
                (Some(g), _) => gap_say(g),
                (None, crate::watchx::Item::AuditLabel) => label_human(&row.detail),
                (None, _) => String::new(),
            };
            let go = row.gap.map(|g| gap_place(g, role));
            let same = (said.clone(), go);
            if row.item == crate::watchx::Item::QueueBacklog && above.as_ref() == Some(&same) {
                continue;
            }
            above = Some(same);
            let to = row.gap.map(gap_target);
            out.push(AlertLine { mark: light_mark(row.light), title: t(item_key(row.item)).to_string(), said, go, to, item: Some(row.item) });
        }
        if let Some(ids) = self.shell.audit_lag_stopped() {
            let mut named: Vec<String> = ids.iter().take(3).map(|id| format!("{}…", &id[..id.len().min(10)])).collect();
            if ids.len() > 3 {
                named.push(format!("+{}", ids.len() - 3));
            }
            let key = if self.shell.settings.audit_every > 0 { Key::U3LagStopped } else { Key::U3LagStoppedHand };
            out.push(AlertLine { mark: Mark::Warn, title: t(Key::ItemAuditLabel).to_string(), said: fill1(key, &named.join(t(Key::ListJoin))), go: None, to: None, item: None });
        }
        for at in &self.shell.set_aside {
            out.push(AlertLine { mark: Mark::Warn, title: t(Key::OldDataTitle).to_string(), said: fill1(Key::SaidOldDataAside, &at.display().to_string()), go: None, to: None, item: None });
        }
        for a in &self.shell.alarms {
            let said = match a.kind {
                crate::sentinelx::Kind::Revoked => fill1(Key::AlarmRevokedOf, &self.held_record_name(&a.grant)),
                crate::sentinelx::Kind::Handed => t(Key::AlarmHandedPlain).to_string(),
            };
            let go = Some(crate::nav::home_of(Page::Vault, role));
            out.push(AlertLine { mark: Mark::Bad, title: t(Key::PageSentinel).to_string(), said, go, to: go, item: None });
        }
        out
    }

    pub fn marked_title(&self) -> Option<String> {
        match self.shell.set_up_seat() {
            Some(crate::shell::SetUp::Fetch) => self.shell.unfetched.as_ref().map(mark_title),
            _ => None,
        }
    }

    pub fn held_record_named(&self, grant: &str) -> Option<String> {
        let g = crate::lastread::grant_form(grant);
        if let Some((_, n)) = self.shell.settings.grant_notes.iter().find(|(x, n)| *x == g && !n.trim().is_empty()) {
            return Some(n.clone());
        }
        self.shell
            .cards
            .as_ref()
            .and_then(|(cards, _)| cards.iter().find(|c| c.id.eq_ignore_ascii_case(grant)).and_then(|c| c.record_name.clone()))
            .filter(|n| !n.trim().is_empty())
    }

    pub fn held_record_name(&self, grant: &str) -> String {
        let work = || self.shell.held.as_ref()?.iter().find(|h| h.id.eq_ignore_ascii_case(grant)).map(|h| h.work.as_str());
        self.held_record_named(grant).unwrap_or_else(|| super::words::unnamed(work()))
    }
}

pub fn place_out(p: &Place) -> Value {
    let (page, tab) = match p {
        Place::View(v, tab) => (format!("{v:?}"), Some(u64::from(*tab))),
        Place::Settings(sec) => (format!("Settings:{sec:?}"), None),
        other => (format!("{other:?}"), None),
    };
    obj(vec![("page", s(page)), ("tab", opt(tab, super::n))])
}

pub fn bar_out(x: &Bar) -> Value {
    let go = |g: BarGo| match g {
        BarGo::Back => "back",
        BarGo::Data => "data",
        BarGo::Writer => "writer",
    };
    obj(vec![("kind", s(x.kind)), ("shade", s(super::mark_shade(x.mark))), ("word", s(&x.word)), ("go", text(x.key.map(|(g, _)| go(g)))), ("key", text(x.key.map(|(_, w)| w)))])
}

pub fn out(shell: &crate::shell::Shell) -> Value {
    let seen = super::seen(shell);
    let can_send = seen.send_all_ready();
    let lines = seen.alert_lines(shell.watch_rows());
    obj(vec![
        ("count", super::len(lines.len())),
        ("none", s(t(Key::AlertsNone))),
        (
            "rows",
            list(&lines, |l| {
                obj(vec![
                    ("shade", s(super::mark_shade(l.mark))),
                    ("kind", s(l.mark.as_str())),
                    ("title", s(&l.title)),
                    ("said", s(&l.said)),
                    ("go", opt(l.to.as_ref(), place_out)),
                    ("sends", b(l.sends() && can_send)),
                ])
            }),
        ),
        ("status", text(shell.status.as_ref().map(|(k, detail)| fill1(*k, detail)))),
    ])
}
