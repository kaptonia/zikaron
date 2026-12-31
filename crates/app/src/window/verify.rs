use super::*;

use crate::shown::verify::Said;
use zikaron_ui::inform;

impl Win {
    pub(super) fn verify_input(&self) -> String {
        format!("{}\n{}", self.typed.vf_path.trim(), self.typed.vf_work.trim())
    }

    pub(super) fn verify_file_set(&mut self, path: Option<String>) {
        crate::verifyx::file_turn_next();
        self.typed.vf_file = path.unwrap_or_default();
        let file = self.typed.vf_file.trim().to_string();
        let given = (!file.is_empty()).then(|| crate::verifyx::GivenFile::reading(&file));
        if let Some(v) = self.shell.verified.as_mut() {
            v.refile(given);
        }
        self.ux.u4.see_asked = !file.is_empty();
    }

    fn verify_file_follow(&mut self, now: f64) {
        let file = self.typed.vf_file.trim().to_string();
        let Some(v) = self.shell.verified.as_mut() else { return };
        if file.is_empty() || v.file.as_ref().is_some_and(|f| f.path != file) {
            if !file.is_empty() || v.file.is_some() {
                let given = (!file.is_empty()).then(|| crate::verifyx::GivenFile::reading(&file));
                v.refile(given);
                self.ux.u4.see_asked = !file.is_empty();
            }
        } else if v.file.is_none() {
            v.refile(Some(crate::verifyx::GivenFile::reading(&file)));
            self.ux.u4.see_asked = true;
        }
        if self.ux.u4.see_asked && !self.shell.tasks.in_flight(crate::task::Kind::Fingerprint) {
            self.ux.u4.see_asked = false;
            let _ = self.act(Action::SeeFile { path: file }, now);
        }
    }

    fn verify_file_row(&mut self, ui: &mut egui::Ui, f: &mut card::Form, now: f64) -> bool {
        let held = ui.ctx().input(|i| !i.raw.dropped_files.is_empty());
        if drop::dragging(ui.ctx()) || held {
            let d = f.free(ui, |ui| drop::zone(ui, "verify-file", None, &[t(Key::U3DropTitle)], None, tk::INPUT_H, drop::Shape::Line, true));
            return match self.drop_or_pick(ui.ctx(), "verify-file", &d, crate::platform::Pick::FileOrFolder, now) {
                Some(p) => {
                    self.verify_file_set(Some(p));
                    true
                }
                None => false,
            };
        }
        let path = self.typed.vf_file.clone();
        let chosen = !path.trim().is_empty();
        let size = if chosen { self.size_of_path(&path, now).map(size_say).unwrap_or_default() } else { String::new() };
        let room = (ui.available_width() * 0.45).max(80.0);
        f.quiet_next(t(Key::U3Optional));
        let (_, (pick, remove)) = f.line(ui, None, t(Key::U3File), "", false, false, c(C::Ink), |ui| {
            if chosen {
                let remove = key::key(ui, t(Key::KitRemove), Role::Secondary, true).clicked();
                let pick = key::key(ui, t(Key::U3TermsSwap), Role::Secondary, true).clicked();
                let _ = card::file_name(ui, &width::file_name(&path), &size, &path, room);
                (pick, remove)
            } else {
                let pick = key::key(ui, pick_label(crate::platform::Pick::FileOrFolder), Role::Secondary, true).clicked();
                inform::place(ui, "", t(Key::PickNone), room);
                (pick, false)
            }
        });
        if remove {
            self.verify_file_set(None);
            return false;
        }
        match path_answer(ui.ctx(), egui::Id::new("zikaron-path-verify-file"), pick, crate::platform::Pick::FileOrFolder) {
            Some(p) => {
                self.verify_file_set(Some(p));
                true
            }
            None => false,
        }
    }

