use super::*;
use crate::shown::verify::{audit_said, supply, AuditSaid, AuditState, Checked};
use zikaron_ui::inform;

impl Win {
    pub(super) fn check_page(&mut self, ui: &mut egui::Ui, now: f64) {
        self.takes_drops();
        if self.typed.ck_endpoints.trim().is_empty() && !self.shell.endpoints.is_empty() {
            self.typed.ck_endpoints = self.shell.endpoints.iter().map(|e| e.spec()).collect::<Vec<_>>().join("\n");
        }
        if self.typed.ck_registry.trim().is_empty() {
            if let Some(r) = self.shell.settings.registry() {
                self.typed.ck_registry = r.hex();
                self.typed.ck_from = self.shell.settings.from_block().to_string();
            }
        }
        let mut go = false;
        stagger(ui, 1, |ui| self.check_form(ui, now, &mut go));
        stagger(ui, 2, |ui| {
            if self.check_result(ui, now) {
                go = true;
            }
        });
        if go {
            self.start_check(now);
        }
    }

    fn check_form(&mut self, ui: &mut egui::Ui, now: f64, go: &mut bool) {
        let phase = self.phase_of(crate::task::Kind::Check);
        let reg_bad = crate::addressedx::not_address(&self.typed.ck_registry, crate::addressedx::Takes::Address);
        let ready = !self.typed.ck_typed.trim().is_empty() && !reg_bad;
        let opt = t(Key::U3Optional);
        let mono = fields::Look { mono: true, ..Default::default() };
        let mut hops: Vec<String> = self.typed.ck_ledgers.lines().map(|l| l.trim().to_string()).collect();
        if hops.is_empty() {
            hops.push(String::new());
        }
        let summary = fill1(Key::CheckHopsSay, &hops.len().to_string());
        fields::card(ui, |ui, st| {
            st.field(ui, t(Key::U3CheckPaste), None, None, |ui, w| {
                let (_, pick) = fields::joined(ui, &mut self.typed.ck_typed, t(Key::WbCheckHint), w, mono, Some(|ui: &mut egui::Ui| fields::inner_key(ui, t(Key::PickFile), None).clicked()));
                if let Some(p) = path_answer(ui.ctx(), egui::Id::new("zikaron-path-check-typed"), pick.unwrap_or(false), crate::platform::Pick::File) {
                    self.typed.ck_typed = p;
                }
            });
            zikaron_ui::fields::rows(ui, |ui, f| {
                for which in [OneStop::File, OneStop::Terms] {
                    self.check_side_row(ui, f, which, now);
                }
                let _ = f.fold(ui, "check-basis", t(Key::U3MoreOptions), &summary, |ui, f| {
                    let mut changed = false;
                    let room = (ui.available_width() * 0.5).max(80.0);
                    for (i, hop) in hops.iter_mut().enumerate() {
                        let (_, asked) = f.line(ui, None, &fill1(Key::CheckHop, &(i + 1).to_string()), "", false, false, c(C::Ink), |ui| {
                            let k = key::show_w(ui, key::Key::new(t(Key::PickFolder), Role::Secondary), 92.0).clicked();
                            inform::place(ui, hop, t(Key::PickNone), room);
                            k
                        });
                        if let Some(p) = path_answer(ui.ctx(), egui::Id::new(("zikaron-path-check-hop", i)), asked, crate::platform::Pick::Folder) {
                            *hop = p;
                            changed = true;
                        }
                    }
                    let add = f.add_row(ui, t(Key::CheckAddHop)).clicked();
                    if let Some(p) = path_answer(ui.ctx(), egui::Id::new("zikaron-path-check-add-hop"), add, crate::platform::Pick::Folder) {
                        hops.push(p);
                        changed = true;
                    }
                    if changed {
                        while hops.last().map(|h| h.is_empty()).unwrap_or(false) {
                            hops.pop();
                        }
                        self.typed.ck_ledgers = hops.join("\n");
                    }
                    f.panel(ui, |ui| {
                        fields::stack(ui, |ui, st| {
                            st.field(ui, t(Key::CheckNodes), Some(opt), None, |ui, _| input::area_hint(ui, &mut self.typed.ck_endpoints, 2, t(Key::OnePerLine)));
                            st.field(ui, t(Key::CheckRegistryFor), Some(opt), reg_bad.then(|| (t(Key::KitToWhyAddress), true)), |ui, w| fields::line(ui, &mut self.typed.ck_registry, "0x\u{2026}", w, fields::Look { bad: reg_bad, ..mono }));
                            st.pair(
                                ui,
                                |ui, st| st.field(ui, t(Key::CheckFrom), None, None, |ui, w| fields::line(ui, &mut self.typed.ck_from, t(Key::BatchSizeHint), w, mono)),
                                |ui, st| st.field(ui, t(Key::CheckAsOfSecs), Some(opt), None, |ui, w| fields::line(ui, &mut self.typed.ck_now, "", w, mono)),
                            );
                        });
                    });
                });
            });
            st.foot(ui, |ui| {
                let _page = page::Page::new();
                if key::show(ui, key::Key::new(t(Key::NavVerifyView), Role::Primary).enabled(ready).why(t(if reg_bad { Key::KitToWhyAddress } else { Key::U3CheckNotYet })).phase(phase)).clicked() {
                    *go = true;
                }
            });
        });
        self.stage_line(ui, crate::task::Kind::Check);
    }

