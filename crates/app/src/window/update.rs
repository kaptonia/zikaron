use super::*;
use crate::update::{shown, Phase, Say};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Press {
    Check,
    Fetch,
    Open,
    Cancel,
    AutoCheck(bool),
    AutoFetch(bool),
    Small(bool),
}

pub(super) struct Row {
    pub lead: Option<Mark>,
    pub line: String,
    pub small: String,
    pub bar: Option<f32>,
    pub key: Option<(Key, Press, Role)>,
}

pub(super) struct Turn {
    pub title: &'static str,
    pub sub: &'static str,
    pub on: bool,
    pub enabled: bool,
    pub press: Press,
}

const BAR_W: f32 = 120.0;

impl Win {
    pub(super) fn update_row(&self) -> Row {
        let u = &self.shell.update;
        let check = Some((Key::UpdateCheckGo, Press::Check, Role::Secondary));
        let row = |lead, line: String, small: String, key| Row { lead, line, small, bar: None, key };
        match &u.phase {
            Phase::Unknown => row(None, String::new(), String::new(), check),
            Phase::Current => row(Some(Mark::Ok), t(Key::UpdateCurrent).to_string(), String::new(), check),
            Phase::Unreached => row(Some(Mark::Warn), t(Key::UpdateUnreached).to_string(), String::new(), Some((Key::UpdateRetry, Press::Check, Role::Secondary))),
            Phase::NoPackage(_) => row(Some(Mark::Warn), t(Key::UpdateNoPackage).to_string(), String::new(), check),
            Phase::Found(r) => row(None, fill1(Key::UpdateFound, &shown(r.version)), fill2(Key::UpdateFoundSmall, &r.published, &size_say(r.package.size)), Some((Key::UpdateFetchGo, Press::Fetch, Role::Primary))),
            Phase::Fetching(r) => {
                let stage = crate::task::stage(crate::task::Kind::UpdateFetch).unwrap_or_default();
                if stage.at == crate::update::VERIFYING {
                    return row(Some(Mark::Busy), fill1(Key::UpdateVerifying, &shown(r.version)), String::new(), None);
                }
                let total = if stage.total > 0 { u64::from(stage.total) << 10 } else { r.package.size };
                let done = u64::from(stage.done) << 10;
                Row {
                    lead: None,
                    line: fill1(Key::UpdateFetching, &shown(r.version)),
                    small: format!("{} / {}", size_say(done), size_say(total)),
                    bar: Some(if total > 0 { done as f32 / total as f32 } else { 0.0 }),
                    key: Some((Key::CfBack, Press::Cancel, Role::Secondary)),
                }
            }
            Phase::Ready(r) => row(Some(Mark::Ok), fill1(Key::UpdateReady, &shown(r.version)), fill1(Key::UpdateReadySmall, &r.block.to_string()), Some((Key::UpdateInstall, Press::Open, Role::Primary))),
            Phase::Summed(r) => row(Some(Mark::Ok), fill1(Key::UpdateSummed, &shown(r.version)), t(Key::UpdateSummedSmall).to_string(), Some((Key::UpdateInstall, Press::Open, Role::Primary))),
            Phase::Failed { release, sums } => row(
                Some(Mark::Bad),
                fill1(if *sums { Key::UpdateSumsFailed } else { Key::UpdateChainFailed }, &shown(release.version)),
                t(Key::UpdateDeletedSmall).to_string(),
                Some((Key::UpdateRefetch, Press::Fetch, Role::Secondary)),
            ),
            Phase::Unverified(r) => row(Some(Mark::Warn), fill1(Key::UpdateUnverified, &shown(r.version)), t(Key::UpdateNoMainnet).to_string(), Some((Key::UpdateRetry, Press::Fetch, Role::Secondary))),
        }
    }

    pub(super) fn update_key_on(&self, p: Press) -> (bool, bool) {
        let checking = self.shell.tasks.in_flight(crate::task::Kind::UpdateCheck);
        match p {
            Press::Check => (!checking, checking),
            Press::Fetch => (!checking, false),
            _ => (true, false),
        }
    }

