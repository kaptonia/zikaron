use super::*;
use crate::shown::alerts::{AlertLine, BarGo};

impl Win {
    pub(super) fn banner(&mut self, ui: &mut egui::Ui, now: f64) {
        let on_data = self.route() == crate::nav::Route::Section(Section::Data);
        let Some(bar) = self.seen().bar(on_data) else { return };
        let Some((go, word)) = bar.key else {
            states::note_box(ui, &bar.word);
            return;
        };
        let kind = if bar.mark == Mark::Warn { states::Banner::Warn } else { states::Banner::Bad };
        let press = |ui: &mut egui::Ui| match bar.kind {
            "broken" => key::key(ui, t(Key::DoRecover), Role::Secondary, true).clicked(),
            _ => key::key(ui, word, Role::Secondary, true).clicked(),
        };
        if states::banner(ui, kind, &bar.word, press) {
            match go {
                BarGo::Back => {
                    self.act(Action::LeaveOldData, now);
                }
                BarGo::Data => self.go(Place::Settings(Section::Data), now),
                BarGo::Writer => {
                    self.act(Action::TakeWriter, now);
                }
            }
        }
    }

    fn alert_lines(&self) -> Vec<AlertLine> {
        self.seen().alert_lines(self.ux.watch_rows.clone().unwrap_or_else(|| self.shell.watch_rows()))
    }

    pub(super) fn alert_count(&self) -> usize {
        self.alert_lines().len()
    }

    pub(super) fn alerts_page(&mut self, ui: &mut egui::Ui, now: f64) {
        self.ensure_rows(now);
        self.ensure_grants(now);
        let lines = self.alert_lines();
        let can_send = self.send_all_ready();
        let mut go: Option<Place> = None;
        let mut send = false;
        stagger(ui, 0, |ui| {
            if lines.is_empty() {
                card::card_pad(ui, egui::vec2(ALL_CLEAR_PAD_X, ALL_CLEAR_PAD_Y), |ui| all_clear(ui, t(Key::AlertsNone)));
                return;
            }
            card::form(ui, |ui, f| {
                for l in &lines {
                    let sends = l.sends() && can_send;
                    if sends {
                        let (_, hit) = f.line(ui, Some(card::Lead::Mark(l.mark)), &l.title, &l.said, false, false, c(C::Ink), |ui| key::key(ui, t(Key::U3SendAll), Role::Secondary, true).clicked());
                        send |= hit;
                    } else if f.big(ui, Some(l.mark), &l.title, &l.said, l.go.map(|_| "")).clicked() {
                        go = l.to;
                    }
                }
            });
        });
        if let Some((k, detail)) = self.shell.status.clone() {
            stagger(ui, 1, |ui| {
                card::form(ui, |ui, f| {
                    let _ = f.fold(ui, "watch-status", t(Key::SetEvidence), "", |ui, f| f.note(ui, &fill1(k, &detail)));
                });
            });
        }
        if send {
            self.send_all_unanchored(now);
        }
        if let Some(p) = go {
            self.go(p, now);
        }
    }
}

const ALL_CLEAR_PAD_X: f32 = 20.0;
const ALL_CLEAR_PAD_Y: f32 = 44.0;

fn all_clear(ui: &mut egui::Ui, s: &str) {
    const MARK: f32 = 40.0;
    let w = ui.available_width();
    let text = paint::galley(ui, s, Type::Body, c(C::Ink2));
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, MARK + 10.0 + text.size().y), egui::Sense::hover());
    mark::paint_mark(ui.ctx(), ui.painter(), egui::pos2(rect.center().x, rect.top() + MARK / 2.0), Mark::Ok, MARK);
    ui.painter().galley(egui::pos2(rect.center().x - text.size().x / 2.0, rect.top() + MARK + 10.0), text, c(C::Ink2));
}

impl Win {
    pub(super) fn marked_title(&self) -> Option<String> {
        self.seen().marked_title()
    }

    pub(super) fn genesis_offered(&mut self) {
        if self.ux.wizard.is_none() && self.shell.take_unwritten_due() {
            crate::action::ask_unwritten(&mut self.shell);
        }
    }
}