    fn check_side_row(&mut self, ui: &mut egui::Ui, f: &mut card::Form, which: OneStop, now: f64) {
        let drop_key = match which {
            OneStop::File => Key::OsFileDrop,
            OneStop::Terms => Key::OsTermsDrop,
        };
        let held = ui.ctx().input(|i| !i.raw.dropped_files.is_empty());
        if drop::dragging(ui.ctx()) || held {
            let d = f.free(ui, |ui| drop::zone(ui, which.salt(), None, &[t(drop_key)], None, tk::INPUT_H, drop::Shape::Line, true));
            if let Some(p) = self.drop_or_pick(ui.ctx(), which.salt(), &d, crate::platform::Pick::File, now) {
                *self.ck_side(which) = p;
            }
            return;
        }
        let path = self.ck_side(which).clone();
        let title = t(which.title());
        let chosen = !path.trim().is_empty();
        let said = if chosen {
            let size = self.size_of_path(&path, now).map(size_say).unwrap_or_default();
            if size.is_empty() { width::file_name(&path) } else { format!("{} \u{b7} {}", width::file_name(&path), size) }
        } else {
            String::new()
        };
        let room = (ui.available_width() * 0.45).max(80.0);
        f.quiet_next(t(Key::U3Optional));
        let (_, (pick, remove)) = f.line(ui, None, title, "", false, false, c(C::Ink), |ui| {
            if chosen {
                let remove = key::key(ui, t(Key::KitRemove), Role::Secondary, true).clicked();
                let pick = key::key(ui, t(Key::U3TermsSwap), Role::Secondary, true).clicked();
                paint::line(ui, &said, Type::Note, c(C::Ink2), room);
                (pick, remove)
            } else {
                let pick = key::show_w(ui, key::Key::new(t(Key::PickFile), Role::Secondary), 92.0).clicked();
                inform::place(ui, "", t(Key::PickNone), room);
                (pick, false)
            }
        });
        if remove {
            self.ck_side(which).clear();
        } else if let Some(p) = path_answer(ui.ctx(), egui::Id::new(("zikaron-path-drop", which.salt())), pick, crate::platform::Pick::File) {
            *self.ck_side(which) = p;
        }
    }

    pub(super) fn start_check(&mut self, now: f64) {
        let a = self.check_action();
        self.ux.u3.check_for = Some(format!("{a:?}"));
        self.ux.u3.check_refused = match self.act(a, now) {
            Applied::Trouble(f) => Some(f),
            _ => None,
        };
    }

