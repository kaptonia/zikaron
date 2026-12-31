use super::ledger::{entry_out, EntryRow};
use super::verify::verified_head;
use super::words::{hhmm_of, id_kind_key, id_name};
use super::{b, list, marked, obj, opt, s, text, width, Mark, Seen};
use crate::lang::{fill1, fill2, t, Key};
use crate::nav::{Place, View};
use crate::shell::SendNow;
use zikaron::json::Value;

pub struct SendCard {
    pub kind: &'static str,
    pub sendable: usize,
    pub n: usize,
    pub figure: String,
    pub foot: (Option<Mark>, String),
}

impl SendCard {
    pub fn can(&self) -> bool {
        self.kind == "can"
    }
}

pub struct Tile {
    pub figure: String,
    pub sub: String,
    pub mark: Option<Mark>,
    pub red: bool,
}

pub struct Author {
    pub ledger: Tile,
    pub works: Tile,
    pub expiring: Tile,
}

pub struct Grantee {
    pub need: Tile,
    pub live: Tile,
    pub received: Tile,
}

pub struct Recent {
    pub mark: Mark,
    pub said: String,
    pub to: Place,
    pub held: Option<String>,
}

impl Seen<'_> {
    pub fn fetch_said(&self) -> Option<String> {
        if self.shell.fetch_conflict.is_some() {
            return None;
        }
        let Some(crate::restorex::State::NewerElsewhere { missing, .. }) = self.shell.unfetched.as_ref() else { return None };
        Some(fill1(Key::FetchCardSay, &missing.to_string()))
    }

    pub fn author(&self, works: &[super::works::WorkLine]) -> Author {
        let dash = t(Key::None_).to_string();
        let ledger = match self.verdict() {
            Some((mark, word)) => Tile { figure: word.to_string(), sub: self.total(), mark: Some(mark), red: false },
            None => Tile { figure: dash.clone(), sub: t(Key::WbNotRead).to_string(), mark: Some(Mark::Todo), red: false },
        };
        let live: Vec<_> = works.iter().filter(|w| w.deleted.is_none()).collect();
        let (figure, sub) = if self.shell.rows.is_some() { (live.len().to_string(), live.first().map(|w| w.name.clone()).unwrap_or_default()) } else { (dash.clone(), t(Key::WbNotRead).to_string()) };
        let works = Tile { figure, sub, mark: None, red: false };
        let (figure, sub) = match (self.shell.grants.as_ref(), self.shell.chain_now()) {
            (Some(g), Some(n)) => {
                let mut soon: Vec<&crate::grantx::Row> = g.iter().filter(|r| !r.revoked && r.window.map(|(_, end)| end >= n && end <= n + 30 * 86_400).unwrap_or(false)).collect();
                soon.sort_by_key(|r| r.window.map(|(_, e)| e).unwrap_or(u64::MAX));
                let sub = soon.first().map(|r| format!("#{} \u{b7} {}", r.seq, r.window.map(|(_, e)| crate::when::day(e)).unwrap_or_default())).unwrap_or_default();
                (soon.len().to_string(), sub)
            }
            (None, _) => (dash, t(Key::WbNotRead).to_string()),
            (Some(_), None) => (dash, t(Key::WbNoChainTime).to_string()),
        };
        Author { ledger, works, expiring: Tile { figure, sub, mark: None, red: false } }
    }

    pub fn recent_entries(&self) -> Vec<EntryRow> {
        let rows_all = self.shell.rows.as_ref().map(|(r, _)| r.as_slice()).unwrap_or_default();
        let reading = crate::retractx::read(rows_all);
        rows_all.iter().take(5).map(|r| self.entry_row(rows_all, &reading, r)).collect()
    }

    pub fn recent_empty(&self) -> &'static str {
        t(if self.shell.rows.is_some() { Key::WbRecentNone } else { Key::WbNotRead })
    }

    pub fn send_card(&self) -> SendCard {
        let now_can = self.send_now();
        let sendable = match now_can {
            SendNow::Can(n) => n,
            _ => 0,
        };
        let busy = self.shell.queue.len().saturating_sub(sendable);
        let unqueued = crate::watchx::unqueued(self.shell.rows.as_ref().map(|(r, _)| r.as_slice()), self.shell.queue.len());
        let kind = match (sendable, busy, unqueued) {
            (s, _, _) if s > 0 => "can",
            (_, _, _) if now_can == SendNow::Reading => "reading",
            (_, b, _) if b > 0 => "sent",
            (_, _, Some(0)) => "done",
            (_, _, Some(_)) => "left",
            (_, _, None) => "unread",
        };
        let n = match kind {
            "sent" => busy,
            "left" => unqueued.unwrap_or(0) as usize,
            _ => sendable,
        };
        let foot = match kind {
            "can" => (None, t(Key::SendClickToAnchor).to_string()),
            "sent" if self.shell.resume_blocked.is_none() => (Some(Mark::Busy), t(Key::LampSubmitted).to_string()),
            "sent" => (Some(Mark::Warn), t(Key::LampSubmitted).to_string()),
            "done" => (Some(Mark::Ok), t(Key::SendAllDone).to_string()),
            "left" => (Some(Mark::Warn), fill1(Key::GapUnanchored, &n.to_string())),
            "reading" => (Some(Mark::Busy), t(Key::SendableReading).to_string()),
            _ => (Some(Mark::Todo), t(Key::GapUnanchoredRead).to_string()),
        };
        SendCard { kind, sendable, n, figure: fill1(Key::U3EntriesCount, &n.to_string()), foot }
    }

    pub fn grantee(&self) -> Grantee {
        let dash = t(Key::None_).to_string();
        let green = zikaron_kit::tokens::CheckVerdict::Green.as_str();
        let (need, need_sub) = match self.shell.cards.as_ref() {
            Some((cards, _)) => {
                let saved = |id: &str| self.shell.verdicts.iter().find(|(x, _)| x.eq_ignore_ascii_case(id)).map(|(_, v)| v.verdict != green);
                (cards.iter().filter(|x| if x.told() { x.verdict != green } else { saved(&x.id).unwrap_or(false) }).count().to_string(), String::new())
            }
            None if !self.shell.verdicts.is_empty() => {
                let v = &self.shell.verdicts;
                let n = v.iter().filter(|(_, x)| x.verdict != green).count();
                let at = v.iter().map(|(_, x)| x.at).min().unwrap_or(0);
                (n.to_string(), fill1(Key::LastChecked, &hhmm_of(at)))
            }
            None => (dash.clone(), t(Key::WbNotRead).to_string()),
        };
        let need_red = need.parse::<usize>().map(|n| n > 0).unwrap_or(false);
        let (live, live_sub) = match (self.shell.cards.as_ref(), self.shell.held.as_ref()) {
            (Some((cards, _)), _) => {
                let n = cards.iter().filter(|x| matches!(x.countdown, crate::vaultx::Countdown::Live { .. }) && !x.revoked()).count();
                let mut a: Vec<String> = cards.iter().map(|x| x.author.to_ascii_lowercase()).collect();
                a.sort();
                a.dedup();
                (n.to_string(), fill1(Key::U4IssuersCount, &a.len().to_string()))
            }
            (None, Some(h)) => (h.len().to_string(), t(Key::U4NotChecked).to_string()),
            (None, None) => (dash.clone(), t(Key::WbNotRead).to_string()),
        };
        let (received, received_mark) = match self.shell.checked.as_ref().map(|x| &x.file) {
            Some(crate::checkx::Side::Compared(d)) if d.matched() => (t(Key::DeliveryMatch).to_string(), Some(Mark::Ok)),
            Some(crate::checkx::Side::Compared(_)) => (t(Key::DeliveryMismatch).to_string(), Some(Mark::Bad)),
            _ => (dash.clone(), None),
        };
        Grantee {
            need: Tile { figure: need, sub: need_sub, mark: None, red: need_red },
            live: Tile { figure: live, sub: live_sub, mark: None, red: false },
            received: Tile { figure: received, sub: String::new(), mark: received_mark, red: false },
        }
    }

    pub fn recent_held(&self) -> Vec<Recent> {
        let mut recent: Vec<Recent> = Vec::new();
        let mut push = |mark: Mark, said: String, to: Place, held: Option<String>| recent.push(Recent { mark, said, to, held });
        if let Some(x) = self.shell.checked.as_ref() {
            let (k, m) = match crate::checkx::summary(x) {
                crate::checkx::Summary::AllMatch => (Key::U3CheckAllPass, Mark::Ok),
                crate::checkx::Summary::Mismatched(_) => (Key::U3CheckFail, Mark::Bad),
                crate::checkx::Summary::Incomplete => (Key::U3CheckSomeMissing, Mark::Warn),
                crate::checkx::Summary::Undecided => (Key::CheckUndecided, Mark::Warn),
            };
            push(m, fill1(Key::U4RecentChecked, t(k)), Place::View(View::Verify, crate::nav::tab::VERIFY_CHECK), None);
        }
        for a in &self.shell.alarms {
            let name = self.held_record_name(&a.grant);
            let k = match a.kind {
                crate::sentinelx::Kind::Revoked => Key::U4RecentRevoked,
                crate::sentinelx::Kind::Handed => Key::U4RecentHanded,
            };
            push(Mark::Bad, fill1(k, &name), Place::View(View::MyGrants, 0), Some(a.grant.clone()));
        }
        if let Some(v) = self.shell.verified.as_ref() {
            let ok = verified_head(v).1 == Mark::Ok;
            push(if ok { Mark::Ok } else { Mark::Bad }, fill2(Key::U4RecentVerified, &width::file_name(&v.path), t(if ok { Key::U4NoMismatch } else { Key::U3CheckFail })), Place::View(View::Verify, crate::nav::tab::VERIFY_WORK), None);
        }
        let queued = crate::queue::density(self.shell.rows.as_ref().map(|(r, _)| r.as_slice()), self.shell.queue.len()).behind;
        if queued > 0 {
            push(Mark::Warn, fill1(Key::U4RecentQueued, &queued.to_string()), Place::View(View::Works, crate::nav::tab::WORKS_PENDING), None);
        }
        recent
    }

    pub fn me(&self) -> (String, String) {
        let row = self.shell.identities.as_ref().and_then(|r| r.now().map(|(x, _)| x));
        match row {
            Some(r) => (id_name(r), t(id_kind_key(r.kind())).to_string()),
            None => (t(Key::Unnamed).to_string(), t(Key::IdNone).to_string()),
        }
    }

    pub fn read_said(&self, now: f64) -> String {
        match self.shell.chain_read_at {
            Some(at) => {
                let ago = (now - at).max(0.0) as u64;
                let wall = crate::when::wall_secs();
                fill1(Key::NavReadAt, &crate::when::clock_or_day(wall.saturating_sub(ago), wall))
            }
            None => t(Key::NavReadNever).to_string(),
        }
    }
}

