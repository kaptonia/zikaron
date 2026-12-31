use super::*;
use crate::shown::settings::{UpdateRow as Row, UpdateTurn as Turn};
pub(super) use crate::shown::settings::UpdatePress as Press;

const BAR_W: f32 = 120.0;

impl Win {
    pub(super) fn update_row(&self) -> Row {
        self.seen().update_row()
    }

    pub(super) fn update_turns(&self) -> [Turn; 3] {
        self.seen().update_turns()
    }

    pub(super) fn update_key_on(&self, p: Press) -> (bool, bool) {
        let checking = self.shell.tasks.in_flight(crate::task::Kind::UpdateCheck);
        match p {
            Press::Check => (!checking, checking),
            Press::Fetch => (!checking, false),
            _ => (true, false),
        }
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
                f.key("update-row");
                f.with(ui, t(Key::UpdateRow), "", |ui| {
                    if let Some((k, p, first)) = row.key {
                        let role = if first { Role::Primary } else { Role::Secondary };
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
        if turn::update_due(&mut self.shell) {
            self.own_update_go(Press::Check, now, true);
        }
        wake_in(ctx, turn::update_wake(&self.shell));
        if let Some(say) = self.shell.update.say.take() {
            let l = said::update_notice(say);
            let keys = line_keys(&l);
            let id = self.toasts.say_staying(l.text, Tone::Note, now, keys);
            self.ux.update_notice = Some((id, say));
        } else if let Some((id, say)) = self.ux.update_notice {
            let l = said::update_notice(say);
            let keys = line_keys(&l);
            if !self.shell.update.stands(&say) {
                self.toasts.withdraw(id, now);
                self.ux.update_notice = None;
            } else if !self.toasts.reword(id, l.text, keys) {
                self.ux.update_notice = None;
            }
        }
    }
}