    pub(super) fn verify_page(&mut self, ui: &mut egui::Ui, tab: u8, now: f64) {
        use crate::nav::tab as T;
        let list = crate::nav::tabs(crate::nav::View::Verify, self.shell.settings.role);
        let labels: Vec<seg::Cell> = list.iter().map(|x| seg::Cell::from(t(tab_key(crate::nav::View::Verify, *x)))).collect();
        let cur = list.iter().position(|x| *x == tab).unwrap_or(0);
        let picked = stagger(ui, 0, |ui| ui.horizontal(|ui| seg::seg(ui, "verify-tabs", &labels, cur)).inner);
        ui.add_space(tk::S4 - ui.spacing().item_spacing.y);
        if let Some(i) = picked {
            self.seg_tab(Place::View(crate::nav::View::Verify, list[i]), now);
        }
        tab_body(ui, "verify", u64::from(tab), |ui| match tab {
            T::VERIFY_WORK => self.kit_verify(ui, now),
            T::VERIFY_OTHERS => self.others_page(ui, now),
            _ => self.check_page(ui, now),
        })
    }

    fn kit_verify(&mut self, ui: &mut egui::Ui, now: f64) {
        let for_this = self.ux.u4.verify_asked.as_deref().is_none_or(|p| p == self.verify_input());
        if for_this && !self.shell.tasks.in_flight(crate::task::Kind::Verify) {
            self.verify_file_follow(now);
        }
        let v = self.shell.verified.clone().filter(|_| for_this);
        let busy = self.shell.tasks.in_flight(crate::task::Kind::Verify);
        let mut go = false;
        if !busy && std::mem::take(&mut self.ux.u4.verify_again) {
            go = true;
        }
        if self.ux.u4.verify_autorun && !self.typed.vf_path.trim().is_empty() {
            self.ux.u4.verify_autorun = false;
            go = true;
        }
        let d = stagger(ui, 1, |ui| drop::zone(ui, "verify-drop", Some(Glyph::Inbox), &[t(Key::KitvDrop), t(Key::DropClickAny)], None, 150.0, drop::Shape::Column, true));
        if let Some(p) = self.drop_or_pick(ui.ctx(), "verify-record", &d, crate::platform::Pick::FileOrFolder, now) {
            self.typed.vf_path = p;
            go = true;
        }
        let phase = self.phase_of(crate::task::Kind::Verify);
        stagger(ui, 2, |ui| {
            let work = self.typed.vf_work.trim().to_string();
            let summary = if work.is_empty() { t(Key::Nothing).to_string() } else { head_tail(&work) };
            card::form(ui, |ui, f| {
                if self.verify_file_row(ui, f, now) && !self.typed.vf_path.trim().is_empty() && self.shell.verified.is_none() {
                    go = true;
                }
                let _ = f.fold(ui, "verify-more", t(Key::U3MoreOptions), &summary, |ui, f| {
                    f.panel(ui, |ui| {
                        fields::stack(ui, |ui, st| {
                            let bad = zikaron_glue::doorverbs::is_address(&self.typed.vf_path).then(|| crate::fetchx::base_of(&self.typed.vf_path).err()).flatten();
                            let said = bad.as_ref().map(|f| (f.human(), true));
                            let look = fields::Look { mono: true, bad: bad.is_some(), ..Default::default() };
                            st.field(ui, t(Key::RecordContent), None, said, |ui, w| fields::line(ui, &mut self.typed.vf_path, t(Key::BytesWhereHint), w, look));
                            st.field(ui, t(Key::U4RecordHash), Some(t(Key::U3Optional)), None, |ui, w| fields::line(ui, &mut self.typed.vf_work, "0x\u{2026}", w, fields::Look { mono: true, ..Default::default() }));
                            st.foot(ui, |ui| {
                                let _page = page::Page::new();
                                if key::show(ui, key::Key::new(t(Key::DoVerifyWork), Role::Primary).enabled(!self.typed.vf_path.trim().is_empty()).why(t(Key::KitvDrop)).phase(phase)).clicked() {
                                    go = true;
                                }
                            });
                        });
                    });
                });
            });
            self.stage_line(ui, crate::task::Kind::Verify);
        });
        let refused = for_this
            .then(|| self.ux.u4.verify_refused.clone().or_else(|| self.shell.failed.get(&crate::task::Kind::Verify).cloned()))
            .flatten();
        let partial = v.as_ref().is_some_and(|x| matches!(x.file.as_ref().map(|g| &g.seen), Some(crate::verifyx::FileSeen::Reading)));
        if busy && !partial {
            card::card(ui, |ui| states::skeleton_lines(ui, &[0.3, 0.6, 0.5, 0.7]));
        } else if let (None, Some(f)) = (v.as_ref(), refused) {
            card::form(ui, |ui, form| form.summary(ui, Glyph::No, card::Tint::Bad, f.human(), None, &f.next(), |_| ()));
            let shown = f.shown();
            if !shown.is_empty() {
                details_card(ui, "verify-err", &[(t(Key::U3RawError), Val::mono(shown))]);
            }
        } else if let Some(x) = v.as_ref() {
            let r = self.seen().record_read(x);
            let (glyph, tint) = match r.worst {
                Some(Mark::Bad) => (Glyph::No, card::Tint::Bad),
                Some(Mark::Warn) => (Glyph::Warn, card::Tint::Warn),
                Some(_) => (Glyph::Ok, card::Tint::Ok),
                None => (Glyph::Info, card::Tint::Blue),
            };
            let mut take = false;
            let mut add_net: Option<crate::kitsindex::AnchoredOn> = None;
            stagger(ui, 3, |ui| {
                card::form(ui, |ui, f| {
                    let pressed = f.summary(ui, glyph, tint, &r.title, None, &r.fetched, |ui| {
                        if r.remote.is_some() {
                            key::key(ui, t(Key::CheckRefetch), Role::Secondary, true).clicked()
                        } else if r.local {
                            key::show(ui, key::Key::new(t(Key::DoExtract), Role::Secondary).enabled(r.take_why.is_none()).why(r.take_why.unwrap_or(""))).clicked()
                        } else {
                            false
                        }
                    });
                    if pressed && r.remote.is_some() {
                        go = true;
                    } else if pressed {
                        take = true;
                    }
                    for l in &r.lines {
                        match l {
                            Said::File(m, said) => {
                                f.key(("verify-file", &x.path, x.file.as_ref().map(|g| &g.path)));
                                let _ = f.info(ui, t(Key::U3File), card::Show::Mark(*m, said));
                            }
                            Said::Info(title, m, said) => {
                                let _ = f.info(ui, title, card::Show::Mark(*m, said));
                            }
                            Said::Head(title) => {
                                let _ = f.info(ui, title, card::Show::Text(""));
                            }
                            Said::Note(said) => f.note(ui, said),
                            Said::Add(at) => {
                                if f.act(ui, &self.chain_label(at.chain_id), t(Key::VerifyAuthorSays), key::Key::new(t(Key::ReadNetAdd), Role::Secondary).enabled(!self.own_chain_fixed(at.chain_id))).clicked() {
                                    add_net = Some(at.clone());
                                }
                            }
                        }
                    }
                });
            });
            if let Some(at) = add_net {
                let cells = self.own_chain_said_by(&at.chain_id.to_string(), &at.registry, &at.from_block.to_string());
                self.chain_sheet_open(Some(cells));
            }
            if take {
                self.extract_open();
            }
            if !r.records.is_empty() {
                stagger(ui, 4, |ui| {
                    card::section(ui, t(Key::U4RecordsTitle), "", |ui| {
                        card::form(ui, |ui, f| {
                            for x in &r.records {
                                let ink = c(if x.deleted { C::Ink3 } else { C::Ink });
                                let _ = f.line(ui, None, &x.name, &x.sub, false, false, ink, |ui| inform::mark_words(ui, x.mark, x.word));
                                for (note, said) in &x.notes {
                                    let _ = f.line(ui, None, note, said, false, false, c(C::Ink2), |_| ());
                                }
                            }
                        });
                    });
                });
            }
            stagger(ui, 5, |ui| details_card(ui, "verify-evidence", &r.details));
        }
        if go {
            if busy {
                self.ux.u4.verify_again = true;
            } else {
                let a = Action::VerifyWork { path: self.typed.vf_path.clone(), work: self.typed.vf_work.clone(), file: String::new(), then_to: String::new() };
                self.ux.u4.verify_asked = Some(self.verify_input());
                self.ux.u4.verify_refused = match self.act(a, now) {
                    Applied::Trouble(f) => Some(f),
                    _ => None,
                };
            }
        }
    }
}