pub fn doing_said(name: &str, n: usize) -> String {
    if n > 1 { fill2(Key::NavDoingMore, name, &n.to_string()) } else { fill1(Key::NavDoing, name) }
}

fn tile_out(x: &Tile) -> Value {
    obj(vec![("figure", s(&x.figure)), ("sub", s(&x.sub)), ("shade", text(x.mark.map(super::mark_shade).or(x.red.then_some("bad")))), ("kind", text(x.mark.map(Mark::as_str)))])
}

pub fn status_out(shell: &crate::shell::Shell, beat: &crate::turn::Beat, now: f64) -> Value {
    let seen = super::seen(shell);
    let flying: Vec<_> = shell.tasks.flying().into_iter().filter(|k| super::said::task_long(*k)).collect();
    if let Some(k) = flying.first() {
        let done = crate::task::stage(*k).and_then(|x| x.frac()).map(|f| super::n((f.clamp(0.0, 1.0) * 1_000.0) as u64));
        return obj(vec![("word", s(doing_said(t(seen.kind_word(*k)), flying.len()))), ("shade", s("blue")), ("kind", s("doing")), ("permille", opt(done, |v| v))]);
    }
    if !beat.syncing.is_empty() {
        return super::state(t(Key::NavReading), "grey", "reading");
    }
    if shell.status.is_some() {
        return super::state(t(Key::NavReadFailed), "bad", "failed");
    }
    super::state(seen.read_said(now), "grey", if shell.chain_read_at.is_some() { "read" } else { "never" })
}