    pub(super) fn update_turns(&self) -> [Turn; 3] {
        let unlocked = self.shell.unlocked();
        let m = &self.shell.machine;
        let (check_on, fetch_on, small_on) = (m.update_check, m.update_fetch, m.takes_small());
        [
            Turn { title: t(Key::UpdateAutoCheck), sub: "", on: check_on, enabled: unlocked, press: Press::AutoCheck(!check_on) },
            Turn { title: t(Key::UpdateAutoFetch), sub: t(Key::UpdateAutoFetchSub), on: check_on && fetch_on, enabled: unlocked && check_on, press: Press::AutoFetch(!fetch_on) },
            Turn { title: t(Key::UpdateSmall), sub: t(Key::UpdateSmallSub), on: small_on, enabled: unlocked, press: Press::Small(!small_on) },
        ]
    }

    pub(super) fn update_card(&mut self, ui: &mut egui::Ui, now: f64) {
        let turns = self.update_turns();
        let row = self.update_row();
        let (on, busy) = row.key.map_or((true, false), |(_, p, _)| self.update_key_on(p));
        let mut pressed: Option<Press> = None;
        stagger(ui, 1, |ui| {
            card::form(ui, |ui, f| {
                let mut trail_h = if row.key.is_some() { zikaron_ui::tokens::KEY_H } else { 0.0 };
                if !row.line.is_empty() {
                    trail_h = trail_h.max(card::status_size(ui, row.lead, &row.line, &row.small).y);
                }
                f.trail_height(trail_h);
                f.with(ui, t(Key::UpdateRow), "", |ui| {
                    if let Some((k, p, role)) = row.key {
                        let phase = if busy { key::Phase::Busy { frac: None } } else { key::Phase::Idle };
                        if key::show(ui, key::Key::new(t(k), role).enabled(on).phase(phase)).clicked() {
                            pressed = Some(p);
                        }
                    }
                    if let Some(frac) = row.bar {
                        let _ = card::bar(ui, frac, BAR_W);
                    }
                    if !row.line.is_empty() {
                        let _ = card::status(ui, row.lead, &row.line, &row.small);
                    }
                });
                for s in &turns {
                    if f.switch(ui, s.title, s.sub, s.on, s.enabled) {
                        pressed = Some(s.press);
                    }
                }
            });
        });
        if let Some(p) = pressed {
            self.own_update_go(p, now, false);
        }
    }

    pub(super) fn update_turn(&mut self, ctx: &egui::Context, now: f64) {
        self.shell.keep_small_line();
        let wall = crate::when::wall_secs();
        let busy = self.shell.tasks.in_flight(crate::task::Kind::UpdateCheck) || self.shell.tasks.in_flight(crate::task::Kind::UpdateFetch);
        let check_on = self.shell.machine.update_check;
        if self.shell.update.due(check_on, self.shell.unlocked(), busy, wall) {
            self.own_update_go(Press::Check, now, true);
        }
        if matches!(self.shell.update.phase, Phase::Fetching(_)) {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        } else if self.shell.update.auto && check_on {
            let left = self.shell.update.checked_at.map_or(crate::update::EVERY, |at| at.saturating_add(crate::update::EVERY).saturating_sub(wall));
            ctx.request_repaint_after(std::time::Duration::from_secs(left.clamp(60, 3_600)));
        }
        if let Some(say) = self.shell.update.say.take() {
            let (text, keys) = notice_words(say);
            let id = self.toasts.say_staying(text, Tone::Note, now, keys);
            self.ux.update_notice = Some((id, say));
        } else if let Some((id, say)) = self.ux.update_notice {
            let (text, keys) = notice_words(say);
            if !self.shell.update.stands(&say) {
                self.toasts.withdraw(id, now);
                self.ux.update_notice = None;
            } else if !self.toasts.reword(id, text, keys) {
                self.ux.update_notice = None;
            }
        }
    }
}

fn notice_words(say: Say) -> (String, Vec<(String, zikaron_ui::toast::Act)>) {
    let name = t(Key::AppName);
    let (text, word, tag) = match say {
        Say::CanUpdate(v) => (fill2(Key::UpdateToastCan, name, &shown(v)), Key::UpdateFetchGo, UPDATE_FETCH_TAG),
        Say::Ready(v) => (fill2(Key::UpdateToastReady, name, &shown(v)), Key::UpdateInstall, UPDATE_OPEN_TAG),
        Say::Summed(v) => (fill2(Key::UpdateToastSummed, name, &shown(v)), Key::UpdateInstall, UPDATE_OPEN_TAG),
    };
    (text, vec![(t(word).to_string(), zikaron_ui::toast::Act::Tag(tag))])
}