    fn check_result(&mut self, ui: &mut egui::Ui, now: f64) -> bool {
        let running = self.shell.tasks.in_flight(crate::task::Kind::Check);
        if running {
            card::card(ui, |ui| {
                ui.spacing_mut().item_spacing.y = tk::S3;
                for _ in 0..3 {
                    states::skeleton_lines(ui, &[0.2, 0.62]);
                }
                states::skeleton_lines(ui, &[0.7, 0.55, 0.8, 0.45, 0.6]);
            });
            return false;
        }
        if self.ux.u3.check_for.as_deref().is_some_and(|a| a != format!("{:?}", self.check_action())) {
            return false;
        }
        if let Some(f) = self.ux.u3.check_refused.clone().or_else(|| self.shell.failed.get(&crate::task::Kind::Check).cloned()) {
            card::form(ui, |ui, form| form.summary(ui, Glyph::No, card::Tint::Bad, t(Key::U3CheckFailed), None, f.human(), |_| ()));
            let shown = f.shown();
            if !shown.is_empty() {
                details_card(ui, "check-err", &[(t(Key::U3RawError), Val::mono(shown))]);
            }
            return false;
        }
        let Some(x) = self.shell.checked.clone() else {
            return false;
        };
        let x = crate::checkx::as_shown(&x, &self.shell.audits.state(&x.audit_key));
        let mut go = false;
        let mut go_settings = false;
        let r = self.seen().grant_read(&x);
        let (glyph, tint) = match r.mark {
            Mark::Ok => (Glyph::Ok, card::Tint::Ok),
            Mark::Bad => (Glyph::No, card::Tint::Bad),
            _ => (Glyph::Warn, card::Tint::Warn),
        };
        let mut take = false;
        stagger(ui, 3, |ui| {
            card::form(ui, |ui, f| {
                take = f.summary(ui, glyph, tint, &r.verdict, None, &r.record, |ui| match r.take_why {
                    Some(why) => key::show(ui, key::Key::new(t(Key::DoExtract), Role::Secondary).enabled(why.is_none()).why(why.unwrap_or(""))).clicked(),
                    None => false,
                });
                if let Some(x) = &r.facts {
                    f.facts(ui, &[(t(Key::OsGrantor), card::Fact::Mono(&x.grantor)), (t(Key::U3Window), card::Fact::Text(&x.window)), (t(Key::U4RecordFirstAt), card::Fact::Mono(&x.first))]);
                }
            });
        });
        if let (true, Some((path, plan))) = (take, x.takes.as_ref()) {
            self.extract_open_from(ExtractFrom { path: path.clone(), takes: plan.clone(), names: Vec::new() });
        }
        stagger(ui, 4, |ui| {
            card::section(ui, t(Key::OsSixChecks), "", |ui| {
                card::form(ui, |ui, f| {
                    for l in &r.lines {
                        match l {
                            Checked::Pill { title, sub, word, tone } => {
                                let _ = f.line(ui, None, title, sub, false, false, c(C::Ink), |ui| mark::pill(ui, word, *tone));
                            }
                            Checked::Settings(note) => go_settings |= f.act(ui, note, "", key::Key::new(t(Key::CheckGoSettings), Role::Secondary)).clicked(),
                            Checked::Note(note) => f.note(ui, note),
                            Checked::Info(title, m, said) => {
                                let _ = f.info(ui, title, card::Show::Mark(*m, said));
                            }
                            Checked::Hop(m, head) => {
                                let _ = f.row_with(ui, Some(*m), head, "", card::Value::None, |_| {});
                            }
                        }
                    }
                });
            });
        });
        let mut audit = false;
        stagger(ui, 5, |ui| {
            card::section(ui, t(Key::AuditSection), "", |ui| {
                card::form(ui, |ui, f| audit = audit_rows(ui, f, &self.shell.audits.state(&x.audit_key)));
            });
        });
        if audit {
            self.act(Action::AuditCheck, now);
        }
        stagger(ui, 6, |ui| {
            card::section(ui, t(Key::LedgerSources), "", |ui| {
                card::form(ui, |ui, f| {
                    for i in 0..x.judged.hops.len() {
                        self.check_source(ui, f, &x, i, &mut go);
                    }
                });
            });
        });
        let refs: Vec<(&str, Val)> = r.details.iter().map(|(k, v)| (k.as_str(), v.clone())).collect();
        stagger(ui, 7, |ui| details_card(ui, "check-evidence", &refs));
        if go_settings {
            self.go(Place::Settings(Section::Network), now);
        }
        go
    }
}

pub(super) fn audit_rows(ui: &mut egui::Ui, f: &mut card::Form, state: &AuditState) -> bool {
    let room = (ui.available_width() * 0.5).max(80.0);
    let row = |ui: &mut egui::Ui, f: &mut card::Form, title: Key, word: Key, said: &str, font: Type, ink: C| {
        let (_, go) = f.line(ui, None, t(title), "", false, false, c(C::Ink), |ui| {
            let go = key::show_w(ui, key::Key::new(t(word), Role::Secondary), 92.0).clicked();
            paint::line(ui, said, font, c(ink), room);
            go
        });
        go
    };
    match audit_said(state) {
        AuditSaid::None => row(ui, f, Key::AuditWhole, Key::AuditDo, t(Key::AuditNone), Type::Note, C::Ink2),
        AuditSaid::Running => {
            let _ = f.info(ui, t(Key::AuditWhole), card::Show::Mark(Mark::Work, t(Key::AuditRunning)));
            false
        }
        AuditSaid::Failed(why) => row(ui, f, Key::AuditWhole, Key::AuditAgain, &why, Type::Note, C::Ink2),
        AuditSaid::Done { verdict, label, to } => {
            if let Some((words, tone)) = verdict {
                let _ = f.info(ui, t(Key::U3Verdict), card::Show::Pill(words, tone));
            }
            if let Some((entries, words, tone)) = &label {
                let _ = f.line(ui, None, t(Key::WbAudit), "", false, false, c(C::Ink), |ui| {
                    paint::line(ui, entries, Type::Note, c(C::Ink2), room);
                    mark::pill(ui, words, *tone)
                });
            }
            row(ui, f, Key::AuditTo, Key::AuditAgain, &to, Type::Mono, C::Ink)
        }
    }
}