pub fn out(shell: &crate::shell::Shell) -> Value {
    let seen = super::seen(shell);
    let at = seen.remembered_at();
    let mut rows = vec![("fetch", text(seen.fetch_said()))];
    match shell.settings.role {
        crate::roles::Role::Author => {
            let a = seen.author(&seen.work_lines());
            let card = seen.send_card();
            rows.extend([
                ("role", s("author")),
                ("pending", obj(vec![("kind", s(card.kind)), ("n", super::len(card.n)), ("figure", s(&card.figure)), ("foot", opt(card.foot.0, |m| marked(m, &card.foot.1))), ("said", s(&card.foot.1)), ("can", b(card.can()))])),
                ("ledger", tile_out(&a.ledger)),
                ("works", tile_out(&a.works)),
                ("due", tile_out(&a.expiring)),
                ("recent", list(&seen.recent_entries(), |r| entry_out(r, at))),
                ("recentEmpty", s(seen.recent_empty())),
            ]);
        }
        crate::roles::Role::Grantee => {
            let g = seen.grantee();
            rows.extend([
                ("role", s("grantee")),
                ("need", tile_out(&g.need)),
                ("live", tile_out(&g.live)),
                ("received", tile_out(&g.received)),
                ("recent", list(&seen.recent_held(), |r| obj(vec![("state", marked(r.mark, &r.said)), ("go", super::alerts::place_out(&r.to)), ("held", text(r.held.as_ref()))]))),
                ("recentEmpty", s(t(Key::U4RecentNone))),
            ]);
        }
    }
    obj(rows)
}