impl Win {
    pub(super) fn chain_label(&self, chain: u64) -> String {
        self.seen().chain_label(chain)
    }
}

impl Win {
    pub(super) fn extract_open(&mut self) {
        let Some(x) = self.shell.verified.clone() else { return };
        let names = x.records.iter().filter_map(|r| r.name.clone().filter(|n| !n.trim().is_empty()).map(|n| (r.id.clone(), n))).collect();
        self.extract_open_from(ExtractFrom { path: x.path.clone(), takes: x.takes.clone(), names });
    }

    pub(super) fn extract_open_from(&mut self, from: ExtractFrom) {
        if self.typed.extract_to.trim().is_empty() {
            self.typed.extract_to = self.shell.documents.clone();
        }
        self.ux.extract_from = Some(from);
        self.ux.extract_sheet = true;
    }

    pub(super) fn extract_sheet(&mut self, ctx: &egui::Context, now: f64) {
        if !self.ux.extract_sheet {
            return;
        }
        let Some(x) = self.ux.extract_from.clone() else {
            self.ux.extract_sheet = false;
            return;
        };
        let plan = match &x.takes {
            Some(Ok(p)) => p.clone(),
            _ => zikaron_glue::extract::Plan { take: Vec::new(), left: Vec::new() },
        };
        let to = self.typed.extract_to.clone();
        let busy = self.shell.tasks.in_flight(crate::task::Kind::Extract);
        let ready = !plan.take.is_empty() && !to.trim().is_empty() && !busy;
        let name_of = |id: &str| x.names.iter().find(|(r, _)| r == id).map(|(_, n)| n.clone()).unwrap_or_else(|| t(Key::UnnamedRecord).to_string());
        let (mut go, mut close, mut picked) = (false, false, None);
        let out = sheet::show(
            ctx,
            sheet::Spec::new("extract-originals", tk::SHEET_W),
            self,
            |ui, _me| {
                sheet::title(ui, t(Key::DoExtract), "");
                card::form(ui, |ui, f| f.folder(ui, t(Key::ExtractTo), &to, t(Key::PickNone)));
                card::form(ui, |ui, f| {
                    let _ = f.info(ui, t(Key::ExtractWill), card::Show::Text(&fill1(Key::ExtractCount, &plan.take.len().to_string())));
                    for o in &plan.take {
                        let glyph = if o.kept == zikaron_glue::extract::Kept::Dir { Glyph::Folder } else { Glyph::File };
                        let sub = if o.names_hold || o.strict { "" } else { t(Key::ExtractPackageName) };
                        let _ = f.line(ui, Some(card::Lead::Glyph(glyph)), o.landing_name(), sub, false, false, c(C::Ink), |_| ());
                    }
                    for l in &plan.left {
                        let name = l.name.clone().unwrap_or_else(|| name_of(&l.entry_id));
                        let why = match l.why {
                            zikaron_glue::extract::Why::Mismatch => t(Key::ExtractLeftMismatch),
                            zikaron_glue::extract::Why::Missing => t(Key::ExtractLeftMissing),
                        };
                        let _ = f.info(ui, &name, card::Show::Mark(Mark::Warn, why));
                    }
                });
            },
            |ui, _me| {
                let why = if plan.take.is_empty() { t(Key::ExtractNone).to_string() } else { still_needs(&[(to.trim().is_empty(), Key::ExtractTo)]) };
                go = key::show(ui, key::Key::new(t(Key::ExtractGo), Role::Primary).enabled(ready).why(&why)).clicked();
                close = foot_cancel(ui, true);
                picked = foot_pick(ui, "extract-originals", crate::platform::Pick::Folder);
            },
        );
        if let Some(p) = picked {
            self.typed.extract_to = p;
        }
        if close || out.esc {
            self.ux.extract_sheet = false;
            return;
        }
        if go && ready {
            let a = Action::ExtractOriginals { kit: x.path.clone(), to: self.typed.extract_to.trim().to_string() };
            self.act(a, now);
            self.ux.extract_sheet = false;
        }
    }
}