impl Win {
    fn check_source(&mut self, ui: &mut egui::Ui, f: &mut card::Form, x: &crate::checkx::Checked, hop: usize, go: &mut bool) {
        let s = supply(x, hop);
        let settled = s.settled;
        let mut open = !settled && self.ux.u3.ck_source_open == Some(hop);
        let open_k = key::Key::new(s.open, Role::Secondary);
        let again_k = key::Key::new(t(Key::CheckRefetch), Role::Secondary);
        let kw = key::size_of(ui, &open_k).x.max(if s.remote.is_some() { key::size_of(ui, &again_k).x } else { 0.0 });
        let mut hit = false;
        let _ = f.row_with(ui, Some(s.mark), &s.title, "", card::Value::None, |ui| {
            if !settled {
                hit = key::show_w(ui, open_k, kw).clicked();
            }
        });
        if hit {
            open = !open;
        }
        if let Some(r) = &s.remote {
            let _ = f.row_with(ui, None, r, "", card::Value::None, |ui| {
                if key::show_w(ui, again_k, kw).clicked() {
                    *go = true;
                }
            });
        }
        for miss in &s.misses {
            let _ = f.row_with(ui, Some(Mark::Warn), miss, "", card::Value::None, |_| ());
        }
        self.ux.u3.ck_source_open = if open { Some(hop) } else if self.ux.u3.ck_source_open == Some(hop) { None } else { self.ux.u3.ck_source_open };
        if open {
            let mut lines: Vec<String> = self.typed.ck_ledgers.lines().map(|l| l.to_string()).collect();
            while lines.len() <= hop {
                lines.push(String::new());
            }
            let mut changed = false;
            f.panel(ui, |ui| {
                fields::stack(ui, |ui, st| {
                    st.field(ui, t(Key::CheckIssuerLedger), None, None, |ui, w| {
                        let mono = fields::Look { mono: true, ..Default::default() };
                        let (resp, pick_hit) = fields::joined(ui, &mut lines[hop], t(Key::CheckIssuerLedgerHint), w, mono, Some(|ui: &mut egui::Ui| fields::inner_key(ui, pick_label(crate::platform::Pick::FileOrFolder), None).clicked()));
                        changed |= resp.changed();
                        if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !lines[hop].trim().is_empty() {
                            *go = true;
                        }
                        if let Some(p) = path_answer(ui.ctx(), egui::Id::new(("zikaron-path-issuer-ledger", hop)), pick_hit.unwrap_or(false), crate::platform::Pick::FileOrFolder) {
                            lines[hop] = p;
                            changed = true;
                            *go = true;
                        }
                    });
                });
            });
            if changed {
                while lines.last().map(|h| h.trim().is_empty()).unwrap_or(false) {
                    lines.pop();
                }
                self.typed.ck_ledgers = lines.join("\n");
            }
        }
    }

    pub(super) fn files_of(&mut self, id: &str, now: f64) -> Vec<String> {
        let table = self.shell.rows_gen;
        let held = self.ux.files_of.get(id).cloned();
        if let Some((at, v)) = &held {
            if *at == table {
                return v.clone();
            }
        }
        match self.peek(crate::peekx::Ask::Files { id: id.to_string(), table }, now) {
            Some(crate::peekx::Got::Files(names)) => {
                self.ux.files_of.insert(id.to_string(), (table, names.clone()));
                names
            }
            _ => held.map(|(_, v)| v).unwrap_or_default(),
        }
    }

    pub(super) fn size_of_path(&mut self, path: &str, now: f64) -> Option<u64> {
        if let Some(n) = self.ux.sizes.get(path) {
            return *n;
        }
        match self.peek(crate::peekx::Ask::Size { path: path.to_string() }, now) {
            Some(crate::peekx::Got::Size(n)) => {
                self.ux.sizes.insert(path.to_string(), n);
                n
            }
            _ => None,
        }
    }
}
